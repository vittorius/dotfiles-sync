//! Local creation of an empty Git repository at the account home.

mod git;
mod home;
mod probe;
mod publish;
mod staging;

use std::{
    env,
    ffi::{OsStr, OsString},
    fs, io,
    path::{Path, PathBuf},
};

use probe::Repository;
use staging::{Staging, cleanup_after_failure};

/// The location published by a successful initialization and any staging cleanup warning.
#[derive(Debug)]
pub struct Initialized {
    pub home: PathBuf,
    pub warning: Option<io::Error>,
}

/// Initializes the home repository, preserving existing repositories and occupied metadata.
pub fn initialize() -> io::Result<Initialized> {
    let explicit = env::var_os("HOME");
    let home = home::resolve(explicit.as_deref(), || {
        env::home_dir()
            .ok_or_else(|| io::Error::other("the OS account has no available home directory"))
    })?;
    let search = env::var_os("PATH").unwrap_or_else(|| OsString::from("/usr/bin:/bin"));
    initialize_home(home, &search, publish::publish)
}

fn initialize_home(
    home: PathBuf,
    search: &OsStr,
    publish: impl FnOnce(&Path, &Path) -> io::Result<()>,
) -> io::Result<Initialized> {
    if let Some(error) = repository_error(probe::classify(search, &home)?, &home) {
        return Err(error);
    }

    let destination = home.join(".git");
    let staging = Staging::create(&home)?;
    let prepared = staging.prepare(search).and_then(|()| {
        publish(&staging.metadata(), &destination).map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("publish repository metadata at {destination:?}: {error}"),
            )
        })
    });

    if let Err(original) = prepared {
        let late_destination = if fs::symlink_metadata(&destination).is_ok() {
            probe::classify(search, &home)
                .ok()
                .and_then(|state| repository_error(state, &home))
        } else {
            None
        };
        let error = match late_destination {
            Some(destination) => {
                io::Error::new(original.kind(), format!("{original}; {destination}"))
            }
            None => original,
        };
        return Err(cleanup_after_failure(staging, error));
    }

    let warning = staging.cleanup(true).err();
    Ok(Initialized { home, warning })
}

fn repository_error(state: Repository, home: &Path) -> Option<io::Error> {
    let message = match state {
        Repository::Eligible => return None,
        Repository::Existing => format!("Home repository already exists at {home:?}"),
        Repository::Conflict => format!("repository metadata conflict at {:?}", home.join(".git")),
    };
    Some(io::Error::new(io::ErrorKind::AlreadyExists, message))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, fs};

    #[test]
    fn publishes_only_metadata_and_cleans_staging() {
        let fixture = tempfile::tempdir().unwrap();
        let home = fixture.path().to_path_buf();
        fs::write(home.join("keep"), "untouched").unwrap();
        let search = env::var_os("PATH").unwrap();
        let result =
            initialize_home(home.clone(), &search, |from, to| fs::rename(from, to)).unwrap();
        assert_eq!(result.home, home);
        assert!(result.warning.is_none());
        assert!(home.join(".git/HEAD").is_file());
        assert_eq!(fs::read_to_string(home.join("keep")).unwrap(), "untouched");
        assert_eq!(fs::read_dir(home).unwrap().count(), 2);
    }

    #[test]
    fn classifies_late_metadata_and_cleans_only_the_failed_attempt() {
        let fixture = tempfile::tempdir().unwrap();
        let home = fixture.path().to_path_buf();
        let search = env::var_os("PATH").unwrap();
        let unrelated = home.join(".dotfiles-sync-init-unrelated");
        fs::create_dir(&unrelated).unwrap();
        let failure = initialize_home(home.clone(), &search, |_, destination| {
            fs::write(destination, "late entry")?;
            Err(io::Error::from(io::ErrorKind::AlreadyExists))
        })
        .unwrap_err();
        assert!(
            failure.to_string().contains("metadata conflict"),
            "{failure}"
        );
        assert_eq!(fs::read_to_string(home.join(".git")).unwrap(), "late entry");
        assert_eq!(fs::read_dir(home).unwrap().count(), 2);
        assert!(unrelated.is_dir());
    }

    #[test]
    fn retains_success_when_empty_staging_cleanup_fails() {
        let fixture = tempfile::tempdir().unwrap();
        let home = fixture.path().to_path_buf();
        let search = env::var_os("PATH").unwrap();
        let mut remaining = None;
        let result = initialize_home(home.clone(), &search, |source, destination| {
            fs::rename(source, destination)?;
            let staging = source.parent().unwrap();
            fs::write(staging.join("extra"), "preserve")?;
            remaining = Some(staging.to_path_buf());
            Ok(())
        })
        .unwrap();
        assert_eq!(result.home, home);
        let warning = result.warning.unwrap().to_string();
        let remaining = remaining.unwrap();
        assert!(warning.contains(&*remaining.to_string_lossy()), "{warning}");
        assert!(home.join(".git/HEAD").is_file());
        assert_eq!(
            fs::read_to_string(remaining.join("extra")).unwrap(),
            "preserve"
        );
    }
}
