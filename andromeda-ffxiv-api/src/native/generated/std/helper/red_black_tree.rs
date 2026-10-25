// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.STD.Helper.RedBlackTree`3: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum RedBlackTree {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct RedBlackTreeNodeColor(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RedBlackTreeNodeColor {
  #[doc = "source-name: Black"]
  pub const BLACK: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RedBlackTreeNodeColor {
  #[doc = "source-name: Red"]
  pub const RED: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RedBlackTreeNodeColor {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__byte__byte__ffxivclientstructs_std_helper_defaultkeyextractor_byte {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::helper_members::default_key_extractor_members::Node__byte__byte__ffxivclientstructs_std_helper_defaultkeyextractor_byte,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject__ffxivclientstructs_interop_po_e788ac92 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::interop_members::pointer_members::ffxiv_members::client_members::game_members::object_members::game_object_ffxiv_client_structs_members::interop_members::pointer_members::ffxiv_members::client_members::game_members::object_members::game_object_ffxiv_client_structs_members::std_members::helper_members::default_key_extractor_members::interop_members::pointer_members::ffxiv_members::client_members::game_members::object_members::game_object__members::Node__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject__ffxivclientstructs_interop_po_e788ac92,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_animation_animationcontroller__ffxivclientst_32369771 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::interop_members::pointer_members::ffxiv_members::client_members::graphics_members::animation_members::animation_controller_ffxiv_client_structs_members::interop_members::pointer_members::ffxiv_members::client_members::graphics_members::animation_members::animation_controller_ffxiv_client_structs_members::std_members::helper_members::default_key_extractor_members::interop_members::pointer_members::ffxiv_members::client_members::graphics_members::animation_members::animation_controller__members::Node__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_animation_animationcontroller__ffxivclientst_32369771,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_scene_drawobject__ffxivclientstructs_interop_0f353461 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::interop_members::pointer_members::ffxiv_members::client_members::graphics_members::scene_members::draw_object_ffxiv_client_structs_members::interop_members::pointer_members::ffxiv_members::client_members::graphics_members::scene_members::draw_object_ffxiv_client_structs_members::std_members::helper_members::default_key_extractor_members::interop_members::pointer_members::ffxiv_members::client_members::graphics_members::scene_members::draw_object__members::Node__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_scene_drawobject__ffxivclientstructs_interop_0f353461,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_byte_ffxivclientstructs_ffxiv_client_ui_misc_craftmodule_favoriteactionsset__byte__ffxivc_ab2bce07 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::ffxiv_members::client_members::ui_members::misc_members::craft_module_members::favorite_actions_set_byte_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::ffxiv_members::client_members::ui_members::misc_members::craft_module_members::favorite_actions_set__members::Node__ffxivclientstructs_std_stdpair_byte_ffxivclientstructs_ffxiv_client_ui_misc_craftmodule_favoriteactionsset__byte__ffxivc_ab2bce07,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_ffxivclientstructs_ffxiv_client_layoutengine_instancetype_ffxivclientstructs_interop_poin_af1c9842 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::ffxiv_members::client_members::layout_engine_members::instance_type_ffxiv_client_structs_members::interop_members::pointer_members::std_members::std_map_members::interop_members::pointer_members::ffxiv_members::client_members::layout_engine_members::i_layout_instance_ffxiv_client_structs_members::ffxiv_members::client_members::layout_engine_members::instance_type_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::ffxiv_members::client_members::layout_engine_members::instance_type_ffxiv_client_structs_members::interop_members::pointer_members::std_members::std_map_members::interop_members::pointer_members::ffxiv_members::client_members::layout_engine_members::i_layout_instance__members::Node__ffxivclientstructs_std_stdpair_ffxivclientstructs_ffxiv_client_layoutengine_instancetype_ffxivclientstructs_interop_poin_af1c9842,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_ffxivclientstructs_ffxiv_client_layoutengine_layoutmanager_analyticshapedatakey_ffxivclie_faeb7283 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::ffxiv_members::client_members::layout_engine_members::layout_manager_members::analytic_shape_data_key_ffxiv_client_structs_members::ffxiv_members::client_members::layout_engine_members::analytic_shape_data_ffxiv_client_structs_members::ffxiv_members::client_members::layout_engine_members::layout_manager_members::analytic_shape_data_key_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::ffxiv_members::client_members::layout_engine_members::layout_manager_members::analytic_shape_data_key_ffxiv_client_structs_members::ffxiv_members::client_members::layout_engine_members::analytic_shape_data__members::Node__ffxivclientstructs_std_stdpair_ffxivclientstructs_ffxiv_client_layoutengine_layoutmanager_analyticshapedatakey_ffxivclie_faeb7283,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_ffxivclientstructs_ffxiv_client_system_string_utf8string_ffxivclientstructs_ffxiv_compone_4a091727 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::ffxiv_members::client_members::system_members::string_members::utf8_string_ffxiv_client_structs_members::ffxiv_members::component_members::text_members::macro_encoder_members::macro_code_description_ffxiv_client_structs_members::ffxiv_members::client_members::system_members::string_members::utf8_string_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::ffxiv_members::client_members::system_members::string_members::utf8_string_ffxiv_client_structs_members::ffxiv_members::component_members::text_members::macro_encoder_members::macro_code_description__members::Node__ffxivclientstructs_std_stdpair_ffxivclientstructs_ffxiv_client_system_string_utf8string_ffxivclientstructs_ffxiv_compone_4a091727,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_ffxivclientstructs_ffxiv_client_system_string_utf8string_ffxivclientstructs_interop_point_392b22da {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::ffxiv_members::client_members::system_members::string_members::utf8_string_ffxiv_client_structs_members::interop_members::pointer_members::ffxiv_members::component_members::shell_members::debug_command_interface_ffxiv_client_structs_members::ffxiv_members::client_members::system_members::string_members::utf8_string_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::ffxiv_members::client_members::system_members::string_members::utf8_string_ffxiv_client_structs_members::interop_members::pointer_members::ffxiv_members::component_members::shell_members::debug_command_interface__members::Node__ffxivclientstructs_std_stdpair_ffxivclientstructs_ffxiv_client_system_string_utf8string_ffxivclientstructs_interop_point_392b22da,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_ffxivclientstructs_ffxiv_client_system_string_utf8string_ffxivclientstructs_interop_point_6403da3c {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::ffxiv_members::client_members::system_members::string_members::utf8_string_ffxiv_client_structs_members::interop_members::pointer_members::ffxiv_members::component_members::text_members::localize_members::noun_ffxiv_client_structs_members::ffxiv_members::client_members::system_members::string_members::utf8_string_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::ffxiv_members::client_members::system_members::string_members::utf8_string_ffxiv_client_structs_members::interop_members::pointer_members::ffxiv_members::component_members::text_members::localize_members::noun__members::Node__ffxivclientstructs_std_stdpair_ffxivclientstructs_ffxiv_client_system_string_utf8string_ffxivclientstructs_interop_point_6403da3c,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_ffxivclientstructs_ffxiv_client_system_string_utf8string_interopgenerator_runtime_cstring_284586a0 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::ffxiv_members::client_members::system_members::string_members::utf8_string_interop_generator_members::runtime_members::c_string_pointer_ffxiv_client_structs_members::ffxiv_members::client_members::system_members::string_members::utf8_string_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::ffxiv_members::client_members::system_members::string_members::utf8_string_interop_generator_members::runtime_members::c_string_pointer__members::Node__ffxivclientstructs_std_stdpair_ffxivclientstructs_ffxiv_client_system_string_utf8string_interopgenerator_runtime_cstring_284586a0,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_ffxivclientstructs_ffxiv_client_system_string_utf8string_uint__ffxivclientstructs_ffxiv_c_03797cb7 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::ffxiv_members::client_members::system_members::string_members::utf8_string_uint_ffxiv_client_structs_members::ffxiv_members::client_members::system_members::string_members::utf8_string_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::ffxiv_members::client_members::system_members::string_members::utf8_string_uint__members::Node__ffxivclientstructs_std_stdpair_ffxivclientstructs_ffxiv_client_system_string_utf8string_uint__ffxivclientstructs_ffxiv_c_03797cb7,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkresnode_ffxi_49c48d0e {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::interop_members::pointer_members::ffxiv_members::component_members::gui_members::atk_res_node_ffxiv_client_structs_members::interop_members::pointer_members::ffxiv_members::component_members::gui_members::atk_tooltip_manager_members::atk_tooltip_info_ffxiv_client_structs_members::interop_members::pointer_members::ffxiv_members::component_members::gui_members::atk_res_node_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::interop_members::pointer_members::ffxiv_members::component_members::gui_members::atk_res_node_ffxiv_client_structs_members::interop_members::pointer_members::ffxiv_members::component_members::gui_members::atk_tooltip_manager_members::atk_tooltip_info__members::Node__ffxivclientstructs_std_stdpair_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkresnode_ffxi_49c48d0e,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_int_ffxivclientstructs_ffxiv_client_system_scheduler_resource_schedulerresource__int__ffx_4b22ff24 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::ffxiv_members::client_members::system_members::scheduler_members::resource_members::scheduler_resource_int_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::ffxiv_members::client_members::system_members::scheduler_members::resource_members::scheduler_resource__members::Node__ffxivclientstructs_std_stdpair_int_ffxivclientstructs_ffxiv_client_system_scheduler_resource_schedulerresource__int__ffx_4b22ff24,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_int_int__int__ffxivclientstructs_std_helper_pairkeyextractor_int_int {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::std_members::helper_members::pair_key_extractor_members::Node__ffxivclientstructs_std_stdpair_int_int__int__ffxivclientstructs_std_helper_pairkeyextractor_int_int,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_interopgenerator_runtime_cstringpointer_short__interopgenerator_runtime_cstringpointer__f_8e409354 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::runtime_members::c_string_pointer_short_interop_generator_members::runtime_members::c_string_pointer_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::runtime_members::c_string_pointer_short__members::Node__ffxivclientstructs_std_stdpair_interopgenerator_runtime_cstringpointer_short__interopgenerator_runtime_cstringpointer__f_8e409354,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_uint_bool__uint__ffxivclientstructs_std_helper_pairkeyextractor_uint_bool {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::std_members::helper_members::pair_key_extractor_members::Node__ffxivclientstructs_std_stdpair_uint_bool__uint__ffxivclientstructs_std_helper_pairkeyextractor_uint_bool,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_ffxiv_client_game_currencymanager_contentcurrencyitem__uint__ffxi_e9a85700 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::ffxiv_members::client_members::game_members::currency_manager_members::content_currency_item_uint_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::ffxiv_members::client_members::game_members::currency_manager_members::content_currency_item__members::Node__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_ffxiv_client_game_currencymanager_contentcurrencyitem__uint__ffxi_e9a85700,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_ffxiv_client_game_currencymanager_currencyitem__uint__ffxivclient_6fbe87cf {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::ffxiv_members::client_members::game_members::currency_manager_members::currency_item_uint_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::ffxiv_members::client_members::game_members::currency_manager_members::currency_item__members::Node__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_ffxiv_client_game_currencymanager_currencyitem__uint__ffxivclient_6fbe87cf,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_ffxiv_client_game_currencymanager_specialcurrencyitem__uint__ffxi_0b1b658f {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::ffxiv_members::client_members::game_members::currency_manager_members::special_currency_item_uint_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::ffxiv_members::client_members::game_members::currency_manager_members::special_currency_item__members::Node__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_ffxiv_client_game_currencymanager_specialcurrencyitem__uint__ffxi_0b1b658f,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_ffxiv_client_game_event_dailyquestmap_entry__uint__ffxivclientstr_b7d16ede {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::ffxiv_members::client_members::game_members::event_members::daily_quest_map_members::entry_uint_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::ffxiv_members::client_members::game_members::event_members::daily_quest_map_members::entry__members::Node__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_ffxiv_client_game_event_dailyquestmap_entry__uint__ffxivclientstr_b7d16ede,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_ffxiv_client_game_event_luaeventhandlerluatext__uint__ffxivclient_52b2e854 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::ffxiv_members::client_members::game_members::event_members::lua_event_handler_lua_text_uint_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::ffxiv_members::client_members::game_members::event_members::lua_event_handler_lua_text__members::Node__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_ffxiv_client_game_event_luaeventhandlerluatext__uint__ffxivclient_52b2e854,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_ffxiv_client_game_indoorterritory_indoorterritoryaquariumdata_aqu_50312fff {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::ffxiv_members::client_members::game_members::indoor_territory_members::indoor_territory_aquarium_data_members::aquarium_fish_entry_uint_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::ffxiv_members::client_members::game_members::indoor_territory_members::indoor_territory_aquarium_data_members::aquarium_fish_entry__members::Node__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_ffxiv_client_game_indoorterritory_indoorterritoryaquariumdata_aqu_50312fff,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_ffxiv_client_game_inventorytype__uint__ffxivclientstructs_std_hel_337e5f1b {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::ffxiv_members::client_members::game_members::inventory_type_uint_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::ffxiv_members::client_members::game_members::inventory_type__members::Node__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_ffxiv_client_game_inventorytype__uint__ffxivclientstructs_std_hel_337e5f1b,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_ffxiv_component_gui_atkmodule_addoncallbackentry__uint__ffxivclie_d5a43602 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::ffxiv_members::component_members::gui_members::atk_module_members::addon_callback_entry_uint_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::ffxiv_members::component_members::gui_members::atk_module_members::addon_callback_entry__members::Node__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_ffxiv_component_gui_atkmodule_addoncallbackentry__uint__ffxivclie_d5a43602,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_contentinven_9451e788 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::interop_members::pointer_members::ffxiv_members::client_members::game_members::content_inventory_provider_uint_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::interop_members::pointer_members::ffxiv_members::client_members::game_members::content_inventory_provider__members::Node__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_contentinven_9451e788,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_event_eventh_1a6bcd9c {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::interop_members::pointer_members::ffxiv_members::client_members::game_members::event_members::event_handler_uint_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::interop_members::pointer_members::ffxiv_members::client_members::game_members::event_members::event_handler__members::Node__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_event_eventh_1a6bcd9c,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_ilay_17e1ff17 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::interop_members::pointer_members::ffxiv_members::client_members::layout_engine_members::i_layout_instance_uint_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::interop_members::pointer_members::ffxiv_members::client_members::layout_engine_members::i_layout_instance__members::Node__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_ilay_17e1ff17,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_layo_54917c1d {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::interop_members::pointer_members::ffxiv_members::client_members::layout_engine_members::layout_manager_members::filter_uint_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::interop_members::pointer_members::ffxiv_members::client_members::layout_engine_members::layout_manager_members::filter__members::Node__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_layo_54917c1d,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_refc_e7aaeb87 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::interop_members::pointer_members::ffxiv_members::client_members::layout_engine_members::ref_counted_string_uint_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::interop_members::pointer_members::ffxiv_members::client_members::layout_engine_members::ref_counted_string__members::Node__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_refc_e7aaeb87,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_terr_1aedeeae {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::interop_members::pointer_members::ffxiv_members::client_members::layout_engine_members::terrain_members::terrain_manager_uint_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::interop_members::pointer_members::ffxiv_members::client_members::layout_engine_members::terrain_members::terrain_manager__members::Node__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_terr_1aedeeae,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_h_6b389c78 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::interop_members::pointer_members::ffxiv_members::client_members::system_members::resource_members::handle_members::resource_handle_uint_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::interop_members::pointer_members::ffxiv_members::client_members::system_members::resource_members::handle_members::resource_handle__members::Node__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_h_6b389c78,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_scheduler__c6432452 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::interop_members::pointer_members::ffxiv_members::client_members::system_members::scheduler_members::instance_members::layout_reference_object_uint_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::interop_members::pointer_members::ffxiv_members::client_members::system_members::scheduler_members::instance_members::layout_reference_object__members::Node__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_scheduler__c6432452,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_shell_shellcom_b46d9da7 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::interop_members::pointer_members::ffxiv_members::component_members::shell_members::shell_command_interface_uint_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::interop_members::pointer_members::ffxiv_members::component_members::shell_members::shell_command_interface__members::Node__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_shell_shellcom_b46d9da7,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_mapper_hkaskel_64ec3d2d {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::interop_members::pointer_members::havok_members::animation_members::mapper_members::hka_skeleton_mapper_uint_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::interop_members::pointer_members::havok_members::animation_members::mapper_members::hka_skeleton_mapper__members::Node__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_mapper_hkaskel_64ec3d2d,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_interop_pointer_ffxivclientstructs_std_stdmap_uint_ffxivclientstr_63f0aec5 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::interop_members::pointer_members::std_members::std_map_members::interop_members::pointer_members::ffxiv_members::client_members::system_members::resource_members::handle_members::resource_handle_uint_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::interop_members::pointer_members::std_members::std_map_members::interop_members::pointer_members::ffxiv_members::client_members::system_members::resource_members::handle_members::resource_handle__members::Node__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_interop_pointer_ffxivclientstructs_std_stdmap_uint_ffxivclientstr_63f0aec5,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_std_stdpair_uint_uint__uint__ffxivclientstructs_std_helper_pairke_e8e4388d {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::std_members::std_pair_members::std_members::helper_members::pair_key_extractor_members::std_members::std_pair_members::Node__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_std_stdpair_uint_uint__uint__ffxivclientstructs_std_helper_pairke_e8e4388d,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_uint_int__uint__ffxivclientstructs_std_helper_pairkeyextractor_uint_int {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::std_members::helper_members::pair_key_extractor_members::Node__ffxivclientstructs_std_stdpair_uint_int__uint__ffxivclientstructs_std_helper_pairkeyextractor_uint_int,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_uint_uint__uint__ffxivclientstructs_std_helper_pairkeyextractor_uint_uint {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::std_members::helper_members::pair_key_extractor_members::Node__ffxivclientstructs_std_stdpair_uint_uint__uint__ffxivclientstructs_std_helper_pairkeyextractor_uint_uint,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_ulong_ffxivclientstructs_interop_pointer_byte__ulong__ffxivclientstructs_std_helper_pairk_979ab42a {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::interop_members::pointer_members::std_members::helper_members::pair_key_extractor_members::interop_members::pointer_members::Node__ffxivclientstructs_std_stdpair_ulong_ffxivclientstructs_interop_pointer_byte__ulong__ffxivclientstructs_std_helper_pairk_979ab42a,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_ulong_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_event_luaac_5f62f7e6 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::interop_members::pointer_members::ffxiv_members::client_members::game_members::event_members::lua_actor_ulong_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::interop_members::pointer_members::ffxiv_members::client_members::game_members::event_members::lua_actor__members::Node__ffxivclientstructs_std_stdpair_ulong_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_event_luaac_5f62f7e6,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_ulong_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_ila_cf06f0b6 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::interop_members::pointer_members::ffxiv_members::client_members::layout_engine_members::i_layout_instance_ulong_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::interop_members::pointer_members::ffxiv_members::client_members::layout_engine_members::i_layout_instance__members::Node__ffxivclientstructs_std_stdpair_ulong_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_ila_cf06f0b6,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_ulong_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_lay_a72cdc5f {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::interop_members::pointer_members::ffxiv_members::client_members::layout_engine_members::layout_manager_ulong_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::interop_members::pointer_members::ffxiv_members::client_members::layout_engine_members::layout_manager__members::Node__ffxivclientstructs_std_stdpair_ulong_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_lay_a72cdc5f,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_ulong_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_misc_itemfind_65f939e8 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::interop_members::pointer_members::ffxiv_members::client_members::ui_members::misc_members::item_finder_retainer_inventory_ulong_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::interop_members::pointer_members::ffxiv_members::client_members::ui_members::misc_members::item_finder_retainer_inventory__members::Node__ffxivclientstructs_std_stdpair_ulong_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_misc_itemfind_65f939e8,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_ulong_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_misc_itemorde_8fb90429 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::interop_members::pointer_members::ffxiv_members::client_members::ui_members::misc_members::item_order_module_sorter_ulong_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::interop_members::pointer_members::ffxiv_members::client_members::ui_members::misc_members::item_order_module_sorter__members::Node__ffxivclientstructs_std_stdpair_ulong_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_misc_itemorde_8fb90429,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_ulong_int__ulong__ffxivclientstructs_std_helper_pairkeyextractor_ulong_int {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::std_members::helper_members::pair_key_extractor_members::Node__ffxivclientstructs_std_stdpair_ulong_int__ulong__ffxivclientstructs_std_helper_pairkeyextractor_ulong_int,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_ushort_ffxivclientstructs_ffxiv_client_game_housingobjectmanager_housingobjectdata__ushor_e4e9d6fe {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::ffxiv_members::client_members::game_members::housing_object_manager_members::housing_object_data_ushort_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::ffxiv_members::client_members::game_members::housing_object_manager_members::housing_object_data__members::Node__ffxivclientstructs_std_stdpair_ushort_ffxivclientstructs_ffxiv_client_game_housingobjectmanager_housingobjectdata__ushor_e4e9d6fe,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_ushort_ffxivclientstructs_ffxiv_client_ui_misc_worldhelper_world__ushort__ffxivclientstru_d6879357 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::ffxiv_members::client_members::ui_members::misc_members::world_helper_members::world_ushort_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::ffxiv_members::client_members::ui_members::misc_members::world_helper_members::world__members::Node__ffxivclientstructs_std_stdpair_ushort_ffxivclientstructs_ffxiv_client_ui_misc_worldhelper_world__ushort__ffxivclientstru_d6879357,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_ushort_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_la_71a5ff50 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::interop_members::pointer_members::ffxiv_members::client_members::layout_engine_members::layer_members::layer_manager_ushort_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::interop_members::pointer_members::ffxiv_members::client_members::layout_engine_members::layer_members::layer_manager__members::Node__ffxivclientstructs_std_stdpair_ushort_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_layoutengine_la_71a5ff50,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_ushort_ffxivclientstructs_std_stdpair_nint_nint__ushort__ffxivclientstructs_std_helper_pa_d7b5c214 {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::std_members::std_pair_members::std_members::helper_members::pair_key_extractor_members::std_members::std_pair_members::Node__ffxivclientstructs_std_stdpair_ushort_ffxivclientstructs_std_stdpair_nint_nint__ushort__ffxivclientstructs_std_helper_pa_d7b5c214,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ffxivclientstructs_std_stdpair_ushort_uint__ushort__ffxivclientstructs_std_helper_pairkeyextractor_ushort_uint {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::std_members::helper_members::pair_key_extractor_members::Node__ffxivclientstructs_std_stdpair_ushort_uint__ushort__ffxivclientstructs_std_helper_pairkeyextractor_ushort_uint,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedBlackTree__ushort__ushort__ffxivclientstructs_std_helper_defaultkeyextractor_ushort {
    #[doc = "source-name: Head"]
    pub head: *mut crate::native::std::helper::red_black_tree_members::std_members::helper_members::default_key_extractor_members::Node__ushort__ushort__ffxivclientstructs_std_helper_defaultkeyextractor_ushort,
    #[doc = "source-name: LongCount"]
    pub long_count: i64,
}
