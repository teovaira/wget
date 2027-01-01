# AGENTS.md

`wget` is a command-line download and website mirroring tool written in Rust. The commands below
work once the project skeleton (ROADMAP step 0.1) is in place.

## Setup

`cargo build --locked`

## Build

`cargo build --release && cp target/release/wget .`

## Test

`cargo test`

## Run

`cargo run -- <flags> <url>`

## Check

`cargo fmt --check && cargo clippy --all-targets -- -D warnings`

## Dependency audit (before a release)

`cargo audit`

## How we work

- Workflow, commits, branches and PRs: `ROADMAP.md` §1.
- Shared contracts (names, signatures, types): `ROADMAP.md` §4. Agree with the team before
  changing one.
