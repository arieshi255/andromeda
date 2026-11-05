//! Exercise the actual bundled fonts through the pinned Windows egui renderer.

use super::*;

#[test]
fn bundled_families_cover_multilingual_labels_and_rasterize_cjk() {
  let context = Context::default();
  install_fonts(&context);
  let output = context.run(egui::RawInput::default(), |context| {
    egui::CentralPanel::default().show(context, |ui| {
      for family in [
        FontFamily::Name("andromeda.regular".into()),
        FontFamily::Name("andromeda.medium".into()),
        FontFamily::Name("andromeda.semibold".into()),
        FontFamily::Proportional,
        FontFamily::Monospace
      ] {
        let font = FontId::new(14.0, family);
        for sample in [
          "Français Español Português Deutsch Polski Čeština Türkçe",
          "Ελληνικά Русский Українська Tiếng Việt",
          "日本語 ひらがな カタカナ",
          "简体中文 繁體中文",
          "한국어 한글",
          "Andromeda 世界 · αβγ → ✓ ★"
        ] {
          ui.fonts(|fonts| {
            for character in sample.chars().filter(|character| !character.is_whitespace()) {
              assert!(
                fonts.has_glyph(&font, character),
                "missing {character} (U+{:04X}) in {:?}",
                character as u32,
                font.family
              );
            }
          });
          let galley = ui.painter().layout_no_wrap(sample.into(), font.clone(), TEXT);
          assert!(galley.rect.is_finite() && galley.rect.is_positive());
          assert!(galley.num_vertices > 0, "glyphs must have rasterizable outlines");
          ui.label(egui::RichText::new(sample).font(font.clone()));
        }
      }
    });
  });
  assert!(
    !output.textures_delta.set.is_empty(),
    "fonts must produce atlas updates"
  );
  assert!(!context.tessellate(output.shapes, output.pixels_per_point).is_empty());
}

#[test]
fn multilingual_text_edit_preserves_utf8_input() {
  let context = Context::default();
  install_fonts(&context);
  let id = egui::Id::new("andromeda.multilingual-input");
  let mut value = String::new();
  let sample = "Étoile Ελληνικά Українська 日本語 中文 한국어";
  for pass in 0..2 {
    let _ = context.run(
      egui::RawInput {
        events: if pass == 1 {
          vec![egui::Event::Text(sample.into())]
        } else {
          vec![]
        },
        ..Default::default()
      },
      |context| {
        egui::CentralPanel::default().show(context, |ui| {
          style(ui);
          let response = ui.add(egui::TextEdit::singleline(&mut value).id(id));
          if pass == 0 {
            response.request_focus();
          }
        });
      }
    );
  }
  assert_eq!(value, sample);
}
