# Contributing

## Setup

- Install [devenv](https://devenv.sh).
- `devenv shell` brings the pinned Rust toolchain and installs the git hooks.

## Run

```sh
cargo run -- create
cargo run -- list
cargo run
```

> Every command reads and writes your real state file: `~/.local/share/pwdrill/state.json` on Linux, `~/Library/Application Support/pwdrill/state.json` on macOS.

### Make a password due

- Set its `next_due` in `state.json` to a past date, then run `cargo run`.

### Try the current main on macOS

```sh
brew tap tednaaa/pwdrill https://github.com/tednaaa/pwdrill
brew install --HEAD pwdrill
```
