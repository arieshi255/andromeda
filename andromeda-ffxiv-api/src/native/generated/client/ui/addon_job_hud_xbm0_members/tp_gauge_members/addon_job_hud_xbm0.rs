// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Gauge {
  #[doc = "source-name: Parent"]
  pub parent: *mut crate::native::client::ui::addon_job_hud_xbm0_members::TPGauge,
  #[doc = "source-name: InstinctContainer"]
  pub instinct_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: InstinctImageContainer"]
  pub instinct_image_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: GaugeContainer"]
  pub gauge_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: GaugeImageContainer"]
  pub gauge_image_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: _instinctComponentBases"]
  pub _instinct_component_bases:
    [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 3],
  #[doc = "source-name: TPGaugeBar"]
  pub tp_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  #[doc = "source-name: TPText"]
  pub tp_text: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  #[doc = "source-name: InstinctGlowContainer"]
  pub instinct_glow_container: *mut crate::native::component::gui::AtkResNode,
  pub __tail: [u8; 16]
}
