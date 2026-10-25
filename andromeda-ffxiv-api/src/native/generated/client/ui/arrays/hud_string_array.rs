// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HudStringArray {
  pub __storage: [u8; 576]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudStringArray {
  #[doc = "source-name: CombatTypeIndicator"]
  pub const COMBAT_TYPE_INDICATOR_OFFSET: usize = 568;
  #[doc = "source-name: CombatTypeIndicator"]
  pub unsafe fn combat_type_indicator(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMBAT_TYPE_INDICATOR_OFFSET).cast())
  }
  #[doc = "source-name: CombatTypeIndicator"]
  pub unsafe fn set_combat_type_indicator(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::COMBAT_TYPE_INDICATOR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudStringArray {
  #[doc = "source-name: CpIndicator"]
  pub const CP_INDICATOR_OFFSET: usize = 40;
  #[doc = "source-name: CpIndicator"]
  pub unsafe fn cp_indicator(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CP_INDICATOR_OFFSET).cast())
  }
  #[doc = "source-name: CpIndicator"]
  pub unsafe fn set_cp_indicator(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CP_INDICATOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudStringArray {
  #[doc = "source-name: ExpBarText"]
  pub const EXP_BAR_TEXT_OFFSET: usize = 552;
  #[doc = "source-name: ExpBarText"]
  pub unsafe fn exp_bar_text(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXP_BAR_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: ExpBarText"]
  pub unsafe fn set_exp_bar_text(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EXP_BAR_TEXT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudStringArray {
  #[doc = "source-name: GpIndicator"]
  pub const GP_INDICATOR_OFFSET: usize = 24;
  #[doc = "source-name: GpIndicator"]
  pub unsafe fn gp_indicator(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GP_INDICATOR_OFFSET).cast())
  }
  #[doc = "source-name: GpIndicator"]
  pub unsafe fn set_gp_indicator(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GP_INDICATOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudStringArray {
  #[doc = "source-name: HpIndicator"]
  pub const HP_INDICATOR_OFFSET: usize = 16;
  #[doc = "source-name: HpIndicator"]
  pub unsafe fn hp_indicator(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HP_INDICATOR_OFFSET).cast())
  }
  #[doc = "source-name: HpIndicator"]
  pub unsafe fn set_hp_indicator(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HP_INDICATOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudStringArray {
  #[doc = "source-name: JobName"]
  pub const JOB_NAME_OFFSET: usize = 536;
  #[doc = "source-name: JobName"]
  pub unsafe fn job_name(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_NAME_OFFSET).cast())
  }
  #[doc = "source-name: JobName"]
  pub unsafe fn set_job_name(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JOB_NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudStringArray {
  #[doc = "source-name: LocalPlayerName"]
  pub const LOCAL_PLAYER_NAME_OFFSET: usize = 0;
  #[doc = "source-name: LocalPlayerName"]
  pub unsafe fn local_player_name(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOCAL_PLAYER_NAME_OFFSET).cast())
  }
  #[doc = "source-name: LocalPlayerName"]
  pub unsafe fn set_local_player_name(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LOCAL_PLAYER_NAME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudStringArray {
  #[doc = "source-name: MpIndicator"]
  pub const MP_INDICATOR_OFFSET: usize = 8;
  #[doc = "source-name: MpIndicator"]
  pub unsafe fn mp_indicator(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MP_INDICATOR_OFFSET).cast())
  }
  #[doc = "source-name: MpIndicator"]
  pub unsafe fn set_mp_indicator(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MP_INDICATOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudStringArray {
  #[doc = "source-name: TpIndicator"]
  pub const TP_INDICATOR_OFFSET: usize = 32;
  #[doc = "source-name: TpIndicator"]
  pub unsafe fn tp_indicator(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TP_INDICATOR_OFFSET).cast())
  }
  #[doc = "source-name: TpIndicator"]
  pub unsafe fn set_tp_indicator(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TP_INDICATOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudStringArray {
  #[doc = "source-name: Unk6"]
  pub const UNK6_OFFSET: usize = 48;
  #[doc = "source-name: Unk6"]
  pub unsafe fn unk6(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK6_OFFSET).cast())
  }
  #[doc = "source-name: Unk6"]
  pub unsafe fn set_unk6(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK6_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudStringArray {
  #[doc = "source-name: Unk68"]
  pub const UNK68_OFFSET: usize = 544;
  #[doc = "source-name: Unk68"]
  pub unsafe fn unk68(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK68_OFFSET).cast())
  }
  #[doc = "source-name: Unk68"]
  pub unsafe fn set_unk68(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK68_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudStringArray {
  #[doc = "source-name: Unk70"]
  pub const UNK70_OFFSET: usize = 560;
  #[doc = "source-name: Unk70"]
  pub unsafe fn unk70(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK70_OFFSET).cast())
  }
  #[doc = "source-name: Unk70"]
  pub unsafe fn set_unk70(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK70_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudStringArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [*const core::ffi::c_char; 72] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [*const core::ffi::c_char; 72]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudStringArray {
  #[doc = "source-name: _statusTimesRemaining"]
  pub const _STATUS_TIMES_REMAINING_OFFSET: usize = 56;
  #[doc = "source-name: _statusTimesRemaining"]
  pub unsafe fn _status_times_remaining(&self) -> [*const core::ffi::c_char; 30] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_STATUS_TIMES_REMAINING_OFFSET).cast())
  }
  #[doc = "source-name: _statusTimesRemaining"]
  pub unsafe fn set__status_times_remaining(&mut self, value: [*const core::ffi::c_char; 30]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_STATUS_TIMES_REMAINING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudStringArray {
  #[doc = "source-name: _statusTooltips"]
  pub const _STATUS_TOOLTIPS_OFFSET: usize = 296;
  #[doc = "source-name: _statusTooltips"]
  pub unsafe fn _status_tooltips(&self) -> [*const core::ffi::c_char; 30] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_STATUS_TOOLTIPS_OFFSET).cast())
  }
  #[doc = "source-name: _statusTooltips"]
  pub unsafe fn set__status_tooltips(&mut self, value: [*const core::ffi::c_char; 30]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_STATUS_TOOLTIPS_OFFSET).cast(),
      value
    );
  }
}
