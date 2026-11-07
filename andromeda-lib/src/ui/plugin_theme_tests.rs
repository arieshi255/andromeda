//! Verify theme inheritance through real plugin ABI window/widget callbacks.

use super::*;
use crate::{
  plugins::{CallbackKind, with_callback_scope},
  ui::{UiFrameState, control, main_window, theme}
};

#[derive(Default)]
struct Observation {
  styles: Vec<std::sync::Arc<egui::Style>>
}

fn text(value: &str) -> AnStr {
  AnStr {
    ptr: value.as_ptr(),
    len: value.len() as u64
  }
}

unsafe extern "C" fn body(frame: u64, scope: u64, user: *mut c_void) -> AnStatus {
  let entry = match lookup(frame, scope) {
    Ok(entry) => entry,
    Err(status) => return status
  };
  let observation = unsafe { &mut *user.cast::<Observation>() };
  observation.styles.push(unsafe { &*entry.ui }.style().clone());
  let status = unsafe { (TABLE.label.unwrap())(frame, scope, text("Plugin content 日本語")) };
  if status != AN_OK {
    return status;
  }
  let mut clicked = 0;
  let status = unsafe { (TABLE.button.unwrap())(frame, scope, 2, text("Plugin action"), &mut clicked) };
  if status != AN_OK || entry.depth > 1 {
    return status;
  }
  unsafe { (TABLE.panel.unwrap())(frame, scope, 3, text("Nested plugin"), Some(body), user) }
}

#[test]
fn plugin_windows_inherit_theme_before_and_after_host_window_drawing() {
  let _guard = control::test_lock();
  // Use the production initialization path, not a separately themed test context.
  let context = UiFrameState::new().egui;
  context.style_mut(|style| style.animation_time = 0.0);
  for visible in [false, true, false] {
    if visible {
      control::show_main_window();
    } else {
      control::hide_main_window();
    }
    for extended in [false, true] {
      for pass in 0..3 {
        let mut observation = Observation::default();
        let output = context.run(
          egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 1000.0))),
            system_theme: Some(egui::Theme::Light),
            ..Default::default()
          },
          |context| {
            main_window::draw(context);
            with_callback_scope(44, CallbackKind::Frame, || {
              with_scope(context, 44, |frame, root| {
                let user = (&mut observation as *mut Observation).cast();
                let status = if extended {
                  let mut open = 1;
                  unsafe {
                    (TABLE.panel_ex.unwrap())(
                      frame,
                      root,
                      1,
                      text("Plugin window"),
                      0,
                      &mut open,
                      Some(body),
                      user,
                      None,
                      std::ptr::null_mut()
                    )
                  }
                } else {
                  unsafe { (TABLE.panel.unwrap())(frame, root, 1, text("Plugin window"), Some(body), user) }
                };
                assert_eq!(status, AN_OK);
              });
            });
          }
        );
        assert_eq!(observation.styles.len(), 2, "both plugin callbacks must execute");
        for style in observation.styles {
          assert!(style.visuals.dark_mode);
          assert_eq!(style.visuals.window_fill, theme::PANEL);
          assert_eq!(style.visuals.widgets.inactive.weak_bg_fill, theme::BUTTON);
          assert_eq!(style.visuals.widgets.hovered.weak_bg_fill, theme::HOVER);
          assert_eq!(style.visuals.widgets.active.bg_stroke.color, theme::ACCENT);
          assert_eq!(style.visuals.selection.bg_fill, theme::PURPLE);
          assert_eq!(style.visuals.hyperlink_color, theme::BLUE);
        }
        if pass == 2 {
          for (label, font) in [
            ("Plugin window", theme::font(16.0, true)),
            ("Plugin content 日本語", theme::font(14.0, false)),
            (
              "Plugin action",
              egui::FontId::new(14.0, egui::FontFamily::Name("andromeda.medium".into()))
            )
          ] {
            let painted = output
              .shapes
              .iter()
              .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == label => Some(text),
                _ => None
              })
              .unwrap_or_else(|| panic!("missing painted plugin text: {label}"));
            assert_eq!(painted.galley.job.sections[0].format.font_id, font);
            let color = painted.galley.job.sections[0].format.color;
            let color = painted.override_text_color.unwrap_or_else(|| {
              if color == egui::Color32::PLACEHOLDER {
                painted.fallback_color
              } else {
                color
              }
            });
            assert_eq!(color, theme::TEXT);
          }
          fn themed_frame(shape: &egui::Shape) -> bool {
            match shape {
              egui::Shape::Rect(rect) => rect.fill == theme::PANEL && rect.stroke.color == theme::BORDER,
              egui::Shape::Vec(shapes) => shapes.iter().any(themed_frame),
              _ => false
            }
          }
          assert!(
            output.shapes.iter().any(|shape| themed_frame(&shape.shape)),
            "plugin window frame must use the shared surface and border"
          );
        }
      }
    }
  }
  control::hide_main_window();
}
