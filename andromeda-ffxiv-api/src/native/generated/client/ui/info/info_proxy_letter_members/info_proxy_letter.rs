// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Letter {
  #[doc = "source-name: SenderContentId"]
  pub sender_content_id: i64,
  #[doc = "source-name: Timestamp"]
  pub timestamp: i32,
  #[doc = "source-name: _attachments"]
  pub _attachments: [crate::native::client::ui::info::info_proxy_letter_members::letter_members::ItemAttachment; 5],
  pub __pad_0: [u8; 64],
  #[doc = "source-name: Gil"]
  pub gil: u32,
  #[doc = "source-name: Read"]
  pub read: u8,
  pub __pad_1: [u8; 14],
  #[doc = "source-name: _sender"]
  pub _sender: [u8; 32],
  #[doc = "source-name: _messagePreview"]
  pub _message_preview: [u8; 64],
  pub __tail: [u8; 1]
}
