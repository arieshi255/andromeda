// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BattleCharaEntry {
  #[doc = "source-name: BattleChara"]
  pub battle_chara: *mut crate::native::client::game::character::BattleChara,
  #[doc = "source-name: ObjectKind"]
  pub object_kind: crate::native::client::game::object::ObjectKind,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: Index"]
  pub index: u8,
  pub __pad_1: [u8; 1],
  #[doc = "source-name: MemoryIndex"]
  pub memory_index: u16
}
