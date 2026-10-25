// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GoldSaucerArcadeMachineEventHandler {
  pub __storage: [u8; 1416]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: AtkEventInterface"]
  pub const ATK_EVENT_INTERFACE_OFFSET: usize = 456;
  #[doc = "source-name: AtkEventInterface"]
  pub unsafe fn atk_event_interface(
    &self
  ) -> crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_EVENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AtkEventInterface"]
  pub unsafe fn set_atk_event_interface(
    &mut self,
    value: crate::native::component::gui::atk_module_interface_members::AtkEventInterface
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_EVENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: BalloonMessageId"]
  pub const BALLOON_MESSAGE_ID_OFFSET: usize = 1368;
  #[doc = "source-name: BalloonMessageId"]
  pub unsafe fn balloon_message_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BALLOON_MESSAGE_ID_OFFSET).cast())
  }
  #[doc = "source-name: BalloonMessageId"]
  pub unsafe fn set_balloon_message_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BALLOON_MESSAGE_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: BalloonOffsetX"]
  pub const BALLOON_OFFSET_X_OFFSET: usize = 1398;
  #[doc = "source-name: BalloonOffsetX"]
  pub unsafe fn balloon_offset_x(&self) -> i8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BALLOON_OFFSET_X_OFFSET).cast())
  }
  #[doc = "source-name: BalloonOffsetX"]
  pub unsafe fn set_balloon_offset_x(&mut self, value: i8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BALLOON_OFFSET_X_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: BalloonOffsetY"]
  pub const BALLOON_OFFSET_Y_OFFSET: usize = 1399;
  #[doc = "source-name: BalloonOffsetY"]
  pub unsafe fn balloon_offset_y(&self) -> i8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BALLOON_OFFSET_Y_OFFSET).cast())
  }
  #[doc = "source-name: BalloonOffsetY"]
  pub unsafe fn set_balloon_offset_y(&mut self, value: i8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BALLOON_OFFSET_Y_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: BalloonOffsetZ"]
  pub const BALLOON_OFFSET_Z_OFFSET: usize = 1400;
  #[doc = "source-name: BalloonOffsetZ"]
  pub unsafe fn balloon_offset_z(&self) -> i8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BALLOON_OFFSET_Z_OFFSET).cast())
  }
  #[doc = "source-name: BalloonOffsetZ"]
  pub unsafe fn set_balloon_offset_z(&mut self, value: i8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BALLOON_OFFSET_Z_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: CurrentDescription"]
  pub const CURRENT_DESCRIPTION_OFFSET: usize = 1032;
  #[doc = "source-name: CurrentDescription"]
  pub unsafe fn current_description(&self) -> *mut crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_DESCRIPTION_OFFSET).cast())
  }
  #[doc = "source-name: CurrentDescription"]
  pub unsafe fn set_current_description(&mut self, value: *mut crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_DESCRIPTION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: CurrentPayout"]
  pub const CURRENT_PAYOUT_OFFSET: usize = 1376;
  #[doc = "source-name: CurrentPayout"]
  pub unsafe fn current_payout(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_PAYOUT_OFFSET).cast())
  }
  #[doc = "source-name: CurrentPayout"]
  pub unsafe fn set_current_payout(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_PAYOUT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: CurrentRound"]
  pub const CURRENT_ROUND_OFFSET: usize = 1405;
  #[doc = "source-name: CurrentRound"]
  pub unsafe fn current_round(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_ROUND_OFFSET).cast())
  }
  #[doc = "source-name: CurrentRound"]
  pub unsafe fn set_current_round(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_ROUND_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: Description"]
  pub const DESCRIPTION_OFFSET: usize = 1144;
  #[doc = "source-name: Description"]
  pub unsafe fn description(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DESCRIPTION_OFFSET).cast())
  }
  #[doc = "source-name: Description"]
  pub unsafe fn set_description(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DESCRIPTION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: DirectorTodos"]
  pub const DIRECTOR_TODOS_OFFSET: usize = 760;
  #[doc = "source-name: DirectorTodos"]
  pub unsafe fn director_todos(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_directortodo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIRECTOR_TODOS_OFFSET).cast())
  }
  #[doc = "source-name: DirectorTodos"]
  pub unsafe fn set_director_todos(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_directortodo
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DIRECTOR_TODOS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: EndTimestamp"]
  pub const END_TIMESTAMP_OFFSET: usize = 1360;
  #[doc = "source-name: EndTimestamp"]
  pub unsafe fn end_timestamp(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::END_TIMESTAMP_OFFSET).cast())
  }
  #[doc = "source-name: EndTimestamp"]
  pub unsafe fn set_end_timestamp(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::END_TIMESTAMP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: EntryFee"]
  pub const ENTRY_FEE_OFFSET: usize = 1390;
  #[doc = "source-name: EntryFee"]
  pub unsafe fn entry_fee(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENTRY_FEE_OFFSET).cast())
  }
  #[doc = "source-name: EntryFee"]
  pub unsafe fn set_entry_fee(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ENTRY_FEE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: EventContext"]
  pub const EVENT_CONTEXT_OFFSET: usize = 472;
  #[doc = "source-name: EventContext"]
  pub unsafe fn event_context(
    &self
  ) -> crate::native::client::game::event::gold_saucer_event_handler_members::EventContext {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_CONTEXT_OFFSET).cast())
  }
  #[doc = "source-name: EventContext"]
  pub unsafe fn set_event_context(
    &mut self,
    value: crate::native::client::game::event::gold_saucer_event_handler_members::EventContext
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EVENT_CONTEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: ExcelSheetWaiter"]
  pub const EXCEL_SHEET_WAITER_OFFSET: usize = 832;
  #[doc = "source-name: ExcelSheetWaiter"]
  pub unsafe fn excel_sheet_waiter(
    &self
  ) -> crate::native::client::game::event::gold_saucer_arcade_machine_event_handler_members::SheetWaiter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXCEL_SHEET_WAITER_OFFSET).cast())
  }
  #[doc = "source-name: ExcelSheetWaiter"]
  pub unsafe fn set_excel_sheet_waiter(
    &mut self,
    value: crate::native::client::game::event::gold_saucer_arcade_machine_event_handler_members::SheetWaiter
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EXCEL_SHEET_WAITER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: FailImageId"]
  pub const FAIL_IMAGE_ID_OFFSET: usize = 1372;
  #[doc = "source-name: FailImageId"]
  pub unsafe fn fail_image_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FAIL_IMAGE_ID_OFFSET).cast())
  }
  #[doc = "source-name: FailImageId"]
  pub unsafe fn set_fail_image_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FAIL_IMAGE_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: Flags"]
  pub const FLAGS_OFFSET: usize = 1408;
  #[doc = "source-name: Flags"]
  pub unsafe fn flags(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: Flags"]
  pub unsafe fn set_flags(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: GoldSaucerEventHandler"]
  pub const GOLD_SAUCER_EVENT_HANDLER_OFFSET: usize = 0;
  #[doc = "source-name: GoldSaucerEventHandler"]
  pub unsafe fn gold_saucer_event_handler(&self) -> crate::native::client::game::event::GoldSaucerEventHandler {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::GOLD_SAUCER_EVENT_HANDLER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: GoldSaucerEventHandler"]
  pub unsafe fn set_gold_saucer_event_handler(
    &mut self,
    value: crate::native::client::game::event::GoldSaucerEventHandler
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GOLD_SAUCER_EVENT_HANDLER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: HasMultipleRounds"]
  pub const HAS_MULTIPLE_ROUNDS_OFFSET: usize = 1392;
  #[doc = "source-name: HasMultipleRounds"]
  pub unsafe fn has_multiple_rounds(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HAS_MULTIPLE_ROUNDS_OFFSET).cast())
  }
  #[doc = "source-name: HasMultipleRounds"]
  pub unsafe fn set_has_multiple_rounds(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HAS_MULTIPLE_ROUNDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: LogMessageId"]
  pub const LOG_MESSAGE_ID_OFFSET: usize = 1384;
  #[doc = "source-name: LogMessageId"]
  pub unsafe fn log_message_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOG_MESSAGE_ID_OFFSET).cast())
  }
  #[doc = "source-name: LogMessageId"]
  pub unsafe fn set_log_message_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LOG_MESSAGE_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: MachineType"]
  pub const MACHINE_TYPE_OFFSET: usize = 1393;
  #[doc = "source-name: MachineType"]
  pub unsafe fn machine_type(&self) -> crate::native::client::game::event::GoldSaucerArcadeMachineType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MACHINE_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: MachineType"]
  pub unsafe fn set_machine_type(&mut self, value: crate::native::client::game::event::GoldSaucerArcadeMachineType) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MACHINE_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: MaxProgress"]
  pub const MAX_PROGRESS_OFFSET: usize = 1402;
  #[doc = "source-name: MaxProgress"]
  pub unsafe fn max_progress(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_PROGRESS_OFFSET).cast())
  }
  #[doc = "source-name: MaxProgress"]
  pub unsafe fn set_max_progress(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_PROGRESS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: Name"]
  pub const NAME_OFFSET: usize = 928;
  #[doc = "source-name: Name"]
  pub unsafe fn name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NAME_OFFSET).cast())
  }
  #[doc = "source-name: Name"]
  pub unsafe fn set_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: PausedTimeRemaining"]
  pub const PAUSED_TIME_REMAINING_OFFSET: usize = 1364;
  #[doc = "source-name: PausedTimeRemaining"]
  pub unsafe fn paused_time_remaining(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PAUSED_TIME_REMAINING_OFFSET).cast())
  }
  #[doc = "source-name: PausedTimeRemaining"]
  pub unsafe fn set_paused_time_remaining(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PAUSED_TIME_REMAINING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: PayoutExplanation"]
  pub const PAYOUT_EXPLANATION_OFFSET: usize = 1040;
  #[doc = "source-name: PayoutExplanation"]
  pub unsafe fn payout_explanation(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PAYOUT_EXPLANATION_OFFSET).cast())
  }
  #[doc = "source-name: PayoutExplanation"]
  pub unsafe fn set_payout_explanation(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PAYOUT_EXPLANATION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: PlayerOffsetX"]
  pub const PLAYER_OFFSET_X_OFFSET: usize = 1394;
  #[doc = "source-name: PlayerOffsetX"]
  pub unsafe fn player_offset_x(&self) -> i8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PLAYER_OFFSET_X_OFFSET).cast())
  }
  #[doc = "source-name: PlayerOffsetX"]
  pub unsafe fn set_player_offset_x(&mut self, value: i8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PLAYER_OFFSET_X_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: PlayerOffsetY"]
  pub const PLAYER_OFFSET_Y_OFFSET: usize = 1395;
  #[doc = "source-name: PlayerOffsetY"]
  pub unsafe fn player_offset_y(&self) -> i8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PLAYER_OFFSET_Y_OFFSET).cast())
  }
  #[doc = "source-name: PlayerOffsetY"]
  pub unsafe fn set_player_offset_y(&mut self, value: i8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PLAYER_OFFSET_Y_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: PlayerOffsetZ"]
  pub const PLAYER_OFFSET_Z_OFFSET: usize = 1396;
  #[doc = "source-name: PlayerOffsetZ"]
  pub unsafe fn player_offset_z(&self) -> i8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PLAYER_OFFSET_Z_OFFSET).cast())
  }
  #[doc = "source-name: PlayerOffsetZ"]
  pub unsafe fn set_player_offset_z(&mut self, value: i8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PLAYER_OFFSET_Z_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: PotentialPayout"]
  pub const POTENTIAL_PAYOUT_OFFSET: usize = 1380;
  #[doc = "source-name: PotentialPayout"]
  pub unsafe fn potential_payout(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POTENTIAL_PAYOUT_OFFSET).cast())
  }
  #[doc = "source-name: PotentialPayout"]
  pub unsafe fn set_potential_payout(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::POTENTIAL_PAYOUT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: Progress"]
  pub const PROGRESS_OFFSET: usize = 1388;
  #[doc = "source-name: Progress"]
  pub unsafe fn progress(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PROGRESS_OFFSET).cast())
  }
  #[doc = "source-name: Progress"]
  pub unsafe fn set_progress(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PROGRESS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: ResultUpdateDelayTenths"]
  pub const RESULT_UPDATE_DELAY_TENTHS_OFFSET: usize = 1397;
  #[doc = "source-name: ResultUpdateDelayTenths"]
  pub unsafe fn result_update_delay_tenths(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::RESULT_UPDATE_DELAY_TENTHS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ResultUpdateDelayTenths"]
  pub unsafe fn set_result_update_delay_tenths(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RESULT_UPDATE_DELAY_TENTHS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: RoundCount"]
  pub const ROUND_COUNT_OFFSET: usize = 1404;
  #[doc = "source-name: RoundCount"]
  pub unsafe fn round_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROUND_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: RoundCount"]
  pub unsafe fn set_round_count(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ROUND_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: RoundTransitionDelayTenths"]
  pub const ROUND_TRANSITION_DELAY_TENTHS_OFFSET: usize = 1401;
  #[doc = "source-name: RoundTransitionDelayTenths"]
  pub unsafe fn round_transition_delay_tenths(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ROUND_TRANSITION_DELAY_TENTHS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RoundTransitionDelayTenths"]
  pub unsafe fn set_round_transition_delay_tenths(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ROUND_TRANSITION_DELAY_TENTHS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: RoundsPlayed"]
  pub const ROUNDS_PLAYED_OFFSET: usize = 1403;
  #[doc = "source-name: RoundsPlayed"]
  pub unsafe fn rounds_played(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROUNDS_PLAYED_OFFSET).cast())
  }
  #[doc = "source-name: RoundsPlayed"]
  pub unsafe fn set_rounds_played(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ROUNDS_PLAYED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: StartActionTimelineId"]
  pub const START_ACTION_TIMELINE_ID_OFFSET: usize = 792;
  #[doc = "source-name: StartActionTimelineId"]
  pub unsafe fn start_action_timeline_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::START_ACTION_TIMELINE_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: StartActionTimelineId"]
  pub unsafe fn set_start_action_timeline_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::START_ACTION_TIMELINE_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: State"]
  pub const STATE_OFFSET: usize = 784;
  #[doc = "source-name: State"]
  pub unsafe fn state(&self) -> crate::native::client::game::event::GoldSaucerArcadeMachineState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATE_OFFSET).cast())
  }
  #[doc = "source-name: State"]
  pub unsafe fn set_state(&mut self, value: crate::native::client::game::event::GoldSaucerArcadeMachineState) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: TimeLimit"]
  pub const TIME_LIMIT_OFFSET: usize = 1356;
  #[doc = "source-name: TimeLimit"]
  pub unsafe fn time_limit(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TIME_LIMIT_OFFSET).cast())
  }
  #[doc = "source-name: TimeLimit"]
  pub unsafe fn set_time_limit(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TIME_LIMIT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: TimeoutSeconds"]
  pub const TIMEOUT_SECONDS_OFFSET: usize = 1352;
  #[doc = "source-name: TimeoutSeconds"]
  pub unsafe fn timeout_seconds(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TIMEOUT_SECONDS_OFFSET).cast())
  }
  #[doc = "source-name: TimeoutSeconds"]
  pub unsafe fn set_timeout_seconds(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TIMEOUT_SECONDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: TotalPayoutText"]
  pub const TOTAL_PAYOUT_TEXT_OFFSET: usize = 1248;
  #[doc = "source-name: TotalPayoutText"]
  pub unsafe fn total_payout_text(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TOTAL_PAYOUT_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: TotalPayoutText"]
  pub unsafe fn set_total_payout_text(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TOTAL_PAYOUT_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: UIState"]
  pub const UI_STATE_OFFSET: usize = 788;
  #[doc = "source-name: UIState"]
  pub unsafe fn ui_state(&self) -> crate::native::client::game::event::GoldSaucerArcadeMachineUIState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UI_STATE_OFFSET).cast())
  }
  #[doc = "source-name: UIState"]
  pub unsafe fn set_ui_state(&mut self, value: crate::native::client::game::event::GoldSaucerArcadeMachineUIState) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UI_STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: Unk1D0"]
  pub const UNK1D0_OFFSET: usize = 464;
  #[doc = "source-name: Unk1D0"]
  pub unsafe fn unk1d0(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK1D0_OFFSET).cast())
  }
  #[doc = "source-name: Unk1D0"]
  pub unsafe fn set_unk1d0(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK1D0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::game::event::gold_saucer_arcade_machine_event_handler_members::GoldSaucerArcadeMachineEventHandlerVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::event::gold_saucer_arcade_machine_event_handler_members::GoldSaucerArcadeMachineEventHandlerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: _eventSceneTaskIDs"]
  pub const _EVENT_SCENE_TASK_I_DS_OFFSET: usize = 744;
  #[doc = "source-name: _eventSceneTaskIDs"]
  pub unsafe fn _event_scene_task_i_ds(&self) -> [u32; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_EVENT_SCENE_TASK_I_DS_OFFSET).cast())
  }
  #[doc = "source-name: _eventSceneTaskIDs"]
  pub unsafe fn set__event_scene_task_i_ds(&mut self, value: [u32; 4]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_EVENT_SCENE_TASK_I_DS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: _resultPresentations"]
  pub const _RESULT_PRESENTATIONS_OFFSET: usize = 796;
  #[doc = "source-name: _resultPresentations"]
  pub unsafe fn _result_presentations(
    &self
  ) -> [crate::native::client::game::event::gold_saucer_arcade_machine_event_handler_members::ResultPresentation; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_RESULT_PRESENTATIONS_OFFSET).cast())
  }
  #[doc = "source-name: _resultPresentations"]
  pub unsafe fn set__result_presentations(
    &mut self,
    value: [crate::native::client::game::event::gold_saucer_arcade_machine_event_handler_members::ResultPresentation;
      4]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_RESULT_PRESENTATIONS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: GoldSaucerEventHandler.Context"]
  pub const BASE_GOLD_SAUCER_EVENT_HANDLER_CONTEXT_OFFSET: usize = 440;
  #[doc = "source-name: GoldSaucerEventHandler.Context"]
  pub unsafe fn base_gold_saucer_event_handler_context_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::gold_saucer_event_handler_members::EventContext {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_EVENT_HANDLER_CONTEXT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: GoldSaucerEventHandler.ContextScene"]
  pub const BASE_GOLD_SAUCER_EVENT_HANDLER_CONTEXT_SCENE_OFFSET: usize = 448;
  #[doc = "source-name: GoldSaucerEventHandler.ContextScene"]
  pub unsafe fn base_gold_saucer_event_handler_context_scene_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_EVENT_HANDLER_CONTEXT_SCENE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: GoldSaucerEventHandler.CustomDefineSheet"]
  pub const BASE_GOLD_SAUCER_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_OFFSET: usize = 192;
  #[doc = "source-name: GoldSaucerEventHandler.CustomDefineSheet"]
  pub unsafe fn base_gold_saucer_event_handler_custom_define_sheet_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: GoldSaucerEventHandler.CustomDefineSheetName"]
  pub const BASE_GOLD_SAUCER_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_NAME_OFFSET: usize = 200;
  #[doc = "source-name: GoldSaucerEventHandler.CustomDefineSheetName"]
  pub unsafe fn base_gold_saucer_event_handler_custom_define_sheet_name_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: GoldSaucerEventHandler.CustomDefineSheetRowCount"]
  pub const BASE_GOLD_SAUCER_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET: usize = 328;
  #[doc = "source-name: GoldSaucerEventHandler.CustomDefineSheetRowCount"]
  pub unsafe fn base_gold_saucer_event_handler_custom_define_sheet_row_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: GoldSaucerEventHandler.CustomDefineSheetWaiter"]
  pub const BASE_GOLD_SAUCER_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_WAITER_OFFSET: usize = 184;
  #[doc = "source-name: GoldSaucerEventHandler.CustomDefineSheetWaiter"]
  pub unsafe fn base_gold_saucer_event_handler_custom_define_sheet_waiter_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_WAITER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: GoldSaucerEventHandler.EventGameObject"]
  pub const BASE_GOLD_SAUCER_EVENT_HANDLER_EVENT_GAME_OBJECT_OFFSET: usize = 112;
  #[doc = "source-name: GoldSaucerEventHandler.EventGameObject"]
  pub unsafe fn base_gold_saucer_event_handler_event_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_EVENT_HANDLER_EVENT_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: GoldSaucerEventHandler.EventHandler"]
  pub const BASE_GOLD_SAUCER_EVENT_HANDLER_EVENT_HANDLER_OFFSET: usize = 0;
  #[doc = "source-name: GoldSaucerEventHandler.EventHandler"]
  pub unsafe fn base_gold_saucer_event_handler_event_handler_ptr(
    &self
  ) -> *const crate::native::client::game::event::EventHandler {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_EVENT_HANDLER_EVENT_HANDLER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: GoldSaucerEventHandler.EventObjects"]
  pub const BASE_GOLD_SAUCER_EVENT_HANDLER_EVENT_OBJECTS_OFFSET: usize = 8;
  #[doc = "source-name: GoldSaucerEventHandler.EventObjects"]  pub unsafe fn base_gold_saucer_event_handler_event_objects_ptr(&self) -> *const crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject{
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_EVENT_HANDLER_EVENT_OBJECTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: GoldSaucerEventHandler.EventParam"]
  pub const BASE_GOLD_SAUCER_EVENT_HANDLER_EVENT_PARAM_OFFSET: usize = 104;
  #[doc = "source-name: GoldSaucerEventHandler.EventParam"]
  pub unsafe fn base_gold_saucer_event_handler_event_param_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_EVENT_HANDLER_EVENT_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: GoldSaucerEventHandler.EventSceneModule"]
  pub const BASE_GOLD_SAUCER_EVENT_HANDLER_EVENT_SCENE_MODULE_OFFSET: usize = 24;
  #[doc = "source-name: GoldSaucerEventHandler.EventSceneModule"]
  pub unsafe fn base_gold_saucer_event_handler_event_scene_module_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventSceneModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_EVENT_HANDLER_EVENT_SCENE_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: GoldSaucerEventHandler.EventType"]
  pub const BASE_GOLD_SAUCER_EVENT_HANDLER_EVENT_TYPE_OFFSET: usize = 100;
  #[doc = "source-name: GoldSaucerEventHandler.EventType"]
  pub unsafe fn base_gold_saucer_event_handler_event_type_ptr(
    &self
  ) -> *const crate::native::client::game::event::EventType {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_EVENT_HANDLER_EVENT_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: GoldSaucerEventHandler.IconId"]
  pub const BASE_GOLD_SAUCER_EVENT_HANDLER_ICON_ID_OFFSET: usize = 92;
  #[doc = "source-name: GoldSaucerEventHandler.IconId"]
  pub unsafe fn base_gold_saucer_event_handler_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_EVENT_HANDLER_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: GoldSaucerEventHandler.Info"]
  pub const BASE_GOLD_SAUCER_EVENT_HANDLER_INFO_OFFSET: usize = 32;
  #[doc = "source-name: GoldSaucerEventHandler.Info"]
  pub unsafe fn base_gold_saucer_event_handler_info_ptr(
    &self
  ) -> *const crate::native::client::game::event::EventHandlerInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_EVENT_HANDLER_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: GoldSaucerEventHandler.LuaStatus"]
  pub const BASE_GOLD_SAUCER_EVENT_HANDLER_LUA_STATUS_OFFSET: usize = 148;
  #[doc = "source-name: GoldSaucerEventHandler.LuaStatus"]
  pub unsafe fn base_gold_saucer_event_handler_lua_status_ptr(&self) -> *const crate::native::common::lua::LuaStatus {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_EVENT_HANDLER_LUA_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: GoldSaucerEventHandler.Scene"]
  pub const BASE_GOLD_SAUCER_EVENT_HANDLER_SCENE_OFFSET: usize = 120;
  #[doc = "source-name: GoldSaucerEventHandler.Scene"]
  pub unsafe fn base_gold_saucer_event_handler_scene_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_EVENT_HANDLER_SCENE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: GoldSaucerEventHandler.SceneFlags"]
  pub const BASE_GOLD_SAUCER_EVENT_HANDLER_SCENE_FLAGS_OFFSET: usize = 136;
  #[doc = "source-name: GoldSaucerEventHandler.SceneFlags"]
  pub unsafe fn base_gold_saucer_event_handler_scene_flags_ptr(
    &self
  ) -> *const crate::native::client::game::event::SceneFlag {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_EVENT_HANDLER_SCENE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: GoldSaucerEventHandler.SceneGameObject"]
  pub const BASE_GOLD_SAUCER_EVENT_HANDLER_SCENE_GAME_OBJECT_OFFSET: usize = 128;
  #[doc = "source-name: GoldSaucerEventHandler.SceneGameObject"]
  pub unsafe fn base_gold_saucer_event_handler_scene_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_EVENT_HANDLER_SCENE_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: GoldSaucerEventHandler.VirtualTable"]
  pub const BASE_GOLD_SAUCER_EVENT_HANDLER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: GoldSaucerEventHandler.VirtualTable"]  pub unsafe fn base_gold_saucer_event_handler_virtual_table_ptr(&self) -> *const *mut crate::native::client::game::event::gold_saucer_event_handler_members::GoldSaucerEventHandlerVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_EVENT_HANDLER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineEventHandler {
  #[doc = "source-name: AtkEventInterface.VirtualTable"]
  pub const BASE_ATK_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 456;
  #[doc = "source-name: AtkEventInterface.VirtualTable"]  pub unsafe fn base_atk_event_interface_virtual_table_ptr(&self) -> *const *mut crate::native::component::gui::atk_module_interface_members::atk_event_interface_members::AtkEventInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GoldSaucerArcadeMachineState(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineState {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineState {
  #[doc = "source-name: Playing"]
  pub const PLAYING: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineState {
  #[doc = "source-name: Ready"]
  pub const READY: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineState {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GoldSaucerArcadeMachineType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineType {
  #[doc = "source-name: CrystalTowerStriker"]
  pub const CRYSTAL_TOWER_STRIKER: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineType {
  #[doc = "source-name: CuffACur"]
  pub const CUFF_A_CUR: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineType {
  #[doc = "source-name: MonsterToss"]
  pub const MONSTER_TOSS: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineType {
  #[doc = "source-name: MooglesPaw"]
  pub const MOOGLES_PAW: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineType {
  #[doc = "source-name: OutOnALimb"]
  pub const OUT_ON_A_LIMB: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineType {
  #[doc = "source-name: TheFinerMiner"]
  pub const THE_FINER_MINER: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineType {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GoldSaucerArcadeMachineUIState(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineUIState {
  #[doc = "source-name: Closed"]
  pub const CLOSED: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineUIState {
  #[doc = "source-name: Open"]
  pub const OPEN: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineUIState {
  #[doc = "source-name: Playing"]
  pub const PLAYING: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerArcadeMachineUIState {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// source-name: BeginAgentGame
  /// Generated native callable for BeginAgentGame.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn begin_agent_game_520fe61583<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_520fe615836c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// source-name: ClearEventSceneTasks
  /// Generated native callable for ClearEventSceneTasks.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn clear_event_scene_tasks_b9ffa26db6<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b9ffa26db6b3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// source-name: CloseGameUI
  /// Generated native callable for CloseGameUI.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn close_game_ui_14b976f5c5<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_14b976f5c5f3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// source-name: Create
  /// Generated native callable for Create.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn create_e9d897577e<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    event_id: u16
  ) -> Result<
    *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
    crate::native::support::CallError
  > {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e9d897577ee6>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(u16) -> *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(event_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_0669650be9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    event_id: u16
  ) -> Result<
    *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
    crate::native::support::CallError
  > {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0669650be9c9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16) -> *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, event_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// source-name: FinalizeGame
  /// Generated native callable for FinalizeGame.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn finalize_game_d8b81c61b4<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d8b81c61b468>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// source-name: Finalizer
  /// Generated native callable for Finalizer.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn finalizer_42eed877e8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_42eed877e83c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// source-name: GetOrCreateDirectorTodo
  /// Generated native callable for GetOrCreateDirectorTodo.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_or_create_director_todo_96d24e94b4<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    todo_id: u32
  ) -> Result<*mut crate::native::client::game::event::DirectorTodo, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_96d24e94b48f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32
      )
        -> *mut crate::native::client::game::event::DirectorTodo =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, todo_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// source-name: OnExcelSheetLoaded
  /// Generated native callable for OnExcelSheetLoaded.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn on_excel_sheet_loaded_af538eaf16<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    loaded_sheet: *mut core::ffi::c_void,
    rows: *mut *mut *mut core::ffi::c_void,
    row_count: u64
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_af538eaf1606>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut core::ffi::c_void,
        *mut *mut *mut core::ffi::c_void,
        u64
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, loaded_sheet, rows, row_count) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// source-name: OpenGameUI
  /// Generated native callable for OpenGameUI.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_game_ui_725117c5fa<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_725117c5fa64>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// source-name: PauseTimer
  /// Generated native callable for PauseTimer.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn pause_timer_f9fbe61486<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f9fbe61486cb>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// source-name: PrepareNextRound
  /// Generated native callable for PrepareNextRound.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn prepare_next_round_7b9fcaaaf7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7b9fcaaaf70b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// source-name: ResetAgentAndSharedTimelines
  /// Generated native callable for ResetAgentAndSharedTimelines.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn reset_agent_and_shared_timelines_dd358180bb<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_dd358180bbf7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// source-name: ResetAgentStatesExcept
  /// Generated native callable for ResetAgentStatesExcept.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn reset_agent_states_except_2737afe781<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    state: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2737afe781dd>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, state) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// source-name: SendAgentPhaseMessage
  /// Generated native callable for SendAgentPhaseMessage.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn send_agent_phase_message_56c903f59c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    phase: i32,
    value0: i32,
    value1: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_56c903f59c2f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, i32, i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, phase, value0, value1) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// source-name: SendAgentResultUpdate
  /// Generated native callable for SendAgentResultUpdate.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn send_agent_result_update_21eeec6e22<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    result0: i32,
    result1: i32,
    result2: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_21eeec6e2289>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, i32, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, result0, result1, result2) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// source-name: SendMachineAction
  /// Generated native callable for SendMachineAction.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn send_machine_action_a049b4c4a6<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    action: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a049b4c4a6db>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, action) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// source-name: SetProgress
  /// Generated native callable for SetProgress.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_progress_6c93ebc24c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    progress: u16
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6c93ebc24ce7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, progress) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler {
  /// source-name: ShowBalloonMessage
  /// Generated native callable for ShowBalloonMessage.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn show_balloon_message_afefdd4067<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    balloon_message_id: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_afefdd4067a5>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, balloon_message_id) });
    }
  }
}