// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct PartyListNumberArray {
  pub __storage: [u8; 2984]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListNumberArray {
  #[doc = "source-name: ChocoboCount"]
  pub const CHOCOBO_COUNT_OFFSET: usize = 2960;
  #[doc = "source-name: ChocoboCount"]
  pub unsafe fn chocobo_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHOCOBO_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ChocoboCount"]
  pub unsafe fn set_chocobo_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CHOCOBO_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListNumberArray {
  #[doc = "source-name: EnmityLeaderIndex"]
  pub const ENMITY_LEADER_INDEX_OFFSET: usize = 28;
  #[doc = "source-name: EnmityLeaderIndex"]
  pub unsafe fn enmity_leader_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENMITY_LEADER_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: EnmityLeaderIndex"]
  pub unsafe fn set_enmity_leader_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ENMITY_LEADER_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListNumberArray {
  #[doc = "source-name: HideEnmityLeader"]
  pub const HIDE_ENMITY_LEADER_OFFSET: usize = 2972;
  #[doc = "source-name: HideEnmityLeader"]
  pub unsafe fn hide_enmity_leader(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HIDE_ENMITY_LEADER_OFFSET).cast())
  }
  #[doc = "source-name: HideEnmityLeader"]
  pub unsafe fn set_hide_enmity_leader(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HIDE_ENMITY_LEADER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListNumberArray {
  #[doc = "source-name: HideWhenInSoloParty"]
  pub const HIDE_WHEN_IN_SOLO_PARTY_OFFSET: usize = 16;
  #[doc = "source-name: HideWhenInSoloParty"]
  pub unsafe fn hide_when_in_solo_party(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HIDE_WHEN_IN_SOLO_PARTY_OFFSET).cast())
  }
  #[doc = "source-name: HideWhenInSoloParty"]
  pub unsafe fn set_hide_when_in_solo_party(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HIDE_WHEN_IN_SOLO_PARTY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListNumberArray {
  #[doc = "source-name: IsCrossRealmParty"]
  pub const IS_CROSS_REALM_PARTY_OFFSET: usize = 4;
  #[doc = "source-name: IsCrossRealmParty"]
  pub unsafe fn is_cross_realm_party(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_CROSS_REALM_PARTY_OFFSET).cast())
  }
  #[doc = "source-name: IsCrossRealmParty"]
  pub unsafe fn set_is_cross_realm_party(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_CROSS_REALM_PARTY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListNumberArray {
  #[doc = "source-name: IsVisible"]
  pub const IS_VISIBLE_OFFSET: usize = 0;
  #[doc = "source-name: IsVisible"]
  pub unsafe fn is_visible(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_VISIBLE_OFFSET).cast())
  }
  #[doc = "source-name: IsVisible"]
  pub unsafe fn set_is_visible(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_VISIBLE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListNumberArray {
  #[doc = "source-name: PartyHasMembers"]
  pub const PARTY_HAS_MEMBERS_OFFSET: usize = 12;
  #[doc = "source-name: PartyHasMembers"]
  pub unsafe fn party_has_members(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PARTY_HAS_MEMBERS_OFFSET).cast())
  }
  #[doc = "source-name: PartyHasMembers"]
  pub unsafe fn set_party_has_members(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PARTY_HAS_MEMBERS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListNumberArray {
  #[doc = "source-name: PartyLeaderIndex"]
  pub const PARTY_LEADER_INDEX_OFFSET: usize = 8;
  #[doc = "source-name: PartyLeaderIndex"]
  pub unsafe fn party_leader_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PARTY_LEADER_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: PartyLeaderIndex"]
  pub unsafe fn set_party_leader_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PARTY_LEADER_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListNumberArray {
  #[doc = "source-name: PartyListCount"]
  pub const PARTY_LIST_COUNT_OFFSET: usize = 24;
  #[doc = "source-name: PartyListCount"]
  pub unsafe fn party_list_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PARTY_LIST_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: PartyListCount"]
  pub unsafe fn set_party_list_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PARTY_LIST_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListNumberArray {
  #[doc = "source-name: PetCount"]
  pub const PET_COUNT_OFFSET: usize = 2964;
  #[doc = "source-name: PetCount"]
  pub unsafe fn pet_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PET_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: PetCount"]
  pub unsafe fn set_pet_count(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PET_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListNumberArray {
  #[doc = "source-name: SoftTargetEntityId"]
  pub const SOFT_TARGET_ENTITY_ID_OFFSET: usize = 2980;
  #[doc = "source-name: SoftTargetEntityId"]
  pub unsafe fn soft_target_entity_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SOFT_TARGET_ENTITY_ID_OFFSET).cast())
  }
  #[doc = "source-name: SoftTargetEntityId"]
  pub unsafe fn set_soft_target_entity_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SOFT_TARGET_ENTITY_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListNumberArray {
  #[doc = "source-name: TargetedEntityId"]
  pub const TARGETED_ENTITY_ID_OFFSET: usize = 2976;
  #[doc = "source-name: TargetedEntityId"]
  pub unsafe fn targeted_entity_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGETED_ENTITY_ID_OFFSET).cast())
  }
  #[doc = "source-name: TargetedEntityId"]
  pub unsafe fn set_targeted_entity_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TARGETED_ENTITY_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListNumberArray {
  #[doc = "source-name: TrustCount"]
  pub const TRUST_COUNT_OFFSET: usize = 1408;
  #[doc = "source-name: TrustCount"]
  pub unsafe fn trust_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRUST_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: TrustCount"]
  pub unsafe fn set_trust_count(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TRUST_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListNumberArray {
  #[doc = "source-name: UsePetSlot"]
  pub const USE_PET_SLOT_OFFSET: usize = 2968;
  #[doc = "source-name: UsePetSlot"]
  pub unsafe fn use_pet_slot(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::USE_PET_SLOT_OFFSET).cast())
  }
  #[doc = "source-name: UsePetSlot"]
  pub unsafe fn set_use_pet_slot(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::USE_PET_SLOT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 746] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 746]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListNumberArray {
  #[doc = "source-name: _partyMembers"]
  pub const _PARTY_MEMBERS_OFFSET: usize = 32;
  #[doc = "source-name: _partyMembers"]
  pub unsafe fn _party_members(
    &self
  ) -> [crate::native::client::ui::arrays::party_list_number_array_members::PartyListMemberNumberArray; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PARTY_MEMBERS_OFFSET).cast())
  }
  #[doc = "source-name: _partyMembers"]
  pub unsafe fn set__party_members(
    &mut self,
    value: [crate::native::client::ui::arrays::party_list_number_array_members::PartyListMemberNumberArray; 8]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_PARTY_MEMBERS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListNumberArray {
  #[doc = "source-name: _pets"]
  pub const _PETS_OFFSET: usize = 2616;
  #[doc = "source-name: _pets"]
  pub unsafe fn _pets(
    &self
  ) -> [crate::native::client::ui::arrays::party_list_number_array_members::PartyListMemberNumberArray; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PETS_OFFSET).cast())
  }
  #[doc = "source-name: _pets"]
  pub unsafe fn set__pets(
    &mut self,
    value: [crate::native::client::ui::arrays::party_list_number_array_members::PartyListMemberNumberArray; 2]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_PETS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListNumberArray {
  #[doc = "source-name: _trustMembers"]
  pub const _TRUST_MEMBERS_OFFSET: usize = 1412;
  #[doc = "source-name: _trustMembers"]
  pub unsafe fn _trust_members(
    &self
  ) -> [crate::native::client::ui::arrays::party_list_number_array_members::PartyListMemberNumberArray; 7] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TRUST_MEMBERS_OFFSET).cast())
  }
  #[doc = "source-name: _trustMembers"]
  pub unsafe fn set__trust_members(
    &mut self,
    value: [crate::native::client::ui::arrays::party_list_number_array_members::PartyListMemberNumberArray; 7]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_TRUST_MEMBERS_OFFSET).cast(),
      value
    );
  }
}
