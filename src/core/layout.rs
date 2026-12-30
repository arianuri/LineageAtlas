use super::models::{
    format_year, AtlasDataset, CrossHouseBridge, Dynasty, EdgeKind, LayoutMode, Person, ViewScope,
};
use std::collections::{HashMap, HashSet};

pub const CARD_WIDTH: f32 = 216.0;
pub const CARD_HEIGHT: f32 = 68.0;
pub const HORIZONTAL_GAP: f32 = 28.0;
pub const SPOUSE_GAP: f32 = 24.0;
pub const GENERATION_GAP: f32 = 44.0;
pub const CLUSTER_PAD_X: f32 = 40.0;
pub const CLUSTER_PAD_TOP: f32 = 64.0;
pub const CLUSTER_PAD_BOTTOM: f32 = 28.0;
pub const WORLD_GAP_X: f32 = 84.0;
pub const WORLD_GAP_Y: f32 = 122.0;

#[derive(Debug, Clone)]
pub struct PositionedNode {
    pub person_id: String,
    pub dynasty_id: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub generation: usize,
}

impl PositionedNode {
    pub fn left(&self) -> f32 { self.x }
    pub fn right(&self) -> f32 { self.x + self.width }
    pub fn top(&self) -> f32 { self.y }
    pub fn bottom(&self) -> f32 { self.y + self.height }
    pub fn center_x(&self) -> f32 { self.x + self.width * 0.5 }
    pub fn center_y(&self) -> f32 { self.y + self.height * 0.5 }
}

#[derive(Debug, Clone)]
pub struct RoutedParentChildEdge {
    pub parent_id: String,
    pub child_id: String,
    pub couple_a_id: Option<String>,
    pub couple_b_id: Option<String>,
    pub kind: EdgeKind,
    pub start: (f32, f32),
    pub ctrl1: (f32, f32),
    pub ctrl2: (f32, f32),
    pub end: (f32, f32),
}

#[derive(Debug, Clone)]
pub struct RoutedMarriageEdge {
    pub partner_a_id: String,
    pub partner_b_id: String,
    pub is_primary: bool,
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub is_arc: bool,
    pub arc_offset_y: f32,
}

impl RoutedMarriageEdge {
    pub fn mid_x(&self) -> f32 { (self.x1 + self.x2) * 0.5 }
    pub fn mid_y(&self) -> f32 { (self.y1 + self.y2) * 0.5 }
}

#[derive(Debug, Clone)]
pub struct RoutedBridgeArc {
    pub bridge: CrossHouseBridge,
    pub start: (f32, f32),
    pub ctrl1: (f32, f32),
    pub ctrl2: (f32, f32),
    pub end: (f32, f32),
    pub mid: (f32, f32),
}

#[derive(Debug, Clone)]
pub struct DynastyClusterBounds {
    pub dynasty_id: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone)]
pub struct EraBand {
    pub year: i32,
    pub label: String,
    pub y: f32,
    pub is_major: bool,
}

#[derive(Debug, Clone)]
pub struct GraphLayoutResult {
    pub nodes: Vec<PositionedNode>,
    pub nodes_by_id: HashMap<String, usize>,
    pub parent_child_edges: Vec<RoutedParentChildEdge>,
    pub marriage_edges: Vec<RoutedMarriageEdge>,
    pub bridge_arcs: Vec<RoutedBridgeArc>,
    pub clusters: Vec<DynastyClusterBounds>,
    pub era_bands: Vec<EraBand>,
    pub min_x: f32,
    pub min_y: f32,
    pub max_x: f32,
    pub max_y: f32,
    pub layout_mode: LayoutMode,
    pub view_scope: ViewScope,
}

impl GraphLayoutResult {
    pub fn width(&self) -> f32 { (self.max_x - self.min_x).max(1.0) }
    pub fn height(&self) -> f32 { (self.max_y - self.min_y).max(1.0) }
    pub fn node(&self, id: &str) -> Option<&PositionedNode> {
        self.nodes_by_id.get(&id.to_lowercase()).map(|&i| &self.nodes[i])
    }
}

pub fn compute_layout(
    dataset: &AtlasDataset,
    visible_ids: &[String],
    scope: ViewScope,
    mode: LayoutMode,
    include_bridges: bool,
    monarchs_only: bool,
    include_consorts: bool,
) -> GraphLayoutResult {
    let mut dynasties: Vec<&Dynasty> = dataset
        .dynasties
        .iter()
        .filter(|d| visible_ids.iter().any(|v| v.eq_ignore_ascii_case(&d.id)))
        .collect();
    if dynasties.is_empty() && !dataset.dynasties.is_empty() {
        dynasties.push(&dataset.dynasties[0]);
    }

    let mut nodes: Vec<PositionedNode> = Vec::new();
    let mut nodes_by_id: HashMap<String, usize> = HashMap::new();
    let mut pc_edges = Vec::new();
    let mut mar_edges = Vec::new();
    let mut clusters = Vec::new();
    let mut era_bands = Vec::new();

    if scope == ViewScope::SingleDynasty || dynasties.len() == 1 {
        let d = dynasties[0];
        let (sub_nodes, sub_bands) = layout_single(d, mode, monarchs_only, include_consorts);
        era_bands.extend(sub_bands);

        if !sub_nodes.is_empty() {
            let min_x = sub_nodes.iter().map(|n| n.left()).fold(f32::INFINITY, f32::min);
            let min_y = sub_nodes.iter().map(|n| n.top()).fold(f32::INFINITY, f32::min);
            let max_x = sub_nodes.iter().map(|n| n.right()).fold(f32::NEG_INFINITY, f32::max);
            let max_y = sub_nodes.iter().map(|n| n.bottom()).fold(f32::NEG_INFINITY, f32::max);
            clusters.push(DynastyClusterBounds {
                dynasty_id: d.id.clone(),
                x: min_x - CLUSTER_PAD_X,
                y: min_y - CLUSTER_PAD_TOP,
                width: (max_x - min_x) + CLUSTER_PAD_X * 2.0,
                height: (max_y - min_y) + CLUSTER_PAD_TOP + CLUSTER_PAD_BOTTOM,
            });
        }
        for n in sub_nodes {
            nodes_by_id.insert(n.person_id.to_lowercase(), nodes.len());
            nodes.push(n);
        }
        let (pcs, ms) = route_edges(d, &nodes, &nodes_by_id);
        pc_edges.extend(pcs);
        mar_edges.extend(ms);
    } else {
        dynasties.sort_by_key(|d| world_order(&d.id));
        struct LocalPack<'a> {
            dynasty: &'a Dynasty,
            nodes: Vec<PositionedNode>,
            w: f32,
            h: f32,
        }
        let mut locals = Vec::new();
        for d in dynasties {
            let (mut sub_nodes, _) = layout_single(d, LayoutMode::HierarchicalTree, monarchs_only, include_consorts);
            if sub_nodes.is_empty() { continue; }
            let min_x = sub_nodes.iter().map(|n| n.left()).fold(f32::INFINITY, f32::min);
            let min_y = sub_nodes.iter().map(|n| n.top()).fold(f32::INFINITY, f32::min);
            for n in &mut sub_nodes {
                n.x -= min_x;
                n.y -= min_y;
            }
            let w = sub_nodes.iter().map(|n| n.right()).fold(0.0_f32, f32::max);
            let h = sub_nodes.iter().map(|n| n.bottom()).fold(0.0_f32, f32::max);
            locals.push(LocalPack { dynasty: d, nodes: sub_nodes, w, h });
        }

        let mut rows: Vec<Vec<LocalPack>> = Vec::new();
        if locals.len() <= 6 {
            let per_row = if locals.len() <= 3 { locals.len() } else { (locals.len() + 1) / 2 };
            let mut cur = Vec::new();
            for item in locals {
                cur.push(item);
                if cur.len() == per_row {
                    rows.push(cur);
                    cur = Vec::new();
                }
            }
            if !cur.is_empty() { rows.push(cur); }
        } else {
            let mut buckets: HashMap<usize, Vec<LocalPack>> = HashMap::new();
            for item in locals {
                buckets.entry(world_row(&item.dynasty.id)).or_default().push(item);
            }
            let mut keys: Vec<usize> = buckets.keys().copied().collect();
            keys.sort();
            for k in keys {
                if let Some(v) = buckets.remove(&k) { rows.push(v); }
            }
        }

        let mut cursor_y = 0.0;
        for row in rows {
            let row_h = row.iter().map(|it| it.h + CLUSTER_PAD_TOP + CLUSTER_PAD_BOTTOM).fold(0.0_f32, f32::max);
            let row_w: f32 = row.iter().map(|it| it.w + CLUSTER_PAD_X * 2.0).sum::<f32>()
                + WORLD_GAP_X * (row.len().saturating_sub(1) as f32);
            let mut cursor_x = -row_w * 0.5;

            for it in row {
                let cw = it.w + CLUSTER_PAD_X * 2.0;
                let ch = it.h + CLUSTER_PAD_TOP + CLUSTER_PAD_BOTTOM;
                let ox = cursor_x + CLUSTER_PAD_X;
                let oy = cursor_y + CLUSTER_PAD_TOP;
                for mut n in it.nodes {
                    n.x += ox;
                    n.y += oy;
                    nodes_by_id.insert(n.person_id.to_lowercase(), nodes.len());
                    nodes.push(n);
                }
                let (pcs, ms) = route_edges(it.dynasty, &nodes, &nodes_by_id);
                pc_edges.extend(pcs);
                mar_edges.extend(ms);
                clusters.push(DynastyClusterBounds {
                    dynasty_id: it.dynasty.id.clone(),
                    x: cursor_x,
                    y: cursor_y,
                    width: cw,
                    height: ch,
                });
                cursor_x += cw + WORLD_GAP_X;
            }
            cursor_y += row_h + WORLD_GAP_Y;
        }
    }

    let mut bridge_arcs = Vec::new();
    if include_bridges {
        for b in &dataset.bridges {
            let (Some(&ai), Some(&bi)) = (
                nodes_by_id.get(&b.from_person_id.to_lowercase()),
                nodes_by_id.get(&b.to_person_id.to_lowercase()),
            ) else { continue };
            let a = &nodes[ai];
            let bn = &nodes[bi];
            let dx = bn.center_x() - a.center_x();
            let dy = bn.center_y() - a.center_y();
            let (start, end) = if dx.abs() >= dy.abs() {
                ((if dx >= 0.0 { a.right() } else { a.left() }, a.center_y()),
                 (if dx >= 0.0 { bn.left() } else { bn.right() }, bn.center_y()))
            } else {
                ((a.center_x(), if dy >= 0.0 { a.bottom() } else { a.top() }),
                 (bn.center_x(), if dy >= 0.0 { bn.top() } else { bn.bottom() }))
            };
            let dist = (dx * dx + dy * dy).sqrt();
            let lift = (dist * 0.18).clamp(48.0, 220.0);
            let (ctrl1, ctrl2) = if dx.abs() >= dy.abs() {
                ((start.0 + if dx >= 0.0 { lift } else { -lift }, start.1 - lift * 0.35),
                 (end.0 + if dx >= 0.0 { -lift } else { lift }, end.1 - lift * 0.35))
            } else {
                ((start.0 + lift * 0.4, start.1 + if dy >= 0.0 { lift } else { -lift }),
                 (end.0 + lift * 0.4, end.1 + if dy >= 0.0 { -lift } else { lift }))
            };
            let mid = (
                0.125 * start.0 + 0.375 * ctrl1.0 + 0.375 * ctrl2.0 + 0.125 * end.0,
                0.125 * start.1 + 0.375 * ctrl1.1 + 0.375 * ctrl2.1 + 0.125 * end.1,
            );
            bridge_arcs.push(RoutedBridgeArc { bridge: b.clone(), start, ctrl1, ctrl2, end, mid });
        }
    }

    let (min_x, min_y, max_x, max_y) = if !clusters.is_empty() {
        (
            clusters.iter().map(|c| c.x).fold(f32::INFINITY, f32::min) - 60.0,
            clusters.iter().map(|c| c.y).fold(f32::INFINITY, f32::min) - 60.0,
            clusters.iter().map(|c| c.x + c.width).fold(f32::NEG_INFINITY, f32::max) + 60.0,
            clusters.iter().map(|c| c.y + c.height).fold(f32::NEG_INFINITY, f32::max) + 60.0,
        )
    } else {
        (0.0, 0.0, 800.0, 500.0)
    };

    GraphLayoutResult {
        nodes,
        nodes_by_id,
        parent_child_edges: pc_edges,
        marriage_edges: mar_edges,
        bridge_arcs,
        clusters,
        era_bands,
        min_x,
        min_y,
        max_x,
        max_y,
        layout_mode: mode,
        view_scope: scope,
    }
}

fn world_order(id: &str) -> usize {
    match id.to_lowercase().as_str() {
        "tudor" => 1, "habsburg" => 2, "bourbon" => 3, "medici" => 4,
        "british" => 5, "romanov" => 6, "ottoman" => 7,
        "mughal" => 8, "ming" => 9, "tokugawa" => 10,
        "julio-claudian" => 11, "ptolemaic" => 12, "achaemenid" => 13,
        "greek-olympians" => 14, "norse-aesir" => 15, _ => 99,
    }
}

fn world_row(id: &str) -> usize {
    match id.to_lowercase().as_str() {
        "tudor" | "habsburg" | "bourbon" | "medici" => 0,
        "british" | "romanov" | "ottoman" => 1,
        "mughal" | "ming" | "tokugawa" => 2,
        "julio-claudian" | "ptolemaic" | "achaemenid" => 3,
        _ => 4,
    }
}

fn layout_single(
    dynasty: &Dynasty,
    mode: LayoutMode,
    monarchs_only: bool,
    include_consorts: bool,
) -> (Vec<PositionedNode>, Vec<EraBand>) {
    let mut visible: Vec<&Person> = dynasty
        .people
        .iter()
        .filter(|p| (!monarchs_only || p.is_monarch) && (include_consorts || !p.is_consort || p.is_monarch))
        .collect();
    if visible.is_empty() {
        visible = dynasty.people.iter().collect();
    }
    let vis_ids: HashSet<String> = visible.iter().map(|p| p.id.to_lowercase()).collect();
    let by_id: HashMap<String, &Person> = visible.iter().map(|p| (p.id.to_lowercase(), *p)).collect();

    let mut parents: HashMap<String, Vec<String>> = vis_ids.iter().map(|id| (id.clone(), vec![])).collect();
    let mut children: HashMap<String, Vec<String>> = vis_ids.iter().map(|id| (id.clone(), vec![])).collect();
    for e in &dynasty.parent_child {
        let pid = e.parent_id.to_lowercase();
        let cid = e.child_id.to_lowercase();
        if vis_ids.contains(&pid) && vis_ids.contains(&cid) {
            parents.entry(cid.clone()).or_default().push(pid.clone());
            children.entry(pid).or_default().push(cid);
        }
    }

    let mut gens: HashMap<String, usize> = HashMap::new();
    let mut visiting = HashSet::new();
    fn depth(
        id: &str,
        parents: &HashMap<String, Vec<String>>,
        gens: &mut HashMap<String, usize>,
        visiting: &mut HashSet<String>,
    ) -> usize {
        if let Some(&g) = gens.get(id) { return g; }
        if !visiting.insert(id.to_string()) { return 0; }
        let mut max_p: Option<usize> = None;
        if let Some(ps) = parents.get(id) {
            for p in ps {
                let d = depth(p, parents, gens, visiting);
                max_p = Some(max_p.map_or(d, |m| m.max(d)));
            }
        }
        visiting.remove(id);
        let g = max_p.map_or(0, |m| m + 1);
        gens.insert(id.to_string(), g);
        g
    }
    for id in &vis_ids {
        depth(id, &parents, &mut gens, &mut visiting);
    }

    // Align childless consorts with spouse generation
    for m in &dynasty.marriages {
        let a = m.partner_a_id.to_lowercase();
        let b = m.partner_b_id.to_lowercase();
        if !vis_ids.contains(&a) || !vis_ids.contains(&b) { continue; }
        let a_has = !parents[&a].is_empty();
        let b_has = !parents[&b].is_empty();
        if a_has && !b_has && children[&b].iter().all(|c| parents[c].contains(&a)) {
            gens.insert(b, gens[&a]);
        } else if b_has && !a_has && children[&a].iter().all(|c| parents[c].contains(&b)) {
            gens.insert(a, gens[&b]);
        } else if !a_has && !b_has {
            let t = gens[&a].max(gens[&b]);
            gens.insert(a, t);
            gens.insert(b, t);
        }
    }

    let max_gen = gens.values().copied().max().unwrap_or(0);
    let mut layers: Vec<Vec<String>> = Vec::new();
    for g in 0..=max_gen {
        let mut mem: Vec<String> = vis_ids.iter().filter(|id| gens[*id] == g).cloned().collect();
        mem.sort_by_key(|id| {
            let p = by_id[id];
            (p.birth_year.unwrap_or(i32::MAX), p.name.clone())
        });
        if !mem.is_empty() { layers.push(mem); }
    }

    let mut same_spouses: HashMap<String, Vec<String>> = vis_ids.iter().map(|id| (id.clone(), vec![])).collect();
    for m in &dynasty.marriages {
        let a = m.partner_a_id.to_lowercase();
        let b = m.partner_b_id.to_lowercase();
        if vis_ids.contains(&a) && vis_ids.contains(&b) && gens[&a] == gens[&b] {
            same_spouses.entry(a.clone()).or_default().push(b.clone());
            same_spouses.entry(b).or_default().push(a);
        }
    }

    // 2-pass barycenter + balanced multi-spouse flanking
    let mut pos: HashMap<String, f32> = HashMap::new();
    let refresh = |layers: &[Vec<String>], pos: &mut HashMap<String, f32>| {
        for layer in layers {
            for (i, id) in layer.iter().enumerate() {
                pos.insert(id.clone(), i as f32);
            }
        }
    };
    refresh(&layers, &mut pos);

    for _ in 0..3 {
        for l in 1..layers.len() {
            let weights: HashMap<String, f32> = layers[l]
                .iter()
                .map(|id| {
                    let mut ps: Vec<f32> = parents[id].iter().filter_map(|p| pos.get(p).copied()).collect();
                    if ps.is_empty() {
                        if let Some(sp) = same_spouses[id].iter().find(|s| !parents[*s].is_empty()) {
                            ps = parents[sp].iter().filter_map(|p| pos.get(p).copied()).collect();
                        }
                    }
                    let w = if !ps.is_empty() {
                        ps.iter().sum::<f32>() / ps.len() as f32
                    } else {
                        pos.get(id).copied().unwrap_or(0.0) + 100.0
                    };
                    (id.clone(), w)
                })
                .collect();
            layers[l] = group_couples(&layers[l], &same_spouses, &weights, &by_id);
            refresh(&layers, &mut pos);
        }
        for l in (0..layers.len().saturating_sub(1)).rev() {
            let weights: HashMap<String, f32> = layers[l]
                .iter()
                .map(|id| {
                    let cs: Vec<f32> = children[id].iter().filter_map(|c| pos.get(c).copied()).collect();
                    let w = if !cs.is_empty() {
                        cs.iter().sum::<f32>() / cs.len() as f32
                    } else {
                        pos.get(id).copied().unwrap_or(0.0)
                    };
                    (id.clone(), w)
                })
                .collect();
            layers[l] = group_couples(&layers[l], &same_spouses, &weights, &by_id);
            refresh(&layers, &mut pos);
        }
    }

    let mut nodes: Vec<PositionedNode> = Vec::new();
    let mut idx_by_id: HashMap<String, usize> = HashMap::new();
    for (g, layer) in layers.iter().enumerate() {
        let mut total_w = 0.0;
        for i in 0..layer.len() {
            total_w += CARD_WIDTH;
            if i + 1 < layer.len() {
                let married = same_spouses[&layer[i]].contains(&layer[i + 1]);
                total_w += if married { SPOUSE_GAP } else { HORIZONTAL_GAP };
            }
        }
        let mut x = -total_w * 0.5;
        let y = g as f32 * (CARD_HEIGHT + GENERATION_GAP);
        for i in 0..layer.len() {
            let id = &layer[i];
            let p = by_id[id];
            idx_by_id.insert(id.clone(), nodes.len());
            nodes.push(PositionedNode {
                person_id: p.id.clone(),
                dynasty_id: dynasty.id.clone(),
                x,
                y,
                width: CARD_WIDTH,
                height: CARD_HEIGHT,
                generation: g,
            });
            x += CARD_WIDTH;
            if i + 1 < layer.len() {
                let married = same_spouses[id].contains(&layer[i + 1]);
                x += if married { SPOUSE_GAP } else { HORIZONTAL_GAP };
            }
        }
    }

    // Gentle relaxation toward parents
    for _ in 0..2 {
        for g in 1..layers.len() {
            let layer_idxs: Vec<usize> = layers[g].iter().map(|id| idx_by_id[id]).collect();
            let desired: Vec<f32> = layer_idxs
                .iter()
                .map(|&idx| {
                    let id = nodes[idx].person_id.to_lowercase();
                    let ps: Vec<f32> = parents[&id].iter().filter_map(|p| idx_by_id.get(p).map(|&pi| nodes[pi].center_x())).collect();
                    if !ps.is_empty() {
                        ps.iter().sum::<f32>() / ps.len() as f32 - CARD_WIDTH * 0.5
                    } else {
                        nodes[idx].x
                    }
                })
                .collect();
            for i in 0..layer_idxs.len() {
                let idx = layer_idxs[i];
                let mut target = nodes[idx].x * 0.35 + desired[i] * 0.65;
                if i > 0 {
                    let prev = &nodes[layer_idxs[i - 1]];
                    let married = same_spouses[&prev.person_id.to_lowercase()].contains(&nodes[idx].person_id.to_lowercase());
                    target = target.max(prev.right() + if married { SPOUSE_GAP } else { HORIZONTAL_GAP });
                }
                nodes[idx].x = target;
            }
        }
    }

    let mut era_bands = Vec::new();
    if mode == LayoutMode::ChronologicalAxis {
        let year_of = |pid: &str| -> Option<i32> {
            let p = by_id.get(&pid.to_lowercase())?;
            p.birth_year.or(p.reign_start)
        };
        let years: Vec<i32> = nodes.iter().filter_map(|n| year_of(&n.person_id)).collect();
        if years.len() >= 2 {
            let min_y = *years.iter().min().unwrap();
            let max_y = *years.iter().max().unwrap();
            let span = (max_y - min_y).max(20) as f32;
            let step = if span <= 120.0 { 20 } else if span <= 300.0 { 50 } else if span <= 700.0 { 100 } else { 200 };
            let px_per_yr = (1150.0 / span).clamp(2.2, 7.5);
            let bs = (min_y as f32 / step as f32).floor() as i32 * step;
            let be = (max_y as f32 / step as f32).ceil() as i32 * step;
            let mut yv = bs;
            while yv <= be {
                era_bands.push(EraBand {
                    year: yv,
                    label: format_year(yv),
                    y: (yv - min_y) as f32 * px_per_yr,
                    is_major: yv % (step * 2) == 0 || yv == 0,
                });
                yv += step;
            }
            for n in &mut nodes {
                if let Some(y) = year_of(&n.person_id) {
                    n.y = (y - min_y) as f32 * px_per_yr;
                }
            }
            let mut order: Vec<usize> = (0..nodes.len()).collect();
            order.sort_by(|&a, &b| nodes[a].y.total_cmp(&nodes[b].y).then_with(|| nodes[a].x.total_cmp(&nodes[b].x)));
            for i in 0..order.len() {
                for j in 0..i {
                    let ai = order[j];
                    let bi = order[i];
                    let (ax1, ax2, ay1, ay2) = (nodes[ai].left(), nodes[ai].right(), nodes[ai].top(), nodes[ai].bottom());
                    let (bx1, bx2, by1, by2) = (nodes[bi].left(), nodes[bi].right(), nodes[bi].top(), nodes[bi].bottom());
                    let x_ov = !(bx2 + 14.0 < ax1 || bx1 > ax2 + 14.0);
                    let y_ov = by1 < ay2 + 18.0 && by2 > ay1 - 18.0;
                    if x_ov && y_ov {
                        nodes[bi].y = ay2 + 18.0;
                    }
                }
            }
        }
    }

    (nodes, era_bands)
}

fn group_couples(
    layer: &[String],
    same_spouses: &HashMap<String, Vec<String>>,
    weights: &HashMap<String, f32>,
    by_id: &HashMap<String, &Person>,
) -> Vec<String> {
    let mut sorted = layer.to_vec();
    sorted.sort_by(|a, b| {
        weights.get(a).unwrap_or(&0.0).total_cmp(weights.get(b).unwrap_or(&0.0))
            .then_with(|| by_id[a].birth_year.unwrap_or(i32::MAX).cmp(&by_id[b].birth_year.unwrap_or(i32::MAX)))
    });
    let mut hubs: Vec<String> = sorted.iter().filter(|id| same_spouses[*id].len() >= 2).cloned().collect();
    hubs.sort_by(|a, b| same_spouses[b].len().cmp(&same_spouses[a].len()));
    let mut seeds = hubs;
    for id in &sorted {
        if !seeds.contains(id) { seeds.push(id.clone()); }
    }

    let mut placed = HashSet::new();
    let mut units: Vec<(f32, Vec<String>)> = Vec::new();
    for id in seeds {
        if !placed.insert(id.clone()) { continue; }
        let mut sps: Vec<String> = same_spouses[&id]
            .iter()
            .filter(|s| !placed.contains(*s) && by_id.contains_key(*s))
            .cloned()
            .collect();
        sps.sort_by_key(|s| by_id[s].birth_year.unwrap_or(i32::MAX));
        let mut members = Vec::new();
        if sps.len() >= 3 {
            let left = sps.len() / 2;
            for s in &sps[..left] {
                if placed.insert(s.clone()) { members.push(s.clone()); }
            }
            members.push(id.clone());
            for s in &sps[left..] {
                if placed.insert(s.clone()) { members.push(s.clone()); }
            }
        } else {
            members.push(id.clone());
            for s in sps {
                if placed.insert(s.clone()) { members.push(s); }
            }
        }
        units.push((*weights.get(&id).unwrap_or(&0.0), members));
    }
    units.sort_by(|a, b| a.0.total_cmp(&b.0));
    units.into_iter().flat_map(|(_, m)| m).collect()
}

fn pair_key(a: &str, b: &str) -> String {
    let al = a.to_lowercase();
    let bl = b.to_lowercase();
    if al <= bl { format!("{al}|{bl}") } else { format!("{bl}|{al}") }
}

fn route_edges(
    dynasty: &Dynasty,
    nodes: &[PositionedNode],
    nodes_by_id: &HashMap<String, usize>,
) -> (Vec<RoutedParentChildEdge>, Vec<RoutedMarriageEdge>) {
    let mut marriages = Vec::new();
    let mut midpoints: HashMap<String, (f32, f32)> = HashMap::new();
    let mut arc_i = 0usize;

    for m in &dynasty.marriages {
        let (Some(&ai), Some(&bi)) = (
            nodes_by_id.get(&m.partner_a_id.to_lowercase()),
            nodes_by_id.get(&m.partner_b_id.to_lowercase()),
        ) else { continue };
        let na = &nodes[ai];
        let nb = &nodes[bi];
        let (l, r) = if na.center_x() <= nb.center_x() { (na, nb) } else { (nb, na) };
        let adjacent = (l.y - r.y).abs() < 40.0 && (r.left() - l.right()) < CARD_WIDTH * 0.9;
        let (x1, y1, x2, y2, arc_off) = if adjacent {
            (l.right(), l.center_y(), r.left(), r.center_y(), 0.0)
        } else {
            let off = 22.0 + (arc_i % 3) as f32 * 12.0;
            arc_i += 1;
            (l.center_x(), l.bottom(), r.center_x(), r.bottom(), off)
        };
        marriages.push(RoutedMarriageEdge {
            partner_a_id: m.partner_a_id.clone(),
            partner_b_id: m.partner_b_id.clone(),
            is_primary: m.is_primary,
            x1, y1, x2, y2,
            is_arc: !adjacent,
            arc_offset_y: arc_off,
        });
        midpoints.insert(pair_key(&m.partner_a_id, &m.partner_b_id), ((x1 + x2) * 0.5, (y1 + y2) * 0.5 + arc_off * 0.5));
    }

    let mut pc_edges = Vec::new();
    let mut by_child: HashMap<String, Vec<&super::models::FamilyEdge>> = HashMap::new();
    for e in &dynasty.parent_child {
        if nodes_by_id.contains_key(&e.parent_id.to_lowercase()) && nodes_by_id.contains_key(&e.child_id.to_lowercase()) {
            by_child.entry(e.child_id.to_lowercase()).or_default().push(e);
        }
    }

    for (child_k, edges) in by_child {
        let child = &nodes[nodes_by_id[&child_k]];
        let mut used = HashSet::new();
        for i in 0..edges.len() {
            for j in (i + 1)..edges.len() {
                let (e1, e2) = (edges[i], edges[j]);
                if used.contains(&e1.parent_id.to_lowercase()) || used.contains(&e2.parent_id.to_lowercase()) { continue; }
                if e1.kind == EdgeKind::Biological && e2.kind == EdgeKind::Biological {
                    if let Some(&mid) = midpoints.get(&pair_key(&e1.parent_id, &e2.parent_id)) {
                        let start = mid;
                        let end = (child.center_x(), child.top());
                        let mid_y = start.1 + (end.1 - start.1) * 0.54;
                        pc_edges.push(RoutedParentChildEdge {
                            parent_id: e1.parent_id.clone(),
                            child_id: child.person_id.clone(),
                            couple_a_id: Some(e1.parent_id.clone()),
                            couple_b_id: Some(e2.parent_id.clone()),
                            kind: EdgeKind::Biological,
                            start,
                            ctrl1: (start.0, mid_y),
                            ctrl2: (end.0, mid_y),
                            end,
                        });
                        used.insert(e1.parent_id.to_lowercase());
                        used.insert(e2.parent_id.to_lowercase());
                    }
                }
            }
        }
        for e in edges {
            if used.contains(&e.parent_id.to_lowercase()) { continue; }
            let p = &nodes[nodes_by_id[&e.parent_id.to_lowercase()]];
            let (mut sy, mut ey) = (p.bottom(), child.top());
            if ey < sy - 10.0 {
                sy = p.top();
                ey = child.bottom();
            }
            let mid_y = sy + (ey - sy) * 0.52;
            let shift = if e.kind == EdgeKind::Adoptive { 18.0 } else { 0.0 };
            pc_edges.push(RoutedParentChildEdge {
                parent_id: e.parent_id.clone(),
                child_id: e.child_id.clone(),
                couple_a_id: None,
                couple_b_id: None,
                kind: e.kind,
                start: (p.center_x(), sy),
                ctrl1: (p.center_x() + shift, mid_y),
                ctrl2: (child.center_x() + shift, mid_y),
                end: (child.center_x(), ey),
            });
        }
    }

    (pc_edges, marriages)
}
