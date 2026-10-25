// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct BannerData {
  #[doc = "source-name: HasData"]
  pub has_data: u8,
  #[doc = "source-name: Expression"]
  pub expression: u8,
  #[doc = "source-name: CameraZoom"]
  pub camera_zoom: u8,
  #[doc = "source-name: DirectionalLightingColorRed"]
  pub directional_lighting_color_red: u8,
  #[doc = "source-name: DirectionalLightingColorGreen"]
  pub directional_lighting_color_green: u8,
  #[doc = "source-name: DirectionalLightingColorBlue"]
  pub directional_lighting_color_blue: u8,
  #[doc = "source-name: DirectionalLightingBrightness"]
  pub directional_lighting_brightness: u8,
  #[doc = "source-name: AmbientLightingColorRed"]
  pub ambient_lighting_color_red: u8,
  #[doc = "source-name: AmbientLightingColorGreen"]
  pub ambient_lighting_color_green: u8,
  #[doc = "source-name: AmbientLightingColorBlue"]
  pub ambient_lighting_color_blue: u8,
  #[doc = "source-name: AmbientLightingBrightness"]
  pub ambient_lighting_brightness: u8,
  #[doc = "source-name: Flags"]
  pub flags: u8,
  #[doc = "source-name: BannerTimeline"]
  pub banner_timeline: u16,
  #[doc = "source-name: AnimationProgress"]
  pub animation_progress: u16,
  #[doc = "source-name: HeadDirectionY"]
  pub head_direction_y: u16,
  #[doc = "source-name: HeadDirectionX"]
  pub head_direction_x: u16,
  #[doc = "source-name: EyeDirectionY"]
  pub eye_direction_y: u16,
  #[doc = "source-name: EyeDirectionX"]
  pub eye_direction_x: u16,
  #[doc = "source-name: CameraPositionX"]
  pub camera_position_x: u16,
  #[doc = "source-name: CameraPositionY"]
  pub camera_position_y: u16,
  #[doc = "source-name: CameraPositionZ"]
  pub camera_position_z: u16,
  #[doc = "source-name: CameraTargetX"]
  pub camera_target_x: u16,
  #[doc = "source-name: CameraTargetY"]
  pub camera_target_y: u16,
  #[doc = "source-name: CameraTargetZ"]
  pub camera_target_z: u16,
  #[doc = "source-name: ImageRotation"]
  pub image_rotation: u16,
  #[doc = "source-name: DirectionalLightingVerticalAngle"]
  pub directional_lighting_vertical_angle: u16,
  #[doc = "source-name: DirectionalLightingHorizontalAngle"]
  pub directional_lighting_horizontal_angle: u16,
  #[doc = "source-name: BannerDecoration"]
  pub banner_decoration: u16,
  #[doc = "source-name: BannerBg"]
  pub banner_bg: u16,
  #[doc = "source-name: BannerFrame"]
  pub banner_frame: u16,
  #[doc = "source-name: Checksum"]
  pub checksum: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct CharaCard {
  #[doc = "source-name: TempBannerData"]
  pub temp_banner_data: crate::native::client::game::ui::BannerData,
  #[doc = "source-name: CurrentBannerData"]
  pub current_banner_data: crate::native::client::game::ui::BannerData,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: TempCharaCardData"]
  pub temp_chara_card_data: crate::native::client::game::ui::CharaCardData,
  #[doc = "source-name: CurrentCharaCardData"]
  pub current_chara_card_data: crate::native::client::game::ui::CharaCardData,
  #[doc = "source-name: Timestamp"]
  pub timestamp: i32,
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::game::ui::CharaCardFlags,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct CharaCardData {
  #[doc = "source-name: Data8"]
  pub data8: crate::native::client::game::ui::chara_card_data_members::Data8Struct,
  #[doc = "source-name: Data16"]
  pub data16: crate::native::client::game::ui::chara_card_data_members::Data16Struct,
  #[doc = "source-name: Data32"]
  pub data32: crate::native::client::game::ui::chara_card_data_members::Data32Struct
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CharaCardFlags(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaCardFlags {
  #[doc = "source-name: HasCurrentBannerData"]
  pub const HAS_CURRENT_BANNER_DATA: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaCardFlags {
  #[doc = "source-name: HasCurrentCharaCardData"]
  pub const HAS_CURRENT_CHARA_CARD_DATA: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaCardFlags {
  #[doc = "source-name: HasCurrentCharaCardDataTimestamp"]
  pub const HAS_CURRENT_CHARA_CARD_DATA_TIMESTAMP: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaCardFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaCardFlags {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::CharaCard {
  /// source-name: HandleCurrentCharaCardDataPacket
  /// Generated native callable for HandleCurrentCharaCardDataPacket.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn handle_current_chara_card_data_packet_b975966231<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    packet: *mut crate::native::client::game::network::CharaCardPacket
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b97596623155>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::network::CharaCardPacket
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, packet) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::CharaCard {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_84ac59b975<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_84ac59b975b5>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::CharaCard {
  /// source-name: RequestCharaCardForContentId
  /// Generated native callable for RequestCharaCardForContentId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn request_chara_card_for_content_id_db5fa79953<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    content_id: u64
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_db5fa7995300>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u64) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, content_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::CharaCard {
  /// source-name: RequestCharaCardForGameObject
  /// Generated native callable for RequestCharaCardForGameObject.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn request_chara_card_for_game_object_a9d4540bea<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    game_object: *mut crate::native::client::game::object::GameObject
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a9d4540bea59>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::object::GameObject
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, game_object) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::CharaCard {
  /// source-name: RequestCharaCardUpdate
  /// Generated native callable for RequestCharaCardUpdate.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn request_chara_card_update_05620931f6<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_05620931f636>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}