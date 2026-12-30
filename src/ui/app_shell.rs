use crate::core::generator::{self, DiscoveredDynasty, DynastyCandidate, GenerationResult};
use crate::core::layout::{self, GraphLayoutResult};
use crate::core::loader;
use crate::core::models::{
    format_year, AtlasDataset, Dynasty, DynastyGroup, EdgeKind, LayoutMode, ThemeVariant,
    ViewScope,
};
use crate::core::pathfinder::{self, RelationshipPathResult};
use crate::core::search;
use crate::core::svg_export::{self, SvgExportOptions};
use crate::core::timeline::{self, TimelinePresence, TimelineSnapshot};
use crate::core::visual_profiles;
use crate::ui::theme::UiPalette;
use gpui::{
    canvas, div, point, prelude::FluentBuilder, px, size, App, Bounds, Context, ElementId,
    FocusHandle, Focusable, InteractiveElement, IntoElement, KeyDownEvent, MouseButton,
    MouseDownEvent, MouseMoveEvent, ParentElement, Render, Rgba, ScrollEvent, SharedString,
    StatefulInteractiveElement, Styled, Window, WindowControlArea,
};
use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::Instant;

const FONT_TEXT: &str = "Segoe UI Variable Text";
const FONT_DISPLAY: &str = "Segoe UI Variable Display";
const FONT_ICON: &str = "Segoe Fluent Icons";

// Segoe Fluent Icons codepoints
const IC_HOME: &str = "\u{E80F}";
const IC_ADD: &str = "\u{E710}";
const IC_GLOBE: &str = "\u{E774}";
const IC_SEARCH: &str = "\u{E721}";
const IC_SAVE: &str = "\u{E74E}";
const IC_THEME: &str = "\u{E793}";
const IC_SETTINGS: &str = "\u{E713}";
const IC_CHEVRON_R: &str = "\u{E76C}";
const IC_PLAY: &str = "\u{E768}";
const IC_PAUSE: &str = "\u{E769}";
const IC_TREE: &str = "\u{E8FD}";
const IC_LINK: &str = "\u{E71B}";
const IC_CLOCK: &str = "\u{E823}";
const IC_INFO: &str = "\u{E946}";
const IC_CLOSE: &str = "\u{E8BB}";
const IC_FIT: &str = "\u{E740}";
const IC_CHROME_MIN: &str = "\u{E921}";
const IC_CHROME_MAX: &str = "\u{E922}";
const IC_DISCOVER: &str = "\u{E71D}";
const IC_DOWNLOAD: &str = "\u{E896}";
const IC_CHECK: &str = "\u{E73E}";
const IC_REFRESH: &str = "\u{E72C}";

#[derive(Debug, Clone, Default)]
pub struct LaunchOptions {
    pub dynasty: Option<String>,
    pub light: bool,
    pub world: bool,
    pub chrono: bool,
    pub open_path_demo: bool,
    pub open_search: bool,
    pub open_gen: bool,
    pub open_discover: bool,
    pub initial_zoom: Option<f32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActivePage {
    Home,
    Discover,
    Tree,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveInput {
    None,
    Search,
    GenQuery,
    DiscoverQuery,
}

enum GenMsg {
    Candidates(Result<Vec<DynastyCandidate>, String>),
    Generated(GenerationResult),
}

enum DiscoverMsg {
    Results(Result<Vec<DiscoveredDynasty>, String>),
    Installed(GenerationResult),
}

fn paint_hline(
    w: &mut Window,
    x1: f32,
    x2: f32,
    y: f32,
    thickness: f32,
    color: Rgba,
    vp: (f32, f32, f32, f32),
    dashed: bool,
) {
    if !x1.is_finite() || !x2.is_finite() || !y.is_finite() || !thickness.is_finite() {
        return;
    }
    let (vx, vy, vw, vh) = vp;
    if y + thickness < vy - 4.0 || y - thickness > vy + vh + 4.0 {
        return;
    }
    let lo = x1.min(x2).max(vx - 4.0);
    let hi = x1.max(x2).min(vx + vw + 4.0);
    if hi <= lo + 0.25 {
        return;
    }
    let t = thickness.clamp(1.0, 4.0);
    if !dashed {
        w.paint_quad(gpui::fill(
            Bounds {
                origin: point(px(lo), px(y - t * 0.5)),
                size: size(px(hi - lo), px(t)),
            },
            color,
        ));
    } else {
        let mut cur = lo;
        let mut count = 0;
        while cur < hi && count < 160 {
            let end = (cur + 6.0).min(hi);
            w.paint_quad(gpui::fill(
                Bounds {
                    origin: point(px(cur), px(y - t * 0.5)),
                    size: size(px((end - cur).max(0.5)), px(t)),
                },
                color,
            ));
            cur += 10.0;
            count += 1;
        }
    }
}

fn paint_vline(
    w: &mut Window,
    x: f32,
    y1: f32,
    y2: f32,
    thickness: f32,
    color: Rgba,
    vp: (f32, f32, f32, f32),
    dashed: bool,
) {
    if !x.is_finite() || !y1.is_finite() || !y2.is_finite() || !thickness.is_finite() {
        return;
    }
    let (vx, vy, vw, vh) = vp;
    if x + thickness < vx - 4.0 || x - thickness > vx + vw + 4.0 {
        return;
    }
    let lo = y1.min(y2).max(vy - 4.0);
    let hi = y1.max(y2).min(vy + vh + 4.0);
    if hi <= lo + 0.25 {
        return;
    }
    let t = thickness.clamp(1.0, 4.0);
    if !dashed {
        w.paint_quad(gpui::fill(
            Bounds {
                origin: point(px(x - t * 0.5), px(lo)),
                size: size(px(t), px(hi - lo)),
            },
            color,
        ));
    } else {
        let mut cur = lo;
        let mut count = 0;
        while cur < hi && count < 160 {
            let end = (cur + 6.0).min(hi);
            w.paint_quad(gpui::fill(
                Bounds {
                    origin: point(px(x - t * 0.5), px(cur)),
                    size: size(px(t), px((end - cur).max(0.5))),
                },
                color,
            ));
            cur += 10.0;
            count += 1;
        }
    }
}

fn paint_ortho_edge(
    w: &mut Window,
    s: (f32, f32),
    e: (f32, f32),
    mid_y: f32,
    thickness: f32,
    color: Rgba,
    vp: (f32, f32, f32, f32),
    dashed: bool,
) {
    let (vx, vy, vw, vh) = vp;
    if s.0.max(e.0) < vx - 20.0
        || s.0.min(e.0) > vx + vw + 20.0
        || s.1.max(e.1).max(mid_y) < vy - 20.0
        || s.1.min(e.1).min(mid_y) > vy + vh + 20.0
    {
        return;
    }
    paint_vline(w, s.0, s.1, mid_y, thickness, color, vp, dashed);
    paint_hline(w, s.0, e.0, mid_y, thickness, color, vp, dashed);
    paint_vline(w, e.0, mid_y, e.1, thickness, color, vp, dashed);
}

fn paint_dot(w: &mut Window, cx: f32, cy: f32, r: f32, color: Rgba, vp: (f32, f32, f32, f32)) {
    let (vx, vy, vw, vh) = vp;
    if cx + r < vx || cx - r > vx + vw || cy + r < vy || cy - r > vy + vh {
        return;
    }
    w.paint_quad(gpui::quad(
        Bounds {
            origin: point(px(cx - r), px(cy - r)),
            size: size(px(r * 2.0), px(r * 2.0)),
        },
        px(r),
        color,
        px(0.0),
        color,
        gpui::BorderStyle::Solid,
    ));
}

pub struct LineageAtlasView {
    focus_handle: FocusHandle,
    tokio_rt: Arc<tokio::runtime::Runtime>,
    dataset: AtlasDataset,
    theme: ThemeVariant,
    page: ActivePage,
    scope: ViewScope,
    layout_mode: LayoutMode,
    region_filter: Option<DynastyGroup>,
    active_dynasty_id: String,
    selected_person_id: Option<String>,
    hovered_person_id: Option<String>,
    hovered_bridge_idx: Option<usize>,

    // Filters & popovers
    cross_bridges: bool,
    monarchs_only: bool,
    include_consorts: bool,
    include_mythology: bool,
    options_open: bool,
    right_drawer_open: bool,

    // Camera (screen = world * zoom + pan)
    zoom: f32,
    pan_x: f32,
    pan_y: f32,
    target_zoom: f32,
    target_pan_x: f32,
    target_pan_y: f32,
    animating_cam: bool,
    vel_x: f32,
    vel_y: f32,
    dragging: bool,
    drag_last: (f32, f32),
    needs_initial_fit: bool,
    requested_initial_zoom: Option<f32>,
    scrubber_dragging: bool,

    // Shared lock-free layout bounds (no re-entrant entity update in prepaint!)
    canvas_rect: Rc<Cell<(f32, f32, f32, f32)>>,
    scrubber_rect: Rc<Cell<(f32, f32)>>,
    last_scale_factor: f32,

    // Timeline
    timeline_enabled: bool,
    timeline_min: i32,
    timeline_max: i32,
    timeline_year: i32,
    timeline_year_f: f32,
    timeline_playing: bool,
    timeline_speed: f32,

    // Path Finder
    path_panel_open: bool,
    path_start_id: Option<String>,
    path_end_id: Option<String>,
    active_path: Option<RelationshipPathResult>,
    path_highlight_ids: HashSet<String>,

    // Toast
    bridge_toast: Option<(String, String, f32)>,

    // Search Modal (Ctrl+K)
    search_open: bool,
    search_query: String,
    search_selected: usize,
    search_monarchs_only: bool,

    // Generator Modal
    generator_open: bool,
    gen_query: String,
    gen_max_members: usize,
    gen_candidates: Vec<DynastyCandidate>,
    gen_selected_cand: Option<usize>,
    gen_status: String,
    gen_busy: bool,
    gen_rx: Option<Receiver<GenMsg>>,

    // Live Internet Discover
    discover_query: String,
    discover_region: Option<&'static str>,
    discover_items: Vec<DiscoveredDynasty>,
    discover_status: String,
    discover_busy: bool,
    discover_installing_id: Option<String>,
    discover_loaded_once: bool,
    discover_rx: Option<Receiver<DiscoverMsg>>,

    // Export Modal
    export_open: bool,
    export_scale: f32,
    export_include_bg: bool,
    export_include_cartouche: bool,
    export_status: String,

    active_input: ActiveInput,
    last_tick: Instant,
    layout: GraphLayoutResult,
}

impl Focusable for LineageAtlasView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl LineageAtlasView {
    pub fn new_with_options(
        window: &mut Window,
        cx: &mut Context<Self>,
        opts: LaunchOptions,
    ) -> Self {
        let tokio_rt = Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .expect("tokio runtime"),
        );

        let dataset = loader::load_embedded(true).expect("load embedded atlas dataset");
        let active_dynasty_id = opts
            .dynasty
            .as_deref()
            .and_then(|req| dataset.dynasty(req).map(|d| d.id.clone()))
            .or_else(|| dataset.dynasty("mughal").map(|d| d.id.clone()))
            .unwrap_or_else(|| dataset.dynasties[0].id.clone());

        let jump_to_tree = opts.dynasty.is_some()
            || opts.world
            || opts.chrono
            || opts.open_path_demo
            || opts.initial_zoom.is_some();

        let scope = if opts.world {
            ViewScope::ConnectedWorld
        } else {
            ViewScope::SingleDynasty
        };
        let layout_mode = if opts.chrono && !opts.world {
            LayoutMode::ChronologicalAxis
        } else {
            LayoutMode::HierarchicalTree
        };
        let vis_ids = if scope == ViewScope::ConnectedWorld {
            dataset.dynasties.iter().map(|d| d.id.clone()).collect::<Vec<_>>()
        } else {
            vec![active_dynasty_id.clone()]
        };

        let layout = layout::compute_layout(&dataset, &vis_ids, scope, layout_mode, true, false, true);

        let active_d = dataset.dynasty(&active_dynasty_id).unwrap();
        let (tmin, tmax, tdef) = timeline::get_range(&[active_d]);
        let initial_sel = active_d
            .people
            .iter()
            .find(|p| p.display_name().contains("Akbar") || p.is_monarch)
            .or_else(|| active_d.people.first())
            .map(|p| p.id.clone());

        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);
        let init_zoom = opts.initial_zoom.unwrap_or(0.65).clamp(0.16, 2.5);

        let mut view = Self {
            focus_handle,
            tokio_rt,
            dataset,
            theme: if opts.light {
                ThemeVariant::WarmParchment
            } else {
                ThemeVariant::DarkObsidian
            },
            page: if opts.open_discover {
                ActivePage::Discover
            } else if jump_to_tree {
                ActivePage::Tree
            } else {
                ActivePage::Home
            },
            scope,
            layout_mode,
            region_filter: None,
            active_dynasty_id,
            selected_person_id: initial_sel,
            hovered_person_id: None,
            hovered_bridge_idx: None,

            cross_bridges: true,
            monarchs_only: false,
            include_consorts: true,
            include_mythology: true,
            options_open: false,
            right_drawer_open: true,

            zoom: init_zoom,
            pan_x: 420.0,
            pan_y: 80.0,
            target_zoom: init_zoom,
            target_pan_x: 420.0,
            target_pan_y: 80.0,
            animating_cam: false,
            vel_x: 0.0,
            vel_y: 0.0,
            dragging: false,
            drag_last: (0.0, 0.0),
            needs_initial_fit: true,
            requested_initial_zoom: opts.initial_zoom,
            scrubber_dragging: false,

            canvas_rect: Rc::new(Cell::new((250.0, 108.0, 900.0, 620.0))),
            scrubber_rect: Rc::new(Cell::new((300.0, 400.0))),
            last_scale_factor: window.scale_factor(),

            timeline_enabled: false,
            timeline_min: tmin,
            timeline_max: tmax,
            timeline_year: tdef,
            timeline_year_f: tdef as f32,
            timeline_playing: false,
            timeline_speed: 3.0,

            path_panel_open: opts.open_path_demo,
            path_start_id: None,
            path_end_id: None,
            active_path: None,
            path_highlight_ids: HashSet::new(),

            bridge_toast: None,

            search_open: opts.open_search,
            search_query: String::new(),
            search_selected: 0,
            search_monarchs_only: false,

            generator_open: opts.open_gen,
            gen_query: String::new(),
            gen_max_members: 24,
            gen_candidates: vec![],
            gen_selected_cand: None,
            gen_status: "Enter a dynasty or royal house to generate from Wikidata.".into(),
            gen_busy: false,
            gen_rx: None,

            discover_query: String::new(),
            discover_region: None,
            discover_items: vec![],
            discover_status: "Click Refresh or pick a region to browse famous lineages from Wikidata.".into(),
            discover_busy: false,
            discover_installing_id: None,
            discover_loaded_once: false,
            discover_rx: None,

            export_open: false,
            export_scale: 2.0,
            export_include_bg: true,
            export_include_cartouche: true,
            export_status: String::new(),

            active_input: if opts.open_search {
                ActiveInput::Search
            } else if opts.open_gen {
                ActiveInput::GenQuery
            } else if opts.open_discover {
                ActiveInput::DiscoverQuery
            } else {
                ActiveInput::None
            },

            last_tick: Instant::now(),
            layout,
        };

        if opts.open_path_demo {
            view.path_start_id = Some("bri_victoria".into());
            view.path_end_id = Some("rom_nicholas_ii".into());
            view.cross_bridges = true;
            view.run_pathfinder();
        }
        if opts.open_discover {
            view.start_discover_fetch();
        }
        view
    }

    fn active_dynasty(&self) -> &Dynasty {
        self.dataset
            .dynasty(&self.active_dynasty_id)
            .unwrap_or(&self.dataset.dynasties[0])
    }

    fn palette(&self) -> UiPalette {
        UiPalette::fluent(self.theme)
    }

    fn canvas_size(&self) -> (f32, f32) {
        let (_, _, w, h) = self.canvas_rect.get();
        (w.max(100.0), h.max(100.0))
    }

    fn canvas_origin(&self) -> (f32, f32) {
        let (ox, oy, _, _) = self.canvas_rect.get();
        (ox, oy)
    }

    fn visible_dynasty_ids(&self) -> Vec<String> {
        if self.scope == ViewScope::ConnectedWorld {
            self.dataset
                .dynasties
                .iter()
                .filter(|d| self.include_mythology || !d.is_mythological)
                .map(|d| d.id.clone())
                .collect()
        } else {
            vec![self.active_dynasty_id.clone()]
        }
    }

    fn clamp_camera(&mut self) {
        if !self.zoom.is_finite() {
            self.zoom = 0.65;
        }
        self.zoom = self.zoom.clamp(0.16, 2.5);
        let (vw, vh) = self.canvas_size();
        let margin = 180.0;
        let min_px = vw - self.layout.max_x * self.zoom - margin;
        let max_px = -self.layout.min_x * self.zoom + margin;
        let min_py = vh - self.layout.max_y * self.zoom - margin;
        let max_py = -self.layout.min_y * self.zoom + margin;
        if !self.pan_x.is_finite() {
            self.pan_x = vw * 0.5;
        }
        if !self.pan_y.is_finite() {
            self.pan_y = vh * 0.5;
        }
        self.pan_x = self.pan_x.clamp(min_px.min(max_px), min_px.max(max_px));
        self.pan_y = self.pan_y.clamp(min_py.min(max_py), min_py.max(max_py));
    }

    fn recompute_layout(&mut self, fit: bool) {
        let ids = self.visible_dynasty_ids();
        let mode = if self.scope == ViewScope::ConnectedWorld {
            LayoutMode::HierarchicalTree
        } else {
            self.layout_mode
        };
        self.layout = layout::compute_layout(
            &self.dataset,
            &ids,
            self.scope,
            mode,
            self.cross_bridges,
            self.monarchs_only,
            self.include_consorts,
        );
        let ds: Vec<&Dynasty> = ids.iter().filter_map(|id| self.dataset.dynasty(id)).collect();
        let (tmin, tmax, tdef) = timeline::get_range(&ds);
        self.timeline_min = tmin;
        self.timeline_max = tmax;
        if self.timeline_year < tmin || self.timeline_year > tmax {
            self.timeline_year = tdef;
            self.timeline_year_f = tdef as f32;
        }
        if fit {
            self.fit_view(false);
        } else {
            self.clamp_camera();
        }
    }

    fn fit_view(&mut self, animate: bool) {
        let (vw, vh) = self.canvas_size();
        let pad = 36.0_f32;
        let lw = self.layout.width().max(200.0);
        let lh = self.layout.height().max(200.0);
        let tz = ((vw - pad * 2.0) / lw)
            .min((vh - pad * 2.0) / lh)
            .clamp(0.16, 1.25);
        let cx = (self.layout.min_x + self.layout.max_x) * 0.5;
        let cy = (self.layout.min_y + self.layout.max_y) * 0.5;
        let tpx = vw * 0.5 - cx * tz;
        let tpy = vh * 0.5 - cy * tz;

        if animate {
            self.target_zoom = tz;
            self.target_pan_x = tpx;
            self.target_pan_y = tpy;
            self.animating_cam = true;
        } else {
            self.zoom = tz;
            self.pan_x = tpx;
            self.pan_y = tpy;
            self.target_zoom = tz;
            self.target_pan_x = tpx;
            self.target_pan_y = tpy;
            self.animating_cam = false;
        }
        self.vel_x = 0.0;
        self.vel_y = 0.0;
    }

    fn fly_to_person(&mut self, person_id: &str, zoom_override: Option<f32>) {
        if let Some(n) = self.layout.node(person_id) {
            let (vw, vh) = self.canvas_size();
            let tz = zoom_override.unwrap_or(self.zoom.max(0.86)).clamp(0.25, 1.8);
            self.target_zoom = tz;
            self.target_pan_x = vw * 0.5 - n.center_x() * tz;
            self.target_pan_y = vh * 0.5 - n.center_y() * tz;
            self.animating_cam = true;
            self.vel_x = 0.0;
            self.vel_y = 0.0;
        }
    }

    fn open_dynasty(&mut self, id: String) {
        self.page = ActivePage::Tree;
        self.active_dynasty_id = id.clone();
        self.scope = ViewScope::SingleDynasty;
        self.options_open = false;
        if let Some(d) = self.dataset.dynasty(&id) {
            self.selected_person_id = d
                .root_person_id
                .clone()
                .or_else(|| d.people.iter().find(|p| p.is_monarch).map(|p| p.id.clone()))
                .or_else(|| d.people.first().map(|p| p.id.clone()));
            let (_, _, tdef) = timeline::get_range(&[d]);
            self.timeline_year = tdef;
            self.timeline_year_f = tdef as f32;
        }
        self.needs_initial_fit = true;
        self.recompute_layout(true);
    }

    fn open_world(&mut self) {
        self.page = ActivePage::Tree;
        self.scope = ViewScope::ConnectedWorld;
        self.options_open = false;
        self.needs_initial_fit = true;
        self.recompute_layout(true);
    }

    fn select_person(&mut self, person_id: String, fly: bool) {
        self.page = ActivePage::Tree;
        if let Some((_, d)) = self.dataset.person_dynasty(&person_id) {
            let d_id = d.id.clone();
            if self.scope == ViewScope::SingleDynasty
                && !self.active_dynasty_id.eq_ignore_ascii_case(&d_id)
            {
                self.active_dynasty_id = d_id;
                self.recompute_layout(false);
            }
        }
        self.selected_person_id = Some(person_id.clone());
        self.right_drawer_open = true;
        if fly {
            self.fly_to_person(&person_id, None);
        }
    }

    fn zoom_at_center(&mut self, factor: f32) {
        let (vw, vh) = self.canvas_size();
        self.zoom_at_point(vw * 0.5, vh * 0.5, factor);
    }

    fn zoom_at_point(&mut self, sx: f32, sy: f32, factor: f32) {
        let old_z = self.zoom.max(0.16);
        let new_z = (old_z * factor).clamp(0.16, 2.5);
        let wx = (sx - self.pan_x) / old_z;
        let wy = (sy - self.pan_y) / old_z;
        self.zoom = new_z;
        self.pan_x = sx - wx * new_z;
        self.pan_y = sy - wy * new_z;
        self.clamp_camera();
        self.target_zoom = self.zoom;
        self.target_pan_x = self.pan_x;
        self.target_pan_y = self.pan_y;
        self.animating_cam = false;
    }

    fn run_pathfinder(&mut self) {
        let (Some(a), Some(b)) = (self.path_start_id.clone(), self.path_end_id.clone()) else {
            return;
        };
        let res = pathfinder::find_shortest_path(&self.dataset, &a, &b, self.cross_bridges);
        self.path_highlight_ids = res.person_ids.iter().map(|s| s.to_lowercase()).collect();
        if res.cross_house_hops > 0 && self.scope != ViewScope::ConnectedWorld {
            self.scope = ViewScope::ConnectedWorld;
            self.recompute_layout(true);
        }
        self.active_path = Some(res);
    }

    fn clear_path(&mut self) {
        self.active_path = None;
        self.path_highlight_ids.clear();
    }

    fn delete_custom_dynasty(&mut self, id: &str) {
        let _ = loader::delete_custom_dynasty(id);
        if let Ok(ds) = loader::load_embedded(true) {
            self.dataset = ds;
            if self.active_dynasty_id.eq_ignore_ascii_case(id) {
                self.active_dynasty_id = self
                    .dataset
                    .dynasty("mughal")
                    .or_else(|| self.dataset.dynasties.first())
                    .map(|d| d.id.clone())
                    .unwrap_or_default();
            }
            self.recompute_layout(true);
        }
    }

    fn start_gen_search(&mut self) {
        let q = self.gen_query.trim().to_string();
        if q.is_empty() || self.gen_busy {
            return;
        }
        self.gen_busy = true;
        self.gen_status = format!("Searching Wikidata for “{q}”...");
        let (tx, rx) = channel();
        self.gen_rx = Some(rx);
        let rt = self.tokio_rt.clone();
        std::thread::spawn(move || {
            let res = rt.block_on(generator::search_candidates(&q));
            let _ = tx.send(GenMsg::Candidates(res.map_err(|e| e.to_string())));
        });
    }

    fn start_gen_build(&mut self, chosen: Option<DynastyCandidate>) {
        let q = self.gen_query.trim().to_string();
        if (q.is_empty() && chosen.is_none()) || self.gen_busy {
            return;
        }
        self.gen_busy = true;
        self.gen_status = "Querying Wikidata lineage graph...".into();
        let max_m = self.gen_max_members;
        let (tx, rx) = channel();
        self.gen_rx = Some(rx);
        let rt = self.tokio_rt.clone();
        std::thread::spawn(move || {
            let res = rt.block_on(generator::generate_from_name(&q, chosen, None, max_m));
            let _ = tx.send(GenMsg::Generated(res));
        });
    }

    fn create_offline_starter(&mut self) {
        let name = if self.gen_query.trim().is_empty() {
            "House of Aurelia".to_string()
        } else {
            self.gen_query.trim().to_string()
        };
        let style = visual_profiles::detect_style(&name, "", DynastyGroup::Europe);
        let d = generator::create_starter_template(
            &name,
            "Custom Heritage",
            1450,
            1650,
            DynastyGroup::Europe,
            style,
        );
        self.install_generated_dynasty(d, "Created offline starter dynasty.");
    }

    fn install_generated_dynasty(&mut self, d: Dynasty, msg: &str) {
        let new_id = d.id.clone();
        match loader::save_custom_dynasty(&d) {
            Ok(_) => {
                if let Ok(ds) = loader::load_embedded(true) {
                    self.dataset = ds;
                    self.generator_open = false;
                    self.active_input = ActiveInput::None;
                    self.gen_status = msg.to_string();
                    self.open_dynasty(new_id);
                }
            }
            Err(e) => {
                self.gen_status = format!("Save failed: {e}");
            }
        }
    }

    fn start_discover_fetch(&mut self) {
        if self.discover_busy {
            return;
        }
        self.discover_busy = true;
        self.discover_loaded_once = true;
        let kw = self.discover_query.trim().to_string();
        let reg = self.discover_region.map(|s| s.to_string());
        self.discover_status = if !kw.is_empty() {
            format!("Querying Wikidata for “{kw}”...")
        } else if let Some(ref r) = reg {
            format!("Discovering {r} dynasties from Wikidata...")
        } else {
            "Discovering famous world dynasties from Wikidata...".into()
        };
        let (tx, rx) = channel();
        self.discover_rx = Some(rx);
        let rt = self.tokio_rt.clone();
        std::thread::spawn(move || {
            let res = rt.block_on(generator::discover_dynasties(reg.as_deref(), &kw, 24));
            let _ = tx.send(DiscoverMsg::Results(res.map_err(|e| e.to_string())));
        });
    }

    fn start_discover_install(&mut self, item: &DiscoveredDynasty) {
        if self.discover_busy || self.discover_installing_id.is_some() {
            return;
        }
        self.discover_busy = true;
        self.discover_installing_id = Some(item.wikidata_id.clone());
        self.discover_status = format!("Fetching family tree for {} from Wikidata...", item.label);
        let cand = DynastyCandidate {
            wikidata_id: item.wikidata_id.clone(),
            label: item.label.clone(),
            description: item.description.clone(),
        };
        let label = item.label.clone();
        let (tx, rx) = channel();
        self.discover_rx = Some(rx);
        let rt = self.tokio_rt.clone();
        std::thread::spawn(move || {
            let res = rt.block_on(generator::generate_from_name(&label, Some(cand), None, 28));
            let _ = tx.send(DiscoverMsg::Installed(res));
        });
    }

    fn find_installed_id(&self, label: &str) -> Option<String> {
        let low = label.trim().to_lowercase();
        let norm = low
            .replace("house of ", "")
            .replace(" dynasty", "")
            .replace(" empire", "")
            .trim()
            .to_string();
        self.dataset.dynasties.iter().find_map(|d| {
            let dl = d.name.to_lowercase();
            let ds = d.short_name.to_lowercase();
            if dl == low || ds == low || (!norm.is_empty() && (dl.contains(&norm) || ds == norm)) {
                Some(d.id.clone())
            } else {
                None
            }
        })
    }

    fn open_discover_page(&mut self) {
        self.page = ActivePage::Discover;
        self.options_open = false;
        self.active_input = ActiveInput::DiscoverQuery;
        if !self.discover_loaded_once {
            self.start_discover_fetch();
        }
    }

    fn poll_async(&mut self) {
        if let Some(rx) = self.discover_rx.as_ref() {
            if let Ok(msg) = rx.try_recv() {
                self.discover_rx = None;
                self.discover_busy = false;
                self.discover_installing_id = None;
                match msg {
                    DiscoverMsg::Results(Ok(list)) => {
                        self.discover_status = if list.is_empty() {
                            "No matching dynasties found on Wikidata. Try another keyword or region.".into()
                        } else {
                            format!("Found {} lineages from Wikidata.", list.len())
                        };
                        self.discover_items = list;
                    }
                    DiscoverMsg::Results(Err(e)) => {
                        self.discover_status = format!("Could not reach Wikidata ({e}). Check your internet connection.");
                    }
                    DiscoverMsg::Installed(res) => {
                        self.discover_status = res.status_message.clone();
                        if res.success {
                            if let Some(d) = res.dynasty {
                                self.install_generated_dynasty(d, &res.status_message);
                            }
                        }
                    }
                }
            }
        }
        if let Some(rx) = self.gen_rx.as_ref() {
            if let Ok(msg) = rx.try_recv() {
                self.gen_rx = None;
                self.gen_busy = false;
                match msg {
                    GenMsg::Candidates(Ok(list)) => {
                        self.gen_status = if list.is_empty() {
                            "No matching Wikidata entities found.".into()
                        } else {
                            format!("Found {} match(es). Select one or click Generate.", list.len())
                        };
                        self.gen_candidates = list;
                        self.gen_selected_cand = if self.gen_candidates.is_empty() {
                            None
                        } else {
                            Some(0)
                        };
                    }
                    GenMsg::Candidates(Err(e)) => {
                        self.gen_status = format!("Search failed: {e}");
                    }
                    GenMsg::Generated(res) => {
                        self.gen_status = res.status_message.clone();
                        if res.success {
                            if let Some(d) = res.dynasty {
                                self.install_generated_dynasty(d, &res.status_message);
                            }
                        }
                    }
                }
            }
        }
    }

    fn perform_export(&mut self, as_png: bool) {
        let title = if self.scope == ViewScope::ConnectedWorld {
            "World Lineage Atlas".to_string()
        } else {
            self.active_dynasty().name.clone()
        };
        let subtitle = if self.scope == ViewScope::ConnectedWorld {
            format!(
                "{} dynasties · {} figures",
                self.dataset.dynasties.len(),
                self.dataset.total_people_count()
            )
        } else {
            let d = self.active_dynasty();
            format!("{} · {}", d.region, d.span_display)
        };
        let slug = if self.scope == ViewScope::ConnectedWorld {
            "lineage-atlas-world".to_string()
        } else {
            format!("lineage-atlas-{}", self.active_dynasty_id)
        };
        let ext = if as_png { "png" } else { "svg" };
        let dlg = rfd::FileDialog::new()
            .set_file_name(format!("{slug}.{ext}"))
            .add_filter(if as_png { "PNG Image" } else { "SVG Vector" }, &[ext])
            .save_file();
        let Some(path) = dlg else {
            self.export_status = "Export cancelled.".into();
            return;
        };
        let hl = if self.path_highlight_ids.is_empty() {
            None
        } else {
            Some(&self.path_highlight_ids)
        };
        let svg = svg_export::export_svg(
            &self.dataset,
            &self.layout,
            &SvgExportOptions {
                title: &title,
                subtitle: &subtitle,
                theme: self.theme,
                include_bg: self.export_include_bg,
                include_cartouche: self.export_include_cartouche,
                highlight_ids: hl,
            },
        );
        let result = if as_png {
            svg_export::render_svg_to_png(&svg, self.export_scale)
                .and_then(|bytes| std::fs::write(&path, bytes).map_err(Into::into))
        } else {
            std::fs::write(&path, svg.as_bytes()).map_err(Into::into)
        };
        self.export_status = match result {
            Ok(_) => format!("Saved {}", path.display()),
            Err(e) => format!("Export failed: {e}"),
        };
    }

    /// Only place `window.request_animation_frame()` is ever called (safe inside `render()` in gpui 0.3.0).
    fn tick(&mut self, window: &mut Window) {
        let now = Instant::now();
        let dt = (now - self.last_tick).as_secs_f32().clamp(0.001, 0.05);
        self.last_tick = now;

        self.poll_async();

        // Adapt smoothly when moving across displays or changing Windows display scaling
        let cur_sf = window.scale_factor();
        if cur_sf.is_finite() && (cur_sf - self.last_scale_factor).abs() > 0.01 {
            self.last_scale_factor = cur_sf;
            if self.page == ActivePage::Tree {
                self.needs_initial_fit = true;
            }
        }

        if self.page == ActivePage::Tree && self.needs_initial_fit {
            let (_, _, w, h) = self.canvas_rect.get();
            if w > 120.0 && h > 120.0 {
                self.needs_initial_fit = false;
                if let Some(rz) = self.requested_initial_zoom.take() {
                    let cx = (self.layout.min_x + self.layout.max_x) * 0.5;
                    let cy = (self.layout.min_y + self.layout.max_y) * 0.5;
                    self.zoom = rz.clamp(0.16, 2.5);
                    self.pan_x = w * 0.5 - cx * self.zoom;
                    self.pan_y = h * 0.5 - cy * self.zoom;
                    self.clamp_camera();
                    self.target_zoom = self.zoom;
                    self.target_pan_x = self.pan_x;
                    self.target_pan_y = self.pan_y;
                } else {
                    self.fit_view(false);
                }
            } else {
                window.request_animation_frame();
                return;
            }
        }

        let mut keep_animating = self.gen_busy
            || self.discover_busy
            || self.animating_cam
            || self.timeline_playing
            || self.bridge_toast.is_some();

        if self.animating_cam {
            let k = 1.0 - (-11.0 * dt).exp();
            self.zoom += (self.target_zoom - self.zoom) * k;
            self.pan_x += (self.target_pan_x - self.pan_x) * k;
            self.pan_y += (self.target_pan_y - self.pan_y) * k;
            if (self.target_zoom - self.zoom).abs() < 0.001
                && (self.target_pan_x - self.pan_x).abs() < 0.4
                && (self.target_pan_y - self.pan_y).abs() < 0.4
            {
                self.zoom = self.target_zoom;
                self.pan_x = self.target_pan_x;
                self.pan_y = self.target_pan_y;
                self.animating_cam = false;
            }
            self.clamp_camera();
        } else if !self.dragging && (self.vel_x.abs() > 1.0 || self.vel_y.abs() > 1.0) {
            self.pan_x += self.vel_x * dt;
            self.pan_y += self.vel_y * dt;
            self.clamp_camera();
            let damp = (-9.0 * dt).exp();
            self.vel_x *= damp;
            self.vel_y *= damp;
            if self.vel_x.abs() < 2.0 {
                self.vel_x = 0.0;
            }
            if self.vel_y.abs() < 2.0 {
                self.vel_y = 0.0;
            }
            keep_animating = self.vel_x.abs() > 0.0 || self.vel_y.abs() > 0.0;
        }

        if self.timeline_playing && self.timeline_enabled {
            self.timeline_year_f += dt * 4.5 * self.timeline_speed;
            if self.timeline_year_f > self.timeline_max as f32 {
                self.timeline_year_f = self.timeline_min as f32;
            }
            self.timeline_year = self.timeline_year_f.round() as i32;
            keep_animating = true;
        }

        if let Some((_, _, ref mut ttl)) = self.bridge_toast {
            *ttl -= dt;
            if *ttl <= 0.0 {
                self.bridge_toast = None;
            }
        }

        if keep_animating {
            window.request_animation_frame();
        }
    }

    fn handle_key_down(&mut self, ev: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let key = ev.keystroke.key.as_str();
        let ctrl = ev.keystroke.modifiers.control;

        if ctrl && key.eq_ignore_ascii_case("k") {
            self.search_open = !self.search_open;
            self.generator_open = false;
            self.export_open = false;
            if self.search_open {
                self.search_query.clear();
                self.search_selected = 0;
                self.active_input = ActiveInput::Search;
            } else {
                self.active_input = ActiveInput::None;
            }
            cx.notify();
            return;
        }
        if ctrl && key.eq_ignore_ascii_case("n") {
            self.generator_open = true;
            self.search_open = false;
            self.export_open = false;
            self.active_input = ActiveInput::GenQuery;
            cx.notify();
            return;
        }
        if key == "escape" {
            if self.search_open || self.generator_open || self.export_open {
                self.search_open = false;
                self.generator_open = false;
                self.export_open = false;
                self.active_input = ActiveInput::None;
            } else if self.options_open {
                self.options_open = false;
            } else if self.path_panel_open {
                self.path_panel_open = false;
            } else if !self.path_highlight_ids.is_empty() {
                self.clear_path();
            }
            cx.notify();
            return;
        }

        if self.active_input != ActiveInput::None {
            match key {
                "backspace" => {
                    self.active_input_buf().pop();
                    if self.active_input == ActiveInput::Search {
                        self.search_selected = 0;
                    }
                    cx.notify();
                    return;
                }
                "enter" => {
                    match self.active_input {
                        ActiveInput::Search => {
                            let results = search::search(
                                &self.dataset,
                                &self.search_query,
                                self.include_mythology,
                                self.search_monarchs_only,
                                12,
                            );
                            if let Some(item) = results.get(self.search_selected) {
                                let pid = item.person_id.clone();
                                self.search_open = false;
                                self.active_input = ActiveInput::None;
                                self.select_person(pid, true);
                            }
                        }
                        ActiveInput::GenQuery => {
                            let cand = self
                                .gen_selected_cand
                                .and_then(|i| self.gen_candidates.get(i).cloned());
                            self.start_gen_build(cand);
                        }
                        ActiveInput::DiscoverQuery => {
                            self.start_discover_fetch();
                        }
                        ActiveInput::None => {}
                    }
                    cx.notify();
                    return;
                }
                "down" if self.search_open => {
                    self.search_selected = (self.search_selected + 1).min(11);
                    cx.notify();
                    return;
                }
                "up" if self.search_open => {
                    self.search_selected = self.search_selected.saturating_sub(1);
                    cx.notify();
                    return;
                }
                _ => {
                    if !ctrl && !ev.keystroke.modifiers.alt {
                        if let Some(kc) = ev.keystroke.key_char.as_deref() {
                            if !kc.is_empty() && kc.chars().all(|c| !c.is_control()) {
                                self.active_input_buf().push_str(kc);
                                if self.active_input == ActiveInput::Search {
                                    self.search_selected = 0;
                                }
                                cx.notify();
                                return;
                            }
                        } else if key == "space" {
                            self.active_input_buf().push(' ');
                            cx.notify();
                            return;
                        } else if key.chars().count() == 1 {
                            let ch = if ev.keystroke.modifiers.shift {
                                key.to_uppercase()
                            } else {
                                key.to_string()
                            };
                            self.active_input_buf().push_str(&ch);
                            if self.active_input == ActiveInput::Search {
                                self.search_selected = 0;
                            }
                            cx.notify();
                            return;
                        }
                    }
                }
            }
            return;
        }

        if self.page == ActivePage::Tree {
            match key {
                "f" | "F" => self.fit_view(true),
                "t" | "T" => {
                    self.timeline_enabled = !self.timeline_enabled;
                    if !self.timeline_enabled {
                        self.timeline_playing = false;
                    }
                }
                "space" => {
                    if self.timeline_enabled {
                        self.timeline_playing = !self.timeline_playing;
                    } else {
                        self.fit_view(true);
                    }
                }
                "=" | "+" => self.zoom_at_center(1.18),
                "-" | "_" => self.zoom_at_center(1.0 / 1.18),
                "left" => {
                    self.pan_x += 72.0;
                    self.clamp_camera();
                    self.target_pan_x = self.pan_x;
                }
                "right" => {
                    self.pan_x -= 72.0;
                    self.clamp_camera();
                    self.target_pan_x = self.pan_x;
                }
                "up" => {
                    self.pan_y += 72.0;
                    self.clamp_camera();
                    self.target_pan_y = self.pan_y;
                }
                "down" => {
                    self.pan_y -= 72.0;
                    self.clamp_camera();
                    self.target_pan_y = self.pan_y;
                }
                _ => {}
            }
            cx.notify();
        }
    }

    fn active_input_buf(&mut self) -> &mut String {
        match self.active_input {
            ActiveInput::Search => &mut self.search_query,
            ActiveInput::GenQuery => &mut self.gen_query,
            ActiveInput::DiscoverQuery => &mut self.discover_query,
            ActiveInput::None => &mut self.search_query,
        }
    }

    fn current_timeline_snapshot(&self) -> Option<TimelineSnapshot> {
        if !self.timeline_enabled {
            return None;
        }
        let ids = self.visible_dynasty_ids();
        let people = ids
            .iter()
            .filter_map(|id| self.dataset.dynasty(id))
            .flat_map(|d| d.people.iter());
        Some(timeline::evaluate(people, self.timeline_year))
    }

    fn icon(&self, glyph: &'static str, size_px: f32, color: Rgba) -> impl IntoElement {
        div()
            .font_family(FONT_ICON)
            .text_size(px(size_px))
            .text_color(color)
            .child(glyph)
    }

    /// Seamless Windows 11 Settings / LuaTools titlebar directly on Mica (no border, no opaque strip).
    fn render_titlebar(&self, pal: UiPalette, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .h(px(48.0))
            .w_full()
            .flex()
            .items_center()
            .pl(px(16.0))
            .pr(px(4.0))
            // Left brand region (draggable via native Win32 HTCAPTION)
            .child(
                div()
                    .id("tb-drag-left")
                    .h_full()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .pr(px(16.0))
                    .window_control_area(WindowControlArea::Drag)
                    .child(
                        div()
                            .w(px(22.0))
                            .h(px(22.0))
                            .rounded(px(6.0))
                            .bg(pal.accent_soft)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(self.icon(IC_TREE, 12.0, pal.accent)),
                    )
                    .child(
                        div()
                            .text_size(px(13.5))
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(pal.ink_primary)
                            .child("LineageAtlas"),
                    ),
            )
            // Left draggable spacer
            .child(
                div()
                    .id("tb-drag-spacer-l")
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            // Centered Windows 11 Settings pill search box (clickable, not drag area)
            .child(
                div()
                    .id("title-search")
                    .w(px(380.0))
                    .h(px(34.0))
                    .px(px(14.0))
                    .rounded(px(17.0))
                    .bg(pal.card_bg)
                    .border_1()
                    .border_color(pal.border)
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .cursor_pointer()
                    .hover(|s| s.bg(pal.card_hover).border_color(pal.border_strong))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.search_open = true;
                        this.generator_open = false;
                        this.export_open = false;
                        this.search_query.clear();
                        this.search_selected = 0;
                        this.active_input = ActiveInput::Search;
                        cx.notify();
                    }))
                    .child(self.icon(IC_SEARCH, 13.5, pal.ink_muted))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(13.0))
                            .text_color(pal.ink_muted)
                            .child("Find a person or dynasty"),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(pal.ink_muted)
                            .child("Ctrl+K"),
                    ),
            )
            // Right draggable spacer
            .child(
                div()
                    .id("tb-drag-spacer-r")
                    .flex_1()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            // Native Win32 window caption controls (supports Aero Snap Layouts on hover)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_end()
                    .child(self.win_ctrl("win-min", IC_CHROME_MIN, false, WindowControlArea::Min, pal, |_, w, _| {
                        w.minimize_window()
                    }))
                    .child(self.win_ctrl("win-max", IC_CHROME_MAX, false, WindowControlArea::Max, pal, |_, w, _| {
                        w.zoom_window()
                    }))
                    .child(self.win_ctrl("win-close", IC_CLOSE, true, WindowControlArea::Close, pal, |_, w, _| {
                        w.remove_window()
                    })),
            )
    }

    fn win_ctrl(
        &self,
        id: &'static str,
        glyph: &'static str,
        is_close: bool,
        area: WindowControlArea,
        pal: UiPalette,
        handler: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        div()
            .id(id)
            .w(px(46.0))
            .h(px(36.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(4.0))
            .text_color(pal.ink_secondary)
            .cursor_pointer()
            .window_control_area(area)
            .hover(|s| {
                if is_close {
                    s.bg(pal.danger_bg).text_color(gpui::rgb(0xFFFFFF))
                } else {
                    s.bg(pal.nav_hover).text_color(pal.ink_primary)
                }
            })
            .on_click(handler)
            .child(
                div()
                    .font_family(FONT_ICON)
                    .text_size(px(10.0))
                    .child(glyph),
            )
    }

    /// Seamless Windows 11 NavigationView sidebar sitting directly on DWM Mica (no right border wall).
    fn render_sidebar(&self, pal: UiPalette, cx: &mut Context<Self>) -> impl IntoElement {
        let home_active = self.page == ActivePage::Home;
        let world_active = self.page == ActivePage::Tree && self.scope == ViewScope::ConnectedWorld;
        let path_active = self.page == ActivePage::Tree && self.path_panel_open;

        let mut dynasty_items = Vec::new();
        for d in &self.dataset.dynasties {
            if !self.include_mythology && d.is_mythological {
                continue;
            }
            let is_active = self.page == ActivePage::Tree
                && self.scope == ViewScope::SingleDynasty
                && d.id.eq_ignore_ascii_case(&self.active_dynasty_id);
            let d_id = d.id.clone();
            let d_id_del = d.id.clone();
            let is_custom = d.is_custom;

            dynasty_items.push(
                div()
                    .id(ElementId::Name(SharedString::from(format!("nav-{}", d.id))))
                    .relative()
                    .h(px(36.0))
                    .px(px(12.0))
                    .mx(px(10.0))
                    .my(px(1.5))
                    .rounded(px(5.0))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .cursor_pointer()
                    .bg(if is_active {
                        pal.nav_selected
                    } else {
                        pal.transparent
                    })
                    .hover(|s| s.bg(pal.nav_hover))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_dynasty(d_id.clone());
                        cx.notify();
                    }))
                    .when(is_active, |el| {
                        el.child(
                            div()
                                .absolute()
                                .left(px(0.0))
                                .top(px(9.0))
                                .bottom(px(9.0))
                                .w(px(3.0))
                                .rounded(px(2.0))
                                .bg(pal.accent),
                        )
                    })
                    .child(
                        div()
                            .w(px(18.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(9.5))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(if is_active {
                                pal.accent
                            } else {
                                pal.ink_muted
                            })
                            .child(
                                d.short_name
                                    .chars()
                                    .take(2)
                                    .collect::<String>()
                                    .to_uppercase(),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(13.5))
                            .font_weight(if is_active {
                                gpui::FontWeight::MEDIUM
                            } else {
                                gpui::FontWeight::NORMAL
                            })
                            .text_color(if is_active {
                                pal.ink_primary
                            } else {
                                pal.ink_secondary
                            })
                            .truncate()
                            .child(d.short_name.clone()),
                    )
                    .when(is_custom, |el| {
                        el.child(
                            div()
                                .id(ElementId::Name(SharedString::from(format!("del-{}", d.id))))
                                .w(px(18.0))
                                .h(px(18.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(4.0))
                                .text_size(px(12.0))
                                .text_color(pal.ink_muted)
                                .hover(|s| s.bg(pal.danger_bg).text_color(gpui::rgb(0xFFFFFF)))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.delete_custom_dynasty(&d_id_del);
                                    cx.notify();
                                }))
                                .child("×"),
                        )
                    }),
            );
        }

        div()
            .w(px(250.0))
            .h_full()
            .flex()
            .flex_col()
            .py(px(6.0))
            // Primary navigation (Home, Discover, Connected World, Path Finder)
            .child(self.nav_row("nav-home", IC_HOME, "Home", home_active, pal, cx, |t, _, _, cx| {
                t.page = ActivePage::Home;
                t.options_open = false;
                t.active_input = ActiveInput::None;
                cx.notify();
            }))
            .child(self.nav_row("nav-discover", IC_DISCOVER, "Discover", self.page == ActivePage::Discover, pal, cx, |t, _, _, cx| {
                t.open_discover_page();
                cx.notify();
            }))
            .child(self.nav_row("nav-world", IC_GLOBE, "Connected World", world_active, pal, cx, |t, _, _, cx| {
                t.open_world();
                cx.notify();
            }))
            .child(self.nav_row("nav-path", IC_LINK, "Path Finder", path_active, pal, cx, |t, _, _, cx| {
                t.page = ActivePage::Tree;
                t.path_panel_open = !t.path_panel_open;
                if t.path_panel_open && t.path_start_id.is_none() {
                    t.path_start_id = t.selected_person_id.clone();
                }
                cx.notify();
            }))
            // Subtle separator
            .child(div().mx(px(18.0)).my(px(8.0)).h(px(1.0)).bg(pal.divider))
            .child(
                div()
                    .px(px(20.0))
                    .pb(px(4.0))
                    .text_size(px(11.0))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(pal.ink_muted)
                    .child("Dynasties"),
            )
            // Scrollable dynasty list
            .child(
                div()
                    .id("sidebar-dynasties-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .children(dynasty_items),
            )
            // Pinned bottom utilities (matches LuaTools' Restart Steam / Downloads / Settings)
            .child(div().mx(px(18.0)).my(px(8.0)).h(px(1.0)).bg(pal.divider))
            .child(self.nav_row("nav-add", IC_ADD, "Add Dynasty", false, pal, cx, |t, _, _, cx| {
                t.generator_open = true;
                t.search_open = false;
                t.export_open = false;
                t.active_input = ActiveInput::GenQuery;
                cx.notify();
            }))
            .child(self.nav_row("nav-export", IC_SAVE, "Export", false, pal, cx, |t, _, _, cx| {
                t.export_open = true;
                t.search_open = false;
                t.generator_open = false;
                t.export_status.clear();
                cx.notify();
            }))
            .child(self.nav_row(
                "nav-theme",
                IC_THEME,
                if pal.is_dark { "Light theme" } else { "Dark theme" },
                false,
                pal,
                cx,
                |t, _, _, cx| {
                    t.theme = if t.theme == ThemeVariant::DarkObsidian {
                        ThemeVariant::WarmParchment
                    } else {
                        ThemeVariant::DarkObsidian
                    };
                    cx.notify();
                },
            ))
            .child(
                div()
                    .px(px(22.0))
                    .pt(px(6.0))
                    .pb(px(4.0))
                    .text_size(px(10.5))
                    .text_color(pal.ink_muted)
                    .child(format!(
                        "{} houses · {} figures · {}%",
                        self.dataset.dynasties.len(),
                        self.dataset.total_people_count(),
                        (self.last_scale_factor * 100.0).round() as i32
                    )),
            )
    }

    fn nav_row(
        &self,
        id: &'static str,
        icon_glyph: &'static str,
        label: &'static str,
        active: bool,
        pal: UiPalette,
        cx: &mut Context<Self>,
        handler: impl Fn(&mut Self, &gpui::ClickEvent, &mut Window, &mut Context<Self>) + 'static,
    ) -> impl IntoElement {
        div()
            .id(id)
            .relative()
            .h(px(38.0))
            .px(px(12.0))
            .mx(px(10.0))
            .my(px(1.5))
            .rounded(px(5.0))
            .flex()
            .items_center()
            .gap(px(12.0))
            .cursor_pointer()
            .bg(if active {
                pal.nav_selected
            } else {
                pal.transparent
            })
            .hover(|s| s.bg(pal.nav_hover))
            .on_click(cx.listener(handler))
            .when(active, |el| {
                el.child(
                    div()
                        .absolute()
                        .left(px(0.0))
                        .top(px(10.0))
                        .bottom(px(10.0))
                        .w(px(3.0))
                        .rounded(px(2.0))
                        .bg(pal.accent),
                )
            })
            .child(self.icon(
                icon_glyph,
                16.0,
                if active { pal.accent } else { pal.ink_secondary },
            ))
            .child(
                div()
                    .text_size(px(14.0))
                    .font_weight(if active {
                        gpui::FontWeight::MEDIUM
                    } else {
                        gpui::FontWeight::NORMAL
                    })
                    .text_color(if active {
                        pal.ink_primary
                    } else {
                        pal.ink_secondary
                    })
                    .child(label),
            )
    }

    /// Home overview modeled directly after LuaTools & Windows 11 Settings Home.
    fn render_home_page(&self, pal: UiPalette, cx: &mut Context<Self>) -> impl IntoElement {
        let groups: &[(Option<DynastyGroup>, &str)] = &[
            (None, "All"),
            (Some(DynastyGroup::Europe), "Europe"),
            (Some(DynastyGroup::Asia), "Asia"),
            (Some(DynastyGroup::Ancient), "Ancient"),
            (Some(DynastyGroup::Power), "Power"),
            (Some(DynastyGroup::Mythology), "Myth"),
        ];

        let cards: Vec<_> = self
            .dataset
            .dynasties
            .iter()
            .filter(|d| self.include_mythology || !d.is_mythological)
            .filter(|d| self.region_filter.map(|g| d.group == g).unwrap_or(true))
            .map(|d| {
                let id = d.id.clone();
                div()
                    .id(ElementId::Name(SharedString::from(format!("hcard-{}", d.id))))
                    .w(px(227.0))
                    .p(px(14.0))
                    .rounded(px(8.0))
                    .bg(pal.card_bg)
                    .border_1()
                    .border_color(pal.border_subtle)
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .cursor_pointer()
                    .hover(|s| s.bg(pal.card_hover).border_color(pal.border))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_dynasty(id.clone());
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .w(px(30.0))
                                    .h(px(30.0))
                                    .rounded(px(6.0))
                                    .bg(pal.accent_soft)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(11.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(pal.accent)
                                    .child(
                                        d.short_name
                                            .chars()
                                            .take(2)
                                            .collect::<String>()
                                            .to_uppercase(),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(pal.ink_muted)
                                    .child(format!("{} figures", d.people.len())),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(13.5))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(pal.ink_primary)
                            .truncate()
                            .child(d.name.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(11.2))
                            .text_color(pal.ink_muted)
                            .truncate()
                            .child(format!("{} · {}", d.region, d.span_display)),
                    )
            })
            .collect();

        div()
            .id("home-scroll")
            .size_full()
            .overflow_y_scroll()
            .px(px(28.0))
            .py(px(22.0))
            .child(
                div()
                    .w_full()
                    .max_w(px(940.0))
                    .flex()
                    .flex_col()
                    .gap(px(20.0))
                    // Big clean LuaTools-style heading
                    .child(
                        div()
                            .font_family(FONT_DISPLAY)
                            .text_size(px(28.0))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(pal.ink_primary)
                            .child("Welcome to LineageAtlas"),
                    )
                    // 2 Stat Cards (identical rhythm to LuaTools "1 Luas on board" & "Plugin Status")
                    .child(
                        div()
                            .flex()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .flex_1()
                                    .p(px(20.0))
                                    .rounded(px(8.0))
                                    .bg(pal.card_bg)
                                    .border_1()
                                    .border_color(pal.border_subtle)
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.0))
                                    .child(
                                        div()
                                            .font_family(FONT_DISPLAY)
                                            .text_size(px(26.0))
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .text_color(pal.accent)
                                            .child(format!("{}", self.dataset.dynasties.len())),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.5))
                                            .text_color(pal.ink_secondary)
                                            .child("Dynasties & pantheons loaded"),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .p(px(20.0))
                                    .rounded(px(8.0))
                                    .bg(pal.card_bg)
                                    .border_1()
                                    .border_color(pal.border_subtle)
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.0))
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .text_color(pal.ink_muted)
                                            .child("Atlas Status"),
                                    )
                                    .child(
                                        div()
                                            .font_family(FONT_DISPLAY)
                                            .text_size(px(18.0))
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .text_color(pal.status_green)
                                            .child(format!(
                                                "{} figures · {} bridges",
                                                self.dataset.total_people_count(),
                                                self.dataset.bridges.len()
                                            )),
                                    ),
                            ),
                    )
                    // Grouped Action Stack (exact match to Windows 11 Settings "Recommended settings" & LuaTools info stack)
                    .child(
                        div()
                            .rounded(px(8.0))
                            .bg(pal.card_bg)
                            .border_1()
                            .border_color(pal.border_subtle)
                            .flex()
                            .flex_col()
                            .child(self.settings_action_row(
                                "home-open-mughal",
                                IC_TREE,
                                "Continue with Mughal Empire",
                                "South Asia · 1526 – 1857 · Interactive hierarchy & timeline",
                                pal,
                                cx,
                                |t, _, _, cx| {
                                    t.open_dynasty("mughal".into());
                                    cx.notify();
                                },
                            ))
                            .child(div().mx(px(16.0)).h(px(1.0)).bg(pal.divider))
                            .child(self.settings_action_row(
                                "home-open-world",
                                IC_GLOBE,
                                "Connected World Atlas",
                                "View all dynasties together linked by cross-house bridges",
                                pal,
                                cx,
                                |t, _, _, cx| {
                                    t.open_world();
                                    cx.notify();
                                },
                            ))
                            .child(div().mx(px(16.0)).h(px(1.0)).bg(pal.divider))
                            .child(self.settings_action_row(
                                "home-open-path",
                                IC_LINK,
                                "Relationship Path Finder",
                                "Find the shortest kinship path between any two figures",
                                pal,
                                cx,
                                |t, _, _, cx| {
                                    t.open_world();
                                    t.path_panel_open = true;
                                    t.path_start_id = Some("bri_victoria".into());
                                    t.path_end_id = Some("rom_nicholas_ii".into());
                                    t.run_pathfinder();
                                    cx.notify();
                                },
                            ))
                            .child(div().mx(px(16.0)).h(px(1.0)).bg(pal.divider))
                            .child(self.settings_action_row(
                                "home-open-discover",
                                IC_DISCOVER,
                                "Discover Lineages Online",
                                "Browse famous dynasties and royal houses live from Wikidata",
                                pal,
                                cx,
                                |t, _, _, cx| {
                                    t.open_discover_page();
                                    cx.notify();
                                },
                            ))
                            .child(div().mx(px(16.0)).h(px(1.0)).bg(pal.divider))
                            .child(self.settings_action_row(
                                "home-open-gen",
                                IC_ADD,
                                "Add a New Dynasty",
                                "Generate a family tree from Wikidata or create an offline template",
                                pal,
                                cx,
                                |t, _, _, cx| {
                                    t.generator_open = true;
                                    t.active_input = ActiveInput::GenQuery;
                                    cx.notify();
                                },
                            )),
                    )
                    // Explore Dynasties grid (matches LuaTools "Recently added" section)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .font_family(FONT_DISPLAY)
                                            .text_size(px(15.5))
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .text_color(pal.ink_primary)
                                            .child("Explore dynasties"),
                                    )
                                    .child(div().flex().gap(px(4.0)).children(groups.iter().map(
                                        |&(grp, lbl)| {
                                            let sel = self.region_filter == grp;
                                            div()
                                                .id(ElementId::Name(SharedString::from(format!(
                                                    "hgrp-{lbl}"
                                                ))))
                                                .px(px(10.0))
                                                .py(px(3.5))
                                                .rounded(px(99.0))
                                                .text_size(px(11.0))
                                                .cursor_pointer()
                                                .bg(if sel {
                                                    pal.accent
                                                } else {
                                                    pal.card_bg
                                                })
                                                .border_1()
                                                .border_color(if sel {
                                                    pal.accent
                                                } else {
                                                    pal.border_subtle
                                                })
                                                .text_color(if sel {
                                                    pal.on_accent
                                                } else {
                                                    pal.ink_secondary
                                                })
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.region_filter = grp;
                                                    cx.notify();
                                                }))
                                                .child(lbl)
                                        },
                                    ))),
                            )
                            .child(div().flex().flex_wrap().gap(px(10.0)).children(cards)),
                    ),
            )
    }

    /// Live internet-powered Discover page querying Wikidata for dynasties & royal houses.
    fn render_discover_page(&self, pal: UiPalette, cx: &mut Context<Self>) -> impl IntoElement {
        let regions: &[(Option<&'static str>, &'static str)] = &[
            (None, "All"),
            (Some("Europe"), "Europe"),
            (Some("Asia"), "Asia"),
            (Some("Middle East"), "Middle East"),
            (Some("Ancient"), "Ancient"),
            (Some("Africa"), "Africa"),
            (Some("Americas"), "Americas"),
        ];

        let cards: Vec<_> = self
            .discover_items
            .iter()
            .enumerate()
            .map(|(idx, item)| {
                let installed_id = self.find_installed_id(&item.label);
                let is_installing = self.discover_installing_id.as_deref() == Some(item.wikidata_id.as_str());
                let item_clone = item.clone();
                let open_id = installed_id.clone();
                let init_letters = item
                    .label
                    .replace("House of ", "")
                    .chars()
                    .take(2)
                    .collect::<String>()
                    .to_uppercase();

                div()
                    .id(ElementId::Name(SharedString::from(format!("disc-card-{idx}"))))
                    .w(px(227.0))
                    .p(px(14.0))
                    .rounded(px(8.0))
                    .bg(pal.card_bg)
                    .border_1()
                    .border_color(if installed_id.is_some() {
                        pal.border
                    } else {
                        pal.border_subtle
                    })
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .w(px(30.0))
                                    .h(px(30.0))
                                    .rounded(px(6.0))
                                    .bg(if installed_id.is_some() {
                                        pal.accent_soft
                                    } else {
                                        pal.nav_hover
                                    })
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(11.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(if installed_id.is_some() {
                                        pal.accent
                                    } else {
                                        pal.ink_secondary
                                    })
                                    .child(init_letters),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(if installed_id.is_some() {
                                        pal.status_green
                                    } else {
                                        pal.ink_muted
                                    })
                                    .child(if installed_id.is_some() {
                                        "Installed".to_string()
                                    } else if item.sitelinks > 0 {
                                        format!("{} wikis", item.sitelinks)
                                    } else {
                                        item.wikidata_id.clone()
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(3.0))
                            .child(
                                div()
                                    .text_size(px(13.5))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(pal.ink_primary)
                                    .truncate()
                                    .child(item.label.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(11.2))
                                    .line_height(px(15.5))
                                    .text_color(pal.ink_muted)
                                    .child(if item.description.is_empty() {
                                        "Historical dynasty or noble house".to_string()
                                    } else {
                                        let d = &item.description;
                                        if d.chars().count() > 64 {
                                            format!("{}…", d.chars().take(63).collect::<String>())
                                        } else {
                                            d.clone()
                                        }
                                    }),
                            ),
                    )
                    .child(if let Some(oid) = open_id {
                        div()
                            .id(ElementId::Name(SharedString::from(format!("disc-open-{idx}"))))
                            .h(px(30.0))
                            .rounded(px(5.0))
                            .bg(pal.nav_hover)
                            .border_1()
                            .border_color(pal.border)
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(6.0))
                            .cursor_pointer()
                            .hover(|s| s.bg(pal.nav_selected))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.open_dynasty(oid.clone());
                                cx.notify();
                            }))
                            .child(self.icon(IC_CHECK, 11.0, pal.status_green))
                            .child(
                                div()
                                    .text_size(px(11.8))
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(pal.ink_primary)
                                    .child("Open tree"),
                            )
                            .into_any_element()
                    } else {
                        div()
                            .id(ElementId::Name(SharedString::from(format!("disc-inst-{idx}"))))
                            .h(px(30.0))
                            .rounded(px(5.0))
                            .bg(pal.accent)
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(6.0))
                            .cursor_pointer()
                            .hover(|s| s.opacity(0.92))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.start_discover_install(&item_clone);
                                cx.notify();
                            }))
                            .child(self.icon(IC_DOWNLOAD, 11.0, pal.on_accent))
                            .child(
                                div()
                                    .text_size(px(11.8))
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(pal.on_accent)
                                    .child(if is_installing {
                                        "Installing..."
                                    } else {
                                        "Install tree"
                                    }),
                            )
                            .into_any_element()
                    })
            })
            .collect();

        div()
            .id("discover-scroll")
            .size_full()
            .overflow_y_scroll()
            .px(px(28.0))
            .py(px(22.0))
            .child(
                div()
                    .w_full()
                    .max_w(px(940.0))
                    .flex()
                    .flex_col()
                    .gap(px(16.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(3.0))
                            .child(
                                div()
                                    .font_family(FONT_DISPLAY)
                                    .text_size(px(28.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(pal.ink_primary)
                                    .child("Discover lineages"),
                            )
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .text_color(pal.ink_secondary)
                                    .child("Browse famous dynasties live from Wikidata or search any house to install its interactive tree."),
                            ),
                    )
                    // Search row
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .id("disc-input")
                                    .flex_1()
                                    .h(px(36.0))
                                    .px(px(14.0))
                                    .rounded(px(6.0))
                                    .bg(pal.card_bg)
                                    .border_1()
                                    .border_color(if self.active_input == ActiveInput::DiscoverQuery {
                                        pal.accent
                                    } else {
                                        pal.border_strong
                                    })
                                    .flex()
                                    .items_center()
                                    .gap(px(10.0))
                                    .cursor_text()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.active_input = ActiveInput::DiscoverQuery;
                                        cx.notify();
                                    }))
                                    .child(self.icon(IC_SEARCH, 13.0, pal.ink_muted))
                                    .child(
                                        div()
                                            .flex_1()
                                            .text_size(px(13.0))
                                            .text_color(if self.discover_query.is_empty() {
                                                pal.ink_muted
                                            } else {
                                                pal.ink_primary
                                            })
                                            .child(if self.discover_query.is_empty() {
                                                "Search e.g. Plantagenet, Safavid, Chola, Egypt, Japan...".to_string()
                                            } else if self.active_input == ActiveInput::DiscoverQuery {
                                                format!("{}|", self.discover_query)
                                            } else {
                                                self.discover_query.clone()
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .id("disc-search-btn")
                                    .h(px(36.0))
                                    .px(px(16.0))
                                    .rounded(px(6.0))
                                    .bg(pal.accent)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .hover(|s| s.opacity(0.92))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.start_discover_fetch();
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .text_size(px(12.5))
                                            .font_weight(gpui::FontWeight::MEDIUM)
                                            .text_color(pal.on_accent)
                                            .child("Search"),
                                    ),
                            )
                            .child(
                                div()
                                    .id("disc-refresh-btn")
                                    .h(px(36.0))
                                    .px(px(12.0))
                                    .rounded(px(6.0))
                                    .bg(pal.card_bg)
                                    .border_1()
                                    .border_color(pal.border)
                                    .flex()
                                    .items_center()
                                    .gap(px(6.0))
                                    .cursor_pointer()
                                    .hover(|s| s.bg(pal.card_hover))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.discover_query.clear();
                                        this.start_discover_fetch();
                                        cx.notify();
                                    }))
                                    .child(self.icon(IC_REFRESH, 12.0, pal.ink_secondary))
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .text_color(pal.ink_primary)
                                            .child("Refresh"),
                                    ),
                            ),
                    )
                    // Region pills
                    .child(div().flex().flex_wrap().gap(px(6.0)).children(regions.iter().map(
                        |&(reg, lbl)| {
                            let sel = self.discover_region == reg && self.discover_query.trim().is_empty();
                            div()
                                .id(ElementId::Name(SharedString::from(format!("dreg-{lbl}"))))
                                .px(px(12.0))
                                .py(px(5.0))
                                .rounded(px(99.0))
                                .text_size(px(11.8))
                                .cursor_pointer()
                                .bg(if sel { pal.accent } else { pal.card_bg })
                                .border_1()
                                .border_color(if sel { pal.accent } else { pal.border_subtle })
                                .text_color(if sel {
                                    pal.on_accent
                                } else {
                                    pal.ink_secondary
                                })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.discover_region = reg;
                                    this.discover_query.clear();
                                    this.start_discover_fetch();
                                    cx.notify();
                                }))
                                .child(lbl)
                        },
                    )))
                    // Status banner
                    .child(
                        div()
                            .px(px(14.0))
                            .py(px(10.0))
                            .rounded(px(6.0))
                            .bg(pal.card_bg)
                            .border_1()
                            .border_color(pal.border_subtle)
                            .text_size(px(12.0))
                            .text_color(if self.discover_busy {
                                pal.accent
                            } else {
                                pal.ink_secondary
                            })
                            .child(self.discover_status.clone()),
                    )
                    // Results grid
                    .child(div().flex().flex_wrap().gap(px(10.0)).children(cards)),
            )
    }

    fn settings_action_row(
        &self,
        id: &'static str,
        icon_glyph: &'static str,
        title: &'static str,
        subtitle: &'static str,
        pal: UiPalette,
        cx: &mut Context<Self>,
        handler: impl Fn(&mut Self, &gpui::ClickEvent, &mut Window, &mut Context<Self>) + 'static,
    ) -> impl IntoElement {
        div()
            .id(id)
            .px(px(18.0))
            .py(px(14.0))
            .flex()
            .items_center()
            .gap(px(14.0))
            .cursor_pointer()
            .hover(|s| s.bg(pal.nav_hover))
            .on_click(cx.listener(handler))
            .child(self.icon(icon_glyph, 16.0, pal.accent))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(1.5))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(pal.ink_primary)
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(pal.ink_muted)
                            .child(subtitle),
                    ),
            )
            .child(self.icon(IC_CHEVRON_R, 11.0, pal.ink_muted))
    }

    /// Airy Tree Page inside the rounded frosted Mica sheet.
    fn render_tree_page(
        &self,
        pal: UiPalette,
        snap: Option<&TimelineSnapshot>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let is_world = self.scope == ViewScope::ConnectedWorld;
        let (title, meta) = if is_world {
            (
                "Connected World".to_string(),
                format!(
                    "{} houses · {} figures · {} bridges",
                    self.dataset.dynasties.len(),
                    self.dataset.total_people_count(),
                    self.dataset.bridges.len()
                ),
            )
        } else {
            let d = self.active_dynasty();
            (
                d.name.clone(),
                format!("{} · {} · {} figures", d.region, d.span_display, d.people.len()),
            )
        };
        let is_chrono = self.layout_mode == LayoutMode::ChronologicalAxis;

        div()
            .size_full()
            .flex()
            .flex_col()
            // Clean Settings-style page header (NO heavy border line)
            .child(
                div()
                    .px(px(22.0))
                    .pt(px(14.0))
                    .pb(px(10.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w_0()
                            .child(
                                div()
                                    .font_family(FONT_DISPLAY)
                                    .text_size(px(24.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(pal.ink_primary)
                                    .child(title),
                            )
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(pal.ink_muted)
                                    .truncate()
                                    .child(meta),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .when(!is_world, |el| {
                                el.child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .p(px(2.0))
                                        .rounded(px(6.0))
                                        .bg(pal.card_bg)
                                        .border_1()
                                        .border_color(pal.border_subtle)
                                        .child(self.seg_btn(
                                            "mode-tree",
                                            "Tree",
                                            !is_chrono,
                                            pal,
                                            cx,
                                            |t, _, _, cx| {
                                                t.layout_mode = LayoutMode::HierarchicalTree;
                                                t.recompute_layout(true);
                                                cx.notify();
                                            },
                                        ))
                                        .child(self.seg_btn(
                                            "mode-chrono",
                                            "Timeline Y",
                                            is_chrono,
                                            pal,
                                            cx,
                                            |t, _, _, cx| {
                                                t.layout_mode = LayoutMode::ChronologicalAxis;
                                                t.recompute_layout(true);
                                                cx.notify();
                                            },
                                        )),
                                )
                            })
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .rounded(px(6.0))
                                    .bg(pal.card_bg)
                                    .border_1()
                                    .border_color(pal.border_subtle)
                                    .child(
                                        div()
                                            .id("zoom-out")
                                            .px(px(9.0))
                                            .py(px(4.5))
                                            .text_size(px(12.0))
                                            .text_color(pal.ink_secondary)
                                            .cursor_pointer()
                                            .hover(|s| s.text_color(pal.ink_primary))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.zoom_at_center(1.0 / 1.18);
                                                cx.notify();
                                            }))
                                            .child("−"),
                                    )
                                    .child(
                                        div()
                                            .w(px(44.0))
                                            .flex()
                                            .justify_center()
                                            .text_size(px(11.0))
                                            .text_color(pal.ink_primary)
                                            .child(format!("{}%", (self.zoom * 100.0).round() as i32)),
                                    )
                                    .child(
                                        div()
                                            .id("zoom-in")
                                            .px(px(9.0))
                                            .py(px(4.5))
                                            .text_size(px(12.0))
                                            .text_color(pal.ink_secondary)
                                            .cursor_pointer()
                                            .hover(|s| s.text_color(pal.ink_primary))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.zoom_at_center(1.18);
                                                cx.notify();
                                            }))
                                            .child("+"),
                                    ),
                            )
                            .child(self.icon_btn(
                                "btn-fit",
                                IC_FIT,
                                "Fit",
                                false,
                                pal,
                                cx,
                                |t, _, _, cx| {
                                    t.fit_view(true);
                                    cx.notify();
                                },
                            ))
                            .child(self.icon_btn(
                                "btn-opts",
                                IC_SETTINGS,
                                "Options",
                                self.options_open,
                                pal,
                                cx,
                                |t, _, _, cx| {
                                    t.options_open = !t.options_open;
                                    cx.notify();
                                },
                            ))
                            .child(self.icon_btn(
                                "btn-details",
                                IC_INFO,
                                "Details",
                                self.right_drawer_open,
                                pal,
                                cx,
                                |t, _, _, cx| {
                                    t.right_drawer_open = !t.right_drawer_open;
                                    cx.notify();
                                },
                            )),
                    ),
            )
            // Main interactive canvas + floating Details card
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .px(px(14.0))
                    .pb(px(14.0))
                    .flex()
                    .gap(px(12.0))
                    .child(self.render_canvas_area(pal, snap, cx))
                    .when(self.right_drawer_open, |el| {
                        el.child(self.render_dossier_card(pal, cx))
                    }),
            )
    }

    fn seg_btn(
        &self,
        id: &'static str,
        label: &'static str,
        active: bool,
        pal: UiPalette,
        cx: &mut Context<Self>,
        handler: impl Fn(&mut Self, &gpui::ClickEvent, &mut Window, &mut Context<Self>) + 'static,
    ) -> impl IntoElement {
        div()
            .id(id)
            .px(px(10.0))
            .py(px(3.5))
            .rounded(px(4.5))
            .text_size(px(11.5))
            .cursor_pointer()
            .bg(if active {
                pal.card_hover
            } else {
                pal.transparent
            })
            .text_color(if active {
                pal.ink_primary
            } else {
                pal.ink_secondary
            })
            .font_weight(if active {
                gpui::FontWeight::MEDIUM
            } else {
                gpui::FontWeight::NORMAL
            })
            .on_click(cx.listener(handler))
            .child(label)
    }

    fn icon_btn(
        &self,
        id: &'static str,
        glyph: &'static str,
        label: &'static str,
        active: bool,
        pal: UiPalette,
        cx: &mut Context<Self>,
        handler: impl Fn(&mut Self, &gpui::ClickEvent, &mut Window, &mut Context<Self>) + 'static,
    ) -> impl IntoElement {
        div()
            .id(id)
            .h(px(30.0))
            .px(px(10.0))
            .rounded(px(6.0))
            .flex()
            .items_center()
            .gap(px(6.0))
            .cursor_pointer()
            .bg(if active {
                pal.accent_soft
            } else {
                pal.card_bg
            })
            .border_1()
            .border_color(if active {
                pal.accent
            } else {
                pal.border_subtle
            })
            .text_size(px(11.5))
            .text_color(if active {
                pal.accent
            } else {
                pal.ink_primary
            })
            .hover(|s| s.bg(pal.card_hover))
            .on_click(cx.listener(handler))
            .child(self.icon(glyph, 12.0, if active { pal.accent } else { pal.ink_secondary }))
            .child(label)
    }

    fn render_canvas_area(
        &self,
        pal: UiPalette,
        snap: Option<&TimelineSnapshot>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let zoom = self.zoom;
        let pan_x = self.pan_x;
        let pan_y = self.pan_y;
        let layout_clone = self.layout.clone();
        let selected_id = self.selected_person_id.as_ref().map(|s| s.to_lowercase());
        let hl_ids = self.path_highlight_ids.clone();
        let canvas_hl_ids = hl_ids.clone();
        let hovered_bridge = self.hovered_bridge_idx;
        let is_world = self.scope == ViewScope::ConnectedWorld;
        let rect_cell = self.canvas_rect.clone();

        let bg_canvas = canvas(
            move |bounds, _window, _cx| {
                rect_cell.set((
                    bounds.origin.x.into(),
                    bounds.origin.y.into(),
                    bounds.size.width.into(),
                    bounds.size.height.into(),
                ));
                bounds
            },
            move |bounds, _pre, w, _cx| {
                let ox: f32 = bounds.origin.x.into();
                let oy: f32 = bounds.origin.y.into();
                let bw: f32 = bounds.size.width.into();
                let bh: f32 = bounds.size.height.into();
                let vp = (ox, oy, bw, bh);

                let to_s = |wx: f32, wy: f32| -> (f32, f32) {
                    (ox + wx * zoom + pan_x, oy + wy * zoom + pan_y)
                };

                // Subtle translucent cluster containers in Connected World view
                if is_world {
                    for c in &layout_clone.clusters {
                        let (sx, sy) = to_s(c.x, c.y);
                        let sw = c.width * zoom;
                        let sh = c.height * zoom;
                        if sx + sw < ox - 16.0
                            || sx > ox + bw + 16.0
                            || sy + sh < oy - 16.0
                            || sy > oy + bh + 16.0
                        {
                            continue;
                        }
                        let lo_x = sx.max(ox - 12.0);
                        let lo_y = sy.max(oy - 12.0);
                        let hi_x = (sx + sw).min(ox + bw + 12.0);
                        let hi_y = (sy + sh).min(oy + bh + 12.0);
                        if hi_x > lo_x && hi_y > lo_y {
                            w.paint_quad(gpui::quad(
                                Bounds {
                                    origin: point(px(lo_x), px(lo_y)),
                                    size: size(px(hi_x - lo_x), px(hi_y - lo_y)),
                                },
                                px(8.0),
                                pal.card_bg,
                                px(1.0),
                                pal.border_subtle,
                                gpui::BorderStyle::Solid,
                            ));
                        }
                    }
                }

                // Chronological era lines
                for band in &layout_clone.era_bands {
                    let (_, sy) = to_s(0.0, band.y);
                    paint_hline(w, ox + 12.0, ox + bw - 12.0, sy, 1.0, pal.divider, vp, false);
                }

                // Parent-child orthogonal connectors
                for e in &layout_clone.parent_child_edges {
                    let on_path = canvas_hl_ids.contains(&e.child_id.to_lowercase())
                        && (canvas_hl_ids.contains(&e.parent_id.to_lowercase())
                            || e.couple_a_id
                                .as_ref()
                                .map(|a| canvas_hl_ids.contains(&a.to_lowercase()))
                                .unwrap_or(false)
                            || e.couple_b_id
                                .as_ref()
                                .map(|b| canvas_hl_ids.contains(&b.to_lowercase()))
                                .unwrap_or(false));
                    let s = to_s(e.start.0, e.start.1);
                    let en = to_s(e.end.0, e.end.1);
                    let mid_y = s.1 + (en.1 - s.1) * 0.5;
                    let col = if on_path { pal.accent } else { pal.edge_line };
                    let width = if on_path { 2.4 } else { (1.35 * zoom).clamp(1.0, 2.0) };
                    let dashed = !on_path && e.kind != EdgeKind::Biological;
                    paint_ortho_edge(w, s, en, mid_y, width, col, vp, dashed);
                }

                // Marriage links
                for m in &layout_clone.marriage_edges {
                    let on_path = canvas_hl_ids.contains(&m.partner_a_id.to_lowercase())
                        && canvas_hl_ids.contains(&m.partner_b_id.to_lowercase());
                    let s = to_s(m.x1, m.y1);
                    let en = to_s(m.x2, m.y2);
                    let col = if on_path {
                        pal.accent
                    } else {
                        pal.marriage_line
                    };
                    let width = if on_path { 2.4 } else { (1.35 * zoom).clamp(1.0, 2.0) };
                    if m.is_arc {
                        let drop_y = s.1.max(en.1) + (m.arc_offset_y * zoom).clamp(8.0, 48.0);
                        paint_ortho_edge(w, s, en, drop_y, width, col, vp, true);
                    } else {
                        paint_hline(w, s.0, en.0, s.1, width, col, vp, !m.is_primary);
                        if zoom >= 0.48 {
                            paint_dot(w, (s.0 + en.0) * 0.5, s.1, 2.4, col, vp);
                        }
                    }
                }

                // Cross-house bridges
                for (i, b) in layout_clone.bridge_arcs.iter().enumerate() {
                    let on_path = canvas_hl_ids.contains(&b.bridge.from_person_id.to_lowercase())
                        && canvas_hl_ids.contains(&b.bridge.to_person_id.to_lowercase());
                    let s = to_s(b.start.0, b.start.1);
                    let en = to_s(b.end.0, b.end.1);
                    let mid_y = s.1 + (en.1 - s.1) * 0.5;
                    let col = if on_path || hovered_bridge == Some(i) {
                        pal.accent
                    } else {
                        pal.bridge_line
                    };
                    paint_ortho_edge(w, s, en, mid_y, if on_path { 2.6 } else { 1.6 }, col, vp, !on_path);
                }
            },
        )
        .size_full()
        .absolute()
        .inset_0();

        let (vw, vh) = self.canvas_size();
        let to_local = |wx: f32, wy: f32| -> (f32, f32) { (wx * zoom + pan_x, wy * zoom + pan_y) };
        let mut overlays: Vec<gpui::AnyElement> = Vec::new();

        if is_world {
            for c in &self.layout.clusters {
                let Some(d) = self.dataset.dynasty(&c.dynasty_id) else {
                    continue;
                };
                let (lx, ly) = to_local(c.x, c.y);
                let sw = c.width * zoom;
                if lx + sw < 0.0 || lx > vw || ly > vh + 40.0 || ly < -40.0 {
                    continue;
                }
                let d_id = d.id.clone();
                overlays.push(
                    div()
                        .id(ElementId::Name(SharedString::from(format!("hdr-{}", d.id))))
                        .absolute()
                        .left(px(lx + 2.0))
                        .top(px(ly - 20.0))
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.open_dynasty(d_id.clone());
                            cx.notify();
                        }))
                        .child(
                            div()
                                .text_size(px(11.0))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(pal.ink_primary)
                                .child(d.short_name.clone()),
                        )
                        .when(zoom >= 0.24, |el| {
                            el.child(
                                div()
                                    .text_size(px(9.2))
                                    .text_color(pal.ink_muted)
                                    .child(d.span_display.clone()),
                            )
                        })
                        .into_any_element(),
                );
            }
        }

        for band in &self.layout.era_bands {
            let (_, ly) = to_local(0.0, band.y);
            if ly < -20.0 || ly > vh + 10.0 {
                continue;
            }
            overlays.push(
                div()
                    .absolute()
                    .left(px(10.0))
                    .top(px(ly - 17.0))
                    .px(px(6.0))
                    .py(px(1.5))
                    .rounded(px(4.0))
                    .bg(pal.floating_bg)
                    .border_1()
                    .border_color(pal.border_subtle)
                    .text_size(px(9.5))
                    .text_color(pal.ink_muted)
                    .child(band.label.clone())
                    .into_any_element(),
            );
        }

        for n in &self.layout.nodes {
            let (lx, ly) = to_local(n.x, n.y);
            let sw = n.width * zoom;
            let sh = n.height * zoom;
            if lx + sw < -24.0 || lx > vw + 24.0 || ly + sh < -24.0 || ly > vh + 24.0 {
                continue;
            }
            let Some((p, _d)) = self.dataset.person_dynasty(&n.person_id) else {
                continue;
            };
            let is_sel = selected_id.as_deref() == Some(p.id.to_lowercase().as_str());
            let is_path = hl_ids.contains(&p.id.to_lowercase());
            let is_hov = self
                .hovered_person_id
                .as_deref()
                .map(|h| h.eq_ignore_ascii_case(&p.id))
                .unwrap_or(false);

            let presence = snap
                .and_then(|s| s.states.get(&p.id.to_lowercase()).copied())
                .unwrap_or(TimelinePresence::Timeless);
            let dimmed = matches!(
                presence,
                TimelinePresence::BornLater | TimelinePresence::Deceased
            );
            let is_reigning_now = presence == TimelinePresence::Reigning;
            let is_alive_now = presence == TimelinePresence::Alive;

            let pid_click = p.id.clone();
            let pid_hover = p.id.clone();

            overlays.push(
                div()
                    .id(ElementId::Name(SharedString::from(format!("node-{}", p.id))))
                    .absolute()
                    .left(px(lx))
                    .top(px(ly))
                    .w(px(sw))
                    .h(px(sh))
                    .rounded(px((8.0 * zoom).clamp(3.0, 9.0)))
                    .bg(if is_sel || is_path {
                        pal.card_selected
                    } else if is_hov {
                        pal.card_hover
                    } else {
                        pal.card_bg
                    })
                    .border_1()
                    .border_color(if is_sel || is_path || is_reigning_now {
                        pal.accent
                    } else if is_hov {
                        pal.border_strong
                    } else {
                        pal.border
                    })
                    .when(dimmed, |el| el.opacity(0.32))
                    .overflow_hidden()
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                        if *hovered {
                            this.hovered_person_id = Some(pid_hover.clone());
                        } else if this.hovered_person_id.as_deref() == Some(pid_hover.as_str()) {
                            this.hovered_person_id = None;
                        }
                        cx.notify();
                    }))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |this, ev: &gpui::ClickEvent, _, cx| {
                        if ev.click_count() >= 2 {
                            this.select_person(pid_click.clone(), true);
                        } else {
                            this.select_person(pid_click.clone(), false);
                        }
                        cx.notify();
                    }))
                    .when(zoom >= 0.36, |el| {
                        let av_sz = (32.0 * zoom).clamp(18.0, 42.0);
                        let role = if p.is_monarch {
                            p.reign_label.as_deref().unwrap_or(&p.title)
                        } else {
                            &p.title
                        };
                        el.child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .items_center()
                                .gap(px((8.5 * zoom).clamp(4.0, 12.0)))
                                .px(px((9.0 * zoom).clamp(5.0, 14.0)))
                                .child(
                                    div()
                                        .w(px(av_sz))
                                        .h(px(av_sz))
                                        .flex_shrink_0()
                                        .rounded(px(av_sz * 0.5))
                                        .bg(if p.is_monarch {
                                            pal.accent_soft
                                        } else {
                                            pal.nav_hover
                                        })
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .text_size(px((10.5 * zoom).clamp(7.0, 14.0)))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(if p.is_monarch {
                                            pal.accent
                                        } else {
                                            pal.ink_secondary
                                        })
                                        .child(p.monogram.clone()),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .flex_col()
                                        .gap(px((1.0 * zoom).max(0.5)))
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap(px(4.0))
                                                .child(
                                                    div()
                                                        .text_size(px((12.0 * zoom).clamp(7.5, 16.0)))
                                                        .font_weight(gpui::FontWeight::MEDIUM)
                                                        .text_color(pal.ink_primary)
                                                        .truncate()
                                                        .child(p.display_name().to_string()),
                                                )
                                                .when(is_reigning_now, |e| {
                                                    e.child(
                                                        div()
                                                            .w(px(6.0))
                                                            .h(px(6.0))
                                                            .rounded(px(99.0))
                                                            .bg(pal.accent),
                                                    )
                                                })
                                                .when(is_alive_now && !is_reigning_now, |e| {
                                                    e.child(
                                                        div()
                                                            .w(px(5.5))
                                                            .h(px(5.5))
                                                            .rounded(px(99.0))
                                                            .bg(pal.status_green),
                                                    )
                                                }),
                                        )
                                        .child(
                                            div()
                                                .text_size(px((9.8 * zoom).clamp(6.5, 12.5)))
                                                .text_color(pal.ink_secondary)
                                                .truncate()
                                                .child(p.lifespan_display()),
                                        )
                                        .child(
                                            div()
                                                .text_size(px((9.2 * zoom).clamp(6.2, 12.0)))
                                                .text_color(pal.ink_muted)
                                                .truncate()
                                                .child(role.to_string()),
                                        ),
                                ),
                        )
                    })
                    .when(zoom < 0.36, |el| {
                        el.child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .px(px(4.0))
                                .text_size(px((9.0 * zoom / 0.34).clamp(6.8, 9.5)))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(pal.ink_primary)
                                .truncate()
                                .child(p.display_name().to_string()),
                        )
                    })
                    .into_any_element(),
            );
        }

        if zoom >= 0.25 {
            for (i, b) in self.layout.bridge_arcs.iter().enumerate() {
                let s = to_local(b.start.0, b.start.1);
                let en = to_local(b.end.0, b.end.1);
                let mx = (s.0 + en.0) * 0.5;
                let my = s.1 + (en.1 - s.1) * 0.5;
                if mx < -50.0 || mx > vw + 50.0 || my < -20.0 || my > vh + 20.0 {
                    continue;
                }
                let label = b.bridge.label.clone();
                let desc = b.bridge.description.clone();
                let to_id = b.bridge.to_person_id.clone();
                overlays.push(
                    div()
                        .id(ElementId::Name(SharedString::from(format!("br-{i}"))))
                        .absolute()
                        .left(px(mx - 48.0))
                        .top(px(my - 10.0))
                        .px(px(8.0))
                        .py(px(2.0))
                        .rounded(px(99.0))
                        .bg(pal.floating_bg)
                        .border_1()
                        .border_color(if hovered_bridge == Some(i) {
                            pal.accent
                        } else {
                            pal.border
                        })
                        .text_size(px(9.2))
                        .text_color(pal.ink_primary)
                        .cursor_pointer()
                        .on_hover(cx.listener(move |this, hov: &bool, _, cx| {
                            this.hovered_bridge_idx = if *hov { Some(i) } else { None };
                            cx.notify();
                        }))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.bridge_toast = Some((label.clone(), desc.clone(), 4.5));
                            this.select_person(to_id.clone(), true);
                            cx.notify();
                        }))
                        .child(b.bridge.label.clone())
                        .into_any_element(),
                );
            }
        }

        if let Some(hid) = self.hovered_person_id.as_deref() {
            if let Some((p, d)) = self.dataset.person_dynasty(hid) {
                if let Some(n) = self.layout.node(hid) {
                    let (nx, ny) = to_local(n.center_x(), n.top());
                    let tip_x = (nx - 110.0).clamp(12.0, (vw - 236.0).max(12.0));
                    let tip_y = if ny > 86.0 {
                        ny - 70.0
                    } else {
                        (ny + n.height * zoom + 10.0).min((vh - 110.0).max(12.0))
                    };
                    overlays.push(
                        div()
                            .absolute()
                            .left(px(tip_x))
                            .top(px(tip_y))
                            .w(px(227.0))
                            .p(px(10.0))
                            .rounded(px(8.0))
                            .bg(pal.floating_bg)
                            .border_1()
                            .border_color(pal.border_strong)
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(pal.ink_primary)
                                    .child(p.display_name().to_string()),
                            )
                            .child(
                                div()
                                    .text_size(px(10.0))
                                    .text_color(pal.ink_secondary)
                                    .child(format!("{} · {}", d.short_name, p.lifespan_display())),
                            )
                            .when(!p.tagline.is_empty(), |el| {
                                el.child(
                                    div()
                                        .text_size(px(9.8))
                                        .text_color(pal.ink_muted)
                                        .child(p.tagline.clone()),
                                )
                            })
                            .into_any_element(),
                    );
                }
            }
        }

        if let Some((title, desc, _)) = &self.bridge_toast {
            overlays.push(
                div()
                    .absolute()
                    .top(px(12.0))
                    .left(px((vw * 0.5 - 160.0).max(12.0)))
                    .w(px(320.0))
                    .px(px(14.0))
                    .py(px(10.0))
                    .rounded(px(8.0))
                    .bg(pal.floating_bg)
                    .border_1()
                    .border_color(pal.border_strong)
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_size(px(11.5))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(pal.ink_primary)
                            .child(format!("Bridge · {title}")),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(pal.ink_secondary)
                            .child(desc.clone()),
                    )
                    .into_any_element(),
            );
        }

        // Floating compact Timeline pill bar at bottom-left/center (no full-width footer bar!)
        overlays.push(self.render_floating_timeline(pal, snap, cx).into_any_element());

        // Minimap at bottom-right
        overlays.push(self.render_minimap(pal, cx).into_any_element());

        if self.options_open {
            overlays.push(self.render_options_popover(pal, cx).into_any_element());
        }

        if self.path_panel_open {
            overlays.push(self.render_path_panel(pal, cx).into_any_element());
        }

        div()
            .id("atlas-canvas-root")
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .rounded(px(8.0))
            .bg(pal.card_bg)
            .border_1()
            .border_color(pal.border_subtle)
            .overflow_hidden()
            .on_scroll(cx.listener(|this, ev: &ScrollEvent, _window, cx| {
                let dy: f32 = match ev.delta {
                    gpui::ScrollDelta::Lines(p) => p.y * 28.0,
                    gpui::ScrollDelta::Pixels(p) => p.y.into(),
                };
                if dy.is_finite() && dy.abs() > 0.01 {
                    let (ox, oy) = this.canvas_origin();
                    let sx = f32::from(ev.position.x) - ox;
                    let sy = f32::from(ev.position.y) - oy;
                    let factor = if dy > 0.0 { 1.12 } else { 1.0 / 1.12 };
                    this.zoom_at_point(sx, sy, factor);
                    cx.notify();
                }
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                window.focus(&this.focus_handle, cx);
                this.options_open = false;
                this.dragging = true;
                this.vel_x = 0.0;
                this.vel_y = 0.0;
                this.animating_cam = false;
                this.drag_last = (ev.position.x.into(), ev.position.y.into());
                if ev.click_count >= 2 {
                    this.fit_view(true);
                }
                cx.notify();
            }))
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
                if this.dragging {
                    let (nx, ny): (f32, f32) = (ev.position.x.into(), ev.position.y.into());
                    let dx = nx - this.drag_last.0;
                    let dy = ny - this.drag_last.1;
                    this.drag_last = (nx, ny);
                    if dx.is_finite() && dy.is_finite() && (dx.abs() > 0.25 || dy.abs() > 0.25) {
                        this.pan_x += dx;
                        this.pan_y += dy;
                        this.clamp_camera();
                        this.vel_x = (dx * 24.0).clamp(-1400.0, 1400.0);
                        this.vel_y = (dy * 24.0).clamp(-1400.0, 1400.0);
                        cx.notify();
                    }
                }
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _window, cx| {
                if this.dragging {
                    this.dragging = false;
                    cx.notify();
                }
            }))
            .child(bg_canvas)
            .children(overlays)
    }

    fn render_options_popover(&self, pal: UiPalette, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .absolute()
            .top(px(10.0))
            .right(px(10.0))
            .w(px(250.0))
            .p(px(14.0))
            .rounded(px(8.0))
            .bg(pal.floating_bg)
            .border_1()
            .border_color(pal.border_strong)
            .flex()
            .flex_col()
            .gap(px(10.0))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .text_size(px(12.5))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(pal.ink_primary)
                    .child("Display options"),
            )
            .child(self.toggle_row("tgl-bridges", "Cross-house bridges", self.cross_bridges, pal, cx, |t, _, _, cx| {
                t.cross_bridges = !t.cross_bridges;
                t.recompute_layout(false);
                cx.notify();
            }))
            .child(self.toggle_row("tgl-monarchs", "Monarchs only", self.monarchs_only, pal, cx, |t, _, _, cx| {
                t.monarchs_only = !t.monarchs_only;
                t.recompute_layout(true);
                cx.notify();
            }))
            .child(self.toggle_row("tgl-consorts", "Include consorts", self.include_consorts, pal, cx, |t, _, _, cx| {
                t.include_consorts = !t.include_consorts;
                t.recompute_layout(true);
                cx.notify();
            }))
            .child(self.toggle_row("tgl-myth", "Include mythology", self.include_mythology, pal, cx, |t, _, _, cx| {
                t.include_mythology = !t.include_mythology;
                if t.scope == ViewScope::ConnectedWorld {
                    t.recompute_layout(true);
                }
                cx.notify();
            }))
    }

    fn toggle_row(
        &self,
        id: &'static str,
        label: &'static str,
        on: bool,
        pal: UiPalette,
        cx: &mut Context<Self>,
        handler: impl Fn(&mut Self, &gpui::ClickEvent, &mut Window, &mut Context<Self>) + 'static,
    ) -> impl IntoElement {
        div()
            .id(id)
            .flex()
            .items_center()
            .justify_between()
            .py(px(1.5))
            .cursor_pointer()
            .on_click(cx.listener(handler))
            .child(
                div()
                    .text_size(px(12.2))
                    .text_color(pal.ink_primary)
                    .child(label),
            )
            // Exact Windows 11 Settings pill toggle switch
            .child(
                div()
                    .w(px(40.0))
                    .h(px(20.0))
                    .rounded(px(10.0))
                    .bg(if on { pal.accent } else { pal.transparent })
                    .border_1()
                    .border_color(if on { pal.accent } else { pal.ink_muted })
                    .flex()
                    .items_center()
                    .px(px(3.5))
                    .when(on, |el| el.justify_end())
                    .when(!on, |el| el.justify_start())
                    .child(
                        div()
                            .w(px(12.0))
                            .h(px(12.0))
                            .rounded(px(6.0))
                            .bg(if on { pal.on_accent } else { pal.ink_secondary }),
                    ),
            )
    }

    fn render_floating_timeline(
        &self,
        pal: UiPalette,
        snap: Option<&TimelineSnapshot>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let frac = ((self.timeline_year - self.timeline_min) as f32
            / (self.timeline_max - self.timeline_min).max(1) as f32)
            .clamp(0.0, 1.0);
        let tmin = self.timeline_min;
        let tmax = self.timeline_max;
        let scrub_cell = self.scrubber_rect.clone();

        div()
            .absolute()
            .left(px(12.0))
            .bottom(px(12.0))
            .right(px(174.0))
            .max_w(px(620.0))
            .h(px(40.0))
            .px(px(10.0))
            .rounded(px(8.0))
            .bg(pal.floating_bg)
            .border_1()
            .border_color(pal.border)
            .flex()
            .items_center()
            .gap(px(8.0))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .id("tl-toggle")
                    .px(px(8.0))
                    .py(px(4.0))
                    .rounded(px(5.0))
                    .flex()
                    .items_center()
                    .gap(px(5.0))
                    .cursor_pointer()
                    .bg(if self.timeline_enabled {
                        pal.accent_soft
                    } else {
                        pal.transparent
                    })
                    .hover(|s| s.bg(pal.nav_hover))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.timeline_enabled = !this.timeline_enabled;
                        if !this.timeline_enabled {
                            this.timeline_playing = false;
                        }
                        cx.notify();
                    }))
                    .child(self.icon(
                        IC_CLOCK,
                        12.0,
                        if self.timeline_enabled {
                            pal.accent
                        } else {
                            pal.ink_secondary
                        },
                    ))
                    .child(
                        div()
                            .text_size(px(11.2))
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(if self.timeline_enabled {
                                pal.accent
                            } else {
                                pal.ink_primary
                            })
                            .child(format_year(self.timeline_year)),
                    ),
            )
            .child(
                div()
                    .id("tl-play")
                    .w(px(26.0))
                    .h(px(26.0))
                    .rounded(px(5.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|s| s.bg(pal.nav_hover))
                    .on_click(cx.listener(|this, _, _window, cx| {
                        if !this.timeline_enabled {
                            this.timeline_enabled = true;
                        }
                        this.timeline_playing = !this.timeline_playing;
                        cx.notify();
                    }))
                    .child(self.icon(
                        if self.timeline_playing { IC_PAUSE } else { IC_PLAY },
                        11.0,
                        pal.ink_primary,
                    )),
            )
            .child(
                div()
                    .id("tl-track")
                    .flex_1()
                    .h(px(22.0))
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                            this.timeline_enabled = true;
                            this.scrubber_dragging = true;
                            let (sl, sw) = this.scrubber_rect.get();
                            let f = ((f32::from(ev.position.x) - sl) / sw.max(1.0)).clamp(0.0, 1.0);
                            let yr = tmin + (f * (tmax - tmin) as f32).round() as i32;
                            this.timeline_year = yr;
                            this.timeline_year_f = yr as f32;
                            cx.notify();
                        }),
                    )
                    .on_mouse_move(cx.listener(move |this, ev: &MouseMoveEvent, _, cx| {
                        if this.scrubber_dragging {
                            let (sl, sw) = this.scrubber_rect.get();
                            let f = ((f32::from(ev.position.x) - sl) / sw.max(1.0)).clamp(0.0, 1.0);
                            let yr = tmin + (f * (tmax - tmin) as f32).round() as i32;
                            this.timeline_year = yr;
                            this.timeline_year_f = yr as f32;
                            cx.notify();
                        }
                    }))
                    .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.scrubber_dragging = false;
                        cx.notify();
                    }))
                    .child(
                        canvas(
                            move |b, _, _| {
                                scrub_cell.set((b.origin.x.into(), b.size.width.into()));
                                b
                            },
                            move |b, _, w, _| {
                                let ox: f32 = b.origin.x.into();
                                let oy: f32 = b.origin.y.into();
                                let bw: f32 = b.size.width.into();
                                let bh: f32 = b.size.height.into();
                                let ty = oy + bh * 0.5 - 2.0;
                                w.paint_quad(gpui::quad(
                                    Bounds {
                                        origin: point(px(ox), px(ty)),
                                        size: size(px(bw), px(4.0)),
                                    },
                                    px(2.0),
                                    pal.border_strong,
                                    px(0.0),
                                    pal.border_strong,
                                    gpui::BorderStyle::Solid,
                                ));
                                w.paint_quad(gpui::quad(
                                    Bounds {
                                        origin: point(px(ox), px(ty)),
                                        size: size(px((bw * frac).max(4.0)), px(4.0)),
                                    },
                                    px(2.0),
                                    pal.accent,
                                    px(0.0),
                                    pal.accent,
                                    gpui::BorderStyle::Solid,
                                ));
                                let kx = ox + bw * frac;
                                w.paint_quad(gpui::quad(
                                    Bounds {
                                        origin: point(px(kx - 7.0), px(oy + bh * 0.5 - 7.0)),
                                        size: size(px(14.0), px(14.0)),
                                    },
                                    px(7.0),
                                    pal.accent,
                                    px(2.0),
                                    pal.floating_bg,
                                    gpui::BorderStyle::Solid,
                                ));
                            },
                        )
                        .size_full(),
                    ),
            )
            .when_some(snap, |el, s| {
                el.child(
                    div()
                        .text_size(px(10.2))
                        .text_color(pal.ink_muted)
                        .child(format!("{} alive · {} reigning", s.alive_count, s.reigning_count)),
                )
            })
            .child(div().flex().gap(px(2.0)).children([1.0_f32, 3.0, 8.0].into_iter().map(|sp| {
                let sel = (self.timeline_speed - sp).abs() < 0.1;
                div()
                    .id(ElementId::Name(SharedString::from(format!("spd-{}", sp as i32))))
                    .px(px(6.0))
                    .py(px(2.5))
                    .rounded(px(4.0))
                    .text_size(px(10.0))
                    .cursor_pointer()
                    .bg(if sel { pal.accent_soft } else { pal.transparent })
                    .text_color(if sel { pal.accent } else { pal.ink_muted })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.timeline_speed = sp;
                        cx.notify();
                    }))
                    .child(format!("{}×", sp as i32))
            })))
    }

    fn render_minimap(&self, pal: UiPalette, cx: &mut Context<Self>) -> impl IntoElement {
        let mw = 150.0_f32;
        let mh = 90.0_f32;
        let lw = self.layout.width().max(1.0);
        let lh = self.layout.height().max(1.0);
        let scale = ((mw - 12.0) / lw).min((mh - 12.0) / lh);
        let ox_off = (mw - lw * scale) * 0.5;
        let oy_off = (mh - lh * scale) * 0.5;
        let min_x = self.layout.min_x;
        let min_y = self.layout.min_y;
        let nodes: Vec<(f32, f32, f32, f32, bool)> = self
            .layout
            .nodes
            .iter()
            .map(|n| {
                let is_sel = self
                    .selected_person_id
                    .as_deref()
                    .map(|s| s.eq_ignore_ascii_case(&n.person_id))
                    .unwrap_or(false);
                (
                    ox_off + (n.x - min_x) * scale,
                    oy_off + (n.y - min_y) * scale,
                    (n.width * scale).max(2.5),
                    (n.height * scale).max(2.0),
                    is_sel,
                )
            })
            .collect();
        let (vw, vh) = self.canvas_size();
        let vx = ox_off + ((-self.pan_x / self.zoom) - min_x) * scale;
        let vy = oy_off + ((-self.pan_y / self.zoom) - min_y) * scale;
        let vrect_w = (vw / self.zoom) * scale;
        let vrect_h = (vh / self.zoom) * scale;
        let accent = pal.accent;
        let node_col = pal.edge_line;

        div()
            .id("minimap")
            .absolute()
            .right(px(12.0))
            .bottom(px(12.0))
            .w(px(mw))
            .h(px(mh))
            .rounded(px(8.0))
            .bg(pal.floating_bg)
            .border_1()
            .border_color(pal.border)
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                let (cox, coy, cw, ch) = this.canvas_rect.get();
                let local_x = f32::from(ev.position.x) - cox - (cw - 12.0 - mw);
                let local_y = f32::from(ev.position.y) - coy - (ch - 12.0 - mh);
                let wx = (local_x - ox_off) / scale + min_x;
                let wy = (local_y - oy_off) / scale + min_y;
                this.target_pan_x = cw * 0.5 - wx * this.zoom;
                this.target_pan_y = ch * 0.5 - wy * this.zoom;
                this.target_zoom = this.zoom;
                this.animating_cam = true;
                cx.notify();
            }))
            .child(
                canvas(
                    |b, _, _| b,
                    move |b, _, w, _| {
                        let ox: f32 = b.origin.x.into();
                        let oy: f32 = b.origin.y.into();
                        for (x, y, rw, rh, sel) in &nodes {
                            w.paint_quad(gpui::fill(
                                Bounds {
                                    origin: point(px(ox + x), px(oy + y)),
                                    size: size(px(*rw), px(*rh)),
                                },
                                if *sel { accent } else { node_col },
                            ));
                        }
                        let rx = vx.clamp(2.0, mw - 12.0);
                        let ry = vy.clamp(2.0, mh - 10.0);
                        w.paint_quad(gpui::quad(
                            Bounds {
                                origin: point(px(ox + rx), px(oy + ry)),
                                size: size(
                                    px(vrect_w.clamp(10.0, mw - rx - 2.0)),
                                    px(vrect_h.clamp(8.0, mh - ry - 2.0)),
                                ),
                            },
                            px(2.0),
                            gpui::rgba(0x00000000),
                            px(1.2),
                            accent,
                            gpui::BorderStyle::Solid,
                        ));
                    },
                )
                .size_full(),
            )
    }

    fn render_path_panel(&self, pal: UiPalette, cx: &mut Context<Self>) -> impl IntoElement {
        let start_name = self
            .path_start_id
            .as_deref()
            .and_then(|id| self.dataset.person(id))
            .map(|p| p.display_name().to_string())
            .unwrap_or_else(|| "Select figure A".into());
        let end_name = self
            .path_end_id
            .as_deref()
            .and_then(|id| self.dataset.person(id))
            .map(|p| p.display_name().to_string())
            .unwrap_or_else(|| "Select figure B".into());

        div()
            .absolute()
            .top(px(10.0))
            .right(px(10.0))
            .w(px(300.0))
            .max_h(px(440.0))
            .p(px(14.0))
            .rounded(px(8.0))
            .bg(pal.floating_bg)
            .border_1()
            .border_color(pal.border_strong)
            .flex()
            .flex_col()
            .gap(px(8.0))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(pal.ink_primary)
                            .child("Path Finder"),
                    )
                    .child(
                        div()
                            .id("path-close")
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.path_panel_open = false;
                                cx.notify();
                            }))
                            .child(self.icon(IC_CLOSE, 10.5, pal.ink_muted)),
                    ),
            )
            .child(self.path_picker_row("path-set-a", format!("A: {start_name}"), true, pal, cx))
            .child(self.path_picker_row("path-set-b", format!("B: {end_name}"), false, pal, cx))
            .child(
                div()
                    .flex()
                    .gap(px(6.0))
                    .child(
                        div()
                            .id("path-run")
                            .flex_1()
                            .py(px(6.0))
                            .rounded(px(5.0))
                            .bg(pal.accent)
                            .text_color(pal.on_accent)
                            .text_size(px(11.5))
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .flex()
                            .justify_center()
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.run_pathfinder();
                                cx.notify();
                            }))
                            .child("Trace Path"),
                    )
                    .child(self.subtle_btn("path-demo", "Demo", pal, cx, |t, _, _, cx| {
                        t.path_start_id = Some("bri_victoria".into());
                        t.path_end_id = Some("rom_nicholas_ii".into());
                        t.cross_bridges = true;
                        t.run_pathfinder();
                        cx.notify();
                    }))
                    .child(self.subtle_btn("path-clear", "Clear", pal, cx, |t, _, _, cx| {
                        t.clear_path();
                        cx.notify();
                    })),
            )
            .when_some(self.active_path.as_ref(), |el, res| {
                el.child(
                    div()
                        .pt(px(8.0))
                        .border_t_1()
                        .border_color(pal.divider)
                        .flex()
                        .flex_col()
                        .gap(px(5.0))
                        .child(
                            div()
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(px(5.0))
                                .bg(pal.accent_soft)
                                .text_size(px(11.0))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(pal.accent)
                                .child(res.kinship_title.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(pal.ink_secondary)
                                .child(res.summary.clone()),
                        )
                        .child(
                            div()
                                .id("path-steps-scroll")
                                .max_h(px(190.0))
                                .overflow_y_scroll()
                                .flex()
                                .flex_col()
                                .gap(px(3.0))
                                .children(res.steps.iter().enumerate().map(|(idx, st)| {
                                    let fnm = self
                                        .dataset
                                        .person(&st.from_id)
                                        .map(|p| p.display_name())
                                        .unwrap_or(&st.from_id);
                                    let tnm = self
                                        .dataset
                                        .person(&st.to_id)
                                        .map(|p| p.display_name())
                                        .unwrap_or(&st.to_id);
                                    let tid = st.to_id.clone();
                                    div()
                                        .id(ElementId::Name(SharedString::from(format!(
                                            "pstep-{idx}"
                                        ))))
                                        .px(px(8.0))
                                        .py(px(5.0))
                                        .rounded(px(5.0))
                                        .bg(pal.card_bg)
                                        .cursor_pointer()
                                        .hover(|s| s.bg(pal.card_hover))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.select_person(tid.clone(), true);
                                            cx.notify();
                                        }))
                                        .text_size(px(10.2))
                                        .text_color(if st.is_cross_house {
                                            pal.accent
                                        } else {
                                            pal.ink_primary
                                        })
                                        .child(format!("{fnm} — {} → {tnm}", st.label))
                                })),
                        ),
                )
            })
    }

    fn subtle_btn(
        &self,
        id: &'static str,
        label: &'static str,
        pal: UiPalette,
        cx: &mut Context<Self>,
        handler: impl Fn(&mut Self, &gpui::ClickEvent, &mut Window, &mut Context<Self>) + 'static,
    ) -> impl IntoElement {
        div()
            .id(id)
            .px(px(10.0))
            .py(px(5.5))
            .rounded(px(5.0))
            .bg(pal.card_bg)
            .border_1()
            .border_color(pal.border)
            .text_size(px(11.2))
            .text_color(pal.ink_primary)
            .cursor_pointer()
            .hover(|s| s.bg(pal.card_hover))
            .on_click(cx.listener(handler))
            .child(label)
    }

    fn path_picker_row(
        &self,
        id: &'static str,
        label: String,
        is_start: bool,
        pal: UiPalette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .justify_between()
            .p(px(8.0))
            .rounded(px(6.0))
            .bg(pal.card_bg)
            .border_1()
            .border_color(pal.border_subtle)
            .child(
                div()
                    .text_size(px(11.2))
                    .text_color(pal.ink_primary)
                    .truncate()
                    .child(label),
            )
            .child(
                div()
                    .id(id)
                    .px(px(7.0))
                    .py(px(2.5))
                    .rounded(px(4.0))
                    .bg(pal.nav_selected)
                    .text_size(px(9.8))
                    .text_color(pal.ink_secondary)
                    .cursor_pointer()
                    .hover(|s| s.text_color(pal.ink_primary))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if is_start {
                            this.path_start_id = this.selected_person_id.clone();
                        } else {
                            this.path_end_id = this.selected_person_id.clone();
                        }
                        cx.notify();
                    }))
                    .child("Use Selected"),
            )
    }

    /// Floating rounded Details card (matches Settings' calm translucent grouped cards).
    fn render_dossier_card(&self, pal: UiPalette, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(pid) = self.selected_person_id.as_deref() else {
            return div()
                .w(px(300.0))
                .h_full()
                .rounded(px(8.0))
                .bg(pal.card_bg)
                .border_1()
                .border_color(pal.border_subtle)
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(12.0))
                .text_color(pal.ink_muted)
                .child("Select a person")
                .into_any_element();
        };
        let Some((p, d)) = self.dataset.person_dynasty(pid) else {
            return div().into_any_element();
        };
        let pid_trace = p.id.clone();
        let pid_center = p.id.clone();

        let parents = self.dataset.parents(&p.id);
        let spouses = self.dataset.spouses(&p.id);
        let children = self.dataset.children(&p.id);
        let siblings = self.dataset.siblings(&p.id);

        let link_group = |title: &'static str,
                          people: Vec<&crate::core::models::Person>,
                          pal: UiPalette,
                          cx: &mut Context<Self>| {
            if people.is_empty() {
                return None;
            }
            Some(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(5.0))
                    .child(
                        div()
                            .text_size(px(10.5))
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(pal.ink_muted)
                            .child(title),
                    )
                    .child(div().flex().flex_wrap().gap(px(5.0)).children(
                        people.into_iter().enumerate().map(|(i, rel)| {
                            let rid = rel.id.clone();
                            div()
                                .id(ElementId::Name(SharedString::from(format!(
                                    "rel-{title}-{i}-{}",
                                    rel.id
                                ))))
                                .px(px(9.0))
                                .py(px(4.0))
                                .rounded(px(5.0))
                                .bg(pal.card_bg)
                                .border_1()
                                .border_color(pal.border_subtle)
                                .text_size(px(11.0))
                                .text_color(pal.ink_primary)
                                .cursor_pointer()
                                .hover(|s| s.bg(pal.card_hover))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.select_person(rid.clone(), true);
                                    cx.notify();
                                }))
                                .child(rel.display_name().to_string())
                        }),
                    )),
            )
        };

        let pg = link_group("Parents", parents, pal, cx);
        let spg = link_group("Spouses", spouses, pal, cx);
        let chg = link_group("Children", children, pal, cx);
        let sbg = link_group("Siblings", siblings, pal, cx);

        div()
            .w(px(306.0))
            .h_full()
            .rounded(px(8.0))
            .bg(pal.card_bg)
            .border_1()
            .border_color(pal.border_subtle)
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(
                div()
                    .p(px(18.0))
                    .border_b_1()
                    .border_color(pal.divider)
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        div()
                            .w(px(54.0))
                            .h(px(54.0))
                            .rounded(px(27.0))
                            .bg(if p.is_monarch {
                                pal.accent_soft
                            } else {
                                pal.nav_hover
                            })
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(18.0))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(if p.is_monarch {
                                pal.accent
                            } else {
                                pal.ink_primary
                            })
                            .child(p.monogram.clone()),
                    )
                    .child(
                        div()
                            .font_family(FONT_DISPLAY)
                            .text_size(px(18.0))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(pal.ink_primary)
                            .text_center()
                            .child(p.display_name().to_string()),
                    )
                    .when_some(p.epithet.as_deref(), |el, ep| {
                        el.child(
                            div()
                                .text_size(px(11.2))
                                .text_color(pal.ink_secondary)
                                .child(format!("“{ep}”")),
                        )
                    })
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(pal.ink_muted)
                            .child(format!("{} · {}", d.short_name, p.lifespan_display())),
                    )
                    .when_some(p.reign_label.as_deref(), |el, rl| {
                        el.child(
                            div()
                                .px(px(9.0))
                                .py(px(2.5))
                                .rounded(px(99.0))
                                .bg(pal.accent_soft)
                                .text_size(px(10.5))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(pal.accent)
                                .child(rl.to_string()),
                        )
                    })
                    .child(
                        div()
                            .flex()
                            .gap(px(6.0))
                            .pt(px(6.0))
                            .child(
                                div()
                                    .id("dos-trace")
                                    .px(px(12.0))
                                    .py(px(5.0))
                                    .rounded(px(5.0))
                                    .bg(pal.accent)
                                    .text_color(pal.on_accent)
                                    .text_size(px(11.2))
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if this.path_start_id.is_none() {
                                            this.path_start_id = Some(pid_trace.clone());
                                        } else {
                                            this.path_end_id = Some(pid_trace.clone());
                                        }
                                        this.path_panel_open = true;
                                        cx.notify();
                                    }))
                                    .child("Trace Path"),
                            )
                            .child(self.subtle_btn("dos-center", "Center", pal, cx, move |t, _, _, cx| {
                                t.fly_to_person(&pid_center, Some(1.0));
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .id("dossier-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .when(!p.title.is_empty(), |el| {
                        el.child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(pal.ink_primary)
                                .child(p.title.clone()),
                        )
                    })
                    .when(!p.biography.is_empty(), |el| {
                        el.child(
                            div()
                                .text_size(px(11.6))
                                .line_height(px(17.5))
                                .text_color(pal.ink_secondary)
                                .child(p.biography.clone()),
                        )
                    })
                    .when_some(p.quotes.first(), |el, q| {
                        el.child(
                            div()
                                .pl(px(10.0))
                                .py(px(7.0))
                                .pr(px(10.0))
                                .border_l_2()
                                .border_color(pal.accent)
                                .bg(pal.nav_hover)
                                .rounded_r(px(5.0))
                                .text_size(px(11.2))
                                .italic()
                                .text_color(pal.ink_primary)
                                .child(format!("“{q}”")),
                        )
                    })
                    .when(!p.key_events.is_empty(), |el| {
                        el.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(pal.ink_muted)
                                        .child("Key events"),
                                )
                                .children(p.key_events.iter().map(|ev| {
                                    div()
                                        .flex()
                                        .gap(px(8.0))
                                        .child(
                                            div()
                                                .w(px(50.0))
                                                .flex_shrink_0()
                                                .text_size(px(10.8))
                                                .font_weight(gpui::FontWeight::MEDIUM)
                                                .text_color(pal.accent)
                                                .child(if ev.display_date.is_empty() {
                                                    format_year(ev.year)
                                                } else {
                                                    ev.display_date.clone()
                                                }),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .text_size(px(11.0))
                                                .text_color(pal.ink_secondary)
                                                .child(ev.description.clone()),
                                        )
                                })),
                        )
                    })
                    .when_some(pg, |el, x| el.child(x))
                    .when_some(spg, |el, x| el.child(x))
                    .when_some(chg, |el, x| el.child(x))
                    .when_some(sbg, |el, x| el.child(x))
                    .when_some(p.seat.as_deref(), |el, seat| {
                        el.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(pal.ink_muted)
                                        .child("Seat"),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.2))
                                        .text_color(pal.ink_primary)
                                        .child(seat.to_string()),
                                ),
                        )
                    })
                    .when_some(p.legacy.as_deref(), |el, leg| {
                        el.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(pal.ink_muted)
                                        .child("Legacy"),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.2))
                                        .text_color(pal.ink_secondary)
                                        .child(leg.to_string()),
                                ),
                        )
                    }),
            )
            .into_any_element()
    }

    fn render_search_modal(&self, pal: UiPalette, cx: &mut Context<Self>) -> impl IntoElement {
        let results = search::search(
            &self.dataset,
            &self.search_query,
            self.include_mythology,
            self.search_monarchs_only,
            12,
        );
        div()
            .id("search-backdrop")
            .absolute()
            .inset_0()
            .bg(pal.modal_backdrop)
            .flex()
            .justify_center()
            .pt(px(86.0))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                this.search_open = false;
                this.active_input = ActiveInput::None;
                cx.notify();
            }))
            .child(
                div()
                    .w(px(540.0))
                    .h(px(420.0))
                    .rounded(px(10.0))
                    .bg(pal.modal_bg)
                    .border_1()
                    .border_color(pal.border_strong)
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .p(px(14.0))
                            .border_b_1()
                            .border_color(pal.divider)
                            .flex()
                            .items_center()
                            .gap(px(10.0))
                            .child(self.icon(IC_SEARCH, 13.5, pal.ink_muted))
                            .child(
                                div()
                                    .flex_1()
                                    .text_size(px(13.5))
                                    .text_color(if self.search_query.is_empty() {
                                        pal.ink_muted
                                    } else {
                                        pal.ink_primary
                                    })
                                    .child(if self.search_query.is_empty() {
                                        "Find a person, house, or event...".to_string()
                                    } else {
                                        format!("{}|", self.search_query)
                                    }),
                            )
                            .child(self.subtle_btn(
                                "srch-monarchs",
                                if self.search_monarchs_only {
                                    "Monarchs ✓"
                                } else {
                                    "Monarchs"
                                },
                                pal,
                                cx,
                                |t, _, _, cx| {
                                    t.search_monarchs_only = !t.search_monarchs_only;
                                    t.search_selected = 0;
                                    cx.notify();
                                },
                            )),
                    )
                    .child(
                        div()
                            .id("search-results-scroll")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .p(px(6.0))
                            .children(results.into_iter().enumerate().map(|(i, item)| {
                                let sel = i == self.search_selected;
                                let pid = item.person_id.clone();
                                div()
                                    .id(ElementId::Name(SharedString::from(format!("sr-{i}"))))
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .px(px(12.0))
                                    .py(px(8.0))
                                    .rounded(px(6.0))
                                    .cursor_pointer()
                                    .bg(if sel {
                                        pal.nav_selected
                                    } else {
                                        pal.transparent
                                    })
                                    .hover(|s| s.bg(pal.nav_hover))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.search_open = false;
                                        this.active_input = ActiveInput::None;
                                        this.select_person(pid.clone(), true);
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                div()
                                                    .text_size(px(12.8))
                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                                    .text_color(pal.ink_primary)
                                                    .child(item.display_name),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(10.8))
                                                    .text_color(pal.ink_muted)
                                                    .child(format!(
                                                        "{} · {}",
                                                        item.dynasty_name, item.match_reason
                                                    )),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(10.8))
                                            .text_color(pal.ink_muted)
                                            .child(item.lifespan),
                                    )
                            })),
                    )
                    .child(
                        div()
                            .px(px(14.0))
                            .py(px(8.0))
                            .border_t_1()
                            .border_color(pal.divider)
                            .text_size(px(10.5))
                            .text_color(pal.ink_muted)
                            .child("↑/↓ Navigate · Enter Open · Esc Close"),
                    ),
            )
    }

    fn render_generator_modal(&self, pal: UiPalette, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("gen-backdrop")
            .absolute()
            .inset_0()
            .bg(pal.modal_backdrop)
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                if !this.gen_busy {
                    this.generator_open = false;
                    this.active_input = ActiveInput::None;
                    cx.notify();
                }
            }))
            .child(
                div()
                    .w(px(520.0))
                    .p(px(22.0))
                    .rounded(px(10.0))
                    .bg(pal.modal_bg)
                    .border_1()
                    .border_color(pal.border_strong)
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .font_family(FONT_DISPLAY)
                                    .text_size(px(18.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(pal.ink_primary)
                                    .child("Add Dynasty"),
                            )
                            .child(
                                div()
                                    .id("gen-close")
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.generator_open = false;
                                        this.active_input = ActiveInput::None;
                                        cx.notify();
                                    }))
                                    .child(self.icon(IC_CLOSE, 11.0, pal.ink_muted)),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(pal.ink_secondary)
                            .child("Enter a dynasty name to fetch its lineage from Wikidata, or create an offline starter template."),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .id("gen-input-box")
                                    .flex_1()
                                    .px(px(12.0))
                                    .py(px(8.0))
                                    .rounded(px(6.0))
                                    .bg(pal.card_bg)
                                    .border_1()
                                    .border_color(if self.active_input == ActiveInput::GenQuery {
                                        pal.accent
                                    } else {
                                        pal.border_strong
                                    })
                                    .text_size(px(12.5))
                                    .text_color(if self.gen_query.is_empty() {
                                        pal.ink_muted
                                    } else {
                                        pal.ink_primary
                                    })
                                    .cursor_text()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.active_input = ActiveInput::GenQuery;
                                        cx.notify();
                                    }))
                                    .child(if self.gen_query.is_empty() {
                                        "e.g. House of Plantagenet".to_string()
                                    } else {
                                        format!("{}|", self.gen_query)
                                    }),
                            )
                            .child(self.subtle_btn("gen-find", "Find Matches", pal, cx, |t, _, _, cx| {
                                t.start_gen_search();
                                cx.notify();
                            })),
                    )
                    .when(!self.gen_candidates.is_empty(), |el| {
                        el.child(
                            div()
                                .id("gen-cands-scroll")
                                .flex()
                                .flex_col()
                                .gap(px(4.0))
                                .max_h(px(140.0))
                                .overflow_y_scroll()
                                .children(self.gen_candidates.iter().enumerate().map(|(i, c)| {
                                    let sel = self.gen_selected_cand == Some(i);
                                    div()
                                        .id(ElementId::Name(SharedString::from(format!("cand-{i}"))))
                                        .px(px(10.0))
                                        .py(px(6.0))
                                        .rounded(px(6.0))
                                        .bg(if sel { pal.accent_soft } else { pal.card_bg })
                                        .border_1()
                                        .border_color(if sel { pal.accent } else { pal.border_subtle })
                                        .text_size(px(11.2))
                                        .text_color(pal.ink_primary)
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.gen_selected_cand = Some(i);
                                            cx.notify();
                                        }))
                                        .child(c.display())
                                })),
                        )
                    })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(pal.ink_secondary)
                                    .child("Max members"),
                            )
                            .child(div().flex().gap(px(4.0)).children([12usize, 20, 28, 36].into_iter().map(|m| {
                                let sel = self.gen_max_members == m;
                                div()
                                    .id(ElementId::Name(SharedString::from(format!("gmax-{m}"))))
                                    .px(px(9.0))
                                    .py(px(3.5))
                                    .rounded(px(5.0))
                                    .bg(if sel { pal.accent } else { pal.card_bg })
                                    .text_size(px(11.0))
                                    .text_color(if sel { pal.on_accent } else { pal.ink_secondary })
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.gen_max_members = m;
                                        cx.notify();
                                    }))
                                    .child(format!("{m}"))
                            }))),
                    )
                    .child(
                        div()
                            .px(px(12.0))
                            .py(px(8.0))
                            .rounded(px(6.0))
                            .bg(pal.card_bg)
                            .text_size(px(11.2))
                            .text_color(if self.gen_busy {
                                pal.accent
                            } else {
                                pal.ink_secondary
                            })
                            .child(self.gen_status.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap(px(8.0))
                            .child(self.subtle_btn("gen-starter", "Starter Template", pal, cx, |t, _, _, cx| {
                                t.create_offline_starter();
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .id("gen-go")
                                    .px(px(14.0))
                                    .py(px(6.0))
                                    .rounded(px(5.0))
                                    .bg(pal.accent)
                                    .text_color(pal.on_accent)
                                    .text_size(px(11.5))
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let cand = this
                                            .gen_selected_cand
                                            .and_then(|i| this.gen_candidates.get(i).cloned());
                                        this.start_gen_build(cand);
                                        cx.notify();
                                    }))
                                    .child(if self.gen_busy {
                                        "Generating..."
                                    } else {
                                        "Generate Tree"
                                    }),
                            ),
                    ),
            )
    }

    fn render_export_modal(&self, pal: UiPalette, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("exp-backdrop")
            .absolute()
            .inset_0()
            .bg(pal.modal_backdrop)
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                this.export_open = false;
                cx.notify();
            }))
            .child(
                div()
                    .w(px(400.0))
                    .p(px(22.0))
                    .rounded(px(10.0))
                    .bg(pal.modal_bg)
                    .border_1()
                    .border_color(pal.border_strong)
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .font_family(FONT_DISPLAY)
                                    .text_size(px(17.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(pal.ink_primary)
                                    .child("Export"),
                            )
                            .child(
                                div()
                                    .id("exp-close")
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.export_open = false;
                                        cx.notify();
                                    }))
                                    .child(self.icon(IC_CLOSE, 11.0, pal.ink_muted)),
                            ),
                    )
                    .child(self.toggle_row("exp-bg", "Include background", self.export_include_bg, pal, cx, |t, _, _, cx| {
                        t.export_include_bg = !t.export_include_bg;
                        cx.notify();
                    }))
                    .child(self.toggle_row("exp-cart", "Include title header", self.export_include_cartouche, pal, cx, |t, _, _, cx| {
                        t.export_include_cartouche = !t.export_include_cartouche;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(pal.ink_primary)
                                    .child("PNG scale"),
                            )
                            .child(div().flex().gap(px(4.0)).children([1.0_f32, 2.0, 3.0].into_iter().map(|sc| {
                                let sel = (self.export_scale - sc).abs() < 0.1;
                                div()
                                    .id(ElementId::Name(SharedString::from(format!("esc-{}", sc as i32))))
                                    .px(px(10.0))
                                    .py(px(3.5))
                                    .rounded(px(5.0))
                                    .bg(if sel { pal.accent } else { pal.card_bg })
                                    .text_color(if sel { pal.on_accent } else { pal.ink_secondary })
                                    .text_size(px(11.0))
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.export_scale = sc;
                                        cx.notify();
                                    }))
                                    .child(format!("{}×", sc as i32))
                            }))),
                    )
                    .when(!self.export_status.is_empty(), |el| {
                        el.child(
                            div()
                                .text_size(px(10.8))
                                .text_color(pal.accent)
                                .child(self.export_status.clone()),
                        )
                    })
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap(px(8.0))
                            .child(self.subtle_btn("exp-svg", "Save SVG", pal, cx, |t, _, _, cx| {
                                t.perform_export(false);
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .id("exp-png")
                                    .px(px(14.0))
                                    .py(px(6.0))
                                    .rounded(px(5.0))
                                    .bg(pal.accent)
                                    .text_color(pal.on_accent)
                                    .text_size(px(11.5))
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.perform_export(true);
                                        cx.notify();
                                    }))
                                    .child("Save PNG"),
                            ),
                    ),
            )
    }
}

impl Render for LineageAtlasView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.tick(window);
        let pal = self.palette();
        let snap = self.current_timeline_snapshot();

        div()
            .id("lineage-atlas-root")
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .size_full()
            .relative()
            .flex()
            .flex_col()
            // Fully transparent root so real Windows 11 DWM Mica fills the window seamlessly
            .bg(pal.shell_bg)
            .text_color(pal.ink_primary)
            .font_family(FONT_TEXT)
            .child(self.render_titlebar(pal, cx))
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .min_h_0()
                    .flex()
                    .child(self.render_sidebar(pal, cx))
                    // Single floating rounded Mica content sheet (matches LuaTools right panel!)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .rounded_tl(px(10.0))
                            .bg(pal.sheet_bg)
                            .border_t_1()
                            .border_l_1()
                            .border_color(pal.border_subtle)
                            .overflow_hidden()
                            .child(match self.page {
                                ActivePage::Home => self.render_home_page(pal, cx).into_any_element(),
                                ActivePage::Discover => {
                                    self.render_discover_page(pal, cx).into_any_element()
                                }
                                ActivePage::Tree => {
                                    self.render_tree_page(pal, snap.as_ref(), cx).into_any_element()
                                }
                            }),
                    ),
            )
            .when(self.search_open, |el| el.child(self.render_search_modal(pal, cx)))
            .when(self.generator_open, |el| el.child(self.render_generator_modal(pal, cx)))
            .when(self.export_open, |el| el.child(self.render_export_modal(pal, cx)))
    }
}
