---
title: FAQ
---

# FAQ

## Do I need to know Rust?

To write scripts, yes; to run them, no. A server owner installs the runtime once and runs Rust resources like any others. [From Lua to Rust](../from-lua.md) helps Lua scripters take the step.

## Can Rust and Lua resources work together?

Yes. They call each other through exports, events, function references and state bags, exactly as Lua and JS resources do, and one resource can hold a Rust module and Lua scripts together. See [Resources and fxmanifest](../scripting/resources.md#lua-and-js-next-to-the-module).

## How fast is it?

It depends on what the script does. On the same server, timed in turns ([Performance](../performance.md)):

- logic and data, such as sorting, searching and distance checks, run about **16 times faster** than in Lua;
- events, exports, msgpack and JSON run about **twice as fast** as in Lua;
- a single native call costs **more** than in Lua, about 2 to 3 times, because its arguments cross the sandbox.

A script that does real work between native calls gains the most. A script that only forwards one native call per event gains little.

## Is it safe to run Rust resources from others?

A Rust script can do on the server what a Lua script can: call every server native, change players and entities, and use the files of its resource. Install a Rust resource only if you would install the same resource written in Lua. What the sandbox adds is protection of the server process itself: a buggy or hostile module cannot crash the server or read its memory. See [Security](../server/security.md).

## Does it work on the client?

Not yet. The client runtime is planned after 1.0. Lua and JS client scripts can live in the same resource as a Rust server script.

## Does it work on Linux?

Not yet: Linux servers come before 1.0. A script built on any platform will run there unchanged.

## Can I use crates from crates.io?

Yes, if they build for `wasm32-wasip1` and need no threads, files or sockets: the script reaches the server only through the SDK. `serde_json` is used by the examples.

## Why is my script not starting?

See [Troubleshooting](../server/troubleshooting.md#a-resource-does-not-start). The error is printed on the console when the resource starts.

## Does FiveRS replace Lua?

No. It adds a language next to Lua, JS and C#. Use it where its types, speed and tooling help, and keep Lua where it serves you well.

## Is FiveRS part of FiveM?

No. FiveRS is an independent project, not affiliated with or endorsed by Cfx.re or Rockstar Games.
