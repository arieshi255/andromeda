// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct NpcYell {
  pub __pad_0: [u8; 16],
  #[doc = "source-name: NpcYellSheet"]
  pub npc_yell_sheet: *mut crate::native::common::component::excel::ExcelSheet,
  pub __pad_1: [u8; 48],
  #[doc = "source-name: _yellSlots"]
  pub _yell_slots: [crate::native::client::game::ui::npc_yell_members::NpcYellSlot; 32],
  #[doc = "source-name: _yellInfo"]
  pub _yell_info: [crate::native::client::game::ui::npc_yell_members::NpcYellInfo; 32],
  #[doc = "source-name: UnhandledYellCount"]
  pub unhandled_yell_count: u8,
  #[doc = "source-name: UnhandledBattleTalkCount"]
  pub unhandled_battle_talk_count: u8,
  #[doc = "source-name: Unk284A"]
  pub unk284a: u8,
  pub __tail: [u8; 5]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::NpcYell {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_0d65fcc8f4<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_0d65fcc8f4d2>()?;
    __andromeda_prepared.revalidate(context)
  }
}