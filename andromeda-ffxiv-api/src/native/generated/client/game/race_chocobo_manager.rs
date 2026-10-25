// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct RaceChocoboAttributeValues {
  pub __storage: [u8; 20]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaceChocoboAttributeValues {
  #[doc = "source-name: Acceleration"]
  pub const ACCELERATION_OFFSET: usize = 4;
  #[doc = "source-name: Acceleration"]
  pub unsafe fn acceleration(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACCELERATION_OFFSET).cast())
  }
  #[doc = "source-name: Acceleration"]
  pub unsafe fn set_acceleration(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ACCELERATION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaceChocoboAttributeValues {
  #[doc = "source-name: Cunning"]
  pub const CUNNING_OFFSET: usize = 16;
  #[doc = "source-name: Cunning"]
  pub unsafe fn cunning(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CUNNING_OFFSET).cast())
  }
  #[doc = "source-name: Cunning"]
  pub unsafe fn set_cunning(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CUNNING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaceChocoboAttributeValues {
  #[doc = "source-name: Endurance"]
  pub const ENDURANCE_OFFSET: usize = 8;
  #[doc = "source-name: Endurance"]
  pub unsafe fn endurance(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENDURANCE_OFFSET).cast())
  }
  #[doc = "source-name: Endurance"]
  pub unsafe fn set_endurance(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ENDURANCE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaceChocoboAttributeValues {
  #[doc = "source-name: MaximumSpeed"]
  pub const MAXIMUM_SPEED_OFFSET: usize = 0;
  #[doc = "source-name: MaximumSpeed"]
  pub unsafe fn maximum_speed(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAXIMUM_SPEED_OFFSET).cast())
  }
  #[doc = "source-name: MaximumSpeed"]
  pub unsafe fn set_maximum_speed(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MAXIMUM_SPEED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaceChocoboAttributeValues {
  #[doc = "source-name: Stamina"]
  pub const STAMINA_OFFSET: usize = 12;
  #[doc = "source-name: Stamina"]
  pub unsafe fn stamina(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STAMINA_OFFSET).cast())
  }
  #[doc = "source-name: Stamina"]
  pub unsafe fn set_stamina(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STAMINA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaceChocoboAttributeValues {
  #[doc = "source-name: _values"]
  pub const _VALUES_OFFSET: usize = 0;
  #[doc = "source-name: _values"]
  pub unsafe fn _values(&self) -> [u32; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_VALUES_OFFSET).cast())
  }
  #[doc = "source-name: _values"]
  pub unsafe fn set__values(&mut self, value: [u32; 5]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_VALUES_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct RaceChocoboManager {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaceChocoboManager {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RaceChocoboManagerBytes {
  pub __storage: [u8; 38]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaceChocoboManagerBytes {
  pub const SOURCE_EXTENT: usize = 38;
  pub const SOURCE_STRIDE: usize = 38;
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
impl RaceChocoboManagerBytes {
  #[doc = "source-name: AbilityHereditary"]
  pub const ABILITY_HEREDITARY_OFFSET: usize = 18;
  #[doc = "source-name: AbilityHereditary"]
  pub fn ability_hereditary(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::ABILITY_HEREDITARY_OFFSET..Self::ABILITY_HEREDITARY_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: AbilityHereditary"]
  pub fn set_ability_hereditary(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::ABILITY_HEREDITARY_OFFSET..Self::ABILITY_HEREDITARY_OFFSET + 1)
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
impl RaceChocoboManagerBytes {
  #[doc = "source-name: AbilityLearned"]
  pub const ABILITY_LEARNED_OFFSET: usize = 19;
  #[doc = "source-name: AbilityLearned"]
  pub fn ability_learned(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::ABILITY_LEARNED_OFFSET..Self::ABILITY_LEARNED_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: AbilityLearned"]
  pub fn set_ability_learned(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::ABILITY_LEARNED_OFFSET..Self::ABILITY_LEARNED_OFFSET + 1)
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
impl RaceChocoboManagerBytes {
  #[doc = "source-name: Acceleration"]
  pub const ACCELERATION_OFFSET: usize = 9;
  #[doc = "source-name: Acceleration"]
  pub fn acceleration(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::ACCELERATION_OFFSET..Self::ACCELERATION_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Acceleration"]
  pub fn set_acceleration(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::ACCELERATION_OFFSET..Self::ACCELERATION_OFFSET + 1)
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
impl RaceChocoboManagerBytes {
  #[doc = "source-name: Color"]
  pub const COLOR_OFFSET: usize = 32;
  #[doc = "source-name: Color"]
  pub fn color(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::COLOR_OFFSET..Self::COLOR_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Color"]
  pub fn set_color(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::COLOR_OFFSET..Self::COLOR_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaceChocoboManagerBytes {
  #[doc = "source-name: Cunning"]
  pub const CUNNING_OFFSET: usize = 12;
  #[doc = "source-name: Cunning"]
  pub fn cunning(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::CUNNING_OFFSET..Self::CUNNING_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Cunning"]
  pub fn set_cunning(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::CUNNING_OFFSET..Self::CUNNING_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaceChocoboManagerBytes {
  #[doc = "source-name: Endurance"]
  pub const ENDURANCE_OFFSET: usize = 10;
  #[doc = "source-name: Endurance"]
  pub fn endurance(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::ENDURANCE_OFFSET..Self::ENDURANCE_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Endurance"]
  pub fn set_endurance(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::ENDURANCE_OFFSET..Self::ENDURANCE_OFFSET + 1)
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
impl RaceChocoboManagerBytes {
  #[doc = "source-name: EventId"]
  pub const EVENT_ID_OFFSET: usize = 0;
  #[doc = "source-name: EventId"]
  pub fn event_id(&self) -> Option<crate::native::client::game::event::EventId> {
    let bytes = self.__storage.get(Self::EVENT_ID_OFFSET..Self::EVENT_ID_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: EventId"]
  pub fn set_event_id(&mut self, value: crate::native::client::game::event::EventId) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::EVENT_ID_OFFSET..Self::EVENT_ID_OFFSET + 4) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaceChocoboManagerBytes {
  #[doc = "source-name: ExperienceCurrent"]
  pub const EXPERIENCE_CURRENT_OFFSET: usize = 28;
  #[doc = "source-name: ExperienceCurrent"]
  pub fn experience_current(&self) -> Option<i16> {
    let bytes = self
      .__storage
      .get(Self::EXPERIENCE_CURRENT_OFFSET..Self::EXPERIENCE_CURRENT_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ExperienceCurrent"]
  pub fn set_experience_current(&mut self, value: i16) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::EXPERIENCE_CURRENT_OFFSET..Self::EXPERIENCE_CURRENT_OFFSET + 2)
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
impl RaceChocoboManagerBytes {
  #[doc = "source-name: ExperienceMax"]
  pub const EXPERIENCE_MAX_OFFSET: usize = 30;
  #[doc = "source-name: ExperienceMax"]
  pub fn experience_max(&self) -> Option<i16> {
    let bytes = self
      .__storage
      .get(Self::EXPERIENCE_MAX_OFFSET..Self::EXPERIENCE_MAX_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ExperienceMax"]
  pub fn set_experience_max(&mut self, value: i16) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::EXPERIENCE_MAX_OFFSET..Self::EXPERIENCE_MAX_OFFSET + 2)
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
impl RaceChocoboManagerBytes {
  #[doc = "source-name: FatherParameters"]
  pub const FATHER_PARAMETERS_OFFSET: usize = 14;
  #[doc = "source-name: FatherParameters"]
  pub fn father_parameters(&self) -> Option<u16> {
    let bytes = self
      .__storage
      .get(Self::FATHER_PARAMETERS_OFFSET..Self::FATHER_PARAMETERS_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: FatherParameters"]
  pub fn set_father_parameters(&mut self, value: u16) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::FATHER_PARAMETERS_OFFSET..Self::FATHER_PARAMETERS_OFFSET + 2)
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
impl RaceChocoboManagerBytes {
  #[doc = "source-name: GearBody"]
  pub const GEAR_BODY_OFFSET: usize = 34;
  #[doc = "source-name: GearBody"]
  pub fn gear_body(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::GEAR_BODY_OFFSET..Self::GEAR_BODY_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: GearBody"]
  pub fn set_gear_body(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::GEAR_BODY_OFFSET..Self::GEAR_BODY_OFFSET + 1)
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
impl RaceChocoboManagerBytes {
  #[doc = "source-name: GearHead"]
  pub const GEAR_HEAD_OFFSET: usize = 33;
  #[doc = "source-name: GearHead"]
  pub fn gear_head(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::GEAR_HEAD_OFFSET..Self::GEAR_HEAD_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: GearHead"]
  pub fn set_gear_head(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::GEAR_HEAD_OFFSET..Self::GEAR_HEAD_OFFSET + 1)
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
impl RaceChocoboManagerBytes {
  #[doc = "source-name: GearLegs"]
  pub const GEAR_LEGS_OFFSET: usize = 35;
  #[doc = "source-name: GearLegs"]
  pub fn gear_legs(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::GEAR_LEGS_OFFSET..Self::GEAR_LEGS_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: GearLegs"]
  pub fn set_gear_legs(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::GEAR_LEGS_OFFSET..Self::GEAR_LEGS_OFFSET + 1)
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
impl RaceChocoboManagerBytes {
  #[doc = "source-name: MaximumSpeed"]
  pub const MAXIMUM_SPEED_OFFSET: usize = 8;
  #[doc = "source-name: MaximumSpeed"]
  pub fn maximum_speed(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::MAXIMUM_SPEED_OFFSET..Self::MAXIMUM_SPEED_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: MaximumSpeed"]
  pub fn set_maximum_speed(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::MAXIMUM_SPEED_OFFSET..Self::MAXIMUM_SPEED_OFFSET + 1)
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
impl RaceChocoboManagerBytes {
  #[doc = "source-name: MotherParameters"]
  pub const MOTHER_PARAMETERS_OFFSET: usize = 16;
  #[doc = "source-name: MotherParameters"]
  pub fn mother_parameters(&self) -> Option<u16> {
    let bytes = self
      .__storage
      .get(Self::MOTHER_PARAMETERS_OFFSET..Self::MOTHER_PARAMETERS_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: MotherParameters"]
  pub fn set_mother_parameters(&mut self, value: u16) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::MOTHER_PARAMETERS_OFFSET..Self::MOTHER_PARAMETERS_OFFSET + 2)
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
impl RaceChocoboManagerBytes {
  #[doc = "source-name: NameFirst"]
  pub const NAME_FIRST_OFFSET: usize = 22;
  #[doc = "source-name: NameFirst"]
  pub fn name_first(&self) -> Option<i16> {
    let bytes = self
      .__storage
      .get(Self::NAME_FIRST_OFFSET..Self::NAME_FIRST_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: NameFirst"]
  pub fn set_name_first(&mut self, value: i16) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::NAME_FIRST_OFFSET..Self::NAME_FIRST_OFFSET + 2)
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
impl RaceChocoboManagerBytes {
  #[doc = "source-name: NameLast"]
  pub const NAME_LAST_OFFSET: usize = 24;
  #[doc = "source-name: NameLast"]
  pub fn name_last(&self) -> Option<i16> {
    let bytes = self.__storage.get(Self::NAME_LAST_OFFSET..Self::NAME_LAST_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: NameLast"]
  pub fn set_name_last(&mut self, value: i16) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::NAME_LAST_OFFSET..Self::NAME_LAST_OFFSET + 2)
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
impl RaceChocoboManagerBytes {
  #[doc = "source-name: Parameters"]
  pub const PARAMETERS_OFFSET: usize = 13;
  #[doc = "source-name: Parameters"]
  pub fn parameters(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::PARAMETERS_OFFSET..Self::PARAMETERS_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Parameters"]
  pub fn set_parameters(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::PARAMETERS_OFFSET..Self::PARAMETERS_OFFSET + 1)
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
impl RaceChocoboManagerBytes {
  #[doc = "source-name: Rank"]
  pub const RANK_OFFSET: usize = 26;
  #[doc = "source-name: Rank"]
  pub fn rank(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::RANK_OFFSET..Self::RANK_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Rank"]
  pub fn set_rank(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::RANK_OFFSET..Self::RANK_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaceChocoboManagerBytes {
  #[doc = "source-name: SessionsAvailable"]
  pub const SESSIONS_AVAILABLE_OFFSET: usize = 36;
  #[doc = "source-name: SessionsAvailable"]
  pub fn sessions_available(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::SESSIONS_AVAILABLE_OFFSET..Self::SESSIONS_AVAILABLE_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: SessionsAvailable"]
  pub fn set_sessions_available(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::SESSIONS_AVAILABLE_OFFSET..Self::SESSIONS_AVAILABLE_OFFSET + 1)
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
impl RaceChocoboManagerBytes {
  #[doc = "source-name: Stamina"]
  pub const STAMINA_OFFSET: usize = 11;
  #[doc = "source-name: Stamina"]
  pub fn stamina(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::STAMINA_OFFSET..Self::STAMINA_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Stamina"]
  pub fn set_stamina(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::STAMINA_OFFSET..Self::STAMINA_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaceChocoboManagerBytes {
  #[doc = "source-name: State"]
  pub const STATE_OFFSET: usize = 4;
  #[doc = "source-name: State"]
  pub fn state(&self) -> Option<crate::native::client::game::race_chocobo_manager_members::RaceChocoboState> {
    let bytes = self.__storage.get(Self::STATE_OFFSET..Self::STATE_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: State"]
  pub fn set_state(
    &mut self,
    value: crate::native::client::game::race_chocobo_manager_members::RaceChocoboState
  ) -> bool {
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
impl RaceChocoboManagerBytes {
  #[doc = "source-name: Unk14"]
  pub const UNK14_OFFSET: usize = 20;
  #[doc = "source-name: Unk14"]
  pub fn unk14(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::UNK14_OFFSET..Self::UNK14_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Unk14"]
  pub fn set_unk14(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::UNK14_OFFSET..Self::UNK14_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaceChocoboManagerBytes {
  #[doc = "source-name: Unk25"]
  pub const UNK25_OFFSET: usize = 37;
  #[doc = "source-name: Unk25"]
  pub fn unk25(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::UNK25_OFFSET..Self::UNK25_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Unk25"]
  pub fn set_unk25(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::UNK25_OFFSET..Self::UNK25_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::RaceChocoboManager {
  /// source-name: GetAttributesCurrent
  /// Generated native callable for GetAttributesCurrent.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_attributes_current_7582e342e2<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    out_values: *mut crate::native::client::game::RaceChocoboAttributeValues
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7582e342e25d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::RaceChocoboAttributeValues
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, out_values) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::RaceChocoboManager {
  /// source-name: GetAttributesMaximum
  /// Generated native callable for GetAttributesMaximum.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_attributes_maximum_547da864b5<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    out_values: *mut crate::native::client::game::RaceChocoboAttributeValues
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_547da864b578>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::RaceChocoboAttributeValues
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, out_values) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::RaceChocoboManager {
  /// source-name: GetAttributesStars
  /// Generated native callable for GetAttributesStars.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_attributes_stars_28647b7215<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    out_values: *mut crate::native::client::game::RaceChocoboAttributeValues
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_28647b721529>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::RaceChocoboAttributeValues
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, out_values) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::RaceChocoboManager {
  /// source-name: GetPedigreeLevel
  /// Generated native callable for GetPedigreeLevel.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_pedigree_level_8dd5edb9bb<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_8dd5edb9bbb7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::RaceChocoboManager {
  /// source-name: GetRating
  /// Generated native callable for GetRating.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_rating_227129b652<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_227129b652c7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::RaceChocoboManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_cb70fe1216<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_cb70fe121662>()?;
    __andromeda_prepared.revalidate(context)
  }
}