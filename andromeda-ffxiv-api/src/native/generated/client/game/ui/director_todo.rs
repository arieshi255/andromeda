// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DirectorTodo {
  #[doc = "source-name: Director"]
  pub director: *mut crate::native::client::game::event::Director,
  #[doc = "source-name: Title"]
  pub title: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Objective"]
  pub objective: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: ReliefText"]
  pub relief_text: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: IsFullUpdatePending"]
  pub is_full_update_pending: u8,
  #[doc = "source-name: IsShown"]
  pub is_shown: u8,
  pub __tail: [u8; 6]
}
