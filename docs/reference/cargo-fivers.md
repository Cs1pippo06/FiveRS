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
cargo fivers new <path> [--name NAME] [--sdk-path DIR]
```

Creates a script crate in the directory `<path>`, which must not exist or be empty: `Cargo.toml`, `src/lib.rs` and `.gitignore`. See [Your first script](../scripting/getting-started.md) for what they hold.

| Option | Meaning |
|---|---|
| `--name NAME` | The crate and resource name. Default: the last part of `<path>`. |
| `--sdk-path DIR` | Depend on the `fivers` crate in `DIR`, a checkout of this repository or its `sdk/fivers` folder, instead of the git repository. |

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
