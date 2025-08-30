use super::{Index, IndexType, IndexStats};
use crate::storage::DocumentId;
use serde_json::Value;
use anyhow::Result;
use async_trait::async_trait;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use parking_lot::RwLock;
use ahash::AHashMap;

pub struct TextIndex {
    name: String,
    inverted_index: Arc<RwLock<AHashMap<String, HashSet<DocumentId>>>>,
    document_terms: Arc<RwLock<AHashMap<DocumentId, HashSet<String>>>>,
    stats: Arc<RwLock<IndexStats>>,
}

impl TextIndex {
    pub fn new(name: &str) -> Result<Self> {
        Ok(Self {
            name: name.to_string(),
            inverted_index: Arc::new(RwLock::new(AHashMap::new())),
            document_terms: Arc::new(RwLock::new(AHashMap::new())),
            stats: Arc::new(RwLock::new(IndexStats {
                key_count: 0,
                size_bytes: 0,
                height: 1,
                fill_factor: 0.0,
                operations: 0,
            })),
        })
    }

    fn tokenize(&self, text: &str) -> Vec<String> {
        text.to_lowercase()
            .split_whitespace()
            .map(|word| {
                word.chars()
                    .filter(|c| c.is_alphanumeric())
                    .collect::<String>()
            })
            .filter(|word| !word.is_empty() && word.len() > 2)
            .filter(|word| !self.is_stop_word(word))
            .collect()
    }

    fn is_stop_word(&self, word: &str) -> bool {
        matches!(word, 
            "the" | "be" | "to" | "of" | "and" | "a" | "in" | "that" | "have" |
            "i" | "it" | "for" | "not" | "on" | "with" | "he" | "as" | "you" |
            "do" | "at" | "this" | "but" | "his" | "by" | "from" | "they" |
            "she" | "or" | "an" | "will" | "my" | "one" | "all" | "would" |
            "there" | "their" | "what" | "so" | "up" | "out" | "if" | "about" |
            "who" | "get" | "which" | "go" | "me" | "when" | "make" | "can" |
            "like" | "time" | "no" | "just" | "him" | "know" | "take" | "people" |
            "into" | "year" | "your" | "good" | "some" | "could" | "them" | "see" |
            "other" | "than" | "then" | "now" | "look" | "only" | "come" | "its" |
            "over" | "think" | "also" | "back" | "after" | "use" | "two" | "how" |
            "our" | "work" | "first" | "well" | "way" | "even" | "new" | "want" |
            "because" | "any" | "these" | "give" | "day" | "most" | "us"
        )
    }

    fn extract_text_from_value(&self, value: &Value) -> String {
        match value {
            Value::String(s) => s.clone(),
            Value::Array(arr) => {
                arr.iter()
                    .map(|v| self.extract_text_from_value(v))
                    .collect::<Vec<String>>()
                    .join(" ")
            }
            Value::Object(obj) => {
                obj.values()
                    .map(|v| self.extract_text_from_value(v))
                    .collect::<Vec<String>>()
                    .join(" ")
            }
            _ => value.to_string(),
        }
    }

    pub fn search_text(&self, query: &str) -> Result<Vec<DocumentId>> {
        let query_terms = self.tokenize(query);
        let inverted_index = self.inverted_index.read();
        
        if query_terms.is_empty() {
            return Ok(Vec::new());
        }
        
        let mut result_docs: Option<HashSet<DocumentId>> = None;
        
        for term in query_terms {
            if let Some(docs) = inverted_index.get(&term) {
                match &result_docs {
                    None => result_docs = Some(docs.clone()),
                    Some(existing) => {
                        let intersection: HashSet<DocumentId> = 
                            existing.intersection(docs).cloned().collect();
                        result_docs = Some(intersection);
                    }
                }
            } else {
                return Ok(Vec::new());
            }
        }
        
        Ok(result_docs.unwrap_or_default().into_iter().collect())
    }

    pub fn search_phrase(&self, phrase: &str) -> Result<Vec<DocumentId>> {
        let terms = self.tokenize(phrase);
        if terms.is_empty() {
            return Ok(Vec::new());
        }
        
        let inverted_index = self.inverted_index.read();
        
        let first_term_docs = inverted_index.get(&terms[0])
            .map(|docs| docs.clone())
            .unwrap_or_default();
        
        if terms.len() == 1 {
            return Ok(first_term_docs.into_iter().collect());
        }
        
        let mut candidates = first_term_docs;
        
        for term in &terms[1..] {
            if let Some(term_docs) = inverted_index.get(term) {
                candidates = candidates.intersection(term_docs).cloned().collect();
            } else {
                return Ok(Vec::new());
            }
        }
        
        Ok(candidates.into_iter().collect())
    }

    pub fn get_stats(&self) -> IndexStats {
        self.stats.read().clone()
    }
}

#[async_trait]
impl Index for TextIndex {
    async fn insert(&self, key: DocumentId, _page_id: u64) -> Result<()> {
        Ok(())
    }

    async fn remove(&self, key: &DocumentId) -> Result<()> {
        let mut inverted_index = self.inverted_index.write();
        let mut document_terms = self.document_terms.write();
        
        if let Some(terms) = document_terms.remove(key) {
            for term in terms {
                if let Some(docs) = inverted_index.get_mut(&term) {
                    docs.remove(key);
                    if docs.is_empty() {
                        inverted_index.remove(&term);
                    }
                }
            }
            
            let mut stats = self.stats.write();
            stats.key_count -= 1;
            stats.operations += 1;
            stats.size_bytes = self.calculate_size();
        }
        
        Ok(())
    }

    async fn find(&self, _key: &DocumentId) -> Result<Option<u64>> {
        Ok(None)
    }

    async fn scan_all(&self) -> Result<Vec<(DocumentId, u64)>> {
        let document_terms = self.document_terms.read();
        let results = document_terms.keys()
            .map(|doc_id| (doc_id.clone(), 0))
            .collect();
        Ok(results)
    }

    async fn insert_document(&self, doc_id: &DocumentId, value: &Value) -> Result<()> {
        let text = self.extract_text_from_value(value);
        let terms: HashSet<String> = self.tokenize(&text).into_iter().collect();
        
        {
            let mut inverted_index = self.inverted_index.write();
            let mut document_terms = self.document_terms.write();
            
            if let Some(existing_terms) = document_terms.get(doc_id) {
                for term in existing_terms {
                    if let Some(docs) = inverted_index.get_mut(term) {
                        docs.remove(doc_id);
                        if docs.is_empty() {
                            inverted_index.remove(term);
                        }
                    }
                }
            }
            
            for term in &terms {
                inverted_index.entry(term.clone())
                    .or_insert_with(HashSet::new)
                    .insert(doc_id.clone());
            }
            
            document_terms.insert(doc_id.clone(), terms);
        }
        
        let mut stats = self.stats.write();
        stats.key_count += 1;
        stats.operations += 1;
        stats.size_bytes = self.calculate_size();
        
        Ok(())
    }

    async fn remove_document(&self, doc_id: &DocumentId, _value: &Value) -> Result<()> {
        self.remove(doc_id).await
    }

    async fn find_documents(&self, value: &Value) -> Result<Vec<(DocumentId, u64)>> {
        let text = self.extract_text_from_value(value);
        let doc_ids = self.search_text(&text)?;
        
        let results = doc_ids.into_iter()
            .map(|doc_id| (doc_id, 0))
            .collect();
            
        Ok(results)
    }

    async fn flush(&self) -> Result<()> {
        Ok(())
    }

    async fn drop(&self) -> Result<()> {
        let mut inverted_index = self.inverted_index.write();
        let mut document_terms = self.document_terms.write();
        
        inverted_index.clear();
        document_terms.clear();
        
        let mut stats = self.stats.write();
        stats.key_count = 0;
        stats.size_bytes = 0;
        
        Ok(())
    }

    fn key(&self) -> &str {
        &self.name
    }

    fn index_type(&self) -> IndexType {
        IndexType::Text
    }

    fn size_bytes(&self) -> usize {
        self.calculate_size()
    }
}

impl TextIndex {
    fn calculate_size(&self) -> usize {
        let inverted_index = self.inverted_index.read();
        let document_terms = self.document_terms.read();
        
        let inverted_size = inverted_index.len() * 
            (std::mem::size_of::<String>() + std::mem::size_of::<HashSet<DocumentId>>());
        let doc_terms_size = document_terms.len() * 
            (std::mem::size_of::<DocumentId>() + std::mem::size_of::<HashSet<String>>());
        
        inverted_size + doc_terms_size
    }
}