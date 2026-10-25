// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ClassEntry {
  pub __storage: [u8; 40]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClassEntry {
  #[doc = "source-name: CurrentXP"]
  pub const CURRENT_XP_OFFSET: usize = 4;
  #[doc = "source-name: CurrentXP"]
  pub unsafe fn current_xp(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_XP_OFFSET).cast())
  }
  #[doc = "source-name: CurrentXP"]
  pub unsafe fn set_current_xp(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CURRENT_XP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClassEntry {
  #[doc = "source-name: DesynthesisLevel"]
  pub const DESYNTHESIS_LEVEL_OFFSET: usize = 16;
  #[doc = "source-name: DesynthesisLevel"]
  pub unsafe fn desynthesis_level(&self) -> isize {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DESYNTHESIS_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: DesynthesisLevel"]
  pub unsafe fn set_desynthesis_level(&mut self, value: isize) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DESYNTHESIS_LEVEL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClassEntry {
  #[doc = "source-name: IsMaxLevel"]
  pub const IS_MAX_LEVEL_OFFSET: usize = 32;
  #[doc = "source-name: IsMaxLevel"]
  pub unsafe fn is_max_level(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_MAX_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: IsMaxLevel"]
  pub unsafe fn set_is_max_level(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_MAX_LEVEL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClassEntry {
  #[doc = "source-name: Level"]
  pub const LEVEL_OFFSET: usize = 0;
  #[doc = "source-name: Level"]
  pub unsafe fn level(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: Level"]
  pub unsafe fn set_level(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LEVEL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClassEntry {
  #[doc = "source-name: LevelMaxXP"]
  pub const LEVEL_MAX_XP_OFFSET: usize = 8;
  #[doc = "source-name: LevelMaxXP"]
  pub unsafe fn level_max_xp(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEVEL_MAX_XP_OFFSET).cast())
  }
  #[doc = "source-name: LevelMaxXP"]
  pub unsafe fn set_level_max_xp(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LEVEL_MAX_XP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClassEntry {
  #[doc = "source-name: NeededXP"]
  pub const NEEDED_XP_OFFSET: usize = 8;
  #[doc = "source-name: NeededXP"]
  pub unsafe fn needed_xp(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NEEDED_XP_OFFSET).cast())
  }
  #[doc = "source-name: NeededXP"]
  pub unsafe fn set_needed_xp(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NEEDED_XP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClassEntry {
  #[doc = "source-name: TooltipText"]
  pub const TOOLTIP_TEXT_OFFSET: usize = 24;
  #[doc = "source-name: TooltipText"]
  pub unsafe fn tooltip_text(&self) -> isize {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TOOLTIP_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: TooltipText"]
  pub unsafe fn set_tooltip_text(&mut self, value: isize) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TOOLTIP_TEXT_OFFSET).cast(), value);
  }
}
