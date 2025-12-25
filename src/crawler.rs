use std::collections::{HashMap, HashSet, VecDeque};

use anyhow::{Context, Result};
use reqwest::blocking::Client;
use scraper::{Html, Selector};
use url::Url;

use crate::index::index_document;
use crate::types::Document;

pub fn crawl_and_index(
    client: &Client,
    seeds: &[&str],
    max_pages: usize,
) -> Result<(Vec<Document>, HashMap<String, Vec<usize>>)> {
    let mut documents = Vec::new();
    let mut inverted_index: HashMap<String, Vec<usize>> = HashMap::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut queued: HashSet<String> = HashSet::new();
    let mut queue: VecDeque<String> = seeds.iter().map(|s| s.to_string()).collect();

    for s in &queue {
        queued.insert(s.clone());
    }

    while let Some(url) = queue.pop_front() {
        queued.remove(&url);
        if documents.len() >= max_pages {
            break;
        }
        if !seen.insert(url.clone()) {
            continue;
        }

        let html = match fetch_page(client, &url) {
            Ok(h) => h,
            Err(err) => {
                eprintln!("Fetch failed for {url}: {err:?}");
                continue;
            }
        };

        let (title, content) = extract_text(&html);
        let doc = Document {
            id: documents.len(),
            url: url.clone(),
            title,
            content: content.clone(),
        };

        index_document(&mut inverted_index, &doc);
        documents.push(doc);

        let links = extract_links(&html, &url);
        for link in links {
            if documents.len() + queue.len() >= max_pages * 3 {
                break;
            }
            if !seen.contains(&link) && queued.insert(link.clone()) {
                queue.push_back(link);
            }
        }
    }

    Ok((documents, inverted_index))
}

fn fetch_page(client: &Client, url: &str) -> Result<String> {
    let resp = client
        .get(url)
        .send()
        .with_context(|| format!("request failed for {url}"))?
        .error_for_status()
        .with_context(|| format!("non-success status for {url}"))?;

    resp.text().with_context(|| format!("reading body for {url}"))
}

fn extract_text(html: &str) -> (String, String) {
    let document = Html::parse_document(html);
    let selector = Selector::parse("title, body").expect("selector should compile");

    let mut title = String::from("(no title)");
    let mut collected = String::new();

    for element in document.select(&selector) {
        if element.value().name() == "title" {
            let text: String = element.text().collect();
            if !text.trim().is_empty() {
                title = text.trim().to_string();
            }
        } else {
            let text: String = element.text().collect();
            collected.push_str(&text);
            collected.push(' ');
        }
    }

    (title, collected)
}

fn extract_links(html: &str, base_url: &str) -> Vec<String> {
    let base = match Url::parse(base_url) {
        Ok(u) => u,
        Err(_) => return Vec::new(),
    };

    let document = Html::parse_document(html);
    let selector = Selector::parse("a[href]").expect("selector should compile");
    let mut links = Vec::new();
    let mut uniq = HashSet::new();

    for element in document.select(&selector) {
        if let Some(href) = element.value().attr("href") {
            if href.starts_with('#') {
                continue;
            }

            let resolved = if let Ok(abs) = base.join(href) {
                abs
            } else if let Ok(abs) = Url::parse(href) {
                abs
            } else {
                continue;
            };

            if resolved.scheme() == "http" || resolved.scheme() == "https" {
                let normalized = resolved.to_string();
                if uniq.insert(normalized.clone()) {
                    links.push(normalized);
                }
            }
        }
    }

    links
}
