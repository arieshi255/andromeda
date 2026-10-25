// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CraftCondition(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftCondition {
  #[doc = "source-name: Centered"]
  pub const CENTERED: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftCondition {
  #[doc = "source-name: Excellent"]
  pub const EXCELLENT: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftCondition {
  #[doc = "source-name: Good"]
  pub const GOOD: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftCondition {
  #[doc = "source-name: GoodOmen"]
  pub const GOOD_OMEN: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftCondition {
  #[doc = "source-name: Malleable"]
  pub const MALLEABLE: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftCondition {
  #[doc = "source-name: Normal"]
  pub const NORMAL: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftCondition {
  #[doc = "source-name: Pliant"]
  pub const PLIANT: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftCondition {
  #[doc = "source-name: Poor"]
  pub const POOR: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftCondition {
  #[doc = "source-name: Primed"]
  pub const PRIMED: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftCondition {
  #[doc = "source-name: Sturdy"]
  pub const STURDY: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftCondition {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CraftEventHandler {
  pub __storage: [u8; 1600]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: AmountResult"]
  pub const AMOUNT_RESULT_OFFSET: usize = 528;
  #[doc = "source-name: AmountResult"]
  pub unsafe fn amount_result(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AMOUNT_RESULT_OFFSET).cast())
  }
  #[doc = "source-name: AmountResult"]
  pub unsafe fn set_amount_result(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AMOUNT_RESULT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: BitField63"]
  pub const BIT_FIELD63_OFFSET: usize = 539;
  #[doc = "source-name: BitField63"]
  pub unsafe fn bit_field63(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BIT_FIELD63_OFFSET).cast())
  }
  #[doc = "source-name: BitField63"]
  pub unsafe fn set_bit_field63(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BIT_FIELD63_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: ClassJobLevel"]
  pub const CLASS_JOB_LEVEL_OFFSET: usize = 820;
  #[doc = "source-name: ClassJobLevel"]
  pub unsafe fn class_job_level(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLASS_JOB_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: ClassJobLevel"]
  pub unsafe fn set_class_job_level(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CLASS_JOB_LEVEL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: CollectableMetadata"]
  pub const COLLECTABLE_METADATA_OFFSET: usize = 524;
  #[doc = "source-name: CollectableMetadata"]
  pub unsafe fn collectable_metadata(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLLECTABLE_METADATA_OFFSET).cast())
  }
  #[doc = "source-name: CollectableMetadata"]
  pub unsafe fn set_collectable_metadata(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::COLLECTABLE_METADATA_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: CollectableMetadataKey"]
  pub const COLLECTABLE_METADATA_KEY_OFFSET: usize = 538;
  #[doc = "source-name: CollectableMetadataKey"]
  pub unsafe fn collectable_metadata_key(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::COLLECTABLE_METADATA_KEY_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CollectableMetadataKey"]
  pub unsafe fn set_collectable_metadata_key(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::COLLECTABLE_METADATA_KEY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: Condition"]
  pub const CONDITION_OFFSET: usize = 1063;
  #[doc = "source-name: Condition"]
  pub unsafe fn condition(&self) -> crate::native::client::game::event::CraftCondition {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONDITION_OFFSET).cast())
  }
  #[doc = "source-name: Condition"]
  pub unsafe fn set_condition(&mut self, value: crate::native::client::game::event::CraftCondition) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CONDITION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: ConditionsFlag"]
  pub const CONDITIONS_FLAG_OFFSET: usize = 818;
  #[doc = "source-name: ConditionsFlag"]
  pub unsafe fn conditions_flag(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONDITIONS_FLAG_OFFSET).cast())
  }
  #[doc = "source-name: ConditionsFlag"]
  pub unsafe fn set_conditions_flag(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONDITIONS_FLAG_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: CraftFlags"]
  pub const CRAFT_FLAGS_OFFSET: usize = 1064;
  #[doc = "source-name: CraftFlags"]
  pub unsafe fn craft_flags(&self) -> crate::native::client::game::event::CraftFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CRAFT_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: CraftFlags"]
  pub unsafe fn set_craft_flags(&mut self, value: crate::native::client::game::event::CraftFlags) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CRAFT_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: CraftType"]
  pub const CRAFT_TYPE_OFFSET: usize = 452;
  #[doc = "source-name: CraftType"]
  pub unsafe fn craft_type(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CRAFT_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: CraftType"]
  pub unsafe fn set_craft_type(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CRAFT_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: DataSource"]
  pub const DATA_SOURCE_OFFSET: usize = 1032;
  #[doc = "source-name: DataSource"]
  pub unsafe fn data_source(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_SOURCE_OFFSET).cast())
  }
  #[doc = "source-name: DataSource"]
  pub unsafe fn set_data_source(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA_SOURCE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: Difficulty"]
  pub const DIFFICULTY_OFFSET: usize = 814;
  #[doc = "source-name: Difficulty"]
  pub unsafe fn difficulty(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIFFICULTY_OFFSET).cast())
  }
  #[doc = "source-name: Difficulty"]
  pub unsafe fn set_difficulty(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DIFFICULTY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: DifficultyFactor"]
  pub const DIFFICULTY_FACTOR_OFFSET: usize = 508;
  #[doc = "source-name: DifficultyFactor"]
  pub unsafe fn difficulty_factor(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIFFICULTY_FACTOR_OFFSET).cast())
  }
  #[doc = "source-name: DifficultyFactor"]
  pub unsafe fn set_difficulty_factor(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DIFFICULTY_FACTOR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: DisplayPriority"]
  pub const DISPLAY_PRIORITY_OFFSET: usize = 506;
  #[doc = "source-name: DisplayPriority"]
  pub unsafe fn display_priority(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DISPLAY_PRIORITY_OFFSET).cast())
  }
  #[doc = "source-name: DisplayPriority"]
  pub unsafe fn set_display_priority(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DISPLAY_PRIORITY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: Durability"]
  pub const DURABILITY_OFFSET: usize = 816;
  #[doc = "source-name: Durability"]
  pub unsafe fn durability(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DURABILITY_OFFSET).cast())
  }
  #[doc = "source-name: Durability"]
  pub unsafe fn set_durability(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DURABILITY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: DurabilityFactor"]
  pub const DURABILITY_FACTOR_OFFSET: usize = 512;
  #[doc = "source-name: DurabilityFactor"]
  pub unsafe fn durability_factor(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DURABILITY_FACTOR_OFFSET).cast())
  }
  #[doc = "source-name: DurabilityFactor"]
  pub unsafe fn set_durability_factor(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DURABILITY_FACTOR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: EventHandler"]
  pub const EVENT_HANDLER_OFFSET: usize = 0;
  #[doc = "source-name: EventHandler"]
  pub unsafe fn event_handler(&self) -> crate::native::client::game::event::EventHandler {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_HANDLER_OFFSET).cast())
  }
  #[doc = "source-name: EventHandler"]
  pub unsafe fn set_event_handler(&mut self, value: crate::native::client::game::event::EventHandler) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EVENT_HANDLER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: ItemRequired"]
  pub const ITEM_REQUIRED_OFFSET: usize = 496;
  #[doc = "source-name: ItemRequired"]
  pub unsafe fn item_required(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_REQUIRED_OFFSET).cast())
  }
  #[doc = "source-name: ItemRequired"]
  pub unsafe fn set_item_required(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ITEM_REQUIRED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: ItemResult"]
  pub const ITEM_RESULT_OFFSET: usize = 456;
  #[doc = "source-name: ItemResult"]
  pub unsafe fn item_result(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_RESULT_OFFSET).cast())
  }
  #[doc = "source-name: ItemResult"]
  pub unsafe fn set_item_result(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_RESULT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: ItemSheet"]
  pub const ITEM_SHEET_OFFSET: usize = 968;
  #[doc = "source-name: ItemSheet"]
  pub unsafe fn item_sheet(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_SHEET_OFFSET).cast())
  }
  #[doc = "source-name: ItemSheet"]
  pub unsafe fn set_item_sheet(&mut self, value: *mut crate::native::common::component::excel::ExcelSheet) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_SHEET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: MaterialQualityFactor"]
  pub const MATERIAL_QUALITY_FACTOR_OFFSET: usize = 537;
  #[doc = "source-name: MaterialQualityFactor"]
  pub unsafe fn material_quality_factor(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIAL_QUALITY_FACTOR_OFFSET).cast())
  }
  #[doc = "source-name: MaterialQualityFactor"]
  pub unsafe fn set_material_quality_factor(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MATERIAL_QUALITY_FACTOR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: MaxAdjustableJobLevel"]
  pub const MAX_ADJUSTABLE_JOB_LEVEL_OFFSET: usize = 502;
  #[doc = "source-name: MaxAdjustableJobLevel"]
  pub unsafe fn max_adjustable_job_level(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MAX_ADJUSTABLE_JOB_LEVEL_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MaxAdjustableJobLevel"]
  pub unsafe fn set_max_adjustable_job_level(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MAX_ADJUSTABLE_JOB_LEVEL_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: Number"]
  pub const NUMBER_OFFSET: usize = 448;
  #[doc = "source-name: Number"]
  pub unsafe fn number(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUMBER_OFFSET).cast())
  }
  #[doc = "source-name: Number"]
  pub unsafe fn set_number(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NUMBER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: PatchNumber"]
  pub const PATCH_NUMBER_OFFSET: usize = 526;
  #[doc = "source-name: PatchNumber"]
  pub unsafe fn patch_number(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PATCH_NUMBER_OFFSET).cast())
  }
  #[doc = "source-name: PatchNumber"]
  pub unsafe fn set_patch_number(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PATCH_NUMBER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: ProgressDivider"]
  pub const PROGRESS_DIVIDER_OFFSET: usize = 822;
  #[doc = "source-name: ProgressDivider"]
  pub unsafe fn progress_divider(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PROGRESS_DIVIDER_OFFSET).cast())
  }
  #[doc = "source-name: ProgressDivider"]
  pub unsafe fn set_progress_divider(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PROGRESS_DIVIDER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: ProgressModifier"]
  pub const PROGRESS_MODIFIER_OFFSET: usize = 824;
  #[doc = "source-name: ProgressModifier"]
  pub unsafe fn progress_modifier(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PROGRESS_MODIFIER_OFFSET).cast())
  }
  #[doc = "source-name: ProgressModifier"]
  pub unsafe fn set_progress_modifier(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PROGRESS_MODIFIER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: Quality"]
  pub const QUALITY_OFFSET: usize = 808;
  #[doc = "source-name: Quality"]
  pub unsafe fn quality(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUALITY_OFFSET).cast())
  }
  #[doc = "source-name: Quality"]
  pub unsafe fn set_quality(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::QUALITY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: QualityDivider"]
  pub const QUALITY_DIVIDER_OFFSET: usize = 823;
  #[doc = "source-name: QualityDivider"]
  pub unsafe fn quality_divider(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUALITY_DIVIDER_OFFSET).cast())
  }
  #[doc = "source-name: QualityDivider"]
  pub unsafe fn set_quality_divider(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::QUALITY_DIVIDER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: QualityFactor"]
  pub const QUALITY_FACTOR_OFFSET: usize = 510;
  #[doc = "source-name: QualityFactor"]
  pub unsafe fn quality_factor(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUALITY_FACTOR_OFFSET).cast())
  }
  #[doc = "source-name: QualityFactor"]
  pub unsafe fn set_quality_factor(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::QUALITY_FACTOR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: QualityModifier"]
  pub const QUALITY_MODIFIER_OFFSET: usize = 825;
  #[doc = "source-name: QualityModifier"]
  pub unsafe fn quality_modifier(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUALITY_MODIFIER_OFFSET).cast())
  }
  #[doc = "source-name: QualityModifier"]
  pub unsafe fn set_quality_modifier(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::QUALITY_MODIFIER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: Quest"]
  pub const QUEST_OFFSET: usize = 444;
  #[doc = "source-name: Quest"]
  pub unsafe fn quest(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUEST_OFFSET).cast())
  }
  #[doc = "source-name: Quest"]
  pub unsafe fn set_quest(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::QUEST_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: QuickSynthControl"]
  pub const QUICK_SYNTH_CONTROL_OFFSET: usize = 520;
  #[doc = "source-name: QuickSynthControl"]
  pub unsafe fn quick_synth_control(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUICK_SYNTH_CONTROL_OFFSET).cast())
  }
  #[doc = "source-name: QuickSynthControl"]
  pub unsafe fn set_quick_synth_control(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::QUICK_SYNTH_CONTROL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: QuickSynthCraftsmanship"]
  pub const QUICK_SYNTH_CRAFTSMANSHIP_OFFSET: usize = 518;
  #[doc = "source-name: QuickSynthCraftsmanship"]
  pub unsafe fn quick_synth_craftsmanship(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::QUICK_SYNTH_CRAFTSMANSHIP_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: QuickSynthCraftsmanship"]
  pub unsafe fn set_quick_synth_craftsmanship(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::QUICK_SYNTH_CRAFTSMANSHIP_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: RecipeId"]
  pub const RECIPE_ID_OFFSET: usize = 1044;
  #[doc = "source-name: RecipeId"]
  pub unsafe fn recipe_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RECIPE_ID_OFFSET).cast())
  }
  #[doc = "source-name: RecipeId"]
  pub unsafe fn set_recipe_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RECIPE_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: RecipeLevelTable"]
  pub const RECIPE_LEVEL_TABLE_OFFSET: usize = 500;
  #[doc = "source-name: RecipeLevelTable"]
  pub unsafe fn recipe_level_table(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RECIPE_LEVEL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: RecipeLevelTable"]
  pub unsafe fn set_recipe_level_table(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RECIPE_LEVEL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: RecipeName"]
  pub const RECIPE_NAME_OFFSET: usize = 704;
  #[doc = "source-name: RecipeName"]
  pub unsafe fn recipe_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RECIPE_NAME_OFFSET).cast())
  }
  #[doc = "source-name: RecipeName"]
  pub unsafe fn set_recipe_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RECIPE_NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: RecipeNotebookList"]
  pub const RECIPE_NOTEBOOK_LIST_OFFSET: usize = 504;
  #[doc = "source-name: RecipeNotebookList"]
  pub unsafe fn recipe_notebook_list(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RECIPE_NOTEBOOK_LIST_OFFSET).cast())
  }
  #[doc = "source-name: RecipeNotebookList"]
  pub unsafe fn set_recipe_notebook_list(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RECIPE_NOTEBOOK_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: RecipeSheet1"]
  pub const RECIPE_SHEET1_OFFSET: usize = 928;
  #[doc = "source-name: RecipeSheet1"]
  pub unsafe fn recipe_sheet1(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RECIPE_SHEET1_OFFSET).cast())
  }
  #[doc = "source-name: RecipeSheet1"]
  pub unsafe fn set_recipe_sheet1(&mut self, value: *mut crate::native::common::component::excel::ExcelSheet) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RECIPE_SHEET1_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: RecipeSheet2"]
  pub const RECIPE_SHEET2_OFFSET: usize = 944;
  #[doc = "source-name: RecipeSheet2"]
  pub unsafe fn recipe_sheet2(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RECIPE_SHEET2_OFFSET).cast())
  }
  #[doc = "source-name: RecipeSheet2"]
  pub unsafe fn set_recipe_sheet2(&mut self, value: *mut crate::native::common::component::excel::ExcelSheet) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RECIPE_SHEET2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: RecipeSheet3"]
  pub const RECIPE_SHEET3_OFFSET: usize = 960;
  #[doc = "source-name: RecipeSheet3"]
  pub unsafe fn recipe_sheet3(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RECIPE_SHEET3_OFFSET).cast())
  }
  #[doc = "source-name: RecipeSheet3"]
  pub unsafe fn set_recipe_sheet3(&mut self, value: *mut crate::native::common::component::excel::ExcelSheet) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RECIPE_SHEET3_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: RequiredControl"]
  pub const REQUIRED_CONTROL_OFFSET: usize = 516;
  #[doc = "source-name: RequiredControl"]
  pub unsafe fn required_control(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REQUIRED_CONTROL_OFFSET).cast())
  }
  #[doc = "source-name: RequiredControl"]
  pub unsafe fn set_required_control(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REQUIRED_CONTROL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: RequiredCraftsmanship"]
  pub const REQUIRED_CRAFTSMANSHIP_OFFSET: usize = 514;
  #[doc = "source-name: RequiredCraftsmanship"]
  pub unsafe fn required_craftsmanship(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REQUIRED_CRAFTSMANSHIP_OFFSET).cast())
  }
  #[doc = "source-name: RequiredCraftsmanship"]
  pub unsafe fn set_required_craftsmanship(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REQUIRED_CRAFTSMANSHIP_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: RequiredQuality"]
  pub const REQUIRED_QUALITY_OFFSET: usize = 440;
  #[doc = "source-name: RequiredQuality"]
  pub unsafe fn required_quality(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REQUIRED_QUALITY_OFFSET).cast())
  }
  #[doc = "source-name: RequiredQuality"]
  pub unsafe fn set_required_quality(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REQUIRED_QUALITY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: SecretRecipeBook"]
  pub const SECRET_RECIPE_BOOK_OFFSET: usize = 522;
  #[doc = "source-name: SecretRecipeBook"]
  pub unsafe fn secret_recipe_book(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SECRET_RECIPE_BOOK_OFFSET).cast())
  }
  #[doc = "source-name: SecretRecipeBook"]
  pub unsafe fn set_secret_recipe_book(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SECRET_RECIPE_BOOK_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: Stars"]
  pub const STARS_OFFSET: usize = 821;
  #[doc = "source-name: Stars"]
  pub unsafe fn stars(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STARS_OFFSET).cast())
  }
  #[doc = "source-name: Stars"]
  pub unsafe fn set_stars(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STARS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: StateFlags"]
  pub const STATE_FLAGS_OFFSET: usize = 1036;
  #[doc = "source-name: StateFlags"]
  pub unsafe fn state_flags(&self) -> crate::native::client::game::event::CraftStateFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATE_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: StateFlags"]
  pub unsafe fn set_state_flags(&mut self, value: crate::native::client::game::event::CraftStateFlags) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STATE_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: StatusRequired"]
  pub const STATUS_REQUIRED_OFFSET: usize = 492;
  #[doc = "source-name: StatusRequired"]
  pub unsafe fn status_required(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATUS_REQUIRED_OFFSET).cast())
  }
  #[doc = "source-name: StatusRequired"]
  pub unsafe fn set_status_required(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::STATUS_REQUIRED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: StepNumber"]
  pub const STEP_NUMBER_OFFSET: usize = 1046;
  #[doc = "source-name: StepNumber"]
  pub unsafe fn step_number(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STEP_NUMBER_OFFSET).cast())
  }
  #[doc = "source-name: StepNumber"]
  pub unsafe fn set_step_number(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STEP_NUMBER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: SuggestedCraftsmanship"]
  pub const SUGGESTED_CRAFTSMANSHIP_OFFSET: usize = 812;
  #[doc = "source-name: SuggestedCraftsmanship"]
  pub unsafe fn suggested_craftsmanship(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SUGGESTED_CRAFTSMANSHIP_OFFSET).cast())
  }
  #[doc = "source-name: SuggestedCraftsmanship"]
  pub unsafe fn set_suggested_craftsmanship(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SUGGESTED_CRAFTSMANSHIP_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::event::craft_event_handler_members::CraftEventHandlerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::event::craft_event_handler_members::CraftEventHandlerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: _WKSClassJobs"]
  pub const _WKS_CLASS_JOBS_OFFSET: usize = 1070;
  #[doc = "source-name: _WKSClassJobs"]
  pub unsafe fn _wks_class_jobs(&self) -> [u8; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_WKS_CLASS_JOBS_OFFSET).cast())
  }
  #[doc = "source-name: _WKSClassJobs"]
  pub unsafe fn set__wks_class_jobs(&mut self, value: [u8; 2]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_WKS_CLASS_JOBS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: _WKSClassLevels"]
  pub const _WKS_CLASS_LEVELS_OFFSET: usize = 1066;
  #[doc = "source-name: _WKSClassLevels"]
  pub unsafe fn _wks_class_levels(&self) -> [u16; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_WKS_CLASS_LEVELS_OFFSET).cast())
  }
  #[doc = "source-name: _WKSClassLevels"]
  pub unsafe fn set__wks_class_levels(&mut self, value: [u16; 2]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_WKS_CLASS_LEVELS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: _amountIngredient"]
  pub const _AMOUNT_INGREDIENT_OFFSET: usize = 529;
  #[doc = "source-name: _amountIngredient"]
  pub unsafe fn _amount_ingredient(&self) -> [u8; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_AMOUNT_INGREDIENT_OFFSET).cast())
  }
  #[doc = "source-name: _amountIngredient"]
  pub unsafe fn set__amount_ingredient(&mut self, value: [u8; 8]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_AMOUNT_INGREDIENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: _ingredient"]
  pub const _INGREDIENT_OFFSET: usize = 460;
  #[doc = "source-name: _ingredient"]
  pub unsafe fn _ingredient(&self) -> [i32; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_INGREDIENT_OFFSET).cast())
  }
  #[doc = "source-name: _ingredient"]
  pub unsafe fn set__ingredient(&mut self, value: [i32; 8]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_INGREDIENT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: EventHandler.CustomDefineSheet"]
  pub const BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_OFFSET: usize = 192;
  #[doc = "source-name: EventHandler.CustomDefineSheet"]
  pub unsafe fn base_event_handler_custom_define_sheet_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: EventHandler.CustomDefineSheetName"]
  pub const BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_NAME_OFFSET: usize = 200;
  #[doc = "source-name: EventHandler.CustomDefineSheetName"]
  pub unsafe fn base_event_handler_custom_define_sheet_name_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: EventHandler.CustomDefineSheetRowCount"]
  pub const BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET: usize = 328;
  #[doc = "source-name: EventHandler.CustomDefineSheetRowCount"]
  pub unsafe fn base_event_handler_custom_define_sheet_row_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: EventHandler.CustomDefineSheetWaiter"]
  pub const BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_WAITER_OFFSET: usize = 184;
  #[doc = "source-name: EventHandler.CustomDefineSheetWaiter"]
  pub unsafe fn base_event_handler_custom_define_sheet_waiter_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_WAITER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: EventHandler.EventGameObject"]
  pub const BASE_EVENT_HANDLER_EVENT_GAME_OBJECT_OFFSET: usize = 112;
  #[doc = "source-name: EventHandler.EventGameObject"]
  pub unsafe fn base_event_handler_event_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: EventHandler.EventObjects"]
  pub const BASE_EVENT_HANDLER_EVENT_OBJECTS_OFFSET: usize = 8;
  #[doc = "source-name: EventHandler.EventObjects"]  pub unsafe fn base_event_handler_event_objects_ptr(&self) -> *const crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject{
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_OBJECTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: EventHandler.EventParam"]
  pub const BASE_EVENT_HANDLER_EVENT_PARAM_OFFSET: usize = 104;
  #[doc = "source-name: EventHandler.EventParam"]
  pub unsafe fn base_event_handler_event_param_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: EventHandler.EventSceneModule"]
  pub const BASE_EVENT_HANDLER_EVENT_SCENE_MODULE_OFFSET: usize = 24;
  #[doc = "source-name: EventHandler.EventSceneModule"]
  pub unsafe fn base_event_handler_event_scene_module_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventSceneModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_SCENE_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: EventHandler.EventType"]
  pub const BASE_EVENT_HANDLER_EVENT_TYPE_OFFSET: usize = 100;
  #[doc = "source-name: EventHandler.EventType"]
  pub unsafe fn base_event_handler_event_type_ptr(&self) -> *const crate::native::client::game::event::EventType {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: EventHandler.EventUnk20"]
  pub const BASE_EVENT_HANDLER_EVENT_UNK20_OFFSET: usize = 108;
  #[doc = "source-name: EventHandler.EventUnk20"]
  pub unsafe fn base_event_handler_event_unk20_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_UNK20_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: EventHandler.IconId"]
  pub const BASE_EVENT_HANDLER_ICON_ID_OFFSET: usize = 92;
  #[doc = "source-name: EventHandler.IconId"]
  pub unsafe fn base_event_handler_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: EventHandler.Info"]
  pub const BASE_EVENT_HANDLER_INFO_OFFSET: usize = 32;
  #[doc = "source-name: EventHandler.Info"]
  pub unsafe fn base_event_handler_info_ptr(&self) -> *const crate::native::client::game::event::EventHandlerInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: EventHandler.LuaStatus"]
  pub const BASE_EVENT_HANDLER_LUA_STATUS_OFFSET: usize = 148;
  #[doc = "source-name: EventHandler.LuaStatus"]
  pub unsafe fn base_event_handler_lua_status_ptr(&self) -> *const crate::native::common::lua::LuaStatus {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_LUA_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: EventHandler.Scene"]
  pub const BASE_EVENT_HANDLER_SCENE_OFFSET: usize = 120;
  #[doc = "source-name: EventHandler.Scene"]
  pub unsafe fn base_event_handler_scene_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_SCENE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: EventHandler.SceneFlags"]
  pub const BASE_EVENT_HANDLER_SCENE_FLAGS_OFFSET: usize = 136;
  #[doc = "source-name: EventHandler.SceneFlags"]
  pub unsafe fn base_event_handler_scene_flags_ptr(&self) -> *const crate::native::client::game::event::SceneFlag {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_SCENE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: EventHandler.SceneGameObject"]
  pub const BASE_EVENT_HANDLER_SCENE_GAME_OBJECT_OFFSET: usize = 128;
  #[doc = "source-name: EventHandler.SceneGameObject"]
  pub unsafe fn base_event_handler_scene_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_SCENE_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheet1"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET1_OFFSET: usize = 160;
  #[doc = "source-name: EventHandler.UnkExcelSheet1"]
  pub unsafe fn base_event_handler_unk_excel_sheet1_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheet2"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET2_OFFSET: usize = 176;
  #[doc = "source-name: EventHandler.UnkExcelSheet2"]
  pub unsafe fn base_event_handler_unk_excel_sheet2_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheet4"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET4_OFFSET: usize = 352;
  #[doc = "source-name: EventHandler.UnkExcelSheet4"]
  pub unsafe fn base_event_handler_unk_excel_sheet4_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter1"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER1_OFFSET: usize = 152;
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter1"]
  pub unsafe fn base_event_handler_unk_excel_sheet_waiter1_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter2"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER2_OFFSET: usize = 168;
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter2"]
  pub unsafe fn base_event_handler_unk_excel_sheet_waiter2_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter4"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER4_OFFSET: usize = 344;
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter4"]
  pub unsafe fn base_event_handler_unk_excel_sheet_waiter4_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftEventHandler {
  #[doc = "source-name: EventHandler.VirtualTable"]
  pub const BASE_EVENT_HANDLER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: EventHandler.VirtualTable"]
  pub unsafe fn base_event_handler_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::event_handler_members::EventHandlerVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CraftFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftFlags {
  #[doc = "source-name: ExecutingAction1"]
  pub const EXECUTING_ACTION1: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftFlags {
  #[doc = "source-name: ExecutingAction2"]
  pub const EXECUTING_ACTION2: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftFlags {
  #[doc = "source-name: NotTrialSynthesis"]
  pub const NOT_TRIAL_SYNTHESIS: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftFlags {
  #[doc = "source-name: Unk1"]
  pub const UNK1: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftFlags {
  #[doc = "source-name: Unk2"]
  pub const UNK2: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftFlags {
  #[doc = "source-name: Unk3"]
  pub const UNK3: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftFlags {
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
pub struct CraftStateFlags(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftStateFlags {
  #[doc = "source-name: AdvancedTouchProc"]
  pub const ADVANCED_TOUCH_PROC: Self = Self(268435456);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftStateFlags {
  #[doc = "source-name: NoMoreCarefulObservation"]
  pub const NO_MORE_CAREFUL_OBSERVATION: Self = Self(1073741824);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftStateFlags {
  #[doc = "source-name: NoMoreHeartAndSoul"]
  pub const NO_MORE_HEART_AND_SOUL: Self = Self(2147483648);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftStateFlags {
  #[doc = "source-name: NotFirstStep"]
  pub const NOT_FIRST_STEP: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftStateFlags {
  #[doc = "source-name: ObservedProc"]
  pub const OBSERVED_PROC: Self = Self(536870912);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftStateFlags {
  #[doc = "source-name: StandardTouchProc"]
  pub const STANDARD_TOUCH_PROC: Self = Self(134217728);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftStateFlags {
  #[doc = "source-name: Unk1"]
  pub const UNK1: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftStateFlags {
  #[doc = "source-name: Unk2"]
  pub const UNK2: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftStateFlags {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::CraftEventHandler {
  /// source-name: EndCraftingMode
  /// Generated native callable for EndCraftingMode.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn end_crafting_mode_ad2ce6e24e<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ad2ce6e24e8e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}