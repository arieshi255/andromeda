// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct TofuBoardEntry {
  #[doc = "source-name: _objects"]
  pub _objects: [crate::native::client::ui::misc::TofuShortObject; 50],
  pub __pad_0: [u8; 1400],
  #[doc = "source-name: IsValid"]
  pub is_valid: u8,
  #[doc = "source-name: Index"]
  pub index: u8,
  #[doc = "source-name: PositionInList"]
  pub position_in_list: u8,
  #[doc = "source-name: Folder"]
  pub folder: u8,
  #[doc = "source-name: _name"]
  pub _name: [u8; 64],
  #[doc = "source-name: ServerTime"]
  pub server_time: u32,
  #[doc = "source-name: Background"]
  pub background: u16,
  #[doc = "source-name: NumberOfObjects"]
  pub number_of_objects: u8,
  #[doc = "source-name: Unk10B3"]
  pub unk10b3: u8
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct TofuFolderEntry {
  #[doc = "source-name: IsValid"]
  pub is_valid: u8,
  #[doc = "source-name: Index"]
  pub index: u8,
  #[doc = "source-name: PositionInList"]
  pub position_in_list: u8,
  #[doc = "source-name: _name"]
  pub _name: [u8; 64],
  #[doc = "source-name: IsBoard"]
  pub is_board: u8,
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TofuFullObject {
  pub __pad_0: [u8; 2],
  #[doc = "source-name: ObjectType"]
  pub object_type: crate::native::client::ui::misc::TofuObjectType,
  pub __pad_1: [u8; 12],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: PosX"]
  pub pos_x: u16,
  #[doc = "source-name: PosY"]
  pub pos_y: u16,
  pub __pad_2: [u8; 4],
  #[doc = "source-name: Scale"]
  pub scale: u16,
  #[doc = "source-name: Angle"]
  pub angle: u16,
  #[doc = "source-name: RGBA"]
  pub rgba: crate::native::client::graphics::ByteColor,
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::ui::misc::TofuObjectFlags,
  #[doc = "source-name: ArgExtra1"]
  pub arg_extra1: u16,
  #[doc = "source-name: ArgExtra2"]
  pub arg_extra2: u16,
  #[doc = "source-name: ArgExtra3"]
  pub arg_extra3: u16,
  #[doc = "source-name: TextContent"]
  pub text_content: crate::native::client::system::string::Utf8String,
  pub __pad_3: [u8; 8],
  #[doc = "source-name: _argDatas"]
  pub _arg_datas: [crate::native::client::ui::misc::TofuObjectArgData; 5],
  #[doc = "source-name: InnerObjects"]
  pub inner_objects: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_misc_tofufullobject,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TofuObjectArgData {
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  pub __tail: [u8; 16]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TofuObjectFlags(pub u16);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectFlags {
  #[doc = "source-name: IsLocked"]
  pub const IS_LOCKED: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectFlags {
  #[doc = "source-name: IsVisible"]
  pub const IS_VISIBLE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectFlags {
  pub const fn from_raw(value: u16) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u16 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TofuObjectType(pub u16);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Arcanist"]
  pub const ARCANIST: Self = Self(25);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Archer"]
  pub const ARCHER: Self = Self(22);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Astrologian"]
  pub const ASTROLOGIAN: Self = Self(39);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Bard"]
  pub const BARD: Self = Self(31);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: BarrierHealer"]
  pub const BARRIER_HEALER: Self = Self(123);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Beastmaster"]
  pub const BEASTMASTER: Self = Self(141);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: BlackMage"]
  pub const BLACK_MAGE: Self = Self(33);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: BlueLockOnMarker"]
  pub const BLUE_LOCK_ON_MARKER: Self = Self(132);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: BlueMage"]
  pub const BLUE_MAGE: Self = Self(42);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: CheckeredCircle"]
  pub const CHECKERED_CIRCLE: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: CheckeredSquare"]
  pub const CHECKERED_SQUARE: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: CircleAoE"]
  pub const CIRCLE_AO_E: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: CircleMarker"]
  pub const CIRCLE_MARKER: Self = Self(76);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: CircleSymbol"]
  pub const CIRCLE_SYMBOL: Self = Self(87);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Conjurer"]
  pub const CONJURER: Self = Self(23);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: DPS"]
  pub const DPS: Self = Self(53);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: DPS1"]
  pub const DPS1: Self = Self(54);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: DPS2"]
  pub const DPS2: Self = Self(55);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: DPS3"]
  pub const DPS3: Self = Self(56);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: DPS4"]
  pub const DPS4: Self = Self(57);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: DPS5"]
  pub const DPS5: Self = Self(58);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: DPS6"]
  pub const DPS6: Self = Self(59);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Dancer"]
  pub const DANCER: Self = Self(44);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: DarkKnight"]
  pub const DARK_KNIGHT: Self = Self(38);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Donut"]
  pub const DONUT: Self = Self(17);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Dragoon"]
  pub const DRAGOON: Self = Self(30);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: EnfeeblementEffect"]
  pub const ENFEEBLEMENT_EFFECT: Self = Self(114);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: EnhancementEffect"]
  pub const ENHANCEMENT_EFFECT: Self = Self(113);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: FanAoE"]
  pub const FAN_AO_E: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: FourPersonAoE"]
  pub const FOUR_PERSON_AO_E: Self = Self(130);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Gaze"]
  pub const GAZE: Self = Self(13);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Gladiator"]
  pub const GLADIATOR: Self = Self(18);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: GreenLockOnMarker"]
  pub const GREEN_LOCK_ON_MARKER: Self = Self(134);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: GreyCircle"]
  pub const GREY_CIRCLE: Self = Self(124);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: GreyCirclePlain"]
  pub const GREY_CIRCLE_PLAIN: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: GreySquare"]
  pub const GREY_SQUARE: Self = Self(125);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: GreySquarePlain"]
  pub const GREY_SQUARE_PLAIN: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Group"]
  pub const GROUP: Self = Self(105);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Gunbreaker"]
  pub const GUNBREAKER: Self = Self(43);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Healer"]
  pub const HEALER: Self = Self(50);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Healer1"]
  pub const HEALER1: Self = Self(51);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Healer2"]
  pub const HEALER2: Self = Self(52);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: HighlightedCircle"]
  pub const HIGHLIGHTED_CIRCLE: Self = Self(135);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: HighlightedSquare"]
  pub const HIGHLIGHTED_SQUARE: Self = Self(137);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: HighlightedTriangle"]
  pub const HIGHLIGHTED_TRIANGLE: Self = Self(138);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: HighlightedX"]
  pub const HIGHLIGHTED_X: Self = Self(136);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Lancer"]
  pub const LANCER: Self = Self(21);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: LargeEnemy"]
  pub const LARGE_ENEMY: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Line"]
  pub const LINE: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: LineAoE"]
  pub const LINE_AO_E: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: LineStack"]
  pub const LINE_STACK: Self = Self(15);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: LinearKnockback"]
  pub const LINEAR_KNOCKBACK: Self = Self(110);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Machinist"]
  pub const MACHINIST: Self = Self(37);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: MagicalRangedDPS"]
  pub const MAGICAL_RANGED_DPS: Self = Self(121);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Marauder"]
  pub const MARAUDER: Self = Self(20);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: MediumEnemy"]
  pub const MEDIUM_ENEMY: Self = Self(62);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: MediumEnemy2"]
  pub const MEDIUM_ENEMY2: Self = Self(63);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: MeleeDPS"]
  pub const MELEE_DPS: Self = Self(118);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Monk"]
  pub const MONK: Self = Self(28);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: MovingCircleAoE"]
  pub const MOVING_CIRCLE_AO_E: Self = Self(126);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Ninja"]
  pub const NINJA: Self = Self(36);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: OnePersonAoE"]
  pub const ONE_PERSON_AO_E: Self = Self(127);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Paladin"]
  pub const PALADIN: Self = Self(27);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: PhysicalRangedDPS"]
  pub const PHYSICAL_RANGED_DPS: Self = Self(120);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Pictomancer"]
  pub const PICTOMANCER: Self = Self(102);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: PlusMarker"]
  pub const PLUS_MARKER: Self = Self(77);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Proximity"]
  pub const PROXIMITY: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: ProximityPlayerTargeted"]
  pub const PROXIMITY_PLAYER_TARGETED: Self = Self(107);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Pugilist"]
  pub const PUGILIST: Self = Self(19);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: PureHealer"]
  pub const PURE_HEALER: Self = Self(122);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: PurpleLockOnMarker"]
  pub const PURPLE_LOCK_ON_MARKER: Self = Self(133);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: RadialKnockback"]
  pub const RADIAL_KNOCKBACK: Self = Self(109);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: RangedDPS"]
  pub const RANGED_DPS: Self = Self(119);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Reaper"]
  pub const REAPER: Self = Self(45);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: RedLockOnMarker"]
  pub const RED_LOCK_ON_MARKER: Self = Self(131);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: RedMage"]
  pub const RED_MAGE: Self = Self(41);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Rogue"]
  pub const ROGUE: Self = Self(26);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Rotate"]
  pub const ROTATE: Self = Self(103);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: RotateClockwise"]
  pub const ROTATE_CLOCKWISE: Self = Self(139);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: RotateCounterclockwise"]
  pub const ROTATE_COUNTERCLOCKWISE: Self = Self(140);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Sage"]
  pub const SAGE: Self = Self(46);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Samurai"]
  pub const SAMURAI: Self = Self(40);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Scholar"]
  pub const SCHOLAR: Self = Self(35);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: SmallEnemy"]
  pub const SMALL_ENEMY: Self = Self(60);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: SmallEnemy2"]
  pub const SMALL_ENEMY2: Self = Self(61);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: SquareMarker"]
  pub const SQUARE_MARKER: Self = Self(75);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: SquareSymbol"]
  pub const SQUARE_SYMBOL: Self = Self(90);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Stack"]
  pub const STACK: Self = Self(14);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: StackMultiHit"]
  pub const STACK_MULTI_HIT: Self = Self(106);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Summoner"]
  pub const SUMMONER: Self = Self(34);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Tank"]
  pub const TANK: Self = Self(47);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Tank1"]
  pub const TANK1: Self = Self(48);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Tank2"]
  pub const TANK2: Self = Self(49);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: TankbusterSingleTarget"]
  pub const TANKBUSTER_SINGLE_TARGET: Self = Self(108);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: TargetToAttack1"]
  pub const TARGET_TO_ATTACK1: Self = Self(65);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: TargetToAttack2"]
  pub const TARGET_TO_ATTACK2: Self = Self(66);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: TargetToAttack3"]
  pub const TARGET_TO_ATTACK3: Self = Self(67);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: TargetToAttack4"]
  pub const TARGET_TO_ATTACK4: Self = Self(68);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: TargetToAttack5"]
  pub const TARGET_TO_ATTACK5: Self = Self(69);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: TargetToAttack6"]
  pub const TARGET_TO_ATTACK6: Self = Self(115);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: TargetToAttack7"]
  pub const TARGET_TO_ATTACK7: Self = Self(116);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: TargetToAttack8"]
  pub const TARGET_TO_ATTACK8: Self = Self(117);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: TargetToBind1"]
  pub const TARGET_TO_BIND1: Self = Self(70);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: TargetToBind2"]
  pub const TARGET_TO_BIND2: Self = Self(71);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: TargetToBind3"]
  pub const TARGET_TO_BIND3: Self = Self(72);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: TargetToIgnore1"]
  pub const TARGET_TO_IGNORE1: Self = Self(73);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: TargetToIgnore2"]
  pub const TARGET_TO_IGNORE2: Self = Self(74);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: TargetingIndicator"]
  pub const TARGETING_INDICATOR: Self = Self(112);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Text"]
  pub const TEXT: Self = Self(100);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Thaumaturge"]
  pub const THAUMATURGE: Self = Self(24);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: ThreePersonAoE"]
  pub const THREE_PERSON_AO_E: Self = Self(129);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Tower"]
  pub const TOWER: Self = Self(111);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: TriangleMarker"]
  pub const TRIANGLE_MARKER: Self = Self(78);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: TriangleSymbol"]
  pub const TRIANGLE_SYMBOL: Self = Self(89);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: TwoPersonAoE"]
  pub const TWO_PERSON_AO_E: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Unknown91"]
  pub const UNKNOWN91: Self = Self(91);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Unknown92"]
  pub const UNKNOWN92: Self = Self(92);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Unknown93"]
  pub const UNKNOWN93: Self = Self(93);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Unknown95"]
  pub const UNKNOWN95: Self = Self(95);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Unknown96"]
  pub const UNKNOWN96: Self = Self(96);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Unknown97"]
  pub const UNKNOWN97: Self = Self(97);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Unknown98"]
  pub const UNKNOWN98: Self = Self(98);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Unknown99"]
  pub const UNKNOWN99: Self = Self(99);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: UnusedArrowClockwise"]
  pub const UNUSED_ARROW_CLOCKWISE: Self = Self(104);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: UpArrow"]
  pub const UP_ARROW: Self = Self(94);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Viper"]
  pub const VIPER: Self = Self(101);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Warrior"]
  pub const WARRIOR: Self = Self(29);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Waymark1"]
  pub const WAYMARK1: Self = Self(83);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Waymark2"]
  pub const WAYMARK2: Self = Self(84);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Waymark3"]
  pub const WAYMARK3: Self = Self(85);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: Waymark4"]
  pub const WAYMARK4: Self = Self(86);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: WaymarkA"]
  pub const WAYMARK_A: Self = Self(79);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: WaymarkB"]
  pub const WAYMARK_B: Self = Self(80);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: WaymarkC"]
  pub const WAYMARK_C: Self = Self(81);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: WaymarkD"]
  pub const WAYMARK_D: Self = Self(82);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: WhiteCirclePlain"]
  pub const WHITE_CIRCLE_PLAIN: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: WhiteCircleTiled"]
  pub const WHITE_CIRCLE_TILED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: WhiteMage"]
  pub const WHITE_MAGE: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: WhiteSquarePlain"]
  pub const WHITE_SQUARE_PLAIN: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: WhiteSquareTiled"]
  pub const WHITE_SQUARE_TILED: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  #[doc = "source-name: XSymbol"]
  pub const X_SYMBOL: Self = Self(88);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TofuObjectType {
  pub const fn from_raw(value: u16) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u16 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct TofuShortObject {
  #[doc = "source-name: _text"]
  pub _text: [u8; 32],
  #[doc = "source-name: RGBA"]
  pub rgba: crate::native::client::graphics::ByteColor,
  #[doc = "source-name: PosX"]
  pub pos_x: u16,
  #[doc = "source-name: PosY"]
  pub pos_y: u16,
  #[doc = "source-name: ObjectType"]
  pub object_type: crate::native::client::ui::misc::TofuObjectType,
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::ui::misc::TofuObjectFlags,
  #[doc = "source-name: Angle"]
  pub angle: u16,
  #[doc = "source-name: ArgsA"]
  pub args_a: u16,
  #[doc = "source-name: ArgsB"]
  pub args_b: u16,
  #[doc = "source-name: ArgsC"]
  pub args_c: u16,
  #[doc = "source-name: Scale"]
  pub scale: u8,
  pub __tail: [u8; 3]
}
