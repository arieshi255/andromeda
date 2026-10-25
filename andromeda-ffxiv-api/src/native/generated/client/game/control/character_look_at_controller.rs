// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CharacterLookAtController {
    #[doc = "source-name: VirtualTable"]
    pub virtual_table: *mut crate::native::client::game::control::character_look_at_controller_members::CharacterLookAtControllerVirtualTable,
    pub __pad_0: [u8; 8],
    #[doc = "source-name: OwnerObject"]
    pub owner_object: *mut crate::native::client::game::character::BattleChara,
    pub __pad_1: [u8; 8],
    #[doc = "source-name: _params"]
    pub _params: [crate::native::client::game::control::CharacterLookAtControlParam; 6],
    pub __pad_2: [u8; 4],
    #[doc = "source-name: ParamCount"]
    pub param_count: i32,
    pub __tail: [u8; 40],
}
