# FiveRS oxmysql

MySQL and MariaDB for FXServer, written in Rust with [FiveRS](../README.md). It is a drop-in replacement of [oxmysql](https://github.com/overextended/oxmysql): the same resource name, the same exports, the same `MySQL` Lua library and the same results, byte for byte. Resources that use oxmysql, mysql-async or ghmattimysql run unchanged.

![oxmysql in Rust: FiveRS oxmysql against the original](bench/results/0.1.0-windows-light.svg#gh-light-mode-only)
![oxmysql in Rust: FiveRS oxmysql against the original](bench/results/0.1.0-windows-dark.svg#gh-dark-mode-only)

## Why

On the same server, the same database and the same Lua scripts, against oxmysql 2.14.4:

- **2 to 5 times more queries per second**, and 10 times more when a script awaits one query at a time.
- **A query answers in 0.15 ms instead of 1.5 ms** (median), and the slowest of 3,000 in 0.5 ms instead of 12 ms.
- **The server uses 2.6 times less CPU and 2.7 times less memory** for the same work.
- **Large results block the server thread for a quarter of the time**: 166 ms instead of 656 ms for ten full reads of a 10,000-row table at once.

oxmysql runs in the JS runtime of the server, through the `mysql2` driver: every row becomes a JS object, which is then encoded again for Lua. This one is a MySQL client written for the job: rows are decoded from the protocol straight into the MessagePack that Lua receives, and the connections run on the event loop of the server's main thread, which ticks the resource as soon as a reply arrives.

## Install

You need a server with FiveRS 0.10 or later ([installation](https://cs1pippo06.github.io/FiveRS/docs/server/installation)).

1. Download `fivers-oxmysql-0.1.1.zip` from the [FiveRS releases](https://github.com/Cs1pippo06/FiveRS/releases) and put its `oxmysql` folder in `resources`, in place of the original.
2. Allow the connection to your database in `server.cfg`. FiveRS scripts connect only to the addresses listed here:

   ```cfg
   set wasm_allowConnect "127.0.0.1:3306"
   set mysql_connection_string "mysql://user:password@127.0.0.1/database"
   ensure oxmysql
   ```

The host and port of `wasm_allowConnect` must be those of the connection string, written the same way.

## Compatibility

Everything that resources use from oxmysql:

- **Exports**: `query`, `single`, `scalar`, `insert`, `update`, `transaction`, `prepare`, `rawExecute`, `startTransaction`, `isReady`, `awaitConnection`, with their `_async` and `Sync` forms, `execute`, `fetch` and `store`, and the aliases of mysql-async and ghmattimysql (`provide 'mysql-async'`, `provide 'ghmattimysql'`).
- **The Lua library** `@oxmysql/lib/MySQL.lua`: `MySQL.query`, `MySQL.single`, `MySQL.scalar`, `MySQL.insert`, `MySQL.update`, `MySQL.prepare`, `MySQL.rawExecute`, `MySQL.transaction` with their `.await` forms, `MySQL.Async`, `MySQL.Sync`, `MySQL.ready` and `MySQL.startTransaction`.
- **Parameters**: `?` placeholders with values, tables and lists, `:name` and `@name` placeholders (off with `namedPlaceholders=false` in the connection string), and batches of parameter sets for `prepare`.
- **Results**: the same types as oxmysql: dates as milliseconds in the server's local time, `TINYINT(1)` and `BIT(1)` as booleans, big integers as numbers when they are safe and strings when they are not, `DECIMAL` and `JSON` as strings, binary columns as byte arrays; the same `affectedRows`, `insertId` and `changedRows`.
- **Errors**: the same messages on the console, the `oxmysql:error` event and the errors that the callbacks and `await` give.
- **Convars**: `mysql_connection_string` (URI or `key=value;` form), `mysql_debug` (true or a list of resources, with the profiler of oxmysql), `mysql_slow_query_warning`, `mysql_transaction_isolation_level` and `mysql_resultset_warning`, and the `oxmysql_debug` command.
- **Authentication**: `mysql_native_password`, `caching_sha2_password` (fast and full, with the server's RSA key) and `sha256_password`.

The test in [`bench/oxparity`](bench/oxparity) calls every export and library function with 88 cases, typed values, errors and transactions included, and writes what each returns: the output of this resource and of oxmysql 2.14.4 are identical.

Not included: the `/mysql` web interface of oxmysql, its logger services, which are JS modules, and TLS connections to the database. Use a database on the same machine or a private network.

## Benchmarks

FXServer 38435 on Windows, MariaDB 12.2 on the same machine, one Lua resource issuing the queries through `MySQL.*`. The median of 3 runs of each, taking turns. Operations per second, higher is better:

| Workload | oxmysql (JS) | FiveRS oxmysql | |
|---|---:|---:|---:|
| 20,000 selects by id, at once | 5,444 | **18,151** | 3.3× |
| 10,000 selects by an indexed string | 5,320 | **16,877** | 3.2× |
| 20,000 prepared selects by id | 5,013 | **17,575** | 3.5× |
| 20,000 scalars | 6,567 | **20,804** | 3.2× |
| 10,000 selects with named placeholders | 6,523 | **19,721** | 3.0× |
| 10,000 inserts | 4,001 | **9,383** | 2.3× |
| 5,000 updates | 3,798 | **9,543** | 2.5× |
| 1,000 transactions of 5 queries | 985 | **4,763** | 4.8× |
| A batch of 5,000 prepared inserts | 626 | **1,880** | 3.0× |
| 3,000 selects, one awaited at a time | 590 | **6,161** | 10.4× |
| 128 players loading, saving and logging | 4,219 | **7,876** | 1.9× |
| Rows read, 5,000-row results | 137,047 | **274,848** | 2.0× |
| Rows read, 5,000-row prepared results | 43,413 | **220,885** | 5.1× |
| Rows read, 10 full 10,000-row tables at once | 152,313 | **268,920** | 1.8× |

One query at a time, from the call to the result:

| | oxmysql (JS) | FiveRS oxmysql |
|---|---:|---:|
| Median | 1.54 ms | **0.15 ms** |
| 90th percentile | 2.58 ms | **0.19 ms** |
| 99th percentile | 3.29 ms | **0.32 ms** |
| Slowest | 11.6 ms | **0.47 ms** |

The server, for a whole run:

| | oxmysql (JS) | FiveRS oxmysql |
|---|---:|---:|
| CPU time of the process | 28.8 s | **11.0 s** |
| Peak memory of the process | 698 MB | **255 MB** |
| Server hitch warnings | 11 | **4** |
| Longest hitch | 660 ms | **238 ms** |
| Longest tick, 10 full tables at once | 656 ms | **166 ms** |
| Longest tick, 5,000-row prepared results | 241 ms | **64 ms** |

The hitches that remain come from the Lua side of the benchmark: it starts 10,000 to 20,000 queries in one tick, and decodes each large result it receives.

[`bench/`](bench) has the resources, the steps to run them on your server and the script that draws the chart.

## Building

With Rust and the `wasm32-wasip1` target, from the root of the repository:

```sh
cargo build --release -p oxmysql --target wasm32-wasip1
```

The module is `target/wasm32-wasip1/release/oxmysql.wasm`: copy it into [`resource/`](resource) as `oxmysql.wasm`, next to `fxmanifest.lua` and `lib/MySQL.lua`, and the folder is the resource.

## License

This folder is licensed under the [GNU Lesser General Public License, version 3 or later](LICENSE), as oxmysql is. The rest of the FiveRS repository has its own licenses. The table of MySQL error names comes from mysql2, under the MIT license: see [THIRD-PARTY.md](THIRD-PARTY.md).

FiveRS oxmysql is written by Cs1pippo06, and is not affiliated with the authors of oxmysql. It reproduces the behaviour of oxmysql 2.14.4 so that resources written for it run unchanged.
