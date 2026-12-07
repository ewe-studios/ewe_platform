use clap::{error::ErrorKind, Parser};
use foundation_sandbox::cli::install::{InstallArgs, InstallDriver};

#[derive(Parser)]
struct Command {
    #[command(flatten)]
    install: InstallArgs,
}

#[test]
fn install_help_lists_local_and_remote_checks() {
    let error = match Command::try_parse_from(["install", "--help"]) {
        Ok(_) => panic!("help must exit before the installer can run"),
        Err(error) => error,
    };
    assert_eq!(error.kind(), ErrorKind::DisplayHelp);
    for flag in ["--driver", "--check", "--demo", "--connect", "--token-file"] {
        assert!(error.to_string().contains(flag), "missing {flag}");
    }
}

#[test]
fn install_accepts_both_libkrun_spellings() {
    for driver in ["krun", "libkrun"] {
        let parsed = Command::try_parse_from(["install", "--driver", driver])
            .expect("the driver alias parses");
        assert_eq!(parsed.install.driver, Some(InstallDriver::Krun));
    }
}

#[test]
fn install_rejects_remote_and_local_package_selection() {
    let args = ["install", "--connect", "tcp:localhost:5000", "--demo"];
    let error = match Command::try_parse_from(args) {
        Ok(_) => panic!("the local and remote choices must conflict"),
        Err(error) => error,
    };
    assert_eq!(error.kind(), ErrorKind::ArgumentConflict);
}

#[cfg(unix)]
mod artifact;
