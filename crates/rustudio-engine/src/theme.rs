//! The editor's colours: a "midnight" theme made to look good and to be easy
//! on a phone screen. Deep navy panels, a violet accent (the Play button,
//! links, resize handles) and a cyan glow for whatever you are pointing at or
//! have picked. The layout, names and icons stay rustudio's own.
//!
//! (It used to be Roblox Studio's own dark theme, sampled from a screenshot.
//! Studio's "Select Color" / "Hover Over Color" settings still decide the 3D
//! outlines; these are the editor's own colours.)

use egui::{Color32, CornerRadius, Stroke};

pub const BG: Color32 = Color32::from_rgb(10, 12, 22);
pub const PANEL: Color32 = Color32::from_rgb(14, 17, 30);
pub const PANEL_ALT: Color32 = Color32::from_rgb(30, 36, 62);
pub const PANEL_DARK: Color32 = Color32::from_rgb(18, 22, 40);
/// The menu bar.
pub const MENU_BAR: Color32 = Color32::from_rgb(22, 26, 48);
/// The selected ribbon tab / toggled tool.
pub const ACTIVE_TAB: Color32 = Color32::from_rgb(44, 52, 96);
pub const DIVIDER: Color32 = Color32::from_rgb(44, 52, 86);
pub const TEXT: Color32 = Color32::from_rgb(232, 236, 250);
pub const TEXT_DIM: Color32 = Color32::from_rgb(140, 148, 182);
/// Electric violet: Play, links, resize handles.
pub const ACCENT: Color32 = Color32::from_rgb(124, 92, 255);
/// Cyan glow: what is picked, pointed at or being dragged.
pub const SELECT: Color32 = Color32::from_rgb(0, 214, 255);
pub const SELECT_BG: Color32 = Color32::from_rgb(40, 48, 120);
pub const HOVER_BG: Color32 = Color32::from_rgb(38, 45, 78);
/// 3D hover outline (Studio's "Hover Over Color").
pub const HOVER_3D: Color32 = Color32::from_rgb(179, 230, 255);
pub const WARN: Color32 = Color32::from_rgb(255, 200, 80);
pub const ERROR: Color32 = Color32::from_rgb(255, 92, 110);

/// Phones get bigger touch targets and roomier spacing; the desktop keeps the
/// compact sizes.
const TOUCH: bool = cfg!(target_os = "android");

pub fn apply(ctx: &egui::Context) {
    // eframe can report the system theme after app creation. Select our
    // dark style before customizing it so later frames keep using it.
    ctx.set_theme(egui::Theme::Dark);
    let mut style = (*ctx.global_style()).clone();
    let v = &mut style.visuals;
    *v = egui::Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = PANEL;
    v.extreme_bg_color = PANEL_DARK;
    v.faint_bg_color = Color32::from_rgb(20, 24, 42);
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = SELECT_BG;
    v.selection.stroke = Stroke::new(1.0, SELECT);
    v.hyperlink_color = ACCENT;
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = CornerRadius::same(8);
    v.window_stroke = Stroke::new(1.0, DIVIDER);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, DIVIDER);
    v.widgets.inactive.weak_bg_fill = PANEL_ALT;
    v.widgets.inactive.bg_fill = PANEL_ALT;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, DIVIDER);
    v.widgets.hovered.weak_bg_fill = HOVER_BG;
    v.widgets.hovered.bg_fill = HOVER_BG;
    // The glow: a cyan edge on what you point at, a violet one on what you press.
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, SELECT);
    v.widgets.active.weak_bg_fill = SELECT_BG;
    v.widgets.active.bg_stroke = Stroke::new(1.5, ACCENT);
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = CornerRadius::same(6);
    }
    style.spacing.item_spacing = if TOUCH { egui::vec2(8.0, 6.0) } else { egui::vec2(6.0, 4.0) };
    // Studio's menus and panels appear at once (no fades).
    style.animation_time = 0.0;
    style.spacing.button_padding = if TOUCH { egui::vec2(10.0, 6.0) } else { egui::vec2(8.0, 3.0) };
    if TOUCH {
        // A fingertip is bigger than a cursor: nothing you tap is thinner than 34 px.
        style.spacing.interact_size = egui::vec2(40.0, 34.0);
    }
    // Studio's scroll bars take their own strip beside the content (Qt);
    // egui's default floats them over it, covering the right edge of rows
    // (values, checkboxes, buttons) so they can't be clicked.
    style.spacing.scroll = egui::style::ScrollStyle::solid();
    ctx.set_global_style(style);
}

pub fn dock_style(style: &egui::Style) -> egui_dock::Style {
    let mut s = egui_dock::Style::from_egui(style);
    s.tab_bar.bg_fill = PANEL_DARK;
    s.tab_bar.hline_color = DIVIDER;
    s.tab_bar.height = if TOUCH { 32.0 } else { 24.0 };
    // Studio's panels have a full-width title bar with the name centred.
    s.tab_bar.fill_tab_bar = true;
    s.tab.active.bg_fill = PANEL_DARK;
    s.tab.active.text_color = TEXT;
    s.tab.focused.bg_fill = PANEL_DARK;
    s.tab.focused.text_color = TEXT;
    s.tab.inactive.bg_fill = PANEL_DARK;
    s.tab.inactive.text_color = TEXT_DIM;
    s.tab.hovered.bg_fill = HOVER_BG;
    s.tab.tab_body.bg_fill = PANEL;
    s.tab.tab_body.inner_margin = egui::Margin::same(4);
    s.separator.width = 2.0;
    s.separator.extra_interact_width = if cfg!(target_os = "android") { 20.0 } else { 8.0 };
    s.separator.color_idle = DIVIDER;
    s.separator.color_hovered = ACCENT;
    s.separator.color_dragged = SELECT;
    s.overlay.selection_color = ACCENT.gamma_multiply(0.4);
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn studio_style_survives_system_theme_changes() {
        let ctx = egui::Context::default();
        apply(&ctx);

        for system_theme in [egui::Theme::Light, egui::Theme::Dark, egui::Theme::Light] {
            let input = egui::RawInput {
                system_theme: Some(system_theme),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                assert_eq!(ctx.theme(), egui::Theme::Dark);
                assert!(ui.visuals().dark_mode);
                assert_eq!(ui.visuals().widgets.inactive.bg_fill, PANEL_ALT);
                assert_eq!(ui.visuals().override_text_color, Some(TEXT));
            });
            output.textures_delta.clear();
        }
    }
}
