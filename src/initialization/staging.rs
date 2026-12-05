use std::{
    ffi::OsStr,
    fmt, fs, io,
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
    process::Output,
};

use super::git;

#[derive(Debug)]
pub(super) struct Staging {
    path: PathBuf,
    identity: (u64, u64),
}

impl Staging {
    pub(super) fn create(home: &Path) -> io::Result<Self> {
        let directory = tempfile::Builder::new()
            .prefix(".dotfiles-sync-init-")
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir_in(home)
            .map_err(|error| {
                io::Error::new(error.kind(), format!("create staging in {home:?}: {error}"))
            })?;
        let metadata = fs::symlink_metadata(directory.path()).map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("inspect staging at {:?}: {error}", directory.path()),
            )
        })?;
        Ok(Self {
            path: directory.keep(),
            identity: (metadata.dev(), metadata.ino()),
        })
    }

    pub(super) fn metadata(&self) -> PathBuf {
        self.path.join(".git")
    }

    pub(super) fn prepare(&self, search: &OsStr) -> io::Result<()> {
        let init = ["init", "--quiet", "--template="].map(OsStr::new);
        let output = git::run(search, &self.path, &init)?;
        if !output.status.success() {
            return Err(self.git_failure("initialize staged repository", &output));
        }

        let metadata = self.metadata();
        let validate = || -> io::Result<()> {
            if !fs::symlink_metadata(&metadata)?.is_dir() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "expected a .git directory",
                ));
            }
            let bare = self.inspect(search, &["rev-parse", "--is-bare-repository"])?;
            let head = self.inspect(search, &["rev-parse", "--verify", "--quiet", "HEAD"])?;
            let index = self.inspect(search, &["ls-files", "--cached", "-z"])?;
            if head.status.code() != Some(1) && !head.status.success() {
                return Err(self.git_failure("inspect staged HEAD", &head));
            }
            if !bare.status.success() {
                return Err(self.git_failure("inspect staged repository", &bare));
            }
            if !index.status.success() {
                return Err(self.git_failure("inspect staged index", &index));
            }
            if bare.stdout != b"false\n" || head.status.success() || !index.stdout.is_empty() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "expected an empty non-bare repository",
                ));
            }
            Ok(())
        };
        validate().map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("validate staged metadata at {metadata:?}: {error}"),
            )
        })
    }

    fn inspect(&self, search: &OsStr, arguments: &[&str]) -> io::Result<Output> {
        let args: Vec<_> = std::iter::once("--git-dir=.git")
            .chain(arguments.iter().copied())
            .map(OsStr::new)
            .collect();
        git::run(search, &self.path, &args)
    }

    fn git_failure(&self, operation: &str, output: &Output) -> io::Error {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let kind =
            if stderr.contains("Permission denied") || stderr.contains("Operation not permitted") {
                io::ErrorKind::PermissionDenied
            } else {
                io::ErrorKind::Other
            };
        io::Error::new(
            kind,
            format!(
                "{operation} at {:?} with Git ({}): {}",
                self.path,
                output.status,
                stderr.trim_end()
            ),
        )
    }

    pub(super) fn cleanup(self, empty_only: bool) -> io::Result<()> {
        let remove = || -> io::Result<()> {
            let metadata = fs::symlink_metadata(&self.path)?;
            if !metadata.is_dir() || (metadata.dev(), metadata.ino()) != self.identity {
                return Err(io::Error::other("the owned staging directory was replaced"));
            }
            if empty_only {
                fs::remove_dir(&self.path)
            } else {
                fs::remove_dir_all(&self.path)
            }
        };
        remove().map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("staging cleanup at {:?}: {error}", self.path),
            )
        })
    }
}

#[derive(Debug)]
struct CleanupFailure {
    original: io::Error,
    cleanup: io::Error,
}

impl fmt::Display for CleanupFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}; {}", self.original, self.cleanup)
    }
}

impl std::error::Error for CleanupFailure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.original)
    }
}

pub(super) fn cleanup_after_failure(staging: Staging, original: io::Error) -> io::Error {
    match staging.cleanup(false) {
        Ok(()) => original,
        Err(cleanup) => io::Error::new(original.kind(), CleanupFailure { original, cleanup }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, fs};

    #[test]
    fn prepares_empty_repository_and_cleans_only_its_own_path() {
        let home = tempfile::tempdir().unwrap();
        let sibling = Staging::create(home.path()).unwrap();
        let staging = Staging::create(home.path()).unwrap();
        assert_ne!(sibling.path, staging.path);
        assert_eq!(
            fs::metadata(&staging.path).unwrap().permissions().mode() & 0o777,
            0o700
        );
        staging.prepare(&env::var_os("PATH").unwrap()).unwrap();
        assert!(staging.metadata().join("HEAD").is_file());
        assert!(!staging.metadata().join("index").exists());
        assert!(!staging.metadata().join("hooks").exists());
        let path = staging.path.clone();
        staging.cleanup(false).unwrap();
        assert!(!path.exists());
        assert!(sibling.path.is_dir());
        sibling.cleanup(true).unwrap();
    }

    #[test]
    fn preserves_a_permission_failure_and_reports_cleanup_errors() {
        let home = tempfile::tempdir().unwrap();
        fs::set_permissions(home.path(), fs::Permissions::from_mode(0o500)).unwrap();
        let denied = Staging::create(home.path());
        fs::set_permissions(home.path(), fs::Permissions::from_mode(0o700)).unwrap();
        // A privileged runner can bypass the fixture's discretionary permissions.
        let privileged = unsafe { libc::geteuid() } == 0;
        if privileged {
            denied.unwrap().cleanup(true).unwrap();
        } else {
            assert_eq!(denied.unwrap_err().kind(), io::ErrorKind::PermissionDenied);
        }

        let staging = Staging::create(home.path()).unwrap();
        let path = staging.path.clone();
        fs::rename(&path, home.path().join("moved")).unwrap();
        fs::write(&path, "replacement").unwrap();
        let failure =
            cleanup_after_failure(staging, io::Error::other("original preparation error"));
        let message = failure.to_string();
        assert!(
            message.contains("original preparation error") && message.contains("cleanup"),
            "{message}"
        );
        assert!(message.contains(&*path.to_string_lossy()), "{message}");
        assert_eq!(fs::read_to_string(path).unwrap(), "replacement");
    }
}
