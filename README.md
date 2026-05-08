# forge

> A dependency-aware, incremental, parallel build system written in Rust.

[![CI](https://github.com/johnsaurabh/forge/actions/workflows/ci.yml/badge.svg)](https://github.com/johnsaurabh/forge/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org)
[![crates.io](https://img.shields.io/badge/crates.io-coming%20soon-lightgrey.svg)](#)

---

## Why Forge

Most build systems are either too simple (Makefiles break on Windows, have no incremental builds, and offer no parallelism by default) or too complex (Bazel requires a steep learning curve and a heavy runtime). Forge sits in between: a single binary, zero runtime dependencies, and a clean `Forge.toml` config that any engineer can read in five minutes.

Forge resolves your dependency graph, skips targets whose inputs haven't changed via SHA-256 content hashing, and executes eligible targets concurrently — so you get fast, correct, reproducible builds without the overhead.

---

## Features

- **Declarative config** — define targets in `Forge.toml` with commands, inputs, and dependencies
- **Dependency graph resolution** — topological sort via Kahn's algorithm; cycles reported with the full path
- **Incremental builds** — SHA-256 content hashing per target; unchanged targets are skipped automatically
- **Parallel execution** — independent targets run concurrently; dependency order is always respected
- **Live progress** — per-target status indicators: running, done, skipped, failed
- **Build summary** — total targets, executed, skipped, failed, wall time, and parallel speedup multiplier
- **`forge graph`** — prints the full dependency graph as ASCII art
- **`forge status`** — shows which targets are stale vs cached without running anything
- **Actionable errors** — cycle errors show the full cycle path; command failures show exit code + stdout + stderr
- **Zero config required** — sensible defaults, no YAML, no plugins, no daemon

---

## Installation

### From crates.io *(coming soon)*

```sh
cargo install forge-build
```

### Build from source

```sh
git clone https://github.com/johnsaurabh/forge.git
cd forge
cargo build --release
# Binary is at ./target/release/forge
```

---

## Quick Start

Create a `Forge.toml` at your project root:

```toml
[targets.compile]
commands = ["rustc src/main.rs -o build/app"]
inputs   = ["src/main.rs", "src/lib.rs"]

[targets.test]
commands     = ["cargo test"]
inputs       = ["src/**/*.rs", "tests/**/*.rs"]
dependencies = ["compile"]

[targets.package]
commands     = ["tar -czf dist/app.tar.gz build/app"]
inputs       = ["build/app"]
dependencies = ["test"]
```

Run your build:

```sh
forge build            # build all targets
forge build test       # build a specific target (+ its dependencies)
forge status           # check which targets are stale
forge graph            # visualise the dependency graph
forge clean            # remove the .forge-cache directory
```

Second run with no changes:

```
forge build

  ✓ compile   [cached]   0ms
  ✓ test      [cached]   0ms
  ✓ package   [cached]   0ms

  Build Summary
  ─────────────────────────────────────
  Total      3   Executed   0   Skipped  3   Failed  0
  Wall time  4ms
```

---

## Forge.toml Reference

```toml
# Every target is a table under [targets.<name>]
[targets.<name>]

# Shell commands to execute, in order. Required.
commands = ["<shell command>", "..."]

# Files that are hashed to determine staleness.
# Supports glob patterns. Optional (target always runs if omitted).
inputs = ["src/**/*.rs", "Cargo.toml"]

# Other target names that must complete before this target runs. Optional.
dependencies = ["<target-name>", "..."]
```

### Full annotated example

```toml
[targets.generate]
commands = ["python scripts/codegen.py"]
inputs   = ["schemas/*.json", "scripts/codegen.py"]

[targets.compile]
commands     = ["cargo build --release"]
inputs       = ["src/**/*.rs", "Cargo.toml", "Cargo.lock"]
dependencies = ["generate"]

[targets.lint]
commands     = ["cargo clippy -- -D warnings"]
inputs       = ["src/**/*.rs"]
dependencies = ["compile"]

[targets.test]
commands     = ["cargo test --release"]
inputs       = ["src/**/*.rs", "tests/**/*.rs"]
dependencies = ["compile"]

[targets.package]
commands     = ["./scripts/package.sh"]
inputs       = ["target/release/myapp"]
dependencies = ["lint", "test"]
```

---

## CLI Reference

| Command | Description |
|---|---|
| `forge build` | Build all targets in dependency order |
| `forge build <target>` | Build a specific target and its transitive dependencies |
| `forge clean` | Remove the `.forge-cache` directory |
| `forge graph` | Print the dependency graph as ASCII art |
| `forge status` | Show which targets are stale (would rebuild) vs cached |

### `forge graph` example output

```
compile
└── test
    └── package
lint ──────────┘
```

### `forge status` example output

```
Target     Status    Last run
─────────────────────────────────────────
compile    cached    2 minutes ago
test       STALE     inputs changed
lint       cached    2 minutes ago
package    STALE     depends on [test]
```

---

## Architecture

See [docs/architecture.md](docs/architecture.md) for a full breakdown of how Forge parses configs, builds the dependency graph, manages the content-hash cache, and schedules parallel execution.

---

## Contributing

```sh
# Run the test suite
cargo test

# Check formatting
cargo fmt --check

# Run lints
cargo clippy -- -D warnings

# Run a specific integration test
cargo test --test incremental
```

PRs welcome. Please open an issue first for anything beyond a bug fix.

---

## License

MIT — see [LICENSE](LICENSE).
