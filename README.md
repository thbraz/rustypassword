# rustypassword

[![Rust](https://github.com/thbraz/rustypassword/actions/workflows/rust.yml/badge.svg)](https://github.com/thbraz/rustypassword/actions/workflows/rust.yml)
![Status](https://img.shields.io/badge/status-in%20development-yellow)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Random password generator for the command line, written in Rust.

> 🚧 Study project in development.

## Goals

Learn hands-on:

- Rust fundamentals: ownership, borrowing, modules and crates
- Building CLIs with [`clap`](https://crates.io/crates/clap)
- Randomness with [`rand`](https://crates.io/crates/rand)
- Unit tests with `cargo test`
- CI with GitHub Actions and linting with Clippy

## Features

- Generates a random alphanumeric password (`A-Z`, `a-z`, `0-9`)
- Custom length with `-l` / `--length`

## Usage

```bash
cargo run -- --length <N>
```

Example:

```bash
cargo run -- -l 16
# Password: aZ3kP9qLm2XvT7bR
```

Or build and run the binary:

```bash
cargo build --release
./target/release/rustypassword -l 16
```

## How it works

Each character is drawn at random from 62 options (26 uppercase, 26 lowercase and 10 digits), using the `Alphanumeric` distribution from the `rand` crate.

The random numbers come from `ThreadRng`, a cryptographically secure generator that is seeded by the operating system. This matters: a simple generator could be predictable, which is bad for passwords.

Each character adds about 5.95 bits of entropy (log₂ 62). A 16-character password has about 95 bits, which is far beyond brute force.

## Structure

```text
src/main.rs       # Entry point
src/cli.rs        # Arguments (clap)
src/password.rs   # Generation logic
src/lib.rs        # Exposes the modules
```

## Tests and CI

```bash
cargo test
```

On every push and pull request to `main`, GitHub Actions runs Clippy (warnings fail the build) and the tests.

## Next steps

- [ ] Generate password by entropy
- [ ] Options for symbols, and to turn off digits or letters
- [ ] Generate several passwords at once
- [ ] Show the password strength (entropy)
- [ ] Copy to the clipboard

## License

[MIT](LICENSE)
