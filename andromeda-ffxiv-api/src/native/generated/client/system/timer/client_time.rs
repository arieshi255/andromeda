// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ClientTime {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: EorzeaTime"]
  pub eorzea_time: i64,
  #[doc = "source-name: EorzeaTimeMilliseconds"]
  pub eorzea_time_milliseconds: f32,
  pub __pad_1: [u8; 28],
  #[doc = "source-name: EorzeaTimeOverride"]
  pub eorzea_time_override: i64,
  #[doc = "source-name: IsEorzeaTimeOverridden"]
  pub is_eorzea_time_overridden: u8,
  pub __tail: [u8; 7]
}
