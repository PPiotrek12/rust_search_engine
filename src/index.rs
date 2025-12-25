use std::collections::{HashMap, HashSet};

use regex::Regex;

use crate::types::Document;

pub fn tokenize(text: &str) -> Vec<String> {
    // Basic tokenizer: keep ASCII words, lowercase, ignore very short tokens.
    let re = Regex::new(r"[A-Za-z]{3,}").expect("regex should compile");
    re.find_iter(text)
        .map(|m| m.as_str().to_ascii_lowercase())
        .collect()
}

pub fn index_document(inverted_index: &mut HashMap<String, Vec<usize>>, doc: &Document) {
    let mut unique_words = HashSet::new();
    for word in tokenize(&doc.content) {
        if unique_words.insert(word.clone()) {
            inverted_index.entry(word).or_default().push(doc.id);
        }
    }
}
