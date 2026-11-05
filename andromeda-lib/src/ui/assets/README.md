# Host UI artwork

- Plugin logos come from each manifest's optional `logo` path. Missing or
  unreadable artwork uses the display name's initial; no fallback image is embedded.
- `fonts/`: bundled Noto Sans Regular, Medium, and Semibold, with a Noto Sans
  CJK fallback. Dedicated named egui families give the host its own typography;
  plugin and monospace families also receive missing-glyph fallbacks.
  See [font provenance, licenses, and coverage](fonts/README.md).
- `logo.svg` is the Andromeda galaxy source. The splash embeds `logo.rgba`,
  a 288 × 288 straight-alpha RGBA8 raster, uploaded once per egui context.
  This keeps SVG parsing, filesystem access, and image decoding off the render
  thread without introducing a runtime dependency. Regenerate from the repository
  root with the existing librsvg and ImageMagick tools:

  ```sh
  rsvg-convert --width 288 --height 288 andromeda-lib/src/ui/assets/logo.svg --output /tmp/opencode/andromeda-logo.png
  magick /tmp/opencode/andromeda-logo.png -depth 8 rgba:andromeda-lib/src/ui/assets/logo.rgba
  ```
