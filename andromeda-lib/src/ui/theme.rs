//! Presentation tokens for the host window; plugin windows keep their own style.

use egui::{Color32, Context, FontData, FontDefinitions, FontFamily, FontId};

pub(super) const BACKGROUND: Color32 = Color32::from_rgb(17, 18, 23);
pub(super) const TITLE_BAR: Color32 = Color32::from_rgb(23, 24, 31);
pub(super) const PANEL: Color32 = Color32::from_rgb(21, 23, 30);
pub(super) const CARD: Color32 = Color32::from_rgb(28, 30, 39);
pub(super) const TEXT: Color32 = Color32::from_rgb(236, 237, 242);
pub(super) const MUTED: Color32 = Color32::from_rgb(166, 172, 189);
pub(super) const BUTTON: Color32 = Color32::from_rgb(39, 42, 54);
pub(super) const HOVER: Color32 = Color32::from_rgb(48, 51, 66);
pub(super) const PURPLE: Color32 = Color32::from_rgb(48, 39, 67);
pub(super) const ACCENT: Color32 = Color32::from_rgb(197, 171, 246);
pub(super) const ACCENT_FILL: Color32 = Color32::from_rgb(91, 64, 132);
pub(super) const BORDER: Color32 = Color32::from_rgb(48, 51, 64);
pub(super) const SUCCESS: Color32 = Color32::from_rgb(129, 209, 177);
pub(super) const WARNING: Color32 = Color32::from_rgb(240, 191, 115);
pub(super) const ERROR: Color32 = Color32::from_rgb(244, 148, 157);

pub(super) fn install_fonts(context: &Context) {
  let mut fonts = FontDefinitions::default();
  for (name, bytes) in [
    (
      "andromeda.regular",
      include_bytes!("assets/FiraSans-Regular.ttf").as_slice()
    ),
    ("andromeda.bold", include_bytes!("assets/FiraSans-Bold.ttf").as_slice())
  ] {
    fonts.font_data.insert(name.into(), FontData::from_static(bytes).into());
    let mut family = vec![name.to_string()];
    family.extend(fonts.families[&FontFamily::Proportional].iter().cloned());
    fonts.families.insert(FontFamily::Name(name.into()), family);
  }
  context.set_fonts(fonts);
}

pub(super) fn font(size: f32, bold: bool) -> FontId {
  FontId::new(
    size,
    FontFamily::Name(if bold { "andromeda.bold" } else { "andromeda.regular" }.into())
  )
}

pub(super) fn style(ui: &mut egui::Ui) {
  let style = ui.style_mut();
  style.override_font_id = Some(font(14.0, false));
  style.visuals.override_text_color = Some(TEXT);
  style.visuals.widgets.inactive.weak_bg_fill = BUTTON;
  style.visuals.widgets.hovered.weak_bg_fill = HOVER;
  style.visuals.widgets.active.weak_bg_fill = PURPLE;
  style.visuals.selection.bg_fill = ACCENT_FILL;
  style.visuals.selection.stroke = egui::Stroke::new(1.0, TEXT);
  style.visuals.extreme_bg_color = BACKGROUND;
  style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, BORDER);
  style.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, ACCENT);
  style.visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, ACCENT);
  style.visuals.widgets.noninteractive.bg_stroke = egui::Stroke::NONE;
  style.spacing.scroll = egui::style::ScrollStyle {
    floating: true,
    bar_width: 10.0,
    floating_width: 10.0,
    floating_allocated_width: 16.0,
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
  style.visuals.widgets.inactive.bg_fill = BUTTON;
  style.visuals.widgets.hovered.bg_fill = HOVER;
  style.visuals.widgets.active.bg_fill = ACCENT_FILL;
  style.visuals.widgets.inactive.corner_radius = 6.into();
  style.visuals.widgets.hovered.corner_radius = 6.into();
  style.visuals.widgets.active.corner_radius = 6.into();
}
