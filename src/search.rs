//! Pure-Rust scored code and documentation search (token overlap + trigram matching).

use crate::analyzer;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct SearchHit {
    pub file: String,
    pub line: usize,
    pub score: usize,
    pub snippet: String,
}

fn trigrams(s: &str) -> BTreeSet<String> {
    let chars: Vec<char> = s.chars().collect();
    let mut set = BTreeSet::new();
    if chars.len() < 3 {
        if !s.is_empty() {
            set.insert(s.to_string());
        }
        return set;
    }
    for w in chars.windows(3) {
        set.insert(w.iter().collect());
    }
    set
}

pub fn search(workspace: &Path, query: &str, limit: usize) -> Vec<SearchHit> {
    let q_lower = query.trim().to_lowercase();
    if q_lower.is_empty() {
        return Vec::new();
    }
    let tokens: Vec<&str> = q_lower.split_whitespace().collect();
    let q_tri = trigrams(&q_lower);
    let mut hits = Vec::new();

    for file in analyzer::collect_rs_files(workspace) {
        let rel = analyzer::rel_path(workspace, &file);
        let Ok(content) = fs::read_to_string(&file) else {
            continue;
        };
        for (idx, raw) in content.lines().enumerate() {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                continue;
            }
            let lower = trimmed.to_lowercase();
            let mut score = 0usize;
            if lower.contains(&q_lower) {
                score += 10;
            }
            for tok in &tokens {
                if lower.contains(tok) {
                    score += 3;
                }
            }
            if score == 0 && q_tri.len() >= 2 {
                let l_tri = trigrams(&lower);
                let overlap = q_tri.intersection(&l_tri).count();
                if overlap >= (q_tri.len() / 2).max(2) {
                    score += overlap;
                }
            }
            if score > 0 {
                hits.push(SearchHit {
                    file: rel.clone(),
                    line: idx + 1,
                    score,
                    snippet: trimmed.to_string(),
                });
            }
        }
    }

    hits.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.file.cmp(&b.file)));
    hits.truncate(limit);
    hits
}
