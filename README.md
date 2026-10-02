# uuid4-std

A small Rust utility for generating and checking version 4 UUIDs. It uses only
the standard library and reads randomness from `/dev/urandom`. The CLI is handy
for cron jobs that need a fresh identifier per run without adding a dependency.

## Behavior

- `uuid4` prints one lowercase UUID to stdout.
- `uuid4 --count N` prints N UUIDs, one per line, through a `BufWriter`.
- `uuid4 --validate` reads one candidate per line from stdin and reports `ok`
  or `invalid ...` for each non-empty line.
- Validation checks the 36-character layout, hyphen positions, version nibble
  `4`, and the RFC 4122 variant nibble (`8`, `9`, `a`, or `b`).
- Hex digits may be uppercase or lowercase. Blank stdin lines are skipped.
- Invalid batch input exits with status 1. Bad flags or a non-positive count
  exit with status 2.

## Usage

```sh
cargo run -- --count 2
```

Example output:

```text
0f8fad5b-d9cb-469f-a165-70867728950e
7c9e6679-7425-40de-944b-e07fc1f90ae7
```

Validate a batch:

```sh
printf '%s\n' 0f8fad5b-d9cb-469f-a165-70867728950e 7c9e6679-7425-40de-944b-e07fc1f90ae7 | cargo run -- --validate
```

## Caveats

- Randomness comes from `/dev/urandom`; there is no Windows fallback in this
  small tool.
- The library exposes `uuid_v4_from_bytes` for deterministic tests. It forces
  the version and variant bits before formatting.
- No dependencies and no build script. The test suite covers generation bits,
  parsing, and validation failures.

## Tests

```sh
cargo test
```
