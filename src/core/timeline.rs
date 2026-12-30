use super::models::{format_year, Dynasty, Person};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimelinePresence {
    Timeless,
    BornLater,
    Alive,
    Reigning,
    Deceased,
}

#[derive(Debug, Clone)]
pub struct TimelineSnapshot {
    pub year: i32,
    pub year_display: String,
    pub alive_count: usize,
    pub reigning_count: usize,
    pub states: HashMap<String, TimelinePresence>,
}

pub fn evaluate_person(p: &Person, year: i32) -> TimelinePresence {
    if p.is_mythological && p.birth_year.is_none() && p.death_year.is_none() {
        return TimelinePresence::Timeless;
    }
    let Some(start) = p.birth_year.or(p.reign_start) else {
        return TimelinePresence::Timeless;
    };
    let end = p.death_year.unwrap_or(2026);
    if year < start {
        return TimelinePresence::BornLater;
    }
    if year > end {
        return TimelinePresence::Deceased;
    }
    if let Some(rs) = p.reign_start {
        let re = p.reign_end.unwrap_or(2026);
        if year >= rs && year <= re {
            return TimelinePresence::Reigning;
        }
    }
    TimelinePresence::Alive
}

pub fn evaluate<'a>(people: impl IntoIterator<Item = &'a Person>, year: i32) -> TimelineSnapshot {
    let mut states = HashMap::new();
    let mut alive_count = 0;
    let mut reigning_count = 0;
    for p in people {
        let s = evaluate_person(p, year);
        states.insert(p.id.to_lowercase(), s);
        match s {
            TimelinePresence::Alive => alive_count += 1,
            TimelinePresence::Reigning => {
                alive_count += 1;
                reigning_count += 1;
            }
            _ => {}
        }
    }
    TimelineSnapshot {
        year,
        year_display: format_year(year),
        alive_count,
        reigning_count,
        states,
    }
}

pub fn get_range(dynasties: &[&Dynasty]) -> (i32, i32, i32) {
    let non_myth: Vec<&&Dynasty> = dynasties.iter().filter(|d| !d.is_mythological).collect();
    if non_myth.is_empty() {
        return (-600, 2026, 1550);
    }
    let min_y = non_myth.iter().map(|d| d.start_year).min().unwrap_or(1400) - if non_myth.len() == 1 { 15 } else { 30 };
    let max_raw = non_myth.iter().map(|d| d.end_year.min(2026)).max().unwrap_or(1900);
    let max_y = (max_raw + if max_raw >= 2020 { 0 } else if non_myth.len() == 1 { 15 } else { 30 }).min(2026);

    let default_y = if non_myth.len() == 1 {
        match non_myth[0].id.to_lowercase().as_str() {
            "tudor" => 1558,
            "habsburg" => 1550,
            "bourbon" => 1685,
            "romanov" => 1780,
            "british" => 1897,
            "mughal" => 1635,
            "ming" => 1420,
            "tokugawa" => 1640,
            "julio-claudian" => 14,
            "ptolemaic" => -47,
            "achaemenid" => -480,
            "medici" => 1485,
            "ottoman" => 1545,
            _ => (min_y + max_y) / 2,
        }
    } else {
        (min_y + max_y) / 2
    };

    (min_y, max_y, default_y.clamp(min_y, max_y))
}
