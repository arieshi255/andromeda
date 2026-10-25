// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct QuestWork {
  #[doc = "source-name: Base"]
  pub base: crate::native::application::network::work_definitions::Base,
  #[doc = "source-name: QuestId"]
  pub quest_id: u16,
  #[doc = "source-name: Sequence"]
  pub sequence: u8,
  #[doc = "source-name: Flags"]
  pub flags: u8,
  #[doc = "source-name: _variables"]
  pub _variables: [u8; 6],
  #[doc = "source-name: AcceptClassJob"]
  pub accept_class_job: u8,
  pub __tail: [u8; 5]
}
