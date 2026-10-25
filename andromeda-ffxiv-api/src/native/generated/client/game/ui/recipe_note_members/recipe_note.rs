// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ActiveCraftRequiredIngredient {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: Unk4"]
  pub unk4: u16,
  #[doc = "source-name: Unk6"]
  pub unk6: u16,
  #[doc = "source-name: NQAmount"]
  pub nq_amount: u8,
  #[doc = "source-name: HQAmount"]
  pub hq_amount: u8,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct NoteBookDivisionIdsArray {
  #[doc = "source-name: _noteBookDivisionIds"]
  pub _note_book_division_ids: [u16; 67]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct RecipeCrystal {
  #[doc = "source-name: Id"]
  pub id: i8,
  #[doc = "source-name: Amount"]
  pub amount: u8
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RecipeData {
  #[doc = "source-name: Recipes"]
  pub recipes: *mut crate::native::client::game::ui::recipe_note_members::RecipeEntry,
  #[doc = "source-name: RecipeCount"]
  pub recipe_count: i32,
  pub __pad_0: [u8; 28],
  #[doc = "source-name: _noteBookDivisionIds"]
  pub _note_book_division_ids: [crate::native::client::game::ui::recipe_note_members::NoteBookDivisionIdsArray; 8],
  pub __pad_1: [u8; 16],
  #[doc = "source-name: SelectedIndex"]
  pub selected_index: u16,
  pub __pad_2: [u8; 2],
  #[doc = "source-name: Unk46C"]
  pub unk46c: u8,
  pub __pad_3: [u8; 2],
  #[doc = "source-name: _numAvailableNoteBookDivisions"]
  pub _num_available_note_book_divisions: [u8; 8],
  #[doc = "source-name: _numAvailableSecretNoteBookDivisions"]
  pub _num_available_secret_note_book_divisions: [u8; 8],
  pub __tail: [u8; 1]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RecipeEntry {
  #[doc = "source-name: _ingredients"]
  pub _ingredients: [crate::native::client::game::ui::recipe_note_members::RecipeIngredient; 6],
  #[doc = "source-name: _crystals"]
  pub _crystals: [crate::native::client::game::ui::recipe_note_members::RecipeCrystal; 2],
  pub __pad_0: [u8; 4],
  #[doc = "source-name: ItemName"]
  pub item_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: StatusRequired"]
  pub status_required: u32,
  #[doc = "source-name: ItemRequired"]
  pub item_required: u32,
  #[doc = "source-name: RequiresMeisterSoulCrystal"]
  pub requires_meister_soul_crystal: u8,
  pub __pad_1: [u8; 1],
  #[doc = "source-name: RecipeId"]
  pub recipe_id: u16,
  #[doc = "source-name: Difficulty"]
  pub difficulty: u16,
  pub __pad_2: [u8; 2],
  #[doc = "source-name: Quality"]
  pub quality: u32,
  #[doc = "source-name: Durability"]
  pub durability: u16,
  #[doc = "source-name: MaterialQualityFactor"]
  pub material_quality_factor: u8,
  pub __pad_3: [u8; 1],
  #[doc = "source-name: RequiredCraftsmanship"]
  pub required_craftsmanship: u16,
  #[doc = "source-name: RequiredControl"]
  pub required_control: u16,
  #[doc = "source-name: QuickSynthCraftsmanship"]
  pub quick_synth_craftsmanship: u16,
  #[doc = "source-name: QuickSynthControl"]
  pub quick_synth_control: u16,
  #[doc = "source-name: SecretRecipeBook"]
  pub secret_recipe_book: u16,
  pub __pad_4: [u8; 2],
  #[doc = "source-name: RequiredQuality"]
  pub required_quality: u32,
  #[doc = "source-name: SuggestedCraftsmanship"]
  pub suggested_craftsmanship: u16,
  #[doc = "source-name: ConditionsFlag"]
  pub conditions_flag: u16,
  pub __pad_5: [u8; 2],
  #[doc = "source-name: AmountResult"]
  pub amount_result: u8,
  #[doc = "source-name: CraftType"]
  pub craft_type: u8,
  #[doc = "source-name: ClassJobLevel"]
  pub class_job_level: u8,
  pub __pad_6: [u8; 1],
  #[doc = "source-name: Stars"]
  pub stars: u8,
  pub __pad_7: [u8; 3],
  #[doc = "source-name: Flags"]
  pub flags: u8,
  #[doc = "source-name: Flags2"]
  pub flags2: u8,
  #[doc = "source-name: Number"]
  pub number: u32,
  #[doc = "source-name: RecipeLevelTableId"]
  pub recipe_level_table_id: u16,
  #[doc = "source-name: PatchNumber"]
  pub patch_number: u16,
  pub __pad_8: [u8; 8],
  #[doc = "source-name: DisplayPriority"]
  pub display_priority: u16,
  #[doc = "source-name: MaxAdjustableJobLevel"]
  pub max_adjustable_job_level: u16,
  #[doc = "source-name: DifficultyFactor"]
  pub difficulty_factor: u16,
  #[doc = "source-name: QualityFactor"]
  pub quality_factor: u16,
  #[doc = "source-name: DurabilityFactor"]
  pub durability_factor: u16,
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RecipeIngredient {
  #[doc = "source-name: Unk0"]
  pub unk0: u16,
  #[doc = "source-name: Unk2"]
  pub unk2: u16,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: NQCount"]
  pub nq_count: u8,
  #[doc = "source-name: HQCount"]
  pub hq_count: u8,
  pub __pad_1: [u8; 6],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  pub __pad_2: [u8; 2],
  #[doc = "source-name: Amount"]
  pub amount: u8,
  #[doc = "source-name: Flags"]
  pub flags: u8,
  pub __tail: [u8; 4]
}
