// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct WarpInfo {
  #[doc = "source-name: State"]
  pub state: u32,
  #[doc = "source-name: ElapsedTimeSinceLastWarp"]
  pub elapsed_time_since_last_warp: f32,
  #[doc = "source-name: Unk8"]
  pub unk8: f32,
  #[doc = "source-name: WarpType"]
  pub warp_type: crate::native::client::game::ui::WarpType,
  #[doc = "source-name: ExitRange"]
  pub exit_range: *mut crate::native::client::layout_engine::layer::ExitRangeLayoutInstance,
  #[doc = "source-name: Unk18"]
  pub unk18: i32,
  #[doc = "source-name: Unk1C"]
  pub unk1c: i32,
  #[doc = "source-name: ZoneLineLastHit"]
  pub zone_line_last_hit: crate::native::common::math::Vector3,
  #[doc = "source-name: WarpPos"]
  pub warp_pos: crate::native::common::math::Vector3,
  #[doc = "source-name: Unk40"]
  pub unk40: u8,
  #[doc = "source-name: Unk41"]
  pub unk41: u8,
  #[doc = "source-name: Unk42"]
  pub unk42: u8,
  #[doc = "source-name: Unk43"]
  pub unk43: u8,
  #[doc = "source-name: Unk44"]
  pub unk44: i32,
  #[doc = "source-name: Unk48"]
  pub unk48: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: PopRangeId"]
  pub pop_range_id: u32,
  #[doc = "source-name: Unk50"]
  pub unk50: u8,
  #[doc = "source-name: Unk51"]
  pub unk51: u8,
  #[doc = "source-name: Unk52"]
  pub unk52: u8,
  #[doc = "source-name: Unk53"]
  pub unk53: u8,
  #[doc = "source-name: Unk54"]
  pub unk54: u8,
  #[doc = "source-name: Unk55"]
  pub unk55: u8,
  #[doc = "source-name: Unk56"]
  pub unk56: u8,
  #[doc = "source-name: Unk57"]
  pub unk57: u8,
  #[doc = "source-name: Unk58"]
  pub unk58: i32,
  #[doc = "source-name: Unk5C"]
  pub unk5c: u8,
  #[doc = "source-name: Unk5D"]
  pub unk5d: u8,
  #[doc = "source-name: Unk5E"]
  pub unk5e: u8,
  #[doc = "source-name: Unk5F"]
  pub unk5f: u8,
  #[doc = "source-name: Unk60"]
  pub unk60: f32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: PrefetchCollider"]
  pub prefetch_collider: *mut crate::native::common::component::bg_collision::Collider,
  #[doc = "source-name: PrefetchRange"]
  pub prefetch_range: *mut crate::native::client::layout_engine::layer::PrefetchRangeLayoutInstance,
  #[doc = "source-name: PrefetchRangeBoundInstanceId"]
  pub prefetch_range_bound_instance_id: u32,
  #[doc = "source-name: PrefetchRangePriority"]
  pub prefetch_range_priority: i16,
  pub __pad_2: [u8; 2],
  #[doc = "source-name: PrefetchExitRangeId"]
  pub prefetch_exit_range_id: u32,
  pub __pad_3: [u8; 4],
  #[doc = "source-name: PrefetchExitRange"]
  pub prefetch_exit_range: *mut crate::native::client::layout_engine::layer::ExitRangeLayoutInstance,
  #[doc = "source-name: PrefetchExitRangePos"]
  pub prefetch_exit_range_pos: crate::native::common::math::Vector3,
  #[doc = "source-name: PrefetchExitRangeTerritoryType"]
  pub prefetch_exit_range_territory_type: u16,
  pub __pad_4: [u8; 2],
  #[doc = "source-name: PrefetchExitRangeDestInstanceId"]
  pub prefetch_exit_range_dest_instance_id: i32,
  #[doc = "source-name: UnkA8"]
  pub unk_a8: i32,
  pub __pad_5: [u8; 4],
  #[doc = "source-name: TerritoryTypeBg"]
  pub territory_type_bg: *mut u8,
  #[doc = "source-name: InstanceType"]
  pub instance_type: crate::native::client::layout_engine::InstanceType,
  pub __pad_6: [u8; 3],
  #[doc = "source-name: DestInstanceId"]
  pub dest_instance_id: u32,
  #[doc = "source-name: TerritoryTypeId"]
  pub territory_type_id: u32,
  #[doc = "source-name: UnkC4"]
  pub unk_c4: u8,
  #[doc = "source-name: UnkC5"]
  pub unk_c5: u8,
  #[doc = "source-name: UnkC6"]
  pub unk_c6: u8,
  #[doc = "source-name: UnkC7"]
  pub unk_c7: u8,
  #[doc = "source-name: LocalPlayerDrawObject"]
  pub local_player_draw_object: *mut crate::native::client::graphics::scene::DrawObject,
  #[doc = "source-name: _weapons"]
  pub _weapons: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_scene_weapon; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct WarpType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: ChocoboTaxi"]
  pub const CHOCOBO_TAXI: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: Dive"]
  pub const DIVE: Self = Self(26);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: EnterInstanceContent"]
  pub const ENTER_INSTANCE_CONTENT: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: Event"]
  pub const EVENT: Self = Self(25);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: HousingTeleport"]
  pub const HOUSING_TELEPORT: Self = Self(20);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: LeaveInstanceContent"]
  pub const LEAVE_INSTANCE_CONTENT: Self = Self(13);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: Login"]
  pub const LOGIN: Self = Self(17);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: Normal"]
  pub const NORMAL: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: RentalChocobo"]
  pub const RENTAL_CHOCOBO: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: Resurrection"]
  pub const RESURRECTION: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: Return"]
  pub const RETURN_: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: Revive"]
  pub const REVIVE: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: Teleport"]
  pub const TELEPORT: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: TownTranslate"]
  pub const TOWN_TRANSLATE: Self = Self(15);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: Translate"]
  pub const TRANSLATE: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: Unk11"]
  pub const UNK11: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: Unk14"]
  pub const UNK14: Self = Self(14);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: Unk16"]
  pub const UNK16: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: Unk18"]
  pub const UNK18: Self = Self(18);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: Unk19"]
  pub const UNK19: Self = Self(19);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: Unk2"]
  pub const UNK2: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: Unk21"]
  pub const UNK21: Self = Self(21);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: Unk22"]
  pub const UNK22: Self = Self(22);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: Unk23"]
  pub const UNK23: Self = Self(23);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: Unk24"]
  pub const UNK24: Self = Self(24);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: Unk28"]
  pub const UNK28: Self = Self(28);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: Unk29"]
  pub const UNK29: Self = Self(29);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: Unk30"]
  pub const UNK30: Self = Self(30);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: Unk6"]
  pub const UNK6: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  #[doc = "source-name: WorldTransfer"]
  pub const WORLD_TRANSFER: Self = Self(27);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::WarpInfo {
  /// source-name: CompleteWarp
  /// Generated native callable for CompleteWarp.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn complete_warp_d50f41f610<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    event_param: i32,
    event_id: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d50f41f610ab>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, event_param, event_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::WarpInfo {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_76c7ac8b7b<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_76c7ac8b7bc4>()?;
    __andromeda_prepared.revalidate(context)
  }
}