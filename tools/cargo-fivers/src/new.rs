//! `cargo fivers new`: a script crate to start from.

use std::fs;
use std::path::{Path, PathBuf};

use crate::check_name;

#[derive(Debug, PartialEq)]
pub struct Options {
    /// The directory to create.
    pub path: PathBuf,
    pub name: Option<String>,
    /// A FiveRS checkout, or its `sdk/fivers` folder.
    pub sdk_path: Option<PathBuf>,
    /// A client script, which runs in the game.
    pub client: bool,
}

/// `{name}` and `{fivers}` are replaced with the crate name and the
/// dependency on fivers.
const CARGO_TOML: &str = r#"[package]
name = "{name}"
version = "0.1.0"
edition = "2021"
publish = false

# A script is a WebAssembly module: `cargo fivers build` compiles it for
# wasm32-wasip1 and puts it in a resource folder.
[lib]
crate-type = ["cdylib"]

[dependencies]
{fivers}
{side}
[profile.release]
opt-level = 3
lto = true
panic = "abort"
# Keeps the name section, so backtraces show function names.
strip = "debuginfo"
"#;

const LIB_RS: &str = r#"//! The FiveRS script {name}.

use fivers::natives::server as natives;

#[fivers::main]
fn main() {
    let resource = natives::get_current_resource_name().unwrap_or_default();
    println!("{resource} started");
}

/// From Lua: `TriggerEvent('{name}:hello', 'world')`.
#[fivers::event("{name}:hello")]
fn hello(who: String) {
    println!("hello {who}");
}
"#;

/// The script of `cargo fivers new --client`.
const CLIENT_LIB_RS: &str = r#"//! The FiveRS client script {name}: it runs in the game.

use fivers::natives::client as natives;
use fivers::prelude::*;

#[fivers::main]
fn main() {
    commands::register_command("{name}", false, || {
        let pos = natives::get_entity_coords(natives::player_ped_id(), true);
        println!("You are at {:.1} {:.1} {:.1}", pos.x, pos.y, pos.z);
    })
    .expect("registering the command");
    println!("{name} is running in the game: type /{name} in the F8 console");
}
"#;

/// The part of Cargo.toml that makes a client script: `cargo fivers build`
/// reads the side from it.
const CLIENT_METADATA: &str = r#"
# A client script: cargo fivers build writes the client bridge next to the
# module and a manifest that loads it on the game client.
[package.metadata.fivers]
side = "client"
"#;

/// Build settings Cargo.toml cannot hold: the flags of the WebAssembly
/// build, which Cargo reads from `.cargo/config.toml`.
const CARGO_CONFIG: &str = r#"# Flags of the WebAssembly build of this script.
[target.wasm32-wasip1]
# LLVM unrolls more of the small loops that make no calls. The runtime checks
# the deadline of the call once per loop iteration, so a hot loop with fewer
# iterations runs faster; the module grows by about 3%.
rustflags = ["-C", "llvm-args=-unroll-partial-threshold=160"]
"#;

const GITIGNORE: &str = "/target\n";

pub fn run(options: &Options) -> Result<(), String> {
    let name = match &options.name {
        Some(name) => name.clone(),
        None => options
            .path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .ok_or_else(|| format!("{} has no name: pass --name", options.path.display()))?,
    };
    check_name(&name)?;
    // The client natives are a feature of the crate.
    let features = if options.client {
        ", features = [\"client\"]"
    } else {
        ""
    };
    let fivers = match &options.sdk_path {
        Some(sdk) => format!(
            "fivers = {{ path = {}{features} }}",
            toml_string(&sdk_crate(sdk)?)
        ),
        None => format!(
            "fivers = {{ git = {}{features} }}",
            toml_string(env!("CARGO_PKG_REPOSITORY"))
        ),
    };

    let path = &options.path;
    if path.exists() && fs::read_dir(path).map_or(true, |mut dir| dir.next().is_some()) {
        return Err(format!(
            "{} already exists and is not empty",
            path.display()
        ));
    }
    let write = |file: &str, text: &str| {
        let file = path.join(file);
        fs::write(&file, text).map_err(|e| format!("{}: {e}", file.display()))
    };
    for dir in ["src", ".cargo"] {
        fs::create_dir_all(path.join(dir)).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    write(
        "Cargo.toml",
        &CARGO_TOML
            .replace("{name}", &name)
            .replace("{fivers}", &fivers)
            .replace("{side}", if options.client { CLIENT_METADATA } else { "" }),
    )?;
    let lib = if options.client {
        CLIENT_LIB_RS
    } else {
        LIB_RS
    };
    write("src/lib.rs", &lib.replace("{name}", &name))?;
    write(".cargo/config.toml", CARGO_CONFIG)?;
    write(".gitignore", GITIGNORE)?;
    println!(
        "Created the script {name} in {}: build it with `cargo fivers build`",
        path.display()
    );
    Ok(())
}

/// The folder of the fivers crate, absolute and with forward slashes.
fn sdk_crate(sdk: &Path) -> Result<String, String> {
    let checkout = sdk.join("sdk").join("fivers");
    let dir = if checkout.join("Cargo.toml").is_file() {
        checkout
    } else {
        sdk.to_path_buf()
    };
    let manifest = fs::read_to_string(dir.join("Cargo.toml")).unwrap_or_default();
    if !manifest
        .lines()
        .any(|line| line.trim() == r#"name = "fivers""#)
    {
        return Err(format!(
            "{} is neither a FiveRS checkout nor the fivers crate",
            sdk.display()
        ));
    }
    let dir = dir
        .canonicalize()
        .map_err(|e| format!("{}: {e}", dir.display()))?;
    let dir = dir.to_string_lossy().replace('\\', "/");
    // canonicalize gives a verbatim path on Windows, which Cargo reads too,
    // but the plain one is what people write.
    Ok(dir.strip_prefix("//?/").unwrap_or(&dir).to_string())
}

/// A TOML basic string.
fn toml_string(text: &str) -> String {
    let mut quoted = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            c if c.is_control() => quoted.push_str(&format!("\\u{:04X}", c as u32)),
            c => quoted.push(c),
        }
    }
    quoted.push('"');
    quoted
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh directory under the target directory of the tests.
    fn scratch(name: &str) -> PathBuf {
        let dir = crate::test_dir(name);
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    /// The fivers crate of this repository.
    fn repo() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn creates_a_crate() {
        let dir = scratch("new-crate").join("my-script");
        run(&Options {
            path: dir.clone(),
            name: None,
            sdk_path: Some(repo()),
            client: false,
        })
        .unwrap();

        let cargo = fs::read_to_string(dir.join("Cargo.toml")).unwrap();
        assert!(cargo.starts_with("[package]\nname = \"my-script\"\n"));
        assert!(cargo.contains("crate-type = [\"cdylib\"]"));
        let dependency = cargo
            .lines()
            .find(|line| line.starts_with("fivers = "))
            .unwrap();
        assert!(dependency.ends_with("/sdk/fivers\" }"), "{dependency}");
        assert!(!dependency.contains('\\'), "{dependency}");

        let lib = fs::read_to_string(dir.join("src/lib.rs")).unwrap();
        assert!(lib.contains("#[fivers::event(\"my-script:hello\")]"));
        assert!(lib.contains("println!(\"{resource} started\");"));
        assert!(lib.contains("println!(\"hello {who}\");"));
        assert!(cargo.contains("opt-level = 3\n"));
        assert_eq!(
            fs::read_to_string(dir.join(".cargo/config.toml")).unwrap(),
            CARGO_CONFIG
        );
        assert_eq!(
            fs::read_to_string(dir.join(".gitignore")).unwrap(),
            GITIGNORE
        );

        // Not over a crate that is there.
        let again = run(&Options {
            path: dir.clone(),
            name: None,
            sdk_path: None,
            client: false,
        });
        assert!(again.unwrap_err().contains("is not empty"));
    }

    #[test]
    fn creates_a_client_crate() {
        let dir = scratch("new-client").join("my-hud");
        run(&Options {
            path: dir.clone(),
            name: None,
            sdk_path: Some(repo()),
            client: true,
        })
        .unwrap();
        let cargo = fs::read_to_string(dir.join("Cargo.toml")).unwrap();
        let dependency = cargo
            .lines()
            .find(|line| line.starts_with("fivers = "))
            .unwrap();
        assert!(
            dependency.ends_with("/sdk/fivers\", features = [\"client\"] }"),
            "{dependency}"
        );
        assert!(cargo.contains(
            "[package.metadata.fivers]
side = \"client\"
"
        ));
        let lib = fs::read_to_string(dir.join("src/lib.rs")).unwrap();
        assert!(lib.contains("use fivers::natives::client as natives;"));
        assert!(lib.contains("register_command(\"my-hud\""));
    }

    #[test]
    fn the_default_dependency_is_the_repository() {
        let dir = scratch("new-git");
        fs::create_dir_all(&dir).unwrap();
        // An empty directory is fine.
        run(&Options {
            path: dir.clone(),
            name: Some("from_git".into()),
            sdk_path: None,
            client: false,
        })
        .unwrap();
        let cargo = fs::read_to_string(dir.join("Cargo.toml")).unwrap();
        assert!(cargo.contains("name = \"from_git\""));
        assert!(cargo.contains(&format!(
            "fivers = {{ git = \"{}\" }}",
            env!("CARGO_PKG_REPOSITORY")
        )));
    }

    #[test]
    fn the_sdk_path_is_the_checkout_or_the_crate() {
        let crate_dir = sdk_crate(&repo().join("sdk/fivers")).unwrap();
        assert_eq!(sdk_crate(&repo()).unwrap(), crate_dir);
        assert!(sdk_crate(&repo().join("sdk"))
            .unwrap_err()
            .contains("neither a FiveRS checkout nor the fivers crate"));
    }

    #[test]
    fn bad_names() {
        let dir = scratch("new-bad");
        let error = run(&Options {
            path: dir.join("1st"),
            name: None,
            sdk_path: None,
            client: false,
        });
        assert!(error.unwrap_err().contains("`1st` is not a valid name"));
        assert!(!dir.exists());
    }

    #[test]
    fn toml_strings() {
        assert_eq!(toml_string("a"), "\"a\"");
        assert_eq!(toml_string("C:\\a \"b\"\n"), "\"C:\\\\a \\\"b\\\"\\u000A\"");
    }
}
