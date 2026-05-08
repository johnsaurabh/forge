# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- `forge build` — build all targets or a specific target with its transitive dependencies
- `forge clean` — remove the `.forge-cache` directory
- `forge graph` — print the dependency graph as ASCII art
- `forge status` — show which targets are stale vs cached
- Dependency graph resolution via Kahn's algorithm with cycle detection
- Incremental builds via SHA-256 content hashing stored in `.forge-cache/`
- Parallel execution of independent targets using Tokio
- Live per-target progress indicators
- Build summary with wall time and parallel speedup multiplier
- Actionable error messages for cycles, missing dependencies, and command failures
