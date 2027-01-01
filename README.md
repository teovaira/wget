# wget

A command-line tool, written in Rust, that downloads files and mirrors websites. It is a smaller
version of GNU Wget.

The project is at its starting point: the program builds and runs, but it does not download
anything yet.

## Install Rust

On Ubuntu or WSL:

```
sudo apt install build-essential cmake curl git
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Open a new terminal, then add the formatter and the linter:

```
rustup component add rustfmt clippy
```

## Build

```
cargo build --release && cp target/release/wget .
```

This makes the program `./wget` in the project folder.

## Run

```
./wget <url>
```

While working on the code, `cargo run -- <flags> <url>` builds and runs in one step.

## Check

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```
