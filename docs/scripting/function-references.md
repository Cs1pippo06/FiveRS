---
title: Function references
---

# Function references

Lua and JS pass functions to other resources as references: a callback given to an export, a function sent with an event. Rust has two types for them.

## Calling a function of another script: `FuncRef`

A Lua function received as an argument arrives as a `FuncRef`:

```rust
use fivers::prelude::*;

/// From Lua:
///   TriggerEvent('my:ask', function(answer) print(answer) end)
#[fivers::event("my:ask")]
async fn ask(reply: FuncRef) -> Result<()> {
    wait(50).await;
    reply.invoke(&("done",))
}
```

- `call::<A, R>(&args)` calls it and decodes the first result;
- `call_multi` decodes all the results into a tuple;
- `invoke(&args)` ignores the results;
- `call_async(&args).await` waits for a function that waits, such as a Lua function using `Citizen.Await`;
- `FuncRef::from_ref_string` rebuilds one from its reference string.

`exports::get_export(resource, name)` also gives a `FuncRef`.

## Giving a function of this script: `Callback`

A `Callback` is a function of this script that others can call. Pass it as any argument: Lua receives a function.

```rust
let on_done = Callback::new(|result: String| {
    println!("the job finished: {result}");
});
exports::call_export::<_, ()>("jobs", "run", &("backup", &on_done))?;
```

- `Callback::new(handler)` and `Callback::new_async(handler)` take any [handler](handlers.md);
- `Callback::raw` takes and returns MessagePack bytes.

A callback stays callable while the `Callback`, or a copy held by another script, exists. Keep it alive as long as others may call it, for example in a `thread_local!`; `is_live()` tells whether it can still be called, and `release_if_unused()` drops it when nobody else holds it.

## Stopped resources

A reference to a function of a resource that has stopped fails with a clean error, which `call` returns as `Error::Ref`.
