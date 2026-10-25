// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TripleTriadCard {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: CardDropControl"]
  pub card_drop_control: *mut crate::native::component::gui::AtkComponentBase,
  pub __pad_1: [u8; 112],
  #[doc = "source-name: CardRarity"]
  pub card_rarity: u8,
  #[doc = "source-name: CardType"]
  pub card_type: crate::native::client::ui::CardType,
  #[doc = "source-name: CardOwner"]
  pub card_owner: crate::native::client::ui::CardOwner,
  #[doc = "source-name: NumSideU"]
  pub num_side_u: u8,
  #[doc = "source-name: NumSideD"]
  pub num_side_d: u8,
  #[doc = "source-name: NumSideR"]
  pub num_side_r: u8,
  #[doc = "source-name: NumSideL"]
  pub num_side_l: u8,
  #[doc = "source-name: Unk87"]
  pub unk87: u8,
  #[doc = "source-name: Unk88"]
  pub unk88: u8,
  #[doc = "source-name: Unk89"]
  pub unk89: u8,
  pub __pad_2: [u8; 26],
  #[doc = "source-name: HasCard"]
  pub has_card: u8,
  pub __tail: [u8; 3]
}
