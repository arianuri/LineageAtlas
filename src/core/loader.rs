use super::models::{AtlasDataset, CrossHouseBridgeFile, Dynasty, EdgeKind};
use anyhow::{Context, Result};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;

const EMBEDDED_HOUSES: &[&str] = &[
    include_str!("../../assets/data/houses/habsburg.json"),
    include_str!("../../assets/data/houses/tudor.json"),
    include_str!("../../assets/data/houses/bourbon.json"),
    include_str!("../../assets/data/houses/romanov.json"),
    include_str!("../../assets/data/houses/british.json"),
    include_str!("../../assets/data/houses/mughal.json"),
    include_str!("../../assets/data/houses/ming.json"),
    include_str!("../../assets/data/houses/tokugawa.json"),
    include_str!("../../assets/data/houses/julio-claudian.json"),
    include_str!("../../assets/data/houses/ptolemaic.json"),
    include_str!("../../assets/data/houses/achaemenid.json"),
    include_str!("../../assets/data/houses/medici.json"),
    include_str!("../../assets/data/houses/ottoman.json"),
    include_str!("../../assets/data/houses/greek-olympians.json"),
    include_str!("../../assets/data/houses/norse-aesir.json"),
];

const EMBEDDED_BRIDGES: &str = include_str!("../../assets/data/cross_house_bridges.json");

pub fn custom_dynasties_dir() -> PathBuf {
    if let Some(proj) = directories::BaseDirs::new() {
        return proj.config_dir().join("LineageAtlas").join("CustomDynasties");
    }
    PathBuf::from("CustomDynasties")
}

pub fn load_embedded(include_custom: bool) -> Result<AtlasDataset> {
    let mut dynasties = Vec::with_capacity(EMBEDDED_HOUSES.len());
    for raw in EMBEDDED_HOUSES {
        let d: Dynasty = serde_json::from_str(raw).context("Failed to parse embedded dynasty JSON")?;
        dynasties.push(d);
    }

    let bridge_file: CrossHouseBridgeFile =
        serde_json::from_str(EMBEDDED_BRIDGES).context("Failed to parse cross_house_bridges.json")?;

    if include_custom {
        let dir = custom_dynasties_dir();
        if dir.exists() {
            let mut seen: HashSet<String> = dynasties.iter().map(|d| d.id.to_lowercase()).collect();
            if let Ok(entries) = fs::read_dir(dir) {
                let mut paths: Vec<PathBuf> = entries
                    .filter_map(|e| e.ok().map(|e| e.path()))
                    .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("json"))
                    .collect();
                paths.sort();
                for path in paths {
                    if let Ok(raw) = fs::read_to_string(&path) {
                        if let Ok(d) = serde_json::from_str::<Dynasty>(&raw) {
                            if !d.id.trim().is_empty() && seen.insert(d.id.to_lowercase()) {
                                dynasties.push(d);
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(AtlasDataset::new(dynasties, bridge_file.bridges))
}

pub fn save_custom_dynasty(dynasty: &Dynasty) -> Result<PathBuf> {
    let dir = custom_dynasties_dir();
    fs::create_dir_all(&dir)?;
    let path = dir.join(format!("{}.json", dynasty.id));
    let json = serde_json::to_string_pretty(dynasty)?;
    fs::write(&path, json)?;
    Ok(path)
}

pub fn delete_custom_dynasty(dynasty_id: &str) -> Result<()> {
    let path = custom_dynasties_dir().join(format!("{dynasty_id}.json"));
    if path.exists() {
        fs::remove_file(path)?;
    }
    Ok(())
}

pub fn validate(dataset: &AtlasDataset) -> Vec<String> {
    let mut errors = Vec::new();
    let mut seen_dyn = HashSet::new();
    let mut seen_people = HashSet::new();

    for d in &dataset.dynasties {
        if d.id.trim().is_empty() {
            errors.push("Dynasty with empty id".to_string());
        } else if !seen_dyn.insert(d.id.to_lowercase()) {
            errors.push(format!("Duplicate dynasty id: {}", d.id));
        }
        for p in &d.people {
            if p.id.trim().is_empty() {
                errors.push(format!("Empty person id in {}", d.id));
            } else if !seen_people.insert(p.id.to_lowercase()) {
                errors.push(format!("Duplicate person id: {}", p.id));
            }
            if !p.house_id.eq_ignore_ascii_case(&d.id) {
                errors.push(format!("Person {} house mismatch: {} vs {}", p.id, p.house_id, d.id));
            }
            if let (Some(b), Some(de)) = (p.birth_year, p.death_year) {
                if de < b {
                    errors.push(format!("Person {} death before birth", p.id));
                }
            }
        }
        for e in &d.parent_child {
            if !dataset.people_by_id.contains_key(&e.parent_id.to_lowercase()) {
                errors.push(format!("{}: missing parent {}", d.id, e.parent_id));
            }
            if !dataset.people_by_id.contains_key(&e.child_id.to_lowercase()) {
                errors.push(format!("{}: missing child {}", d.id, e.child_id));
            }
            if e.parent_id.eq_ignore_ascii_case(&e.child_id) {
                errors.push(format!("{}: self parent {}", d.id, e.parent_id));
            }
        }
        for m in &d.marriages {
            if !dataset.people_by_id.contains_key(&m.partner_a_id.to_lowercase()) {
                errors.push(format!("{}: missing partner A {}", d.id, m.partner_a_id));
            }
            if !dataset.people_by_id.contains_key(&m.partner_b_id.to_lowercase()) {
                errors.push(format!("{}: missing partner B {}", d.id, m.partner_b_id));
            }
        }
    }

    // Cycle check on biological edges
    let mut adj: HashMap<String, Vec<String>> = HashMap::new();
    for e in dataset.all_parent_child.iter().filter(|e| e.kind == EdgeKind::Biological) {
        adj.entry(e.parent_id.to_lowercase()).or_default().push(e.child_id.to_lowercase());
    }
    let mut color: HashMap<String, u8> = HashMap::new();
    fn has_cycle(u: &str, adj: &HashMap<String, Vec<String>>, color: &mut HashMap<String, u8>) -> bool {
        color.insert(u.to_string(), 1);
        if let Some(next) = adj.get(u) {
            for v in next {
                match color.get(v).copied().unwrap_or(0) {
                    1 => return true,
                    0 if has_cycle(v, adj, color) => return true,
                    _ => {}
                }
            }
        }
        color.insert(u.to_string(), 2);
        false
    }
    for k in adj.keys() {
        if color.get(k).copied().unwrap_or(0) == 0 && has_cycle(k, &adj, &mut color) {
            errors.push(format!("Biological ancestor cycle detected from {k}"));
            break;
        }
    }

    for b in &dataset.bridges {
        if !dataset.people_by_id.contains_key(&b.from_person_id.to_lowercase()) {
            errors.push(format!("Bridge {}: missing from_person {}", b.id, b.from_person_id));
        }
        if !dataset.people_by_id.contains_key(&b.to_person_id.to_lowercase()) {
            errors.push(format!("Bridge {}: missing to_person {}", b.id, b.to_person_id));
        }
    }

    errors
}
