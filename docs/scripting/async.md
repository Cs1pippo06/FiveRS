---
title: Async tasks
---

# Async tasks

A script has a small executor driven by the server ticks, as Lua threads and `Citizen.Wait` are. Rust's `async` and `.await` replace `CreateThread` and `Wait`.

```rust
use fivers::prelude::*;

let task = spawn(async {
    loop {
        wait(5000).await;
        println!("every five seconds");
    }
});

set_timeout(1000, || println!("one second later"));

// Later:
task.abort();
```

| Lua | Rust |
|---|---|
| `CreateThread(fn)` | `spawn(async { ... })` |
| `Citizen.CreateThreadNow(fn)` | `spawn_now(async { ... })` |
| `Wait(ms)` | `wait(ms).await` |
| `Wait(0)` | `next_tick().await` |
| `SetTimeout(ms, fn)` | `set_timeout(ms, f)` |
| `GetGameTimer()` | `executor::now()` |

- `spawn` starts a task at the next tick; `spawn_now` runs it at once until its first `await`.
- `wait(ms)` counts from the moment it is called, as `Wait` in Lua does.
- A `JoinHandle`, returned by `spawn`, can be awaited for the task's result (`None` if the task was aborted or panicked), checked with `is_finished()`, and stopped with `abort()`.
- `executor::task_count()` is the number of live tasks.

## Waiting for several things

Tasks can wait for each other, which Lua does with promises:

```rust
let prices = spawn(async {
    wait(100).await;
    vec![5, 3, 8]
});
let stock = spawn(async {
    wait(200).await;
    12
});
// Both run at once; this waits about 200 ms, not 300.
let (prices, stock) = (prices.await, stock.await); // Option<Vec<i32>>, Option<i32>
```

## Async handlers

Every handler can be async: `#[fivers::event]`, `#[fivers::export]` and `#[fivers::command]` on an `async fn`, and `events::on_async`, `exports::export_async`, `Callback::new_async` and the others.

An async handler runs at once until it first waits, then goes on as a task. When an async export or callback finishes without waiting, its caller gets the result directly. Otherwise the caller gets the result when the task ends: `Citizen.Await` in Lua and `await` in JS wait for it.

## Never block

A script runs on the server's main thread, as Lua does. A loop that never waits holds the server until [`wasm_callTimeoutMs`](../server/configuration.md#convars) stops it with an error. Long work goes in a task that waits now and then:

```rust
let work: Vec<u64> = (0..1_000_000).collect();
spawn(async move {
    let mut total = 0;
    for chunk in work.chunks(10_000) {
        total += chunk.iter().sum::<u64>();
        next_tick().await;
    }
    println!("total: {total}");
});
```

Threads (`std::thread`) are not available in a script.
