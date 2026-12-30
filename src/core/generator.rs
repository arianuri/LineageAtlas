use super::models::{
    format_year, CulturalStyle, Dynasty, DynastyGroup, EdgeKind, FamilyEdge, Gender, MarriageLink, Person,
};
use super::visual_profiles;
use anyhow::Result;
use regex::Regex;
use serde_json::Value;
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, Clone)]
pub struct DiscoveredDynasty {
    pub wikidata_id: String,
    pub label: String,
    pub description: String,
    pub sitelinks: i32,
}

pub async fn discover_dynasties(
    region: Option<&str>,
    keyword: &str,
    limit: usize,
) -> Result<Vec<DiscoveredDynasty>> {
    let client = http_client()?;
    let kw = keyword.trim();
    let lim = limit.clamp(6, 48);

    // Build optional SPARQL region / keyword filter clauses
    let kw_filter = if !kw.is_empty() {
        let esc = kw.replace('\\', "\\\\").replace('"', "\\\"").to_lowercase();
        format!(
            r#"FILTER(CONTAINS(LCASE(STR(?houseLabel)), "{esc}") || CONTAINS(LCASE(STR(?houseDesc)), "{esc}"))"#
        )
    } else if let Some(reg) = region {
        let terms: &[&str] = match reg {
            "Europe" => &["europe", "english", "french", "german", "spanish", "russian", "italian", "polish", "swedish", "danish", "norwegian", "frankish", "british", "scottish", "welsh", "austrian", "hungarian", "portuguese", "byzantine", "norman", "hungary", "poland", "scotland", "england", "france", "spain", "italy", "russia", "germany"],
            "Asia" => &["china", "chinese", "india", "indian", "japan", "japanese", "korea", "korean", "vietnam", "thai", "burma", "mongol", "mughal", "chola", "gupta", "maurya", "tang", "song", "han", "ming", "qing", "rajput", "maratha", "malay", "java", "khmer", "sri lanka"],
            "Middle East" => &["arab", "islamic", "persia", "persian", "iran", "iranian", "turk", "turkish", "ottoman", "seljuk", "abbasid", "umayyad", "ayyubid", "mamluk", "safavid", "qajar", "caliph", "sultan", "timurid", "berber", "fatimid"],
            "Ancient" => &["ancient", "bce", "bc", "roman", "greek", "egypt", "pharaoh", "babylon", "assyria", "sumer", "hellen", "macedon", "ptolem", "seleuc", "parthi", "achaemen", "sassan", "carthag"],
            "Africa" => &["africa", "african", "egypt", "berber", "morocco", "ethiopia", "mali", "songhai", "zulu", "niger", "ghana", "swahili", "maghreb", "nubia", "kush", "al-andalus", "almoravid", "almohad"],
            "Americas" => &["inca", "aztec", "maya", "mexico", "brazil", "peru", "america", "american", "columbia", "chile", "haiti", "mesoamerica"],
            _ => &[],
        };
        if terms.is_empty() {
            String::new()
        } else {
            let conds: Vec<String> = terms
                .iter()
                .map(|t| format!(r#"CONTAINS(LCASE(STR(?houseDesc)), "{t}") || CONTAINS(LCASE(STR(?houseLabel)), "{t}")"#))
                .collect();
            format!("FILTER({})", conds.join(" || "))
        }
    } else {
        String::new()
    };

    let min_sl = if !kw.is_empty() { 4 } else { 18 };
    let sparql = format!(
        r#"SELECT DISTINCT ?house ?houseLabel ?houseDesc ?sl WHERE {{
  ?house wdt:P31 wd:Q164950 .
  ?house wikibase:sitelinks ?sl .
  FILTER(?sl >= {min_sl})
  SERVICE wikibase:label {{ bd:serviceParam wikibase:language "en". ?house rdfs:label ?houseLabel . ?house schema:description ?houseDesc . }}
  {kw_filter}
}}
ORDER BY DESC(?sl)
LIMIT {lim}"#
    );

    let q_re = Regex::new(r"(Q\d+)$").unwrap();
    let q_only = Regex::new(r"^Q\d+$").unwrap();
    let mut seen = HashSet::new();
    let mut out = Vec::new();

    if let Ok(resp) = client
        .get("https://query.wikidata.org/sparql")
        .header("Accept", "application/sparql-results+json")
        .query(&[("format", "json"), ("query", sparql.as_str())])
        .send()
        .await
    {
        if let Ok(json) = resp.json::<Value>().await {
            if let Some(arr) = json
                .get("results")
                .and_then(|r| r.get("bindings"))
                .and_then(|b| b.as_array())
            {
                for row in arr {
                    let v = |k: &str| row.get(k).and_then(|o| o.get("value")).and_then(|s| s.as_str()).unwrap_or("");
                    let qid = q_re.captures(v("house")).map(|c| c[1].to_string()).unwrap_or_default();
                    let label = v("houseLabel").trim();
                    let desc = v("houseDesc").trim();
                    let sl = v("sl").parse::<i32>().unwrap_or(0);
                    if qid.is_empty() || label.is_empty() || q_only.is_match(label) {
                        continue;
                    }
                    let low = label.to_lowercase();
                    if low.starts_with("list of ") || low.starts_with("category:") {
                        continue;
                    }
                    if seen.insert(qid.clone()) {
                        out.push(DiscoveredDynasty {
                            wikidata_id: qid,
                            label: label.to_string(),
                            description: desc.to_string(),
                            sitelinks: sl,
                        });
                    }
                }
            }
        }
    }

    // Also merge wbsearchentities when user types a specific keyword so niche houses always show up
    if !kw.is_empty() && out.len() < lim {
        if let Ok(cands) = search_candidates(kw).await {
            for c in cands {
                if seen.insert(c.wikidata_id.clone()) {
                    out.push(DiscoveredDynasty {
                        wikidata_id: c.wikidata_id,
                        label: c.label,
                        description: c.description,
                        sitelinks: 0,
                    });
                }
                if out.len() >= lim {
                    break;
                }
            }
        }
    }

    Ok(out)
}

#[derive(Debug, Clone)]
pub struct DynastyCandidate {
    pub wikidata_id: String,
    pub label: String,
    pub description: String,
}

impl DynastyCandidate {
    pub fn display(&self) -> String {
        if self.description.trim().is_empty() {
            self.label.clone()
        } else {
            format!("{} — {}", self.label, self.description)
        }
    }
}

#[derive(Debug, Clone)]
pub struct GenerationResult {
    pub success: bool,
    pub dynasty: Option<Dynasty>,
    pub status_message: String,
}

fn http_client() -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .user_agent("LineageAtlas-GPUI/1.0 (Windows Rust Desktop Atlas)")
        .timeout(std::time::Duration::from_secs(22))
        .build()?)
}

pub async fn search_candidates(query: &str) -> Result<Vec<DynastyCandidate>> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(vec![]);
    }
    let client = http_client()?;
    let resp: Value = client
        .get("https://www.wikidata.org/w/api.php")
        .query(&[
            ("action", "wbsearchentities"),
            ("language", "en"),
            ("limit", "6"),
            ("format", "json"),
            ("search", q),
        ])
        .send()
        .await?
        .json()
        .await?;

    let mut list = Vec::new();
    if let Some(arr) = resp.get("search").and_then(|v| v.as_array()) {
        for el in arr {
            let id = el.get("id").and_then(|v| v.as_str()).unwrap_or("");
            let label = el.get("label").and_then(|v| v.as_str()).unwrap_or("");
            let desc = el.get("description").and_then(|v| v.as_str()).unwrap_or("");
            if !id.is_empty() && !label.is_empty() {
                list.push(DynastyCandidate {
                    wikidata_id: id.to_string(),
                    label: label.to_string(),
                    description: desc.to_string(),
                });
            }
        }
    }
    Ok(list)
}

pub async fn generate_from_name(
    query: &str,
    chosen: Option<DynastyCandidate>,
    style_override: Option<CulturalStyle>,
    max_members: usize,
) -> GenerationResult {
    match generate_inner(query, chosen, style_override, max_members).await {
        Ok(r) => r,
        Err(e) => GenerationResult {
            success: false,
            dynasty: None,
            status_message: format!("Could not reach Wikidata ({e}). Try Starter Template offline."),
        },
    }
}

async fn generate_inner(
    query: &str,
    chosen: Option<DynastyCandidate>,
    style_override: Option<CulturalStyle>,
    max_members: usize,
) -> Result<GenerationResult> {
    let trimmed = query.trim();
    if trimmed.is_empty() && chosen.is_none() {
        return Ok(GenerationResult {
            success: false,
            dynasty: None,
            status_message: "Please enter a dynasty or family name.".to_string(),
        });
    }

    let candidate = if let Some(c) = chosen {
        c
    } else {
        let mut cands = search_candidates(trimmed).await?;
        if cands.is_empty() {
            cands = search_candidates(&format!("House of {trimmed}")).await?;
        }
        if cands.is_empty() {
            return Ok(GenerationResult {
                success: false,
                dynasty: None,
                status_message: format!("No match found on Wikidata for “{trimmed}”."),
            });
        }
        cands.sort_by_key(|c| std::cmp::Reverse(score_candidate(c, trimmed)));
        cands.remove(0)
    };

    let client = http_client()?;
    let sparql_p53 = format!(
        r#"SELECT DISTINCT ?person ?personLabel ?personDesc ?birth ?death ?genderLabel ?sl ?father ?mother ?spouse WHERE {{
  ?person wdt:P53 wd:{} .
  ?person wdt:P31 wd:Q5 .
  ?person wikibase:sitelinks ?sl .
  FILTER(?sl >= 8)
  OPTIONAL {{ ?person wdt:P569 ?birth . }}
  OPTIONAL {{ ?person wdt:P570 ?death . }}
  OPTIONAL {{ ?person wdt:P21 ?gender . }}
  OPTIONAL {{ ?person wdt:P22 ?father . ?father wdt:P53 wd:{} . }}
  OPTIONAL {{ ?person wdt:P25 ?mother . ?mother wdt:P53 wd:{} . }}
  OPTIONAL {{ ?person wdt:P26 ?spouse . ?spouse wdt:P53 wd:{} . }}
  SERVICE wikibase:label {{ bd:serviceParam wikibase:language "en". ?person rdfs:label ?personLabel . ?person schema:description ?personDesc . ?gender rdfs:label ?genderLabel . }}
}}
ORDER BY DESC(?sl)
LIMIT 220"#,
        candidate.wikidata_id, candidate.wikidata_id, candidate.wikidata_id, candidate.wikidata_id
    );

    let mut raw = run_sparql(&client, &sparql_p53, max_members).await?;
    if raw.len() < 4 {
        let sparql_alt = format!(
            r#"SELECT DISTINCT ?person ?personLabel ?personDesc ?birth ?death ?genderLabel ?sl ?father ?mother ?spouse WHERE {{
  {{ ?person wdt:P53 wd:{} . }}
  UNION {{ ?person wdt:P39 ?pos . ?pos wdt:P1001 wd:{} . }}
  UNION {{ ?person wdt:P27 wd:{} . ?person wdt:P39 ?pos . }}
  ?person wdt:P31 wd:Q5 .
  ?person wikibase:sitelinks ?sl .
  FILTER(?sl >= 5)
  OPTIONAL {{ ?person wdt:P569 ?birth . }}
  OPTIONAL {{ ?person wdt:P570 ?death . }}
  OPTIONAL {{ ?person wdt:P21 ?gender . }}
  OPTIONAL {{ ?person wdt:P22 ?father . }}
  OPTIONAL {{ ?person wdt:P25 ?mother . }}
  OPTIONAL {{ ?person wdt:P26 ?spouse . }}
  SERVICE wikibase:label {{ bd:serviceParam wikibase:language "en". ?person rdfs:label ?personLabel . ?person schema:description ?personDesc . ?gender rdfs:label ?genderLabel . }}
}}
ORDER BY DESC(?sl)
LIMIT 180"#,
            candidate.wikidata_id, candidate.wikidata_id, candidate.wikidata_id
        );
        let alt = run_sparql(&client, &sparql_alt, max_members).await?;
        if alt.len() > raw.len() { raw = alt; }
    }

    if raw.len() < 2 {
        return Ok(GenerationResult {
            success: false,
            dynasty: None,
            status_message: format!("Found “{}”, but too few linked family members were returned. Use Starter Template instead.", candidate.label),
        });
    }

    let slug = make_slug(&candidate.label);
    let group = infer_group(&candidate.label, &candidate.description);
    let style = style_override.unwrap_or_else(|| visual_profiles::detect_style(&candidate.label, &candidate.description, group));
    let profile = visual_profiles::get_profile(style);

    let id_map: HashMap<String, String> = raw.iter().map(|r| (r.qid.to_lowercase(), format!("{}_{}", slug, r.qid.to_lowercase()))).collect();
    raw.sort_by_key(|r| (r.birth_year.unwrap_or(i32::MAX), r.label.clone()));

    let mut people = Vec::new();
    let mut pc_edges = Vec::new();
    let mut pc_seen = HashSet::new();
    let mut marriages = Vec::new();
    let mut mar_seen = HashSet::new();

    for rp in &raw {
        let pid = id_map[&rp.qid.to_lowercase()].clone();
        let is_monarch = is_monarch_desc(&rp.description);
        let bd = rp.birth_year.map(format_year).unwrap_or_default();
        let dd = rp.death_year.map(format_year).unwrap_or_else(|| if rp.birth_year.map(|y| y >= 1930).unwrap_or(false) { "Living".into() } else { String::new() });
        people.push(Person {
            id: pid.clone(),
            name: rp.label.clone(),
            regnal_name: Some(shorten_name(&rp.label)),
            house_id: slug.clone(),
            gender: rp.gender,
            birth_year: rp.birth_year,
            death_year: rp.death_year,
            birth_display: bd,
            death_display: dd,
            is_approximate: false,
            reign_start: None,
            reign_end: None,
            reign_label: None,
            title: if rp.description.is_empty() { format!("Member of {}", candidate.label) } else { cap_first(&rp.description) },
            is_monarch,
            is_mythological: group == DynastyGroup::Mythology,
            is_consort: !is_monarch && rp.description.to_lowercase().contains("consort"),
            monogram: make_monogram(&rp.label),
            epithet: None,
            tagline: if rp.description.is_empty() { candidate.label.clone() } else { cap_first(&rp.description) },
            biography: format!("{} — {}. Generated live from Wikidata ({}).", rp.label, rp.description, rp.qid),
            seat: None,
            legacy: None,
            key_events: vec![],
            quotes: vec![],
        });
        for pq in &rp.parent_qids {
            if let Some(p_id) = id_map.get(&pq.to_lowercase()) {
                if p_id != &pid && pc_seen.insert(format!("{p_id}->{pid}")) {
                    pc_edges.push(FamilyEdge { parent_id: p_id.clone(), child_id: pid.clone(), kind: EdgeKind::Biological, notes: None });
                }
            }
        }
        for sq in &rp.spouse_qids {
            if let Some(s_id) = id_map.get(&sq.to_lowercase()) {
                if s_id != &pid {
                    let key = if pid <= *s_id { format!("{pid}|{s_id}") } else { format!("{s_id}|{pid}") };
                    if mar_seen.insert(key) {
                        marriages.push(MarriageLink {
                            partner_a_id: pid.clone(), partner_b_id: s_id.clone(),
                            year: None, year_display: None, is_primary: true, notes: None,
                        });
                    }
                }
            }
        }
    }

    pc_edges = strip_cycles(pc_edges);
    let yrs: Vec<i32> = people.iter().flat_map(|p| [p.birth_year, p.death_year]).flatten().collect();
    let sy = yrs.iter().copied().min().unwrap_or(1200);
    let ey = yrs.iter().copied().max().unwrap_or(1800);
    let short = candidate.label.replace("House of ", "").replace(" dynasty", "").trim().to_string();
    let short_name: String = if short.chars().count() > 18 { short.chars().take(18).collect() } else { short };

    let dynasty = Dynasty {
        id: slug,
        name: candidate.label.clone(),
        short_name,
        group,
        region: if candidate.description.is_empty() { "World History".into() } else { cap_first(&candidate.description) },
        span_display: format!("{} – {}", format_year(sy), format_year(ey)),
        start_year: sy,
        end_year: ey,
        accent_dark: format!("#{:06X}", profile.accent_dark),
        accent_light: format!("#{:06X}", profile.accent_light),
        motto: profile.label.to_string(),
        summary: candidate.description.clone(),
        crest_symbol: format!("{:?}", profile.crest),
        is_mythological: group == DynastyGroup::Mythology,
        is_custom: true,
        visual_style: Some(style),
        root_person_id: people.first().map(|p| p.id.clone()),
        people,
        parent_child: pc_edges,
        marriages,
    };

    let msg = format!("Generated {} ({} figures, {} links, {} marriages).",
        dynasty.name, dynasty.people.len(), dynasty.parent_child.len(), dynasty.marriages.len());
    Ok(GenerationResult { success: true, dynasty: Some(dynasty), status_message: msg })
}

pub fn create_starter_template(name: &str, region: &str, start_year: i32, end_year: i32, group: DynastyGroup, style: CulturalStyle) -> Dynasty {
    let clean = if name.trim().is_empty() { "New Dynasty" } else { name.trim() };
    let slug = make_slug(clean);
    let profile = visual_profiles::get_profile(style);
    let short = clean.replace("House of ", "").trim().to_string();
    let make_p = |id: &str, nm: &str, g: Gender, b: i32, d: i32, m: bool, t: &str, mono: &str| Person {
        id: format!("{slug}_{id}"), name: nm.into(), regnal_name: None, house_id: slug.clone(),
        gender: g, birth_year: Some(b), death_year: Some(d),
        birth_display: format_year(b), death_display: format_year(d), is_approximate: false,
        reign_start: if m { Some(b + 24) } else { None }, reign_end: if m { Some(d.min(end_year)) } else { None },
        reign_label: if m { Some(format!("Ruler {}–{}", b + 24, d.min(end_year))) } else { None },
        title: t.into(), is_monarch: m, is_mythological: false, is_consort: !m && id == "consort",
        monogram: mono.into(), epithet: None, tagline: format!("{t} of {clean}."),
        biography: format!("Editable starter entry for {clean}."), seat: None, legacy: None, key_events: vec![], quotes: vec![],
    };
    let f = make_p("founder", &format!("{short} Founder"), Gender::Male, start_year, start_year + 58, true, "Founder", &make_monogram(&short));
    let c = make_p("consort", "Royal Consort", Gender::Female, start_year + 4, start_year + 62, false, "Consort", "RC");
    let h1 = make_p("heir1", "First Heir", Gender::Male, start_year + 28, start_year + 88, true, "Second Sovereign", "H1");
    let h2 = make_p("heir2", "Second Scion", Gender::Female, start_year + 31, start_year + 90, false, "Royal Scion", "H2");

    Dynasty {
        id: slug,
        name: clean.into(),
        short_name: short,
        group,
        region: if region.trim().is_empty() { "Custom Heritage".into() } else { region.trim().into() },
        span_display: format!("{} – {}", format_year(start_year), format_year(end_year)),
        start_year,
        end_year,
        accent_dark: format!("#{:06X}", profile.accent_dark),
        accent_light: format!("#{:06X}", profile.accent_light),
        motto: profile.label.into(),
        summary: format!("Custom starter lineage for {clean}."),
        crest_symbol: format!("{:?}", profile.crest),
        is_mythological: false,
        is_custom: true,
        visual_style: Some(style),
        root_person_id: Some(f.id.clone()),
        parent_child: vec![
            FamilyEdge { parent_id: f.id.clone(), child_id: h1.id.clone(), kind: EdgeKind::Biological, notes: None },
            FamilyEdge { parent_id: c.id.clone(), child_id: h1.id.clone(), kind: EdgeKind::Biological, notes: None },
            FamilyEdge { parent_id: f.id.clone(), child_id: h2.id.clone(), kind: EdgeKind::Biological, notes: None },
            FamilyEdge { parent_id: c.id.clone(), child_id: h2.id.clone(), kind: EdgeKind::Biological, notes: None },
        ],
        marriages: vec![MarriageLink { partner_a_id: f.id.clone(), partner_b_id: c.id.clone(), year: Some(start_year + 24), year_display: Some(format_year(start_year + 24)), is_primary: true, notes: None }],
        people: vec![f, c, h1, h2],
    }
}

struct RawPerson {
    qid: String, label: String, description: String, birth_year: Option<i32>, death_year: Option<i32>,
    gender: Gender, sitelinks: i32, parent_qids: HashSet<String>, spouse_qids: HashSet<String>,
}

async fn run_sparql(client: &reqwest::Client, sparql: &str, max_members: usize) -> Result<Vec<RawPerson>> {
    let resp: Value = client
        .get("https://query.wikidata.org/sparql")
        .header("Accept", "application/sparql-results+json")
        .query(&[("format", "json"), ("query", sparql)])
        .send()
        .await?
        .json()
        .await?;

    let q_re = Regex::new(r"(Q\d+)$").unwrap();
    let yr_re = Regex::new(r"^(-?\d{1,4})-").unwrap();
    let q_only = Regex::new(r"^Q\d+$").unwrap();
    let mut map: HashMap<String, RawPerson> = HashMap::new();

    fn get_v<'a>(row: &'a Value, k: &str) -> &'a str {
        row.get(k).and_then(|o| o.get("value")).and_then(|v| v.as_str()).unwrap_or("")
    }

    if let Some(arr) = resp.get("results").and_then(|r| r.get("bindings")).and_then(|b| b.as_array()) {
        for row in arr {
            let p_qid = q_re.captures(get_v(row, "person")).map(|c| c[1].to_string()).unwrap_or_default();
            let label = get_v(row, "personLabel");
            if p_qid.is_empty() || label.is_empty() || q_only.is_match(label) { continue; }
            let rp = map.entry(p_qid.clone()).or_insert_with(|| RawPerson {
                qid: p_qid, label: label.to_string(), description: String::new(),
                birth_year: None, death_year: None, gender: Gender::Male, sitelinks: 0,
                parent_qids: HashSet::new(), spouse_qids: HashSet::new(),
            });
            let d = get_v(row, "personDesc");
            if rp.description.is_empty() && !d.is_empty() { rp.description = d.to_string(); }
            if rp.birth_year.is_none() {
                rp.birth_year = yr_re.captures(get_v(row, "birth")).and_then(|c| c[1].parse().ok());
            }
            if rp.death_year.is_none() {
                rp.death_year = yr_re.captures(get_v(row, "death")).and_then(|c| c[1].parse().ok());
            }
            if get_v(row, "genderLabel").to_lowercase().contains("female") { rp.gender = Gender::Female; }
            if let Ok(sl) = get_v(row, "sl").parse::<i32>() { rp.sitelinks = rp.sitelinks.max(sl); }
            for k in ["father", "mother"] {
                if let Some(c) = q_re.captures(get_v(row, k)) { rp.parent_qids.insert(c[1].to_string()); }
            }
            if let Some(c) = q_re.captures(get_v(row, "spouse")) { rp.spouse_qids.insert(c[1].to_string()); }
        }
    }

    let mut list: Vec<RawPerson> = map.into_values().collect();
    list.sort_by_key(|p| std::cmp::Reverse(p.sitelinks + ((p.parent_qids.len() + p.spouse_qids.len()) as i32) * 8));
    list.truncate(max_members.clamp(8, 36));
    Ok(list)
}

fn strip_cycles(edges: Vec<FamilyEdge>) -> Vec<FamilyEdge> {
    let mut out = Vec::new();
    let mut adj: HashMap<String, Vec<String>> = HashMap::new();
    for e in edges {
        if e.parent_id.eq_ignore_ascii_case(&e.child_id) { continue; }
        let mut seen = HashSet::new();
        let mut q = VecDeque::new();
        q.push_back(e.child_id.to_lowercase());
        let mut reaches = false;
        while let Some(u) = q.pop_front() {
            if u == e.parent_id.to_lowercase() { reaches = true; break; }
            if let Some(ns) = adj.get(&u) {
                for v in ns { if seen.insert(v.clone()) { q.push_back(v.clone()); } }
            }
        }
        if reaches { continue; }
        adj.entry(e.parent_id.to_lowercase()).or_default().push(e.child_id.to_lowercase());
        out.push(e);
    }
    out
}

fn score_candidate(c: &DynastyCandidate, q: &str) -> i32 {
    let d = c.description.to_lowercase();
    let mut s = 0;
    if d.contains("dynasty") { s += 40; }
    if d.contains("royal house") || d.contains("noble house") || d.contains("noble family") { s += 38; }
    if d.contains("family") { s += 28; }
    if d.contains("empire") || d.contains("shogunate") || d.contains("sultanate") { s += 24; }
    if c.label.eq_ignore_ascii_case(q) { s += 15; }
    s
}

fn infer_group(label: &str, desc: &str) -> DynastyGroup {
    let t = format!("{label} {desc}").to_lowercase();
    if t.contains("myth") || t.contains("deity") { return DynastyGroup::Mythology; }
    if ["china", "india", "japan", "korea", "asia", "chola", "qing", "gupta", "joseon"].iter().any(|w| t.contains(w)) { return DynastyGroup::Asia; }
    if ["ancient", "bce", "rome", "egypt", "persia", "babylon"].iter().any(|w| t.contains(w)) { return DynastyGroup::Ancient; }
    if ["bank", "caliph", "ottoman", "sultan", "medici", "borgia"].iter().any(|w| t.contains(w)) { return DynastyGroup::Power; }
    DynastyGroup::Europe
}

fn is_monarch_desc(desc: &str) -> bool {
    let d = desc.to_lowercase();
    if d.contains("consort") || d.contains("wife of") || d.contains("husband of") { return false; }
    ["king ", "queen ", "emperor", "empress", "pharaoh", "sultan", "shogun", "tsar", "pope ", "duke of", "monarch", "ruler", "caliph"]
        .iter().any(|w| d.contains(w))
}

fn shorten_name(name: &str) -> String {
    if name.len() > 22 {
        if let Some(i) = name.find(" of ") { if i >= 5 { return name[..i].trim().into(); } }
    }
    if name.len() > 24 {
        if let Some(i) = name.find(',') { if i >= 5 { return name[..i].trim().into(); } }
    }
    name.into()
}

fn make_slug(name: &str) -> String {
    let re = Regex::new(r"[^a-z0-9]+").unwrap();
    let s = re.replace_all(&name.to_lowercase(), "-").trim_matches('-').to_string();
    if s.is_empty() { "custom-dynasty".into() } else { s }
}

fn make_monogram(name: &str) -> String {
    let words: Vec<&str> = name.split(|c: char| c.is_whitespace() || c == '-' || c == '\'')
        .filter(|w| !w.is_empty() && !["of", "the", "house"].contains(&w.to_lowercase().as_str()))
        .collect();
    if words.is_empty() { return "LA".into(); }
    if words.len() == 1 { return words[0].chars().take(2).collect::<String>().to_uppercase(); }
    let a = words[0].chars().next().unwrap_or('L').to_uppercase().to_string();
    let b = words.last().unwrap().chars().next().unwrap_or('A').to_uppercase().to_string();
    format!("{a}{b}")
}

fn cap_first(s: &str) -> String {
    let mut ch = s.chars();
    match ch.next() {
        None => String::new(),
        Some(f) => f.to_uppercase().collect::<String>() + ch.as_str(),
    }
}
