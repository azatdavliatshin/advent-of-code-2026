# Advent of Code 2026 — Rust

My solutions for [Advent of Code 2026](https://adventofcode.com/2026), written in Rust while learning the language from scratch.

- Solutions are written by hand, without AI assistance.
- A new puzzle unlocks daily at 00:00 EST (UTC-5).
- Puzzle text and personal inputs are **not** part of this repository, as requested by the Advent of Code author.

The rest of this file is a setup guide: what to create, in what order, and how to run it.

---

## 0. Install Rust

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustc --version && cargo --version
rustup component add clippy rustfmt
```

Editor: the `rust-analyzer` extension.

---

## 1. Layout

```
advent-of-code-2026/
├── Cargo.toml              # workspace
├── Cargo.lock              # committed
├── README.md
├── .gitignore
├── .session                # session cookie, NOT in git
├── fetch/                  # job: downloads puzzle + input, scaffolds the day
│   ├── Cargo.toml
│   └── src/main.rs
├── solutions/              # one binary per day
│   ├── Cargo.toml
│   └── src/bin/
│       ├── day01.rs
│       └── ...
├── templates/
│   └── day.rs.tmpl         # template that fetch copies into solutions/src/bin/
├── inputs/                 # dayNN.txt, NOT in git
├── puzzles/                # dayNN.md, NOT in git
├── launchd/
│   └── com.azat.aoc-fetch.plist
└── logs/                   # launchd output, NOT in git
```

---

## 2. Setup steps

### 2.1 Git and workspace

```sh
git init
```

Root `Cargo.toml`:

```toml
[workspace]
resolver = "3"
members = ["fetch", "solutions"]
```

### 2.2 Crates

```sh
cargo new fetch --bin --vcs none
cargo new solutions --bin --vcs none
mkdir -p solutions/src/bin templates inputs puzzles launchd logs
rm solutions/src/main.rs      # solutions live in src/bin/, main.rs is not needed
```

Cargo treats every `solutions/src/bin/dayNN.rs` file as a separate binary.

### 2.3 `.gitignore`

```gitignore
/target
/inputs
/puzzles
/logs
.session
.DS_Store
```

### 2.4 Session cookie

1. Open adventofcode.com in a browser where you are logged in.
2. DevTools → Application (Storage) → Cookies → copy the value of `session`.
3. Save it to a file and restrict permissions:

```sh
pbpaste > .session && chmod 600 .session
```

The cookie lasts about a month, which covers the whole event. Never commit or share it.

### 2.5 Day template `templates/day.rs.tmpl`

What it should contain:

- reading the input from `inputs/dayNN.txt`
  (either `std::fs::read_to_string` at runtime or `include_str!` at compile time);
- `part1` and `part2` functions that take `&str` and return the answer;
- a `main` that prints both answers;
- a `#[cfg(test)]` module with a test for the example from the puzzle text.

The day-number placeholder (for example `{{DAY}}`) is replaced by the job when copying.

---

## 3. The `fetch` job — specification

### What it does

1. Determines the day: command-line argument, defaulting to "today in EST".
2. Checks that the day is already unlocked. If not, exits without making requests.
3. Downloads the input → `inputs/dayNN.txt` (only if the file does not exist).
4. Downloads the puzzle page, extracts the text → `puzzles/dayNN.md`.
5. Copies the template → `solutions/src/bin/dayNN.rs` (only if the file does not exist — **never overwrite a solution**).

### Endpoints

| What | URL |
|---|---|
| Puzzle | `https://adventofcode.com/2026/day/N` (N without a leading zero) |
| Input | `https://adventofcode.com/2026/day/N/input` |

- Auth: `Cookie: session=<value>` header.
- The puzzle text lives in `<article class="day-desc">`. A second such block appears on the page once part one is solved.

### Requirements

- **Idempotent.** Re-running breaks nothing and downloads nothing twice.
- **Part two.** A flag to re-download only the puzzle text (for example `--refresh`), leaving the input untouched.
- **Be polite to the site** (community automation guidelines):
  - no requests before the day unlocks;
  - cache everything, never download the same thing twice;
  - no retry loops; on error, exit with a non-zero code;
  - a `User-Agent` that points to this repository or a contact e-mail.
- **Errors.** Clear messages for: missing `.session`, 400/500 (expired cookie), 404 (day not unlocked yet).
- **Paths.** Do not depend on the current directory: launchd does not start from the repo root
  (either set `WorkingDirectory` in the plist or accept the repo path as an argument).

### Crates worth a look

| Task | Options |
|---|---|
| HTTP | `ureq` (simple, blocking) or `reqwest` with the `blocking` feature |
| HTML parsing | `scraper` |
| HTML → Markdown | `htmd` or `html2md` |
| Dates and time zones | `jiff` or `chrono` + `chrono-tz` |
| Arguments | `std::env::args` to start, `clap` later |
| Errors | `anyhow` |

Add with `cargo add -p fetch <crate>`. Docs: https://docs.rs

### Suggested build order

1. Read `.session`, download the input for the day given as an argument, print to stdout.
2. Save to a file; skip if the file exists.
3. Default day from the current date in EST, plus the "already unlocked" check.
4. Download and save the puzzle text.
5. Copy the template with the day number substituted.
6. `--refresh` flag, error handling, `User-Agent`.

Previous years are always available, so making the year a parameter helps with testing.

---

## 4. Daily loop

```sh
# fetch the day (if launchd did not run, or for a specific day)
cargo run -p fetch              # today
cargo run -p fetch -- 3         # a specific day

# solve
cargo test -p solutions --bin day01             # tests on the example
cargo run  -p solutions --bin day01             # answer for the real input
cargo run  -p solutions --bin day01 --release   # if it is slow

# after submitting part one, pull part two
cargo run -p fetch -- 1 --refresh

# before committing
cargo fmt --all
cargo clippy --workspace
```

---

## 5. Scheduling with launchd (macOS)

### 5.1 Build the release binary

```sh
cargo build -p fetch --release
# result: target/release/fetch
```

Rebuild after every change to the job.

### 5.2 `launchd/com.azat.aoc-fetch.plist`

Replace `/ABSOLUTE/PATH/TO` with the real location of the repository.

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.azat.aoc-fetch</string>

    <key>ProgramArguments</key>
    <array>
        <string>/ABSOLUTE/PATH/TO/advent-of-code-2026/target/release/fetch</string>
    </array>

    <key>WorkingDirectory</key>
    <string>/ABSOLUTE/PATH/TO/advent-of-code-2026</string>

    <!-- local time: one minute after unlock (09:01 in UTC+4) -->
    <key>StartCalendarInterval</key>
    <dict>
        <key>Hour</key>
        <integer>9</integer>
        <key>Minute</key>
        <integer>1</integer>
    </dict>

    <key>StandardOutPath</key>
    <string>/ABSOLUTE/PATH/TO/advent-of-code-2026/logs/fetch.log</string>
    <key>StandardErrorPath</key>
    <string>/ABSOLUTE/PATH/TO/advent-of-code-2026/logs/fetch.err.log</string>
</dict>
</plist>
```

Notes:

- absolute paths only; `~` and `$HOME` are not expanded;
- launchd has a minimal `PATH`, which is why it runs the built binary rather than `cargo run`;
- the schedule uses the system time zone, so adjust `Hour` to match 00:00 EST where you are;
- if the Mac is asleep at the scheduled time, the job runs on wake; if it is powered off, it does not (run it manually).

### 5.3 Install and manage

```sh
cp launchd/com.azat.aoc-fetch.plist ~/Library/LaunchAgents/
plutil -lint ~/Library/LaunchAgents/com.azat.aoc-fetch.plist

# enable
launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/com.azat.aoc-fetch.plist

# run right now (smoke test)
launchctl kickstart gui/$(id -u)/com.azat.aoc-fetch

# status (check the last exit code)
launchctl print gui/$(id -u)/com.azat.aoc-fetch

# disable (after the event, or before editing the plist)
launchctl bootout gui/$(id -u)/com.azat.aoc-fetch

# logs
tail -f logs/fetch.log logs/fetch.err.log
```

After changing the plist: `bootout` → copy again → `bootstrap`.

---

## 6. Setup checklist

- [ ] Rust installed, `cargo --version` works
- [ ] `git init`, root `Cargo.toml`, `.gitignore`
- [ ] `fetch` and `solutions` crates and folders created
- [ ] `.session` in place with `chmod 600`
- [ ] `templates/day.rs.tmpl` written
- [ ] `fetch` downloads the input and puzzle text (tested on a previous year)
- [ ] `fetch` scaffolds the day from the template and does not overwrite an existing file
- [ ] release build, plist installed, `kickstart` ran, logs are clean
- [ ] `git status` shows no `inputs/`, `puzzles/`, or `.session`

---

## 7. Cargo cheat sheet

| Command | What it does |
|---|---|
| `cargo check` | fast type check without building |
| `cargo build` / `--release` | build (debug / optimized) |
| `cargo run -p <crate> --bin <name> -- <args>` | run; arguments go after `--` |
| `cargo test -p solutions --bin dayNN` | tests for one day |
| `cargo test -- --nocapture` | show `println!` output in tests |
| `cargo add -p <crate> <dep>` | add a dependency |
| `cargo fmt --all` | format |
| `cargo clippy --workspace` | linter, with useful hints for beginners |
| `cargo doc --open` | docs for your dependencies |

References: [The Rust Book](https://doc.rust-lang.org/book/), [Rust by Example](https://doc.rust-lang.org/rust-by-example/), [std](https://doc.rust-lang.org/std/).
