---
title: Data types
---

# Data types

Everything that crosses resources, such as event arguments, export results and state bag values, is MessagePack, as between Lua and JS. The SDK converts it to and from Rust types with `serde`.

## Lua values in Rust

| Lua | Rust |
|---|---|
| `nil` | `Option::None`, `()` |
| `true`, `false` | `bool` |
| integer | `i8` to `i64`, `u8` to `u64` |
| number with a fraction | `f32`, `f64` |
| string | `String`, `&str` when sending |
| array table `{1, 2, 3}` | `Vec<T>`, arrays, tuples |
| map table `{a = 1}` | `HashMap`, `BTreeMap`, a struct that derives `Deserialize` |
| `vector2`, `vector3`, `vector4`, `quat` | `Vector2`, `Vector3`, `Vector4`, `Quaternion` |
| function | `FuncRef` (received), `Callback` (sent) |
| anything | `Value` |

## Structs and enums

Any type that derives `Serialize` and `Deserialize` goes through events, exports and state bags:

```rust
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Item {
    name: String,
    price: u32,
    #[serde(default)]
    tags: Vec<String>,
}
```

A Lua table `{ name = 'water', price = 5 }` arrives as an `Item`; an `Item` sent to Lua is the same table. The `serde` attributes work as usual: `rename`, `default`, `skip_serializing_if`, `flatten` and the others.

## Vectors

`Vector2`, `Vector3`, `Vector4` and `Quaternion` (`fivers::types`) use the same MessagePack types as Lua's vectors, so a `vector3` from Lua arrives as a `Vector3` and the other way round. They also decode from a table, an array `{x, y, z}` or a map with the fields, and have the usual arithmetic:

```rust
use fivers::prelude::*;

let a = vector3(1.0, 2.0, 3.0);
let b = vector3(0.5, 0.5, 0.5);
let middle = (a + b) * 0.5;
```

## Values of any type

`Value` holds any MessagePack value, for arguments whose type is not known in advance. `fivers::msgpack` converts:

- `pack` and `unpack`, between a type and MessagePack bytes;
- `to_value` and `from_value`, between a type and a `Value`;
- `pack_args`, a list of arguments as the runtimes send them.

## Hashes

`joaat(name)` is `GetHashKey`, computed in the script without a native call:

```rust
use fivers::prelude::*;

assert_eq!(joaat("adder"), 0xB779A091);
```
