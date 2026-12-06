---
title: KVP
---

# KVP

The natives of `fivers::natives::server` for the resource KVP. See [Natives](index.md) for how their parameters and results map to Rust.

## DeleteResourceKvp {#delete_resource_kvp}

```rust
fn delete_resource_kvp(key: impl StrArg)
fn try_delete_resource_kvp(key: impl StrArg) -> Result<()>
```

Lua: `DeleteResourceKvp` · Hash: `0x7389B5DF` · [Documentation](https://docs.fivem.net/natives/?_0x7389B5DF)

## DeleteResourceKvpNoSync {#delete_resource_kvp_no_sync}

```rust
fn delete_resource_kvp_no_sync(key: impl StrArg)
fn try_delete_resource_kvp_no_sync(key: impl StrArg) -> Result<()>
```

Lua: `DeleteResourceKvpNoSync` · Hash: `0x4152C90` · [Documentation](https://docs.fivem.net/natives/?_0x4152C90)

## EndFindKvp {#end_find_kvp}

```rust
fn end_find_kvp(handle: i32)
fn try_end_find_kvp(handle: i32) -> Result<()>
```

Lua: `EndFindKvp` · Hash: `0xB3210203` · [Documentation](https://docs.fivem.net/natives/?_0xB3210203)

## FindKvp {#find_kvp}

```rust
fn find_kvp(handle: i32) -> Option<String>
fn try_find_kvp(handle: i32) -> Result<Option<String>>
```

Lua: `FindKvp` · Hash: `0xBD7BEBC5` · [Documentation](https://docs.fivem.net/natives/?_0xBD7BEBC5)

## FlushResourceKvp {#flush_resource_kvp}

```rust
fn flush_resource_kvp()
fn try_flush_resource_kvp() -> Result<()>
```

Lua: `FlushResourceKvp` · Hash: `0xE27C97A0` · [Documentation](https://docs.fivem.net/natives/?_0xE27C97A0)

## GetResourceKvpFloat {#get_resource_kvp_float}

```rust
fn get_resource_kvp_float(key: impl StrArg) -> f32
fn try_get_resource_kvp_float(key: impl StrArg) -> Result<f32>
```

Lua: `GetResourceKvpFloat` · Hash: `0x35BDCEEA` · [Documentation](https://docs.fivem.net/natives/?_0x35BDCEEA)

## GetResourceKvpInt {#get_resource_kvp_int}

```rust
fn get_resource_kvp_int(key: impl StrArg) -> i32
fn try_get_resource_kvp_int(key: impl StrArg) -> Result<i32>
```

Lua: `GetResourceKvpInt` · Hash: `0x557B586A` · [Documentation](https://docs.fivem.net/natives/?_0x557B586A)

## GetResourceKvpString {#get_resource_kvp_string}

```rust
fn get_resource_kvp_string(key: impl StrArg) -> Option<String>
fn try_get_resource_kvp_string(key: impl StrArg) -> Result<Option<String>>
```

Lua: `GetResourceKvpString` · Hash: `0x5240DA5A` · [Documentation](https://docs.fivem.net/natives/?_0x5240DA5A)

## SetResourceKvp {#set_resource_kvp}

```rust
fn set_resource_kvp(key: impl StrArg, value: impl StrArg)
fn try_set_resource_kvp(key: impl StrArg, value: impl StrArg) -> Result<()>
```

Lua: `SetResourceKvp` · Hash: `0x21C7A35B` · [Documentation](https://docs.fivem.net/natives/?_0x21C7A35B)

## SetResourceKvpFloat {#set_resource_kvp_float}

```rust
fn set_resource_kvp_float(key: impl StrArg, value: f32)
fn try_set_resource_kvp_float(key: impl StrArg, value: f32) -> Result<()>
```

Lua: `SetResourceKvpFloat` · Hash: `0x9ADD2938` · [Documentation](https://docs.fivem.net/natives/?_0x9ADD2938)

## SetResourceKvpFloatNoSync {#set_resource_kvp_float_no_sync}

```rust
fn set_resource_kvp_float_no_sync(key: impl StrArg, value: f32)
fn try_set_resource_kvp_float_no_sync(key: impl StrArg, value: f32) -> Result<()>
```

Lua: `SetResourceKvpFloatNoSync` · Hash: `0x3517BFBE` · [Documentation](https://docs.fivem.net/natives/?_0x3517BFBE)

## SetResourceKvpInt {#set_resource_kvp_int}

```rust
fn set_resource_kvp_int(key: impl StrArg, value: i32)
fn try_set_resource_kvp_int(key: impl StrArg, value: i32) -> Result<()>
```

Lua: `SetResourceKvpInt` · Hash: `0x6A2B1E8` · [Documentation](https://docs.fivem.net/natives/?_0x6A2B1E8)

## SetResourceKvpIntNoSync {#set_resource_kvp_int_no_sync}

```rust
fn set_resource_kvp_int_no_sync(key: impl StrArg, value: i32)
fn try_set_resource_kvp_int_no_sync(key: impl StrArg, value: i32) -> Result<()>
```

Lua: `SetResourceKvpIntNoSync` · Hash: `0x26AEB707` · [Documentation](https://docs.fivem.net/natives/?_0x26AEB707)

## SetResourceKvpNoSync {#set_resource_kvp_no_sync}

```rust
fn set_resource_kvp_no_sync(key: impl StrArg, value: impl StrArg)
fn try_set_resource_kvp_no_sync(key: impl StrArg, value: impl StrArg) -> Result<()>
```

Lua: `SetResourceKvpNoSync` · Hash: `0xCF9A2FF` · [Documentation](https://docs.fivem.net/natives/?_0xCF9A2FF)

## StartFindKvp {#start_find_kvp}

```rust
fn start_find_kvp(prefix: impl StrArg) -> i32
fn try_start_find_kvp(prefix: impl StrArg) -> Result<i32>
```

Lua: `StartFindKvp` · Hash: `0xDD379006` · [Documentation](https://docs.fivem.net/natives/?_0xDD379006)
