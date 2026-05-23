# todo-egui-sqlite

A proof-of-concept todo app demonstrating **egui + rusqlite** targeting both
native desktop and the browser (WebAssembly), with persistent SQLite storage
on both platforms.

| Platform | GUI       | SQLite backend     | Storage           |
|----------|-----------|--------------------|-------------------|
| Desktop  | eframe    | libsqlite3-sys     | `todos.db` file   |
| Browser  | eframe    | sqlite-wasm-rs     | OPFS (SAH-pool)   |

## How it works

- **rusqlite ≥ 0.39** ships a default feature `ffi-sqlite-wasm-rs` that swaps
  `libsqlite3-sys` for `sqlite-wasm-rs` on `wasm32-unknown-unknown` builds.
  This means the same `rusqlite::Connection` API works on both targets.

- On the browser side, `sqlite-wasm-rs` provides an **OPFS SAH-pool VFS** that
  stores SQLite pages in the browser's Origin Private File System.  Data
  survives page reloads and browser restarts — just like a file on disk.
  The SAH-pool VFS does **not** require COOP/COEP response headers, so it
  works on any static file server.

- If OPFS isn't available (e.g. older browser, non-secure context), the app
  falls back to an in-memory database and logs a warning to the console.

## Prerequisites

```
rustup target add wasm32-unknown-unknown   # for web builds
cargo install trunk                         # wasm bundler
```

### Note on sqlite-wasm-rs compilation

Current `sqlite-wasm-rs` 0.5.x releases do not expose the older
`precompiled` cargo feature. This project therefore uses a plain
`sqlite-wasm-rs = "0.5"` dependency.

Native desktop builds are verified to work with:

```bash
cargo run
```

The wasm path still depends on the local C toolchain used by
`sqlite-wasm-rs`. On this Windows setup, `cargo check --target
wasm32-unknown-unknown` currently fails inside `sqlite-wasm-rs`'s build
script while compiling its shim sources with `clang`, so browser builds may
require a different host toolchain or an upstream crate fix.

## Build & run

### Desktop (native)

```bash
cargo run
```

Opens a native window.  Data persists to `todos.db` in the working directory.

### Browser (wasm)

```bash
trunk serve
```

Opens `http://127.0.0.1:8080`.  Data persists in the browser's OPFS
(check DevTools → Application → Storage → Origin Private File System).

### Release build (wasm)

```bash
trunk build --release
```

Output lands in `dist/`.  Serve with any static file server.

## Project structure

```
Cargo.toml          Platform-conditional deps
index.html          Trunk entry point for wasm
src/
  main.rs           Entry points for native & wasm (OPFS VFS init lives here)
  app.rs            egui App — the UI
  db.rs             Thin rusqlite wrapper — CRUD for todos
```

## Known limitations / things to explore

- **sqlite-wasm-rs is not thread-safe** (`SQLITE_THREADSAFE=0`).
  Fine for this PoC since egui's update loop is single-threaded, but heavy
  queries would block rendering.  A production app might offload DB work
  to a Web Worker via message passing.

- **SAH-pool VFS pre-allocates file handles** — the default pool size is
  usually 6 files.  This is plenty for a single-database app but could
  matter if you open many databases.

- **No WAL mode on OPFS** — the SAH-pool VFS doesn't support WAL journaling.
  Default (DELETE) journal mode works fine.

- On native, you could swap `Connection::open("todos.db")` for an
  XDG-compliant path via `dirs::data_dir()` for a real app.

## License

Public domain / MIT — do whatever you want with it.
