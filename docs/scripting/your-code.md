---
title: Who can read your code
---

# Who can read your code

A Rust script reaches the server as a compiled WebAssembly module, `script.wasm`, never as Rust source. This page shows what someone who has that file can and cannot get from it, and how to keep more of it to yourself.

## Server scripts stay on the server

A server script's module stays on the server: FXServer sends players only the files of the resource that are meant for the client, as it does for Lua server scripts. Players cannot download it.

The people who have the module are those who get the resource: other server owners, if you give or sell it. That is where Rust differs from Lua and JS: a Lua resource is its source, and the owner can read and change every line; a Rust resource is a compiled module, and the source stays with you.

## What the module keeps, and what it loses

Take this script:

```rust
use fivers::prelude::*;

/// The secret we want to "protect".
const SECRET_PASSWORD: &str = "MyServerSecret2026";

/// /login <password>: says if the password is right.
#[fivers::command("login")]
fn login(source: i32, args: Vec<String>) -> Result<()> {
    let given = args.into_iter().next().unwrap_or_default();
    if given == SECRET_PASSWORD {
        println!("player {source}: access granted");
    } else {
        println!("player {source}: wrong password");
    }
    Ok(())
}
```

Opened in a text editor, its `script.wasm` is mostly unreadable bytes, with a few names of the interface:

```text
.asm........`...`......`.....`....`......`..`.....`....`.~......`..~...`
.......`..~~..`........`........`..|....`..|...`...`..|`..~~~~....
.fivers.canonicalize_ref...fivers.ret_read...fivers.invoke...wasi_snapshot_preview1
random_get...fivers.ret_set...wasi_snapshot_preview1.environ_get...
```

Compiling removes what makes the source readable, and nothing can bring it back:

- the names of variables and constants, such as `given` and `SECRET_PASSWORD`;
- comments, types, structs, traits and the layout of files and modules;
- the shape of the code: the compiler inlines functions, merges and removes code, and turns loops and comparisons into other instructions.

No tool turns a module back into the Rust it was built from.

What stays:

- **Text the script prints or sends**, such as `access granted` and `wrong password`, in plain text.
- **Constants, in another form.** The comparison with `SECRET_PASSWORD` was compiled into a few 8-byte integers, so the password is not in the file as text, but its bytes are.
- **The interface**: the names of commands, events and exports, such as `login`, which the server needs, and the imports of the runtime.
- **Function names**, by default: `cargo fivers new` keeps the module's name section, so that errors show a backtrace with names. The module above holds the name of `login`, as `demo::login`.
- **File paths of panic messages.** A panic reports the file and line where it happened, so the module holds the paths of the source files of the SDK and of the crates it uses, as they were on the machine that built it: with a path dependency or a git checkout, they start with your user folder.

With tools such as `wasm2wat`, which writes the module as text, or a decompiler, someone who knows what they are doing can follow what a function does, as with any compiled program. It takes time and skill; copying or changing a Lua script does not.

## Keeping more to yourself

**Remove the function names.** In `Cargo.toml`, `strip = true` instead of `strip = "debuginfo"`:

```toml
[profile.release]
strip = true
```

The module then has no name section. It runs the same, and is smaller; the backtraces of its errors lose the function names.

**Remove your user folder from the paths.** Add `--remap-path-prefix` to the flags of `.cargo/config.toml`, with your user folder:

```toml
[target.wasm32-wasip1]
rustflags = [
    "-C", "llvm-args=-unroll-partial-threshold=160",
    "--remap-path-prefix", 'C:\Users\you=~',
]
```

On Linux or macOS, `'/home/you=~'`. The paths then start with `~`. Cargo reads `.cargo/config.toml` from the folder it runs in, so run `cargo fivers build` in the crate's folder; flags in the `RUSTFLAGS` environment variable replace these ([build settings](../reference/cargo-fivers.md#build-settings)).

## Secrets

A module hides how a script is written, not the data inside it. Do not put a password, an API key or a token in a module that others get:

- **In a client script, never.** Its module is sent to every player, like a Lua or JS client script ([client scripts](../client/bridge.md#differences-from-the-server)), and the script must be able to read the secret to use it.
- **In a server script you give to others**, read it from a convar that each owner sets in `server.cfg`, with `get_convar` ([convars](kvp-and-files.md#convars)), instead of a constant: each server then has its own, and none is in the module.

## Compared with Lua and JS

| | Lua and JS | Rust |
|---|---|---|
| What a server owner who gets the resource has | the source | a compiled module |
| Names, comments, structure | all of it | none, but function names unless `strip = true` |
| Text and constants | in plain text | text in plain text, constants as bytes |
| Changing the script | edit the file | build it from the source, which they do not have, or patch the compiled module |
| What a player gets of a server script | nothing | nothing |
| What a player gets of a client script | the source | the compiled module |

A compiled module is not encryption: it makes the code much harder to read and to change, and the source stays with you, but whoever has the file can still study it.
