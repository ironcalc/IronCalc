# Benchmarks

Each file here is one benchmark binary: a plain `main` that builds a workbook,
times `evaluate()` and prints one line per scenario. `harness/` is the little
they share. There are no dependencies.

```bash
# every scenario of one binary
cargo bench -p ironcalc_base --bench ifs

# only the scenarios whose name contains "sumifs"
cargo bench -p ironcalc_base --bench ifs -- sumifs
```

## Comparing two versions

```bash
git switch main
cargo bench -p ironcalc_base --bench ifs -- --save main

git switch my-branch
cargo bench -p ironcalc_base --bench ifs -- --baseline main
```

The second run prints, next to each time, how it compares: `0.25x` is four
times faster. `RESULT CHANGED` means the formulas no longer give the same
values as in the saved run, so the times say nothing. Saved runs live under
`target/tmp/benchmarks/`.

Times are the fastest of five runs. On a quiet machine most scenarios repeat
within a few percent, but now and then one of them moves by 20 to 30% with no
change in the code. Before believing a difference, run that scenario again on
its own, by its name.

## Checking that they still run

```bash
cargo test -p ironcalc_base --benches
```

runs every scenario once on a tiny workbook, in a few seconds. It measures
nothing; it is there so that a change that breaks a benchmark is noticed.

## Adding one

A scenario is a call to `Bench::run` with three closures: one builds the
state, one is timed, one turns the outcome into a checksum. A new family of
benchmarks is a new file with `mod harness;` at the top and an entry in
`Cargo.toml`:

```toml
[[bench]]
name = "the_file_name"
harness = false
```

## Baseline

Milliseconds for one `evaluate()`, by commit.

| Scenario                                  | `d0c52cfe` (main) | `4c4b24cc` | `-------` |
| ----------------------------------------- | ----------------: | ---------: | --------: |
| control: arithmetic, no ranges            |            0.9 ms |     0.6 ms |           |
| countif duplicate check, numeric id       |          793.8 ms |   464.9 ms |           |
| sumif text key, whole columns             |         1215.2 ms |   878.7 ms |           |
| sumifs 3 criteria, selective first        |         1209.5 ms |   875.5 ms |           |
| sumifs 3 criteria, unselective first      |         2171.6 ms |  1803.1 ms |           |
| sumifs flag = 1 first                     |         1616.5 ms |  1263.1 ms |           |
| sumifs date window                        |         1235.0 ms |   910.8 ms |           |
| sumifs text key and date window           |         1325.3 ms |   976.2 ms |           |
| countif running count, growing range      |          842.7 ms |   480.7 ms |           |
| countif wildcard                          |         1533.6 ms |  1179.2 ms |           |
| countif, each range used twice            |         1106.2 ms |   726.7 ms |           |
| countif, each range used once             |          838.6 ms |   495.1 ms |           |
| sumif whole column, values from row 2     |                   |   823.5 ms |           |
| sumif whole column, one cell of values    |                   |   818.5 ms |           |
| averageif whole column, values from row 2 |                   |   820.6 ms |           |
| sumifs from row 2 to the last row         |                   |   886.9 ms |           |
