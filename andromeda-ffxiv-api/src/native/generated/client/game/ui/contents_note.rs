// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ContentsNote {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: _completionFlags"]
  pub _completion_flags: [u8; 13],
  pub __pad_1: [u8; 3],
  #[doc = "source-name: State"]
  pub state: crate::native::client::game::ui::contents_note_members::ContentsNoteState,
  #[doc = "source-name: SelectedTab"]
  pub selected_tab: u8,
  #[doc = "source-name: DisplayCount"]
  pub display_count: u8,
  pub __pad_2: [u8; 2],
  #[doc = "source-name: _displayIds"]
  pub _display_ids: [i32; 19],
  #[doc = "source-name: _displayStatuses"]
  pub _display_statuses: [i32; 19]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::ContentsNote {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_9b9f0c919f<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_9b9f0c919f3b>()?;
    __andromeda_prepared.revalidate(context)
  }
}