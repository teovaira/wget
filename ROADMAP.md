# ROADMAP: wget clone in Rust

| | |
|---|---|
| **Version** | 4.6 |
| **Status** | the team's answers are in; three points are still open (§8) |

The team's plan: how we set up, share the work and build it (Rust, GitHub, tests first). This file
is committed with the code; Theo keeps it and changes it through a PR. §8 lists what is still
open.

| Area | Owner | Source code | Files |
|---|---|---|---|
| A | Katerina | screen output, progress bar, `-O`, `-P`, `-B` | `output/`, `paths.rs`, `background.rs` |
| B | Marios | downloading, `--rate-limit`, `-i` | `download/` |
| C | Theo | mirroring the site, `--reject`, `--exclude`; **plus the project setup and all documentation and build files** (README, LICENSE, CONTRIBUTING, CHANGELOG) | `mirror/mod.rs`, `mirror/local_path.rs`, `filter.rs` |
| D | Efi | flags, reading HTML and CSS, `--convert-links` | `cli.rs`, `app.rs`, `main.rs`, `mirror/html.rs`, `css.rs`, `convert.rs` |

**Who takes which area is still open (§8):** the names above are the current plan and may change.
The setup and the documentation and build files stay with Theo.

**How you stay independent:** the first PR puts every shared type and a stub for every function in
place. After that you edit your own files, and no coding step needs a teammate's unfinished work
from the same phase.

**Words used here**

| Word | Meaning |
|---|---|
| repository (repo) | the project folder that Git tracks |
| branch | your own line of work, so you do not disturb the others |
| PR (pull request) | asking on GitHub to merge your branch, after teammates read it |
| branch protection | GitHub rules that block direct commits and unapproved merges |
| TDD | write the test first, watch it fail, then write the code |
| crate | a Rust library |
| module | one Rust file or folder of code |
| trait | a list of functions that a type promises to have |
| async | code that can wait for many downloads at once |
| stub | a function with the right name and no real code yet |
| User-Agent | the name a program gives to a website when it asks for a file |
| robots.txt | a file where a website asks programs what not to download |

---

## 1. Workflow

### The cycle, for every behaviour

1. Write one failing test. Run it and see it fail. **Commit** (`test:`).
2. Write the least code that passes. **Commit** (`feat:` or `fix:`).
3. Tidy the code with the tests still passing. **Commit** (`refactor:`), if anything changed.

Never write the code before its test. Never put the test and the code in one commit.

### Commit messages (Conventional Commits)

`type(scope): description`, for example `test(paths): expand tilde in -P folder`.

- **Types:** `feat`, `fix`, `test`, `refactor`, `docs`, `chore`, `perf` (same behaviour, faster or
  lighter).
- **Scopes (closed list):** `scaffold`, `cli`, `output`, `progress`, `paths`, `background`,
  `fetch`, `limiter`, `single`, `batch`, `filter`, `crawl`, `html`, `css`, `localpath`,
  `convert`, `repo`.

### Branches and PRs

- Branch from `develop` and name it `type/scope-short-name`, such as `feat/cli-flags` or
  `docs/repo-readme-flags`.
- Nobody commits to `develop` or `main` directly. The one exception is the very first commit, which
  creates the repository.
- One step of §5 is one branch and one PR into `develop`. Keep PRs small.
- Before you open a PR, run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and
  `cargo test`. Nothing runs them for you.
- Before merging, put your commits on top of the newest code (rebase): `git fetch`, then
  `git rebase origin/develop`, then `git push --force-with-lease`.
- Every PR needs **2 approvals**; nobody can approve their own.
- Merge with GitHub's **Rebase and merge** button. The history stays one straight line and every
  test and code commit is kept.
- `develop` goes into `main` **once**, at the very end, with **Create a merge commit**. It is the
  one exception: GitHub's rebase button stops at 100 commits, and this PR will have more.

### Changing a shared contract

Everything in §4 (names, signatures, shared types) belongs to all who use it. Ask and discuss it
with your teammates before you change it. Everyone, or at least everyone whose code it affects,
must agree. Then Theo updates this roadmap in a PR, and the code follows.

If you are unsure whether something affects a teammate, ask before coding.

---

## 2. Setup

**Once per computer** (Ubuntu or WSL). Open a new terminal after the second command.

```
sudo apt install build-essential cmake curl git
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup component add rustfmt clippy
```

`build-essential` and `cmake` are C build tools some crates need. `rustup` installs Rust;
`rustfmt` formats code and `clippy` points out mistakes. Use the current stable Rust
(`rustup update` fetches it).

**Daily commands**

| Command | Does |
|---|---|
| `cargo run -- <flags> <url>` | runs the program (`--` separates cargo's words from yours) |
| `cargo test` | runs all tests |
| `cargo fmt --check` | checks formatting |
| `cargo clippy --all-targets -- -D warnings` | checks code; any warning fails |
| `cargo build --release && cp target/release/wget .` | makes the `./wget` program |

**Environment variables:** `HOME` (read, to expand `~`); `WGET_BACKGROUND_CHILD` (set by the
program itself for `-B`).

**Crates** (versions checked 2027-01-01). Where a ready crate does a job, we use it.

| Crate | Version | Features | Used for |
|---|---|---|---|
| `tokio` | 1.55 | `rt-multi-thread`, `macros`, `fs`, `io-util`, `time`, `sync`; tests add `net` | running async code, files, timers |
| `reqwest` | 0.13 | default | HTTP and HTTPS |
| `clap` | 4.6 | `derive` | reading flags |
| `lol_html` | 3.0 | default | reading and rewriting HTML |
| `url` | 2.5 | default | web addresses |
| `percent-encoding` | 2.3 | default | `%20` in file names |
| `html-escape` | 0.3 | default | turning `&amp;` in links back into `&` |
| `chrono` | 0.4 | default | local date and time |
| `indicatif` | 0.18 | default; tests add `in_memory` | the progress bar |
| `governor` | 0.10 | default | the speed limit |
| `cssparser` | 0.38 | default | reading CSS |
| `wiremock`, `assert_cmd`, `predicates`, `tempfile` | 0.6, 2.2, 3.1, 3 | default | tests only |

`cargo audit` warns that `chrono` is unmaintained (RUSTSEC-2026-0543). It is a maintenance notice,
not a vulnerability, and we keep the crate.

---

## 3. Folder structure

The code goes in a new **public** GitHub repository, `wget`.

```
wget/
├── Cargo.toml              Theo; a new crate goes in its own PR
├── Cargo.lock              Theo (made by cargo; committed)
├── .gitignore              Theo   (/target, /wget, wget-log*)
├── README.md               Theo
├── LICENSE                 Theo   (MIT)
├── CONTRIBUTING.md         Theo   (the rules of §1 and §7)
├── CHANGELOG.md            Theo   (what each phase added)
├── AGENTS.md               Theo   (build, test and run commands)
├── PRD.md                  Theo   (product requirements)
├── ROADMAP.md              Theo   (this file)
├── src/
│   ├── main.rs             D   starts the program, sets the exit code
│   ├── lib.rs              setup   lists the modules
│   ├── config.rs           shared (§4)   Config, Command, constants
│   ├── error.rs            shared (§4)   WgetError
│   ├── app.rs              D   picks single, batch, mirror or background
│   ├── cli.rs              D
│   ├── paths.rs            A
│   ├── background.rs       A
│   ├── output/
│   │   ├── mod.rs          A
│   │   ├── format.rs       A   the text of every message
│   │   └── progress.rs     A
│   ├── download/
│   │   ├── mod.rs          B
│   │   ├── fetch.rs        B
│   │   ├── limiter.rs      B
│   │   ├── single.rs       B
│   │   └── batch.rs        B
│   ├── filter.rs           C
│   └── mirror/
│       ├── mod.rs          C   the crawl
│       ├── types.rs        shared (§4)   DocKind, SavedFile
│       ├── local_path.rs   C
│       ├── html.rs         D
│       ├── css.rs          D
│       └── convert.rs      D
└── tests/
    ├── common/mod.rs       B   shared test helpers
    ├── single.rs           B
    ├── output_flags.rs     A
    ├── background.rs       A
    ├── rate_limit.rs       B
    ├── batch.rs            B
    ├── filters.rs          C
    ├── mirror.rs           C
    └── convert_links.rs    D
```

Try the program in a folder outside the repository, so downloaded files never get committed.

Files that are only for your own local work, such as your own notes, are never
committed. List them in `.git/info/exclude` (an ignore file that stays on your computer), not in
`.gitignore`.

---

## 4. Shared contracts

Use these names exactly. Signatures only; you write the insides. To change one, see §1.

### 4.1 Flags (owner D)

| Flag | Long form | Value | `Config` field |
|---|---|---|---|
| `<url>` | | one URL | `command` |
| `-i` | | list file | `command` |
| | `--mirror` | none | `command` |
| `-O` | | file name | `output_name` |
| `-P` | | folder | `directory` |
| `-B` | | none | `background` |
| | `--rate-limit` | such as `400k` or `2M` | `rate_limit` |
| `-R` | `--reject` | suffixes, split by `,` | `reject` |
| `-X` | `--exclude` | folders, split by `,` | `exclude` |
| | `--convert-links` | none | `convert_links` |

All these forms must work: `-O=name`, `-P=folder`, `-i=file`, `--rate-limit=300k`, `--reject=gif`,
`-R=jpg,gif`, `-X=/assets,/css`.

### 4.2 `config.rs`

| Type | Contents |
|---|---|
| `enum Command` | `Single(Url)`, `Batch(PathBuf)`, `Mirror(Url)` |
| `struct Config` | `command: Command`, `output_name: Option<String>`, `directory: Option<String>` (as typed), `rate_limit: Option<u64>` (bytes a second), `background: bool`, `log_mode: bool`, `reject: Vec<String>`, `exclude: Vec<String>`, `convert_links: bool` |

`log_mode` is true in the background child: no progress bar, no blank line.

| Constant | Value |
|---|---|
| `LOG_FILE` | `"wget-log"` |
| `BACKGROUND_ENV` | `"WGET_BACKGROUND_CHILD"` |
| `DEFAULT_FILE_NAME` | `"index.html"` |
| `TIME_FORMAT` | `"%Y-%m-%d %H:%M:%S"` |
| `KIB` / `MIB` | `1024` / `1024 * 1024` |
| `MB` / `GB` | `1_000_000` / `1_000_000_000` |
| `MAX_PARALLEL_DOWNLOADS` | `5` (mirror) |
| `LIMIT_BURST` | `16 * KIB` |

### 4.3 `error.rs`

| `WgetError` variant | When |
|---|---|
| `Usage(String)` | wrong flags or values |
| `Io { path: PathBuf, source: std::io::Error }` | a file or folder cannot be read or written |
| `Network(String)` | no connection |
| `BadStatus(StatusCode)` | the status is not 200 |
| `Incomplete { expected: u64, received: u64 }` | the download stopped early |
| `Html(String)` | a page cannot be read or rewritten |

`WgetError` implements `Display` and `std::error::Error`. Success ends with exit code 0. Any error
prints a message on the error stream and ends with 1.

### 4.4 Functions

**A**

| File | Signature |
|---|---|
| `paths.rs` | `struct Destination { path: PathBuf, shown: String }` |
| | `fn expand_tilde(directory: &str, home: &Path) -> PathBuf` |
| | `fn file_name_from_url(url: &Url) -> String` |
| | `fn destination(url: &Url, output_name: Option<&str>, directory: Option<&str>) -> Result<Destination, WgetError>` (creates a missing folder) |
| `background.rs` | `fn is_child() -> bool` |
| | `fn start(args: &[String]) -> Result<(), WgetError>` (the child's output and errors go to `wget-log` in the current folder) |
| `output/progress.rs` | `trait ProgressSink: Send { fn update(&mut self, received: u64); fn finish(&mut self); }` |
| | `struct ProgressBar` with `fn new(total: Option<u64>) -> Self` |
| | `struct Silent` (does nothing; for logs, batch and mirror) |

**B**

| File | Signature |
|---|---|
| `download/fetch.rs` | `fn new_client() -> Result<Client, WgetError>` (sets a User-Agent, `wget/0.1`; some sites refuse requests without one) |
| | `struct Remote { final_url: Url, content_type: Option<String>, length: Option<u64>, response: Response }` |
| | `async fn open(client: &Client, url: &Url) -> Result<Remote, WgetError>` (follows redirects; success only for 200) |
| | `async fn save(remote: Remote, path: &Path, limiter: &RateLimiter, progress: &mut dyn ProgressSink) -> Result<u64, WgetError>` |
| `download/limiter.rs` | `struct RateLimiter` (cloning shares the same limit) |
| | `fn new(limit: Option<u64>) -> Self` |
| | `async fn wait_for(&self, bytes: u64)` |
| | `async fn use_up_burst(&self)` (does nothing when there is no limit) |
| `download/single.rs` | `async fn run(url: &Url, config: &Config) -> Result<(), WgetError>` |
| `download/batch.rs` | `async fn run(list: &Path, config: &Config) -> Result<(), WgetError>` |

**C**

| File | Signature |
|---|---|
| `mirror/mod.rs` | `async fn run(url: &Url, config: &Config) -> Result<(), WgetError>` |
| `mirror/local_path.rs` | `fn local_path(root: &Path, url: &Url) -> Option<PathBuf>` (`None` = unsafe) |
| `filter.rs` | `struct Filter`, `fn new(reject: &[String], exclude: &[String]) -> Self` |
| | `fn allows(&self, url: &Url) -> bool` |

**Shared (`mirror/types.rs`)**

| Type | Contents |
|---|---|
| `enum DocKind` | `Html`, `Css`, `Other` |
| `struct SavedFile` | `path: PathBuf`, `kind: DocKind`, `final_url: Url` |

**D**

| File | Signature |
|---|---|
| `cli.rs` | `fn parse(args: Vec<String>, log_mode: bool) -> Result<Config, WgetError>` |
| `app.rs` | `async fn run(config: Config) -> Result<(), WgetError>` (reads `std::env::args()` to hand them to `background::start`) |
| `mirror/html.rs` | `fn extract_links(html: &str) -> Result<Vec<String>, WgetError>` |
| | `fn rewrite_links(html: &str, replace: &dyn Fn(&str) -> Option<String>) -> Result<String, WgetError>` |
| `mirror/css.rs` | `fn extract_links(css: &str) -> Vec<String>` |
| | `fn rewrite_links(css: &str, replace: &dyn Fn(&str) -> Option<String>) -> String` |
| `mirror/convert.rs` | `fn convert(saved: &HashMap<Url, SavedFile>) -> Result<(), WgetError>` |

`replace` gets a link and returns the new text, or `None` to leave it.

**Who gets which arguments:** `cli::parse` gets the whole command line, program name first.
`background::start` gets it without the program name.

**Who creates folders and converts:** `save` creates no folders. `destination` creates the `-P`
folder; `mirror::run` creates the folders of the mirror before each `save`, and after the crawl
calls `convert` when `convert_links` is set.

**Link rules for C and D**
- CSS links come in three forms, and `cssparser` reports each differently: `url(a.png)`,
  `url("a.png")` and `@import "a.css"`.
- `cssparser` skips what is inside `{ }` and `( )` unless you enter it (`parse_nested_block`),
  including `@media` blocks.
- To rewrite CSS, replace the text at the link's position in the file; do not search for the
  link's text, which `cssparser` has already decoded.
- `lol_html` gives attribute values as written, so decode them (`&amp;` to `&`) before use.
- Text inside `<style>` can arrive in pieces: join them until `last_in_text_node()`.
- The map given to `convert` has one entry for each address that led to a file, before and after
  a redirect. Relative links are resolved against `final_url`.
- File names on disk are decoded (`my%20pic.png` is saved as `my pic.png`).
- A converted link encodes the name again (space as `%20`, `?` as `%3F`) and keeps its
  `#section` part.
- With `--convert-links`, a link to a file that was not downloaded becomes its full web address.
- `local_path` only works out a path. `mirror/mod.rs` handles a name needed both as a file and as
  a folder (the file goes to `index.html` inside), and records the real path in `SavedFile`.

### 4.5 Messages (`output/format.rs`, owner A)

Each function returns a `String` and prints nothing.

| Function | Result |
|---|---|
| `start_line(time: DateTime<Local>)` | `start at 2017-10-14 03:46:06` |
| `status_line(status: StatusCode)` | `sending request, awaiting response... status 200 OK` |
| `size_line(length: Option<u64>)` | `content size: 56370 [~0.06MB]` or `content size: unknown` |
| `saving_line(shown: &str)` | `saving file to: ./meme.jpg` |
| `downloaded_line(url: &Url)` | `Downloaded [<url>]` |
| `finished_line(time: DateTime<Local>)` | `finished at 2017-10-14 03:46:07` |
| `batch_sizes_line(lengths: &[Option<u64>])` | `content size: [10485760, 20971520]` |
| `batch_file_line(name: &str)` | `finished 10MB.zip` |
| `batch_done_line(urls: &[Url])` | `Download finished:  [<url> <url>]` (two spaces after the colon) |
| `background_line()` | `Output will be written to "wget-log".` |

Sizes are shown in MB below 1,000,000,000 bytes and in GB from there, with two decimals.

Progress line:
`55.05 KiB / 55.05 KiB [=====] 100.00% 1.24 MiB/s 0s`
The speed is the average since the start, so it never jumps above the limit.

**The bar (`indicatif`, owner A)**
- Built-in template keys: `wide_bar` and `eta`.
- Amounts, percentage and speed are our own keys (`with_key`). Amounts and speed are always in
  KiB, or MiB from 1 MiB (the built-in keys also show B and GiB). The built-in `percent_precise`
  shows three decimals, and the built-in speed is not the average since the start.
- Set the draw target to `ProgressDrawTarget::stdout()`, where the other messages go; the default
  is the error stream.
- With an unknown size it shows only the amount and the speed.
- `indicatif` hides the bar when the output is not a terminal, so tests cannot read it from the
  program's output. Test it inside `progress.rs` with `InMemoryTerm`.
- `indicatif` also has a type called `ProgressBar`: keep ours distinct by writing
  `indicatif::ProgressBar` for theirs.

### 4.6 Rules

**Across areas**
- Only `fetch::save` writes downloaded bytes, so the speed limit works everywhere.
- `save` calls `wait_for` **before** it reports to `progress`. `ProgressSink::update` gets the total
  bytes received so far, not the size of the last piece.
- One `RateLimiter` is shared by all downloads of a run.
- The crawl asks `Filter::allows` for every link except the first page.

**The speed limit (`governor`, owner B)**
- One unit of the quota is one byte; the quota is the limit per second.
- The burst (what may pass at once) is the smaller of `LIMIT_BURST` and the limit
  (`allow_burst`).
  `wait_for` asks for at most one burst at a time, or `governor` returns an error.
- `governor` starts with a full burst and refills it while nothing downloads. So `single::run`
  (after it creates the bar), `batch::run` and `mirror::run` call `use_up_burst` once, just before
  their first `save`. Otherwise the first bytes pass at once and the shown speed starts above the
  limit.
- `governor` keeps its own clock, so speed tests use real time (tokio's paused time does not
  move it).

**Behaviour**
- `--rate-limit`: `k` is 1,000 and `M` is 1,000,000 bytes a second. `0`, or more than
  4,294,967,295, is a usage error.
- The mirror root is the `-P` folder (or `.`) plus the host name the user typed.
- Only the first page's host (after redirects) is crawled.
- Mirroring has no depth limit.
- The mirror keeps the query string (`?v=2`) in file names; `filter` ignores it when matching.
- What the mirror prints is C's choice; errors are always printed.

**Decided by the team**
- A file that already has the same name is replaced, without asking.
- `wget-log` is replaced each time `-B` runs.
- Mirroring does not read a site's `robots.txt`.

**The `-i` list:** every link is downloaded. If links in one list have the same file name, all
files are kept: the second is saved as `name.1`, the third as `name.2`.

**Flag combinations**

| Combination | Result |
|---|---|
| `-O` with one URL, also together with `-P`, `-B` or `--rate-limit` | works |
| `-B`, `-P` or `--rate-limit` with one URL, `-i` or `--mirror` | works |
| `--reject`, `--exclude`, `--convert-links` with `--mirror` | works |
| `-O` with `-i` or `--mirror` | usage error |
| `-i` with `--mirror` or with a URL | usage error |
| `--reject`, `--exclude` or `--convert-links` without `--mirror` | usage error |

### 4.7 Test helpers (`tests/common/mod.rs`, owner B)

| Helper | Does |
|---|---|
| `fn run_wget(directory: &Path, args: &[&str]) -> Output` | runs the built program there, with `HOME` set to that folder |
| `async fn start_site(files: &[(&str, &str, &[u8])]) -> MockServer` | a local test website: path, content type, body; a test can add redirects and errors to it |
| `async fn raw_server(response: Vec<u8>) -> Url` | sends exact bytes, for missing sizes and cut connections |
| `async fn slow_server(body: Vec<u8>, pause: Duration) -> Url` | sends the headers at once and the body slowly |

Tests never use the real internet and never write outside a temporary folder. `raw_server` and
`slow_server` run on their own thread, so they can answer while `run_wget` waits (otherwise the
test hangs). To test "another website", link to the same test server as `localhost` instead of
`127.0.0.1`.

---

## 5. Phased roadmap

Every step is one branch and one PR into `develop`, following §1. ✅ marks a merge point.

### Milestones

| Phase | Delivers | Done when (checks of §6 work) | Needs |
|---|---|---|---|
| 0 | the shared base | it builds and the three commands of §1 pass | nothing |
| 1 | one download, and the building blocks of mirroring | 1–6 | 0 |
| 2 | speed, many files, background, mirror, offline links | 7–19 | 1 |
| 3 | the finished program | all of them | 2 |

### Phase 0: the shared base

Step 0.1 merges first. The other three then run side by side.

| Step | Who | Branch | Task |
|---|---|---|---|
| 0.1 | Theo | `chore/scaffold-skeleton` | the whole project setup, listed below ✅ |
| 0.2 | Katerina | `feat/output-messages` | every function of §4.5 ✅ |
| 0.3 | Efi | `feat/cli-flags` | all flags and the errors of §4.6; `app::run`; `main` ✅ |
| 0.4 | Marios | `test/scaffold-helpers` | the helpers of §4.7 ✅ |

#### Step 0.1 in detail (Theo's first PR)

**On GitHub, before the PR**
1. Create the public repository `wget` with a first commit on `main` (a `README.md` with the name).
2. Invite Katerina, Marios and Efi as collaborators, so their approvals count.
3. Create `develop` from `main` and make it the default branch, so new PRs point at it.
4. In the repository settings allow only **Rebase and merge**. Protect `main` and `develop`:
   require a pull request and 2 approvals. On `develop` only, also **Require linear history**
   (blocks merge commits).

**Inside the PR**

| File | Contents |
|---|---|
| `Cargo.toml` | package and program name `wget`, edition 2024, every crate of §2 |
| `Cargo.lock` | made by the first build; committed |
| `.gitignore` | `/target`, `/wget`, `wget-log*` |
| `README.md` | what the tool is; how to install Rust, build and run |
| `LICENSE` | the MIT license text, with the year and the four names |
| `CONTRIBUTING.md` | how to work here: the test-first cycle, commits, branches, PRs, Definition of Done |
| `CHANGELOG.md` | an `Unreleased` section |
| `src/lib.rs` | lists every module; starts with `#![allow(unused_variables)]` |
| `src/config.rs`, `src/error.rs`, `src/mirror/types.rs` | the shared types of §4.2, §4.3 and §4.4, complete |
| every other file in `src/` | a `//!` comment and each signature of §4 as a stub |
| `src/main.rs` | an empty `main` (Efi fills it in 0.3) |
| `tests/common/mod.rs` | the signatures of §4.7 as stubs (Marios fills them in 0.4); starts with `#![allow(dead_code, unused_variables)]`; `dead_code` stays, because each test file uses only some helpers |
| `tests/single.rs` | a `//!` comment and `mod common;`, so the stubs get compiled |
| the other files in `tests/` | a `//!` comment only |

Left to their owners on purpose, so they learn them: messages (Katerina), flags (Efi), test
helpers (Marios).

A stub uses `todo!()`, which compiles but stops if run. **These stubs are called before their real
code exists, so they get a harmless body instead:**

| Stub | Body until its step |
|---|---|
| `background::is_child` | returns `false` |
| `paths::destination` | the last part of the URL (or `index.html`) in the current folder, shown as `./name` |
| `RateLimiter::new`, `wait_for`, `use_up_burst` | do nothing |
| `ProgressBar`, `Silent` | do nothing |
| `Filter::new`, `allows` | `allows` returns `true` |
| `html::extract_links`, `css::extract_links` | return an empty list |
| `convert` | returns `Ok(())` |

Commits, in order: `chore(scaffold): add Cargo.toml and gitignore`, `chore(scaffold): add modules,
shared types and stubs`, `chore(scaffold): add Cargo.lock`, `docs(repo): add build and run
instructions`, `docs(repo): add license`, `docs(repo): add contributing guide and changelog`. Run the three commands of §1 after the second commit: that first build makes
`Cargo.lock`.

**Research:** all: Git branches and PRs; Rust ownership; `Result` and `?`; modules; `cargo test`.

### Phase 1: one download, and the building blocks

| Step | Who | Branch | Task | Contracts |
|---|---|---|---|---|
| 1.1 | A | `feat/paths-destination` | file names, `~`, `-O`, `-P` ✅ | `paths` |
| 1.2 | A | `feat/progress-bar` | the bar, speed, time left ✅ | `ProgressSink` |
| 1.3 | B | `feat/fetch-open-save` | open and save; non-200, redirects, cut download ✅ | `fetch` |
| 1.4 | B | `feat/single-download` | the whole output of one download ✅ | `single` |
| 1.5 | C | `feat/localpath-mapping` | URL to file path; `../` safety ✅ | `local_path` |
| 1.6 | C | `feat/filter-reject-exclude` | `--reject`, `--exclude` ✅ | `Filter` |
| 1.7 | D | `feat/css-links` | find `url()` and `@import` ✅ | `css` |
| 1.8 | D | `feat/html-links` | `a`, `link`, `img`, `<style>`, `style=`; follow the link rules of §4.4 ✅ | `html` |
| 1.9 | Theo | `docs/repo-readme-download` | README: downloading one file, `-O`, `-P`; CHANGELOG entry (end of the phase) ✅ | |

**Docs:** everyone writes the doc comments in their own code.

**Research:** A: string formatting; `indicatif` templates; home folder paths. B: async/await and `tokio`;
`reqwest` chunks; HTTP status codes. C: URL parts; path segments and suffix matching. D:
`lol_html`; `cssparser`; CSS `url()`.

### Phase 2: speed, many files, background, mirror

| Step | Who | Branch | Task | Contracts |
|---|---|---|---|---|
| 2.1 | A | `test/paths-end-to-end` | `-O`, `-P` tested on the real program ✅ | `paths` |
| 2.2 | A | `feat/background-log` | `-B` and `wget-log` ✅ | `background` |
| 2.3 | B | `feat/limiter-rate` | `--rate-limit` ✅ | `limiter` |
| 2.4 | B | `feat/batch-downloads` | `-i`, also with `-P` and `--rate-limit`; links with the same file name are all kept; one bad link does not stop the others ✅ | `batch` |
| 2.5 | C | `feat/crawl-mirror` | follow links on one host, each once, several at a time; `-P` ✅ | `mirror`, `fetch`, `Filter` |
| 2.6 | C | `test/filter-end-to-end` | `--reject` and `--exclude` while mirroring (after 2.5) ✅ | `Filter` |
| 2.7 | D | `feat/convert-links` | `rewrite_links` for HTML and CSS, then `convert`; tested with hand-made `SavedFile` entries ✅ | `convert`, `html`, `css` |
| 2.8 | Theo | `docs/repo-readme-flags` | README: all flags with examples; CHANGELOG entry (end of the phase) ✅ | |

**Research:** A: starting a child process; process groups. B: `governor` quotas;
`tokio::task::JoinSet`; `Arc` and `Mutex`. C: queues and visited sets; limiting parallel tasks.
D: relative paths between two files.

### Phase 3: finishing

| Step | Who | Branch | Task |
|---|---|---|---|
| 3.1 | D | `test/convert-end-to-end` | `--convert-links` tested on the real program ✅ |
| 3.2 | A | `test/background-combinations` | `-B` with `-i` and with `--mirror`, on the real program ✅ |
| 3.3 | C | `test/crawl-rate-limit` | `--rate-limit` while mirroring, on the real program ✅ |
| 3.4 | each owner | `fix/scope-short-name` | run your own checks of §6 with `./wget`; for each failure a test, then the fix ✅ |
| 3.5 | Theo | `chore/scaffold-remove-allow` | delete `#![allow(unused_variables)]` from `src/lib.rs`; owners fix what `clippy` then shows ✅ |
| 3.6 | Theo | `docs/repo-readme-final` | README, CONTRIBUTING and CHANGELOG final, checked by all ✅ |
| 3.7 | all four | | build `./wget`, then run every check of §6 in order, in an empty folder outside the repo |
| 3.8 | Theo | `develop` into `main` | in the repository settings turn on **Allow merge commits**; the team reviews the PR together; merge with **Create a merge commit**. **Once.** |

**Research:** all: how to explain what the mirror of `theuselessweb.com` can and cannot do.

---

## 6. Test strategy and checks

| Level | Where | Share | Tests |
|---|---|---|---|
| Unit | inside each module, `#[cfg(test)]` | most | one function at a time |
| End-to-end | `tests/` | some | the real program against a local test site |
| By hand | Phase 3 | few | the checks below on real sites |

Every behaviour behind the checks has a test, and the checks on real sites are also tried by hand.
No percentage target. Not tested first: `main.rs`, stubs, README.

### The checks

In the commands, `IMAGE` is `https://pbs.twimg.com/media/EMtmPFLWkAA8CIS.jpg` and `DATA` is
`https://assets.01-edu.org/wgetDataSamples`.

| # | Who | Run | Expected |
|---|---|---|---|
| 1 | B | `./wget IMAGE` | `EMtmPFLWkAA8CIS.jpg` is saved |
| 2 | B | `./wget` with any file link you like | that file is saved |
| 3 | B | `./wget https://golang.org/dl/go1.16.3.linux-amd64.tar.gz` | file saved; start and finish time as `yyyy-mm-dd hh:mm:ss`; `200 OK`; size in bytes and MB or GB; name and path |
| 4 | A, B | `./wget DATA/Sample.zip` | file saved; the bar shows KiB or MiB, percentage and time left, and moves smoothly |
| 5 | A | `./wget -O=test_20MB.zip DATA/20MB.zip` | `test_20MB.zip` is saved |
| 6 | A | `./wget -O=test_20MB.zip -P=~/Downloads/ DATA/20MB.zip` | the file is in `~/Downloads/` |
| 7 | B | `./wget --rate-limit=300k DATA/20MB.zip` | always below 300 KB/s |
| 8 | B | `./wget --rate-limit=700k DATA/20MB.zip` | always below 700 KB/s |
| 9 | B | `./wget --rate-limit=2M DATA/20MB.zip` | always below 2 MB/s |
| 10 | B | `./wget -i=downloads.txt`, listing `DATA/Image_20MB.zip`, `DATA/20MB.zip`, `DATA/Image_10MB.zip` | all three saved, downloaded at the same time |
| 11 | A | `./wget -B DATA/20MB.zip` | the screen shows only `Output will be written to "wget-log".`; the log has start, status, size, saving, `Downloaded` and finish lines; the file is complete |
| 12 | D | `./wget --mirror --convert-links http://corndog.io/` | `index.html` works in a browser |
| 13 | C | `./wget --mirror https://oct82.com/` | `index.html` works in a browser |
| 14 | C | delete `oct82.com/`, then `./wget --mirror --reject=gif https://oct82.com/` | it works and has no GIF files |
| 15 | C | `./wget --mirror https://trypap.com/` | the folder has `css`, `img`, `index.html` |
| 16 | C | delete `trypap.com/`, then `./wget --mirror -X=/img https://trypap.com/` | the folder has `css`, `index.html` |
| 17 | C | `./wget --mirror https://theuselessweb.com/` | the saved page opens in a browser; its button, which needs JavaScript we do not download, may not work. Without `--convert-links` a page opened from disk also has no styling, because it asks for `/css/style.css` from the disk's root |
| 18 | C | `./wget --mirror` with any website you like | the site is mirrored |
| 19 | C | any mirror | quick; no address is requested twice |
| 20 | all | read the code | clean, commented, no warnings |

Delete the old folder before checks 14 and 16, or the old files stay and the check fails. Where a
result looks odd, try the same flags with real `wget`.

### The tests behind them

| Checks | Tests |
|---|---|
| 1–3 | `single::downloads_file_with_url_name`, `single::follows_redirect`, `single::bare_url_saves_index_html`, `single::unknown_size`, `single::prints_start_and_finish_time`, `single::prints_status`, `single::fails_on_404`, `single::prints_raw_and_rounded_size`, `single::prints_saving_path` |
| 4 | `single::large_file_is_identical`, `progress::shows_amount_percent_speed_time_left`, `progress::reaches_100_percent` (both inside `output/progress.rs`) |
| 5–6 | `output_flags::renames_file`, `output_flags::saves_in_tilde_folder` |
| 7–9 | `rate_limit::stays_under_limit` (300k, 700k, 2M), `limiter::no_burst_after_waiting` (inside `download/limiter.rs`) |
| 10 | `batch::downloads_all_files`, `batch::one_bad_link_does_not_stop_others`, `batch::small_file_finishes_first` |
| 11 | `background::prints_only_message`, `background::log_has_expected_lines`, `background::file_is_complete` |
| 12 | `mirror::downloads_css_url_images`, `convert_links::css_background_points_to_local_file` |
| 13 | `mirror::relative_images_are_saved`, `mirror::follows_page_links` |
| 14, 16 | `filters::reject_gif_saves_no_gif`, `filters::exclude_img_leaves_css_and_index` |
| 15 | `mirror::saves_css_img_and_not_js` |
| 18 | `mirror::stays_on_same_host`, `mirror::follows_first_redirect_host`, `mirror::handles_link_loop`, `mirror::broken_link_is_reported_and_skipped` |
| 19 | `mirror::requests_each_url_once` |
| team decisions | `single::replaces_existing_file`, `background::replaces_old_log`, `batch::same_name_keeps_both` |
| flag errors (§4.6) | `cli::rejects_output_name_with_list`, `cli::rejects_output_name_with_mirror`, `cli::rejects_list_with_mirror`, `cli::rejects_list_with_url`, `cli::rejects_mirror_flags_without_mirror` (all inside `cli.rs`) |
| flag combinations (§4.6) | `batch::saves_in_folder`, `batch::obeys_rate_limit`, `mirror::saves_under_folder`, `mirror::obeys_rate_limit`, `background::works_with_list`, `background::works_with_mirror` |

---

## 7. Definition of Done

A step is done when:

- [ ] its test was committed before its code
- [ ] `cargo test`, `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` pass
- [ ] every public item has a `///` comment (what it does, what it takes, returns and errors);
      every module starts with a `//!` comment (why it exists)
- [ ] ordinary `//` comments explain only *why*
- [ ] no `unwrap()` or `expect()` outside tests
- [ ] no magic numbers: use the constants of §4.2
- [ ] if behaviour changed, Theo was told and updated the README and CHANGELOG
- [ ] Conventional Commits, rebased on `develop`, PR approved, no direct commits

---

## 8. Open decisions

| Question | Recommendation | Decides |
|---|---|---|
| Who takes which area? | keep the current plan until the team changes it | team |
| How does the crawl check a redirect before it is followed, so that no target is requested twice and none leads to another host or to a rejected or excluded address? Settle before step 1.3. | the crawl gets to check each redirect; this probably changes `new_client` or `open` | Theo, Marios |
| Proposed rules for §4.6: names taken from addresses, who calls `finish`, failures with `-i`, `convert` once per file. | agree on each before the first step it touches (1.1, 1.2, 2.4, 2.7) | team |
