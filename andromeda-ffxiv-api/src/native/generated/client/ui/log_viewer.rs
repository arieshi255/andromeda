// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LogViewer {
  pub __pad_0: [u8; 16],
  #[doc = "source-name: ChatLogPanel"]
  pub chat_log_panel: *mut crate::native::client::ui::AddonChatLogPanel,
  #[doc = "source-name: ChatText"]
  pub chat_text: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: ScrollBarNode"]
  pub scroll_bar_node: *mut crate::native::component::gui::AtkComponentNode,
  #[doc = "source-name: ScrollBarComponent"]
  pub scroll_bar_component: *mut crate::native::component::gui::AtkComponentScrollBar,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: AtkStage"]
  pub atk_stage: *mut crate::native::component::gui::AtkStage,
  pub __pad_2: [u8; 8],
  #[doc = "source-name: FontSize"]
  pub font_size: u8,
  pub __pad_3: [u8; 3],
  #[doc = "source-name: FirstLineVisible"]
  pub first_line_visible: u32,
  #[doc = "source-name: LastLineVisible"]
  pub last_line_visible: u32,
  pub __pad_4: [u8; 8],
  #[doc = "source-name: TotalLineCount"]
  pub total_line_count: u32,
  #[doc = "source-name: ChatTextWidth"]
  pub chat_text_width: u16,
  #[doc = "source-name: DisplayableLineCount"]
  pub displayable_line_count: u16,
  pub __pad_5: [u8; 36],
  #[doc = "source-name: NumberArrayData"]
  pub number_array_data: *mut crate::native::component::gui::NumberArrayData,
  #[doc = "source-name: MessagesAboveCurrent"]
  pub messages_above_current: u32,
  pub __pad_6: [u8; 20],
  #[doc = "source-name: AtkTimer"]
  pub atk_timer: crate::native::component::gui::AtkTimer,
  pub __pad_7: [u8; 1],
  #[doc = "source-name: IsScrolledBottom"]
  pub is_scrolled_bottom: u8,
  pub __pad_8: [u8; 31],
  #[doc = "source-name: IsContextMenuShown"]
  pub is_context_menu_shown: u8,
  pub __pad_9: [u8; 38],
  #[doc = "source-name: IsMaximized"]
  pub is_maximized: u8,
  #[doc = "source-name: IsSelectingText"]
  pub is_selecting_text: u8,
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::LogViewer {
  /// source-name: HandleLinkClick
  /// Generated native callable for HandleLinkClick.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn handle_link_click_d3bfe61a77<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    link_data: *mut crate::native::component::gui::LinkData
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d3bfe61a77de>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::LinkData
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, link_data) });
    }
  }
}