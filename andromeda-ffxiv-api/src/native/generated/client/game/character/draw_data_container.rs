// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct CustomizeData {
  pub __storage: [u8; 26]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: BodyType"]
  pub const BODY_TYPE_OFFSET: usize = 2;
  #[doc = "source-name: BodyType"]
  pub unsafe fn body_type(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BODY_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: BodyType"]
  pub unsafe fn set_body_type(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BODY_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: BustSize"]
  pub const BUST_SIZE_OFFSET: usize = 23;
  #[doc = "source-name: BustSize"]
  pub unsafe fn bust_size(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BUST_SIZE_OFFSET).cast())
  }
  #[doc = "source-name: BustSize"]
  pub unsafe fn set_bust_size(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BUST_SIZE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: Data10"]
  pub const DATA10_OFFSET: usize = 16;
  #[doc = "source-name: Data10"]
  pub unsafe fn data10(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA10_OFFSET).cast())
  }
  #[doc = "source-name: Data10"]
  pub unsafe fn set_data10(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA10_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: Data13"]
  pub const DATA13_OFFSET: usize = 19;
  #[doc = "source-name: Data13"]
  pub unsafe fn data13(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA13_OFFSET).cast())
  }
  #[doc = "source-name: Data13"]
  pub unsafe fn set_data13(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA13_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: Data18"]
  pub const DATA18_OFFSET: usize = 24;
  #[doc = "source-name: Data18"]
  pub unsafe fn data18(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA18_OFFSET).cast())
  }
  #[doc = "source-name: Data18"]
  pub unsafe fn set_data18(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA18_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: Data7"]
  pub const DATA7_OFFSET: usize = 7;
  #[doc = "source-name: Data7"]
  pub unsafe fn data7(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA7_OFFSET).cast())
  }
  #[doc = "source-name: Data7"]
  pub unsafe fn set_data7(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA7_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: DataC"]
  pub const DATA_C_OFFSET: usize = 12;
  #[doc = "source-name: DataC"]
  pub unsafe fn data_c(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_C_OFFSET).cast())
  }
  #[doc = "source-name: DataC"]
  pub unsafe fn set_data_c(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA_C_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: EyeColorLeft"]
  pub const EYE_COLOR_LEFT_OFFSET: usize = 15;
  #[doc = "source-name: EyeColorLeft"]
  pub unsafe fn eye_color_left(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EYE_COLOR_LEFT_OFFSET).cast())
  }
  #[doc = "source-name: EyeColorLeft"]
  pub unsafe fn set_eye_color_left(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EYE_COLOR_LEFT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: EyeColorRight"]
  pub const EYE_COLOR_RIGHT_OFFSET: usize = 9;
  #[doc = "source-name: EyeColorRight"]
  pub unsafe fn eye_color_right(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EYE_COLOR_RIGHT_OFFSET).cast())
  }
  #[doc = "source-name: EyeColorRight"]
  pub unsafe fn set_eye_color_right(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EYE_COLOR_RIGHT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: Eyebrows"]
  pub const EYEBROWS_OFFSET: usize = 14;
  #[doc = "source-name: Eyebrows"]
  pub unsafe fn eyebrows(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EYEBROWS_OFFSET).cast())
  }
  #[doc = "source-name: Eyebrows"]
  pub unsafe fn set_eyebrows(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EYEBROWS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: Face"]
  pub const FACE_OFFSET: usize = 5;
  #[doc = "source-name: Face"]
  pub unsafe fn face(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FACE_OFFSET).cast())
  }
  #[doc = "source-name: Face"]
  pub unsafe fn set_face(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FACE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: FacePaintColor"]
  pub const FACE_PAINT_COLOR_OFFSET: usize = 25;
  #[doc = "source-name: FacePaintColor"]
  pub unsafe fn face_paint_color(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FACE_PAINT_COLOR_OFFSET).cast())
  }
  #[doc = "source-name: FacePaintColor"]
  pub unsafe fn set_face_paint_color(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FACE_PAINT_COLOR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: HairColor"]
  pub const HAIR_COLOR_OFFSET: usize = 10;
  #[doc = "source-name: HairColor"]
  pub unsafe fn hair_color(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HAIR_COLOR_OFFSET).cast())
  }
  #[doc = "source-name: HairColor"]
  pub unsafe fn set_hair_color(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HAIR_COLOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: Hairstyle"]
  pub const HAIRSTYLE_OFFSET: usize = 6;
  #[doc = "source-name: Hairstyle"]
  pub unsafe fn hairstyle(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HAIRSTYLE_OFFSET).cast())
  }
  #[doc = "source-name: Hairstyle"]
  pub unsafe fn set_hairstyle(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HAIRSTYLE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: Height"]
  pub const HEIGHT_OFFSET: usize = 3;
  #[doc = "source-name: Height"]
  pub unsafe fn height(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HEIGHT_OFFSET).cast())
  }
  #[doc = "source-name: Height"]
  pub unsafe fn set_height(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HEIGHT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: HighlightsColor"]
  pub const HIGHLIGHTS_COLOR_OFFSET: usize = 11;
  #[doc = "source-name: HighlightsColor"]
  pub unsafe fn highlights_color(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HIGHLIGHTS_COLOR_OFFSET).cast())
  }
  #[doc = "source-name: HighlightsColor"]
  pub unsafe fn set_highlights_color(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HIGHLIGHTS_COLOR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: Jaw"]
  pub const JAW_OFFSET: usize = 18;
  #[doc = "source-name: Jaw"]
  pub unsafe fn jaw(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JAW_OFFSET).cast())
  }
  #[doc = "source-name: Jaw"]
  pub unsafe fn set_jaw(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JAW_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: LipColorFurPattern"]
  pub const LIP_COLOR_FUR_PATTERN_OFFSET: usize = 20;
  #[doc = "source-name: LipColorFurPattern"]
  pub unsafe fn lip_color_fur_pattern(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LIP_COLOR_FUR_PATTERN_OFFSET).cast())
  }
  #[doc = "source-name: LipColorFurPattern"]
  pub unsafe fn set_lip_color_fur_pattern(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LIP_COLOR_FUR_PATTERN_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: MuscleMass"]
  pub const MUSCLE_MASS_OFFSET: usize = 21;
  #[doc = "source-name: MuscleMass"]
  pub unsafe fn muscle_mass(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MUSCLE_MASS_OFFSET).cast())
  }
  #[doc = "source-name: MuscleMass"]
  pub unsafe fn set_muscle_mass(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MUSCLE_MASS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: Nose"]
  pub const NOSE_OFFSET: usize = 17;
  #[doc = "source-name: Nose"]
  pub unsafe fn nose(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NOSE_OFFSET).cast())
  }
  #[doc = "source-name: Nose"]
  pub unsafe fn set_nose(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NOSE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: Race"]
  pub const RACE_OFFSET: usize = 0;
  #[doc = "source-name: Race"]
  pub unsafe fn race(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RACE_OFFSET).cast())
  }
  #[doc = "source-name: Race"]
  pub unsafe fn set_race(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RACE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: Sex"]
  pub const SEX_OFFSET: usize = 1;
  #[doc = "source-name: Sex"]
  pub unsafe fn sex(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SEX_OFFSET).cast())
  }
  #[doc = "source-name: Sex"]
  pub unsafe fn set_sex(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: SkinColor"]
  pub const SKIN_COLOR_OFFSET: usize = 8;
  #[doc = "source-name: SkinColor"]
  pub unsafe fn skin_color(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SKIN_COLOR_OFFSET).cast())
  }
  #[doc = "source-name: SkinColor"]
  pub unsafe fn set_skin_color(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SKIN_COLOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: TailShape"]
  pub const TAIL_SHAPE_OFFSET: usize = 22;
  #[doc = "source-name: TailShape"]
  pub unsafe fn tail_shape(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TAIL_SHAPE_OFFSET).cast())
  }
  #[doc = "source-name: TailShape"]
  pub unsafe fn set_tail_shape(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TAIL_SHAPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: TattooColor"]
  pub const TATTOO_COLOR_OFFSET: usize = 13;
  #[doc = "source-name: TattooColor"]
  pub unsafe fn tattoo_color(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TATTOO_COLOR_OFFSET).cast())
  }
  #[doc = "source-name: TattooColor"]
  pub unsafe fn set_tattoo_color(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TATTOO_COLOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: Tribe"]
  pub const TRIBE_OFFSET: usize = 4;
  #[doc = "source-name: Tribe"]
  pub unsafe fn tribe(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRIBE_OFFSET).cast())
  }
  #[doc = "source-name: Tribe"]
  pub unsafe fn set_tribe(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TRIBE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CustomizeData {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [u8; 26] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [u8; 26]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DrawData {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: DrawObject"]
  pub draw_object: *mut crate::native::client::graphics::scene::DrawObject,
  #[doc = "source-name: CharacterBase"]
  pub character_base: *mut crate::native::client::graphics::scene::CharacterBase,
  #[doc = "source-name: AttachOffsetResourceHandle"]
  pub attach_offset_resource_handle: *mut crate::native::client::system::resource::handle::AttachOffsetResourceHandle,
  pub __pad_1: [u8; 12],
  #[doc = "source-name: Slot"]
  pub slot: u32,
  pub __tail: [u8; 24]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DrawDataContainer {
  #[doc = "source-name: ContainerInterface"]
  pub container_interface: crate::native::client::game::character::ContainerInterface,
  #[doc = "source-name: _weaponData"]
  pub _weapon_data: [crate::native::client::game::character::DrawObjectData; 3],
  #[doc = "source-name: _unkWeaponData"]
  pub _unk_weapon_data: [crate::native::client::game::character::DrawObjectData; 1],
  #[doc = "source-name: _equipmentModelIds"]
  pub _equipment_model_ids: [crate::native::client::game::character::EquipmentModelId; 10],
  #[doc = "source-name: CustomizeData"]
  pub customize_data: crate::native::client::game::character::CustomizeData,
  #[doc = "source-name: ArrowAttributeId"]
  pub arrow_attribute_id: i16,
  #[doc = "source-name: AttachAttributeId"]
  pub attach_attribute_id: i16,
  #[doc = "source-name: Flags1"]
  pub flags1: u8,
  #[doc = "source-name: Flags2"]
  pub flags2: u8,
  #[doc = "source-name: _glassesIds"]
  pub _glasses_ids: [u16; 2],
  pub __pad_0: [u8; 20],
  #[doc = "source-name: FreeCompanyCrestData"]
  pub free_company_crest_data: crate::native::client::ui::agent::CrestData,
  #[doc = "source-name: FreeCompanyCrestBitfield"]
  pub free_company_crest_bitfield: u8,
  pub __tail: [u8; 7]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DrawDataContainer {
  #[doc = "source-name: ContainerInterface.OwnerObject"]
  pub const BASE_CONTAINER_INTERFACE_OWNER_OBJECT_OFFSET: usize = 8;
  #[doc = "source-name: ContainerInterface.OwnerObject"]
  pub unsafe fn base_container_interface_owner_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::character::Character {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTAINER_INTERFACE_OWNER_OBJECT_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DrawObjectData {
  pub __storage: [u8; 112]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DrawObjectData {
  #[doc = "source-name: DrawData"]
  pub const DRAW_DATA_OFFSET: usize = 16;
  #[doc = "source-name: DrawData"]
  pub unsafe fn draw_data(&self) -> crate::native::client::game::character::DrawData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAW_DATA_OFFSET).cast())
  }
  #[doc = "source-name: DrawData"]
  pub unsafe fn set_draw_data(&mut self, value: crate::native::client::game::character::DrawData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DRAW_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DrawObjectData {
  #[doc = "source-name: DrawObject"]
  pub const DRAW_OBJECT_OFFSET: usize = 24;
  #[doc = "source-name: DrawObject"]
  pub unsafe fn draw_object(&self) -> *mut crate::native::client::graphics::scene::DrawObject {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAW_OBJECT_OFFSET).cast())
  }
  #[doc = "source-name: DrawObject"]
  pub unsafe fn set_draw_object(&mut self, value: *mut crate::native::client::graphics::scene::DrawObject) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DRAW_OBJECT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DrawObjectData {
  #[doc = "source-name: Flags1"]
  pub const FLAGS1_OFFSET: usize = 98;
  #[doc = "source-name: Flags1"]
  pub unsafe fn flags1(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS1_OFFSET).cast())
  }
  #[doc = "source-name: Flags1"]
  pub unsafe fn set_flags1(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DrawObjectData {
  #[doc = "source-name: Flags2"]
  pub const FLAGS2_OFFSET: usize = 100;
  #[doc = "source-name: Flags2"]
  pub unsafe fn flags2(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS2_OFFSET).cast())
  }
  #[doc = "source-name: Flags2"]
  pub unsafe fn set_flags2(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DrawObjectData {
  #[doc = "source-name: ModelId"]
  pub const MODEL_ID_OFFSET: usize = 0;
  #[doc = "source-name: ModelId"]
  pub unsafe fn model_id(&self) -> crate::native::client::game::character::WeaponModelId {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MODEL_ID_OFFSET).cast())
  }
  #[doc = "source-name: ModelId"]
  pub unsafe fn set_model_id(&mut self, value: crate::native::client::game::character::WeaponModelId) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MODEL_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DrawObjectData {
  #[doc = "source-name: State"]
  pub const STATE_OFFSET: usize = 96;
  #[doc = "source-name: State"]
  pub unsafe fn state(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATE_OFFSET).cast())
  }
  #[doc = "source-name: State"]
  pub unsafe fn set_state(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DrawObjectData {
  #[doc = "source-name: UnkTimelineId"]
  pub const UNK_TIMELINE_ID_OFFSET: usize = 104;
  #[doc = "source-name: UnkTimelineId"]
  pub unsafe fn unk_timeline_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_TIMELINE_ID_OFFSET).cast())
  }
  #[doc = "source-name: UnkTimelineId"]
  pub unsafe fn set_unk_timeline_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNK_TIMELINE_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DrawObjectData {
  #[doc = "source-name: UnkWeaponTimelineId"]
  pub const UNK_WEAPON_TIMELINE_ID_OFFSET: usize = 102;
  #[doc = "source-name: UnkWeaponTimelineId"]
  pub unsafe fn unk_weapon_timeline_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_WEAPON_TIMELINE_ID_OFFSET).cast())
  }
  #[doc = "source-name: UnkWeaponTimelineId"]
  pub unsafe fn set_unk_weapon_timeline_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::UNK_WEAPON_TIMELINE_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DrawObjectData {
  #[doc = "source-name: Weapon"]
  pub const WEAPON_OFFSET: usize = 8;
  #[doc = "source-name: Weapon"]
  pub unsafe fn weapon(&self) -> *mut crate::native::client::graphics::scene::Weapon {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WEAPON_OFFSET).cast())
  }
  #[doc = "source-name: Weapon"]
  pub unsafe fn set_weapon(&mut self, value: *mut crate::native::client::graphics::scene::Weapon) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WEAPON_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EquipmentModelId {
  pub __storage: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EquipmentModelId {
  #[doc = "source-name: Id"]
  pub const ID_OFFSET: usize = 0;
  #[doc = "source-name: Id"]
  pub unsafe fn id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ID_OFFSET).cast())
  }
  #[doc = "source-name: Id"]
  pub unsafe fn set_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EquipmentModelId {
  #[doc = "source-name: Stain0"]
  pub const STAIN0_OFFSET: usize = 3;
  #[doc = "source-name: Stain0"]
  pub unsafe fn stain0(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STAIN0_OFFSET).cast())
  }
  #[doc = "source-name: Stain0"]
  pub unsafe fn set_stain0(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STAIN0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EquipmentModelId {
  #[doc = "source-name: Stain1"]
  pub const STAIN1_OFFSET: usize = 4;
  #[doc = "source-name: Stain1"]
  pub unsafe fn stain1(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STAIN1_OFFSET).cast())
  }
  #[doc = "source-name: Stain1"]
  pub unsafe fn set_stain1(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STAIN1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EquipmentModelId {
  #[doc = "source-name: Value"]
  pub const VALUE_OFFSET: usize = 0;
  #[doc = "source-name: Value"]
  pub unsafe fn value(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VALUE_OFFSET).cast())
  }
  #[doc = "source-name: Value"]
  pub unsafe fn set_value(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VALUE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EquipmentModelId {
  #[doc = "source-name: Variant"]
  pub const VARIANT_OFFSET: usize = 2;
  #[doc = "source-name: Variant"]
  pub unsafe fn variant(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VARIANT_OFFSET).cast())
  }
  #[doc = "source-name: Variant"]
  pub unsafe fn set_variant(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VARIANT_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct LegacyEquipmentModelId {
  #[doc = "source-name: Id"]
  pub id: u16,
  #[doc = "source-name: Variant"]
  pub variant: u8,
  #[doc = "source-name: Stain"]
  pub stain: u8
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct WeaponModelId {
  pub __storage: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeaponModelId {
  #[doc = "source-name: Id"]
  pub const ID_OFFSET: usize = 0;
  #[doc = "source-name: Id"]
  pub unsafe fn id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ID_OFFSET).cast())
  }
  #[doc = "source-name: Id"]
  pub unsafe fn set_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeaponModelId {
  #[doc = "source-name: Stain0"]
  pub const STAIN0_OFFSET: usize = 6;
  #[doc = "source-name: Stain0"]
  pub unsafe fn stain0(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STAIN0_OFFSET).cast())
  }
  #[doc = "source-name: Stain0"]
  pub unsafe fn set_stain0(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STAIN0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeaponModelId {
  #[doc = "source-name: Stain1"]
  pub const STAIN1_OFFSET: usize = 7;
  #[doc = "source-name: Stain1"]
  pub unsafe fn stain1(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STAIN1_OFFSET).cast())
  }
  #[doc = "source-name: Stain1"]
  pub unsafe fn set_stain1(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STAIN1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeaponModelId {
  #[doc = "source-name: Type"]
  pub const TYPE__OFFSET: usize = 2;
  #[doc = "source-name: Type"]
  pub unsafe fn type_(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TYPE__OFFSET).cast())
  }
  #[doc = "source-name: Type"]
  pub unsafe fn set_type_(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TYPE__OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeaponModelId {
  #[doc = "source-name: Value"]
  pub const VALUE_OFFSET: usize = 0;
  #[doc = "source-name: Value"]
  pub unsafe fn value(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VALUE_OFFSET).cast())
  }
  #[doc = "source-name: Value"]
  pub unsafe fn set_value(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VALUE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeaponModelId {
  #[doc = "source-name: Variant"]
  pub const VARIANT_OFFSET: usize = 4;
  #[doc = "source-name: Variant"]
  pub unsafe fn variant(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VARIANT_OFFSET).cast())
  }
  #[doc = "source-name: Variant"]
  pub unsafe fn set_variant(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VARIANT_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::CustomizeData {
  /// source-name: Normalize
  /// Generated native callable for Normalize.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn normalize_7aee83840f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    source: *mut crate::native::client::game::character::CustomizeData
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7aee83840f01>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::character::CustomizeData
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, source) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::DrawDataContainer {
  /// source-name: HandleGearsetDrawDataPacket
  /// Generated native callable for HandleGearsetDrawDataPacket.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn handle_gearset_draw_data_packet_9032f7c7ad<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    packet: *mut crate::native::client::game::network::GearsetDrawDataPacket
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_9032f7c7ade4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::network::GearsetDrawDataPacket
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, packet) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::DrawDataContainer {
  /// source-name: HideHeadgear
  /// Generated native callable for HideHeadgear.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn hide_headgear_215dd51707<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    unk: u32,
    hide: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_215dd517071b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, unk, hide) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::DrawDataContainer {
  /// source-name: HideLegacyTattoo
  /// Generated native callable for HideLegacyTattoo.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn hide_legacy_tattoo_b65ed7e679<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    hide: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b65ed7e67907>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, hide) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::DrawDataContainer {
  /// source-name: HideVieraEars
  /// Generated native callable for HideVieraEars.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn hide_viera_ears_ded9d01d3b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    hide: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ded9d01d3b4f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, hide) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::DrawDataContainer {
  /// source-name: HideWeapons
  /// Generated native callable for HideWeapons.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn hide_weapons_9e9fa1fc65<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    hide: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_9e9fa1fc651d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, hide) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::DrawDataContainer {
  /// source-name: SetGlasses
  /// Generated native callable for SetGlasses.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_glasses_4c8acda788<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: i32,
    id: u16
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4c8acda7884a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, u16) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index, id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::character::DrawDataContainer {
  /// source-name: SetVisor
  /// Generated native callable for SetVisor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_visor_efb2520532<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    state: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_efb2520532a8>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, state) });
    }
  }
}