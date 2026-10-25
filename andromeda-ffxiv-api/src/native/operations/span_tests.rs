use super::span::{MutableSpanView, ReadOnlySpanView, SpanError};

#[test]
fn source_offset_and_length_are_retained() {
  let source = [4, 5, 6, 7, 8];
  let view = ReadOnlySpanView::from_source(&source, 1, 3).unwrap();
  assert_eq!(view.base_offset(), 1);
  assert_eq!(view.source_length(), 5);
  assert_eq!(view.as_slice(), &[5, 6, 7]);
  assert_eq!(view.slice(1, 2).unwrap().as_slice(), &[6, 7]);
  assert!(matches!(
    ReadOnlySpanView::from_source(&source, 4, 2),
    Err(SpanError::InvalidRange)
  ));
}

#[test]
fn mutable_view_delegates_to_source() {
  let mut source = [1, 2, 3, 4];
  let mut view = MutableSpanView::from_source(&mut source, 1, 2).unwrap();
  *view.get_mut(0).unwrap() = 9;
  assert_eq!(view.as_slice(), &[9, 3]);
}
