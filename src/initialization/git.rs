use std::{
    env,
    ffi::OsStr,
    fs, io,
    path::Path,
    process::{Command, Output},
};

pub(super) fn run(search: &OsStr, cwd: &Path, args: &[&OsStr]) -> io::Result<Output> {
    let mut launch_error = None;
    for directory in env::split_paths(search) {
        let candidate = if directory.is_absolute() {
            directory.join("git")
        } else {
            env::current_dir()?.join(directory).join("git")
        };
        match fs::symlink_metadata(&candidate) {
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
                ) =>
            {
                continue;
            }
            Err(error) => {
                launch_error.get_or_insert((candidate, error));
                continue;
            }
            Ok(_) => {}
        }
        match Command::new(&candidate)
            .args(args)
            .current_dir(cwd)
            .env_clear()
            .env("PATH", search)
            .env("LC_ALL", "C")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
        {
            Ok(output) => return Ok(output),
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                launch_error.get_or_insert((candidate, error));
            }
            Err(error) => {
                launch_error = Some((candidate, error));
                break;
            }
        }
    }
    if let Some((candidate, error)) = launch_error {
        return Err(io::Error::new(
            error.kind(),
            format!("launch Git at {candidate:?} in {cwd:?}: {error}"),
        ));
    }
    Err(io::Error::new(
        io::ErrorKind::NotFound,
        format!(
            "launch Git in {cwd:?}: system Git is required; install Git and ensure it is on PATH"
        ),
    ))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::PermissionsExt};

    #[test]
    fn runs_in_requested_directory_with_isolated_config() {
        let fixture = tempfile::tempdir().unwrap();
        let bin = fixture.path().join("bin");
        fs::create_dir(&bin).unwrap();
        let git = bin.join("git");
        fs::write(&git, "#!/bin/sh\nprintf '%s\\n' \"$PWD\" \"$GIT_CONFIG_GLOBAL\" \"$GIT_CONFIG_NOSYSTEM\" \"$GIT_DIR\"\n").unwrap();
        fs::set_permissions(&git, fs::Permissions::from_mode(0o700)).unwrap();
        let output = run(bin.as_os_str(), fixture.path(), &[]).unwrap();
        assert!(output.status.success());
        let expected = format!(
            "{}\n/dev/null\n1\n\n",
            fixture.path().canonicalize().unwrap().display()
        );
        assert_eq!(String::from_utf8(output.stdout).unwrap(), expected);
    }

    #[test]
    fn distinguishes_missing_git_launch_errors_and_command_errors() {
        let fixture = tempfile::tempdir().unwrap();
        let path = fixture.path();
        let missing = run(path.as_os_str(), path, &[]).unwrap_err();
        assert!(missing.to_string().contains("install Git"));
        let git = path.join("git");
        fs::write(&git, "#!/bin/sh\nexit 23\n").unwrap();
        let denied = run(path.as_os_str(), path, &[]).unwrap_err();
        assert_eq!(denied.kind(), io::ErrorKind::PermissionDenied);
        fs::set_permissions(&git, fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(
            run(path.as_os_str(), path, &[]).unwrap().status.code(),
            Some(23)
        );
    }
}
