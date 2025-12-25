use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Document {
    pub id: usize,
    pub url: String,
    pub title: String,
    pub content: String,
}

#[derive(Clone, Debug)]
pub struct SearchEngine {
    pub documents: Vec<Document>,
    pub inverted_index: HashMap<String, Vec<usize>>, // word -> doc ids
}
