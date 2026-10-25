// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct DrawData {
  pub __storage: [u8; 128]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DrawData {
  #[doc = "source-name: AnimationVariant"]
  pub const ANIMATION_VARIANT_OFFSET: usize = 26;
  #[doc = "source-name: AnimationVariant"]
  pub unsafe fn animation_variant(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ANIMATION_VARIANT_OFFSET).cast())
  }
  #[doc = "source-name: AnimationVariant"]
  pub unsafe fn set_animation_variant(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ANIMATION_VARIANT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DrawData {
  #[doc = "source-name: CustomizeData"]
  pub const CUSTOMIZE_DATA_OFFSET: usize = 0;
  #[doc = "source-name: CustomizeData"]
  pub unsafe fn customize_data(&self) -> crate::native::client::game::character::CustomizeData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CUSTOMIZE_DATA_OFFSET).cast())
  }
  #[doc = "source-name: CustomizeData"]
  pub unsafe fn set_customize_data(&mut self, value: crate::native::client::game::character::CustomizeData) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CUSTOMIZE_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DrawData {
  #[doc = "source-name: Unk1E"]
  pub const UNK1E_OFFSET: usize = 30;
  #[doc = "source-name: Unk1E"]
  pub unsafe fn unk1e(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK1E_OFFSET).cast())
  }
  #[doc = "source-name: Unk1E"]
  pub unsafe fn set_unk1e(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK1E_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DrawData {
  #[doc = "source-name: _equipments"]
  pub const _EQUIPMENTS_OFFSET: usize = 32;
  #[doc = "source-name: _equipments"]
  pub unsafe fn _equipments(&self) -> [crate::native::client::game::character::EquipmentModelId; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_EQUIPMENTS_OFFSET).cast())
  }
  #[doc = "source-name: _equipments"]
  pub unsafe fn set__equipments(&mut self, value: [crate::native::client::game::character::EquipmentModelId; 10]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_EQUIPMENTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DrawData {
  #[doc = "source-name: _glasses"]
  pub const _GLASSES_OFFSET: usize = 112;
  #[doc = "source-name: _glasses"]
  pub unsafe fn _glasses(&self) -> [crate::native::client::game::character::EquipmentModelId; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_GLASSES_OFFSET).cast())
  }
  #[doc = "source-name: _glasses"]
  pub unsafe fn set__glasses(&mut self, value: [crate::native::client::game::character::EquipmentModelId; 2]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_GLASSES_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::human_members::DrawData {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_ef4d82cb12<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::graphics::scene::human_members::DrawData, crate::native::support::CallError>
  {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ef4d82cb1297>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::client::graphics::scene::human_members::DrawData = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}