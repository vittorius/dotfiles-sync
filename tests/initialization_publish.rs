#![cfg(target_os = "macos")]

#[path = "../src/initialization/publish.rs"]
mod metadata;

use std::{fs, io, os::unix::fs::symlink, sync::Barrier};

#[test]
fn preserves_occupied_destinations() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("source");
    let directory = root.path().join("directory");
    let link = root.path().join("link");
    fs::create_dir(&source).unwrap();
    fs::create_dir(&directory).unwrap();
    symlink("missing", &link).unwrap();

    for destination in [&directory, &link] {
        let error = metadata::publish(&source, destination).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert!(source.is_dir());
    }
    assert_eq!(fs::read_dir(directory).unwrap().count(), 0);
    assert_eq!(fs::read_link(link).unwrap().to_str(), Some("missing"));
}

#[test]
fn exactly_one_concurrent_rename_wins() {
    let root = tempfile::tempdir().unwrap();
    let destination = root.path().join(".git");
    let sources = [root.path().join("first"), root.path().join("second")];
    for (index, source) in sources.iter().enumerate() {
        fs::create_dir(source).unwrap();
        fs::write(source.join("owner"), index.to_string()).unwrap();
    }

    let barrier = Barrier::new(2);
    let results = std::thread::scope(|scope| {
        let publish = |index: usize| {
            barrier.wait();
            metadata::publish(&sources[index], &destination)
        };
        let first = scope.spawn(move || publish(0));
        let second = publish(1);
        [first.join().unwrap(), second]
    });
    let winner = results.iter().position(Result::is_ok).unwrap();
    let loser = 1 - winner;
    assert_eq!(
        results[loser].as_ref().unwrap_err().kind(),
        io::ErrorKind::AlreadyExists
    );
    assert_eq!(
        fs::read_to_string(destination.join("owner")).unwrap(),
        winner.to_string()
    );
    assert!(sources[loser].is_dir());
}
