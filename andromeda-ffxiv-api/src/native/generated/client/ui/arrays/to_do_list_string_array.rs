// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ToDoListStringArray {
  pub __storage: [u8; 1696]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ToDoListStringArray {
  #[doc = "source-name: ActiveDutyTitle"]
  pub const ACTIVE_DUTY_TITLE_OFFSET: usize = 1272;
  #[doc = "source-name: ActiveDutyTitle"]
  pub unsafe fn active_duty_title(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTIVE_DUTY_TITLE_OFFSET).cast())
  }
  #[doc = "source-name: ActiveDutyTitle"]
  pub unsafe fn set_active_duty_title(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ACTIVE_DUTY_TITLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ToDoListStringArray {
  #[doc = "source-name: DutyItemLabel"]
  pub const DUTY_ITEM_LABEL_OFFSET: usize = 1304;
  #[doc = "source-name: DutyItemLabel"]
  pub unsafe fn duty_item_label(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DUTY_ITEM_LABEL_OFFSET).cast())
  }
  #[doc = "source-name: DutyItemLabel"]
  pub unsafe fn set_duty_item_label(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DUTY_ITEM_LABEL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ToDoListStringArray {
  #[doc = "source-name: DutyItemTooltip"]
  pub const DUTY_ITEM_TOOLTIP_OFFSET: usize = 1312;
  #[doc = "source-name: DutyItemTooltip"]
  pub unsafe fn duty_item_tooltip(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DUTY_ITEM_TOOLTIP_OFFSET).cast())
  }
  #[doc = "source-name: DutyItemTooltip"]
  pub unsafe fn set_duty_item_tooltip(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DUTY_ITEM_TOOLTIP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ToDoListStringArray {
  #[doc = "source-name: DutyTimer"]
  pub const DUTY_TIMER_OFFSET: usize = 1296;
  #[doc = "source-name: DutyTimer"]
  pub unsafe fn duty_timer(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DUTY_TIMER_OFFSET).cast())
  }
  #[doc = "source-name: DutyTimer"]
  pub unsafe fn set_duty_timer(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DUTY_TIMER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ToDoListStringArray {
  #[doc = "source-name: DutyTitleText"]
  pub const DUTY_TITLE_TEXT_OFFSET: usize = 1680;
  #[doc = "source-name: DutyTitleText"]
  pub unsafe fn duty_title_text(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DUTY_TITLE_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: DutyTitleText"]
  pub unsafe fn set_duty_title_text(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DUTY_TITLE_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ToDoListStringArray {
  #[doc = "source-name: FateDetail"]
  pub const FATE_DETAIL_OFFSET: usize = 1488;
  #[doc = "source-name: FateDetail"]
  pub unsafe fn fate_detail(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FATE_DETAIL_OFFSET).cast())
  }
  #[doc = "source-name: FateDetail"]
  pub unsafe fn set_fate_detail(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FATE_DETAIL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ToDoListStringArray {
  #[doc = "source-name: FateLevel"]
  pub const FATE_LEVEL_OFFSET: usize = 1496;
  #[doc = "source-name: FateLevel"]
  pub unsafe fn fate_level(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FATE_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: FateLevel"]
  pub unsafe fn set_fate_level(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FATE_LEVEL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ToDoListStringArray {
  #[doc = "source-name: FateTimer"]
  pub const FATE_TIMER_OFFSET: usize = 1504;
  #[doc = "source-name: FateTimer"]
  pub unsafe fn fate_timer(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FATE_TIMER_OFFSET).cast())
  }
  #[doc = "source-name: FateTimer"]
  pub unsafe fn set_fate_timer(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FATE_TIMER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ToDoListStringArray {
  #[doc = "source-name: FateTitle"]
  pub const FATE_TITLE_OFFSET: usize = 1480;
  #[doc = "source-name: FateTitle"]
  pub unsafe fn fate_title(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FATE_TITLE_OFFSET).cast())
  }
  #[doc = "source-name: FateTitle"]
  pub unsafe fn set_fate_title(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FATE_TITLE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ToDoListStringArray {
  #[doc = "source-name: LeftOfDutyTimerAndIconText"]
  pub const LEFT_OF_DUTY_TIMER_AND_ICON_TEXT_OFFSET: usize = 1288;
  #[doc = "source-name: LeftOfDutyTimerAndIconText"]
  pub unsafe fn left_of_duty_timer_and_icon_text(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::LEFT_OF_DUTY_TIMER_AND_ICON_TEXT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: LeftOfDutyTimerAndIconText"]
  pub unsafe fn set_left_of_duty_timer_and_icon_text(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LEFT_OF_DUTY_TIMER_AND_ICON_TEXT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ToDoListStringArray {
  #[doc = "source-name: LeveDescription"]
  pub const LEVE_DESCRIPTION_OFFSET: usize = 1280;
  #[doc = "source-name: LeveDescription"]
  pub unsafe fn leve_description(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEVE_DESCRIPTION_OFFSET).cast())
  }
  #[doc = "source-name: LeveDescription"]
  pub unsafe fn set_leve_description(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LEVE_DESCRIPTION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ToDoListStringArray {
  #[doc = "source-name: LevelSyncButtonText"]
  pub const LEVEL_SYNC_BUTTON_TEXT_OFFSET: usize = 1512;
  #[doc = "source-name: LevelSyncButtonText"]
  pub unsafe fn level_sync_button_text(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEVEL_SYNC_BUTTON_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: LevelSyncButtonText"]
  pub unsafe fn set_level_sync_button_text(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LEVEL_SYNC_BUTTON_TEXT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ToDoListStringArray {
  #[doc = "source-name: ReadyingDutyText"]
  pub const READYING_DUTY_TEXT_OFFSET: usize = 1688;
  #[doc = "source-name: ReadyingDutyText"]
  pub unsafe fn readying_duty_text(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::READYING_DUTY_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: ReadyingDutyText"]
  pub unsafe fn set_readying_duty_text(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::READYING_DUTY_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ToDoListStringArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [*const core::ffi::c_char; 212] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [*const core::ffi::c_char; 212]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ToDoListStringArray {
  #[doc = "source-name: _dutyObjectives"]
  pub const _DUTY_OBJECTIVES_OFFSET: usize = 1320;
  #[doc = "source-name: _dutyObjectives"]
  pub unsafe fn _duty_objectives(&self) -> [*const core::ffi::c_char; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DUTY_OBJECTIVES_OFFSET).cast())
  }
  #[doc = "source-name: _dutyObjectives"]
  pub unsafe fn set__duty_objectives(&mut self, value: [*const core::ffi::c_char; 10]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_DUTY_OBJECTIVES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ToDoListStringArray {
  #[doc = "source-name: _dutyTimers"]
  pub const _DUTY_TIMERS_OFFSET: usize = 1400;
  #[doc = "source-name: _dutyTimers"]
  pub unsafe fn _duty_timers(&self) -> [*const core::ffi::c_char; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DUTY_TIMERS_OFFSET).cast())
  }
  #[doc = "source-name: _dutyTimers"]
  pub unsafe fn set__duty_timers(&mut self, value: [*const core::ffi::c_char; 10]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DUTY_TIMERS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ToDoListStringArray {
  #[doc = "source-name: _fateObjectives"]
  pub const _FATE_OBJECTIVES_OFFSET: usize = 1520;
  #[doc = "source-name: _fateObjectives"]
  pub unsafe fn _fate_objectives(&self) -> [*const core::ffi::c_char; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FATE_OBJECTIVES_OFFSET).cast())
  }
  #[doc = "source-name: _fateObjectives"]
  pub unsafe fn set__fate_objectives(&mut self, value: [*const core::ffi::c_char; 10]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_FATE_OBJECTIVES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ToDoListStringArray {
  #[doc = "source-name: _fateTimers"]
  pub const _FATE_TIMERS_OFFSET: usize = 1600;
  #[doc = "source-name: _fateTimers"]
  pub unsafe fn _fate_timers(&self) -> [*const core::ffi::c_char; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FATE_TIMERS_OFFSET).cast())
  }
  #[doc = "source-name: _fateTimers"]
  pub unsafe fn set__fate_timers(&mut self, value: [*const core::ffi::c_char; 10]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_FATE_TIMERS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ToDoListStringArray {
  #[doc = "source-name: _questStatusMessages"]
  pub const _QUEST_STATUS_MESSAGES_OFFSET: usize = 952;
  #[doc = "source-name: _questStatusMessages"]
  pub unsafe fn _quest_status_messages(&self) -> [*const core::ffi::c_char; 40] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_QUEST_STATUS_MESSAGES_OFFSET).cast())
  }
  #[doc = "source-name: _questStatusMessages"]
  pub unsafe fn set__quest_status_messages(&mut self, value: [*const core::ffi::c_char; 40]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_QUEST_STATUS_MESSAGES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ToDoListStringArray {
  #[doc = "source-name: _questTexts"]
  pub const _QUEST_TEXTS_OFFSET: usize = 72;
  #[doc = "source-name: _questTexts"]
  pub unsafe fn _quest_texts(&self) -> [*const core::ffi::c_char; 60] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_QUEST_TEXTS_OFFSET).cast())
  }
  #[doc = "source-name: _questTexts"]
  pub unsafe fn set__quest_texts(&mut self, value: [*const core::ffi::c_char; 60]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_QUEST_TEXTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ToDoListStringArray {
  #[doc = "source-name: _queueStatusMessages"]
  pub const _QUEUE_STATUS_MESSAGES_OFFSET: usize = 40;
  #[doc = "source-name: _queueStatusMessages"]
  pub unsafe fn _queue_status_messages(&self) -> [*const core::ffi::c_char; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_QUEUE_STATUS_MESSAGES_OFFSET).cast())
  }
  #[doc = "source-name: _queueStatusMessages"]
  pub unsafe fn set__queue_status_messages(&mut self, value: [*const core::ffi::c_char; 4]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_QUEUE_STATUS_MESSAGES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ToDoListStringArray {
  #[doc = "source-name: _queuedDuties"]
  pub const _QUEUED_DUTIES_OFFSET: usize = 0;
  #[doc = "source-name: _queuedDuties"]
  pub unsafe fn _queued_duties(&self) -> [*const core::ffi::c_char; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_QUEUED_DUTIES_OFFSET).cast())
  }
  #[doc = "source-name: _queuedDuties"]
  pub unsafe fn set__queued_duties(&mut self, value: [*const core::ffi::c_char; 5]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_QUEUED_DUTIES_OFFSET).cast(),
      value
    );
  }
}
