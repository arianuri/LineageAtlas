use super::models::{AtlasDataset, Dynasty, Person};

#[derive(Debug, Clone)]
pub struct SearchResultItem {
    pub person_id: String,
    pub display_name: String,
    pub dynasty_id: String,
    pub dynasty_name: String,
    pub lifespan: String,
    pub match_reason: String,
    pub score: i32,
}

pub fn search(
    dataset: &AtlasDataset,
    query: &str,
    include_mythology: bool,
    monarchs_only: bool,
    max_results: usize,
) -> Vec<SearchResultItem> {
    let q = query.trim().to_lowercase();
    let mut results = Vec::new();

    for d in &dataset.dynasties {
        if !include_mythology && d.is_mythological {
            continue;
        }
        for p in &d.people {
            if monarchs_only && !p.is_monarch {
                continue;
            }
            if let Some((score, reason)) = score_person(p, d, &q) {
                results.push(SearchResultItem {
                    person_id: p.id.clone(),
                    display_name: p.display_name().to_string(),
                    dynasty_id: d.id.clone(),
                    dynasty_name: d.name.clone(),
                    lifespan: p.short_lifespan(),
                    match_reason: reason,
                    score,
                });
            }
        }
    }

    results.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.display_name.cmp(&b.display_name)));
    results.truncate(max_results);
    results
}

fn score_person(p: &Person, d: &Dynasty, q: &str) -> Option<(i32, String)> {
    if q.is_empty() {
        return Some((if p.is_monarch { 10 } else { 5 }, p.title.clone()));
    }
    let dn = p.display_name().to_lowercase();
    let nm = p.name.to_lowercase();
    let (mut score, reason) = if dn == q || nm == q {
        (100, "Exact match".to_string())
    } else if dn.starts_with(q) || nm.starts_with(q) {
        (85, "Name match".to_string())
    } else if dn.contains(q) || nm.contains(q) {
        (72, "Name match".to_string())
    } else if p.epithet.as_deref().map(|e| e.to_lowercase().contains(q)).unwrap_or(false) {
        (64, format!("Epithet: {}", p.epithet.as_deref().unwrap_or("")))
    } else if d.name.to_lowercase().contains(q) || d.short_name.to_lowercase().contains(q) {
        (50, format!("House: {}", d.short_name))
    } else if p.title.to_lowercase().contains(q) {
        (45, p.title.clone())
    } else if let Some(ev) = p.key_events.iter().find(|e| e.description.to_lowercase().contains(q)) {
        (38, ev.description.clone())
    } else if p.tagline.to_lowercase().contains(q) || p.biography.to_lowercase().contains(q) {
        (32, p.tagline.clone())
    } else {
        return None;
    };
    if p.is_monarch {
        score += 4;
    }
    Some((score, reason))
}
