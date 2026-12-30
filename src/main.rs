#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod core;
mod ui;

use gpui::{
    point, px, size, App, AppContext, Bounds, TitlebarOptions, WindowBackgroundAppearance,
    WindowBounds, WindowOptions,
};
use ui::app_shell::{LaunchOptions, LineageAtlasView};

fn parse_launch_options() -> LaunchOptions {
    let args: Vec<String> = std::env::args().collect();
    let mut opts = LaunchOptions::default();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--dynasty" => {
                if let Some(v) = args.get(i + 1) {
                    opts.dynasty = Some(v.clone());
                    i += 1;
                }
            }
            "--theme" => {
                if let Some(v) = args.get(i + 1) {
                    opts.light = v.eq_ignore_ascii_case("light");
                    i += 1;
                }
            }
            "--zoom" => {
                if let Some(v) = args.get(i + 1) {
                    opts.initial_zoom = v.parse::<f32>().ok();
                    i += 1;
                }
            }
            "--world" => opts.world = true,
            "--chrono" => opts.chrono = true,
            "--discover" => opts.open_discover = true,
            "--path" => opts.open_path_demo = true,
            "--search" => opts.open_search = true,
            "--gen" => opts.open_gen = true,
            _ => {}
        }
        i += 1;
    }
    opts
}

fn install_panic_logger() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let log_path = std::env::temp_dir().join("lineage_atlas_panic.log");
        let bt = std::backtrace::Backtrace::force_capture();
        let _ = std::fs::write(log_path, format!("PANIC: {info}\n\n{bt}\n"));
        default_hook(info);
    }));
}

fn main() {
    install_panic_logger();
    let launch_opts = parse_launch_options();
    gpui_platform::application().run(move |cx: &mut App| {
        // Size window dynamically from the primary display's DPI-scaled logical work area
        // so it fits cleanly above the taskbar at 100%, 125%, 150%, or 200% display scaling.
        let (init_w, init_h) = if let Some(display) = cx.primary_display() {
            let vb = display.visible_bounds();
            let vw = f32::from(vb.size.width);
            let vh = f32::from(vb.size.height);
            (
                (vw * 0.86).clamp(880.0, 1440.0),
                (vh * 0.88).clamp(540.0, 860.0),
            )
        } else {
            (1280.0, 720.0)
        };
        let initial_bounds = Bounds::centered(None, size(px(init_w), px(init_h)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(initial_bounds)),
            window_background: WindowBackgroundAppearance::MicaBackdrop,
            titlebar: Some(TitlebarOptions {
                title: Some("LineageAtlas".into()),
                appears_transparent: true,
                traffic_light_position: Some(point(px(12.0), px(12.0))),
            }),
            window_min_size: Some(size(px(880.0), px(540.0))),
            ..Default::default()
        };

        let opts = launch_opts.clone();
        cx.open_window(options, move |window, cx| {
            cx.new(|cx| LineageAtlasView::new_with_options(window, cx, opts))
        })
        .detach();
        cx.activate(true);
    });
}

#[cfg(test)]
mod tests {
    use crate::core::*;

    #[test]
    fn loads_all_15_dynasties_with_zero_errors() {
        let ds = loader::load_embedded(false).expect("load embedded");
        assert_eq!(ds.dynasties.len(), 15);
        assert!(ds.total_people_count() >= 200);
        let errs = loader::validate(&ds);
        assert!(errs.is_empty(), "validation errors: {errs:?}");
    }

    #[test]
    fn layout_has_no_overlaps_across_all_dynasties() {
        let ds = loader::load_embedded(false).unwrap();
        for d in &ds.dynasties {
            let lay = layout::compute_layout(
                &ds,
                &[d.id.clone()],
                models::ViewScope::SingleDynasty,
                models::LayoutMode::HierarchicalTree,
                true,
                false,
                true,
            );
            assert!(!lay.nodes.is_empty());
            for i in 0..lay.nodes.len() {
                for j in (i + 1)..lay.nodes.len() {
                    let (a, b) = (&lay.nodes[i], &lay.nodes[j]);
                    let ov = a.left() < b.right() - 1.0
                        && a.right() > b.left() + 1.0
                        && a.top() < b.bottom() - 1.0
                        && a.bottom() > b.top() + 1.0;
                    assert!(!ov, "overlap in {}: {} & {}", d.id, a.person_id, b.person_id);
                }
            }
        }
    }

    #[test]
    fn pathfinder_cross_house_works() {
        let ds = loader::load_embedded(false).unwrap();
        let res = pathfinder::find_shortest_path(&ds, "bri_victoria", "rom_nicholas_ii", true);
        assert!(res.found);
        assert!(res.cross_house_hops >= 1);
        let blocked = pathfinder::find_shortest_path(&ds, "tud_henry_viii", "bou_louis_xvi", false);
        assert!(!blocked.found);
    }

    #[test]
    fn timeline_handles_bce_and_ce() {
        let ds = loader::load_embedded(false).unwrap();
        let jc = ds.dynasty("julio-claudian").unwrap();
        let s = timeline::evaluate(&jc.people, -44);
        assert_eq!(s.states["jc_julius_caesar"], timeline::TimelinePresence::Reigning);
        assert_eq!(s.states["jc_augustus"], timeline::TimelinePresence::Alive);
        assert_eq!(s.states["jc_nero"], timeline::TimelinePresence::BornLater);
    }

    #[test]
    fn svg_and_png_export_work() {
        let ds = loader::load_embedded(false).unwrap();
        let lay = layout::compute_layout(
            &ds,
            &["tudor".into()],
            models::ViewScope::SingleDynasty,
            models::LayoutMode::HierarchicalTree,
            true,
            false,
            true,
        );
        let svg = svg_export::export_svg(
            &ds,
            &lay,
            &svg_export::SvgExportOptions {
                title: "House of Tudor",
                subtitle: "1485 – 1603",
                theme: models::ThemeVariant::WarmParchment,
                include_bg: true,
                include_cartouche: true,
                highlight_ids: None,
            },
        );
        assert!(svg.contains("<svg"));
        assert!(svg.contains("Elizabeth I"));
        let png = svg_export::render_svg_to_png(&svg, 1.0).expect("render png");
        assert!(png.starts_with(&[137, 80, 78, 71]));
    }
}
