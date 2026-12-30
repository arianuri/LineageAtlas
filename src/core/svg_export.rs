use super::layout::GraphLayoutResult;
use super::models::{AtlasDataset, EdgeKind, ThemeVariant};
use super::visual_profiles;
use anyhow::{anyhow, Result};
use std::collections::HashSet;
use std::fmt::Write as _;

pub struct SvgExportOptions<'a> {
    pub title: &'a str,
    pub subtitle: &'a str,
    pub theme: ThemeVariant,
    pub include_bg: bool,
    pub include_cartouche: bool,
    pub highlight_ids: Option<&'a HashSet<String>>,
}

fn xml_esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn trunc(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

pub fn export_svg(dataset: &AtlasDataset, layout: &GraphLayoutResult, opts: &SvgExportOptions<'_>) -> String {
    let is_dark = opts.theme == ThemeVariant::DarkObsidian;
    let profile = if layout.clusters.len() == 1 {
        visual_profiles::for_dynasty(dataset.dynasty(&layout.clusters[0].dynasty_id).unwrap())
    } else {
        visual_profiles::get_profile(super::models::CulturalStyle::ModernHeritage)
    };

    let bg = format!("#{:06X}", profile.canvas_bg(opts.theme));
    let cluster_bg = format!("#{:06X}", profile.panel_bg(opts.theme));
    let card_bg = format!("#{:06X}", profile.card_bg(opts.theme));
    let border = format!("#{:06X}", profile.border(opts.theme));
    let gold = format!("#{:06X}", profile.gold(opts.theme));
    let ink1 = if is_dark { "#F3EEE4" } else { "#1F1B16" };
    let ink2 = if is_dark { "#A4AEC4" } else { "#5B5144" };
    let edge_c = if is_dark { "#607292" } else { "#8C7D68" };

    let pad = 64.0_f32;
    let ch = if opts.include_cartouche { 96.0 } else { 0.0 };
    let min_x = layout.min_x - pad;
    let min_y = layout.min_y - pad - ch;
    let w = layout.width() + pad * 2.0;
    let h = layout.height() + pad * 2.0 + ch;

    let mut s = String::with_capacity(16384);
    let _ = writeln!(s, r#"<?xml version="1.0" encoding="utf-8"?>"#);
    let _ = writeln!(
        s,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w:.1}" height="{h:.1}" viewBox="{min_x:.1} {min_y:.1} {w:.1} {h:.1}" font-family="Segoe UI, sans-serif">"#
    );

    if opts.include_bg {
        let _ = writeln!(s, r#"<rect x="{min_x:.1}" y="{min_y:.1}" width="{w:.1}" height="{h:.1}" fill="{bg}" />"#);
    }

    if opts.include_cartouche {
        let cx = min_x + pad;
        let cy = min_y + 28.0;
        let _ = writeln!(
            s,
            r#"<text x="{cx:.1}" y="{:.1}" font-family="Georgia, serif" font-size="28" font-weight="bold" fill="{ink1}">{}</text>"#,
            cy + 26.0, xml_esc(opts.title)
        );
        let _ = writeln!(
            s,
            r#"<text x="{cx:.1}" y="{:.1}" font-size="13" fill="{ink2}">{}</text>"#,
            cy + 48.0, xml_esc(opts.subtitle)
        );
        let _ = writeln!(
            s,
            r#"<line x1="{cx:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{gold}" stroke-opacity="0.5" stroke-width="1.2" />"#,
            cy + 62.0, min_x + w - pad, cy + 62.0
        );
    }

    for c in &layout.clusters {
        let Some(d) = dataset.dynasty(&c.dynasty_id) else { continue };
        let cp = visual_profiles::for_dynasty(d);
        let acc = cp.accent_hex(opts.theme);
        let _ = writeln!(
            s,
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="14" fill="{cluster_bg}" fill-opacity="0.88" stroke="{border}" stroke-width="1.2" />"#,
            c.x, c.y, c.width, c.height
        );
        let _ = writeln!(
            s,
            r#"<rect x="{:.1}" y="{:.1}" width="4" height="36" rx="2" fill="{acc}" />"#,
            c.x + 22.0, c.y + 18.0
        );
        let _ = writeln!(
            s,
            r#"<text x="{:.1}" y="{:.1}" font-family="Georgia, serif" font-size="19" font-weight="bold" fill="{ink1}">{}</text>"#,
            c.x + 36.0, c.y + 36.0, xml_esc(&d.name)
        );
        let _ = writeln!(
            s,
            r#"<text x="{:.1}" y="{:.1}" font-size="11" fill="{ink2}">{} · {}</text>"#,
            c.x + 36.0, c.y + 52.0, xml_esc(&d.region), xml_esc(&d.span_display)
        );
    }

    for e in &layout.parent_child_edges {
        let hl = opts.highlight_ids.map(|h| h.contains(&e.parent_id.to_lowercase()) && h.contains(&e.child_id.to_lowercase())).unwrap_or(false);
        let dash = match e.kind {
            EdgeKind::Adoptive => r#" stroke-dasharray="6 4""#,
            EdgeKind::Succession => r#" stroke-dasharray="2 4""#,
            _ => "",
        };
        let _ = writeln!(
            s,
            r#"<path d="M {:.1} {:.1} C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1}" fill="none" stroke="{}" stroke-width="{}" stroke-opacity="{}"{dash} />"#,
            e.start.0, e.start.1, e.ctrl1.0, e.ctrl1.1, e.ctrl2.0, e.ctrl2.1, e.end.0, e.end.1,
            if hl { &gold } else { edge_c }, if hl { "3.2" } else { "1.5" }, if hl { "1" } else { "0.8" }
        );
    }

    for m in &layout.marriage_edges {
        let _ = writeln!(
            s,
            r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{gold}" stroke-width="1.5" stroke-opacity="0.85" />"#,
            m.x1, m.y1, m.x2, m.y2
        );
    }

    for b in &layout.bridge_arcs {
        let _ = writeln!(
            s,
            r#"<path d="M {:.1} {:.1} C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1}" fill="none" stroke="{gold}" stroke-width="2" stroke-dasharray="8 5" stroke-opacity="0.85" />"#,
            b.start.0, b.start.1, b.ctrl1.0, b.ctrl1.1, b.ctrl2.0, b.ctrl2.1, b.end.0, b.end.1
        );
    }

    for n in &layout.nodes {
        let Some((p, d)) = dataset.person_dynasty(&n.person_id) else { continue };
        let np = visual_profiles::for_dynasty(d);
        let acc = np.accent_hex(opts.theme);
        let hl = opts.highlight_ids.map(|h| h.contains(&p.id.to_lowercase())).unwrap_or(false);
        let stroke = if hl || p.is_monarch { &gold } else { &border };
        let sw = if hl { "2.5" } else if p.is_monarch { "1.6" } else { "1" };
        let _ = writeln!(
            s,
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="10" fill="{card_bg}" stroke="{stroke}" stroke-width="{sw}" />"#,
            n.x, n.y, n.width, n.height
        );
        let _ = writeln!(
            s,
            r#"<rect x="{:.1}" y="{:.1}" width="4" height="{:.1}" rx="2" fill="{acc}" />"#,
            n.x, n.y + 12.0, n.height - 24.0
        );
        let _ = writeln!(
            s,
            r#"<circle cx="{:.1}" cy="{:.1}" r="16" fill="{acc}" fill-opacity="0.2" stroke="{stroke}" stroke-width="1.2" />"#,
            n.x + 30.0, n.center_y()
        );
        let _ = writeln!(
            s,
            r#"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="Georgia, serif" font-size="10.5" font-weight="bold" fill="{ink1}">{}</text>"#,
            n.x + 30.0, n.center_y() + 3.5, xml_esc(&p.monogram)
        );
        let _ = writeln!(
            s,
            r#"<text x="{:.1}" y="{:.1}" font-family="Georgia, serif" font-size="12.2" font-weight="bold" fill="{ink1}">{}</text>"#,
            n.x + 54.0, n.y + 26.0, xml_esc(&trunc(p.display_name(), 22))
        );
        let _ = writeln!(
            s,
            r#"<text x="{:.1}" y="{:.1}" font-size="10" fill="{ink2}">{}</text>"#,
            n.x + 54.0, n.y + 44.0, xml_esc(&trunc(&p.lifespan_display(), 24))
        );
        let role = if p.is_monarch { p.reign_label.as_deref().unwrap_or(&p.title) } else { &p.title };
        let _ = writeln!(
            s,
            r#"<text x="{:.1}" y="{:.1}" font-size="9.4" fill="{}">{}</text>"#,
            n.x + 54.0, n.y + 60.0, if p.is_monarch { &gold } else { ink2 }, xml_esc(&trunc(role, 26))
        );
    }

    let _ = writeln!(s, "</svg>");
    s
}

pub fn render_svg_to_png(svg_xml: &str, scale: f32) -> Result<Vec<u8>> {
    let mut opt = resvg::usvg::Options::default();
    opt.fontdb_mut().load_system_fonts();
    let tree = resvg::usvg::Tree::from_str(svg_xml, &opt).map_err(|e| anyhow!("SVG parse failed: {e}"))?;
    let size = tree.size().to_int_size();
    let w = ((size.width() as f32 * scale).round() as u32).clamp(64, 5120);
    let h = ((size.height() as f32 * scale).round() as u32).clamp(64, 5120);
    let mut pixmap = resvg::tiny_skia::Pixmap::new(w, h).ok_or_else(|| anyhow!("Failed to allocate PNG buffer"))?;
    let sx = w as f32 / tree.size().width();
    let sy = h as f32 / tree.size().height();
    resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(sx, sy), &mut pixmap.as_mut());
    pixmap.encode_png().map_err(|e| anyhow!("PNG encode failed: {e}"))
}
