// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentDeepDungeonInspectData {
  #[doc = "source-name: RequestEntityId"]
  pub request_entity_id: u32,
  #[doc = "source-name: CurrentEntityId"]
  pub current_entity_id: u32,
  #[doc = "source-name: StatusSearchComment"]
  pub status_search_comment: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: SearchComment"]
  pub search_comment: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: InfoProxyDetail"]
  pub info_proxy_detail: *mut crate::native::client::ui::info::InfoProxyDetail,
  #[doc = "source-name: Title"]
  pub title: u8,
  pub __pad_1: [u8; 1],
  #[doc = "source-name: WorldId"]
  pub world_id: u8,
  pub __pad_2: [u8; 2],
  #[doc = "source-name: Job"]
  pub job: u8,
  #[doc = "source-name: Level"]
  pub level: u8,
  #[doc = "source-name: AetherPoolArmLvl"]
  pub aether_pool_arm_lvl: u8,
  #[doc = "source-name: AetherPoolArmorLvl"]
  pub aether_pool_armor_lvl: u8,
  pub __pad_3: [u8; 7],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  pub __tail: [u8; 104]
}
