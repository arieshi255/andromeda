pub(crate) mod d3d11;

/// Backend-neutral lifecycle marker. Concrete adapters own GPU resources; the UI
/// host owns context, input, pass execution, and platform output.
pub(crate) trait EGuiBackend {
  fn render(&self);
}
