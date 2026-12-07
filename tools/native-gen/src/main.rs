//! Writes `sdk/fivers/src/natives/server.rs` and `client.rs`, and the Lua
//! names of `sdk/fivers/src/raw/server.rs` and `client.rs`, from the native
//! declarations of the Cfx.re sources.
//!
//! The official codegen (`ext/natives/codegen.lua` of the FiveM sources)
//! reads the declarations and selects the natives of an API set, as for the
//! Lua, JS and C# outputs. `codegen_out_fivers.lua` makes it print them as
//! JSON, which this tool turns into Rust.
//!
//! ```text
//! cargo run -p native-gen                  # write the server wrappers
//! cargo run -p native-gen -- --apiset client  # write the client wrappers
//! cargo run -p native-gen -- --check       # fail if they are out of date
//! cargo run -p native-gen -- --json f.json # use JSON printed before
//! ```
//!
//! The game is FiveM unless `--game` names another one: the server
//! natives are the same file of declarations for every game, the game only
//! adds its own declarations.

mod gen;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const USAGE: &str = "\
usage: native-gen [options]

  --apiset SET  the natives to write: server (the default) or client
  --fivem DIR   the FiveM sources (default: external/fivem)
  --game GAME   the game of the natives: gta5 (FiveM, the default) or rdr3
                (RedM)
  --lua EXE     Lua 5.3 (default: ext/natives/lua53.exe of the sources on
                Windows, lua5.3 elsewhere)
  --json FILE   read the JSON of codegen_out_fivers.lua from FILE instead
                of running the codegen
  --out DIR     where to write <set>.rs (default: sdk/fivers/src/natives)
  --raw DIR     where to write the <set>.rs of the Lua names (default:
                sdk/fivers/src/raw)
  --reference DIR
                also write the reference pages of the documentation site
                into DIR (index.md and a page per namespace); server only
  --check       compare with the files instead of writing them
";

/// A game with its own native declarations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Game {
    Gta5,
    Rdr3,
}

impl Game {
    fn parse(name: &str) -> Option<Game> {
        match name {
            "gta5" | "fivem" => Some(Game::Gta5),
            "rdr3" | "redm" => Some(Game::Rdr3),
            _ => None,
        }
    }

    /// The declarations of the game, relative to `ext/natives`: codegen.lua
    /// tells the game from this name.
    fn declarations(self) -> &'static str {
        match self {
            Game::Gta5 => "inp/natives_global.lua",
            Game::Rdr3 => "inp/natives_rdr3.lua",
        }
    }
}

struct Options {
    apiset: String,
    fivem: PathBuf,
    game: Game,
    lua: Option<PathBuf>,
    json: Option<PathBuf>,
    out: PathBuf,
    raw: PathBuf,
    reference: Option<PathBuf>,
    check: bool,
}

fn parse_args(root: &Path) -> Result<Options, String> {
    let mut options = Options {
        apiset: "server".to_string(),
        fivem: root.join("external").join("fivem"),
        game: Game::Gta5,
        lua: None,
        json: None,
        out: root.join("sdk").join("fivers").join("src").join("natives"),
        raw: root.join("sdk").join("fivers").join("src").join("raw"),
        reference: None,
        check: false,
    };
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        let arg = arg.to_string_lossy().into_owned();
        let mut value = || {
            args.next()
                .map(PathBuf::from)
                .ok_or_else(|| format!("{arg} needs a value\n\n{USAGE}"))
        };
        match arg.as_str() {
            "--apiset" => {
                let set = value()?.to_string_lossy().into_owned();
                if set != "server" && set != "client" {
                    return Err(format!(
                        "unknown API set {set}

{USAGE}"
                    ));
                }
                options.apiset = set;
            }
            "--fivem" => options.fivem = value()?,
            "--game" => {
                let name = value()?;
                let name = name.to_string_lossy();
                options.game =
                    Game::parse(&name).ok_or_else(|| format!("unknown game {name}\n\n{USAGE}"))?;
            }
            "--lua" => options.lua = Some(value()?),
            "--json" => options.json = Some(value()?),
            "--out" => options.out = value()?,
            "--raw" => options.raw = value()?,
            "--reference" => options.reference = Some(value()?),
            "--check" => options.check = true,
            "-h" | "--help" => return Err(USAGE.to_string()),
            _ => return Err(format!("unknown argument {arg}\n\n{USAGE}")),
        }
    }
    Ok(options)
}

/// Runs the official codegen with the output format of this tool.
fn run_codegen(options: &Options, apiset: &str) -> Result<String, String> {
    let natives = options.fivem.join("ext").join("natives");
    if !natives.join("codegen.lua").is_file() {
        return Err(format!(
            "{} has no codegen.lua: pass --fivem with the FiveM sources",
            natives.display()
        ));
    }
    let lua = options.lua.clone().unwrap_or_else(|| {
        if cfg!(windows) {
            natives.join("lua53.exe")
        } else {
            PathBuf::from("lua5.3")
        }
    });
    let format = Path::new(env!("CARGO_MANIFEST_DIR")).join("codegen_out_fivers.lua");
    let format = format
        .canonicalize()
        .map_err(|e| format!("{}: {e}", format.display()))?;
    // A plain path, with forward slashes, that Lua reads as it is.
    let format = format.to_string_lossy().replace('\\', "/");
    let format = format.strip_prefix("//?/").unwrap_or(&format);

    // codegen.lua loads `codegen_out_<name>.lua` from its directory with
    // dofile: the format of this tool is loaded from here instead, so the
    // sources are left as they are.
    let hook = format!(
        "local load = dofile \
         dofile = function(f) \
           if f == 'codegen_out_fivers.lua' then return load([==[{format}]==]) end \
           return load(f) \
         end"
    );
    let output = Command::new(&lua)
        .current_dir(&natives)
        .args([
            "-e",
            &hook,
            "codegen.lua",
            options.game.declarations(),
            "fivers",
            apiset,
        ])
        .output()
        .map_err(|e| format!("cannot run {}: {e} (pass --lua)", lua.display()))?;
    if !output.status.success() {
        return Err(format!(
            "the codegen failed ({}):\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    String::from_utf8(output.stdout).map_err(|e| format!("the codegen output: {e}"))
}

fn run() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let options = parse_args(&root)?;
    let apiset = options.apiset.as_str();
    if apiset == "client" && options.reference.is_some() {
        return Err("--reference writes the server natives only".to_string());
    }

    let json = match &options.json {
        Some(path) => {
            std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?
        }
        None => run_codegen(&options, apiset)?,
    };
    let mut doc: gen::Document =
        serde_json::from_str(&json).map_err(|e| format!("the codegen JSON: {e}"))?;
    gen::resolve_collisions(&mut doc);
    if doc.apiset != apiset {
        return Err(format!("the JSON is for the {} API set", doc.apiset));
    }
    let mut files = vec![
        (
            options.out.join(format!("{apiset}.rs")),
            if apiset == "client" {
                gen::generate_client(&doc)?
            } else {
                gen::generate(&doc)?
            },
        ),
        (
            options.raw.join(format!("{apiset}.rs")),
            gen::generate_raw(&doc)?,
        ),
    ];
    if let Some(dir) = &options.reference {
        if !options.check {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        for (name, page) in gen::reference(&doc)? {
            files.push((dir.join(name), page));
        }
    }
    for (path, code) in &files {
        if options.check {
            let current = std::fs::read_to_string(path).unwrap_or_default();
            // Git may check the file out with CRLF line ends.
            if current.replace("\r\n", "\n") != *code {
                return Err(format!(
                    "{} is out of date: run cargo run -p native-gen",
                    path.display()
                ));
            }
            println!(
                "{} is up to date ({} natives)",
                path.display(),
                doc.natives.len()
            );
        } else {
            std::fs::write(path, code).map_err(|e| format!("{}: {e}", path.display()))?;
            println!("wrote {} ({} natives)", path.display(), doc.natives.len());
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("native-gen: {message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Game;

    #[test]
    fn games() {
        assert_eq!(Game::parse("gta5"), Some(Game::Gta5));
        assert_eq!(Game::parse("fivem"), Some(Game::Gta5));
        assert_eq!(Game::parse("rdr3"), Some(Game::Rdr3));
        assert_eq!(Game::parse("redm"), Some(Game::Rdr3));
        assert_eq!(Game::parse("ny"), None);
        // codegen.lua tells the game from the name of the declarations.
        assert!(!Game::Gta5.declarations().contains("rdr3"));
        assert!(Game::Rdr3.declarations().contains("rdr3"));
    }
}
