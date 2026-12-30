use super::models::{AtlasDataset, BridgeKind, EdgeKind, Gender};
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepType {
    ParentOf,
    ChildOf,
    SpouseOf,
    AdoptedParentOf,
    AdoptedChildOf,
    SuccessionTo,
    SuccessionFrom,
    BridgeMarriage,
    BridgeDescent,
    BridgeSuccession,
    BridgeAlliance,
}

#[derive(Debug, Clone)]
pub struct RelationshipStep {
    pub from_id: String,
    pub to_id: String,
    pub step_type: StepType,
    pub label: &'static str,
    pub is_cross_house: bool,
}

#[derive(Debug, Clone)]
pub struct RelationshipPathResult {
    pub found: bool,
    pub person_ids: Vec<String>,
    pub steps: Vec<RelationshipStep>,
    pub kinship_title: String,
    pub summary: String,
    pub cross_house_hops: usize,
}

#[derive(Clone)]
struct AdjEdge {
    to_id: String,
    step_type: StepType,
    label: &'static str,
    cross_house: bool,
}

pub fn find_shortest_path(
    dataset: &AtlasDataset,
    start_id: &str,
    end_id: &str,
    allow_bridges: bool,
) -> RelationshipPathResult {
    let Some(start_p) = dataset.person(start_id) else {
        return not_found("Unknown Figure", "Starting figure not found.");
    };
    let Some(end_p) = dataset.person(end_id) else {
        return not_found("Unknown Figure", "Target figure not found.");
    };
    if start_id.eq_ignore_ascii_case(end_id) {
        return RelationshipPathResult {
            found: true,
            person_ids: vec![start_p.id.clone()],
            steps: vec![],
            kinship_title: "Same Person".to_string(),
            summary: format!("{} is the same historical figure.", start_p.display_name()),
            cross_house_hops: 0,
        };
    }

    let mut adj: HashMap<String, Vec<AdjEdge>> = HashMap::new();
    for e in &dataset.all_parent_child {
        let (ft, fl, rt, rl) = match e.kind {
            EdgeKind::Adoptive => (StepType::AdoptedParentOf, "adopted", StepType::AdoptedChildOf, "adopted by"),
            EdgeKind::Succession => (StepType::SuccessionTo, "succeeded by", StepType::SuccessionFrom, "descended from"),
            _ => (StepType::ParentOf, "parent of", StepType::ChildOf, "child of"),
        };
        adj.entry(e.parent_id.to_lowercase()).or_default().push(AdjEdge {
            to_id: e.child_id.clone(), step_type: ft, label: fl, cross_house: false,
        });
        adj.entry(e.child_id.to_lowercase()).or_default().push(AdjEdge {
            to_id: e.parent_id.clone(), step_type: rt, label: rl, cross_house: false,
        });
    }
    for m in &dataset.all_marriages {
        adj.entry(m.partner_a_id.to_lowercase()).or_default().push(AdjEdge {
            to_id: m.partner_b_id.clone(), step_type: StepType::SpouseOf, label: "married to", cross_house: false,
        });
        adj.entry(m.partner_b_id.to_lowercase()).or_default().push(AdjEdge {
            to_id: m.partner_a_id.clone(), step_type: StepType::SpouseOf, label: "married to", cross_house: false,
        });
    }
    if allow_bridges {
        for b in &dataset.bridges {
            let (st, lbl) = match b.kind {
                BridgeKind::Marriage => (StepType::BridgeMarriage, "married across houses"),
                BridgeKind::Descent => (StepType::BridgeDescent, "dynastic descent"),
                BridgeKind::Succession => (StepType::BridgeSuccession, "crown succession"),
                BridgeKind::Alliance => (StepType::BridgeAlliance, "historical link"),
            };
            adj.entry(b.from_person_id.to_lowercase()).or_default().push(AdjEdge {
                to_id: b.to_person_id.clone(), step_type: st, label: lbl, cross_house: true,
            });
            adj.entry(b.to_person_id.to_lowercase()).or_default().push(AdjEdge {
                to_id: b.from_person_id.clone(), step_type: st, label: lbl, cross_house: true,
            });
        }
    }

    let mut q = VecDeque::new();
    let mut visited = HashSet::new();
    let mut prev: HashMap<String, (String, AdjEdge)> = HashMap::new();
    visited.insert(start_id.to_lowercase());
    q.push_back(start_p.id.clone());

    let mut found = false;
    while let Some(cur) = q.pop_front() {
        if cur.eq_ignore_ascii_case(end_id) {
            found = true;
            break;
        }
        if let Some(edges) = adj.get(&cur.to_lowercase()) {
            for e in edges {
                if visited.insert(e.to_id.to_lowercase()) {
                    prev.insert(e.to_id.to_lowercase(), (cur.clone(), e.clone()));
                    q.push_back(e.to_id.clone());
                }
            }
        }
    }

    if !found {
        return not_found(
            "No Direct Link",
            &format!("No recorded lineage connects {} and {}.", start_p.display_name(), end_p.display_name()),
        );
    }

    let mut person_ids = vec![end_p.id.clone()];
    let mut steps = Vec::new();
    let mut cur = end_p.id.clone();
    while !cur.eq_ignore_ascii_case(start_id) {
        let (from, edge) = prev[&cur.to_lowercase()].clone();
        steps.push(RelationshipStep {
            from_id: from.clone(),
            to_id: cur,
            step_type: edge.step_type,
            label: edge.label,
            is_cross_house: edge.cross_house,
        });
        cur = from;
        person_ids.push(cur.clone());
    }
    person_ids.reverse();
    steps.reverse();

    let cross = steps.iter().filter(|s| s.is_cross_house).count();
    let kinship = compute_kinship(start_p.gender, &steps);
    let summary = if cross > 0 {
        format!("Connected in {} step{} ({cross} cross-house bridge{}).",
            steps.len(), if steps.len() == 1 { "" } else { "s" }, if cross == 1 { "" } else { "s" })
    } else {
        format!("Connected in {} step{}.", steps.len(), if steps.len() == 1 { "" } else { "s" })
    };

    RelationshipPathResult { found: true, person_ids, steps, kinship_title: kinship, summary, cross_house_hops: cross }
}

fn not_found(title: &str, msg: &str) -> RelationshipPathResult {
    RelationshipPathResult {
        found: false,
        person_ids: vec![],
        steps: vec![],
        kinship_title: title.to_string(),
        summary: msg.to_string(),
        cross_house_hops: 0,
    }
}

fn compute_kinship(g: Gender, steps: &[RelationshipStep]) -> String {
    let is_f = g == Gender::Female;
    if steps.len() == 1 {
        return match steps[0].step_type {
            StepType::ParentOf => if is_f { "Mother" } else { "Father" },
            StepType::ChildOf => if is_f { "Daughter" } else { "Son" },
            StepType::SpouseOf => if is_f { "Wife" } else { "Husband" },
            StepType::AdoptedParentOf => if is_f { "Adoptive Mother" } else { "Adoptive Father" },
            StepType::AdoptedChildOf => if is_f { "Adoptive Daughter" } else { "Adoptive Son" },
            StepType::SuccessionTo => "Predecessor",
            StepType::SuccessionFrom => "Dynastic Successor",
            StepType::BridgeMarriage => "Cross-House Spouse",
            StepType::BridgeDescent => "Dynastic Ancestor / Descendant",
            StepType::BridgeSuccession => "Crown Predecessor / Heir",
            StepType::BridgeAlliance => "Historical Counterpart",
        }.to_string();
    }
    let (mut up, mut down) = (0usize, 0usize);
    let mut switched = false;
    let mut pure = true;
    let mut adopt = false;
    let mut spouse = false;
    for s in steps {
        match s.step_type {
            StepType::ChildOf | StepType::AdoptedChildOf => {
                if s.step_type == StepType::AdoptedChildOf { adopt = true; }
                if !switched { up += 1; } else { pure = false; }
            }
            StepType::ParentOf | StepType::AdoptedParentOf => {
                if s.step_type == StepType::AdoptedParentOf { adopt = true; }
                switched = true;
                down += 1;
            }
            StepType::SpouseOf | StepType::BridgeMarriage => { spouse = true; pure = false; }
            _ => pure = false,
        }
    }
    if pure {
        let p = if adopt { "Adoptive " } else { "" };
        if up == 0 && down >= 2 { return format!("{p}{}{}", greats(down - 2), if is_f { "Grandmother" } else { "Grandfather" }); }
        if down == 0 && up >= 2 { return format!("{p}{}{}", greats(up - 2), if is_f { "Granddaughter" } else { "Grandson" }); }
        if up == 1 && down == 1 { return format!("{p}{}", if is_f { "Sister" } else { "Brother" }); }
        if up == 1 && down >= 2 { return format!("{p}{}{}", greats(down - 2), if is_f { "Aunt" } else { "Uncle" }); }
        if down == 1 && up >= 2 { return format!("{p}{}{}", greats(up - 2), if is_f { "Niece" } else { "Nephew" }); }
        if up >= 2 && down >= 2 {
            let deg = up.min(down) - 1;
            let rem = up.abs_diff(down);
            return if rem == 0 {
                format!("{p}{} Cousin", ord(deg))
            } else {
                format!("{p}{} Cousin {rem}× Removed", ord(deg))
            };
        }
    }
    if steps.len() == 2 && spouse { return "In-Law".to_string(); }
    if steps.iter().any(|s| s.is_cross_house) {
        return format!("Cross-House Connection ({} steps)", steps.len());
    }
    format!("{}-Degree Relative", steps.len())
}

fn greats(n: usize) -> String {
    match n { 0 => String::new(), 1 => "Great-".to_string(), _ => format!("{n}× Great-") }
}

fn ord(n: usize) -> &'static str {
    match n { 1 => "First", 2 => "Second", 3 => "Third", 4 => "Fourth", _ => "Distant" }
}
