// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkDragDropManager {
  pub __storage: [u8; 200]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropManager {
  #[doc = "source-name: AtkEventListener"]
  pub const ATK_EVENT_LISTENER_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventListener"]
  pub unsafe fn atk_event_listener(&self) -> crate::native::component::gui::AtkEventListener {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_EVENT_LISTENER_OFFSET).cast())
  }
  #[doc = "source-name: AtkEventListener"]
  pub unsafe fn set_atk_event_listener(&mut self, value: crate::native::component::gui::AtkEventListener) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_EVENT_LISTENER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropManager {
  #[doc = "source-name: AtkStage"]
  pub const ATK_STAGE_OFFSET: usize = 144;
  #[doc = "source-name: AtkStage"]
  pub unsafe fn atk_stage(&self) -> *mut crate::native::component::gui::AtkStage {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_STAGE_OFFSET).cast())
  }
  #[doc = "source-name: AtkStage"]
  pub unsafe fn set_atk_stage(&mut self, value: *mut crate::native::component::gui::AtkStage) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ATK_STAGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropManager {
  #[doc = "source-name: DragDrop1"]
  pub const DRAG_DROP1_OFFSET: usize = 152;
  #[doc = "source-name: DragDrop1"]
  pub unsafe fn drag_drop1(&self) -> *mut crate::native::component::gui::AtkDragDropInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAG_DROP1_OFFSET).cast())
  }
  #[doc = "source-name: DragDrop1"]
  pub unsafe fn set_drag_drop1(&mut self, value: *mut crate::native::component::gui::AtkDragDropInterface) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DRAG_DROP1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropManager {
  #[doc = "source-name: DragDrop2"]
  pub const DRAG_DROP2_OFFSET: usize = 160;
  #[doc = "source-name: DragDrop2"]
  pub unsafe fn drag_drop2(&self) -> *mut crate::native::component::gui::AtkDragDropInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAG_DROP2_OFFSET).cast())
  }
  #[doc = "source-name: DragDrop2"]
  pub unsafe fn set_drag_drop2(&mut self, value: *mut crate::native::component::gui::AtkDragDropInterface) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DRAG_DROP2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropManager {
  #[doc = "source-name: DragDropS"]
  pub const DRAG_DROP_S_OFFSET: usize = 168;
  #[doc = "source-name: DragDropS"]
  pub unsafe fn drag_drop_s(&self) -> *mut crate::native::component::gui::AtkComponentDragDrop {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAG_DROP_S_OFFSET).cast())
  }
  #[doc = "source-name: DragDropS"]
  pub unsafe fn set_drag_drop_s(&mut self, value: *mut crate::native::component::gui::AtkComponentDragDrop) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DRAG_DROP_S_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropManager {
  #[doc = "source-name: DragDropTypeMaskGetter"]
  pub const DRAG_DROP_TYPE_MASK_GETTER_OFFSET: usize = 176;
  #[doc = "source-name: DragDropTypeMaskGetter"]
  pub unsafe fn drag_drop_type_mask_getter(&self) -> u64 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DRAG_DROP_TYPE_MASK_GETTER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DragDropTypeMaskGetter"]
  pub unsafe fn set_drag_drop_type_mask_getter(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DRAG_DROP_TYPE_MASK_GETTER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropManager {
  #[doc = "source-name: DragStartX"]
  pub const DRAG_START_X_OFFSET: usize = 184;
  #[doc = "source-name: DragStartX"]
  pub unsafe fn drag_start_x(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAG_START_X_OFFSET).cast())
  }
  #[doc = "source-name: DragStartX"]
  pub unsafe fn set_drag_start_x(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DRAG_START_X_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropManager {
  #[doc = "source-name: DragStartY"]
  pub const DRAG_START_Y_OFFSET: usize = 186;
  #[doc = "source-name: DragStartY"]
  pub unsafe fn drag_start_y(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAG_START_Y_OFFSET).cast())
  }
  #[doc = "source-name: DragStartY"]
  pub unsafe fn set_drag_start_y(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DRAG_START_Y_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropManager {
  #[doc = "source-name: IsDragging"]
  pub const IS_DRAGGING_OFFSET: usize = 188;
  #[doc = "source-name: IsDragging"]
  pub unsafe fn is_dragging(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_DRAGGING_OFFSET).cast())
  }
  #[doc = "source-name: IsDragging"]
  pub unsafe fn set_is_dragging(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_DRAGGING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropManager {
  #[doc = "source-name: IsNotDiscarding"]
  pub const IS_NOT_DISCARDING_OFFSET: usize = 191;
  #[doc = "source-name: IsNotDiscarding"]
  pub unsafe fn is_not_discarding(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_NOT_DISCARDING_OFFSET).cast())
  }
  #[doc = "source-name: IsNotDiscarding"]
  pub unsafe fn set_is_not_discarding(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_NOT_DISCARDING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropManager {
  #[doc = "source-name: MouseMoved"]
  pub const MOUSE_MOVED_OFFSET: usize = 190;
  #[doc = "source-name: MouseMoved"]
  pub unsafe fn mouse_moved(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUSE_MOVED_OFFSET).cast())
  }
  #[doc = "source-name: MouseMoved"]
  pub unsafe fn set_mouse_moved(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MOUSE_MOVED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropManager {
  #[doc = "source-name: PayloadContainer"]
  pub const PAYLOAD_CONTAINER_OFFSET: usize = 8;
  #[doc = "source-name: PayloadContainer"]
  pub unsafe fn payload_container(&self) -> crate::native::component::gui::AtkDragDropPayloadContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PAYLOAD_CONTAINER_OFFSET).cast())
  }
  #[doc = "source-name: PayloadContainer"]
  pub unsafe fn set_payload_container(&mut self, value: crate::native::component::gui::AtkDragDropPayloadContainer) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PAYLOAD_CONTAINER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropManager {
  #[doc = "source-name: ReclickToDrop"]
  pub const RECLICK_TO_DROP_OFFSET: usize = 189;
  #[doc = "source-name: ReclickToDrop"]
  pub unsafe fn reclick_to_drop(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RECLICK_TO_DROP_OFFSET).cast())
  }
  #[doc = "source-name: ReclickToDrop"]
  pub unsafe fn set_reclick_to_drop(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RECLICK_TO_DROP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropManager {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::gui::atk_drag_drop_manager_members::AtkDragDropManagerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_drag_drop_manager_members::AtkDragDropManagerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropManager {
  #[doc = "source-name: AtkEventListener.VirtualTable"]
  pub const BASE_ATK_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventListener.VirtualTable"]
  pub unsafe fn base_atk_event_listener_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_event_listener_members::AtkEventListenerVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkDragDropManager {
  pub const DRAG_DROP_TYPE_MASK_GETTER_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:global::FFXIVClientStructs.FFXIV.Component.GUI.DragDropType)->ulong";
  pub const DRAG_DROP_TYPE_MASK_GETTER_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkDragDropPayloadContainer {
  #[doc = "source-name: Int1"]
  pub int1: i32,
  #[doc = "source-name: Int2"]
  pub int2: i32,
  #[doc = "source-name: Unk8"]
  pub unk8: u64,
  #[doc = "source-name: AtkValue"]
  pub atk_value: *mut crate::native::component::gui::AtkValue,
  #[doc = "source-name: Text"]
  pub text: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Flags"]
  pub flags: u32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct DragDropType(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: AOZNotebook_Action"]
  pub const AOZ_NOTEBOOK_ACTION: Self = Self(81);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Action"]
  pub const ACTION: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar"]
  pub const ACTION_BAR: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar_Action"]
  pub const ACTION_BAR_ACTION: Self = Self(47);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar_BgcArmyAction"]
  pub const ACTION_BAR_BGC_ARMY_ACTION: Self = Self(71);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar_BuddyAction"]
  pub const ACTION_BAR_BUDDY_ACTION: Self = Self(57);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar_Companion"]
  pub const ACTION_BAR_COMPANION: Self = Self(59);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar_CraftingAction"]
  pub const ACTION_BAR_CRAFTING_ACTION: Self = Self(55);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar_Emote"]
  pub const ACTION_BAR_EMOTE: Self = Self(48);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar_EventItem"]
  pub const ACTION_BAR_EVENT_ITEM: Self = Self(51);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar_ExtraCommand"]
  pub const ACTION_BAR_EXTRA_COMMAND: Self = Self(68);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar_FieldMarker"]
  pub const ACTION_BAR_FIELD_MARKER: Self = Self(63);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar_GearSet"]
  pub const ACTION_BAR_GEAR_SET: Self = Self(60);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar_GeneralAction"]
  pub const ACTION_BAR_GENERAL_ACTION: Self = Self(56);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar_Glasses"]
  pub const ACTION_BAR_GLASSES: Self = Self(77);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar_Item"]
  pub const ACTION_BAR_ITEM: Self = Self(49);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar_MYCTemporaryItem"]
  pub const ACTION_BAR_MYC_TEMPORARY_ITEM: Self = Self(76);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar_Macro"]
  pub const ACTION_BAR_MACRO: Self = Self(46);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar_MainCommand"]
  pub const ACTION_BAR_MAIN_COMMAND: Self = Self(58);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar_Marker"]
  pub const ACTION_BAR_MARKER: Self = Self(54);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar_McGuffin"]
  pub const ACTION_BAR_MC_GUFFIN: Self = Self(74);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar_Mount"]
  pub const ACTION_BAR_MOUNT: Self = Self(62);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar_Ornament"]
  pub const ACTION_BAR_ORNAMENT: Self = Self(75);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar_Perform"]
  pub const ACTION_BAR_PERFORM: Self = Self(73);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar_PetAction"]
  pub const ACTION_BAR_PET_ACTION: Self = Self(61);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar_QuickChat"]
  pub const ACTION_BAR_QUICK_CHAT: Self = Self(69);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar_QuickPanel"]
  pub const ACTION_BAR_QUICK_PANEL: Self = Self(78);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionBar_Recipe"]
  pub const ACTION_BAR_RECIPE: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ActionComboRoute"]
  pub const ACTION_COMBO_ROUTE: Self = Self(33);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: BgcArmyAction"]
  pub const BGC_ARMY_ACTION: Self = Self(34);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: BuddyAction"]
  pub const BUDDY_ACTION: Self = Self(19);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Companion"]
  pub const COMPANION: Self = Self(22);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: CraftingAction"]
  pub const CRAFTING_ACTION: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Crystal"]
  pub const CRYSTAL: Self = Self(15);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Emote"]
  pub const EMOTE: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: EquipmentSlot"]
  pub const EQUIPMENT_SLOT: Self = Self(44);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: EventItem"]
  pub const EVENT_ITEM: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Everything"]
  pub const EVERYTHING: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: ExtraCommand"]
  pub const EXTRA_COMMAND: Self = Self(31);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: FieldMarker"]
  pub const FIELD_MARKER: Self = Self(26);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: GearSet"]
  pub const GEAR_SET: Self = Self(21);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: GeneralAction"]
  pub const GENERAL_ACTION: Self = Self(13);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Glasses"]
  pub const GLASSES: Self = Self(42);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Inventory_Crystal"]
  pub const INVENTORY_CRYSTAL: Self = Self(86);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Inventory_Item"]
  pub const INVENTORY_ITEM: Self = Self(85);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Item"]
  pub const ITEM: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: LetterEditorItem"]
  pub const LETTER_EDITOR_ITEM: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: LetterEditor_Item"]
  pub const LETTER_EDITOR_ITEM_A42A0656: Self = Self(90);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: MYCTemporaryItem"]
  pub const MYC_TEMPORARY_ITEM: Self = Self(41);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Macro"]
  pub const MACRO: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Macro_Text"]
  pub const MACRO_TEXT: Self = Self(83);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: MainCommand"]
  pub const MAIN_COMMAND: Self = Self(20);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Marker"]
  pub const MARKER: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: McGuffin"]
  pub const MC_GUFFIN: Self = Self(39);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Mount"]
  pub const MOUNT: Self = Self(24);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Nothing"]
  pub const NOTHING: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Ornament"]
  pub const ORNAMENT: Self = Self(40);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Perform"]
  pub const PERFORM: Self = Self(36);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: PetAction"]
  pub const PET_ACTION: Self = Self(23);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: QuickChat"]
  pub const QUICK_CHAT: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: QuickPanel"]
  pub const QUICK_PANEL: Self = Self(43);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Recipe"]
  pub const RECIPE: Self = Self(27);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: RemoteInventory_Item"]
  pub const REMOTE_INVENTORY_ITEM: Self = Self(87);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown14"]
  pub const UNKNOWN14: Self = Self(14);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown16"]
  pub const UNKNOWN16: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown17"]
  pub const UNKNOWN17: Self = Self(17);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown18"]
  pub const UNKNOWN18: Self = Self(18);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown25"]
  pub const UNKNOWN25: Self = Self(25);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown28"]
  pub const UNKNOWN28: Self = Self(28);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown29"]
  pub const UNKNOWN29: Self = Self(29);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown30"]
  pub const UNKNOWN30: Self = Self(30);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown35"]
  pub const UNKNOWN35: Self = Self(35);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown37"]
  pub const UNKNOWN37: Self = Self(37);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown38"]
  pub const UNKNOWN38: Self = Self(38);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown4"]
  pub const UNKNOWN4: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown45"]
  pub const UNKNOWN45: Self = Self(45);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown50"]
  pub const UNKNOWN50: Self = Self(50);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown52"]
  pub const UNKNOWN52: Self = Self(52);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown53"]
  pub const UNKNOWN53: Self = Self(53);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown65"]
  pub const UNKNOWN65: Self = Self(65);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown66"]
  pub const UNKNOWN66: Self = Self(66);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown67"]
  pub const UNKNOWN67: Self = Self(67);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown70"]
  pub const UNKNOWN70: Self = Self(70);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown72"]
  pub const UNKNOWN72: Self = Self(72);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown79"]
  pub const UNKNOWN79: Self = Self(79);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown80"]
  pub const UNKNOWN80: Self = Self(80);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown82"]
  pub const UNKNOWN82: Self = Self(82);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown84"]
  pub const UNKNOWN84: Self = Self(84);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown88"]
  pub const UNKNOWN88: Self = Self(88);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  #[doc = "source-name: Unknown89"]
  pub const UNKNOWN89: Self = Self(89);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragDropType {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Component.GUI.DragDropTypeExtension: unsupported-native-kind-class
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum DragDropTypeExtension {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkDragDropManager {
  /// source-name: CancelDragDrop
  /// Generated native callable for CancelDragDrop.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn cancel_drag_drop_560fcf3e48<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    allow_sound_effect: u8,
    suppress_fly_back: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_560fcf3e4885>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, allow_sound_effect, suppress_fly_back) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkDragDropManager {
  /// source-name: EndDragDrop
  /// Generated native callable for EndDragDrop.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn end_drag_drop_a7936862e3<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    fly_back: u8,
    play_sound_effect: u8,
    sound_effect_id: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a7936862e3cb>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u8, i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, fly_back, play_sound_effect, sound_effect_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkDragDropManager {
  /// source-name: StartDragDrop
  /// Generated native callable for StartDragDrop.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn start_drag_drop_a5980492e0<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    drag_drop_interface: *mut crate::native::component::gui::AtkDragDropInterface,
    drag_start_x: i16,
    drag_start_y: i16
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a5980492e026>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkDragDropInterface,
        i16,
        i16
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(__andromeda_receiver, drag_drop_interface, drag_start_x, drag_start_y)
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkDragDropPayloadContainer {
  /// source-name: Clear
  /// Generated native callable for Clear.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn clear_e619d1d362<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e619d1d36297>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}