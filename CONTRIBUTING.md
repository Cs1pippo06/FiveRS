# Contributing

Thank you for helping. This repository holds the open parts of FiveRS: the SDK (`sdk/`), `cargo fivers` and `native-gen` (`tools/`), the examples, the benchmarks and the documentation. The server runtime is distributed as a binary in the [releases](https://github.com/Cs1pippo06/FiveRS/releases); bugs in it are welcome as issues here.

## Where to start

- **A bug:** open an [issue](https://github.com/Cs1pippo06/FiveRS/issues) with the FiveRS version, the FXServer build, the smallest resource that shows the bug and the server console output. Remove license keys and passwords first.
- **A question:** ask on the [Discord server](https://discord.gg/nQubfkTcus) or in an issue.
- **A change:** for anything larger than a fix, open an issue first, so we agree on the approach before you write it.
- **The documentation:** the pages are in `docs/`; a fix there is as welcome as one in the code.

## Building

You need Rust (the version in `rust-toolchain.toml` is installed on first use, with the `wasm32-wasip1` target) and, for the documentation site, Node.js 20 or newer.

```sh
cargo build --workspace
cargo build -p cargo-fivers
./target/debug/cargo-fivers build -p example-hello --out target/resources
```

## Before a pull request

CI runs these on Windows and Linux; run them first:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --target wasm32-wasip1 -p fivers -p fivers-sys -- -D warnings
cargo test --workspace
python tools/check-doc-examples.py
```

`check-doc-examples.py` compiles every Rust example of the documentation, so a change of the API needs the pages that use it changed too. For the site:

```sh
cd website
npm ci
npm run build
```

The build fails on broken links.

## Generated files

`sdk/fivers/src/natives/`, `sdk/fivers/src/raw/` and `docs/natives/` are written by `native-gen` from the native declarations of a checkout of the FiveM sources. Change the generator, not the files:

```sh
cargo run -p native-gen -- --fivem <path to the FiveM sources> --reference docs/natives
```

## Style

- Match the code around your change: the same naming, error handling and comments.
- Public items have documentation that says what they do for a script author.
- Documentation and comments are in English, in short plain sentences.
- One topic per pull request, with a description of what changes and why.

## License

By contributing, you agree that your contribution is licensed under MIT OR Apache-2.0, as the rest of this repository.
