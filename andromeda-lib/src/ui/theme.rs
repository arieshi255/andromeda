//! Shared presentation defaults for Andromeda and plugin UI.

use egui::{Color32, Context, FontData, FontDefinitions, FontFamily, FontId, Stroke};

// re_ui's neutral charcoal surface ramp and dividers keep the chrome quiet.
// Nebula purple identifies actions and selection; stellar blue marks information.
pub(super) const BACKGROUND: Color32 = Color32::from_rgb(8, 8, 8);
pub(super) const TITLE_BAR: Color32 = Color32::from_rgb(13, 13, 13);
pub(super) const PANEL: Color32 = Color32::from_rgb(13, 13, 13);
pub(super) const CARD: Color32 = Color32::from_rgb(23, 23, 23);
pub(super) const TEXT: Color32 = Color32::from_rgb(204, 204, 204);
pub(super) const MUTED: Color32 = Color32::from_rgb(159, 159, 159);
pub(super) const DISABLED: Color32 = Color32::from_rgb(100, 99, 99);
pub(super) const BUTTON: Color32 = Color32::from_rgb(44, 43, 43);
pub(super) const HOVER: Color32 = Color32::from_rgb(69, 69, 69);
pub(super) const PURPLE: Color32 = Color32::from_rgb(45, 28, 66);
pub(super) const ACCENT: Color32 = Color32::from_rgb(189, 142, 255);
pub(super) const ACCENT_FILL: Color32 = Color32::from_rgb(100, 53, 158);
pub(super) const BLUE: Color32 = Color32::from_rgb(137, 159, 255);
pub(super) const BORDER: Color32 = Color32::from_rgb(53, 52, 52);
pub(super) const CONTROL_BORDER: Color32 = Color32::from_rgb(67, 66, 66);
pub(super) const SUCCESS: Color32 = Color32::from_rgb(129, 209, 177);
pub(super) const WARNING: Color32 = Color32::from_rgb(240, 191, 115);
pub(super) const ERROR: Color32 = Color32::from_rgb(244, 148, 157);

pub(super) const CONTROL_RADIUS: u8 = 4;
pub(super) const PANEL_RADIUS: u8 = 6;
pub(super) const WINDOW_RADIUS: u8 = 10;

pub(super) fn install(context: &Context) {
  install_fonts(context);
  // The overlay follows Andromeda's palette, including when the OS uses light
  // mode. Install before any plugin window or popup can resolve its style.
  context.set_theme(egui::Theme::Dark);
  context.style_mut_of(egui::Theme::Dark, apply);
}

pub(super) fn install_fonts(context: &Context) {
  let mut fonts = FontDefinitions::default();
  // One unmodified collection covers Han, kana, and Hangul. Face zero uses
  // Japanese Han forms; locale-specific Han selection is future localization work.
  fonts.font_data.insert(
    "andromeda.cjk".into(),
    FontData::from_static(include_bytes!("assets/fonts/NotoSansCJK-Regular.ttc")).into()
  );
  let mut fallback = fonts.families[&FontFamily::Proportional].clone();
  fallback.push("andromeda.cjk".into());
  for (name, bytes) in [
    (
      "andromeda.regular",
      include_bytes!("assets/fonts/NotoSans-Regular.ttf").as_slice()
    ),
    (
      "andromeda.medium",
      include_bytes!("assets/fonts/NotoSans-Medium.ttf").as_slice()
    ),
    (
      "andromeda.semibold",
      include_bytes!("assets/fonts/NotoSans-SemiBold.ttf").as_slice()
    )
  ] {
    fonts.font_data.insert(name.into(), FontData::from_static(bytes).into());
    let mut family = vec![name.to_string()];
    family.extend(fallback.iter().cloned());
    fonts.families.insert(FontFamily::Name(name.into()), family);
  }
  // Explicit proportional text uses the same Noto face as ordinary UI labels.
  let proportional = fonts.families.get_mut(&FontFamily::Proportional).unwrap();
  proportional.insert(0, "andromeda.regular".into());
  proportional.push("andromeda.cjk".into());
  // Diagnostics retain their monospace primary face and multilingual fallback.
  fonts
    .families
    .get_mut(&FontFamily::Monospace)
    .unwrap()
    .extend(["andromeda.regular".into(), "andromeda.cjk".into()]);
  context.set_fonts(fonts);
}

pub(super) fn font(size: f32, bold: bool) -> FontId {
  FontId::new(
    size,
    FontFamily::Name(if bold { "andromeda.semibold" } else { "andromeda.regular" }.into())
  )
}

pub(super) fn style(ui: &mut egui::Ui) {
  apply(ui.style_mut());
}

pub(super) fn apply(style: &mut egui::Style) {
  // Use text styles rather than a blanket font override so small labels and
  // monospace diagnostics retain their hierarchy.
  style.override_font_id = None;
  for (text_style, font) in [
    (egui::TextStyle::Body, font(14.0, false)),
    (
      egui::TextStyle::Button,
      FontId::new(14.0, FontFamily::Name("andromeda.medium".into()))
    ),
    (egui::TextStyle::Small, font(12.0, false)),
    (egui::TextStyle::Heading, font(18.0, true)),
    (egui::TextStyle::Monospace, FontId::monospace(13.0))
  ] {
    style.text_styles.insert(text_style, font);
  }
  let visuals = &mut style.visuals;
  *visuals = egui::Visuals::dark();
  visuals.override_text_color = Some(TEXT);
  visuals.weak_text_color = Some(MUTED);
  visuals.panel_fill = PANEL;
  visuals.window_fill = PANEL;
  visuals.window_stroke = Stroke::new(1.0, BORDER);
  visuals.window_corner_radius = WINDOW_RADIUS.into();
  visuals.menu_corner_radius = PANEL_RADIUS.into();
  visuals.faint_bg_color = CARD;
  visuals.extreme_bg_color = BACKGROUND;
  visuals.text_edit_bg_color = Some(BACKGROUND);
  visuals.hyperlink_color = BLUE;
  visuals.warn_fg_color = WARNING;
  visuals.error_fg_color = ERROR;
  visuals.selection.bg_fill = PURPLE;
  visuals.selection.stroke = Stroke::new(1.0, ACCENT);
  visuals.text_cursor.stroke = Stroke::new(2.0, ACCENT);
  visuals.widgets.noninteractive = widget(PANEL, BORDER, MUTED);
  visuals.widgets.inactive = widget(BUTTON, CONTROL_BORDER, TEXT);
  visuals.widgets.hovered = widget(HOVER, CONTROL_BORDER, TEXT);
  visuals.widgets.active = widget(ACCENT_FILL, ACCENT, TEXT);
  visuals.widgets.open = widget(PURPLE, ACCENT, TEXT);
  style.spacing.item_spacing = egui::vec2(8.0, 6.0);
  style.spacing.button_padding = egui::vec2(8.0, 4.0);
  style.spacing.scroll = egui::style::ScrollStyle {
    floating: true,
    bar_width: 6.0,
    floating_width: 6.0,
    floating_allocated_width: 12.0,
    handle_min_length: 32.0,
    foreground_color: false,
    dormant_background_opacity: 0.0,
    active_background_opacity: 0.0,
    interact_background_opacity: 0.0,
    dormant_handle_opacity: 1.0,
    active_handle_opacity: 1.0,
    interact_handle_opacity: 1.0,
    ..egui::style::ScrollStyle::floating()
  };
}

fn widget(fill: Color32, border: Color32, foreground: Color32) -> egui::style::WidgetVisuals {
  egui::style::WidgetVisuals {
    bg_fill: fill,
    weak_bg_fill: fill,
    bg_stroke: Stroke::new(1.0, border),
    corner_radius: CONTROL_RADIUS.into(),
    fg_stroke: Stroke::new(1.0, foreground),
    expansion: 0.0
  }
}

#[cfg(test)]
#[path = "font_tests.rs"]
mod font_tests;
