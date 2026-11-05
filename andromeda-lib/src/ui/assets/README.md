# Host UI artwork

- Plugin logos come from each manifest's optional `logo` path. Missing or
  unreadable artwork uses the display name's initial; no fallback image is embedded.
- `FiraSans-Regular.ttf` and `FiraSans-Bold.ttf`: Fira Sans, distributed under
  the SIL Open Font License in `OFL.txt`. Dedicated named egui families keep
  the host window's typography independent of plugin-owned windows.
- `logo.svg` is the Andromeda galaxy source. The splash embeds `logo.rgba`,
  a 288 × 288 straight-alpha RGBA8 raster, uploaded once per egui context.
  This keeps SVG parsing, filesystem access, and image decoding off the render
  thread without introducing a runtime dependency. Regenerate from the repository
  root with the existing librsvg and ImageMagick tools:

  ```sh
  rsvg-convert --width 288 --height 288 andromeda-lib/src/ui/assets/logo.svg --output /tmp/opencode/andromeda-logo.png
  magick /tmp/opencode/andromeda-logo.png -depth 8 rgba:andromeda-lib/src/ui/assets/logo.rgba
  ```
