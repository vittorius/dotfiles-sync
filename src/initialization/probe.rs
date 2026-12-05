use std::{ffi::OsStr, fs, io, os::unix::ffi::OsStrExt, path::Path};

use super::git;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Repository {
    Eligible,
    Existing,
    Conflict,
}

pub(super) fn classify(search: &OsStr, home: &Path) -> io::Result<Repository> {
    let metadata = home.join(".git");
    let occupied = match fs::symlink_metadata(&metadata) {
        Ok(_) => true,
        Err(error) if error.kind() == io::ErrorKind::NotFound => false,
        Err(error) => {
            return Err(io::Error::new(
                error.kind(),
                format!("inspect {metadata:?}: {error}"),
            ));
        }
    };
    if occupied && let Some(root) = probe(search, home, "--git-dir=.git", "--show-toplevel")? {
        let root = Path::new(OsStr::from_bytes(&root));
        if root.canonicalize()? == home.canonicalize()? {
            return Ok(Repository::Existing);
        }
    }
    // The explicit Git directory prevents discovery from walking into an ancestor.
    match probe(search, home, "--git-dir=.", "--is-bare-repository")?.as_deref() {
        Some(b"true") => Ok(Repository::Existing),
        Some(b"false") | None if occupied => Ok(Repository::Conflict),
        Some(b"false") | None => Ok(Repository::Eligible),
        Some(other) => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "inspect bare repository at {home:?}: unexpected Git response {:?}",
                String::from_utf8_lossy(other)
            ),
        )),
    }
}

fn probe(search: &OsStr, home: &Path, directory: &str, flag: &str) -> io::Result<Option<Vec<u8>>> {
    let args = [directory, "rev-parse", flag].map(OsStr::new);
    let mut output = git::run(search, home, &args)?;
    if output.status.success() {
        if output.stdout.last() == Some(&b'\n') {
            output.stdout.pop();
        }
        return Ok(Some(output.stdout));
    }
    let diagnostic = String::from_utf8_lossy(&output.stderr);
    let cause = diagnostic.trim_end();
    let absent = match directory {
        "--git-dir=." => cause.lines().last() == Some("fatal: not a git repository: '.'"),
        _ => cause.lines().any(|line| {
            matches!(
                line,
                "fatal: invalid gitfile format: .git"
                    | "fatal: no path in gitfile: .git"
                    | "fatal: gitfile does not point to a valid repository: .git"
                    | "fatal: too large to be a .git file: '.git'"
                    | "fatal: this operation must be run in a work tree"
            ) || line.starts_with("fatal: not a git repository: ")
                || line.starts_with("fatal: bad config line ")
                || line.starts_with("fatal: bad boolean config value ")
                || line.starts_with("fatal: bad numeric config value ")
                || line.starts_with("fatal: Expected git repo version ")
                || line.starts_with("fatal: unknown repository extension")
        }),
    };
    if absent && output.status.code() == Some(128) {
        return Ok(None);
    }
    let kind = if cause.contains("Permission denied") || cause.contains("Operation not permitted") {
        io::ErrorKind::PermissionDenied
    } else {
        io::ErrorKind::Other
    };
    Err(io::Error::new(
        kind,
        format!(
            "inspect repository at {home:?} with Git ({}): {cause}",
            output.status
        ),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        env, fs,
        os::unix::fs::{PermissionsExt, symlink},
    };

    fn git(home: &Path, args: &[&str]) {
        let args: Vec<_> = args.iter().map(OsStr::new).collect();
        let output = super::super::git::run(&env::var_os("PATH").unwrap(), home, &args).unwrap();
        assert!(output.status.success(), "{output:?}");
    }

    #[test]
    fn detects_empty_committed_linked_and_bare_repositories() {
        let root = tempfile::tempdir().unwrap();
        let regular = root.path().join("regular");
        let linked = root.path().join("linked");
        let bare = root.path().join("bare");
        fs::create_dir(&regular).unwrap();
        fs::create_dir(&bare).unwrap();
        let search = env::var_os("PATH").unwrap();

        git(&regular, &["init", "--template="]);
        assert_eq!(classify(&search, &regular).unwrap(), Repository::Existing);
        git(
            &regular,
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=test@example.invalid",
                "commit",
                "--allow-empty",
                "-m",
                "fixture",
            ],
        );
        assert_eq!(classify(&search, &regular).unwrap(), Repository::Existing);
        git(
            &regular,
            &["worktree", "add", "--detach", linked.to_str().unwrap()],
        );
        assert_eq!(classify(&search, &linked).unwrap(), Repository::Existing);
        git(&bare, &["init", "--bare", "--template="]);
        assert_eq!(classify(&search, &bare).unwrap(), Repository::Existing);
    }

    #[test]
    fn ignores_ancestors_and_protects_unrecognized_entries() {
        let root = tempfile::tempdir().unwrap();
        git(root.path(), &["init", "--template="]);
        let home = root.path().join("home");
        fs::create_dir(&home).unwrap();
        let search = env::var_os("PATH").unwrap();
        assert_eq!(classify(&search, &home).unwrap(), Repository::Eligible);

        let metadata = home.join(".git");
        fs::write(&metadata, "unrecognized").unwrap();
        assert_eq!(classify(&search, &home).unwrap(), Repository::Conflict);
        fs::remove_file(&metadata).unwrap();
        symlink("missing", &metadata).unwrap();
        assert_eq!(classify(&search, &home).unwrap(), Repository::Conflict);
    }

    #[test]
    fn preserves_operational_errors() {
        let fixture = tempfile::tempdir().unwrap();
        let executable = fixture.path().join("git");
        fs::write(
            &executable,
            "#!/bin/sh\nprintf 'probe denied\\n' >&2\nexit 128\n",
        )
        .unwrap();
        fs::set_permissions(executable, fs::Permissions::from_mode(0o700)).unwrap();
        let error = classify(fixture.path().as_os_str(), fixture.path()).unwrap_err();
        assert!(error.to_string().contains("probe denied"));
    }
}
