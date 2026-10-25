// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct Entry {
  pub __storage: [u8; 432]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Entry {
  #[doc = "source-name: ComponentCount"]
  pub const COMPONENT_COUNT_OFFSET: usize = 4;
  #[doc = "source-name: ComponentCount"]
  pub unsafe fn component_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPONENT_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ComponentCount"]
  pub unsafe fn set_component_count(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COMPONENT_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Entry {
  #[doc = "source-name: TemplateNodeId"]
  pub const TEMPLATE_NODE_ID_OFFSET: usize = 0;
  #[doc = "source-name: TemplateNodeId"]
  pub unsafe fn template_node_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEMPLATE_NODE_ID_OFFSET).cast())
  }
  #[doc = "source-name: TemplateNodeId"]
  pub unsafe fn set_template_node_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TEMPLATE_NODE_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Entry {
  #[doc = "source-name: _components"]
  pub const _COMPONENTS_OFFSET: usize = 40;
  #[doc = "source-name: _components"]
  pub unsafe fn _components(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 30] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_COMPONENTS_OFFSET).cast())
  }
  #[doc = "source-name: _components"]
  pub unsafe fn set__components(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 30]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_COMPONENTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Entry {
  #[doc = "source-name: _eventMapEntryIndices"]
  pub const _EVENT_MAP_ENTRY_INDICES_OFFSET: usize = 5;
  #[doc = "source-name: _eventMapEntryIndices"]
  pub unsafe fn _event_map_entry_indices(&self) -> [u8; 30] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_EVENT_MAP_ENTRY_INDICES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _eventMapEntryIndices"]
  pub unsafe fn set__event_map_entry_indices(&mut self, value: [u8; 30]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_EVENT_MAP_ENTRY_INDICES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Entry {
  #[doc = "source-name: _isCurrentEvent"]
  pub const _IS_CURRENT_EVENT_OFFSET: usize = 400;
  #[doc = "source-name: _isCurrentEvent"]
  pub unsafe fn _is_current_event(&self) -> [u8; 30] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_IS_CURRENT_EVENT_OFFSET).cast())
  }
  #[doc = "source-name: _isCurrentEvent"]
  pub unsafe fn set__is_current_event(&mut self, value: [u8; 30]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_IS_CURRENT_EVENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Entry {
  #[doc = "source-name: _timelineStates"]
  pub const _TIMELINE_STATES_OFFSET: usize = 280;
  #[doc = "source-name: _timelineStates"]
  pub unsafe fn _timeline_states(&self) -> [u32; 30] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TIMELINE_STATES_OFFSET).cast())
  }
  #[doc = "source-name: _timelineStates"]
  pub unsafe fn set__timeline_states(&mut self, value: [u32; 30]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_TIMELINE_STATES_OFFSET).cast(),
      value
    );
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct EventMapRowEntry {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventMapRowEntry {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EventMapRowEntryBytes {
  pub __storage: [u8; 13]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventMapRowEntryBytes {
  pub const SOURCE_EXTENT: usize = 13;
  pub const SOURCE_STRIDE: usize = 13;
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
impl EventMapRowEntryBytes {
  #[doc = "source-name: EventIndex"]
  pub const EVENT_INDEX_OFFSET: usize = 3;
  #[doc = "source-name: EventIndex"]
  pub fn event_index(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::EVENT_INDEX_OFFSET..Self::EVENT_INDEX_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: EventIndex"]
  pub fn set_event_index(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::EVENT_INDEX_OFFSET..Self::EVENT_INDEX_OFFSET + 1)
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
impl EventMapRowEntryBytes {
  #[doc = "source-name: IsStateLoaded"]
  pub const IS_STATE_LOADED_OFFSET: usize = 12;
  #[doc = "source-name: IsStateLoaded"]
  pub fn is_state_loaded(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::IS_STATE_LOADED_OFFSET..Self::IS_STATE_LOADED_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: IsStateLoaded"]
  pub fn set_is_state_loaded(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::IS_STATE_LOADED_OFFSET..Self::IS_STATE_LOADED_OFFSET + 1)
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
impl EventMapRowEntryBytes {
  #[doc = "source-name: LinkedEventIndex"]
  pub const LINKED_EVENT_INDEX_OFFSET: usize = 4;
  #[doc = "source-name: LinkedEventIndex"]
  pub fn linked_event_index(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::LINKED_EVENT_INDEX_OFFSET..Self::LINKED_EVENT_INDEX_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: LinkedEventIndex"]
  pub fn set_linked_event_index(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::LINKED_EVENT_INDEX_OFFSET..Self::LINKED_EVENT_INDEX_OFFSET + 1)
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
impl EventMapRowEntryBytes {
  #[doc = "source-name: State"]
  pub const STATE_OFFSET: usize = 8;
  #[doc = "source-name: State"]
  pub fn state(&self) -> Option<u32> {
    let bytes = self.__storage.get(Self::STATE_OFFSET..Self::STATE_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: State"]
  pub fn set_state(&mut self, value: u32) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::STATE_OFFSET..Self::STATE_OFFSET + 4) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventMapRowEntryBytes {
  #[doc = "source-name: Type"]
  pub const TYPE__OFFSET: usize = 2;
  #[doc = "source-name: Type"]
  pub fn type_(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::TYPE__OFFSET..Self::TYPE__OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Type"]
  pub fn set_type_(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::TYPE__OFFSET..Self::TYPE__OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventMapRowEntryBytes {
  #[doc = "source-name: X"]
  pub const X_OFFSET: usize = 0;
  #[doc = "source-name: X"]
  pub fn x(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::X_OFFSET..Self::X_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: X"]
  pub fn set_x(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::X_OFFSET..Self::X_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventMapRowEntryBytes {
  #[doc = "source-name: Y"]
  pub const Y_OFFSET: usize = 1;
  #[doc = "source-name: Y"]
  pub fn y(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::Y_OFFSET..Self::Y_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Y"]
  pub fn set_y(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::Y_OFFSET..Self::Y_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
