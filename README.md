# Mini Rust Search

Prosty crawler + wyszukiwarka (TCP + HTTP UI).

## Uruchomienie

```bash
cargo run
```

- TCP: `nc 127.0.0.1 7878`
- HTTP UI: http://127.0.0.1:8080

## Ustawienia

- Seed URLs: `src/main.rs`
- Limit stron: `crawl_and_index` w `src/crawler.rs` (parametr `max_pages`, domyślnie 100)
