---
title: Blips
---

# Blips

The natives of `fivers::natives::server` for blips. See [Natives](index.md) for how their parameters and results map to Rust.

## AddBlipForArea {#add_blip_for_area}

```rust
fn add_blip_for_area(x: f32, y: f32, z: f32, width: f32, height: f32) -> i32
fn try_add_blip_for_area(x: f32, y: f32, z: f32, width: f32, height: f32) -> Result<i32>
```

Lua: `AddBlipForArea` · Hash: `0x6228F159` · [Documentation](https://docs.fivem.net/natives/?_0x6228F159)

Also known as `N_0xce5d0e5e315db238`.

## AddBlipForCoord {#add_blip_for_coord}

```rust
fn add_blip_for_coord(x: f32, y: f32, z: f32) -> i32
fn try_add_blip_for_coord(x: f32, y: f32, z: f32) -> Result<i32>
```

Lua: `AddBlipForCoord` · Hash: `0xC6F43D0E` · [Documentation](https://docs.fivem.net/natives/?_0xC6F43D0E)

## AddBlipForEntity {#add_blip_for_entity}

```rust
fn add_blip_for_entity(entity: impl EntityArg) -> i32
fn try_add_blip_for_entity(entity: impl EntityArg) -> Result<i32>
```

Lua: `AddBlipForEntity` · Hash: `0x30822554` · [Documentation](https://docs.fivem.net/natives/?_0x30822554)

## AddBlipForRadius {#add_blip_for_radius}

```rust
fn add_blip_for_radius(pos_x: f32, pos_y: f32, pos_z: f32, radius: f32) -> i32
fn try_add_blip_for_radius(pos_x: f32, pos_y: f32, pos_z: f32, radius: f32) -> Result<i32>
```

Lua: `AddBlipForRadius` · Hash: `0x4626756C` · [Documentation](https://docs.fivem.net/natives/?_0x4626756C)

## GetBlipSprite {#get_blip_sprite}

```rust
fn get_blip_sprite(self_: i32) -> i32
fn try_get_blip_sprite(self_: i32) -> Result<i32>
```

Lua: `GetBlipSprite` · Hash: `0x72FF2E73` · [Documentation](https://docs.fivem.net/natives/?_0x72FF2E73)

## RemoveBlip {#remove_blip}

```rust
fn remove_blip(blip: i32) -> i32
fn try_remove_blip(blip: i32) -> Result<i32>
```

Lua: `RemoveBlip` · Hash: `0xD8C3C1CD` · [Documentation](https://docs.fivem.net/natives/?_0xD8C3C1CD)

## SetBlipSprite {#set_blip_sprite}

```rust
fn set_blip_sprite(blip: i32, sprite_id: i32)
fn try_set_blip_sprite(blip: i32, sprite_id: i32) -> Result<()>
```

Lua: `SetBlipSprite` · Hash: `0x8DBBB0B9` · [Documentation](https://docs.fivem.net/natives/?_0x8DBBB0B9)
