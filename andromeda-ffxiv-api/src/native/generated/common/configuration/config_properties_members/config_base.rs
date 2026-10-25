// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FloatProperties {
  #[doc = "source-name: DefaultValue"]
  pub default_value: f32,
  #[doc = "source-name: MinValue"]
  pub min_value: f32,
  #[doc = "source-name: MaxValue"]
  pub max_value: f32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct StringProperties {
  #[doc = "source-name: DefaultValue"]
  pub default_value: *mut crate::native::client::system::string::Utf8String
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct UIntProperties {
  #[doc = "source-name: DefaultValue"]
  pub default_value: u32,
  #[doc = "source-name: MinValue"]
  pub min_value: u32,
  #[doc = "source-name: MaxValue"]
  pub max_value: u32
}
