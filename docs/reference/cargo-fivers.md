---
title: cargo fivers
---

# `cargo fivers`

`cargo fivers` creates and builds script crates. Install it with:

```sh
cargo install --git https://github.com/Cs1pippo06/FiveRS cargo-fivers
```

It is a Cargo subcommand, so `cargo fivers <command>` and `cargo-fivers <command>` do the same.

## `cargo fivers new`

```text
cargo fivers new <path> [--name NAME] [--sdk-path DIR] [--client]
```

Creates a script crate in the directory `<path>`, which must not exist or be empty: `Cargo.toml`, `src/lib.rs`, `.cargo/config.toml` and `.gitignore`. See [Your first script](../scripting/getting-started.md) for what they hold.

| Option | Meaning |
|---|---|
| `--name NAME` | The crate and resource name. Default: the last part of `<path>`. |
| `--sdk-path DIR` | Depend on the `fivers` crate in `DIR`, a checkout of this repository or its `sdk/fivers` folder, instead of the git repository. |
| `--client` | A [client script](../client/bridge.md), which runs in the game: the `client` feature of `fivers` and `side = "client"` in `Cargo.toml`, and a script that uses the client natives. |

## `cargo fivers build`

```text
cargo fivers build [options] [-- <cargo build arguments>]
```

Builds the crate for `wasm32-wasip1` in release mode and writes the resource folder: `script.wasm`, and `fxmanifest.lua` unless the crate has its own. See [Resources and fxmanifest](../scripting/resources.md).

| Option | Meaning |
|---|---|
| `-p`, `--package NAME` | The script crate, in a workspace. |
| `--manifest-path FILE` | The `Cargo.toml` of the crate or of its workspace. Default: the nearest one, from the current directory up. |
| `--out DIR` | Where to put the resource folder. Default: `<target dir>/fivers`. The folder is `DIR/<resource>`. |
| `--debug` | Build with the dev profile instead of release. |
| `-- ...` | Anything after `--` goes to `cargo build`, such as `--features` or `--locked`. |

It checks that the module exports `fivers_abi_version`, so a crate that does not depend on `fivers` fails here instead of on the server.

## `Cargo.toml` settings

```toml
[package.metadata.fivers]
# The resource name, when it should differ from the package name.
resource = "city-shop"
```

The package's `version` and `description` go into the generated manifest.

## Build settings

A crate that `cargo fivers new` makes is built for speed. Its `Cargo.toml` has:

```toml
[profile.release]
opt-level = 3
lto = true
panic = "abort"
strip = "debuginfo"
```

and its `.cargo/config.toml` the flags of the WebAssembly build:

```toml
[target.wasm32-wasip1]
rustflags = [
    "-C", "llvm-args=-unroll-partial-threshold=160",
    "-C", "llvm-args=-inline-threshold=1000",
]
```

The runtime checks the deadline of a call (`wasm_callTimeoutMs`, see [Configuration](../server/configuration.md)) once per loop iteration and on entry to every function. The two flags make LLVM unroll more of the small loops that make no calls and inline more of the small functions, such as those of `format!`, so that code checks less often. CPU-bound code runs up to twice as fast; the module grows by about half, which costs nothing on restarts.

Crates made before 0.9.2 have `opt-level = "s"` and no `.cargo/config.toml`. To give one the same speed, set `opt-level = 3` and copy the file above into its folder. Flags in the `RUSTFLAGS` environment variable replace those of `.cargo/config.toml`, as always with Cargo.
