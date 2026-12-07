# Concurrent Downloader

A small local download pipeline: a browser extension captures download URLs, a Rust HTTP listener queues them in a JSON file, and a separate Rust downloader fetches every pending file concurrently.

## How it works

```text
Browser download
      |
      v
Chrome extension (extension/)
      |  POST JSON { "url": "..." }
      v
Listener (listener/)          <-- Axum, 0.0.0.0:3000, POST /get-url
      |  appends to download_list.json
      v
download_list.json            <-- grouped by date, status tracks completion
      |
      v
Downloader (downloader/)      <-- one Tokio task per pending URL
      |
      v
$HOME/downloads/<YYYY-MM-DD>/<filename>
```

1. The extension listens for `chrome.downloads.onCreated` and forwards `http`/`https` URLs to the local listener.
2. The listener reads `download_list.json`, inserts the URL under today's date (`YYYY-MM-DD`) with `"status": false`, and writes the file back.
3. The downloader reads that file, skips items already marked complete, and downloads the rest in parallel with `tokio::task::JoinSet`.
4. Each file is streamed to disk. On success the item's `status` is set to `true` and the JSON file is rewritten.

## Layout

| Path | Role |
| --- | --- |
| `listener/` | Axum server that accepts URLs and updates the queue |
| `downloader/` | Concurrent downloader that drains pending items |
| `extension/` | Manifest V3 Chrome extension that intercepts downloads |
| `download_list.json` | Shared queue, keyed by date |

### Queue format

```json
{
  "2026-11-30": [
    {
      "url": "https://example.com/file.mp3",
      "status": false
    }
  ]
}
```

`status: false` means pending. `status: true` means the downloader finished that URL. Files are saved under `$HOME/downloads/<date>/<filename>`, where the filename is the last path segment of the URL.

## Requirements

- Rust (edition 2024) and Cargo
- A Chromium-based browser if you want the extension
- Network access for the downloader

## Setup

### 1. Queue file

The listener looks for `./download_list.json` in its working directory. From the repo root, start with an empty object if the file is missing or you want a clean queue:

```json
{}
```

### 2. Downloader environment

Create `downloader/.env` (it is gitignored):

```env
HOME=/Users/you
JSON=/absolute/path/to/concurrent_downloader/download_list.json
```

- `HOME` is the parent of the `downloads/` output directory.
- `JSON` is the absolute path to the shared queue file. The downloader does not assume a working directory, so this should be absolute.

`dotenvy` loads this file when the downloader starts. You can also export the same variables in the shell instead.

## Run

Start the listener from the **repository root** so `./download_list.json` resolves correctly:

```sh
cargo run --manifest-path listener/Cargo.toml
```

It listens on `0.0.0.0:3000`.

| Method | Path | Body | Success |
| --- | --- | --- | --- |
| `GET` | `/` | — | `Hello World` |
| `POST` | `/get-url` | `{"url":"https://example.com/file"}` | `202` with `Added new date` or `Added new URL` |

Then run the downloader whenever you want the queue drained:

```sh
cargo run --manifest-path downloader/Cargo.toml
```

Pending items are downloaded concurrently. Completed URLs are printed and marked `status: true`. Failures are printed and left pending so a later run can retry them.

### Load the extension

1. Open `chrome://extensions`.
2. Enable **Developer mode**.
3. Choose **Load unpacked** and select the `extension/` directory.

The extension posts to `http://127.0.0.1:3030/add`. The listener currently accepts `POST /get-url` on port **3000**. Those do not match, so the extension will not enqueue URLs until one side is updated. You can still add URLs with `curl`:

```sh
curl -X POST http://127.0.0.1:3000/get-url \
  -H 'Content-Type: application/json' \
  -d '{"url":"https://example.com/file.mp3"}'
```

Canceling the browser's own download is optional and commented out in `extension/background.js`.

## Notes

- The listener and downloader are separate processes. The listener only queues URLs; run the downloader to fetch them.
- The listener binds all interfaces (`0.0.0.0`), but the extension and examples use localhost.
- The listener expects `download_list.json` to already exist and contain valid JSON.
- Two writers update the same JSON file without locking. Avoid running the listener and downloader at the same time, or one write can overwrite the other.
- The downloader keeps only unfinished items in memory, then writes that filtered map back. A run that completes some items will drop already-finished entries from `download_list.json`.
