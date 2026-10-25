// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Entry {
    #[doc = "source-name: TribeId"]
    pub tribe_id: u8,
    #[doc = "source-name: RankRequirementMin"]
    pub rank_requirement_min: u8,
    #[doc = "source-name: RankRequirementMax"]
    pub rank_requirement_max: u8,
    pub __pad_0: [u8; 5],
    #[doc = "source-name: HandlersExclusive"]
    pub handlers_exclusive: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_event_questeventhandler,
    #[doc = "source-name: HandlersNormal"]
    pub handlers_normal: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_event_questeventhandler,
    #[doc = "source-name: Dirty"]
    pub dirty: u8,
    pub __tail: [u8; 7],
}
