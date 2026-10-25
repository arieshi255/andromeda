// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkComponentTab {
  pub __storage: [u8; 360]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTab {
  #[doc = "source-name: AtkComponentRadioButton"]
  pub const ATK_COMPONENT_RADIO_BUTTON_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentRadioButton"]
  pub unsafe fn atk_component_radio_button(&self) -> crate::native::component::gui::AtkComponentRadioButton {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ATK_COMPONENT_RADIO_BUTTON_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AtkComponentRadioButton"]
  pub unsafe fn set_atk_component_radio_button(
    &mut self,
    value: crate::native::component::gui::AtkComponentRadioButton
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ATK_COMPONENT_RADIO_BUTTON_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTab {
  #[doc = "source-name: ButtonTextNodeX"]
  pub const BUTTON_TEXT_NODE_X_OFFSET: usize = 354;
  #[doc = "source-name: ButtonTextNodeX"]
  pub unsafe fn button_text_node_x(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BUTTON_TEXT_NODE_X_OFFSET).cast())
  }
  #[doc = "source-name: ButtonTextNodeX"]
  pub unsafe fn set_button_text_node_x(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BUTTON_TEXT_NODE_X_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTab {
  #[doc = "source-name: OwnerNodeWidth"]
  pub const OWNER_NODE_WIDTH_OFFSET: usize = 352;
  #[doc = "source-name: OwnerNodeWidth"]
  pub unsafe fn owner_node_width(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OWNER_NODE_WIDTH_OFFSET).cast())
  }
  #[doc = "source-name: OwnerNodeWidth"]
  pub unsafe fn set_owner_node_width(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::OWNER_NODE_WIDTH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTab {
  #[doc = "source-name: UnkString"]
  pub const UNK_STRING_OFFSET: usize = 248;
  #[doc = "source-name: UnkString"]
  pub unsafe fn unk_string(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_STRING_OFFSET).cast())
  }
  #[doc = "source-name: UnkString"]
  pub unsafe fn set_unk_string(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_STRING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTab {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::gui::atk_component_tab_members::AtkComponentTabVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_component_tab_members::AtkComponentTabVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTab {
  #[doc = "source-name: AtkComponentRadioButton.AlwaysFireButtonClickEvent"]
  pub const BASE_ATK_COMPONENT_RADIO_BUTTON_ALWAYS_FIRE_BUTTON_CLICK_EVENT_OFFSET: usize = 242;
  #[doc = "source-name: AtkComponentRadioButton.AlwaysFireButtonClickEvent"]
  pub unsafe fn base_atk_component_radio_button_always_fire_button_click_event_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_RADIO_BUTTON_ALWAYS_FIRE_BUTTON_CLICK_EVENT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTab {
  #[doc = "source-name: AtkComponentRadioButton.AtkComponentButton"]
  pub const BASE_ATK_COMPONENT_RADIO_BUTTON_ATK_COMPONENT_BUTTON_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentRadioButton.AtkComponentButton"]
  pub unsafe fn base_atk_component_radio_button_atk_component_button_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkComponentButton {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_RADIO_BUTTON_ATK_COMPONENT_BUTTON_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTab {
  #[doc = "source-name: AtkComponentRadioButton.AtkResNode"]
  pub const BASE_ATK_COMPONENT_RADIO_BUTTON_ATK_RES_NODE_OFFSET: usize = 160;
  #[doc = "source-name: AtkComponentRadioButton.AtkResNode"]
  pub unsafe fn base_atk_component_radio_button_atk_res_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_RADIO_BUTTON_ATK_RES_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTab {
  #[doc = "source-name: AtkComponentRadioButton.Bottom"]
  pub const BASE_ATK_COMPONENT_RADIO_BUTTON_BOTTOM_OFFSET: usize = 198;
  #[doc = "source-name: AtkComponentRadioButton.Bottom"]
  pub unsafe fn base_atk_component_radio_button_bottom_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_RADIO_BUTTON_BOTTOM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTab {
  #[doc = "source-name: AtkComponentRadioButton.ButtonBGNode"]
  pub const BASE_ATK_COMPONENT_RADIO_BUTTON_BUTTON_BG_NODE_OFFSET: usize = 208;
  #[doc = "source-name: AtkComponentRadioButton.ButtonBGNode"]
  pub unsafe fn base_atk_component_radio_button_button_bg_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_RADIO_BUTTON_BUTTON_BG_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTab {
  #[doc = "source-name: AtkComponentRadioButton.ButtonTextNode"]
  pub const BASE_ATK_COMPONENT_RADIO_BUTTON_BUTTON_TEXT_NODE_OFFSET: usize = 200;
  #[doc = "source-name: AtkComponentRadioButton.ButtonTextNode"]
  pub unsafe fn base_atk_component_radio_button_button_text_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkTextNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_RADIO_BUTTON_BUTTON_TEXT_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTab {
  #[doc = "source-name: AtkComponentRadioButton.ComponentFlags"]
  pub const BASE_ATK_COMPONENT_RADIO_BUTTON_COMPONENT_FLAGS_OFFSET: usize = 152;
  #[doc = "source-name: AtkComponentRadioButton.ComponentFlags"]
  pub unsafe fn base_atk_component_radio_button_component_flags_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_RADIO_BUTTON_COMPONENT_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTab {
  #[doc = "source-name: AtkComponentRadioButton.CursorNavigationInfo"]
  pub const BASE_ATK_COMPONENT_RADIO_BUTTON_CURSOR_NAVIGATION_INFO_OFFSET: usize = 180;
  #[doc = "source-name: AtkComponentRadioButton.CursorNavigationInfo"]
  pub unsafe fn base_atk_component_radio_button_cursor_navigation_info_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkCursorNavigationInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_RADIO_BUTTON_CURSOR_NAVIGATION_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTab {
  #[doc = "source-name: AtkComponentRadioButton.Flags"]
  pub const BASE_ATK_COMPONENT_RADIO_BUTTON_FLAGS_OFFSET: usize = 232;
  #[doc = "source-name: AtkComponentRadioButton.Flags"]
  pub unsafe fn base_atk_component_radio_button_flags_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_RADIO_BUTTON_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTab {
  #[doc = "source-name: AtkComponentRadioButton.GroupId"]
  pub const BASE_ATK_COMPONENT_RADIO_BUTTON_GROUP_ID_OFFSET: usize = 240;
  #[doc = "source-name: AtkComponentRadioButton.GroupId"]
  pub unsafe fn base_atk_component_radio_button_group_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_RADIO_BUTTON_GROUP_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTab {
  #[doc = "source-name: AtkComponentRadioButton.Left"]
  pub const BASE_ATK_COMPONENT_RADIO_BUTTON_LEFT_OFFSET: usize = 192;
  #[doc = "source-name: AtkComponentRadioButton.Left"]
  pub unsafe fn base_atk_component_radio_button_left_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_RADIO_BUTTON_LEFT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTab {
  #[doc = "source-name: AtkComponentRadioButton.OwnerNode"]
  pub const BASE_ATK_COMPONENT_RADIO_BUTTON_OWNER_NODE_OFFSET: usize = 168;
  #[doc = "source-name: AtkComponentRadioButton.OwnerNode"]
  pub unsafe fn base_atk_component_radio_button_owner_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_RADIO_BUTTON_OWNER_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTab {
  #[doc = "source-name: AtkComponentRadioButton.Right"]
  pub const BASE_ATK_COMPONENT_RADIO_BUTTON_RIGHT_OFFSET: usize = 196;
  #[doc = "source-name: AtkComponentRadioButton.Right"]
  pub unsafe fn base_atk_component_radio_button_right_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_RADIO_BUTTON_RIGHT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTab {
  #[doc = "source-name: AtkComponentRadioButton.SoundEffectId"]
  pub const BASE_ATK_COMPONENT_RADIO_BUTTON_SOUND_EFFECT_ID_OFFSET: usize = 176;
  #[doc = "source-name: AtkComponentRadioButton.SoundEffectId"]
  pub unsafe fn base_atk_component_radio_button_sound_effect_id_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_RADIO_BUTTON_SOUND_EFFECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTab {
  #[doc = "source-name: AtkComponentRadioButton.Top"]
  pub const BASE_ATK_COMPONENT_RADIO_BUTTON_TOP_OFFSET: usize = 194;
  #[doc = "source-name: AtkComponentRadioButton.Top"]
  pub unsafe fn base_atk_component_radio_button_top_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_RADIO_BUTTON_TOP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTab {
  #[doc = "source-name: AtkComponentRadioButton.UldManager"]
  pub const BASE_ATK_COMPONENT_RADIO_BUTTON_ULD_MANAGER_OFFSET: usize = 8;
  #[doc = "source-name: AtkComponentRadioButton.UldManager"]
  pub unsafe fn base_atk_component_radio_button_uld_manager_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUldManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_RADIO_BUTTON_ULD_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTab {
  #[doc = "source-name: AtkComponentRadioButton.VirtualTable"]
  pub const BASE_ATK_COMPONENT_RADIO_BUTTON_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentRadioButton.VirtualTable"]
  pub unsafe fn base_atk_component_radio_button_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_component_radio_button_members::AtkComponentRadioButtonVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_RADIO_BUTTON_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentTab {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_1fc904d65e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentTab, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1fc904d65e7e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      ) -> *mut crate::native::component::gui::AtkComponentTab =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}