// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct PrepareZoningPacket {
  #[doc = "source-name: LogMessageId"]
  pub log_message_id: u32,
  #[doc = "source-name: TerritoryTypeId"]
  pub territory_type_id: u16,
  #[doc = "source-name: VfxId"]
  pub vfx_id: u16,
  #[doc = "source-name: LoadingScreenVfxId"]
  pub loading_screen_vfx_id: u16,
  #[doc = "source-name: WarpType"]
  pub warp_type: u8,
  #[doc = "source-name: HideCharacter"]
  pub hide_character: u8,
  #[doc = "source-name: FadeOutDelay"]
  pub fade_out_delay: u8,
  #[doc = "source-name: Flags"]
  pub flags: u8,
  pub __tail: [u8; 2]
}
