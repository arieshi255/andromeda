// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkTextInput {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: TargetTextInputEventInterface"]
  pub target_text_input_event_interface:
    *mut crate::native::component::gui::atk_text_input_members::AtkTextInputEventInterface,
  #[doc = "source-name: CompletionModule"]
  pub completion_module: *mut crate::native::component::completion::CompletionModule,
  #[doc = "source-name: TextService"]
  pub text_service: *mut crate::native::client::system::input::TextService,
  #[doc = "source-name: _atkHistory"]
  pub _atk_history: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_raptureatkhistory; 23],
  #[doc = "source-name: ActiveAtkHistoryIndex"]
  pub active_atk_history_index: i32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: RaptureTextModule"]
  pub rapture_text_module: *mut crate::native::client::ui::misc::RaptureTextModule,
  #[doc = "source-name: TextChecker"]
  pub text_checker: *mut crate::native::component::text::TextChecker,
  #[doc = "source-name: AtkFontCodeModule"]
  pub atk_font_code_module: *mut crate::native::component::gui::AtkFontCodeModule,
  pub __pad_2: [u8; 2],
  #[doc = "source-name: CursorPos"]
  pub cursor_pos: i16,
  #[doc = "source-name: TextLength"]
  pub text_length: i16,
  #[doc = "source-name: SelectionStart"]
  pub selection_start: i16,
  #[doc = "source-name: SelectionEnd"]
  pub selection_end: i16,
  pub __pad_3: [u8; 214],
  #[doc = "source-name: PreviousLineCursorDelta"]
  pub previous_line_cursor_delta: i16,
  #[doc = "source-name: NextLineCursorDelta"]
  pub next_line_cursor_delta: i16,
  #[doc = "source-name: CurrentLineStart"]
  pub current_line_start: i16,
  #[doc = "source-name: CurrentLineEnd"]
  pub current_line_end: i16,
  #[doc = "source-name: ClipboardData"]
  pub clipboard_data: crate::native::client::system::input::ClipBoard,
  #[doc = "source-name: CopyBufferRaw"]
  pub copy_buffer_raw: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: CopyBufferFiltered"]
  pub copy_buffer_filtered: crate::native::client::system::string::Utf8String,
  pub __pad_4: [u8; 936],
  #[doc = "source-name: RawTextBeforeSelection"]
  pub raw_text_before_selection: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: RawSelectedText"]
  pub raw_selected_text: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: RawTextAfterSelection"]
  pub raw_text_after_selection: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: RawInputString"]
  pub raw_input_string: crate::native::client::system::string::Utf8String,
  pub __pad_5: [u8; 104],
  #[doc = "source-name: EvaluatedTextBeforeSelection"]
  pub evaluated_text_before_selection: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: EvaluatedSelectedText"]
  pub evaluated_selected_text: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: EvaluatedTextAfterSelection"]
  pub evaluated_text_after_selection: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: EvaluatedInputString"]
  pub evaluated_input_string: crate::native::client::system::string::Utf8String,
  pub __pad_6: [u8; 312],
  #[doc = "source-name: CompletionDepth"]
  pub completion_depth: u16,
  pub __pad_7: [u8; 30],
  #[doc = "source-name: InputSanitizationFlags"]
  pub input_sanitization_flags: crate::native::client::system::string::AllowedEntities,
  pub __tail: [u8; 182]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkTextInput {
  /// source-name: OpenCompletion
  /// Generated native callable for OpenCompletion.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_completion_590d6fe237<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_590d6fe237fd>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}