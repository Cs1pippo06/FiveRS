//! `cargo fivers build`: compiles a script crate for wasm32-wasip1 and puts
//! the module in a resource folder with its fxmanifest.lua, and for a client
//! script the client bridge that runs it in the game's JS runtime.

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;

use crate::{check_name, wasm};

const TARGET: &str = "wasm32-wasip1";
/// The name of the module in the resource folder.
const SCRIPT: &str = "script.wasm";
/// The client bridge: runs the module in the JS runtime of the game client.
const BRIDGE: &str = "fivers-client.js";
const BRIDGE_SOURCE: &str = include_str!("../client/fivers-client.js");

/// Where the script runs: `package.metadata.fivers.side`.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Side {
    Server,
    Client,
}

#[derive(Debug, Default, PartialEq)]
pub struct Options {
    pub package: Option<String>,
    pub manifest_path: Option<PathBuf>,
    pub out: Option<PathBuf>,
    pub debug: bool,
    /// Passed to `cargo build` as they are.
    pub cargo_args: Vec<String>,
}

/// The package to build, as `cargo metadata` describes it.
struct Script {
    name: String,
    version: String,
    description: Option<String>,
    manifest_path: String,
    /// The name of the library target.
    lib: String,
    resource: String,
    side: Side,
}

pub fn run(options: &Options) -> Result<(), String> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());

    let mut command = Command::new(&cargo);
    command.args(["metadata", "--format-version", "1", "--no-deps"]);
    if let Some(manifest) = &options.manifest_path {
        command.arg("--manifest-path").arg(manifest);
    }
    let output = command
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| format!("running cargo metadata: {e}"))?;
    if !output.status.success() {
        return Err("cargo metadata failed".into());
    }
    let metadata: Value = serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("reading the output of cargo metadata: {e}"))?;

    let manifest = match &options.manifest_path {
        Some(manifest) => manifest.clone(),
        None => find_manifest()?,
    };
    let script = select_package(&metadata, options.package.as_deref(), &manifest)?;
    let package_dir = Path::new(&script.manifest_path)
        .parent()
        .ok_or("the package has no folder")?
        .to_path_buf();
    check_target(&package_dir)?;

    let mut command = Command::new(&cargo);
    command
        .arg("build")
        .arg("--manifest-path")
        .arg(&script.manifest_path)
        .args(["-p", &script.name, "--lib", "--target", TARGET])
        .arg("--message-format=json-render-diagnostics");
    if !options.debug {
        command.arg("--release");
    }
    command.args(&options.cargo_args);
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| format!("running cargo build: {e}"))?;
    let stdout = child.stdout.take().ok_or("cargo build has no output")?;
    let lines = BufReader::new(stdout).lines().map_while(Result::ok);
    let module = find_module(lines, &script);
    let status = child
        .wait()
        .map_err(|e| format!("running cargo build: {e}"))?;
    if !status.success() {
        return Err(format!("cargo build failed for {}", script.name));
    }
    let module = module.ok_or_else(|| format!("cargo build made no module for {}", script.name))?;

    let bytes = fs::read(&module).map_err(|e| format!("{}: {e}", module.display()))?;
    let exports = wasm::export_names(&bytes).map_err(|e| format!("{}: {e}", module.display()))?;
    if !exports.iter().any(|name| name == "fivers_abi_version") {
        return Err(format!(
            "{} does not export fivers_abi_version: it is not a FiveRS script (does the crate \
             depend on fivers?)",
            module.display()
        ));
    }

    let out = match &options.out {
        Some(out) => out.clone(),
        None => metadata["target_directory"]
            .as_str()
            .map(|dir| Path::new(dir).join("fivers"))
            .ok_or("cargo metadata gave no target directory")?,
    };
    let folder = out.join(&script.resource);
    fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let destination = folder.join(SCRIPT);
    fs::write(&destination, &bytes).map_err(|e| format!("{}: {e}", destination.display()))?;

    let own_manifest = package_dir.join("fxmanifest.lua");
    let fxmanifest = if own_manifest.is_file() {
        fs::read_to_string(&own_manifest).map_err(|e| format!("{}: {e}", own_manifest.display()))?
    } else {
        generate_fxmanifest(&script)
    };
    let destination = folder.join("fxmanifest.lua");
    fs::write(&destination, fxmanifest).map_err(|e| format!("{}: {e}", destination.display()))?;
    if script.side == Side::Client {
        let destination = folder.join(BRIDGE);
        fs::write(&destination, BRIDGE_SOURCE)
            .map_err(|e| format!("{}: {e}", destination.display()))?;
    }

    println!(
        "Built the resource {} in {} ({} KiB)",
        script.resource,
        folder.display(),
        bytes.len().div_ceil(1024)
    );
    Ok(())
}

/// The nearest Cargo.toml, from the current directory up, as Cargo looks
/// for it.
fn find_manifest() -> Result<PathBuf, String> {
    let cwd = std::env::current_dir().map_err(|e| format!("the current directory: {e}"))?;
    cwd.ancestors()
        .map(|dir| dir.join("Cargo.toml"))
        .find(|manifest| manifest.is_file())
        .ok_or_else(|| format!("no Cargo.toml in {} or above", cwd.display()))
}

/// The package given with `-p`, or the one of `manifest`.
fn select_package(metadata: &Value, name: Option<&str>, manifest: &Path) -> Result<Script, String> {
    let packages = metadata["packages"]
        .as_array()
        .ok_or("cargo metadata listed no packages")?;
    let package = match name {
        Some(name) => packages
            .iter()
            .find(|package| package["name"] == name)
            .ok_or_else(|| {
                let names: Vec<_> = packages
                    .iter()
                    .filter_map(|package| package["name"].as_str())
                    .collect();
                format!(
                    "no package {name} in the workspace (it has {})",
                    names.join(", ")
                )
            })?,
        None => {
            let manifest = canonical(manifest);
            packages
                .iter()
                .find(|package| {
                    package["manifest_path"]
                        .as_str()
                        .is_some_and(|path| canonical(Path::new(path)) == manifest)
                })
                .ok_or_else(|| {
                    format!(
                        "{} is a workspace: choose the script with -p",
                        manifest.display()
                    )
                })?
        }
    };

    let text = |field: &str| package[field].as_str().map(str::to_string);
    let name = text("name").ok_or("a package has no name")?;
    let lib = package["targets"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|target| {
            target["crate_types"]
                .as_array()
                .is_some_and(|types| types.iter().any(|t| t == "cdylib"))
        })
        .and_then(|target| target["name"].as_str())
        .ok_or_else(|| {
            format!(
                "{name} has no cdylib library: add crate-type = [\"cdylib\"] to its [lib] section"
            )
        })?
        .to_string();
    let resource = match &package["metadata"]["fivers"]["resource"] {
        Value::Null => name.clone(),
        Value::String(resource) => resource.clone(),
        _ => {
            return Err(format!(
                "{name}: package.metadata.fivers.resource must be a string"
            ))
        }
    };
    check_name(&resource)?;
    let side = match &package["metadata"]["fivers"]["side"] {
        Value::Null => Side::Server,
        Value::String(side) if side == "server" => Side::Server,
        Value::String(side) if side == "client" => Side::Client,
        _ => {
            return Err(format!(
                "{name}: package.metadata.fivers.side must be \"server\" or \"client\""
            ))
        }
    };
    Ok(Script {
        side,
        version: text("version").unwrap_or_default(),
        description: text("description").filter(|d| !d.is_empty()),
        manifest_path: text("manifest_path").ok_or("a package has no manifest path")?,
        lib,
        resource,
        name,
    })
}

fn canonical(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

/// Fails early, with the fix, when the wasm32-wasip1 target is missing.
fn check_target(package_dir: &Path) -> Result<(), String> {
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    // The toolchain can depend on the folder (rust-toolchain.toml).
    let output = Command::new(rustc)
        .args(["--print", "sysroot"])
        .current_dir(package_dir)
        .output();
    let Ok(output) = output else {
        // Cargo reports it with its own words.
        return Ok(());
    };
    let sysroot = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if output.status.success()
        && !sysroot.is_empty()
        && !Path::new(&sysroot)
            .join("lib")
            .join("rustlib")
            .join(TARGET)
            .is_dir()
    {
        return Err(format!(
            "the {TARGET} target is not installed: run `rustup target add {TARGET}`"
        ));
    }
    Ok(())
}

/// The module in the messages of `cargo build --message-format=json`.
fn find_module(lines: impl Iterator<Item = String>, script: &Script) -> Option<PathBuf> {
    let mut module = None;
    for line in lines {
        let Ok(message) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if message["reason"] != "compiler-artifact"
            || message["manifest_path"] != script.manifest_path.as_str()
            || message["target"]["name"] != script.lib.as_str()
        {
            continue;
        }
        let wasm = message["filenames"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .find(|file| file.ends_with(".wasm"));
        if let Some(wasm) = wasm {
            module = Some(PathBuf::from(wasm));
        }
    }
    module
}

fn generate_fxmanifest(script: &Script) -> String {
    // Client natives belong to a game: the bridge is tested with FiveM.
    let game = match script.side {
        Side::Server => "common",
        Side::Client => "gta5",
    };
    let mut text = format!(
        "-- Written by cargo fivers build for the package {}.\n\
         fx_version 'cerulean'\n\
         game '{game}'\n\n",
        script.name
    );
    if let Some(description) = &script.description {
        text.push_str(&format!("description {}\n", lua_string(description)));
    }
    text.push_str(&format!("version {}\n\n", lua_string(&script.version)));
    match script.side {
        Side::Server => text.push_str(&format!("server_script '{SCRIPT}'\n")),
        Side::Client => text.push_str(&format!(
            "fivers_client_script '{SCRIPT}'\n\
             client_script '{BRIDGE}'\n\
             files {{ '{SCRIPT}' }}\n"
        )),
    }
    text
}

/// A Lua string literal.
fn lua_string(text: &str) -> String {
    let mut quoted = String::from("'");
    for c in text.chars() {
        match c {
            '\'' => quoted.push_str("\\'"),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            c if c.is_control() => quoted.push_str(&format!("\\{}", c as u32)),
            c => quoted.push(c),
        }
    }
    quoted.push('\'');
    quoted
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn metadata(dir: &Path) -> Value {
        let manifest = |name: &str| dir.join(name).join("Cargo.toml");
        json!({
            "target_directory": dir.join("target"),
            "packages": [
                {
                    "name": "script",
                    "version": "1.2.0",
                    "description": "A 'quoted' script",
                    "manifest_path": manifest("script"),
                    "targets": [
                        { "name": "script", "kind": ["cdylib", "rlib"], "crate_types": ["cdylib", "rlib"] }
                    ],
                    "metadata": null
                },
                {
                    "name": "renamed",
                    "version": "0.1.0",
                    "description": null,
                    "manifest_path": manifest("renamed"),
                    "targets": [
                        { "name": "renamed_lib", "kind": ["cdylib"], "crate_types": ["cdylib"] },
                        { "name": "tool", "kind": ["bin"], "crate_types": ["bin"] }
                    ],
                    "metadata": { "fivers": { "resource": "my-resource" } }
                },
                {
                    "name": "tool",
                    "version": "0.1.0",
                    "manifest_path": manifest("tool"),
                    "targets": [{ "name": "tool", "kind": ["bin"], "crate_types": ["bin"] }]
                },
                {
                    "name": "bad",
                    "version": "0.1.0",
                    "manifest_path": manifest("bad"),
                    "targets": [{ "name": "bad", "kind": ["cdylib"], "crate_types": ["cdylib"] }],
                    "metadata": { "fivers": { "resource": "a/b" } }
                },
                {
                    "name": "hud",
                    "version": "0.2.0",
                    "manifest_path": manifest("hud"),
                    "targets": [{ "name": "hud", "kind": ["cdylib"], "crate_types": ["cdylib"] }],
                    "metadata": { "fivers": { "side": "client" } }
                },
                {
                    "name": "sideways",
                    "version": "0.1.0",
                    "manifest_path": manifest("sideways"),
                    "targets": [{ "name": "sideways", "kind": ["cdylib"], "crate_types": ["cdylib"] }],
                    "metadata": { "fivers": { "side": "shared" } }
                }
            ]
        })
    }

    fn dir() -> PathBuf {
        crate::test_dir("build-select")
    }

    #[test]
    fn selects_by_name() {
        let metadata = metadata(&dir());
        let workspace = dir().join("Cargo.toml");
        let script = select_package(&metadata, Some("script"), &workspace).unwrap();
        assert_eq!(script.resource, "script");
        assert_eq!(script.lib, "script");
        assert_eq!(script.version, "1.2.0");

        let renamed = select_package(&metadata, Some("renamed"), &workspace).unwrap();
        assert_eq!(renamed.resource, "my-resource");
        assert_eq!(renamed.lib, "renamed_lib");
        assert_eq!(renamed.description, None);

        let error = select_package(&metadata, Some("nope"), &workspace)
            .err()
            .unwrap();
        assert_eq!(
            error,
            "no package nope in the workspace (it has script, renamed, tool, bad, hud, sideways)"
        );
        let error = select_package(&metadata, Some("tool"), &workspace)
            .err()
            .unwrap();
        assert!(error.starts_with("tool has no cdylib library"), "{error}");
        let error = select_package(&metadata, Some("bad"), &workspace)
            .err()
            .unwrap();
        assert!(error.contains("`a/b` is not a valid name"), "{error}");
        assert_eq!(script.side, Side::Server);
        let hud = select_package(&metadata, Some("hud"), &workspace).unwrap();
        assert_eq!(hud.side, Side::Client);
        let error = select_package(&metadata, Some("sideways"), &workspace)
            .err()
            .unwrap();
        assert!(
            error.contains("side must be \"server\" or \"client\""),
            "{error}"
        );
    }

    #[test]
    fn selects_by_manifest() {
        let dir = dir();
        let script_dir = dir.join("renamed");
        fs::create_dir_all(&script_dir).unwrap();
        fs::write(script_dir.join("Cargo.toml"), "").unwrap();
        let metadata = metadata(&dir);
        // The path as the user wrote it, which canonicalize makes the same.
        let manifest = script_dir.join("..").join("renamed").join("Cargo.toml");
        let script = select_package(&metadata, None, &manifest).unwrap();
        assert_eq!(script.name, "renamed");

        let error = select_package(&metadata, None, &dir.join("Cargo.toml"))
            .err()
            .unwrap();
        assert!(
            error.ends_with("is a workspace: choose the script with -p"),
            "{error}"
        );
    }

    #[test]
    fn finds_the_module_in_cargo_messages() {
        let metadata = metadata(&dir());
        let script = select_package(&metadata, Some("renamed"), Path::new("")).unwrap();
        let artifact = |manifest: &str, target: &str, files: &[&str]| {
            json!({
                "reason": "compiler-artifact",
                "manifest_path": manifest,
                "target": { "name": target },
                "filenames": files,
            })
            .to_string()
        };
        let lines = vec![
            "not json".to_string(),
            artifact("/dep/Cargo.toml", "renamed_lib", &["/t/dep.wasm"]),
            artifact(&script.manifest_path, "tool", &["/t/tool.wasm"]),
            artifact(
                &script.manifest_path,
                "renamed_lib",
                &["/t/a.rlib", "/t/renamed_lib.wasm"],
            ),
            json!({ "reason": "build-finished", "success": true }).to_string(),
        ];
        assert_eq!(
            find_module(lines.into_iter(), &script),
            Some(PathBuf::from("/t/renamed_lib.wasm"))
        );
        assert_eq!(find_module(std::iter::empty(), &script), None);
    }

    #[test]
    fn writes_an_fxmanifest() {
        let metadata = metadata(&dir());
        let script = select_package(&metadata, Some("script"), Path::new("")).unwrap();
        assert_eq!(
            generate_fxmanifest(&script),
            "-- Written by cargo fivers build for the package script.\n\
             fx_version 'cerulean'\n\
             game 'common'\n\n\
             description 'A \\'quoted\\' script'\n\
             version '1.2.0'\n\n\
             server_script 'script.wasm'\n"
        );
        let renamed = select_package(&metadata, Some("renamed"), Path::new("")).unwrap();
        assert!(!generate_fxmanifest(&renamed).contains("description"));
        let hud = select_package(&metadata, Some("hud"), Path::new("")).unwrap();
        assert_eq!(
            generate_fxmanifest(&hud),
            "-- Written by cargo fivers build for the package hud.\n\
             fx_version 'cerulean'\n\
             game 'gta5'\n\n\
             version '0.2.0'\n\n\
             fivers_client_script 'script.wasm'\n\
             client_script 'fivers-client.js'\n\
             files { 'script.wasm' }\n"
        );
    }

    #[test]
    fn the_bridge_is_built_in() {
        assert!(BRIDGE_SOURCE.contains("fivers_client_script"));
        assert!(BRIDGE_SOURCE.contains("local_offset"));
    }

    #[test]
    fn lua_strings() {
        assert_eq!(lua_string("a\\b\n\r\t"), "'a\\\\b\\n\\r\\9'");
    }
}
