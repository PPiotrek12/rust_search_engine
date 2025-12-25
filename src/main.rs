use anyhow::Result;
use reqwest::blocking::Client;
use std::sync::Arc;
use std::thread;

mod crawler;
mod index;
mod search;
mod server;
mod snippet;
mod types;

use crate::crawler::crawl_and_index;
use crate::types::SearchEngine;

fn main() -> Result<()> {
    let seeds = vec![
        "https://en.wikipedia.org/wiki/Rust_(programming_language)",
        "https://en.wikipedia.org/wiki/Web_search_engine",
        "https://en.wikipedia.org/wiki/Information_retrieval",
        "https://www.rust-lang.org/",
        "https://doc.rust-lang.org/book/",
    ];

    let client = Client::builder()
        .user_agent("mini-search-bot/0.1")
        .build()?;

    let (documents, inverted_index) = crawl_and_index(&client, &seeds, 100)?;
    let engine = Arc::new(SearchEngine {
        documents,
        inverted_index,
    });

    println!(
        "Indexed {} documents. TCP: 127.0.0.1:7878, HTTP UI: http://127.0.0.1:8080",
        engine.documents.len()
    );

    let http_engine = Arc::clone(&engine);
    let http_handle = thread::spawn(move || {
        if let Err(err) = server::run_http(http_engine) {
            eprintln!("HTTP server error: {err:?}");
        }
    });

    server::run_tcp(engine)?;
    let _ = http_handle.join();
    Ok(())
}
