---
title: Resources
---

# Resources

The natives of `fivers::natives::server` for resources. See [Natives](index.md) for how their parameters and results map to Rust.

## GetCurrentResourceName {#get_current_resource_name}

```rust
fn get_current_resource_name() -> Option<String>
fn try_get_current_resource_name() -> Result<Option<String>>
```

Lua: `GetCurrentResourceName` · Hash: `0xE5E9EBBB` · [Documentation](https://docs.fivem.net/natives/?_0xE5E9EBBB)

## GetInvokingResource {#get_invoking_resource}

```rust
fn get_invoking_resource() -> Option<String>
fn try_get_invoking_resource() -> Result<Option<String>>
```

Lua: `GetInvokingResource` · Hash: `0x4D52FE5B` · [Documentation](https://docs.fivem.net/natives/?_0x4D52FE5B)

## GetNumResourceMetadata {#get_num_resource_metadata}

```rust
fn get_num_resource_metadata(resource_name: impl StrArg, metadata_key: impl StrArg) -> i32
fn try_get_num_resource_metadata(resource_name: impl StrArg, metadata_key: impl StrArg) -> Result<i32>
```

Lua: `GetNumResourceMetadata` · Hash: `0x776E864` · [Documentation](https://docs.fivem.net/natives/?_0x776E864)

## GetNumResources {#get_num_resources}

```rust
fn get_num_resources() -> i32
fn try_get_num_resources() -> Result<i32>
```

Lua: `GetNumResources` · Hash: `0x863F27B` · [Documentation](https://docs.fivem.net/natives/?_0x863F27B)

## GetResourceByFindIndex {#get_resource_by_find_index}

```rust
fn get_resource_by_find_index(find_index: i32) -> Option<String>
fn try_get_resource_by_find_index(find_index: i32) -> Result<Option<String>>
```

Lua: `GetResourceByFindIndex` · Hash: `0x387246B7` · [Documentation](https://docs.fivem.net/natives/?_0x387246B7)

## GetResourceCommands {#get_resource_commands}

```rust
fn get_resource_commands<T: DeserializeOwned>(resource: impl StrArg) -> T
fn try_get_resource_commands<T: DeserializeOwned>(resource: impl StrArg) -> Result<T>
```

Lua: `GetResourceCommands` · Hash: `0x97628584` · [Documentation](https://docs.fivem.net/natives/?_0x97628584)

## GetResourceMetadata {#get_resource_metadata}

```rust
fn get_resource_metadata(resource_name: impl StrArg, metadata_key: impl StrArg, index: i32) -> Option<String>
fn try_get_resource_metadata(resource_name: impl StrArg, metadata_key: impl StrArg, index: i32) -> Result<Option<String>>
```

Lua: `GetResourceMetadata` · Hash: `0x964BAB1D` · [Documentation](https://docs.fivem.net/natives/?_0x964BAB1D)

## GetResourcePath {#get_resource_path}

```rust
fn get_resource_path(resource_name: impl StrArg) -> Option<String>
fn try_get_resource_path(resource_name: impl StrArg) -> Result<Option<String>>
```

Lua: `GetResourcePath` · Hash: `0x61DCF017` · [Documentation](https://docs.fivem.net/natives/?_0x61DCF017)

## GetResourceState {#get_resource_state}

```rust
fn get_resource_state(resource_name: impl StrArg) -> Option<String>
fn try_get_resource_state(resource_name: impl StrArg) -> Result<Option<String>>
```

Lua: `GetResourceState` · Hash: `0x4039B485` · [Documentation](https://docs.fivem.net/natives/?_0x4039B485)

## LoadResourceFile {#load_resource_file}

```rust
fn load_resource_file(resource_name: impl StrArg, file_name: impl StrArg) -> Option<String>
fn try_load_resource_file(resource_name: impl StrArg, file_name: impl StrArg) -> Result<Option<String>>
```

Lua: `LoadResourceFile` · Hash: `0x76A9EE1F` · [Documentation](https://docs.fivem.net/natives/?_0x76A9EE1F)

## RegisterResourceAsEventHandler {#register_resource_as_event_handler}

```rust
fn register_resource_as_event_handler(event_name: impl StrArg)
fn try_register_resource_as_event_handler(event_name: impl StrArg) -> Result<()>
```

Lua: `RegisterResourceAsEventHandler` · Hash: `0xD233A168` · [Documentation](https://docs.fivem.net/natives/?_0xD233A168)

## RegisterResourceAsset {#register_resource_asset}

```rust
fn register_resource_asset(resource_name: impl StrArg, file_name: impl StrArg) -> Option<String>
fn try_register_resource_asset(resource_name: impl StrArg, file_name: impl StrArg) -> Result<Option<String>>
```

Lua: `RegisterResourceAsset` · Hash: `0x9862B266` · [Documentation](https://docs.fivem.net/natives/?_0x9862B266)

## RegisterResourceBuildTaskFactory {#register_resource_build_task_factory}

```rust
fn register_resource_build_task_factory(factory_id: impl StrArg, factory_fn: impl FuncArg)
fn try_register_resource_build_task_factory(factory_id: impl StrArg, factory_fn: impl FuncArg) -> Result<()>
```

Lua: `RegisterResourceBuildTaskFactory` · Hash: `0x285B43CA` · [Documentation](https://docs.fivem.net/natives/?_0x285B43CA)

## SaveResourceFile {#save_resource_file}

```rust
fn save_resource_file(resource_name: impl StrArg, file_name: impl StrArg, data: impl AsRef<[u8]>) -> bool
fn try_save_resource_file(resource_name: impl StrArg, file_name: impl StrArg, data: impl AsRef<[u8]>) -> Result<bool>
```

Lua: `SaveResourceFile` · Hash: `0xA09E7E7B` · [Documentation](https://docs.fivem.net/natives/?_0xA09E7E7B)

## ScanResourceRoot {#scan_resource_root}

```rust
fn scan_resource_root(root_path: impl StrArg, callback: impl FuncArg)
fn try_scan_resource_root(root_path: impl StrArg, callback: impl FuncArg) -> Result<()>
```

Lua: `ScanResourceRoot` · Hash: `0x636F097F` · [Documentation](https://docs.fivem.net/natives/?_0x636F097F)

## ScheduleResourceTick {#schedule_resource_tick}

```rust
fn schedule_resource_tick(resource_name: impl StrArg)
fn try_schedule_resource_tick(resource_name: impl StrArg) -> Result<()>
```

Lua: `ScheduleResourceTick` · Hash: `0xB88A73AD` · [Documentation](https://docs.fivem.net/natives/?_0xB88A73AD)

## StartResource {#start_resource}

```rust
fn start_resource(resource_name: impl StrArg) -> bool
fn try_start_resource(resource_name: impl StrArg) -> Result<bool>
```

Lua: `StartResource` · Hash: `0x29B440DC` · [Documentation](https://docs.fivem.net/natives/?_0x29B440DC)

## StopResource {#stop_resource}

```rust
fn stop_resource(resource_name: impl StrArg) -> bool
fn try_stop_resource(resource_name: impl StrArg) -> Result<bool>
```

Lua: `StopResource` · Hash: `0x21783161` · [Documentation](https://docs.fivem.net/natives/?_0x21783161)
