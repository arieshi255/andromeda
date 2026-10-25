// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkTooltipArgs {
  pub __storage: [u8; 24]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipArgs {
  #[doc = "source-name: ActionArgs"]
  pub const ACTION_ARGS_OFFSET: usize = 0;
  #[doc = "source-name: ActionArgs"]
  pub unsafe fn action_args(
    &self
  ) -> crate::native::component::gui::atk_tooltip_manager_members::atk_tooltip_args_members::AtkTooltipActionArgs {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTION_ARGS_OFFSET).cast())
  }
  #[doc = "source-name: ActionArgs"]
  pub unsafe fn set_action_args(
    &mut self,
    value: crate::native::component::gui::atk_tooltip_manager_members::atk_tooltip_args_members::AtkTooltipActionArgs
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ACTION_ARGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipArgs {
  #[doc = "source-name: ItemArgs"]
  pub const ITEM_ARGS_OFFSET: usize = 0;
  #[doc = "source-name: ItemArgs"]
  pub unsafe fn item_args(
    &self
  ) -> crate::native::component::gui::atk_tooltip_manager_members::atk_tooltip_args_members::AtkTooltipItemArgs {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_ARGS_OFFSET).cast())
  }
  #[doc = "source-name: ItemArgs"]
  pub unsafe fn set_item_args(
    &mut self,
    value: crate::native::component::gui::atk_tooltip_manager_members::atk_tooltip_args_members::AtkTooltipItemArgs
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_ARGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipArgs {
  #[doc = "source-name: LovmActionArgs"]
  pub const LOVM_ACTION_ARGS_OFFSET: usize = 0;
  #[doc = "source-name: LovmActionArgs"]
  pub unsafe fn lovm_action_args(
    &self
  ) -> crate::native::component::gui::atk_tooltip_manager_members::atk_tooltip_args_members::AtkTooltipLovmActionArgs
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOVM_ACTION_ARGS_OFFSET).cast())
  }
  #[doc = "source-name: LovmActionArgs"]
  pub unsafe fn set_lovm_action_args(
    &mut self,
    value: crate::native::component::gui::atk_tooltip_manager_members::atk_tooltip_args_members::AtkTooltipLovmActionArgs
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LOVM_ACTION_ARGS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipArgs {
  #[doc = "source-name: MiragePrismPrismItemArgs"]
  pub const MIRAGE_PRISM_PRISM_ITEM_ARGS_OFFSET: usize = 0;
  #[doc = "source-name: MiragePrismPrismItemArgs"]
  pub unsafe fn mirage_prism_prism_item_args(&self) -> crate::native::component::gui::atk_tooltip_manager_members::atk_tooltip_args_members::AtkTooltipMiragePrismPrismItemArgs{
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MIRAGE_PRISM_PRISM_ITEM_ARGS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MiragePrismPrismItemArgs"]
  pub unsafe fn set_mirage_prism_prism_item_args(
    &mut self,
    value: crate::native::component::gui::atk_tooltip_manager_members::atk_tooltip_args_members::AtkTooltipMiragePrismPrismItemArgs
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MIRAGE_PRISM_PRISM_ITEM_ARGS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTooltipArgs {
  #[doc = "source-name: TextArgs"]
  pub const TEXT_ARGS_OFFSET: usize = 0;
  #[doc = "source-name: TextArgs"]
  pub unsafe fn text_args(
    &self
  ) -> crate::native::component::gui::atk_tooltip_manager_members::atk_tooltip_args_members::AtkTooltipTextArgs {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_ARGS_OFFSET).cast())
  }
  #[doc = "source-name: TextArgs"]
  pub unsafe fn set_text_args(
    &mut self,
    value: crate::native::component::gui::atk_tooltip_manager_members::atk_tooltip_args_members::AtkTooltipTextArgs
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TEXT_ARGS_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkTooltipInfo {
  #[doc = "source-name: AtkTooltipArgs"]
  pub atk_tooltip_args: crate::native::component::gui::atk_tooltip_manager_members::AtkTooltipArgs,
  #[doc = "source-name: ParentId"]
  pub parent_id: u16,
  #[doc = "source-name: Type"]
  pub type_: crate::native::component::gui::AtkTooltipType,
  pub __tail: [u8; 5]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::atk_tooltip_manager_members::AtkTooltipArgs {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_ffade75fcf<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<
    *mut crate::native::component::gui::atk_tooltip_manager_members::AtkTooltipArgs,
    crate::native::support::CallError
  > {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ffade75fcf19>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::component::gui::atk_tooltip_manager_members::AtkTooltipArgs = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}