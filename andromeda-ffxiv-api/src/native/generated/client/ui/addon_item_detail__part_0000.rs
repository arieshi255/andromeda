// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AddonItemDetail {
  pub __storage: [u8; 1984]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: AddonItemDetailBase"]
  pub const ADDON_ITEM_DETAIL_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AddonItemDetailBase"]
  pub unsafe fn addon_item_detail_base(&self) -> crate::native::client::ui::AddonItemDetailBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_ITEM_DETAIL_BASE_OFFSET).cast())
  }
  #[doc = "source-name: AddonItemDetailBase"]
  pub unsafe fn set_addon_item_detail_base(&mut self, value: crate::native::client::ui::AddonItemDetailBase) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ADDON_ITEM_DETAIL_BASE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: AdoptionDateGroup"]
  pub const ADOPTION_DATE_GROUP_OFFSET: usize = 1152;
  #[doc = "source-name: AdoptionDateGroup"]
  pub unsafe fn adoption_date_group(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADOPTION_DATE_GROUP_OFFSET).cast())
  }
  #[doc = "source-name: AdoptionDateGroup"]
  pub unsafe fn set_adoption_date_group(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ADOPTION_DATE_GROUP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: AdoptionDateLabel"]
  pub const ADOPTION_DATE_LABEL_OFFSET: usize = 1160;
  #[doc = "source-name: AdoptionDateLabel"]
  pub unsafe fn adoption_date_label(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADOPTION_DATE_LABEL_OFFSET).cast())
  }
  #[doc = "source-name: AdoptionDateLabel"]
  pub unsafe fn set_adoption_date_label(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ADOPTION_DATE_LABEL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: AdoptionDateValue"]
  pub const ADOPTION_DATE_VALUE_OFFSET: usize = 1168;
  #[doc = "source-name: AdoptionDateValue"]
  pub unsafe fn adoption_date_value(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADOPTION_DATE_VALUE_OFFSET).cast())
  }
  #[doc = "source-name: AdoptionDateValue"]
  pub unsafe fn set_adoption_date_value(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ADOPTION_DATE_VALUE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: AffixMateriaLine"]
  pub const AFFIX_MATERIA_LINE_OFFSET: usize = 1416;
  #[doc = "source-name: AffixMateriaLine"]
  pub unsafe fn affix_materia_line(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AFFIX_MATERIA_LINE_OFFSET).cast())
  }
  #[doc = "source-name: AffixMateriaLine"]
  pub unsafe fn set_affix_materia_line(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AFFIX_MATERIA_LINE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: AffixMateriaValue"]
  pub const AFFIX_MATERIA_VALUE_OFFSET: usize = 1424;
  #[doc = "source-name: AffixMateriaValue"]
  pub unsafe fn affix_materia_value(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AFFIX_MATERIA_VALUE_OFFSET).cast())
  }
  #[doc = "source-name: AffixMateriaValue"]
  pub unsafe fn set_affix_materia_value(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AFFIX_MATERIA_VALUE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: ArmoireIconGroup"]
  pub const ARMOIRE_ICON_GROUP_OFFSET: usize = 1032;
  #[doc = "source-name: ArmoireIconGroup"]
  pub unsafe fn armoire_icon_group(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ARMOIRE_ICON_GROUP_OFFSET).cast())
  }
  #[doc = "source-name: ArmoireIconGroup"]
  pub unsafe fn set_armoire_icon_group(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ARMOIRE_ICON_GROUP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: BindingText"]
  pub const BINDING_TEXT_OFFSET: usize = 984;
  #[doc = "source-name: BindingText"]
  pub unsafe fn binding_text(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BINDING_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: BindingText"]
  pub unsafe fn set_binding_text(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BINDING_TEXT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: BonusesGroup"]
  pub const BONUSES_GROUP_OFFSET: usize = 1712;
  #[doc = "source-name: BonusesGroup"]
  pub unsafe fn bonuses_group(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BONUSES_GROUP_OFFSET).cast())
  }
  #[doc = "source-name: BonusesGroup"]
  pub unsafe fn set_bonuses_group(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BONUSES_GROUP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: BonusesTitle"]
  pub const BONUSES_TITLE_OFFSET: usize = 1720;
  #[doc = "source-name: BonusesTitle"]
  pub unsafe fn bonuses_title(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BONUSES_TITLE_OFFSET).cast())
  }
  #[doc = "source-name: BonusesTitle"]
  pub unsafe fn set_bonuses_title(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BONUSES_TITLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: CastComponentNode"]
  pub const CAST_COMPONENT_NODE_OFFSET: usize = 816;
  #[doc = "source-name: CastComponentNode"]
  pub unsafe fn cast_component_node(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAST_COMPONENT_NODE_OFFSET).cast())
  }
  #[doc = "source-name: CastComponentNode"]
  pub unsafe fn set_cast_component_node(&mut self, value: *mut crate::native::component::gui::AtkComponentNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CAST_COMPONENT_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: CastDifference"]
  pub const CAST_DIFFERENCE_OFFSET: usize = 888;
  #[doc = "source-name: CastDifference"]
  pub unsafe fn cast_difference(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAST_DIFFERENCE_OFFSET).cast())
  }
  #[doc = "source-name: CastDifference"]
  pub unsafe fn set_cast_difference(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CAST_DIFFERENCE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: CastTitle"]
  pub const CAST_TITLE_OFFSET: usize = 840;
  #[doc = "source-name: CastTitle"]
  pub unsafe fn cast_title(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAST_TITLE_OFFSET).cast())
  }
  #[doc = "source-name: CastTitle"]
  pub unsafe fn set_cast_title(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CAST_TITLE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: CastValue"]
  pub const CAST_VALUE_OFFSET: usize = 864;
  #[doc = "source-name: CastValue"]
  pub unsafe fn cast_value(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAST_VALUE_OFFSET).cast())
  }
  #[doc = "source-name: CastValue"]
  pub unsafe fn set_cast_value(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CAST_VALUE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: CategoryText"]
  pub const CATEGORY_TEXT_OFFSET: usize = 960;
  #[doc = "source-name: CategoryText"]
  pub unsafe fn category_text(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CATEGORY_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: CategoryText"]
  pub unsafe fn set_category_text(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CATEGORY_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: ClassJobCategoryGroup"]
  pub const CLASS_JOB_CATEGORY_GROUP_OFFSET: usize = 1256;
  #[doc = "source-name: ClassJobCategoryGroup"]
  pub unsafe fn class_job_category_group(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CLASS_JOB_CATEGORY_GROUP_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ClassJobCategoryGroup"]
  pub unsafe fn set_class_job_category_group(&mut self, value: *mut crate::native::component::gui::AtkComponentNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CLASS_JOB_CATEGORY_GROUP_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: ClassJobCategoryText"]
  pub const CLASS_JOB_CATEGORY_TEXT_OFFSET: usize = 1264;
  #[doc = "source-name: ClassJobCategoryText"]
  pub unsafe fn class_job_category_text(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLASS_JOB_CATEGORY_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: ClassJobCategoryText"]
  pub unsafe fn set_class_job_category_text(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CLASS_JOB_CATEGORY_TEXT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: CollectedImageGroup"]
  pub const COLLECTED_IMAGE_GROUP_OFFSET: usize = 1040;
  #[doc = "source-name: CollectedImageGroup"]
  pub unsafe fn collected_image_group(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLLECTED_IMAGE_GROUP_OFFSET).cast())
  }
  #[doc = "source-name: CollectedImageGroup"]
  pub unsafe fn set_collected_image_group(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::COLLECTED_IMAGE_GROUP_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: ConditionGroup"]
  pub const CONDITION_GROUP_OFFSET: usize = 1224;
  #[doc = "source-name: ConditionGroup"]
  pub unsafe fn condition_group(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONDITION_GROUP_OFFSET).cast())
  }
  #[doc = "source-name: ConditionGroup"]
  pub unsafe fn set_condition_group(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONDITION_GROUP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: ConditionImage"]
  pub const CONDITION_IMAGE_OFFSET: usize = 1232;
  #[doc = "source-name: ConditionImage"]
  pub unsafe fn condition_image(&self) -> *mut crate::native::component::gui::AtkImageNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONDITION_IMAGE_OFFSET).cast())
  }
  #[doc = "source-name: ConditionImage"]
  pub unsafe fn set_condition_image(&mut self, value: *mut crate::native::component::gui::AtkImageNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONDITION_IMAGE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: ConditionLine"]
  pub const CONDITION_LINE_OFFSET: usize = 1328;
  #[doc = "source-name: ConditionLine"]
  pub unsafe fn condition_line(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONDITION_LINE_OFFSET).cast())
  }
  #[doc = "source-name: ConditionLine"]
  pub unsafe fn set_condition_line(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONDITION_LINE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: ConditionValue"]
  pub const CONDITION_VALUE_OFFSET: usize = 1336;
  #[doc = "source-name: ConditionValue"]
  pub unsafe fn condition_value(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONDITION_VALUE_OFFSET).cast())
  }
  #[doc = "source-name: ConditionValue"]
  pub unsafe fn set_condition_value(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONDITION_VALUE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: ControlHints"]
  pub const CONTROL_HINTS_OFFSET: usize = 896;
  #[doc = "source-name: ControlHints"]
  pub unsafe fn control_hints(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTROL_HINTS_OFFSET).cast())
  }
  #[doc = "source-name: ControlHints"]
  pub unsafe fn set_control_hints(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTROL_HINTS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: ControlHintsTextNineGrid"]
  pub const CONTROL_HINTS_TEXT_NINE_GRID_OFFSET: usize = 904;
  #[doc = "source-name: ControlHintsTextNineGrid"]
  pub unsafe fn control_hints_text_nine_grid(&self) -> *mut crate::native::component::gui::AtkComponentTextNineGrid {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTROL_HINTS_TEXT_NINE_GRID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ControlHintsTextNineGrid"]
  pub unsafe fn set_control_hints_text_nine_grid(
    &mut self,
    value: *mut crate::native::component::gui::AtkComponentTextNineGrid
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTROL_HINTS_TEXT_NINE_GRID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: CooldownText"]
  pub const COOLDOWN_TEXT_OFFSET: usize = 1104;
  #[doc = "source-name: CooldownText"]
  pub unsafe fn cooldown_text(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COOLDOWN_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: CooldownText"]
  pub unsafe fn set_cooldown_text(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COOLDOWN_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: CrafterNameText"]
  pub const CRAFTER_NAME_TEXT_OFFSET: usize = 1080;
  #[doc = "source-name: CrafterNameText"]
  pub unsafe fn crafter_name_text(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CRAFTER_NAME_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: CrafterNameText"]
  pub unsafe fn set_crafter_name_text(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CRAFTER_NAME_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: CraftingAndRepairsGroup"]
  pub const CRAFTING_AND_REPAIRS_GROUP_OFFSET: usize = 1304;
  #[doc = "source-name: CraftingAndRepairsGroup"]
  pub unsafe fn crafting_and_repairs_group(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CRAFTING_AND_REPAIRS_GROUP_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CraftingAndRepairsGroup"]
  pub unsafe fn set_crafting_and_repairs_group(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CRAFTING_AND_REPAIRS_GROUP_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: CraftingAndRepairsIcon"]
  pub const CRAFTING_AND_REPAIRS_ICON_OFFSET: usize = 1312;
  #[doc = "source-name: CraftingAndRepairsIcon"]
  pub unsafe fn crafting_and_repairs_icon(&self) -> *mut crate::native::component::gui::AtkImageNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CRAFTING_AND_REPAIRS_ICON_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CraftingAndRepairsIcon"]
  pub unsafe fn set_crafting_and_repairs_icon(&mut self, value: *mut crate::native::component::gui::AtkImageNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CRAFTING_AND_REPAIRS_ICON_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: CraftingAndRepairsTitle"]
  pub const CRAFTING_AND_REPAIRS_TITLE_OFFSET: usize = 1320;
  #[doc = "source-name: CraftingAndRepairsTitle"]
  pub unsafe fn crafting_and_repairs_title(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CRAFTING_AND_REPAIRS_TITLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CraftingAndRepairsTitle"]
  pub unsafe fn set_crafting_and_repairs_title(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CRAFTING_AND_REPAIRS_TITLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: DefenseComponentNode"]
  pub const DEFENSE_COMPONENT_NODE_OFFSET: usize = 808;
  #[doc = "source-name: DefenseComponentNode"]
  pub unsafe fn defense_component_node(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEFENSE_COMPONENT_NODE_OFFSET).cast())
  }
  #[doc = "source-name: DefenseComponentNode"]
  pub unsafe fn set_defense_component_node(&mut self, value: *mut crate::native::component::gui::AtkComponentNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEFENSE_COMPONENT_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: DefenseDifference"]
  pub const DEFENSE_DIFFERENCE_OFFSET: usize = 880;
  #[doc = "source-name: DefenseDifference"]
  pub unsafe fn defense_difference(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEFENSE_DIFFERENCE_OFFSET).cast())
  }
  #[doc = "source-name: DefenseDifference"]
  pub unsafe fn set_defense_difference(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DEFENSE_DIFFERENCE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: DefenseTitle"]
  pub const DEFENSE_TITLE_OFFSET: usize = 832;
  #[doc = "source-name: DefenseTitle"]
  pub unsafe fn defense_title(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEFENSE_TITLE_OFFSET).cast())
  }
  #[doc = "source-name: DefenseTitle"]
  pub unsafe fn set_defense_title(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DEFENSE_TITLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: DefenseValue"]
  pub const DEFENSE_VALUE_OFFSET: usize = 856;
  #[doc = "source-name: DefenseValue"]
  pub unsafe fn defense_value(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEFENSE_VALUE_OFFSET).cast())
  }
  #[doc = "source-name: DefenseValue"]
  pub unsafe fn set_defense_value(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DEFENSE_VALUE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: DescriptionGroup"]
  pub const DESCRIPTION_GROUP_OFFSET: usize = 1064;
  #[doc = "source-name: DescriptionGroup"]
  pub unsafe fn description_group(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DESCRIPTION_GROUP_OFFSET).cast())
  }
  #[doc = "source-name: DescriptionGroup"]
  pub unsafe fn set_description_group(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DESCRIPTION_GROUP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: DescriptionText"]
  pub const DESCRIPTION_TEXT_OFFSET: usize = 1072;
  #[doc = "source-name: DescriptionText"]
  pub unsafe fn description_text(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DESCRIPTION_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: DescriptionText"]
  pub unsafe fn set_description_text(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DESCRIPTION_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: DisplayingItemName"]
  pub const DISPLAYING_ITEM_NAME_OFFSET: usize = 784;
  #[doc = "source-name: DisplayingItemName"]
  pub unsafe fn displaying_item_name(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DISPLAYING_ITEM_NAME_OFFSET).cast())
  }
  #[doc = "source-name: DisplayingItemName"]
  pub unsafe fn set_displaying_item_name(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DISPLAYING_ITEM_NAME_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: EffectsDescription"]
  pub const EFFECTS_DESCRIPTION_OFFSET: usize = 1128;
  #[doc = "source-name: EffectsDescription"]
  pub unsafe fn effects_description(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EFFECTS_DESCRIPTION_OFFSET).cast())
  }
  #[doc = "source-name: EffectsDescription"]
  pub unsafe fn set_effects_description(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EFFECTS_DESCRIPTION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: EffectsGroup"]
  pub const EFFECTS_GROUP_OFFSET: usize = 1112;
  #[doc = "source-name: EffectsGroup"]
  pub unsafe fn effects_group(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EFFECTS_GROUP_OFFSET).cast())
  }
  #[doc = "source-name: EffectsGroup"]
  pub unsafe fn set_effects_group(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EFFECTS_GROUP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: EffectsTitle"]
  pub const EFFECTS_TITLE_OFFSET: usize = 1120;
  #[doc = "source-name: EffectsTitle"]
  pub unsafe fn effects_title(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EFFECTS_TITLE_OFFSET).cast())
  }
  #[doc = "source-name: EffectsTitle"]
  pub unsafe fn set_effects_title(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EFFECTS_TITLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: EquipRestrictionGroup"]
  pub const EQUIP_RESTRICTION_GROUP_OFFSET: usize = 1240;
  #[doc = "source-name: EquipRestrictionGroup"]
  pub unsafe fn equip_restriction_group(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EQUIP_RESTRICTION_GROUP_OFFSET).cast())
  }
  #[doc = "source-name: EquipRestrictionGroup"]
  pub unsafe fn set_equip_restriction_group(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EQUIP_RESTRICTION_GROUP_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: FcCrestIconGroup"]
  pub const FC_CREST_ICON_GROUP_OFFSET: usize = 1016;
  #[doc = "source-name: FcCrestIconGroup"]
  pub unsafe fn fc_crest_icon_group(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FC_CREST_ICON_GROUP_OFFSET).cast())
  }
  #[doc = "source-name: FcCrestIconGroup"]
  pub unsafe fn set_fc_crest_icon_group(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FC_CREST_ICON_GROUP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: FledglingGroup"]
  pub const FLEDGLING_GROUP_OFFSET: usize = 1136;
  #[doc = "source-name: FledglingGroup"]
  pub unsafe fn fledgling_group(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLEDGLING_GROUP_OFFSET).cast())
  }
  #[doc = "source-name: FledglingGroup"]
  pub unsafe fn set_fledgling_group(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FLEDGLING_GROUP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: FledglingTitle"]
  pub const FLEDGLING_TITLE_OFFSET: usize = 1144;
  #[doc = "source-name: FledglingTitle"]
  pub unsafe fn fledgling_title(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLEDGLING_TITLE_OFFSET).cast())
  }
  #[doc = "source-name: FledglingTitle"]
  pub unsafe fn set_fledgling_title(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FLEDGLING_TITLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: GlamourDresserIconGroup"]
  pub const GLAMOUR_DRESSER_ICON_GROUP_OFFSET: usize = 1024;
  #[doc = "source-name: GlamourDresserIconGroup"]
  pub unsafe fn glamour_dresser_icon_group(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::GLAMOUR_DRESSER_ICON_GROUP_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: GlamourDresserIconGroup"]
  pub unsafe fn set_glamour_dresser_icon_group(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GLAMOUR_DRESSER_ICON_GROUP_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: GlamourItemName"]
  pub const GLAMOUR_ITEM_NAME_OFFSET: usize = 680;
  #[doc = "source-name: GlamourItemName"]
  pub unsafe fn glamour_item_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GLAMOUR_ITEM_NAME_OFFSET).cast())
  }
  #[doc = "source-name: GlamourItemName"]
  pub unsafe fn set_glamour_item_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GLAMOUR_ITEM_NAME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: HeaderGroup"]
  pub const HEADER_GROUP_OFFSET: usize = 944;
  #[doc = "source-name: HeaderGroup"]
  pub unsafe fn header_group(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HEADER_GROUP_OFFSET).cast())
  }
  #[doc = "source-name: HeaderGroup"]
  pub unsafe fn set_header_group(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HEADER_GROUP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: HeaderIconsGroup"]
  pub const HEADER_ICONS_GROUP_OFFSET: usize = 1008;
  #[doc = "source-name: HeaderIconsGroup"]
  pub unsafe fn header_icons_group(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HEADER_ICONS_GROUP_OFFSET).cast())
  }
  #[doc = "source-name: HeaderIconsGroup"]
  pub unsafe fn set_header_icons_group(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HEADER_ICONS_GROUP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: HeaderStatsGroup"]
  pub const HEADER_STATS_GROUP_OFFSET: usize = 792;
  #[doc = "source-name: HeaderStatsGroup"]
  pub unsafe fn header_stats_group(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HEADER_STATS_GROUP_OFFSET).cast())
  }
  #[doc = "source-name: HeaderStatsGroup"]
  pub unsafe fn set_header_stats_group(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HEADER_STATS_GROUP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: ItemIcon"]
  pub const ITEM_ICON_OFFSET: usize = 968;
  #[doc = "source-name: ItemIcon"]
  pub unsafe fn item_icon(&self) -> *mut crate::native::component::gui::AtkComponentIcon {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_ICON_OFFSET).cast())
  }
  #[doc = "source-name: ItemIcon"]
  pub unsafe fn set_item_icon(&mut self, value: *mut crate::native::component::gui::AtkComponentIcon) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_ICON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: ItemLevelText"]
  pub const ITEM_LEVEL_TEXT_OFFSET: usize = 1248;
  #[doc = "source-name: ItemLevelText"]
  pub unsafe fn item_level_text(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_LEVEL_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: ItemLevelText"]
  pub unsafe fn set_item_level_text(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ITEM_LEVEL_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: ItemName"]
  pub const ITEM_NAME_OFFSET: usize = 576;
  #[doc = "source-name: ItemName"]
  pub unsafe fn item_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_NAME_OFFSET).cast())
  }
  #[doc = "source-name: ItemName"]
  pub unsafe fn set_item_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: ItemNameText"]
  pub const ITEM_NAME_TEXT_OFFSET: usize = 952;
  #[doc = "source-name: ItemNameText"]
  pub unsafe fn item_name_text(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_NAME_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: ItemNameText"]
  pub unsafe fn set_item_name_text(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ITEM_NAME_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: LevelGroup"]
  pub const LEVEL_GROUP_OFFSET: usize = 1272;
  #[doc = "source-name: LevelGroup"]
  pub unsafe fn level_group(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEVEL_GROUP_OFFSET).cast())
  }
  #[doc = "source-name: LevelGroup"]
  pub unsafe fn set_level_group(&mut self, value: *mut crate::native::component::gui::AtkComponentNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LEVEL_GROUP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: LevelText"]
  pub const LEVEL_TEXT_OFFSET: usize = 1280;
  #[doc = "source-name: LevelText"]
  pub unsafe fn level_text(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEVEL_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: LevelText"]
  pub unsafe fn set_level_text(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LEVEL_TEXT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: MagicDefenseComponentNode"]
  pub const MAGIC_DEFENSE_COMPONENT_NODE_OFFSET: usize = 800;
  #[doc = "source-name: MagicDefenseComponentNode"]
  pub unsafe fn magic_defense_component_node(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MAGIC_DEFENSE_COMPONENT_NODE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MagicDefenseComponentNode"]
  pub unsafe fn set_magic_defense_component_node(
    &mut self,
    value: *mut crate::native::component::gui::AtkComponentNode
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MAGIC_DEFENSE_COMPONENT_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: MagicDefenseDifference"]
  pub const MAGIC_DEFENSE_DIFFERENCE_OFFSET: usize = 872;
  #[doc = "source-name: MagicDefenseDifference"]
  pub unsafe fn magic_defense_difference(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MAGIC_DEFENSE_DIFFERENCE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MagicDefenseDifference"]
  pub unsafe fn set_magic_defense_difference(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MAGIC_DEFENSE_DIFFERENCE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: MagicDefenseTitle"]
  pub const MAGIC_DEFENSE_TITLE_OFFSET: usize = 824;
  #[doc = "source-name: MagicDefenseTitle"]
  pub unsafe fn magic_defense_title(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAGIC_DEFENSE_TITLE_OFFSET).cast())
  }
  #[doc = "source-name: MagicDefenseTitle"]
  pub unsafe fn set_magic_defense_title(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MAGIC_DEFENSE_TITLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: MagicDefenseValue"]
  pub const MAGIC_DEFENSE_VALUE_OFFSET: usize = 848;
  #[doc = "source-name: MagicDefenseValue"]
  pub unsafe fn magic_defense_value(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAGIC_DEFENSE_VALUE_OFFSET).cast())
  }
  #[doc = "source-name: MagicDefenseValue"]
  pub unsafe fn set_magic_defense_value(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MAGIC_DEFENSE_VALUE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: MarketableGroup"]
  pub const MARKETABLE_GROUP_OFFSET: usize = 1048;
  #[doc = "source-name: MarketableGroup"]
  pub unsafe fn marketable_group(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MARKETABLE_GROUP_OFFSET).cast())
  }
  #[doc = "source-name: MarketableGroup"]
  pub unsafe fn set_marketable_group(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MARKETABLE_GROUP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: MarketableText"]
  pub const MARKETABLE_TEXT_OFFSET: usize = 1056;
  #[doc = "source-name: MarketableText"]
  pub unsafe fn marketable_text(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MARKETABLE_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: MarketableText"]
  pub unsafe fn set_marketable_text(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MARKETABLE_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: MateriaGroup"]
  pub const MATERIA_GROUP_OFFSET: usize = 1448;
  #[doc = "source-name: MateriaGroup"]
  pub unsafe fn materia_group(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIA_GROUP_OFFSET).cast())
  }
  #[doc = "source-name: MateriaGroup"]
  pub unsafe fn set_materia_group(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MATERIA_GROUP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: MateriaTitle"]
  pub const MATERIA_TITLE_OFFSET: usize = 1456;
  #[doc = "source-name: MateriaTitle"]
  pub unsafe fn materia_title(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIA_TITLE_OFFSET).cast())
  }
  #[doc = "source-name: MateriaTitle"]
  pub unsafe fn set_materia_title(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MATERIA_TITLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: MaterializeText"]
  pub const MATERIALIZE_TEXT_OFFSET: usize = 1432;
  #[doc = "source-name: MaterializeText"]
  pub unsafe fn materialize_text(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIALIZE_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: MaterializeText"]
  pub unsafe fn set_materialize_text(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MATERIALIZE_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: MaterialsLine"]
  pub const MATERIALS_LINE_OFFSET: usize = 1384;
  #[doc = "source-name: MaterialsLine"]
  pub unsafe fn materials_line(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIALS_LINE_OFFSET).cast())
  }
  #[doc = "source-name: MaterialsLine"]
  pub unsafe fn set_materials_line(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MATERIALS_LINE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: MaterialsValue"]
  pub const MATERIALS_VALUE_OFFSET: usize = 1392;
  #[doc = "source-name: MaterialsValue"]
  pub unsafe fn materials_value(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIALS_VALUE_OFFSET).cast())
  }
  #[doc = "source-name: MaterialsValue"]
  pub unsafe fn set_materials_value(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MATERIALS_VALUE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: OffsetX"]
  pub const OFFSET_X_OFFSET: usize = 1972;
  #[doc = "source-name: OffsetX"]
  pub unsafe fn offset_x(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OFFSET_X_OFFSET).cast())
  }
  #[doc = "source-name: OffsetX"]
  pub unsafe fn set_offset_x(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OFFSET_X_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: OffsetY"]
  pub const OFFSET_Y_OFFSET: usize = 1974;
  #[doc = "source-name: OffsetY"]
  pub unsafe fn offset_y(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OFFSET_Y_OFFSET).cast())
  }
  #[doc = "source-name: OffsetY"]
  pub unsafe fn set_offset_y(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OFFSET_Y_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: QuantityText"]
  pub const QUANTITY_TEXT_OFFSET: usize = 1000;
  #[doc = "source-name: QuantityText"]
  pub unsafe fn quantity_text(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUANTITY_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: QuantityText"]
  pub unsafe fn set_quantity_text(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::QUANTITY_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: QuickRepairsLine"]
  pub const QUICK_REPAIRS_LINE_OFFSET: usize = 1400;
  #[doc = "source-name: QuickRepairsLine"]
  pub unsafe fn quick_repairs_line(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUICK_REPAIRS_LINE_OFFSET).cast())
  }
  #[doc = "source-name: QuickRepairsLine"]
  pub unsafe fn set_quick_repairs_line(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::QUICK_REPAIRS_LINE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: QuickRepairsValue"]
  pub const QUICK_REPAIRS_VALUE_OFFSET: usize = 1408;
  #[doc = "source-name: QuickRepairsValue"]
  pub unsafe fn quick_repairs_value(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUICK_REPAIRS_VALUE_OFFSET).cast())
  }
  #[doc = "source-name: QuickRepairsValue"]
  pub unsafe fn set_quick_repairs_value(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::QUICK_REPAIRS_VALUE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: RepairLine"]
  pub const REPAIR_LINE_OFFSET: usize = 1368;
  #[doc = "source-name: RepairLine"]
  pub unsafe fn repair_line(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REPAIR_LINE_OFFSET).cast())
  }
  #[doc = "source-name: RepairLine"]
  pub unsafe fn set_repair_line(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::REPAIR_LINE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: RepairValue"]
  pub const REPAIR_VALUE_OFFSET: usize = 1376;
  #[doc = "source-name: RepairValue"]
  pub unsafe fn repair_value(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REPAIR_VALUE_OFFSET).cast())
  }
  #[doc = "source-name: RepairValue"]
  pub unsafe fn set_repair_value(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::REPAIR_VALUE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: RootNodeAgain"]
  pub const ROOT_NODE_AGAIN_OFFSET: usize = 920;
  #[doc = "source-name: RootNodeAgain"]
  pub unsafe fn root_node_again(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROOT_NODE_AGAIN_OFFSET).cast())
  }
  #[doc = "source-name: RootNodeAgain"]
  pub unsafe fn set_root_node_again(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ROOT_NODE_AGAIN_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: ShopSellingPriceGroup"]
  pub const SHOP_SELLING_PRICE_GROUP_OFFSET: usize = 1088;
  #[doc = "source-name: ShopSellingPriceGroup"]
  pub unsafe fn shop_selling_price_group(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SHOP_SELLING_PRICE_GROUP_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ShopSellingPriceGroup"]
  pub unsafe fn set_shop_selling_price_group(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SHOP_SELLING_PRICE_GROUP_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: ShopSellingPriceText"]
  pub const SHOP_SELLING_PRICE_TEXT_OFFSET: usize = 1096;
  #[doc = "source-name: ShopSellingPriceText"]
  pub unsafe fn shop_selling_price_text(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHOP_SELLING_PRICE_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: ShopSellingPriceText"]
  pub unsafe fn set_shop_selling_price_text(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SHOP_SELLING_PRICE_TEXT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: SpiritbondConditionCrestGroup"]
  pub const SPIRITBOND_CONDITION_CREST_GROUP_OFFSET: usize = 1200;
  #[doc = "source-name: SpiritbondConditionCrestGroup"]
  pub unsafe fn spiritbond_condition_crest_group(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SPIRITBOND_CONDITION_CREST_GROUP_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SpiritbondConditionCrestGroup"]
  pub unsafe fn set_spiritbond_condition_crest_group(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SPIRITBOND_CONDITION_CREST_GROUP_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: SpiritbondGroup"]
  pub const SPIRITBOND_GROUP_OFFSET: usize = 1208;
  #[doc = "source-name: SpiritbondGroup"]
  pub unsafe fn spiritbond_group(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SPIRITBOND_GROUP_OFFSET).cast())
  }
  #[doc = "source-name: SpiritbondGroup"]
  pub unsafe fn set_spiritbond_group(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SPIRITBOND_GROUP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: SpiritbondImage"]
  pub const SPIRITBOND_IMAGE_OFFSET: usize = 1216;
  #[doc = "source-name: SpiritbondImage"]
  pub unsafe fn spiritbond_image(&self) -> *mut crate::native::component::gui::AtkImageNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SPIRITBOND_IMAGE_OFFSET).cast())
  }
  #[doc = "source-name: SpiritbondImage"]
  pub unsafe fn set_spiritbond_image(&mut self, value: *mut crate::native::component::gui::AtkImageNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SPIRITBOND_IMAGE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: SpiritbondLabel"]
  pub const SPIRITBOND_LABEL_OFFSET: usize = 1352;
  #[doc = "source-name: SpiritbondLabel"]
  pub unsafe fn spiritbond_label(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SPIRITBOND_LABEL_OFFSET).cast())
  }
  #[doc = "source-name: SpiritbondLabel"]
  pub unsafe fn set_spiritbond_label(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SPIRITBOND_LABEL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: SpiritbondLine"]
  pub const SPIRITBOND_LINE_OFFSET: usize = 1344;
  #[doc = "source-name: SpiritbondLine"]
  pub unsafe fn spiritbond_line(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SPIRITBOND_LINE_OFFSET).cast())
  }
  #[doc = "source-name: SpiritbondLine"]
  pub unsafe fn set_spiritbond_line(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SPIRITBOND_LINE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: SpiritbondValue"]
  pub const SPIRITBOND_VALUE_OFFSET: usize = 1360;
  #[doc = "source-name: SpiritbondValue"]
  pub unsafe fn spiritbond_value(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SPIRITBOND_VALUE_OFFSET).cast())
  }
  #[doc = "source-name: SpiritbondValue"]
  pub unsafe fn set_spiritbond_value(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SPIRITBOND_VALUE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: UniqueText"]
  pub const UNIQUE_TEXT_OFFSET: usize = 976;
  #[doc = "source-name: UniqueText"]
  pub unsafe fn unique_text(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNIQUE_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: UniqueText"]
  pub unsafe fn set_unique_text(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNIQUE_TEXT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: Unk3A0"]
  pub const UNK3A0_OFFSET: usize = 928;
  #[doc = "source-name: Unk3A0"]
  pub unsafe fn unk3a0(&self) -> *mut crate::native::component::gui::AtkCollisionNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK3A0_OFFSET).cast())
  }
  #[doc = "source-name: Unk3A0"]
  pub unsafe fn set_unk3a0(&mut self, value: *mut crate::native::component::gui::AtkCollisionNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK3A0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: Unk3A8"]
  pub const UNK3A8_OFFSET: usize = 936;
  #[doc = "source-name: Unk3A8"]
  pub unsafe fn unk3a8(&self) -> *mut crate::native::component::gui::AtkCollisionNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK3A8_OFFSET).cast())
  }
  #[doc = "source-name: Unk3A8"]
  pub unsafe fn set_unk3a8(&mut self, value: *mut crate::native::component::gui::AtkCollisionNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK3A8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: Unk498"]
  pub const UNK498_OFFSET: usize = 1176;
  #[doc = "source-name: Unk498"]
  pub unsafe fn unk498(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK498_OFFSET).cast())
  }
  #[doc = "source-name: Unk498"]
  pub unsafe fn set_unk498(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK498_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: Unk4A0"]
  pub const UNK4A0_OFFSET: usize = 1184;
  #[doc = "source-name: Unk4A0"]
  pub unsafe fn unk4a0(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK4A0_OFFSET).cast())
  }
  #[doc = "source-name: Unk4A0"]
  pub unsafe fn set_unk4a0(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK4A0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: Unk4A8"]
  pub const UNK4A8_OFFSET: usize = 1192;
  #[doc = "source-name: Unk4A8"]
  pub unsafe fn unk4a8(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK4A8_OFFSET).cast())
  }
  #[doc = "source-name: Unk4A8"]
  pub unsafe fn set_unk4a8(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK4A8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: Unk508Group"]
  pub const UNK508_GROUP_OFFSET: usize = 1288;
  #[doc = "source-name: Unk508Group"]
  pub unsafe fn unk508_group(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK508_GROUP_OFFSET).cast())
  }
  #[doc = "source-name: Unk508Group"]
  pub unsafe fn set_unk508_group(&mut self, value: *mut crate::native::component::gui::AtkComponentNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK508_GROUP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: Unk510Text"]
  pub const UNK510_TEXT_OFFSET: usize = 1296;
  #[doc = "source-name: Unk510Text"]
  pub unsafe fn unk510_text(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK510_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: Unk510Text"]
  pub unsafe fn set_unk510_text(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK510_TEXT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: Unk720"]
  pub const UNK720_OFFSET: usize = 1824;
  #[doc = "source-name: Unk720"]
  pub unsafe fn unk720(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK720_OFFSET).cast())
  }
  #[doc = "source-name: Unk720"]
  pub unsafe fn set_unk720(&mut self, value: *mut crate::native::component::gui::AtkComponentNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK720_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: Unk728"]
  pub const UNK728_OFFSET: usize = 1832;
  #[doc = "source-name: Unk728"]
  pub unsafe fn unk728(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK728_OFFSET).cast())
  }
  #[doc = "source-name: Unk728"]
  pub unsafe fn set_unk728(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK728_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: Unk730"]
  pub const UNK730_OFFSET: usize = 1840;
  #[doc = "source-name: Unk730"]
  pub unsafe fn unk730(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK730_OFFSET).cast())
  }
  #[doc = "source-name: Unk730"]
  pub unsafe fn set_unk730(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK730_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: Unk738"]
  pub const UNK738_OFFSET: usize = 1848;
  #[doc = "source-name: Unk738"]
  pub unsafe fn unk738(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK738_OFFSET).cast())
  }
  #[doc = "source-name: Unk738"]
  pub unsafe fn set_unk738(&mut self, value: *mut crate::native::component::gui::AtkComponentNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK738_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: Unk740"]
  pub const UNK740_OFFSET: usize = 1856;
  #[doc = "source-name: Unk740"]
  pub unsafe fn unk740(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK740_OFFSET).cast())
  }
  #[doc = "source-name: Unk740"]
  pub unsafe fn set_unk740(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK740_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: Unk748"]
  pub const UNK748_OFFSET: usize = 1864;
  #[doc = "source-name: Unk748"]
  pub unsafe fn unk748(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK748_OFFSET).cast())
  }
  #[doc = "source-name: Unk748"]
  pub unsafe fn set_unk748(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK748_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: Unk750"]
  pub const UNK750_OFFSET: usize = 1872;
  #[doc = "source-name: Unk750"]
  pub unsafe fn unk750(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK750_OFFSET).cast())
  }
  #[doc = "source-name: Unk750"]
  pub unsafe fn set_unk750(&mut self, value: *mut crate::native::component::gui::AtkComponentNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK750_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: Unk758"]
  pub const UNK758_OFFSET: usize = 1880;
  #[doc = "source-name: Unk758"]
  pub unsafe fn unk758(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK758_OFFSET).cast())
  }
  #[doc = "source-name: Unk758"]
  pub unsafe fn set_unk758(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK758_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: Unk760"]
  pub const UNK760_OFFSET: usize = 1888;
  #[doc = "source-name: Unk760"]
  pub unsafe fn unk760(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK760_OFFSET).cast())
  }
  #[doc = "source-name: Unk760"]
  pub unsafe fn set_unk760(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK760_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: Unk768"]
  pub const UNK768_OFFSET: usize = 1896;
  #[doc = "source-name: Unk768"]
  pub unsafe fn unk768(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK768_OFFSET).cast())
  }
  #[doc = "source-name: Unk768"]
  pub unsafe fn set_unk768(&mut self, value: *mut crate::native::component::gui::AtkComponentNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK768_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: Unk770"]
  pub const UNK770_OFFSET: usize = 1904;
  #[doc = "source-name: Unk770"]
  pub unsafe fn unk770(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK770_OFFSET).cast())
  }
  #[doc = "source-name: Unk770"]
  pub unsafe fn set_unk770(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK770_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: Unk778"]
  pub const UNK778_OFFSET: usize = 1912;
  #[doc = "source-name: Unk778"]
  pub unsafe fn unk778(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK778_OFFSET).cast())
  }
  #[doc = "source-name: Unk778"]
  pub unsafe fn set_unk778(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK778_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: Unk780"]
  pub const UNK780_OFFSET: usize = 1920;
  #[doc = "source-name: Unk780"]
  pub unsafe fn unk780(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK780_OFFSET).cast())
  }
  #[doc = "source-name: Unk780"]
  pub unsafe fn set_unk780(&mut self, value: *mut crate::native::component::gui::AtkComponentNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK780_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: Unk788"]
  pub const UNK788_OFFSET: usize = 1928;
  #[doc = "source-name: Unk788"]
  pub unsafe fn unk788(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK788_OFFSET).cast())
  }
  #[doc = "source-name: Unk788"]
  pub unsafe fn set_unk788(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK788_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: Unk790"]
  pub const UNK790_OFFSET: usize = 1936;
  #[doc = "source-name: Unk790"]
  pub unsafe fn unk790(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK790_OFFSET).cast())
  }
  #[doc = "source-name: Unk790"]
  pub unsafe fn set_unk790(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK790_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: Unk798"]
  pub const UNK798_OFFSET: usize = 1944;
  #[doc = "source-name: Unk798"]
  pub unsafe fn unk798(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK798_OFFSET).cast())
  }
  #[doc = "source-name: Unk798"]
  pub unsafe fn set_unk798(&mut self, value: *mut crate::native::component::gui::AtkComponentNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK798_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: Unk7A0"]
  pub const UNK7A0_OFFSET: usize = 1952;
  #[doc = "source-name: Unk7A0"]
  pub unsafe fn unk7a0(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK7A0_OFFSET).cast())
  }
  #[doc = "source-name: Unk7A0"]
  pub unsafe fn set_unk7a0(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK7A0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: Unk7A8"]
  pub const UNK7A8_OFFSET: usize = 1960;
  #[doc = "source-name: Unk7A8"]
  pub unsafe fn unk7a8(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK7A8_OFFSET).cast())
  }
  #[doc = "source-name: Unk7A8"]
  pub unsafe fn set_unk7a8(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK7A8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: UntradableText"]
  pub const UNTRADABLE_TEXT_OFFSET: usize = 992;
  #[doc = "source-name: UntradableText"]
  pub unsafe fn untradable_text(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNTRADABLE_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: UntradableText"]
  pub unsafe fn set_untradable_text(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNTRADABLE_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::addon_item_detail_members::AddonItemDetailVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::addon_item_detail_members::AddonItemDetailVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: _bonuses"]
  pub const _BONUSES_OFFSET: usize = 1728;
  #[doc = "source-name: _bonuses"]
  pub unsafe fn _bonuses(&self) -> [crate::native::client::ui::addon_item_detail_members::BonusEntry; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_BONUSES_OFFSET).cast())
  }
  #[doc = "source-name: _bonuses"]
  pub unsafe fn set__bonuses(&mut self, value: [crate::native::client::ui::addon_item_detail_members::BonusEntry; 4]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_BONUSES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: _materiaLines"]
  pub const _MATERIA_LINES_OFFSET: usize = 1464;
  #[doc = "source-name: _materiaLines"]
  pub unsafe fn _materia_lines(&self) -> [crate::native::client::ui::addon_item_detail_members::MateriaEntry; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MATERIA_LINES_OFFSET).cast())
  }
  #[doc = "source-name: _materiaLines"]
  pub unsafe fn set__materia_lines(
    &mut self,
    value: [crate::native::client::ui::addon_item_detail_members::MateriaEntry; 5]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_MATERIA_LINES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: AddonItemDetailBase.Alpha"]
  pub const BASE_ADDON_ITEM_DETAIL_BASE_ALPHA_OFFSET: usize = 493;
  #[doc = "source-name: AddonItemDetailBase.Alpha"]
  pub unsafe fn base_addon_item_detail_base_alpha_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ITEM_DETAIL_BASE_ALPHA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: AddonItemDetailBase.AtkUnitBase"]
  pub const BASE_ADDON_ITEM_DETAIL_BASE_ATK_UNIT_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AddonItemDetailBase.AtkUnitBase"]
  pub unsafe fn base_addon_item_detail_base_atk_unit_base_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUnitBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ITEM_DETAIL_BASE_ATK_UNIT_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: AddonItemDetailBase.AtkValues"]
  pub const BASE_ADDON_ITEM_DETAIL_BASE_ATK_VALUES_OFFSET: usize = 376;
  #[doc = "source-name: AddonItemDetailBase.AtkValues"]
  pub unsafe fn base_addon_item_detail_base_atk_values_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkValue {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ITEM_DETAIL_BASE_ATK_VALUES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: AddonItemDetailBase.AtkValuesCount"]
  pub const BASE_ADDON_ITEM_DETAIL_BASE_ATK_VALUES_COUNT_OFFSET: usize = 482;
  #[doc = "source-name: AddonItemDetailBase.AtkValuesCount"]
  pub unsafe fn base_addon_item_detail_base_atk_values_count_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ITEM_DETAIL_BASE_ATK_VALUES_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: AddonItemDetailBase.BlockedParentId"]
  pub const BASE_ADDON_ITEM_DETAIL_BASE_BLOCKED_PARENT_ID_OFFSET: usize = 490;
  #[doc = "source-name: AddonItemDetailBase.BlockedParentId"]
  pub unsafe fn base_addon_item_detail_base_blocked_parent_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ITEM_DETAIL_BASE_BLOCKED_PARENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: AddonItemDetailBase.CachedAtkValueStrings"]
  pub const BASE_ADDON_ITEM_DETAIL_BASE_CACHED_ATK_VALUE_STRINGS_OFFSET: usize = 384;
  #[doc = "source-name: AddonItemDetailBase.CachedAtkValueStrings"]
  pub unsafe fn base_addon_item_detail_base_cached_atk_value_strings_ptr(
    &self
  ) -> *const crate::native::std::StdVector__interopgenerator_runtime_cstringpointer {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ITEM_DETAIL_BASE_CACHED_ATK_VALUE_STRINGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonItemDetail {
  #[doc = "source-name: AddonItemDetailBase.CollisionNodeList"]
  pub const BASE_ADDON_ITEM_DETAIL_BASE_COLLISION_NODE_LIST_OFFSET: usize = 496;
  #[doc = "source-name: AddonItemDetailBase.CollisionNodeList"]
  pub unsafe fn base_addon_item_detail_base_collision_node_list_ptr(
    &self
  ) -> *const *mut *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ITEM_DETAIL_BASE_COLLISION_NODE_LIST_OFFSET)
      .cast()
  }
}
