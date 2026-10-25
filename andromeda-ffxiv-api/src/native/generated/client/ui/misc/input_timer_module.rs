// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InputTimerModule {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: UIModule"]
  pub ui_module: *mut crate::native::client::ui::UIModule,
  #[doc = "source-name: AfkTimer"]
  pub afk_timer: f32,
  #[doc = "source-name: ContentInputTimer"]
  pub content_input_timer: f32,
  #[doc = "source-name: InputTimer"]
  pub input_timer: f32,
  #[doc = "source-name: Unk1C"]
  pub unk1c: f32,
  #[doc = "source-name: AutoAfkTimeLimit"]
  pub auto_afk_time_limit: f32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: InstanceContentAfkTimeLimit"]
  pub instance_content_afk_time_limit: f32,
  #[doc = "source-name: PvpAfkTimeLimit"]
  pub pvp_afk_time_limit: f32,
  #[doc = "source-name: MjiAfkTimeLimit"]
  pub mji_afk_time_limit: f32,
  pub __pad_2: [u8; 4],
  #[doc = "source-name: AfkTimeLimit"]
  pub afk_time_limit: f32,
  #[doc = "source-name: Status"]
  pub status: i32,
  pub __pad_3: [u8; 2],
  #[doc = "source-name: TerritoryTypeId"]
  pub territory_type_id: u16,
  #[doc = "source-name: NoviceNetworkAfkTimeLimit"]
  pub novice_network_afk_time_limit: f32,
  pub __pad_4: [u8; 4],
  #[doc = "source-name: LeftStickX"]
  pub left_stick_x: i32,
  #[doc = "source-name: LeftStickY"]
  pub left_stick_y: i32,
  #[doc = "source-name: RightStickX"]
  pub right_stick_x: i32,
  #[doc = "source-name: RightStickY"]
  pub right_stick_y: i32,
  #[doc = "source-name: _controllerInputTimers"]
  pub _controller_input_timers: [crate::native::client::ui::misc::input_timer_module_members::InputTimerData; 16],
  #[doc = "source-name: _mouseInputTimers"]
  pub _mouse_input_timers: [crate::native::client::ui::misc::input_timer_module_members::InputTimerData; 5],
  pub __tail: [u8; 4]
}
