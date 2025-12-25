# Mini Rust Search

A small crawling search engine with a TCP interface and a minimal HTTP UI.

## Example
![](readme_files/example.png)

## What it does

- Crawls from a seed list (Wikipedia + Rust docs) with a bounded BFS queue (default: 100 pages, queue capped at ~3x).
- Extracts title + body text, tokenizes ASCII words (>=3 chars), and builds an inverted index.
- Serves queries via:
	- TCP REPL on `127.0.0.1:7878`
	- HTTP UI on `http://127.0.0.1:8080` with simple styling
- Returns snippets around the first match of the query terms.

## Architecture (quick tour)

- `src/main.rs` – wires seeds, kicks off crawl, runs TCP + HTTP servers.
- `src/crawler.rs` – BFS crawler, link extraction/normalization, page fetch, text extraction.
- `src/index.rs` – tokenization and indexing per document.
- `src/search.rs` – scoring (term match counts) and snippet generation glue.
- `src/snippet.rs` – safe substring window around the first hit.
- `src/server.rs` – TCP loop and HTTP rendering (tiny_http).
- `src/types.rs` – `Document` and `SearchEngine` structs.

## Run

```bash
cargo run
```

- TCP: `nc 127.0.0.1 7878`
- HTTP: open http://127.0.0.1:8080

## Config knobs

- Seed URLs: `seeds` vector in `src/main.rs`.
- Crawl limit: `max_pages` argument passed to `crawl_and_index` in `src/main.rs`.
- Queue cap: inside `crawl_and_index` (currently `max_pages * 3`).

## Notes

- Uses blocking reqwest + tiny_http for simplicity; single-process, multi-threaded per connection.
- No robots/ETag/cache handling; keep limits modest and be polite with targets.
