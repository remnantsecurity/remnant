use std::io::ErrorKind;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

struct EmptyCommandEnvironment {
    directory: PathBuf,
}

impl EmptyCommandEnvironment {
    fn new() -> EmptyCommandEnvironment {
        static NEXT_ID: AtomicU64 = AtomicU64::new(0);

        loop {
            let directory = std::env::temp_dir().join(format!(
                "remnant-install-cli-{}-{}",
                std::process::id(),
                NEXT_ID.fetch_add(1, Ordering::Relaxed)
            ));

            match std::fs::create_dir(&directory) {
                Ok(()) => {
                    return EmptyCommandEnvironment {
                        directory: std::fs::canonicalize(&directory)
                            .expect("created test directory should be canonicalizable"),
                    };
                }
                Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
                Err(error) => panic!(
                    "failed to create test directory {}: {error}",
                    directory.display()
                ),
            }
        }
    }

    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_remnant"));
        command
            .env("PATH", &self.directory)
            .current_dir(&self.directory);
        command
    }
}

impl Drop for EmptyCommandEnvironment {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir(&self.directory) {
            eprintln!(
                "failed to remove test directory {}: {error}",
                self.directory.display()
            );
        }
    }
}

#[test]
fn rejects_unsupported_install_arguments_before_npm_starts() {
    let environment = EmptyCommandEnvironment::new();
    let cases: &[(&[&str], &str)] = &[
        (&["install", "--accept-risk"], "unexpected argument"),
        (
            &["install", "husky", "--accept-risk"],
            "unexpected argument",
        ),
        (
            &["install", "--definitely-not-a-remnant-option"],
            "unexpected argument",
        ),
        (&["install", "-g"], "unexpected argument"),
        (
            &["install", "--", "--definitely-not-a-remnant-option"],
            "unsupported install option; only documented Remnant options are accepted",
        ),
        (
            &["install", "--", "-D"],
            "unsupported install option; only documented Remnant options are accepted",
        ),
        (
            &["install", "-"],
            "unsupported install option; only documented Remnant options are accepted",
        ),
    ];

    for (arguments, expected_stderr) in cases {
        let output = environment
            .command()
            .args(*arguments)
            .output()
            .expect("remnant install should run");

        assert_exit_code(&output, 2, arguments);
        assert!(
            output.stdout.is_empty(),
            "stdout should be empty for {arguments:?}"
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains(expected_stderr),
            "stderr for {arguments:?} should contain {expected_stderr:?}; got {stderr}"
        );
        assert!(
            !stderr.contains("`npm` was not found on PATH"),
            "npm lookup should not run for {arguments:?}; got {stderr}"
        );
    }
}

#[test]
fn accepts_package_specs_and_dry_run_in_either_position() {
    let environment = EmptyCommandEnvironment::new();
    let cases: &[&[&str]] = &[
        &["install", "husky"],
        &["install", "--dry-run", "husky"],
        &["install", "husky", "--dry-run"],
    ];

    for arguments in cases {
        let output = environment
            .command()
            .args(*arguments)
            .output()
            .expect("remnant install should run");

        assert_exit_code(&output, 1, arguments);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("error: `npm` was not found on PATH"),
            "stderr for {arguments:?} should report missing npm; got {stderr}"
        );
    }
}

fn assert_exit_code(output: &Output, expected: i32, arguments: &[&str]) {
    assert_eq!(
        output.status.code(),
        Some(expected),
        "unexpected exit status for {arguments:?}; stdout: {}; stderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
