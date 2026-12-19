# Contributing

## Setup

- Install [devenv](https://devenv.sh).
- `devenv shell` brings the pinned Rust toolchain and installs the git hooks.

## Run

```sh
export PWDRILL_STATE=/tmp/pwdrill.json
cargo run -- create
cargo run -- list
cargo run
```

> Without `PWDRILL_STATE` every command reads and writes your real state file: `~/.local/share/pwdrill/state.json` on Linux, `~/Library/Application Support/pwdrill/state.json` on macOS.

### Make a password due

- Set its `next_due` in the state file to a past date, then run `cargo run`.

### Try the current main on macOS

```sh
brew tap tednaaa/pwdrill https://github.com/tednaaa/pwdrill
brew install --HEAD pwdrill
```
