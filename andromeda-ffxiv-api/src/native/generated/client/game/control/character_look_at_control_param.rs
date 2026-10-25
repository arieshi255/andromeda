// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CharacterLookAtControlParam {
    #[doc = "source-name: VirtualTable"]
    pub virtual_table: *mut crate::native::client::game::control::character_look_at_control_param_members::CharacterLookAtControlParamVirtualTable,
    pub __pad_0: [u8; 8],
    #[doc = "source-name: TargetParam"]
    pub target_param: crate::native::client::game::control::CharacterLookAtTargetParam,
    pub __tail: [u8; 424],
}
