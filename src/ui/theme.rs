use crate::core::models::ThemeVariant;
use gpui::{rgba, Rgba};

pub fn rgb_hex(hex: u32) -> Rgba {
    rgba((hex << 8) | 0xFF)
}

pub fn rgba_hex(hex: u32, alpha: u8) -> Rgba {
    rgba((hex << 8) | alpha as u32)
}

/// Authentic Windows 11 Fluent Mica palette modeled after Windows 11 Settings & LuaTools:
/// - Transparent shell/sidebar/titlebar so real DWM Mica shines through directly.
/// - Subtle translucent glass cards with whisper-thin hairline borders.
#[derive(Debug, Clone, Copy)]
pub struct UiPalette {
    pub is_dark: bool,
    pub transparent: Rgba,
    pub shell_bg: Rgba,
    pub sheet_bg: Rgba,
    pub card_bg: Rgba,
    pub card_hover: Rgba,
    pub card_selected: Rgba,
    pub nav_hover: Rgba,
    pub nav_selected: Rgba,
    pub border: Rgba,
    pub border_subtle: Rgba,
    pub border_strong: Rgba,
    pub divider: Rgba,
    pub ink_primary: Rgba,
    pub ink_secondary: Rgba,
    pub ink_muted: Rgba,
    pub accent: Rgba,
    pub accent_soft: Rgba,
    pub on_accent: Rgba,
    pub status_green: Rgba,
    pub edge_line: Rgba,
    pub marriage_line: Rgba,
    pub bridge_line: Rgba,
    pub floating_bg: Rgba,
    pub modal_bg: Rgba,
    pub modal_backdrop: Rgba,
    pub danger_bg: Rgba,
}

impl UiPalette {
    pub fn fluent(theme: ThemeVariant) -> Self {
        let is_dark = theme == ThemeVariant::DarkObsidian;
        if is_dark {
            Self {
                is_dark: true,
                transparent: rgba_hex(0x000000, 0x00),
                // Fully transparent so real Windows 11 DWM Mica fills titlebar & sidebar
                shell_bg: rgba_hex(0x000000, 0x00),
                // Gentle frosted content sheet (like LuaTools' right panel over Mica)
                sheet_bg: rgba_hex(0xFFFFFF, 0x05),
                // Subtle translucent cards (Settings/LuaTools card fill)
                card_bg: rgba_hex(0xFFFFFF, 0x0C),
                card_hover: rgba_hex(0xFFFFFF, 0x13),
                card_selected: rgba_hex(0x60CDFF, 0x1E),
                nav_hover: rgba_hex(0xFFFFFF, 0x0A),
                nav_selected: rgba_hex(0xFFFFFF, 0x10),
                border: rgba_hex(0xFFFFFF, 0x12),
                border_subtle: rgba_hex(0xFFFFFF, 0x0C),
                border_strong: rgba_hex(0xFFFFFF, 0x24),
                divider: rgba_hex(0xFFFFFF, 0x0E),
                ink_primary: rgb_hex(0xFFFFFF),
                ink_secondary: rgba_hex(0xFFFFFF, 0xB8),
                ink_muted: rgba_hex(0xFFFFFF, 0x78),
                accent: rgb_hex(0x60CDFF),
                accent_soft: rgba_hex(0x60CDFF, 0x22),
                on_accent: rgb_hex(0x0A0A0A),
                status_green: rgb_hex(0x6CCB5F),
                edge_line: rgba_hex(0xFFFFFF, 0x42),
                marriage_line: rgba_hex(0xFFFFFF, 0x72),
                bridge_line: rgba_hex(0x60CDFF, 0xB8),
                floating_bg: rgba_hex(0x2B2727, 0xEB),
                modal_bg: rgba_hex(0x2A2626, 0xF5),
                modal_backdrop: rgba_hex(0x000000, 0x80),
                danger_bg: rgb_hex(0xC42B1C),
            }
        } else {
            Self {
                is_dark: false,
                transparent: rgba_hex(0x000000, 0x00),
                // Frosted light backing so Light theme remains legible even when Windows is in Dark Mode
                shell_bg: rgba_hex(0xF3F3F3, 0xEC),
                sheet_bg: rgba_hex(0xFFFFFF, 0x66),
                card_bg: rgba_hex(0xFFFFFF, 0xC8),
                card_hover: rgba_hex(0xFFFFFF, 0xE6),
                card_selected: rgba_hex(0x005FB8, 0x14),
                nav_hover: rgba_hex(0x000000, 0x07),
                nav_selected: rgba_hex(0x000000, 0x0B),
                border: rgba_hex(0x000000, 0x10),
                border_subtle: rgba_hex(0x000000, 0x0A),
                border_strong: rgba_hex(0x000000, 0x22),
                divider: rgba_hex(0x000000, 0x0D),
                ink_primary: rgb_hex(0x1A1A1A),
                ink_secondary: rgba_hex(0x000000, 0xB0),
                ink_muted: rgba_hex(0x000000, 0x70),
                accent: rgb_hex(0x005FB8),
                accent_soft: rgba_hex(0x005FB8, 0x16),
                on_accent: rgb_hex(0xFFFFFF),
                status_green: rgb_hex(0x0F7B0F),
                edge_line: rgba_hex(0x000000, 0x3C),
                marriage_line: rgba_hex(0x000000, 0x62),
                bridge_line: rgba_hex(0x005FB8, 0xB0),
                floating_bg: rgba_hex(0xF9F9F9, 0xEC),
                modal_bg: rgba_hex(0xFFFFFF, 0xF8),
                modal_backdrop: rgba_hex(0x000000, 0x45),
                danger_bg: rgb_hex(0xC42B1C),
            }
        }
    }
}
