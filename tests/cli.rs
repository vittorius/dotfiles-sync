use std::process::Command;

#[test]
fn help_prints_usage_and_exits_successfully() {
    let output = Command::new(env!("CARGO_BIN_EXE_dotfiles-sync"))
        .arg("--help")
        .output()
        .expect("launch dotfiles-sync");

    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).expect("help output is UTF-8");
    assert!(stdout.contains("Usage: dotfiles-sync"), "{stdout}");
}

#[test]
fn no_arguments_match_explicit_help() {
    let working_directory = tempfile::tempdir().unwrap();
    let missing_home = working_directory.path().join("missing-home");
    let mut command = Command::new(env!("CARGO_BIN_EXE_dotfiles-sync"));
    command
        .current_dir(working_directory.path())
        .env("HOME", &missing_home);

    let bare = command.output().unwrap();
    let help = command.arg("--help").output().unwrap();

    assert!(bare.status.success(), "{bare:?}");
    assert!(help.status.success(), "{help:?}");
    assert!(bare.stderr.is_empty(), "{bare:?}");
    assert!(help.stderr.is_empty(), "{help:?}");
    assert!(!help.stdout.is_empty());
    assert_eq!(bare.stdout, help.stdout, "bare invocation must print help");
    assert!(!missing_home.exists());
}

#[test]
fn nonempty_invocations_keep_parser_behavior() {
    let delimiter = Command::new(env!("CARGO_BIN_EXE_dotfiles-sync"))
        .arg("--")
        .output()
        .unwrap();
    assert_eq!(delimiter.status.code(), Some(0));
    assert!(delimiter.stdout.is_empty());
    assert!(delimiter.stderr.is_empty());

    let unknown = Command::new(env!("CARGO_BIN_EXE_dotfiles-sync"))
        .arg("--unknown-option")
        .output()
        .unwrap();
    assert_eq!(unknown.status.code(), Some(2));
    assert!(unknown.stdout.is_empty());
    let diagnostic = String::from_utf8(unknown.stderr).unwrap();
    assert!(
        diagnostic.contains("unexpected argument '--unknown-option'"),
        "{diagnostic}"
    );
    assert!(
        diagnostic.contains("Usage: dotfiles-sync [COMMAND]"),
        "{diagnostic}"
    );
}

#[test]
fn init_creates_repository_and_confirms_the_home_on_stdout() {
    let home = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_dotfiles-sync"))
        .arg("init")
        .env("HOME", home.path())
        .output()
        .unwrap();

    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout.clone()).unwrap();
    assert!(stdout.contains(&*home.path().to_string_lossy()), "{stdout}");
    assert!(output.stderr.is_empty(), "{output:?}");
    assert!(home.path().join(".git/HEAD").is_file());
}

#[test]
fn init_reports_invalid_home_on_stderr() {
    let output = Command::new(env!("CARGO_BIN_EXE_dotfiles-sync"))
        .arg("init")
        .env("HOME", "relative-home")
        .output()
        .unwrap();

    assert!(!output.status.success(), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("validate home") && stderr.contains("relative-home"),
        "{stderr}"
    );
}

#[test]
fn init_rejects_extra_arguments() {
    let output = Command::new(env!("CARGO_BIN_EXE_dotfiles-sync"))
        .args(["init", "unexpected"])
        .output()
        .unwrap();

    assert!(!output.status.success(), "{output:?}");
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("unexpected argument 'unexpected'"),
        "{stderr}"
    );
}

#[cfg(target_os = "macos")]
mod acceptance {
    use super::*;
    use std::{
        collections::BTreeMap,
        fs::{self, File, OpenOptions},
        io::{Read, Write},
        os::{
            fd::AsRawFd,
            unix::fs::{PermissionsExt, symlink},
        },
        path::{Path, PathBuf},
        process::{Output, Stdio},
    };

    fn init(home: &Path) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_dotfiles-sync"));
        command.arg("init").env("HOME", home);
        command
    }

    fn git(home: &Path, args: &[&str]) -> Output {
        Command::new("git")
            .args(args)
            .current_dir(home)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap())
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap()
    }

    fn git_ok(home: &Path, args: &[&str]) -> Output {
        let output = git(home, args);
        assert!(output.status.success(), "{output:?}");
        output
    }

    fn failed(output: Output, message: &str) -> String {
        assert!(!output.status.success(), "{output:?}");
        assert!(output.stdout.is_empty(), "{output:?}");
        let diagnostic = String::from_utf8(output.stderr).unwrap();
        assert!(diagnostic.contains(message), "{diagnostic}");
        diagnostic
    }

    fn files(path: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
        fn visit(root: &Path, path: &Path, snapshot: &mut BTreeMap<PathBuf, Vec<u8>>) {
            for entry in fs::read_dir(path).unwrap() {
                let entry = entry.unwrap();
                let path = entry.path();
                if entry.file_type().unwrap().is_dir() {
                    visit(root, &path, snapshot);
                } else {
                    snapshot.insert(
                        path.strip_prefix(root).unwrap().into(),
                        fs::read(path).unwrap(),
                    );
                }
            }
        }
        let mut snapshot = BTreeMap::new();
        visit(path, path, &mut snapshot);
        snapshot
    }

    #[test]
    fn no_arguments_preserve_local_state() {
        let fixture = tempfile::tempdir().unwrap();
        let home = fixture.path().join("home");
        let working_directory = fixture.path().join("elsewhere");
        fs::create_dir(&home).unwrap();
        fs::create_dir(&working_directory).unwrap();
        git_ok(&home, &["init", "--quiet"]);
        fs::write(home.join("backup.toml"), "# backup configuration fixture\n").unwrap();
        let before = files(fixture.path());

        let permissions = fs::metadata(&home).unwrap().permissions();
        fs::set_permissions(&home, fs::Permissions::from_mode(0o500)).unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_dotfiles-sync"));
        command.current_dir(&working_directory).env("HOME", &home);
        let bare = command.output();
        let help = command.arg("--help").output();
        fs::set_permissions(&home, permissions).unwrap();

        let bare = bare.unwrap();
        let help = help.unwrap();
        assert!(bare.status.success(), "{bare:?}");
        assert!(help.status.success(), "{help:?}");
        assert!(bare.stderr.is_empty(), "{bare:?}");
        assert_eq!(bare.stdout, help.stdout, "bare invocation must print help");
        assert_eq!(files(fixture.path()), before);
        assert_eq!(fs::read_dir(&working_directory).unwrap().count(), 0);
    }

    #[test]
    fn protects_empty_committed_linked_and_bare_repositories() {
        let fixture = tempfile::tempdir().unwrap();
        let regular = fixture.path().join("regular");
        let linked = fixture.path().join("linked");
        let bare = fixture.path().join("bare");
        fs::create_dir(&regular).unwrap();
        fs::create_dir(&bare).unwrap();
        git_ok(&regular, &["init", "--template="]);
        let empty = files(&regular);
        failed(init(&regular).output().unwrap(), "already exists");
        assert_eq!(files(&regular), empty);

        fs::write(regular.join("tracked"), "saved").unwrap();
        git_ok(&regular, &["add", "tracked"]);
        git_ok(
            &regular,
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=test@example.invalid",
                "commit",
                "-m",
                "fixture",
            ],
        );
        git_ok(
            &regular,
            &["worktree", "add", "--detach", linked.to_str().unwrap()],
        );
        git_ok(&bare, &["init", "--bare", "--template="]);
        let before = files(fixture.path());
        for home in [&regular, &linked, &bare] {
            failed(init(home).output().unwrap(), "already exists");
        }
        assert_eq!(files(fixture.path()), before);
    }

    #[test]
    fn isolates_home_from_ancestors_invocation_directory_and_git_overrides() {
        let fixture = tempfile::tempdir().unwrap();
        let ancestor = fixture.path().join("ancestor");
        let other = fixture.path().join("other");
        let home = ancestor.join("home");
        fs::create_dir_all(&home).unwrap();
        fs::create_dir(&other).unwrap();
        git_ok(&ancestor, &["init", "--template="]);
        git_ok(&other, &["init", "--template="]);
        fs::write(home.join(".keep"), b"unchanged\n").unwrap();
        let unrelated_before = files(&other);
        let ancestor_before = files(&ancestor.join(".git"));
        let config = fixture.path().join("gitconfig");
        fs::write(&config, "[core]\n bare = true\n").unwrap();

        let output = init(&home)
            .current_dir(&other)
            .env("GIT_DIR", other.join(".git"))
            .env("GIT_WORK_TREE", &other)
            .env("GIT_INDEX_FILE", other.join("foreign-index"))
            .env("GIT_CONFIG_GLOBAL", &config)
            .env("GIT_CONFIG_COUNT", "1")
            .env("GIT_CONFIG_KEY_0", "core.bare")
            .env("GIT_CONFIG_VALUE_0", "true")
            .env("GIT_TEMPLATE_DIR", other.join(".git"))
            .output()
            .unwrap();

        assert!(output.status.success(), "{output:?}");
        assert!(output.stderr.is_empty(), "{output:?}");
        assert_eq!(
            git_ok(&home, &["rev-parse", "--is-bare-repository"]).stdout,
            b"false\n"
        );
        assert!(
            !git(&home, &["rev-parse", "--verify", "--quiet", "HEAD"])
                .status
                .success()
        );
        assert!(git_ok(&home, &["ls-files", "--cached"]).stdout.is_empty());
        assert!(git_ok(&home, &["remote"]).stdout.is_empty());
        assert_eq!(fs::read(home.join(".keep")).unwrap(), b"unchanged\n");
        assert_eq!(fs::read_dir(&home).unwrap().count(), 2);
        assert_eq!(files(&other), unrelated_before);
        assert_eq!(files(&ancestor.join(".git")), ancestor_before);
    }

    #[test]
    fn preserves_occupied_metadata_including_corrupt_configuration() {
        let home = tempfile::tempdir().unwrap();
        let path = home.path().join(".git");
        symlink("missing", &path).unwrap();
        failed(init(home.path()).output().unwrap(), "metadata conflict");
        assert_eq!(fs::read_link(&path).unwrap(), Path::new("missing"));
        fs::remove_file(&path).unwrap();

        fs::write(&path, "malformed gitfile").unwrap();
        failed(init(home.path()).output().unwrap(), "metadata conflict");
        assert_eq!(fs::read_to_string(&path).unwrap(), "malformed gitfile");
        fs::remove_file(&path).unwrap();

        git_ok(home.path(), &["init", "--template="]);
        fs::write(path.join("config"), "[broken\n").unwrap();
        let before = files(home.path());
        failed(init(home.path()).output().unwrap(), "metadata conflict");
        assert_eq!(files(home.path()), before);
    }

    #[test]
    fn reports_unusable_gitfiles_and_repository_config_as_conflicts() {
        let home = tempfile::tempdir().unwrap();
        let metadata = home.path().join(".git");
        for contents in [
            b"gitdir: ".to_vec(),
            b"gitdir: missing\n".to_vec(),
            vec![b'x'; 1024 * 1024 + 1],
        ] {
            fs::write(&metadata, &contents).unwrap();
            failed(init(home.path()).output().unwrap(), "metadata conflict");
            assert_eq!(fs::read(&metadata).unwrap(), contents);
        }
        fs::remove_file(&metadata).unwrap();
        git_ok(home.path(), &["init", "--template="]);
        for config in [
            "[core]\n bare = potato\n",
            "[core]\n repositoryformatversion = 999\n",
            "[core]\n repositoryformatversion = 1\n[extensions]\n unknown = true\n",
        ] {
            fs::write(metadata.join("config"), config).unwrap();
            let before = files(home.path());
            failed(init(home.path()).output().unwrap(), "metadata conflict");
            assert_eq!(files(home.path()), before);
        }
    }

    #[test]
    fn git_warning_does_not_mask_the_absent_repository_diagnostic() {
        let fixture = tempfile::tempdir().unwrap();
        let home = fixture.path().join("home");
        fs::create_dir(&home).unwrap();
        let bin = fixture.path().join("bin");
        install_git_fixture(&bin, ":");
        let wrapper = bin.join("git");
        let script = fs::read_to_string(&wrapper).unwrap().replace(
            "exec \"$bin/system-git\"",
            "printf 'git: warning: fixture warning\\n' >&2\nexec \"$bin/system-git\"",
        );
        fs::write(&wrapper, script).unwrap();
        let output = init(&home).env("PATH", &bin).output().unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(home.join(".git/HEAD").is_file());
    }

    #[test]
    fn skips_a_dangling_git_symlink_in_path() {
        let fixture = tempfile::tempdir().unwrap();
        let home = fixture.path().join("home");
        let bin = fixture.path().join("bin");
        fs::create_dir(&home).unwrap();
        fs::create_dir(&bin).unwrap();
        symlink("missing", bin.join("git")).unwrap();
        let path = std::env::var_os("PATH").unwrap();
        let search =
            std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(&path))).unwrap();

        let output = init(&home).env("PATH", search).output().unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(home.join(".git/HEAD").is_file());
    }

    #[test]
    fn closed_stdout_keeps_success_after_publication() {
        let home = tempfile::tempdir().unwrap();
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);

        let output = init(home.path()).stdout(writer).output().unwrap();
        assert!(home.path().join(".git/HEAD").is_file());
        assert!(output.status.success(), "{output:?}");
    }

    #[test]
    fn diagnoses_missing_git_and_home_permissions() {
        let fixture = tempfile::tempdir().unwrap();
        let home = fixture.path().join("home");
        let bin = fixture.path().join("bin");
        fs::create_dir(&home).unwrap();
        fs::create_dir(&bin).unwrap();
        let diagnostic = failed(
            init(&home).env("PATH", &bin).output().unwrap(),
            "install Git",
        );
        assert!(diagnostic.contains(&*home.to_string_lossy()));
        assert_eq!(fs::read_dir(&home).unwrap().count(), 0);

        // Root bypasses the permission restriction imposed by this fixture.
        if unsafe { libc::geteuid() } != 0 {
            fs::set_permissions(&home, fs::Permissions::from_mode(0o500)).unwrap();
            let output = init(&home).output().unwrap();
            fs::set_permissions(&home, fs::Permissions::from_mode(0o700)).unwrap();
            let diagnostic = failed(output, "Permission denied");
            assert!(diagnostic.contains(&*home.to_string_lossy()));
            assert_eq!(fs::read_dir(&home).unwrap().count(), 0);
        }
    }

    fn install_git_fixture(bin: &Path, on_init: &str) {
        fs::create_dir(bin).unwrap();
        let lookup = Command::new("/usr/bin/which").arg("git").output().unwrap();
        assert!(lookup.status.success(), "{lookup:?}");
        let executable = String::from_utf8(lookup.stdout).unwrap();
        symlink(executable.trim_end_matches('\n'), bin.join("system-git")).unwrap();
        let git = bin.join("git");
        fs::write(&git, format!(
            "#!/bin/sh\nbin=${{0%/*}}\nif [ \"$1\" = init ]; then\n{on_init}\nfi\nexec \"$bin/system-git\" \"$@\"\n"
        )).unwrap();
        fs::set_permissions(git, fs::Permissions::from_mode(0o700)).unwrap();
    }

    #[test]
    fn late_repository_keeps_original_preparation_and_cleanup_errors() {
        if unsafe { libc::geteuid() } == 0 {
            return;
        }
        let fixture = tempfile::tempdir().unwrap();
        let home = fixture.path().join("home");
        fs::create_dir(&home).unwrap();
        let bin = fixture.path().join("bin");
        install_git_fixture(
            &bin,
            r#"
            "$bin/system-git" -C .. init --quiet --template= || exit
            /bin/mkdir .git
            /bin/chmod 500 .
            printf 'fixture preparation failed\n' >&2
            exit 23
        "#,
        );
        let output = init(&home).env("PATH", &bin).output().unwrap();
        let remaining = fs::read_dir(&home)
            .unwrap()
            .map(Result::unwrap)
            .find(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with(".dotfiles-sync-init-")
            })
            .unwrap()
            .path();
        fs::set_permissions(&remaining, fs::Permissions::from_mode(0o700)).unwrap();
        assert!(home.join(".git/HEAD").is_file());
        let diagnostic = failed(output, "fixture preparation failed");
        assert!(diagnostic.contains("already exists"), "{diagnostic}");
        assert!(diagnostic.contains("staging cleanup"), "{diagnostic}");
        assert!(
            diagnostic.contains(&*remaining.to_string_lossy()),
            "{diagnostic}"
        );
    }

    #[test]
    fn reports_failed_cleanup_and_preserves_success_after_publication() {
        let fixture = tempfile::tempdir().unwrap();
        let home = fixture.path().join("home");
        fs::create_dir(&home).unwrap();
        fs::write(home.join("keep"), "original").unwrap();

        let failing = fixture.path().join("failing");
        install_git_fixture(
            &failing,
            r#"
            /bin/mkdir .git
            /bin/chmod 500 .
            printf 'fixture preparation failed\n' >&2
            exit 23
        "#,
        );
        if unsafe { libc::geteuid() } != 0 {
            let output = init(&home).env("PATH", &failing).output().unwrap();
            let remaining = fs::read_dir(&home)
                .unwrap()
                .map(Result::unwrap)
                .find(|entry| entry.file_type().unwrap().is_dir())
                .unwrap()
                .path();
            fs::set_permissions(&remaining, fs::Permissions::from_mode(0o700)).unwrap();
            let diagnostic = failed(output, "fixture preparation failed");
            assert!(diagnostic.contains("cleanup"), "{diagnostic}");
            assert!(
                diagnostic.contains(remaining.file_name().unwrap().to_str().unwrap()),
                "{diagnostic}"
            );
            assert!(!home.join(".git").exists());
        }

        let warning = fixture.path().join("warning");
        install_git_fixture(
            &warning,
            r#"
            "$bin/system-git" "$@" || exit
            printf 'extra' > extra
            exit 0
        "#,
        );
        let output = init(&home).env("PATH", &warning).output().unwrap();
        assert!(output.status.success(), "{output:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("Warning") && stderr.contains(".dotfiles-sync-init-"),
            "{stderr}"
        );
        assert!(home.join(".git/HEAD").is_file());
        assert_eq!(fs::read_to_string(home.join("keep")).unwrap(), "original");
    }

    fn fifo(path: &Path) -> File {
        let output = Command::new("/usr/bin/mkfifo").arg(path).output().unwrap();
        assert!(output.status.success(), "{output:?}");
        OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .unwrap()
    }

    fn arrives(file: &mut File) -> bool {
        let mut descriptor = libc::pollfd {
            fd: file.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        // The descriptor is initialized and File keeps the FD open through poll and read.
        if unsafe { libc::poll(&mut descriptor, 1, 5_000) } != 1 {
            return false;
        }
        let mut marker = [0];
        file.read_exact(&mut marker).is_ok() && marker == *b"!"
    }

    #[test]
    fn overlapping_attempts_publish_once_or_all_fail() {
        for allow_publication in [true, false] {
            let fixture = tempfile::tempdir().unwrap();
            let home = fixture.path().join("home");
            fs::create_dir(&home).unwrap();
            fs::write(home.join(".keep"), "original").unwrap();

            let attempts = [fixture.path().join("first"), fixture.path().join("second")];
            let mut children = attempts.map(|bin| {
                install_git_fixture(
                    &bin,
                    r#"
                    printf '!' > "$bin/ready"
                    read -r proceed < "$bin/go" || exit 23
                    if [ "$proceed" = fail ]; then
                        /bin/mkdir .git
                        printf 'fixture preparation failed\n' >&2
                        exit 23
                    fi
                "#,
                );
                let ready = fifo(&bin.join("ready"));
                let go = fifo(&bin.join("go"));
                let child = init(&home)
                    .env("PATH", &bin)
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()
                    .unwrap();
                (child, ready, go)
            });
            let reached = children.each_mut().map(|(_, ready, _)| arrives(ready));
            for (_, _, go) in &mut children {
                go.write_all(if allow_publication {
                    b"go\n"
                } else {
                    b"fail\n"
                })
                .unwrap();
            }
            let results = children.map(|(child, _ready, _go)| child.wait_with_output().unwrap());
            assert_eq!(reached, [true, true], "{results:?}");

            let successes = results
                .iter()
                .filter(|output| output.status.success())
                .count();
            assert_eq!(successes, usize::from(allow_publication), "{results:?}");
            for output in results
                .into_iter()
                .filter(|output| !output.status.success())
            {
                failed(
                    output,
                    if allow_publication {
                        "already exists"
                    } else {
                        "fixture preparation failed"
                    },
                );
            }
            assert_eq!(home.join(".git/HEAD").is_file(), allow_publication);
            assert_eq!(fs::read_to_string(home.join(".keep")).unwrap(), "original");
            assert_eq!(fs::read_dir(home).unwrap().count(), 1 + successes);
        }
    }
}
