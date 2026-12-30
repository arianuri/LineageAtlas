use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DynastyGroup {
    Europe,
    Asia,
    Ancient,
    Power,
    Mythology,
}

impl DynastyGroup {
    pub fn label(self) -> &'static str {
        match self {
            DynastyGroup::Europe => "Europe",
            DynastyGroup::Asia => "Asia",
            DynastyGroup::Ancient => "Ancient",
            DynastyGroup::Power => "Power",
            DynastyGroup::Mythology => "Myth",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EdgeKind {
    Biological,
    Adoptive,
    Succession,
    StepOrFoster,
}

impl Default for EdgeKind {
    fn default() -> Self {
        EdgeKind::Biological
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Gender {
    Male,
    Female,
    Other,
}

impl Default for Gender {
    fn default() -> Self {
        Gender::Male
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BridgeKind {
    Marriage,
    Descent,
    Succession,
    Alliance,
}

impl Default for BridgeKind {
    fn default() -> Self {
        BridgeKind::Marriage
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeVariant {
    DarkObsidian,
    WarmParchment,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutMode {
    HierarchicalTree,
    ChronologicalAxis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewScope {
    SingleDynasty,
    ConnectedWorld,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CulturalStyle {
    HabsburgImperial,
    TudorGothic,
    BourbonVersailles,
    RomanovFaberge,
    BritishCrown,
    MughalPietra,
    MingForbidden,
    TokugawaEdo,
    RomanClassical,
    EgyptianPtolemaic,
    PersianPersepolis,
    MediciRenaissance,
    OttomanIznik,
    GreekOlympus,
    NorseRunic,
    ModernHeritage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyEvent {
    pub year: i32,
    #[serde(default)]
    pub display_date: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Person {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub regnal_name: Option<String>,
    pub house_id: String,
    #[serde(default)]
    pub gender: Gender,
    #[serde(default)]
    pub birth_year: Option<i32>,
    #[serde(default)]
    pub death_year: Option<i32>,
    #[serde(default)]
    pub birth_display: String,
    #[serde(default)]
    pub death_display: String,
    #[serde(default)]
    pub is_approximate: bool,
    #[serde(default)]
    pub reign_start: Option<i32>,
    #[serde(default)]
    pub reign_end: Option<i32>,
    #[serde(default)]
    pub reign_label: Option<String>,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub is_monarch: bool,
    #[serde(default)]
    pub is_mythological: bool,
    #[serde(default)]
    pub is_consort: bool,
    #[serde(default)]
    pub monogram: String,
    #[serde(default)]
    pub epithet: Option<String>,
    #[serde(default)]
    pub tagline: String,
    #[serde(default)]
    pub biography: String,
    #[serde(default)]
    pub seat: Option<String>,
    #[serde(default)]
    pub legacy: Option<String>,
    #[serde(default)]
    pub key_events: Vec<KeyEvent>,
    #[serde(default)]
    pub quotes: Vec<String>,
}

impl Person {
    pub fn display_name(&self) -> &str {
        match self.regnal_name.as_deref() {
            Some(r) if !r.trim().is_empty() => r,
            _ => &self.name,
        }
    }

    pub fn lifespan_display(&self) -> String {
        if self.is_mythological && self.birth_display.trim().is_empty() {
            return "Mythic Era".to_string();
        }
        let b = if self.birth_display.trim().is_empty() {
            "?"
        } else {
            &self.birth_display
        };
        let d_owned;
        let d = if self.death_display.trim().is_empty() {
            if let Some(dy) = self.death_year {
                d_owned = format_year(dy);
                &d_owned
            } else {
                "Living"
            }
        } else {
            &self.death_display
        };
        if b == d {
            b.to_string()
        } else {
            format!("{b} – {d}")
        }
    }

    pub fn short_lifespan(&self) -> String {
        if self.is_mythological && self.birth_year.is_none() && self.death_year.is_none() {
            return "Mythic Era".to_string();
        }
        if self.birth_year.is_none() && self.death_year.is_none() {
            return self.lifespan_display();
        }
        let b = self.birth_year.map(format_year).unwrap_or_else(|| "?".to_string());
        let d = self.death_year.map(format_year).unwrap_or_else(|| "Living".to_string());
        format!("{b} – {d}")
    }
}

pub fn format_year(year: i32) -> String {
    if year < 0 {
        format!("{} BCE", year.unsigned_abs())
    } else if year == 0 {
        "1 BCE".to_string()
    } else {
        format!("{year} CE")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FamilyEdge {
    pub parent_id: String,
    pub child_id: String,
    #[serde(default)]
    pub kind: EdgeKind,
    #[serde(default)]
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarriageLink {
    #[serde(rename = "partnerAId")]
    pub partner_a_id: String,
    #[serde(rename = "partnerBId")]
    pub partner_b_id: String,
    #[serde(default)]
    pub year: Option<i32>,
    #[serde(default)]
    pub year_display: Option<String>,
    #[serde(default = "default_true")]
    pub is_primary: bool,
    #[serde(default)]
    pub notes: Option<String>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CrossHouseBridge {
    pub id: String,
    pub from_person_id: String,
    pub to_person_id: String,
    pub from_house_id: String,
    pub to_house_id: String,
    #[serde(default)]
    pub kind: BridgeKind,
    #[serde(default)]
    pub year: Option<i32>,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CrossHouseBridgeFile {
    #[serde(default)]
    pub bridges: Vec<CrossHouseBridge>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Dynasty {
    pub id: String,
    pub name: String,
    pub short_name: String,
    pub group: DynastyGroup,
    #[serde(default)]
    pub region: String,
    #[serde(default)]
    pub span_display: String,
    #[serde(default)]
    pub start_year: i32,
    #[serde(default)]
    pub end_year: i32,
    #[serde(default = "default_accent_dark")]
    pub accent_dark: String,
    #[serde(default = "default_accent_light")]
    pub accent_light: String,
    #[serde(default)]
    pub motto: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub crest_symbol: String,
    #[serde(default)]
    pub is_mythological: bool,
    #[serde(default)]
    pub is_custom: bool,
    #[serde(default)]
    pub visual_style: Option<CulturalStyle>,
    #[serde(default)]
    pub root_person_id: Option<String>,
    #[serde(default)]
    pub people: Vec<Person>,
    #[serde(default)]
    pub parent_child: Vec<FamilyEdge>,
    #[serde(default)]
    pub marriages: Vec<MarriageLink>,
}

fn default_accent_dark() -> String {
    "#C9A257".to_string()
}

fn default_accent_light() -> String {
    "#8F6B24".to_string()
}

impl Dynasty {
    pub fn accent_hex(&self, theme: ThemeVariant) -> &str {
        match theme {
            ThemeVariant::DarkObsidian => &self.accent_dark,
            ThemeVariant::WarmParchment => &self.accent_light,
        }
    }
}

#[derive(Debug, Clone)]
pub struct AtlasDataset {
    pub dynasties: Vec<Dynasty>,
    pub dynasties_by_id: HashMap<String, usize>,
    pub people_by_id: HashMap<String, (usize, usize)>,
    pub all_parent_child: Vec<FamilyEdge>,
    pub all_marriages: Vec<MarriageLink>,
    pub bridges: Vec<CrossHouseBridge>,
    pub parents_of: HashMap<String, Vec<FamilyEdge>>,
    pub children_of: HashMap<String, Vec<FamilyEdge>>,
    pub marriages_of: HashMap<String, Vec<MarriageLink>>,
    pub bridges_of: HashMap<String, Vec<CrossHouseBridge>>,
}

impl AtlasDataset {
    pub fn new(dynasties: Vec<Dynasty>, bridges: Vec<CrossHouseBridge>) -> Self {
        let mut dynasties_by_id = HashMap::new();
        let mut people_by_id = HashMap::new();
        let mut all_parent_child = Vec::new();
        let mut all_marriages = Vec::new();
        let mut parents_of: HashMap<String, Vec<FamilyEdge>> = HashMap::new();
        let mut children_of: HashMap<String, Vec<FamilyEdge>> = HashMap::new();
        let mut marriages_of: HashMap<String, Vec<MarriageLink>> = HashMap::new();
        let mut bridges_of: HashMap<String, Vec<CrossHouseBridge>> = HashMap::new();

        for (di, d) in dynasties.iter().enumerate() {
            dynasties_by_id.insert(d.id.to_lowercase(), di);
            for (pi, p) in d.people.iter().enumerate() {
                let k = p.id.to_lowercase();
                people_by_id.insert(k.clone(), (di, pi));
                parents_of.entry(k.clone()).or_default();
                children_of.entry(k.clone()).or_default();
                marriages_of.entry(k.clone()).or_default();
                bridges_of.entry(k).or_default();
            }
        }

        for d in &dynasties {
            for e in &d.parent_child {
                all_parent_child.push(e.clone());
                if let Some(list) = parents_of.get_mut(&e.child_id.to_lowercase()) {
                    list.push(e.clone());
                }
                if let Some(list) = children_of.get_mut(&e.parent_id.to_lowercase()) {
                    list.push(e.clone());
                }
            }
            for m in &d.marriages {
                all_marriages.push(m.clone());
                if let Some(list) = marriages_of.get_mut(&m.partner_a_id.to_lowercase()) {
                    list.push(m.clone());
                }
                if let Some(list) = marriages_of.get_mut(&m.partner_b_id.to_lowercase()) {
                    list.push(m.clone());
                }
            }
        }

        for b in &bridges {
            if let Some(list) = bridges_of.get_mut(&b.from_person_id.to_lowercase()) {
                list.push(b.clone());
            }
            if let Some(list) = bridges_of.get_mut(&b.to_person_id.to_lowercase()) {
                list.push(b.clone());
            }
        }

        Self {
            dynasties,
            dynasties_by_id,
            people_by_id,
            all_parent_child,
            all_marriages,
            bridges,
            parents_of,
            children_of,
            marriages_of,
            bridges_of,
        }
    }

    pub fn dynasty(&self, id: &str) -> Option<&Dynasty> {
        self.dynasties_by_id.get(&id.to_lowercase()).map(|&i| &self.dynasties[i])
    }

    pub fn person(&self, id: &str) -> Option<&Person> {
        self.people_by_id
            .get(&id.to_lowercase())
            .map(|&(di, pi)| &self.dynasties[di].people[pi])
    }

    pub fn person_dynasty(&self, id: &str) -> Option<(&Person, &Dynasty)> {
        self.people_by_id
            .get(&id.to_lowercase())
            .map(|&(di, pi)| (&self.dynasties[di].people[pi], &self.dynasties[di]))
    }

    pub fn total_people_count(&self) -> usize {
        self.people_by_id.len()
    }

    pub fn parents(&self, person_id: &str) -> Vec<&Person> {
        let mut seen = std::collections::HashSet::new();
        self.parents_of
            .get(&person_id.to_lowercase())
            .into_iter()
            .flatten()
            .filter(|e| seen.insert(e.parent_id.to_lowercase()))
            .filter_map(|e| self.person(&e.parent_id))
            .collect()
    }

    pub fn children(&self, person_id: &str) -> Vec<&Person> {
        let mut seen = std::collections::HashSet::new();
        let mut list: Vec<&Person> = self
            .children_of
            .get(&person_id.to_lowercase())
            .into_iter()
            .flatten()
            .filter(|e| seen.insert(e.child_id.to_lowercase()))
            .filter_map(|e| self.person(&e.child_id))
            .collect();
        list.sort_by_key(|p| (p.birth_year.unwrap_or(i32::MAX), p.name.clone()));
        list
    }

    pub fn spouses(&self, person_id: &str) -> Vec<&Person> {
        let mut seen = std::collections::HashSet::new();
        let pid = person_id.to_lowercase();
        self.marriages_of
            .get(&pid)
            .into_iter()
            .flatten()
            .filter_map(|m| {
                let other = if m.partner_a_id.to_lowercase() == pid {
                    &m.partner_b_id
                } else {
                    &m.partner_a_id
                };
                if seen.insert(other.to_lowercase()) {
                    self.person(other)
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn siblings(&self, person_id: &str) -> Vec<&Person> {
        let pid = person_id.to_lowercase();
        let mut sib_ids = std::collections::HashSet::new();
        if let Some(pedges) = self.parents_of.get(&pid) {
            for pe in pedges {
                if let Some(kids) = self.children_of.get(&pe.parent_id.to_lowercase()) {
                    for k in kids {
                        let cid = k.child_id.to_lowercase();
                        if cid != pid {
                            sib_ids.insert(cid);
                        }
                    }
                }
            }
        }
        let mut list: Vec<&Person> = sib_ids.iter().filter_map(|id| self.person(id)).collect();
        list.sort_by_key(|p| (p.birth_year.unwrap_or(i32::MAX), p.name.clone()));
        list
    }
}
