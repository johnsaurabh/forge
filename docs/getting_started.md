# Getting Started

## 1. Install

```sh
git clone https://github.com/johnsaurabh/forge.git
cd forge
cargo build --release
cp target/release/forge ~/.local/bin/   # or anywhere on your PATH
```

## 2. Create a `Forge.toml`

In your project root, create a `Forge.toml`:

```toml
[targets.compile]
commands = ["cargo build --release"]
inputs   = ["src/**/*.rs", "Cargo.toml"]

[targets.test]
commands     = ["cargo test"]
inputs       = ["src/**/*.rs", "tests/**/*.rs"]
dependencies = ["compile"]

[targets.package]
commands     = ["tar -czf dist/app.tar.gz target/release/myapp"]
inputs       = ["target/release/myapp"]
dependencies = ["test"]
```

## 3. Run your first build

```sh
forge build
```

## 4. Check what's stale

```sh
forge status
```

## 5. Visualise the graph

```sh
forge graph
```

## 6. Clean the cache

```sh
forge clean
```
