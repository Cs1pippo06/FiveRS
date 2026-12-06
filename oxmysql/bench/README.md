# Benchmarks

Two resources that run against whichever oxmysql is installed, so the original and this one can be compared on the same server and the same database:

| Resource | What it does |
|---|---|
| [`oxbench`](oxbench/bench.lua) | 14 workloads under heavy load through `MySQL.*`, timed, with how long the server's main thread goes between two ticks while each one runs. Writes `bench-<variant>-<run>.json` in its folder. |
| [`oxparity`](oxparity/parity.lua) | 88 cases of every export and library function, typed values, errors and transactions included. Writes what each returns to `out-<variant>.txt`: the files of two variants must be identical. |

Both **drop and create the tables `bench_users`, `bench_log` and `parity`**: give them a database of their own.

## Running them

1. Create an empty database and a user for it, and set the connection in `server.cfg`, with `wasm_allowConnect` for this resource:

   ```cfg
   set mysql_connection_string "mysql://bench:password@127.0.0.1/oxbench"
   set wasm_allowConnect "127.0.0.1:3306"
   ```

2. Put one oxmysql in `resources/oxmysql`: the original, or this one.
3. Add the benchmark with a name for the variant and the run, and nothing else that uses the database:

   ```cfg
   set bench_variant "rust"
   set bench_run "1"
   ensure oxmysql
   ensure oxbench
   ```

4. Start the server. After about a minute the console prints a line per workload and `BENCH DONE rust 1`.
5. Swap the oxmysql folder, set `bench_variant` to `js`, and run again. Take turns between the two, with a freshly started server each time.

For `oxparity`, set `parity_variant` instead and `ensure oxparity`; compare the two `out-*.txt` files.

The CPU time and peak memory of the server come from the system (Task Manager, or `ps` on Linux), and the hitches from the `server thread hitch warning` lines of the console.

## Chart

```sh
python oxmysql/bench/chart.py oxmysql/bench/results/mine.json bench-js-1.json bench-js-2.json bench-rust-1.json bench-rust-2.json
```

It writes the median of the runs to `mine.json` and draws `mine-light.svg` and `mine-dark.svg`. To add the server measurements, write them in `mine.json` under `"server"`, as [`results/0.1.0-windows.json`](results/0.1.0-windows.json) has them, and run it again without the runs.

The published results are in [`results/`](results), and the runs they come from in [`runs/`](runs).
