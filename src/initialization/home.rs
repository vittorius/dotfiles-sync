use std::{
    ffi::OsStr,
    fs, io,
    path::{Path, PathBuf},
};

pub(super) fn resolve(
    explicit: Option<&OsStr>,
    account_home: impl FnOnce() -> io::Result<PathBuf>,
) -> io::Result<PathBuf> {
    let home = match explicit {
        Some(value) => PathBuf::from(value),
        None => account_home().map_err(|error| {
            io::Error::new(error.kind(), format!("resolve account home: {error}"))
        })?,
    };
    let validate = |home: &Path| {
        if !home.is_absolute() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "expected an absolute path",
            ));
        }
        if !fs::metadata(home)?.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::NotADirectory,
                "expected a directory",
            ));
        }
        Ok(())
    };
    validate(&home).map_err(|error| {
        io::Error::new(error.kind(), format!("validate home {:?}: {error}", home))
    })?;
    Ok(home)
}

#[cfg(test)]
mod tests {
    use std::{ffi::OsStr, io, path::PathBuf};

    use super::resolve;

    #[test]
    fn uses_explicit_home_and_rejects_invalid_values() {
        let fixture = tempfile::tempdir().unwrap();
        let file = fixture.path().join("file");
        std::fs::write(&file, "").unwrap();
        let lookup = || panic!("explicit HOME must bypass account lookup");
        assert_eq!(
            resolve(Some(fixture.path().as_os_str()), lookup).unwrap(),
            fixture.path(),
        );
        for path in [
            OsStr::new(""),
            OsStr::new("relative"),
            file.as_os_str(),
            fixture.path().join("missing").as_os_str(),
        ] {
            assert!(resolve(Some(path), lookup).is_err());
        }
    }

    #[test]
    fn uses_account_lookup_when_home_is_unset() {
        let fixture = tempfile::tempdir().unwrap();
        assert_eq!(
            resolve(None, || Ok(fixture.path().to_path_buf())).unwrap(),
            fixture.path(),
        );
        let error = resolve(None, || -> io::Result<PathBuf> {
            Err(io::Error::other("account lookup failed"))
        })
        .unwrap_err();
        assert!(error.to_string().contains("account lookup failed"));
    }
}
