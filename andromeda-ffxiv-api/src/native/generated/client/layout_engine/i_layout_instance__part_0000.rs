// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct AnalyticShapeData {
  #[doc = "source-name: NumRefs"]
  pub num_refs: i32,
  #[doc = "source-name: Crc"]
  pub crc: u32,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Transform"]
  pub transform: crate::native::client::layout_engine::Transform,
  #[doc = "source-name: BoundsMin"]
  pub bounds_min: crate::native::interop::framework::Vector3,
  #[doc = "source-name: MaterialId"]
  pub material_id: u32,
  #[doc = "source-name: BoundsMax"]
  pub bounds_max: crate::native::interop::framework::Vector3,
  #[doc = "source-name: MaterialMask"]
  pub material_mask: u32,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ILayoutInstance {
  #[doc = "source-name: VirtualTable"]
  pub virtual_table: *mut crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable,
  #[doc = "source-name: Layer"]
  pub layer: *mut crate::native::client::layout_engine::layer::LayerManager,
  #[doc = "source-name: Layout"]
  pub layout: *mut crate::native::client::layout_engine::LayoutManager,
  #[doc = "source-name: Id"]
  pub id: crate::native::client::layout_engine::i_layout_instance_members::Identifier,
  #[doc = "source-name: SubId"]
  pub sub_id: u32,
  #[doc = "source-name: IndexInPool"]
  pub index_in_pool: i32,
  #[doc = "source-name: IndexInPrefab"]
  pub index_in_prefab: u8,
  #[doc = "source-name: Flags1"]
  pub flags1: u8,
  #[doc = "source-name: Flags2"]
  pub flags2: u8,
  #[doc = "source-name: Flags3"]
  pub flags3: u8,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct InstanceType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: Aetheryte"]
  pub const AETHERYTE: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: Attribute"]
  pub const ATTRIBUTE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: BattleNpc"]
  pub const BATTLE_NPC: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: BgPart"]
  pub const BG_PART: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ChairMarker"]
  pub const CHAIR_MARKER: Self = Self(69);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: CharaScene"]
  pub const CHARA_SCENE: Self = Self(62);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: Character"]
  pub const CHARACTER: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ClickableRange"]
  pub const CLICKABLE_RANGE: Self = Self(70);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ClientPath"]
  pub const CLIENT_PATH: Self = Self(65);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: Clip"]
  pub const CLIP: Self = Self(17);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ClipCamera"]
  pub const CLIP_CAMERA: Self = Self(19);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ClipCtrlPoint"]
  pub const CLIP_CTRL_POINT: Self = Self(18);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ClipLight"]
  pub const CLIP_LIGHT: Self = Self(20);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ClipReserve00"]
  pub const CLIP_RESERVE00: Self = Self(21);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ClipReserve01"]
  pub const CLIP_RESERVE01: Self = Self(22);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ClipReserve02"]
  pub const CLIP_RESERVE02: Self = Self(23);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ClipReserve03"]
  pub const CLIP_RESERVE03: Self = Self(24);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ClipReserve04"]
  pub const CLIP_RESERVE04: Self = Self(25);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ClipReserve05"]
  pub const CLIP_RESERVE05: Self = Self(26);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ClipReserve06"]
  pub const CLIP_RESERVE06: Self = Self(27);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ClipReserve07"]
  pub const CLIP_RESERVE07: Self = Self(28);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ClipReserve08"]
  pub const CLIP_RESERVE08: Self = Self(29);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ClipReserve09"]
  pub const CLIP_RESERVE09: Self = Self(30);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ClipReserve10"]
  pub const CLIP_RESERVE10: Self = Self(31);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ClipReserve11"]
  pub const CLIP_RESERVE11: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ClipReserve12"]
  pub const CLIP_RESERVE12: Self = Self(33);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ClipReserve13"]
  pub const CLIP_RESERVE13: Self = Self(34);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ClipReserve14"]
  pub const CLIP_RESERVE14: Self = Self(35);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ColliderLayer10"]
  pub const COLLIDER_LAYER10: Self = Self(89);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ColliderLayer7"]
  pub const COLLIDER_LAYER7: Self = Self(86);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ColliderLayer8"]
  pub const COLLIDER_LAYER8: Self = Self(87);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ColliderLayer9"]
  pub const COLLIDER_LAYER9: Self = Self(88);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: CollisionBox"]
  pub const COLLISION_BOX: Self = Self(57);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ControlPoint"]
  pub const CONTROL_POINT: Self = Self(48);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: Culling"]
  pub const CULLING: Self = Self(90);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: CullingBox"]
  pub const CULLING_BOX: Self = Self(90);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: CutAction"]
  pub const CUT_ACTION: Self = Self(63);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: CutActionTimeline"]
  pub const CUT_ACTION_TIMELINE: Self = Self(61);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: CutAssetOnlySelectable"]
  pub const CUT_ASSET_ONLY_SELECTABLE: Self = Self(36);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: Decal"]
  pub const DECAL: Self = Self(83);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: DemiHuman"]
  pub const DEMI_HUMAN: Self = Self(46);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: DoorRange"]
  pub const DOOR_RANGE: Self = Self(58);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: EditGroup"]
  pub const EDIT_GROUP: Self = Self(78);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: EnvLocation"]
  pub const ENV_LOCATION: Self = Self(47);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: EnvSpace"]
  pub const ENV_SPACE: Self = Self(13);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: EquipPreset"]
  pub const EQUIP_PRESET: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: EventEffectRange"]
  pub const EVENT_EFFECT_RANGE: Self = Self(89);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: EventNpc"]
  pub const EVENT_NPC: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: EventObject"]
  pub const EVENT_OBJECT: Self = Self(45);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: EventRange"]
  pub const EVENT_RANGE: Self = Self(49);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ExitRange"]
  pub const EXIT_RANGE: Self = Self(41);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: FateRange"]
  pub const FATE_RANGE: Self = Self(72);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: GameContentsRange"]
  pub const GAME_CONTENTS_RANGE: Self = Self(88);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: Gathering"]
  pub const GATHERING: Self = Self(14);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: GimmickRange"]
  pub const GIMMICK_RANGE: Self = Self(67);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: HelperObject"]
  pub const HELPER_OBJECT: Self = Self(15);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: IndoorObject"]
  pub const INDOOR_OBJECT: Self = Self(76);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: KeepRange"]
  pub const KEEP_RANGE: Self = Self(74);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: Light"]
  pub const LIGHT: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: LineVfx"]
  pub const LINE_VFX: Self = Self(59);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: Lvb"]
  pub const LVB: Self = Self(42);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: MapRange"]
  pub const MAP_RANGE: Self = Self(43);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: Monster"]
  pub const MONSTER: Self = Self(38);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: Movie"]
  pub const MOVIE: Self = Self(54);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: NaviMeshRange"]
  pub const NAVI_MESH_RANGE: Self = Self(44);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ObjectBehaviorSet"]
  pub const OBJECT_BEHAVIOR_SET: Self = Self(53);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: OutdoorObject"]
  pub const OUTDOOR_OBJECT: Self = Self(77);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: PartyMember"]
  pub const PARTY_MEMBER: Self = Self(73);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: Player"]
  pub const PLAYER: Self = Self(37);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: PopRange"]
  pub const POP_RANGE: Self = Self(40);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: PositionMarker"]
  pub const POSITION_MARKER: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: PrefetchRange"]
  pub const PREFETCH_RANGE: Self = Self(71);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: QuestMarker"]
  pub const QUEST_MARKER: Self = Self(51);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: RestBonusRange"]
  pub const REST_BONUS_RANGE: Self = Self(50);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: RoutePath"]
  pub const ROUTE_PATH: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ScenarioExd"]
  pub const SCENARIO_EXD: Self = Self(55);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ScenarioText"]
  pub const SCENARIO_TEXT: Self = Self(56);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ServerPath"]
  pub const SERVER_PATH: Self = Self(66);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: SharedGroup"]
  pub const SHARED_GROUP: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: ShowHideRange"]
  pub const SHOW_HIDE_RANGE: Self = Self(87);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: Sound"]
  pub const SOUND: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: SoundEnvSet"]
  pub const SOUND_ENV_SET: Self = Self(60);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: SphereCastRange"]
  pub const SPHERE_CAST_RANGE: Self = Self(75);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: StableChocobo"]
  pub const STABLE_CHOCOBO: Self = Self(79);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: TargetMarker"]
  pub const TARGET_MARKER: Self = Self(68);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: Timeline"]
  pub const TIMELINE: Self = Self(52);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: Treasure"]
  pub const TREASURE: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: Unk80"]
  pub const UNK80: Self = Self(80);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: Unk81"]
  pub const UNK81: Self = Self(81);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: Unk82"]
  pub const UNK82: Self = Self(82);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: Unk84"]
  pub const UNK84: Self = Self(84);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: Unk85"]
  pub const UNK85: Self = Self(85);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: Unk91"]
  pub const UNK91: Self = Self(91);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: Unk92"]
  pub const UNK92: Self = Self(92);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: Vfx"]
  pub const VFX: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: VolumetricCloud"]
  pub const VOLUMETRIC_CLOUD: Self = Self(93);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: WaterRange"]
  pub const WATER_RANGE: Self = Self(86);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  #[doc = "source-name: Weapon"]
  pub const WEAPON: Self = Self(39);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceType {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct Transform {
  #[doc = "source-name: Translation"]
  pub translation: crate::native::interop::framework::Vector3,
  #[doc = "source-name: Type"]
  pub type_: i32,
  #[doc = "source-name: Rotation"]
  pub rotation: crate::native::interop::framework::Quaternion,
  #[doc = "source-name: Scale"]
  pub scale: crate::native::interop::framework::Vector3,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: ApplyStain
  /// Generated native callable for ApplyStain.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn apply_stain_e7e7aa058e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    stain_color_srgb: *mut crate::native::client::graphics::ByteColor
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e7e7aa058e29>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::ByteColor
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, stain_color_srgb) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: CreatePrimary
  /// Generated native callable for CreatePrimary.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn create_primary_2dacaedc8a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    transform: *mut crate::native::client::layout_engine::Transform,
    path_or_type: *mut core::ffi::c_void
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2dacaedc8a4d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::layout_engine::Transform,
        *mut core::ffi::c_void
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, transform, path_or_type) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: CreateSecondary
  /// Generated native callable for CreateSecondary.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn create_secondary_b83719a92f<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b83719a92f66>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: Deinit
  /// Generated native callable for Deinit.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn deinit_fabacd3519<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_fabacd351948>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: DestroyPrimary
  /// Generated native callable for DestroyPrimary.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn destroy_primary_db5dd7b271<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_db5dd7b2710e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: DestroySecondary
  /// Generated native callable for DestroySecondary.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn destroy_secondary_ea54797cd1<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ea54797cd145>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: Dtor
  /// Generated native callable for Dtor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dtor_ac90c812de<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    free_flags: u8
  ) -> Result<*mut crate::native::client::layout_engine::ILayoutInstance, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ac90c812de7c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u8
      )
        -> *mut crate::native::client::layout_engine::ILayoutInstance =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, free_flags) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: GetAxisAlignedBoundsImpl
  /// Generated native callable for GetAxisAlignedBoundsImpl.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_axis_aligned_bounds_impl_6595afca7c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    out_aligned_bounds: *mut crate::native::common::math::AxisAlignedBounds
  ) -> Result<*mut crate::native::common::math::AxisAlignedBounds, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6595afca7cd8>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::common::math::AxisAlignedBounds
      ) -> *mut crate::native::common::math::AxisAlignedBounds =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, out_aligned_bounds) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: GetBoundingSphereImpl
  /// Generated native callable for GetBoundingSphereImpl.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_bounding_sphere_impl_4595a01baa<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    result: *mut crate::native::interop::framework::Vector4
  ) -> Result<*mut crate::native::interop::framework::Vector4, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4595a01baa1d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::interop::framework::Vector4
      ) -> *mut crate::native::interop::framework::Vector4 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, result) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: GetCollider2
  /// Generated native callable for GetCollider2.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_collider2_a9f4d77848<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::common::component::bg_collision::Collider, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a9f4d77848ad>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::common::component::bg_collision::Collider = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: GetCollider
  /// Generated native callable for GetCollider.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_collider_6233d58888<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::common::component::bg_collision::Collider, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6233d58888db>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::common::component::bg_collision::Collider = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: GetColor
  /// Generated native callable for GetColor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_color_c869537c0d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    color: *mut crate::native::interop::framework::Vector4
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c869537c0d08>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::interop::framework::Vector4
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, color) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: GetGraphics2
  /// Generated native callable for GetGraphics2.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_graphics2_870d3bc4b6<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::graphics::scene::Object, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_870d3bc4b639>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      ) -> *mut crate::native::client::graphics::scene::Object =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: GetGraphics
  /// Generated native callable for GetGraphics.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_graphics_e4b7fc82c9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::graphics::scene::Object, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e4b7fc82c9ea>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      ) -> *mut crate::native::client::graphics::scene::Object =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: GetOrientedBoundsImpl
  /// Generated native callable for GetOrientedBoundsImpl.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_oriented_bounds_impl_293214d0be<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    out_oriented_bounds: *mut crate::native::common::math::OrientedBounds
  ) -> Result<*mut crate::native::common::math::OrientedBounds, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_293214d0be45>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::common::math::OrientedBounds
      ) -> *mut crate::native::common::math::OrientedBounds =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, out_oriented_bounds) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: GetRotation
  /// Generated native callable for GetRotation.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_rotation_35f189a5d0<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    result: *mut crate::native::interop::framework::Quaternion
  ) -> Result<*mut crate::native::interop::framework::Quaternion, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_35f189a5d0fb>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::interop::framework::Quaternion
      ) -> *mut crate::native::interop::framework::Quaternion =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, result) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: GetRotationImpl
  /// Generated native callable for GetRotationImpl.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_rotation_impl_c28dd716dd<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::interop::framework::Quaternion, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c28dd716ddc6>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      ) -> *mut crate::native::interop::framework::Quaternion =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: GetScale
  /// Generated native callable for GetScale.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_scale_ff08d57fe5<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    result: *mut crate::native::interop::framework::Vector3
  ) -> Result<*mut crate::native::interop::framework::Vector3, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ff08d57fe564>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::interop::framework::Vector3
      ) -> *mut crate::native::interop::framework::Vector3 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, result) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: GetScaleImpl
  /// Generated native callable for GetScaleImpl.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_scale_impl_218c50339c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::interop::framework::Vector3, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_218c50339ca1>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::interop::framework::Vector3 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: GetSizeOf
  /// Generated native callable for GetSizeOf.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_size_of_ede7d5302b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ede7d5302be2>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: GetSphereBounds
  /// Generated native callable for GetSphereBounds.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_sphere_bounds_362884784f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    out_sphere_bounds: *mut crate::native::common::math::SphereBounds
  ) -> Result<*mut crate::native::common::math::SphereBounds, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_362884784f0a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::common::math::SphereBounds
      ) -> *mut crate::native::common::math::SphereBounds = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, out_sphere_bounds) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: GetTransform
  /// Generated native callable for GetTransform.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_transform_b65e8066cf<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    result: *mut crate::native::client::layout_engine::Transform
  ) -> Result<*mut crate::native::client::layout_engine::Transform, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b65e8066cfeb>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::layout_engine::Transform
      )
        -> *mut crate::native::client::layout_engine::Transform =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, result) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: GetTransformImpl
  /// Generated native callable for GetTransformImpl.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_transform_impl_e911d77bee<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::layout_engine::Transform, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e911d77beedc>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::client::layout_engine::Transform =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: GetTranslation
  /// Generated native callable for GetTranslation.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_translation_55c9088287<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    result: *mut crate::native::interop::framework::Vector3
  ) -> Result<*mut crate::native::interop::framework::Vector3, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_55c9088287e0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::interop::framework::Vector3
      ) -> *mut crate::native::interop::framework::Vector3 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, result) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: GetTranslationImpl
  /// Generated native callable for GetTranslationImpl.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_translation_impl_44e1dcb9a8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::interop::framework::Vector3, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_44e1dcb9a84d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::interop::framework::Vector3 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: HavePrimary
  /// Generated native callable for HavePrimary.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn have_primary_69da980e99<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_69da980e997f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: HaveSecondary
  /// Generated native callable for HaveSecondary.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn have_secondary_f819c00ec7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f819c00ec7d9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: Init
  /// Generated native callable for Init.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn init_34271ca9c2<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    creator: *mut core::ffi::c_void,
    primary_path: *mut u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_34271ca9c2b4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut core::ffi::c_void, *mut u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, creator, primary_path) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: IsColliderActive
  /// Generated native callable for IsColliderActive.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_collider_active_78e0c63f1b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_78e0c63f1bf5>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: IsColliderLoaded
  /// Generated native callable for IsColliderLoaded.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_collider_loaded_1753eab82b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1753eab82bd0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: IsPrimaryLoaded
  /// Generated native callable for IsPrimaryLoaded.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_primary_loaded_5b5c6eee56<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5b5c6eee5600>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: IsPrimaryReady
  /// Generated native callable for IsPrimaryReady.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_primary_ready_f7276877a6<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f7276877a664>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: SetActive
  /// Generated native callable for SetActive.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_active_d1fa499e9c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    active: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d1fa499e9c11>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, active) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: SetColliderActive
  /// Generated native callable for SetColliderActive.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_collider_active_6ceb4a3986<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    active: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6ceb4a398684>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, active) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: SetColor
  /// Generated native callable for SetColor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_color_35311e7ac9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    color: *mut crate::native::interop::framework::Vector4
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_35311e7ac91b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::interop::framework::Vector4
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, color) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: SetGraphics
  /// Generated native callable for SetGraphics.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_graphics_b6686e6553<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    obj: *mut crate::native::client::graphics::scene::Object,
    transform: *mut crate::native::client::layout_engine::Transform
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b6686e6553f7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::scene::Object,
        *mut crate::native::client::layout_engine::Transform
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, obj, transform) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: SetLayer
  /// Generated native callable for SetLayer.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_layer_f4e155b588<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    layer: *mut crate::native::client::layout_engine::layer::LayerManager
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f4e155b58875>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::layout_engine::layer::LayerManager
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, layer) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: SetProperties
  /// Generated native callable for SetProperties.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_properties_506d78954a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    data: *mut crate::native::client::layout_engine::FileLayerGroupInstance
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_506d78954ae1>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::layout_engine::FileLayerGroupInstance
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, data) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::layout_engine::ILayoutInstance {
  /// source-name: SetRotationImpl
  /// Generated native callable for SetRotationImpl.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_rotation_impl_6e92f4c68b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    value: *mut crate::native::interop::framework::Quaternion
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6e92f4c68b2c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::interop::framework::Quaternion
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, value) });
    }
  }
}