// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AnimationType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AnimationType {
  #[doc = "source-name: InterleavedAnimation"]
  pub const INTERLEAVED_ANIMATION: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AnimationType {
  #[doc = "source-name: MirroredAnimation"]
  pub const MIRRORED_ANIMATION: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AnimationType {
  #[doc = "source-name: PredictiveCompressedAnimation"]
  pub const PREDICTIVE_COMPRESSED_ANIMATION: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AnimationType {
  #[doc = "source-name: QuantizedCompressedAnimation"]
  pub const QUANTIZED_COMPRESSED_ANIMATION: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AnimationType {
  #[doc = "source-name: ReferencePoseAnimation"]
  pub const REFERENCE_POSE_ANIMATION: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AnimationType {
  #[doc = "source-name: SplineCompressedAnimation"]
  pub const SPLINE_COMPRESSED_ANIMATION: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AnimationType {
  #[doc = "source-name: UnknownAnimation"]
  pub const UNKNOWN_ANIMATION: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AnimationType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DataChunk {
  #[doc = "source-name: Data"]
  pub data: *mut u8,
  #[doc = "source-name: Size"]
  pub size: u32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TrackAnnotation {
  #[doc = "source-name: TrackId"]
  pub track_id: u16,
  pub __pad_0: [u8; 6],
  #[doc = "source-name: Annotation"]
  pub annotation: crate::native::havok::animation::animation::hka_annotation_track_members::Annotation
}
