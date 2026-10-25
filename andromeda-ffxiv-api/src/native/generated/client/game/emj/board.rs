// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct Board {
  #[doc = "source-name: _meldLists"]
  pub _meld_lists: [crate::native::client::game::emj::MeldList; 4],
  #[doc = "source-name: _discardPiles"]
  pub _discard_piles: [crate::native::client::game::emj::board_members::DiscardPile; 4],
  pub __pad_0: [u8; 64],
  #[doc = "source-name: RoundState"]
  pub round_state: crate::native::client::game::emj::RoundState
}
