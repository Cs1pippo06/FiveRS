# Security policy

## Reporting a vulnerability

Please do not report security problems in public issues or Discord channels.

Report them privately through [GitHub's private vulnerability reporting](https://github.com/Cs1pippo06/FiveRS/security/advisories/new), or in a direct message to a Maintainer on the Discord server. Include the FiveRS version, the FXServer build and the steps or the resource that show the problem.

When the problem is confirmed, a fix is prepared and released, and the report is credited to you if you wish.

## What is in scope

- The server runtime: a module that escapes the sandbox, reads or writes memory outside its own, or crashes or blocks the server despite the limits.
- The SDK and `cargo fivers`.
- The installer.

What a script can do through the natives, as a Lua script can, is not a vulnerability of FiveRS: see [Security](docs/server/security.md) for what the sandbox protects and what it does not.

## Supported versions

Fixes go into the latest release.
