---
title: Exports
---

# Exports

Exports use the same protocol as Lua and JS: an export of a Rust resource is called from Lua as `exports.my_script:greet('Bob')`, and a Rust script calls the exports of Lua, JS and C# resources.

## Exporting

```rust
use fivers::prelude::*;

/// From Lua: exports.my_script:greet('Bob')
#[fivers::export]
fn greet(name: String) -> String {
    format!("hello {name}")
}

/// Exported as `total`, from Lua: exports.my_script:total(1, 2, 3)
#[fivers::export("total")]
fn sum_all(a: i64, b: i64, c: Option<i64>) -> i64 {
    a + b + c.unwrap_or(0)
}
```

Or while the script runs:

```rust
exports::export("greet", |name: String| format!("hello {name}"));
```

`exports::export` and `exports::export_async` are `exports('name', fn)`. The arguments and the result are converted as for any [handler](handlers.md): an export that returns `Result` fails, for its caller, with the error's text.

## Calling exports

```rust
// One result:
let price: u32 = exports::call_export("shop", "price", &("water",))?;

// Several results, as `local a, b = exports.shop:stock('water')`:
let (count, max): (u32, u32) = exports::call_export_multi("shop", "stock", &("water",))?;

// An export that waits, such as a Lua export using Citizen.Await:
let rows: Vec<Value> = exports::call_export_async("db", "query", &("SELECT 1",)).await?;
```

`call_export` decodes the first result into the type you ask for. A failed export gives an `Error::Export` that names the export and the resource.

To call an export many times, get it once as a [function reference](function-references.md):

```rust
let price = exports::get_export("shop", "price")?;
for item in ["water", "bread"] {
    let value: u32 = price.call(&(item,))?;
    println!("{item}: {value}");
}
```

## Async exports

An `async fn` export can wait before it answers:

```rust
#[fivers::export]
async fn slow_price(item: String) -> u32 {
    wait(100).await;
    item.len() as u32
}
```

A Lua caller waits for it as for a Lua export that uses `Citizen.Await`; a JS caller awaits it. When the export finishes without waiting, its caller gets the result at once.
