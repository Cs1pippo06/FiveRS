//! `cargo fivers`: creates FiveRS script crates and builds them into
//! resource folders that FXServer can start.
//!
//! ```text
//! cargo fivers new my-script        # a script crate in ./my-script
//! cargo fivers build                # ./target/fivers/my-script/
//! cargo fivers build --out C:/server/resources
//! ```
//!
//! Cargo runs `cargo-fivers fivers <args>` for `cargo fivers <args>`; the
//! tool also accepts being run directly, as `cargo-fivers <args>`.

mod build;
mod new;
mod wasm;

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "\
usage: cargo fivers <command> [options]

commands:
  new <path>     create a script crate in the directory <path>
  build          build a script crate into a resource folder

cargo fivers new <path> [options]
  --name NAME       the crate and resource name (default: the last part of
                    <path>)
  --sdk-path DIR    depend on the fivers crate in DIR (a FiveRS checkout or
                    its sdk/fivers folder) instead of the git repository
  --client          a client script, which runs in the game

cargo fivers build [options] [-- <cargo build arguments>]
  -p, --package NAME     the script crate, in a workspace
  --manifest-path FILE   the Cargo.toml of the crate or its workspace
  --out DIR              where to put the resource folder (default:
                         <target dir>/fivers); the folder is DIR/<resource>
  --debug                build with the dev profile instead of release

  The resource is named after the package, or after `resource` in
  [package.metadata.fivers]. The folder gets script.wasm and an
  fxmanifest.lua, written unless the crate has its own fxmanifest.lua.
";

/// What the command line asks for.
#[derive(Debug, PartialEq)]
enum Command {
    New(new::Options),
    Build(build::Options),
    Help,
}

fn parse_args(args: impl IntoIterator<Item = OsString>) -> Result<Command, String> {
    let mut args = args
        .into_iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .peekable();
    // `cargo fivers` passes the subcommand's name first.
    if args.peek().map(String::as_str) == Some("fivers") {
        args.next();
    }
    let command = match args.next() {
        Some(command) => command,
        None => return Err(USAGE.to_string()),
    };
    match command.as_str() {
        "new" => parse_new(args).map(Command::New),
        "build" => parse_build(args).map(Command::Build),
        "-h" | "--help" | "help" => Ok(Command::Help),
        _ => Err(format!("unknown command {command}\n\n{USAGE}")),
    }
}

/// The value after an option, as in `--out DIR`.
fn value(arg: &str, args: &mut impl Iterator<Item = String>) -> Result<String, String> {
    args.next()
        .ok_or_else(|| format!("{arg} needs a value\n\n{USAGE}"))
}

fn parse_new(mut args: impl Iterator<Item = String>) -> Result<new::Options, String> {
    let mut path = None;
    let mut name = None;
    let mut sdk_path = None;
    let mut client = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--name" => name = Some(value(&arg, &mut args)?),
            "--client" => client = true,
            "--sdk-path" => sdk_path = Some(PathBuf::from(value(&arg, &mut args)?)),
            _ if arg.starts_with('-') => {
                return Err(format!("unknown argument {arg}\n\n{USAGE}"));
            }
            _ if path.is_none() => path = Some(PathBuf::from(arg)),
            _ => return Err(format!("unexpected argument {arg}\n\n{USAGE}")),
        }
    }
    let path = path.ok_or_else(|| format!("new needs the path of the crate\n\n{USAGE}"))?;
    Ok(new::Options {
        path,
        name,
        sdk_path,
        client,
    })
}

fn parse_build(mut args: impl Iterator<Item = String>) -> Result<build::Options, String> {
    let mut options = build::Options::default();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-p" | "--package" => options.package = Some(value(&arg, &mut args)?),
            "--manifest-path" => {
                options.manifest_path = Some(PathBuf::from(value(&arg, &mut args)?));
            }
            "--out" => options.out = Some(PathBuf::from(value(&arg, &mut args)?)),
            "--debug" => options.debug = true,
            "--" => {
                options.cargo_args = args.by_ref().collect();
            }
            _ => return Err(format!("unknown argument {arg}\n\n{USAGE}")),
        }
    }
    Ok(options)
}

fn main() -> ExitCode {
    let result = match parse_args(std::env::args_os().skip(1)) {
        Ok(Command::Help) => {
            print!("{USAGE}");
            Ok(())
        }
        Ok(Command::New(options)) => new::run(&options),
        Ok(Command::Build(options)) => build::run(&options),
        Err(error) => Err(error),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {}", error.trim_end());
            ExitCode::FAILURE
        }
    }
}

/// Checks a crate or resource name: letters, digits, `-` and `_`, starting
/// with a letter. Cargo wants no more for a crate, and the name is also a
/// folder and an FXServer resource name.
fn check_name(name: &str) -> Result<(), String> {
    let mut chars = name.chars();
    let first_ok = chars.next().is_some_and(|c| c.is_ascii_alphabetic());
    if first_ok && chars.all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        Ok(())
    } else {
        Err(format!(
            "`{name}` is not a valid name: use letters, digits, `-` and `_`, starting with a letter"
        ))
    }
}

/// A directory for the files of a test (unit tests get no
/// `CARGO_TARGET_TMPDIR`).
#[cfg(test)]
fn test_dir(name: &str) -> PathBuf {
    std::env::temp_dir().join("cargo-fivers-tests").join(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Command, String> {
        parse_args(args.iter().map(OsString::from))
    }

    #[test]
    fn the_cargo_subcommand_name_is_skipped() {
        let direct = parse(&["build"]).unwrap();
        let from_cargo = parse(&["fivers", "build"]).unwrap();
        assert_eq!(direct, from_cargo);
        assert_eq!(direct, Command::Build(build::Options::default()));
    }

    #[test]
    fn new_takes_a_path_and_options() {
        let command = parse(&["fivers", "new", "a/b", "--name", "c", "--sdk-path", "sdk"]);
        assert_eq!(
            command.unwrap(),
            Command::New(new::Options {
                path: "a/b".into(),
                name: Some("c".into()),
                sdk_path: Some("sdk".into()),
                client: false,
            })
        );
        let command = parse(&["fivers", "new", "hud", "--client"]);
        assert!(matches!(
            command.unwrap(),
            Command::New(new::Options { client: true, .. })
        ));
        assert!(parse(&["new"]).unwrap_err().contains("needs the path"));
        assert!(parse(&["new", "a", "b"])
            .unwrap_err()
            .contains("unexpected argument b"));
        assert!(parse(&["new", "a", "--git"])
            .unwrap_err()
            .contains("unknown argument --git"));
        assert!(parse(&["new", "a", "--name"])
            .unwrap_err()
            .contains("--name needs a value"));
    }

    #[test]
    fn build_passes_what_follows_two_dashes_to_cargo() {
        let command = parse(&[
            "build",
            "-p",
            "x",
            "--out",
            "res",
            "--debug",
            "--manifest-path",
            "w/Cargo.toml",
            "--",
            "--features",
            "--out",
        ]);
        assert_eq!(
            command.unwrap(),
            Command::Build(build::Options {
                package: Some("x".into()),
                manifest_path: Some("w/Cargo.toml".into()),
                out: Some("res".into()),
                debug: true,
                cargo_args: vec!["--features".into(), "--out".into()],
            })
        );
        assert!(parse(&["build", "--release"]).is_err());
    }

    #[test]
    fn commands_and_help() {
        assert_eq!(parse(&["fivers", "--help"]).unwrap(), Command::Help);
        assert_eq!(parse(&[]).unwrap_err(), USAGE);
        assert!(parse(&["run"]).unwrap_err().contains("unknown command run"));
    }

    #[test]
    fn names() {
        for name in ["a", "my-script", "my_script2", "A1"] {
            assert!(check_name(name).is_ok(), "{name}");
        }
        for name in ["", "1a", "-a", "a b", "a/b", "a.b", "à"] {
            assert!(check_name(name).is_err(), "{name}");
        }
    }
}
