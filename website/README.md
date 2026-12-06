# Documentation site

The FiveRS documentation site, built with [Docusaurus](https://docusaurus.io). The pages are the Markdown files of [`../docs`](../docs); the release notes are in [`releases/`](releases).

```sh
npm ci
npm start          # a local preview at http://localhost:3000/FiveRS/
npm run build      # the static site, in build/
```

The natives reference, `docs/natives`, is written by `native-gen`:

```sh
cargo run -p native-gen -- --fivem <FiveM sources> --reference docs/natives
```

A release freezes the documentation of its version: `npm run docusaurus docs:version <version>`.
