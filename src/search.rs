use std::collections::HashMap;

use crate::index::tokenize;
use crate::snippet::make_snippet;
use crate::types::SearchEngine;

pub struct SearchResult {
    pub doc_id: usize,
    pub score: usize,
    pub snippet: String,
}

pub fn search(engine: &SearchEngine, query: &str, limit: usize) -> Vec<SearchResult> {
    let tokens = tokenize(query);
    let mut scores: HashMap<usize, usize> = HashMap::new();
    for token in &tokens {
        if let Some(ids) = engine.inverted_index.get(token) {
            for id in ids {
                *scores.entry(*id).or_insert(0) += 1;
            }
        }
    }

    let mut ranked: Vec<(usize, usize)> = scores.into_iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1));
    ranked.truncate(limit);

    let mut results = Vec::new();
    for (doc_id, score) in ranked {
        if let Some(doc) = engine.documents.iter().find(|d| d.id == doc_id) {
            let snippet = make_snippet(&doc.content, &tokens);
            results.push(SearchResult {
                doc_id,
                score,
                snippet,
            });
        }
    }

    results
}
