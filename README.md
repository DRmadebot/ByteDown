<p align="center">
  <img src="docs/logo.png" alt="bytedown logo: open jaws with arrow-shaped teeth" width="200">
</p>

<h1 align="center">ByteDown</h1>

<p align="center">
  A concurrent command-line download manager written in Rust, built on Tokio and Reqwest.
  <br />
  Streaming downloads, live progress, resume across sessions, and interactive pause and cancel.
</p>

<p align="center">
  <img alt="Version 0.1.0" src="https://img.shields.io/badge/version-0.1.0-c85123">
  <img alt="Rust edition 2024" src="https://img.shields.io/badge/Rust-edition%202024-orange?logo=rust">
  <img alt="Async runtime: Tokio" src="https://img.shields.io/badge/async-Tokio-blue">
  <img alt="Platform: 64-bit Windows" src="https://img.shields.io/badge/platform-Windows%20x64-lightgrey">
  <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-green">
</p>

<!-- Add a demo GIF here once recorded:
<p align="center"><img src="docs/demo.gif" alt="bytedown downloading, pausing and resuming files" width="720"></p>
-->

<p align="center">
  <img src="docs/screenshot.png" alt="bytedown welcome screen with its logo, save and settings paths, and command list" width="720">
</p>

---

## Contents

- [Overview](#overview)
- [Features](#features)
- [Installation](#installation)
- [Usage](#usage)
- [Configuration](#configuration)
- [Files and data](#files-and-data)
- [Architecture](#architecture)
- [Concurrency model](#concurrency-model)
- [Life of a download](#life-of-a-download)
- [Resume and retry](#resume-and-retry)
- [Database](#database)
- [Design decisions](#design-decisions)
- [Project structure](#project-structure)
- [Development](#development)
- [Troubleshooting](#troubleshooting)
- [Known limitations](#known-limitations)
- [Roadmap](#roadmap)

## Overview

`bytedown` downloads one or many files from the command line. Requests go into an async queue served by a pool of workers (four by default). While downloads run, you can add more, pause, resume and cancel them, and look at past downloads.

The project was built in phases as a deliberate exercise in systems-level Rust: async I/O, concurrency primitives, HTTP semantics and file handling.

## Features

| Area | What you get |
|---|---|
| **Transfer** | Response bodies are streamed to disk chunk by chunk |
| **Concurrency** | A fixed worker pool, configurable, 4 by default |
| **Control** | Pause, resume and cancel by ID while downloads run |
| **Resume** | HTTP `Range` requests, in the same session or a later one |
| **Safety** | `.part` files, `If-Range` change detection, never overwrites |
| **Resilience** | Timeouts, and retries with exponential backoff |
| **History** | Status, progress and errors saved in SQLite |
| **Interface** | Interactive session, progress bars, spinners, summary line |
| **Setup** | Per-user `config.toml`, sensible defaults |

## Installation

### Download the release (64-bit Windows)

1. Get `bytedown.exe` from the [Releases page](https://github.com/DRmadebot/bytedown/releases).
2. Double-click it, or run `.\bytedown.exe` from a terminal.

The MSVC build links the C runtime statically, so no Visual C++ Redistributable is needed.

### Build from source

You need the [Rust toolchain](https://rustup.rs/) 1.88 or newer.

```powershell
git clone https://github.com/DRmadebot/bytedown.git
cd bytedown
cargo build --release
.\target\release\bytedown.exe
```

## Usage

### Command line

| Command | What it does |
|---|---|
| `bytedown` | Starts an interactive session |
| `bytedown get <URL> [DEST] ...` | Downloads one or more files |
| `bytedown resume <ID>` | Resumes a paused, interrupted or failed download |
| `bytedown history` | Lists past downloads, newest first, then exits |
| `bytedown --help` / `--version` | Help and version |

```powershell
# Save to your Downloads folder, named after the URL
bytedown get https://example.com/file.zip

# Choose a name or a path
bytedown get https://example.com/file.zip backup.zip
bytedown get https://example.com/file.zip D:\Archive\file.zip

# Several at once, with or without destinations
bytedown get https://example.com/a.iso https://example.com/b.iso D:\isos\b.iso
```

Quote any URL that contains `&`, or your shell will split it.

> [!NOTE]
> `get` and `resume` keep the session open after the downloads finish, so you can add more. Type `quit` to exit.

### Interactive commands

| Command | Effect |
|---|---|
| `add <url> [file]` | Start a download. The file path may contain spaces |
| `pause <id>` | Pause a download |
| `resume <id>` | Resume, including one from an earlier session |
| `cancel <id>` | Cancel and delete the partial file |
| `history` | Show past downloads |
| `help` or `?` | Show the command list |
| `quit` | Exit immediately, stopping any running downloads |
| `list` | Show this session's downloads |

### Where files are saved

```mermaid
flowchart TD
    A{Destination given?}
    A -->|No| B["Downloads folder + name from URL"]
    A -->|Yes| C{Existing folder?}
    C -->|Yes| D["That folder + name from URL"]
    C -->|No| E{"Bare name, e.g. video.mp4?"}
    E -->|Yes| F["Downloads folder + that name"]
    E -->|No| G["That path, made absolute"]
```

"Downloads folder" means `download_dir` from the config if set, otherwise your system Downloads folder. In names taken from a URL, control characters and `< > : " / \ | ? *` become `_`, trailing dots and spaces are removed, and an empty name becomes `download`.

If the file already exists, the new one is saved as `name (1).ext`, then `name (2).ext`, and so on.

### Exit codes

| Code | Meaning |
|---|---|
| `0` | No download failed |
| `1` | At least one download failed, or the program hit an error |
| `2` | Invalid command-line arguments |

## Configuration

Settings live in `%LOCALAPPDATA%\bytedown\config.toml`. A commented template is created on first run.

| Key | Default | Meaning |
|---|---|---|
| `workers` | `4` | Downloads active at once (at least 1) |
| `download_dir` | system Downloads | Default save folder, created if missing |
| `connect_timeout_secs` | `15` | Time allowed to connect (at least 1) |
| `read_timeout_secs` | `30` | Longest silence while reading (at least 1) |
| `retries` | `5` | Retries per download (`0` turns them off) |

```toml
workers = 6
download_dir = 'D:\Downloads'
retries = 3
```

Use single quotes for Windows paths. A misspelled key is reported as an error rather than ignored.

## Files and data

| File | Location | Purpose |
|---|---|---|
| `config.toml` | `%LOCALAPPDATA%\bytedown\` | Settings |
| `downloads.db` | `%LOCALAPPDATA%\bytedown\` | History and resume information |
| `<dest>.<hash>.part` | Next to the destination | Data received so far |
| `<dest>.<hash>.validator` | Next to the destination | `ETag` or `Last-Modified` for safe resume |

`<hash>` is a 16-digit FNV-1a hash of the URL, so two URLs aimed at one destination never share a partial file.

If you used an earlier build, a `downloads.db` in the current folder is copied to the new location when no database exists there yet.

## Architecture

### System overview

```mermaid
flowchart TB
    User([You])
    subgraph CLI["Binary: bytedown"]
        Main["main.rs<br/>clap + event loop"]
        Input["stdin thread"]
        UI["ui.rs<br/>progress bars"]
        Banner["banner.rs"]
        Hist["history.rs"]
    end
    subgraph Lib["Library: rust_downloader"]
        Queue["engine/queue.rs<br/>producer, workers, monitors"]
        Manager["engine/manager.rs<br/>control and status"]
        DL["engine/downloader.rs<br/>HTTP and files"]
        Store[("storage/<br/>SQLite")]
        Config["config.rs"]
        Paths["paths.rs"]
        Utils["utils.rs"]
    end
    Web([HTTP server])
    Disk[(File system)]

    User -->|keys| Input --> Main
    Main --> Banner
    Main --> Hist --> Store
    Main --> Config
    Main --> Paths
    Main -->|Request| Queue
    Main -->|pause, resume, cancel| Manager
    Queue --> DL
    Queue --> Store
    Manager -. watch .-> DL
    DL <--> Web
    DL --> Disk
    DL --> Utils
    DL -. Event .-> Main
    Main --> UI --> User
```

The engine is a library that draws nothing. It reports what happens as `Event` values, and the CLI decides how to show them. A GUI could consume the same events.

### Module dependencies

```mermaid
flowchart LR
    main --> ui
    main --> banner
    main --> history
    main --> queue
    main --> manager
    main --> config
    main --> paths
    main --> utils
    main --> database
    main --> downloads
    ui --> events
    banner --> config
    banner --> paths
    history --> downloads
    queue --> downloader
    queue --> manager
    queue --> events
    queue --> config
    queue --> database
    queue --> downloads
    downloader --> manager
    downloader --> events
    downloader --> utils
    config --> paths
```

### Startup by command

```mermaid
flowchart TD
    Start([bytedown]) --> Parse[Parse arguments]
    Parse --> Cfg[Load config.toml]
    Cfg --> Db[Open database]
    Db --> Which{Command}
    Which -->|history| H[Print table] --> End([Exit])
    Which -->|none| N[Welcome screen]
    Which -->|get| G["Validate URLs and destinations"]
    Which -->|resume| R["Load saved record"]
    N --> Mark["Mark old queued/downloading rows interrupted"]
    G --> Mark
    R --> Mark
    Mark --> Engine["Start input thread and engine"]
    Engine --> Loop["Event loop: input, events, engine exit"]
```

## Concurrency model

```mermaid
flowchart LR
    T["stdin thread<br/>(OS thread)"] -->|"mpsc: Input"| M["Main event loop<br/>tokio::select!"]
    M -->|"mpsc: Request"| P["Producer task"]
    P -->|"mpsc: Job"| R{{"Arc&lt;Mutex&lt;Receiver&gt;&gt;"}}
    R --> W1[Worker 1]
    R --> W2[Worker 2]
    R --> W3[Worker ...]
    R --> W4[Worker N]
    M -->|"watch: control"| W1
    W1 -->|"watch: status, progress"| Mon["Monitor task<br/>one per download"]
    Mon -->|spawn_blocking| DB[(SQLite)]
    W1 -->|"mpsc: Event"| M
```

Every worker has the same control, status, progress and event connections. Only worker 1's are drawn, to keep the diagram readable.

| Channel | Type | Carries | Why this type |
|---|---|---|---|
| Input | unbounded `mpsc` | Typed text and lines | Keystrokes must arrive in order |
| Requests | unbounded `mpsc` | What to download | The main loop never blocks when adding |
| Jobs | unbounded `mpsc` | Prepared downloads | Each job is handled exactly once |
| Control | `watch` | Running, Paused, Cancelled | Only the latest value matters |
| Status | `watch` | Download status | Only the latest value matters |
| Progress | `watch` | Bytes and total | The monitor samples it |
| Events | unbounded `mpsc` | Things to display | Decouples the engine from the UI |

## Life of a download

```mermaid
sequenceDiagram
    autonumber
    actor U as You
    participant M as Main loop
    participant P as Producer
    participant DB as SQLite
    participant W as Worker
    participant S as Server
    participant F as Disk
    participant Mon as Monitor

    U->>M: add URL
    M->>P: Request
    P->>P: Is destination busy?
    P->>DB: INSERT (queued)
    DB-->>P: ID
    P->>Mon: spawn
    P->>W: Job
    W-->>M: Started
    W->>S: GET
    S-->>W: 200 OK + headers
    W->>F: write .validator
    loop each chunk
        S-->>W: bytes
        W->>F: append to .part
        W-->>M: Progress
    end
    loop about once a second
        Mon->>DB: save progress
    end
    W->>F: rename .part to final name
    W-->>M: Finished
    Mon->>DB: completed
    M-->>U: saved to path
```

### Status state machine

```mermaid
stateDiagram-v2
    [*] --> queued
    queued --> downloading: worker picks it up
    downloading --> paused: pause
    paused --> downloading: resume
    downloading --> completed: all bytes saved
    downloading --> failed: error or retries used up
    downloading --> cancelled: cancel
    paused --> cancelled: cancel
    queued --> interrupted: found at next start
    downloading --> interrupted: found at next start
    interrupted --> queued: resume by ID
    paused --> queued: resume in a later session
    failed --> queued: resume by ID
    completed --> [*]
    cancelled --> [*]
```

The diagram shows the logical flow. A resumed record keeps its old status in the database until a worker starts it.

### Pause and resume

```mermaid
sequenceDiagram
    actor U as You
    participant M as Manager
    participant W as Worker
    participant S as Server

    U->>M: pause 3
    M->>W: control = Paused
    W->>S: drop the connection
    W->>W: keep .part, wait
    U->>M: resume 3
    M->>W: control = Running
    W->>S: GET, Range from .part size
    S-->>W: 206 Partial Content
```

## Resume and retry

### Downloader logic

```mermaid
flowchart TD
    A([Start or restart]) --> B{Control?}
    B -->|Paused| B1[Wait for a change] --> B
    B -->|Cancelled| X([Delete partial files])
    B -->|Running| C{".part has data?"}
    C -->|Yes| D["Send Range, plus If-Range if saved"]
    C -->|No| E[Plain GET]
    D --> F{Response}
    E --> F
    F -->|"5xx or connection error"| G{Retries left?}
    G -->|Yes| H[Back off] --> A
    G -->|No| Z([Failed])
    F -->|206| I{Offset matches?}
    I -->|No| Z
    I -->|Yes| J[Append to .part]
    F -->|"200"| K[Write .part from the start]
    F -->|416| L{Server size?}
    L -->|"Equals .part"| Done([Finalize])
    L -->|Different| M[Delete .part] --> A
    L -->|Unknown| Z
    F -->|Other| Z
    J --> N{Stream}
    K --> N
    N -->|End| Done
    N -->|Pause or cancel| A
    N -->|Error| G
```

### What each response means

| Response | When | Action |
|---|---|---|
| `200 OK` | New download | Save from the start |
| `200 OK` | Reply to a `Range` request | Range ignored or file changed: restart |
| `206 Partial Content` | Resume | Check `Content-Range`, then append |
| `416 Range Not Satisfiable` | Resume | Finish if sizes match, restart if they differ |
| `5xx` | Any | Retry with backoff |
| Other errors | Any | Fail and report |

The validator is a strong `ETag` if the server sends one (weak `W/` tags are skipped), otherwise `Last-Modified`.

### Retry backoff

```mermaid
xychart-beta
    title "Wait before each retry (default 5 retries)"
    x-axis "Retry" [1, 2, 3, 4, 5]
    y-axis "Seconds" 0 --> 35
    bar [2, 4, 8, 16, 32]
```

The delay is capped at 32 seconds, so a higher `retries` value repeats 32 s. Five retries add up to 62 seconds of waiting. The count covers the whole download, not each interruption. Connection errors, broken streams and `5xx` responses are retried. `4xx` responses, redirect errors and disk errors are not.

### Finalizing without overwriting

```mermaid
flowchart TD
    A([.part complete]) --> B["Try to create the name with create_new"]
    B --> C{Result}
    C -->|Created| D["Rename .part over the empty placeholder"]
    D --> E([Saved])
    C -->|Already exists| F["Next name: file (1).ext"] --> B
    C -->|Other error| G([Failed])
```

Claiming the name first means two downloads finishing at the same moment cannot take the same file.

## Database

```mermaid
erDiagram
    downloads {
        INTEGER id PK
        TEXT url
        TEXT filename
        TEXT destination
        TEXT status
        INTEGER total_size "nullable"
        INTEGER downloaded_bytes
        TEXT created_at "Unix seconds"
        TEXT completed_at "nullable"
        TEXT error "nullable"
        TEXT etag "reserved"
        TEXT last_modified "reserved"
    }
```

The `etag` and `last_modified` columns are not written yet. The resume validator is kept in the `.validator` file.

## Design decisions

| Decision | Why |
|---|---|
| Worker pool instead of one task per URL | Active downloads stay bounded however many URLs are passed |
| Receiver lock released before downloading | Holding it would serialize the workers |
| Separate OS thread for reading input | A pending read never blocks the async runtime |
| `.part` files | An unfinished download is never left under its final name |
| Stable FNV-1a hash in partial names | The same URL maps to the same file across builds and sessions |
| One shared `reqwest::Client` | Workers reuse its connection pool |
| Engine emits events | It needs no knowledge of the terminal |
| Database monitor separate from the downloader | The downloader needs no knowledge of SQLite |
| `spawn_blocking` for the engine's database writes | SQLite writes don't stall async threads |
| Bundled SQLite and static CRT | Fewer things to install |

## Project structure

```text
bytedown/
├── .cargo/config.toml     # static C runtime for MSVC builds
├── assets/bytedown.ico    # Windows program icon
├── docs/logo.png
├── src/
│   ├── main.rs            # CLI, event loop, interactive commands
│   ├── lib.rs             # library root
│   ├── banner.rs          # welcome screen and help
│   ├── ui.rs              # progress bars, prompt, summary
│   ├── history.rs         # history table
│   ├── config.rs          # config.toml
│   ├── paths.rs           # data folder and destinations
│   ├── utils.rs           # URL checks, safe finalize, hash
│   ├── engine/
│   │   ├── mod.rs
│   │   ├── queue.rs       # producer, workers, monitors
│   │   ├── downloader.rs  # HTTP, streaming, resume, retry
│   │   ├── manager.rs     # control and status per download
│   │   └── events.rs      # engine-to-UI messages
│   └── storage/
│       ├── mod.rs
│       ├── database.rs    # schema
│       └── downloads.rs   # queries
├── tests/
│   ├── download.rs        # HTTP behaviour against a local server
│   └── state.rs           # manager and database
├── build.rs               # embeds the icon
├── check.ps1              # all checks
├── CHANGELOG.md
├── LICENSE.md
└── Cargo.toml
```

## Tech stack

| Crate | Purpose |
|---|---|
| [`tokio`](https://tokio.rs/) | Async runtime, tasks, channels |
| [`reqwest`](https://docs.rs/reqwest) | HTTP client with streaming bodies |
| [`futures-util`](https://docs.rs/futures-util) | `StreamExt` for the byte stream |
| [`clap`](https://docs.rs/clap) | Command-line parsing |
| [`indicatif`](https://docs.rs/indicatif) | Progress bars and spinners |
| [`console`](https://docs.rs/console) | Colours, key input, terminal size |
| [`rusqlite`](https://docs.rs/rusqlite) | SQLite (bundled) |
| [`serde`](https://serde.rs/) + [`toml`](https://docs.rs/toml) | Configuration |
| [`dirs`](https://docs.rs/dirs) | Downloads and app data folders |
| [`chrono`](https://docs.rs/chrono) | Dates in history |
| [`winresource`](https://docs.rs/winresource) | Program icon (build time) |

## Development

```powershell
.\check.ps1
```

This runs, in order, stopping at the first failure:

```mermaid
flowchart LR
    A["cargo fmt --check"] --> B["cargo clippy -D warnings"] --> C["cargo test"] --> D["cargo check"]
```

### Tests

```mermaid
pie showData title 15 automated tests
    "Utilities (src/utils.rs)" : 6
    "Download behaviour (tests/download.rs)" : 6
    "Manager and database (tests/state.rs)" : 3
```

| Area | Covered |
|---|---|
| Downloads | New file, `Range` + `If-Range`, changed file, `416`, retry after `503`, cancel cleanup |
| Files | Duplicate naming, no overwrite, 20 threads racing for one name, hash stability |
| State | Pause and cancel rules, busy destinations, database updates |

The download tests use a small local TCP server, so they need no internet access.

## Troubleshooting

| Problem | What to do |
|---|---|
| `... is already being downloaded` | That destination is active. Wait, cancel it, or pick another name |
| `Download N is completed, so it can't be resumed` | Only paused, interrupted and failed downloads can resume |
| `workers and timeouts must be at least 1` | Fix the value in `config.toml` |
| An error naming `config.toml` | Check for a misspelled key or bad quoting |
| New downloads sit waiting | Paused downloads still hold workers. Resume or cancel one |
| A `.part` file is left over | Resume that download by ID to finish it |

## Known limitations

- Run one instance at a time. Starting another marks the first one's unfinished rows as `interrupted`.
- Interrupted downloads are not restarted automatically. Use `resume <ID>`.
- A paused download keeps its worker, so pausing as many downloads as there are workers stalls the queue.
- Pause and cancel wait for a pending connection or retry delay to end.
- A queued download does not react to `pause` or `cancel` until a worker picks it up.
- Resume cannot detect a changed file if the server sends neither a strong `ETag` nor `Last-Modified`.
- Percent-encoded characters in URL file names are kept as is (`my%20file.zip`).
- File writes are synchronous inside async code.
- Only 64-bit Windows is released.

## Roadmap

```mermaid
flowchart LR
    P0["0 Setup"] --> P1["1 CLI"] --> P2["2 Streaming"] --> P3["3 Concurrency"] --> P4["4 Queue"] --> P5["5 Engine"] --> P6["6 SQLite"] --> P7["7 Reliability"] --> P8["8 Polish"] --> P9["9 Release"] -.-> P10["10 GUI"]
```

- [x] **Phase 0:** Rust fundamentals and project setup
- [x] **Phase 1:** Basic CLI downloader
- [x] **Phase 2:** Async streaming and progress bars
- [x] **Phase 3:** Concurrent downloads
- [x] **Phase 4:** Queue and concurrency limits
- [x] **Phase 5:** Modular engine, download manager, pause, resume and cancel
- [x] **Phase 6:** Persistent metadata and history (SQLite)
- [x] **Phase 7:** Reliability: file safety, retries and recovery
- [x] **Phase 8:** CLI polish and configuration
- [x] **Phase 9:** Testing, packaging and first release
- [ ] **Phase 10 (optional):** Desktop GUI with egui/eframe

See the [changelog](CHANGELOG.md) for release notes.

## License

Released under the [MIT License](LICENSE.md).

## Author

**Daksh Rishi** · [GitHub](https://github.com/DRmadebot)