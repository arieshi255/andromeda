// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct EurekaState {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EurekaState {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EurekaStateBytes {
  pub __storage: [u8; 18]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EurekaStateBytes {
  pub const SOURCE_EXTENT: usize = 18;
  pub const SOURCE_STRIDE: usize = 18;
  pub fn from_slice(bytes: &[u8]) -> Option<Self> {
    let source = bytes.get(..Self::SOURCE_EXTENT)?;
    let mut value = Self {
      __storage: [0; Self::SOURCE_EXTENT]
    };
    value.__storage.copy_from_slice(source);
    Some(value)
  }
  pub fn as_bytes(&self) -> &[u8] {
    &self.__storage
  }
  pub fn as_bytes_mut(&mut self) -> &mut [u8] {
    &mut self.__storage
  }
  pub fn element_at(bytes: &[u8], index: usize) -> Option<Self> {
    let start = index.checked_mul(Self::SOURCE_STRIDE)?;
    Self::from_slice(bytes.get(start..)?)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EurekaStateBytes {
  #[doc = "source-name: CurrentExperience"]
  pub const CURRENT_EXPERIENCE_OFFSET: usize = 0;
  #[doc = "source-name: CurrentExperience"]
  pub fn current_experience(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::CURRENT_EXPERIENCE_OFFSET..Self::CURRENT_EXPERIENCE_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CurrentExperience"]
  pub fn set_current_experience(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::CURRENT_EXPERIENCE_OFFSET..Self::CURRENT_EXPERIENCE_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EurekaStateBytes {
  #[doc = "source-name: Earth"]
  pub const EARTH_OFFSET: usize = 13;
  #[doc = "source-name: Earth"]
  pub fn earth(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::EARTH_OFFSET..Self::EARTH_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Earth"]
  pub fn set_earth(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::EARTH_OFFSET..Self::EARTH_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EurekaStateBytes {
  #[doc = "source-name: Fire"]
  pub const FIRE_OFFSET: usize = 10;
  #[doc = "source-name: Fire"]
  pub fn fire(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::FIRE_OFFSET..Self::FIRE_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Fire"]
  pub fn set_fire(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::FIRE_OFFSET..Self::FIRE_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EurekaStateBytes {
  #[doc = "source-name: Ice"]
  pub const ICE_OFFSET: usize = 11;
  #[doc = "source-name: Ice"]
  pub fn ice(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::ICE_OFFSET..Self::ICE_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Ice"]
  pub fn set_ice(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::ICE_OFFSET..Self::ICE_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EurekaStateBytes {
  #[doc = "source-name: Lightning"]
  pub const LIGHTNING_OFFSET: usize = 14;
  #[doc = "source-name: Lightning"]
  pub fn lightning(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::LIGHTNING_OFFSET..Self::LIGHTNING_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Lightning"]
  pub fn set_lightning(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::LIGHTNING_OFFSET..Self::LIGHTNING_OFFSET + 1)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EurekaStateBytes {
  #[doc = "source-name: MagiaAether"]
  pub const MAGIA_AETHER_OFFSET: usize = 17;
  #[doc = "source-name: MagiaAether"]
  pub fn magia_aether(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::MAGIA_AETHER_OFFSET..Self::MAGIA_AETHER_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: MagiaAether"]
  pub fn set_magia_aether(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::MAGIA_AETHER_OFFSET..Self::MAGIA_AETHER_OFFSET + 1)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EurekaStateBytes {
  #[doc = "source-name: MagiaAetherCharge"]
  pub const MAGIA_AETHER_CHARGE_OFFSET: usize = 8;
  #[doc = "source-name: MagiaAetherCharge"]
  pub fn magia_aether_charge(&self) -> Option<u16> {
    let bytes = self
      .__storage
      .get(Self::MAGIA_AETHER_CHARGE_OFFSET..Self::MAGIA_AETHER_CHARGE_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: MagiaAetherCharge"]
  pub fn set_magia_aether_charge(&mut self, value: u16) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::MAGIA_AETHER_CHARGE_OFFSET..Self::MAGIA_AETHER_CHARGE_OFFSET + 2)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EurekaStateBytes {
  #[doc = "source-name: Magicite"]
  pub const MAGICITE_OFFSET: usize = 16;
  #[doc = "source-name: Magicite"]
  pub fn magicite(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::MAGICITE_OFFSET..Self::MAGICITE_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Magicite"]
  pub fn set_magicite(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::MAGICITE_OFFSET..Self::MAGICITE_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EurekaStateBytes {
  #[doc = "source-name: NeededExperience"]
  pub const NEEDED_EXPERIENCE_OFFSET: usize = 4;
  #[doc = "source-name: NeededExperience"]
  pub fn needed_experience(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::NEEDED_EXPERIENCE_OFFSET..Self::NEEDED_EXPERIENCE_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: NeededExperience"]
  pub fn set_needed_experience(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::NEEDED_EXPERIENCE_OFFSET..Self::NEEDED_EXPERIENCE_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EurekaStateBytes {
  #[doc = "source-name: Water"]
  pub const WATER_OFFSET: usize = 15;
  #[doc = "source-name: Water"]
  pub fn water(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::WATER_OFFSET..Self::WATER_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Water"]
  pub fn set_water(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::WATER_OFFSET..Self::WATER_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EurekaStateBytes {
  #[doc = "source-name: Wind"]
  pub const WIND_OFFSET: usize = 12;
  #[doc = "source-name: Wind"]
  pub fn wind(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::WIND_OFFSET..Self::WIND_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Wind"]
  pub fn set_wind(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::WIND_OFFSET..Self::WIND_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka: by-value-address-copy-type:T:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.EurekaState
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct PublicContentEureka;
pub struct PublicContentEurekaView<'a> {
  bytes: &'a [u8]
}
impl<'a> PublicContentEurekaView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field AdditionalData at source offset 3412; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn additional_data(&self) -> Option<u16> {
    let bytes = self.bytes.get(3412..3412 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ContentFinderCondition at source offset 3410; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn content_finder_condition(&self) -> Option<u16> {
    let bytes = self.bytes.get(3410..3410 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ContentFlags at source offset 740; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn content_flags(&self) -> Option<u8> {
    let bytes = self.bytes.get(740..740 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ContentId at source offset 736; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn content_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(736..736 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ContentTimeLeft at source offset 3312; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn content_time_left(&self) -> Option<f32> {
    let bytes = self.bytes.get(3312..3312 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ContentTypeRowId at source offset 1254; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn content_type_row_id(&self) -> Option<u8> {
    let bytes = self.bytes.get(1254..1254 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CurrentExperience at source offset 5000; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/PublicContentEureka.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn current_experience(&self) -> Option<u32> {
    let bytes = self.bytes.get(5000..5000 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CustomDefineSheet at source offset 192; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn custom_define_sheet(&self) -> Option<*mut crate::native::common::component::excel::ExcelSheet> {
    let bytes = self.bytes.get(192..192 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CustomDefineSheetName at source offset 200; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn custom_define_sheet_name(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(200..200 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CustomDefineSheetRowCount at source offset 328; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn custom_define_sheet_row_count(&self) -> Option<u32> {
    let bytes = self.bytes.get(328..328 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CustomDefineSheetWaiter at source offset 184; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn custom_define_sheet_waiter(&self) -> Option<*mut crate::native::common::component::excel::ExcelSheetWaiter> {
    let bytes = self.bytes.get(184..184 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field DirectorEndTimestamp at source offset 1080; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn director_end_timestamp(&self) -> Option<i64> {
    let bytes = self.bytes.get(1080..1080 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field DirectorStartTimestamp at source offset 1072; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn director_start_timestamp(&self) -> Option<i64> {
    let bytes = self.bytes.get(1072..1072 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field DirectorTodos at source offset 1088; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn director_todos(
    &self
  ) -> Option<crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_directortodo> {
    let bytes = self.bytes.get(1088..1088 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field DutyActionManager at source offset 1320; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn duty_action_manager(&self) -> Option<crate::native::client::game::DutyActionManager> {
    let bytes = self.bytes.get(1320..1320 + 160)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Earth at source offset 5013; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/PublicContentEureka.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn earth(&self) -> Option<u8> {
    let bytes = self.bytes.get(5013..5013 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EndCutscene at source offset 3404; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn end_cutscene(&self) -> Option<u32> {
    let bytes = self.bytes.get(3404..3404 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EventGameObject at source offset 112; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn event_game_object(&self) -> Option<*mut crate::native::client::game::object::GameObject> {
    let bytes = self.bytes.get(112..112 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EventHandlerInfo at source offset 728; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn event_handler_info(&self) -> Option<*mut crate::native::client::game::event::EventHandlerInfo> {
    let bytes = self.bytes.get(728..728 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EventItemId at source offset 1112; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn event_item_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(1112..1112 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EventObjects at source offset 8; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn event_objects(&self) -> Option<crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject>{
    let bytes = self.bytes.get(8..8 + 16)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EventParam at source offset 104; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn event_param(&self) -> Option<u32> {
    let bytes = self.bytes.get(104..104 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EventSceneModule at source offset 24; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn event_scene_module(&self) -> Option<*mut crate::native::client::game::event::EventSceneModule> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EventType at source offset 100; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field Fire at source offset 5010; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/PublicContentEureka.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn fire(&self) -> Option<u8> {
    let bytes = self.bytes.get(5010..5010 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Ice at source offset 5011; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/PublicContentEureka.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn ice(&self) -> Option<u8> {
    let bytes = self.bytes.get(5011..5011 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IconId at source offset 92; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn icon_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(92..92 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Info at source offset 32; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn info(&self) -> Option<crate::native::client::game::event::EventHandlerInfo> {
    let bytes = self.bytes.get(32..32 + 56)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InstanceContentTextRowCount at source offset 3328; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn instance_content_text_row_count(&self) -> Option<u32> {
    let bytes = self.bytes.get(3328..3328 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InstanceContentTextStartRowId at source offset 3324; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn instance_content_text_start_row_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(3324..3324 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InstanceContentTexts at source offset 3208; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn instance_content_texts(&self) -> Option<*mut crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(3208..3208 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LGBEventRange at source offset 3396; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn lgb_event_range(&self) -> Option<u32> {
    let bytes = self.bytes.get(3396..3396 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LGBPopRange at source offset 3400; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn lgb_pop_range(&self) -> Option<u32> {
    let bytes = self.bytes.get(3400..3400 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Lightning at source offset 5014; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/PublicContentEureka.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn lightning(&self) -> Option<u8> {
    let bytes = self.bytes.get(5014..5014 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LuaClass at source offset 488; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn lua_class(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(488..488 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LuaKey at source offset 592; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn lua_key(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(592..592 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LuaScriptLoader at source offset 448; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn lua_script_loader(
    &self
  ) -> Option<
    crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_luaeventhandler
  > {
    let bytes = self.bytes.get(448..448 + 40)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LuaScriptVersion at source offset 720; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn lua_script_version(&self) -> Option<u32> {
    let bytes = self.bytes.get(720..720 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LuaState at source offset 440; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn lua_state(&self) -> Option<*mut crate::native::common::lua::LuaState> {
    let bytes = self.bytes.get(440..440 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LuaStatus at source offset 148; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field LuaTexts at source offset 696; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn lua_texts(
    &self
  ) -> Option<crate::native::std::StdMap__uint__ffxivclientstructs_ffxiv_client_game_event_luaeventhandlerluatext> {
    let bytes = self.bytes.get(696..696 + 16)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LuaThread at source offset 712; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn lua_thread(&self) -> Option<*mut crate::native::common::lua::LuaThread> {
    let bytes = self.bytes.get(712..712 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MagiaAether at source offset 5017; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/PublicContentEureka.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn magia_aether(&self) -> Option<u8> {
    let bytes = self.bytes.get(5017..5017 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MagiaAetherCharge at source offset 5008; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/PublicContentEureka.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn magia_aether_charge(&self) -> Option<u16> {
    let bytes = self.bytes.get(5008..5008 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Magicite at source offset 5016; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/PublicContentEureka.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn magicite(&self) -> Option<u8> {
    let bytes = self.bytes.get(5016..5016 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ManagedSharedGroups at source offset 3428; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn managed_shared_groups(
    &self
  ) -> Option<crate::native::client::game::instance_content::content_director_members::MapEffectList> {
    let bytes = self.bytes.get(3428..3428 + 1544)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MapEffects at source offset 3216; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn map_effects(
    &self
  ) -> Option<*mut crate::native::client::game::instance_content::content_director_members::MapEffectList> {
    let bytes = self.bytes.get(3216..3216 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MapIcon at source offset 3380; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn map_icon(&self) -> Option<u32> {
    let bytes = self.bytes.get(3380..3380 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MaxElementalLevel at source offset 4996; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/PublicContentEureka.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn max_elemental_level(&self) -> Option<u8> {
    let bytes = self.bytes.get(4996..4996 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NameOffset at source offset 3376; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn name_offset(&self) -> Option<u32> {
    let bytes = self.bytes.get(3376..3376 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NeededExperience at source offset 5004; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/PublicContentEureka.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn needed_experience(&self) -> Option<u32> {
    let bytes = self.bytes.get(5004..5004 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Objective at source offset 864; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn objective(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(864..864 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PublicContentDirector at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn public_content_director(
    &self
  ) -> Option<crate::native::client::game::instance_content::PublicContentDirector> {
    let bytes = self.bytes.get(0..0 + 4992)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ReliefText at source offset 968; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn relief_text(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(968..968 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Scene at source offset 120; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn scene(&self) -> Option<i16> {
    let bytes = self.bytes.get(120..120 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SceneFlags at source offset 136; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field SceneGameObject at source offset 128; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn scene_game_object(&self) -> Option<*mut crate::native::client::game::object::GameObject> {
    let bytes = self.bytes.get(128..128 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Sequence at source offset 744; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn sequence(&self) -> Option<u8> {
    let bytes = self.bytes.get(744..744 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field StartCutscene at source offset 3392; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn start_cutscene(&self) -> Option<u32> {
    let bytes = self.bytes.get(3392..3392 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field State at source offset 5000; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/PublicContentEureka.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn state(&self) -> Option<crate::native::client::game::instance_content::EurekaStateBytes> {
    let bytes = self.bytes.get(5000..5000 + 18)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TextDataEnd at source offset 3388; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn text_data_end(&self) -> Option<u32> {
    let bytes = self.bytes.get(3388..3388 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TextDataStart at source offset 3384; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn text_data_start(&self) -> Option<u32> {
    let bytes = self.bytes.get(3384..3384 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Timelimit at source offset 3408; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn timelimit(&self) -> Option<u16> {
    let bytes = self.bytes.get(3408..3408 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Title at source offset 760; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn title(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(760..760 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Type at source offset 3424; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field Unk1380 at source offset 4992; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/PublicContentEureka.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn unk1380(&self) -> Option<u16> {
    let bytes = self.bytes.get(4992..4992 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk1382 at source offset 4994; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/PublicContentEureka.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn unk1382(&self) -> Option<u16> {
    let bytes = self.bytes.get(4994..4994 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk1540 at source offset 5440; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/PublicContentEureka.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn unk1540(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(5440..5440 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentEureka.Inheritance.InteropGenerator.g.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn virtual_table(
    &self
  ) -> Option<
    *mut crate::native::client::game::instance_content::public_content_eureka_members::PublicContentEurekaVirtualTable
  > {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Water at source offset 5015; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/PublicContentEureka.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn water(&self) -> Option<u8> {
    let bytes = self.bytes.get(5015..5015 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Wind at source offset 5012; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/PublicContentEureka.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn wind(&self) -> Option<u8> {
    let bytes = self.bytes.get(5012..5012 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _publicContentTextDataStrings at source offset 5024; provenance: FFXIVClientStructs/FFXIV/Client/Game/InstanceContent/PublicContentEureka.cs
impl<'a> PublicContentEurekaView<'a> {
  pub fn _public_content_text_data_strings(&self) -> Option<[crate::native::client::system::string::Utf8String; 4]> {
    let bytes = self.bytes.get(5024..5024 + 416)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
