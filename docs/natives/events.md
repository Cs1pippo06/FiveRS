---
title: Events
---

# Events

The natives of `fivers::natives::server` for events. See [Natives](index.md) for how their parameters and results map to Rust.

## CancelEvent {#cancel_event}

```rust
fn cancel_event()
fn try_cancel_event() -> Result<()>
```

Lua: `CancelEvent` · Hash: `0xFA29D35D` · [Documentation](https://docs.fivem.net/natives/?_0xFA29D35D)

## TriggerClientEventInternal {#trigger_client_event_internal}

```rust
fn trigger_client_event_internal(event_name: impl StrArg, event_target: impl StrArg, event_payload: impl AsRef<[u8]>)
fn try_trigger_client_event_internal(event_name: impl StrArg, event_target: impl StrArg, event_payload: impl AsRef<[u8]>) -> Result<()>
```

Lua: `TriggerClientEventInternal` · Hash: `0x2F7A49E6` · [Documentation](https://docs.fivem.net/natives/?_0x2F7A49E6)

## TriggerEventInternal {#trigger_event_internal}

```rust
fn trigger_event_internal(event_name: impl StrArg, event_payload: impl AsRef<[u8]>)
fn try_trigger_event_internal(event_name: impl StrArg, event_payload: impl AsRef<[u8]>) -> Result<()>
```

Lua: `TriggerEventInternal` · Hash: `0x91310870` · [Documentation](https://docs.fivem.net/natives/?_0x91310870)

## TriggerLatentClientEventInternal {#trigger_latent_client_event_internal}

```rust
fn trigger_latent_client_event_internal(event_name: impl StrArg, event_target: impl StrArg, event_payload: impl AsRef<[u8]>, bps: i32)
fn try_trigger_latent_client_event_internal(event_name: impl StrArg, event_target: impl StrArg, event_payload: impl AsRef<[u8]>, bps: i32) -> Result<()>
```

Lua: `TriggerLatentClientEventInternal` · Hash: `0x70B35890` · [Documentation](https://docs.fivem.net/natives/?_0x70B35890)

## WasEventCanceled {#was_event_canceled}

```rust
fn was_event_canceled() -> bool
fn try_was_event_canceled() -> Result<bool>
```

Lua: `WasEventCanceled` · Hash: `0x58382A19` · [Documentation](https://docs.fivem.net/natives/?_0x58382A19)
