// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ClientBase {
  #[doc = "source-name: Host"]
  pub host: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Port"]
  pub port: u16,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: TransportLayer"]
  pub transport_layer: crate::native::application::network::TransportLayers,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: Unk72"]
  pub unk72: i16,
  pub __pad_2: [u8; 4],
  #[doc = "source-name: HostFullDetails"]
  pub host_full_details: crate::native::std::StdVector__byte,
  #[doc = "source-name: KeepAliveZone"]
  pub keep_alive_zone: i32,
  #[doc = "source-name: KeepAliveInvervalZone"]
  pub keep_alive_inverval_zone: i32,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TransportLayers(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TransportLayers {
  #[doc = "source-name: RUDP"]
  pub const RUDP: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TransportLayers {
  #[doc = "source-name: RUDP2"]
  pub const RUDP2: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TransportLayers {
  #[doc = "source-name: TCP"]
  pub const TCP: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TransportLayers {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
