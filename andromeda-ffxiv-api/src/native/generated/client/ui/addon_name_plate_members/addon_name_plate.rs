// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct BakeData {
  #[doc = "source-name: U"]
  pub u: i16,
  #[doc = "source-name: V"]
  pub v: i16,
  #[doc = "source-name: Width"]
  pub width: i16,
  #[doc = "source-name: Height"]
  pub height: i16,
  #[doc = "source-name: TextYOffset"]
  pub text_y_offset: i16,
  #[doc = "source-name: Alpha"]
  pub alpha: u8,
  #[doc = "source-name: IsBaked"]
  pub is_baked: u8
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BakePlateRenderer {
    #[doc = "source-name: VirtualTable"]
    pub virtual_table: *mut crate::native::client::ui::addon_name_plate_members::bake_plate_renderer_members::BakePlateRendererVirtualTable,
    pub __pad_0: [u8; 168],
    #[doc = "source-name: Texture"]
    pub texture: *mut crate::native::client::graphics::kernel::Texture,
    pub __pad_1: [u8; 296],
    #[doc = "source-name: RenderTexture"]
    pub render_texture: crate::native::component::gui::AtkRenderTexture,
    pub __pad_2: [u8; 48],
    #[doc = "source-name: CurrentBakeData"]
    pub current_bake_data: *mut crate::native::client::ui::addon_name_plate_members::BakeData,
    #[doc = "source-name: DisableFixedFontResolution"]
    pub disable_fixed_font_resolution: u8,
    pub __tail: [u8; 15],
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct NamePlateObject {
  #[doc = "source-name: BakeData"]
  pub bake_data: crate::native::client::ui::addon_name_plate_members::BakeData,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: RootComponentNode"]
  pub root_component_node: *mut crate::native::component::gui::AtkComponentNode,
  #[doc = "source-name: NameContainer"]
  pub name_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: NameText"]
  pub name_text: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: NameIcon"]
  pub name_icon: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: MarkerIcon"]
  pub marker_icon: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: GaugeBackground"]
  pub gauge_background: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: GaugeFill"]
  pub gauge_fill: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: GaugeContainer"]
  pub gauge_container: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: NameplateCollision"]
  pub nameplate_collision: *mut crate::native::component::gui::AtkCollisionNode,
  #[doc = "source-name: MarkerCollision"]
  pub marker_collision: *mut crate::native::component::gui::AtkCollisionNode,
  #[doc = "source-name: Priority"]
  pub priority: i32,
  #[doc = "source-name: TextW"]
  pub text_w: i16,
  #[doc = "source-name: TextH"]
  pub text_h: i16,
  #[doc = "source-name: IconXAdjust"]
  pub icon_x_adjust: i16,
  #[doc = "source-name: IconYAdjust"]
  pub icon_y_adjust: i16,
  #[doc = "source-name: NamePlateKind"]
  pub name_plate_kind: crate::native::client::ui::UIObjectKind,
  #[doc = "source-name: HPLabelState"]
  pub hp_label_state: u8,
  #[doc = "source-name: ClickThrough"]
  pub click_through: u8,
  #[doc = "source-name: IsPvpEnemy"]
  pub is_pvp_enemy: u8,
  #[doc = "source-name: UseAttackCursor"]
  pub use_attack_cursor: u8,
  #[doc = "source-name: NeedsToBeBaked"]
  pub needs_to_be_baked: u8,
  #[doc = "source-name: DrawOriginalText"]
  pub draw_original_text: u8,
  pub __tail: [u8; 5]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct TextDrawArea {
  #[doc = "source-name: Rect"]
  pub rect: crate::native::common::math::Rectangle,
  #[doc = "source-name: Alignment"]
  pub alignment: crate::native::component::gui::AlignmentType
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::addon_name_plate_members::BakePlateRenderer {
  /// source-name: AllocateBake
  /// Generated native callable for AllocateBake.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn allocate_bake_425fe13072<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    name_plate_object: *mut crate::native::client::ui::addon_name_plate_members::NamePlateObject
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_425fe1307265>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::addon_name_plate_members::NamePlateObject
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, name_plate_object) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::addon_name_plate_members::BakePlateRenderer {
  /// source-name: Draw
  /// Generated native callable for Draw.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn draw_8d01675612<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    node: *mut crate::native::component::gui::AtkTextNode
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_8d01675612f7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkTextNode
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, node) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::addon_name_plate_members::BakePlateRenderer {
  /// source-name: DrawBaked
  /// Generated native callable for DrawBaked.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn draw_baked_f080396966<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    node: *mut crate::native::component::gui::AtkTextNode,
    bake_data: *mut crate::native::client::ui::addon_name_plate_members::BakeData
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f08039696613>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkTextNode,
        *mut crate::native::client::ui::addon_name_plate_members::BakeData
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, node, bake_data) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::addon_name_plate_members::BakePlateRenderer {
  /// source-name: PrepareNode
  /// Generated native callable for PrepareNode.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn prepare_node_973f2fa640<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    out_area: *mut crate::native::client::ui::addon_name_plate_members::TextDrawArea,
    font_set: *mut crate::native::component::gui::atk_font_manager_members::FontSet,
    node: *mut crate::native::component::gui::AtkTextNode
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_973f2fa64000>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::addon_name_plate_members::TextDrawArea,
        *mut crate::native::component::gui::atk_font_manager_members::FontSet,
        *mut crate::native::component::gui::AtkTextNode
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, out_area, font_set, node) });
    }
  }
}