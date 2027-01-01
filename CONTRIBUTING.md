# Contributing

How we work on this project. `ROADMAP.md` holds the plan, the owner of each file and the shared
contracts. `README.md` explains how to set up and build.

## Test first

For every behaviour:

1. Write one failing test, run it and see it fail. Commit it (`test:`).
2. Write the least code that passes. Commit it (`feat:` or `fix:`).
3. Tidy the code with the tests still passing. Commit (`refactor:`), if anything changed.

Never write the code before its test, and never put both in one commit.

## Commit messages

We use Conventional Commits: `type(scope): description`, for example
`test(paths): expand tilde in -P folder`.

- Types: `feat`, `fix`, `test`, `refactor`, `docs`, `chore`, `perf` (same behaviour, faster or
  lighter).
- Scopes: `scaffold`, `cli`, `output`, `progress`, `paths`, `background`, `fetch`, `limiter`,
  `single`, `batch`, `filter`, `crawl`, `html`, `css`, `localpath`, `convert`, `repo`.

## Branches and pull requests

- Branch from `develop` and name it `type/scope-short-name`, such as `feat/cli-flags`.
- Nobody commits to `develop` or `main` directly.
- One step of the roadmap is one branch and one pull request into `develop`. Keep them small.
- Before you open a pull request, run these. Nothing runs them for you.

  ```
  cargo fmt --check
  cargo clippy --all-targets -- -D warnings
  cargo test
  ```

- Before merging, put your commits on top of the newest code:

  ```
  git fetch
  git rebase origin/develop
  git push --force-with-lease
  ```

- Every pull request needs 2 approvals; nobody approves their own.
- Merge with **Rebase and merge**.
- `develop` goes into `main` once, at the very end, with **Create a merge commit**.

## Shared contracts

The names, signatures and types in `ROADMAP.md` §4 belong to everyone who uses them. Discuss a
change first; everyone whose code it affects must agree. Then the roadmap is updated in a pull
request, and the code follows.

## Definition of Done

- The test was committed before its code.
- The three commands above pass.
- Every public item has a `///` comment (what it does, takes, returns and which errors), and every
  module starts with a `//!` comment (why it exists).
- Ordinary `//` comments explain only why.
- No `unwrap()` or `expect()` outside tests.
- No magic numbers: use the constants in `src/config.rs`.
- If behaviour changed, Theo was told and updated the README and CHANGELOG.
- The commits follow the rules above, are rebased on `develop`, and the pull request is approved.

## Your own local files

Notes and other files that are only for you are never committed. List them in
`.git/info/exclude`, which stays on your computer, not in `.gitignore`.
