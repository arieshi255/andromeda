// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct MonsterNoteManager {
  pub __storage: [u8; 1120]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MonsterNoteManager {
  #[doc = "source-name: _rankData"]
  pub const _RANK_DATA_OFFSET: usize = 0;
  #[doc = "source-name: _rankData"]
  pub unsafe fn _rank_data(&self) -> [crate::native::client::game::MonsterNoteRankInfo; 12] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_RANK_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _rankData"]
  pub unsafe fn set__rank_data(&mut self, value: [crate::native::client::game::MonsterNoteRankInfo; 12]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_RANK_DATA_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MonsterNoteRankInfo {
  #[doc = "source-name: _rankData"]
  pub _rank_data: [crate::native::client::game::RankData; 10],
  #[doc = "source-name: Flags"]
  pub flags: i64,
  #[doc = "source-name: Rank"]
  pub rank: i32,
  #[doc = "source-name: Unknown2"]
  pub unknown2: i32,
  #[doc = "source-name: Index"]
  pub index: i32,
  #[doc = "source-name: Unknown3"]
  pub unknown3: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct RankData {
  #[doc = "source-name: _counts"]
  pub _counts: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::MonsterNoteManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_0602010faf<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_0602010fafee>()?;
    __andromeda_prepared.revalidate(context)
  }
}