# Architecture

## Overview

Forge is a single-binary CLI tool. The pipeline from `Forge.toml` to a completed
build looks like this:

```
Forge.toml
    │
    ▼
┌─────────┐
│ config  │  Parse TOML → ForgeConfig (validated)
└────┬────┘
     │
     ▼
┌─────────┐
│  graph  │  Build DAG → topological sort (Kahn's) → BuildOrder
└────┬────┘
     │
     ▼
┌─────────┐
│  cache  │  For each target: hash inputs (SHA-256) → is_fresh?
└────┬────┘
     │
     ▼
┌──────────┐
│ executor │  Execute in order; skip fresh targets; run commands
└────┬─────┘
     │
     ▼
┌─────────┐
│ display │  Live progress + build summary table
└─────────┘
```

---

## Config Parsing (`src/config.rs`)

`ForgeConfig::load` reads the `Forge.toml` at the project root using `serde` +
the `toml` crate. After deserialisation, `validate()` checks that every declared
dependency refers to a known target — fail-fast with an actionable error before
touching the graph or cache.

---

## Dependency Graph (`src/graph.rs`)

The graph is built on-the-fly from the `HashMap<String, Target>` in `ForgeConfig`.
No external graph library is used — the module implements:

1. **Kahn's algorithm** — compute in-degree for each node, enqueue all zero-in-degree
   nodes, and repeatedly dequeue + decrement dependents. O(V + E).
2. **Cycle detection** — if any nodes remain after Kahn's completes, a DFS over the
   remaining subgraph finds and returns the cycle as a human-readable path string.
3. **Subgraph resolution** — `resolve_for(target)` computes the transitive closure of
   a target's dependencies so `forge build <target>` only touches what's needed.

---

## Cache (`src/cache.rs`)

The cache lives in `.forge-cache/<target-name>.json`. Each file is a JSON object
mapping file path → hex-encoded SHA-256 digest:

```json
{
  "hashes": {
    "src/main.rs": "a3f2...",
    "Cargo.toml":  "9b1c..."
  }
}
```

A target is **fresh** if every file matched by its `inputs` glob patterns produces
the same digest as the stored entry. Any new, modified, or deleted file marks the
target as stale. If `inputs` is empty the target is always stale (always runs).

---

## Parallel Execution (`src/executor.rs`)

Targets run in topological order. Because the sort guarantees dependencies complete
before dependents start, any two targets at the same "level" of the DAG are safe to
run concurrently. The executor uses:

- **Tokio** async tasks — one task per target.
- **`Semaphore(8)`** — caps concurrency at 8 parallel tasks (configurable in future).
- Stale check before each spawn — no unnecessary process creation.

---

## Display (`src/display.rs`)

Per-target status lines are printed as each target completes:

```
  ✓ compile   [12ms]
  ✓ test      [cached]
  ✗ package   command failed (exit 1)
```

The final summary includes total wall time (measured from the first spawn to the
last completion) and a **parallel speedup multiplier** computed as
`sum(individual target times) / wall time`.
