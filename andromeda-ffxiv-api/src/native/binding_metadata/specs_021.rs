#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_0b50314c8f59;
pub const ID_0b50314c8f59: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group",
  "SharedGroupLayoutInstance",
  "StopTimeline",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SharedGroupLayoutInstance.StopTimeline(System.UInt32)~System.Boolean"
);
pub const ABI_0b50314c8f59: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x27, 0xcc, 0x49, 0xf9, 0x46, 0xca, 0x9b, 0x4d, 0x83, 0x45, 0xf6, 0x80, 0xaf, 0x65, 0x4e, 0x63, 0x96, 0x09, 0x9c,
  0x63, 0xcc, 0x8b, 0x3f, 0x82, 0xd3, 0xe3, 0x76, 0x9f, 0xa3, 0x27, 0x29, 0xab
]);
pub const SPEC_0b50314c8f59: BindingSpec = BindingSpec::new(
  ID_0b50314c8f59,
  BindingKind::Direct,
  ABI_0b50314c8f59,
  super::layouts_009::Layout_9baf4bf6dac6
);
impl Binding for Binding_0b50314c8f59 {
  const SPEC: BindingSpec = SPEC_0b50314c8f59;
}

pub struct Binding_5f152afc91a9;
pub const ID_5f152afc91a9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group",
  "TimeLineContainer",
  "FindInstanceBySubId",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.TimeLineContainer.FindInstanceBySubId(System.UInt32)~FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.TimeLineLayoutInstance*"
);
pub const ABI_5f152afc91a9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x71, 0x9d, 0xe8, 0x04, 0x7c, 0x36, 0xe9, 0xd0, 0x23, 0xb2, 0xa7, 0xa9, 0xe4, 0x75, 0xe9, 0x32, 0x54, 0x7f, 0x56,
  0xd8, 0x6f, 0x1a, 0x83, 0x4c, 0xe9, 0x91, 0xa1, 0x4d, 0xb5, 0x6f, 0x11, 0x59
]);
pub const SPEC_5f152afc91a9: BindingSpec = BindingSpec::new(
  ID_5f152afc91a9,
  BindingKind::Direct,
  ABI_5f152afc91a9,
  super::layouts_009::Layout_c3167de6eae7
);
impl Binding for Binding_5f152afc91a9 {
  const SPEC: BindingSpec = SPEC_5f152afc91a9;
}

pub struct Binding_e7e7aa058e29;
pub const ID_e7e7aa058e29: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "ApplyStain",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.ApplyStain(FFXIVClientStructs.FFXIV.Client.Graphics.ByteColor*)"
);
pub const ABI_e7e7aa058e29: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x22, 0x22, 0xdc, 0x43, 0x7c, 0xe7, 0x70, 0x2c, 0xfb, 0x83, 0xaf, 0x82, 0x3f, 0x9e, 0xf4, 0x86, 0x8f, 0x22, 0x26,
  0x75, 0x7c, 0x17, 0x18, 0xf4, 0x94, 0x10, 0x57, 0x3d, 0x1d, 0x1c, 0x20, 0x40
]);
pub const SPEC_e7e7aa058e29: BindingSpec = BindingSpec::new(
  ID_e7e7aa058e29,
  BindingKind::Virtual,
  ABI_e7e7aa058e29,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_e7e7aa058e29 {
  const SPEC: BindingSpec = SPEC_e7e7aa058e29;
}

pub struct Binding_2dacaedc8a4d;
pub const ID_2dacaedc8a4d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "CreatePrimary",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.CreatePrimary(FFXIVClientStructs.FFXIV.Client.LayoutEngine.Transform*,System.Void*)"
);
pub const ABI_2dacaedc8a4d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x50, 0x00, 0xa4, 0x05, 0xc0, 0x32, 0x77, 0x83, 0x7e, 0x5a, 0x42, 0xe9, 0xd8, 0xac, 0x4d, 0xec, 0x8b, 0x90, 0x3e,
  0xdd, 0x7e, 0x4f, 0xf4, 0x00, 0xc6, 0xef, 0xa9, 0x3f, 0x57, 0x01, 0xa3, 0xd2
]);
pub const SPEC_2dacaedc8a4d: BindingSpec = BindingSpec::new(
  ID_2dacaedc8a4d,
  BindingKind::Virtual,
  ABI_2dacaedc8a4d,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_2dacaedc8a4d {
  const SPEC: BindingSpec = SPEC_2dacaedc8a4d;
}

pub struct Binding_b83719a92f66;
pub const ID_b83719a92f66: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "CreateSecondary",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.CreateSecondary"
);
pub const ABI_b83719a92f66: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x58, 0xba, 0xf2, 0xfd, 0xd4, 0x44, 0xbf, 0x08, 0x12, 0xac, 0x22, 0xc8, 0xdc, 0x4e, 0xa4, 0x93, 0xab, 0xfa, 0xd8,
  0xe8, 0x41, 0x0a, 0xee, 0x32, 0x08, 0x79, 0xa0, 0x74, 0x01, 0xa0, 0x33, 0x1c
]);
pub const SPEC_b83719a92f66: BindingSpec = BindingSpec::new(
  ID_b83719a92f66,
  BindingKind::Virtual,
  ABI_b83719a92f66,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_b83719a92f66 {
  const SPEC: BindingSpec = SPEC_b83719a92f66;
}

pub struct Binding_fabacd351948;
pub const ID_fabacd351948: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "Deinit",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.Deinit"
);
pub const ABI_fabacd351948: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc9, 0xce, 0x94, 0x8b, 0x7b, 0xeb, 0x69, 0xbc, 0x21, 0xa6, 0x72, 0x25, 0xa6, 0x1b, 0x5c, 0xe3, 0xaf, 0xf1, 0xc7,
  0xbe, 0x49, 0x64, 0x51, 0x1c, 0x3a, 0x4f, 0x59, 0xb2, 0x20, 0xd9, 0x5f, 0x9c
]);
pub const SPEC_fabacd351948: BindingSpec = BindingSpec::new(
  ID_fabacd351948,
  BindingKind::Virtual,
  ABI_fabacd351948,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_fabacd351948 {
  const SPEC: BindingSpec = SPEC_fabacd351948;
}

pub struct Binding_db5dd7b2710e;
pub const ID_db5dd7b2710e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "DestroyPrimary",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.DestroyPrimary"
);
pub const ABI_db5dd7b2710e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x01, 0x88, 0x9c, 0x40, 0x66, 0x78, 0x10, 0x99, 0x5b, 0xe8, 0x15, 0x08, 0xd1, 0x8f, 0xd4, 0xdd, 0xfd, 0x89, 0xc3,
  0x1c, 0xef, 0xa7, 0xa3, 0x4e, 0xf6, 0xf7, 0x3c, 0x9b, 0xb1, 0x1d, 0x11, 0x4b
]);
pub const SPEC_db5dd7b2710e: BindingSpec = BindingSpec::new(
  ID_db5dd7b2710e,
  BindingKind::Virtual,
  ABI_db5dd7b2710e,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_db5dd7b2710e {
  const SPEC: BindingSpec = SPEC_db5dd7b2710e;
}

pub struct Binding_ea54797cd145;
pub const ID_ea54797cd145: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "DestroySecondary",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.DestroySecondary"
);
pub const ABI_ea54797cd145: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4f, 0x4d, 0x4d, 0xef, 0x00, 0x51, 0xd6, 0x08, 0xb6, 0x0b, 0x4b, 0x1f, 0xa3, 0x17, 0xf2, 0xc7, 0x3b, 0x2f, 0x35,
  0x6b, 0xe5, 0x5a, 0x2b, 0x6e, 0x42, 0x0b, 0x2d, 0x0b, 0x2e, 0x1c, 0x86, 0xc1
]);
pub const SPEC_ea54797cd145: BindingSpec = BindingSpec::new(
  ID_ea54797cd145,
  BindingKind::Virtual,
  ABI_ea54797cd145,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_ea54797cd145 {
  const SPEC: BindingSpec = SPEC_ea54797cd145;
}

pub struct Binding_ac90c812de7c;
pub const ID_ac90c812de7c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance*"
);
pub const ABI_ac90c812de7c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfc, 0x8b, 0x5f, 0x57, 0x84, 0x38, 0xfd, 0x5c, 0xe3, 0x09, 0x61, 0xdb, 0xae, 0x94, 0x75, 0xd2, 0x7a, 0xa5, 0xce,
  0x45, 0x62, 0x17, 0x98, 0x99, 0x61, 0xe6, 0x5a, 0xeb, 0x97, 0x2f, 0xc6, 0xdd
]);
pub const SPEC_ac90c812de7c: BindingSpec = BindingSpec::new(
  ID_ac90c812de7c,
  BindingKind::Virtual,
  ABI_ac90c812de7c,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_ac90c812de7c {
  const SPEC: BindingSpec = SPEC_ac90c812de7c;
}

pub struct Binding_6595afca7cd8;
pub const ID_6595afca7cd8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "GetAxisAlignedBoundsImpl",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.GetAxisAlignedBoundsImpl(FFXIVClientStructs.FFXIV.Common.Math.AxisAlignedBounds*)~FFXIVClientStructs.FFXIV.Common.Math.AxisAlignedBounds*"
);
pub const ABI_6595afca7cd8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2b, 0x69, 0xb5, 0xc7, 0xf2, 0x60, 0x9f, 0x04, 0x89, 0x32, 0xfa, 0x7d, 0x4d, 0xe0, 0x01, 0x7b, 0x4a, 0xce, 0xbf,
  0x94, 0x7e, 0xe3, 0x85, 0xf5, 0xaf, 0x8e, 0x89, 0x9c, 0x75, 0x9e, 0xef, 0x2b
]);
pub const SPEC_6595afca7cd8: BindingSpec = BindingSpec::new(
  ID_6595afca7cd8,
  BindingKind::Virtual,
  ABI_6595afca7cd8,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_6595afca7cd8 {
  const SPEC: BindingSpec = SPEC_6595afca7cd8;
}

pub struct Binding_4595a01baa1d;
pub const ID_4595a01baa1d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "GetBoundingSphereImpl",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.GetBoundingSphereImpl(System.Numerics.Vector4*)~System.Numerics.Vector4*"
);
pub const ABI_4595a01baa1d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x38, 0xef, 0xc3, 0xc8, 0xa3, 0x88, 0xc6, 0x34, 0x26, 0xbe, 0x93, 0xe9, 0x14, 0x87, 0xcf, 0xf2, 0xd2, 0x6c, 0xa9,
  0xce, 0x87, 0x24, 0x00, 0x68, 0xe9, 0x19, 0xca, 0xe4, 0x9b, 0x10, 0x13, 0xc0
]);
pub const SPEC_4595a01baa1d: BindingSpec = BindingSpec::new(
  ID_4595a01baa1d,
  BindingKind::Virtual,
  ABI_4595a01baa1d,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_4595a01baa1d {
  const SPEC: BindingSpec = SPEC_4595a01baa1d;
}

pub struct Binding_a9f4d77848ad;
pub const ID_a9f4d77848ad: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "GetCollider2",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.GetCollider2~FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Collider*"
);
pub const ABI_a9f4d77848ad: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe9, 0xdb, 0x81, 0xf3, 0xd3, 0x2f, 0xa9, 0x03, 0x30, 0x5b, 0xc3, 0xe0, 0x78, 0x67, 0x57, 0x85, 0xc9, 0xfa, 0x87,
  0x3c, 0xf7, 0x84, 0x64, 0xd7, 0x2f, 0xca, 0x8e, 0xf4, 0xe9, 0xdb, 0xcc, 0xe0
]);
pub const SPEC_a9f4d77848ad: BindingSpec = BindingSpec::new(
  ID_a9f4d77848ad,
  BindingKind::Virtual,
  ABI_a9f4d77848ad,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_a9f4d77848ad {
  const SPEC: BindingSpec = SPEC_a9f4d77848ad;
}

pub struct Binding_6233d58888db;
pub const ID_6233d58888db: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "GetCollider",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.GetCollider~FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Collider*"
);
pub const ABI_6233d58888db: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x39, 0xf1, 0xbf, 0x0e, 0x12, 0x29, 0x62, 0x34, 0x79, 0x6f, 0x8b, 0x72, 0x08, 0x20, 0x51, 0x7c, 0xc5, 0x09, 0xc5,
  0xf0, 0x1e, 0x58, 0x44, 0xa9, 0x5e, 0xaf, 0x2a, 0x17, 0x67, 0x87, 0x07, 0x43
]);
pub const SPEC_6233d58888db: BindingSpec = BindingSpec::new(
  ID_6233d58888db,
  BindingKind::Virtual,
  ABI_6233d58888db,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_6233d58888db {
  const SPEC: BindingSpec = SPEC_6233d58888db;
}

pub struct Binding_c869537c0d08;
pub const ID_c869537c0d08: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "GetColor",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.GetColor(System.Numerics.Vector4*)"
);
pub const ABI_c869537c0d08: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0e, 0xff, 0xaf, 0x12, 0x60, 0x57, 0xac, 0x00, 0x22, 0x6b, 0x10, 0xe6, 0x2e, 0xd4, 0xe9, 0xb9, 0x78, 0xdb, 0x7c,
  0xce, 0x54, 0x76, 0x5a, 0xe8, 0x03, 0x09, 0x6f, 0x84, 0xe1, 0x05, 0x9e, 0x3c
]);
pub const SPEC_c869537c0d08: BindingSpec = BindingSpec::new(
  ID_c869537c0d08,
  BindingKind::Virtual,
  ABI_c869537c0d08,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_c869537c0d08 {
  const SPEC: BindingSpec = SPEC_c869537c0d08;
}

pub struct Binding_870d3bc4b639;
pub const ID_870d3bc4b639: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "GetGraphics2",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.GetGraphics2~FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Object*"
);
pub const ABI_870d3bc4b639: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x88, 0xbd, 0x9c, 0x57, 0x35, 0x48, 0x1a, 0x3f, 0x05, 0x2d, 0x5f, 0xf7, 0x44, 0xb5, 0xfa, 0x04, 0x31, 0x0b, 0x4b,
  0xda, 0xd4, 0xd7, 0x7a, 0x6e, 0x37, 0x80, 0x38, 0xc8, 0x2b, 0x7b, 0xa0, 0xf3
]);
pub const SPEC_870d3bc4b639: BindingSpec = BindingSpec::new(
  ID_870d3bc4b639,
  BindingKind::Virtual,
  ABI_870d3bc4b639,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_870d3bc4b639 {
  const SPEC: BindingSpec = SPEC_870d3bc4b639;
}

pub struct Binding_e4b7fc82c9ea;
pub const ID_e4b7fc82c9ea: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "GetGraphics",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.GetGraphics~FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Object*"
);
pub const ABI_e4b7fc82c9ea: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2d, 0xee, 0xdb, 0x46, 0xcf, 0xc0, 0x4b, 0x32, 0xf9, 0x2d, 0x0d, 0xc3, 0x52, 0x6e, 0xd5, 0x85, 0x82, 0xb3, 0xb3,
  0xec, 0x44, 0x2e, 0x9f, 0x53, 0xfd, 0xf1, 0xb7, 0xcb, 0xc4, 0x88, 0x59, 0xac
]);
pub const SPEC_e4b7fc82c9ea: BindingSpec = BindingSpec::new(
  ID_e4b7fc82c9ea,
  BindingKind::Virtual,
  ABI_e4b7fc82c9ea,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_e4b7fc82c9ea {
  const SPEC: BindingSpec = SPEC_e4b7fc82c9ea;
}

pub struct Binding_293214d0be45;
pub const ID_293214d0be45: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "GetOrientedBoundsImpl",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.GetOrientedBoundsImpl(FFXIVClientStructs.FFXIV.Common.Math.OrientedBounds*)~FFXIVClientStructs.FFXIV.Common.Math.OrientedBounds*"
);
pub const ABI_293214d0be45: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x03, 0xd1, 0x08, 0x00, 0x67, 0xb8, 0x8e, 0x59, 0x3d, 0x38, 0x19, 0x39, 0xe6, 0x2e, 0x3a, 0xe3, 0x83, 0xb2, 0x3f,
  0x9f, 0x2c, 0xe6, 0x6e, 0xe2, 0x37, 0x26, 0x01, 0x93, 0x62, 0x1c, 0x5b, 0x9c
]);
pub const SPEC_293214d0be45: BindingSpec = BindingSpec::new(
  ID_293214d0be45,
  BindingKind::Virtual,
  ABI_293214d0be45,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_293214d0be45 {
  const SPEC: BindingSpec = SPEC_293214d0be45;
}

pub struct Binding_35f189a5d0fb;
pub const ID_35f189a5d0fb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "GetRotation",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.GetRotation(System.Numerics.Quaternion*)~System.Numerics.Quaternion*"
);
pub const ABI_35f189a5d0fb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xee, 0xf2, 0xa2, 0x91, 0x78, 0x1d, 0xce, 0x70, 0xda, 0x40, 0x23, 0xf7, 0xc5, 0xea, 0xce, 0xe9, 0x0d, 0xf4, 0x7a,
  0xc4, 0xa6, 0x0c, 0x66, 0x96, 0x20, 0x78, 0xa9, 0xd3, 0x6c, 0x30, 0xfc, 0xdf
]);
pub const SPEC_35f189a5d0fb: BindingSpec = BindingSpec::new(
  ID_35f189a5d0fb,
  BindingKind::Virtual,
  ABI_35f189a5d0fb,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_35f189a5d0fb {
  const SPEC: BindingSpec = SPEC_35f189a5d0fb;
}

pub struct Binding_c28dd716ddc6;
pub const ID_c28dd716ddc6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "GetRotationImpl",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.GetRotationImpl~System.Numerics.Quaternion*"
);
pub const ABI_c28dd716ddc6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa3, 0x75, 0xa2, 0x0e, 0x29, 0x33, 0xd1, 0x55, 0xee, 0x96, 0xcd, 0x08, 0xe2, 0x6c, 0xda, 0x6e, 0x4f, 0xe5, 0xa4,
  0x2f, 0x61, 0x92, 0xa1, 0xdf, 0xed, 0x9a, 0x39, 0x4d, 0xdf, 0x19, 0xbf, 0x75
]);
pub const SPEC_c28dd716ddc6: BindingSpec = BindingSpec::new(
  ID_c28dd716ddc6,
  BindingKind::Virtual,
  ABI_c28dd716ddc6,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_c28dd716ddc6 {
  const SPEC: BindingSpec = SPEC_c28dd716ddc6;
}

pub struct Binding_ff08d57fe564;
pub const ID_ff08d57fe564: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "GetScale",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.GetScale(System.Numerics.Vector3*)~System.Numerics.Vector3*"
);
pub const ABI_ff08d57fe564: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa7, 0x08, 0x89, 0x69, 0x92, 0xd4, 0x86, 0xa5, 0x58, 0x23, 0x04, 0x80, 0x8e, 0x78, 0x3d, 0xef, 0xbd, 0x0c, 0x31,
  0x17, 0xfc, 0x18, 0x41, 0x72, 0x92, 0xc8, 0xbd, 0x11, 0x69, 0x9f, 0x0d, 0xce
]);
pub const SPEC_ff08d57fe564: BindingSpec = BindingSpec::new(
  ID_ff08d57fe564,
  BindingKind::Virtual,
  ABI_ff08d57fe564,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_ff08d57fe564 {
  const SPEC: BindingSpec = SPEC_ff08d57fe564;
}

pub struct Binding_218c50339ca1;
pub const ID_218c50339ca1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "GetScaleImpl",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.GetScaleImpl~System.Numerics.Vector3*"
);
pub const ABI_218c50339ca1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcd, 0xbe, 0x98, 0xc0, 0x91, 0xc5, 0xc1, 0xab, 0x45, 0x21, 0x89, 0xd5, 0xf9, 0xbf, 0xee, 0x9f, 0x4b, 0x9b, 0xfc,
  0x04, 0x13, 0x08, 0xe3, 0x30, 0xe1, 0xcc, 0xfc, 0xa3, 0x41, 0x1c, 0xd7, 0x66
]);
pub const SPEC_218c50339ca1: BindingSpec = BindingSpec::new(
  ID_218c50339ca1,
  BindingKind::Virtual,
  ABI_218c50339ca1,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_218c50339ca1 {
  const SPEC: BindingSpec = SPEC_218c50339ca1;
}

pub struct Binding_ede7d5302be2;
pub const ID_ede7d5302be2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "GetSizeOf",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.GetSizeOf~System.Int32"
);
pub const ABI_ede7d5302be2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x31, 0x25, 0x9b, 0x4e, 0x36, 0xc2, 0xea, 0xc9, 0x9f, 0xe9, 0x9f, 0x27, 0x15, 0xe9, 0x97, 0x48, 0x07, 0x97, 0x20,
  0xcf, 0xb2, 0x3b, 0xb8, 0xdd, 0x2f, 0xdb, 0xc3, 0x16, 0x3f, 0x8c, 0xf6, 0x69
]);
pub const SPEC_ede7d5302be2: BindingSpec = BindingSpec::new(
  ID_ede7d5302be2,
  BindingKind::Virtual,
  ABI_ede7d5302be2,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_ede7d5302be2 {
  const SPEC: BindingSpec = SPEC_ede7d5302be2;
}

pub struct Binding_362884784f0a;
pub const ID_362884784f0a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "GetSphereBounds",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.GetSphereBounds(FFXIVClientStructs.FFXIV.Common.Math.SphereBounds*)~FFXIVClientStructs.FFXIV.Common.Math.SphereBounds*"
);
pub const ABI_362884784f0a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x21, 0x0e, 0xe8, 0x48, 0x11, 0x97, 0x70, 0xc0, 0x20, 0xc5, 0xa2, 0x99, 0x60, 0xc6, 0x35, 0x6a, 0xa4, 0xca, 0xb6,
  0xf2, 0xbd, 0x51, 0xdf, 0xb0, 0xae, 0x97, 0x3c, 0x21, 0x59, 0x58, 0xb7, 0x30
]);
pub const SPEC_362884784f0a: BindingSpec = BindingSpec::new(
  ID_362884784f0a,
  BindingKind::Virtual,
  ABI_362884784f0a,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_362884784f0a {
  const SPEC: BindingSpec = SPEC_362884784f0a;
}

pub struct Binding_b65e8066cfeb;
pub const ID_b65e8066cfeb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "GetTransform",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.GetTransform(FFXIVClientStructs.FFXIV.Client.LayoutEngine.Transform*)~FFXIVClientStructs.FFXIV.Client.LayoutEngine.Transform*"
);
pub const ABI_b65e8066cfeb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x14, 0x68, 0xbe, 0xba, 0x2f, 0x2f, 0x4b, 0xf0, 0xda, 0x09, 0x9d, 0x11, 0x2e, 0xba, 0x72, 0x4b, 0x5a, 0xab, 0xcb,
  0x41, 0x16, 0x46, 0xae, 0x46, 0xc4, 0xaf, 0xfc, 0x01, 0x3d, 0x97, 0xff, 0x0c
]);
pub const SPEC_b65e8066cfeb: BindingSpec = BindingSpec::new(
  ID_b65e8066cfeb,
  BindingKind::Virtual,
  ABI_b65e8066cfeb,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_b65e8066cfeb {
  const SPEC: BindingSpec = SPEC_b65e8066cfeb;
}

pub struct Binding_e911d77beedc;
pub const ID_e911d77beedc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "GetTransformImpl",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.GetTransformImpl~FFXIVClientStructs.FFXIV.Client.LayoutEngine.Transform*"
);
pub const ABI_e911d77beedc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xde, 0xea, 0x8f, 0xbc, 0x97, 0xb7, 0xb1, 0xdc, 0xe0, 0x77, 0xc2, 0x0a, 0xfc, 0x52, 0x38, 0x95, 0xa0, 0x2e, 0x7c,
  0x39, 0x87, 0x87, 0x1e, 0xff, 0xd9, 0x9b, 0x33, 0x90, 0x84, 0xdb, 0x49, 0xaf
]);
pub const SPEC_e911d77beedc: BindingSpec = BindingSpec::new(
  ID_e911d77beedc,
  BindingKind::Virtual,
  ABI_e911d77beedc,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_e911d77beedc {
  const SPEC: BindingSpec = SPEC_e911d77beedc;
}

pub struct Binding_55c9088287e0;
pub const ID_55c9088287e0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "GetTranslation",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.GetTranslation(System.Numerics.Vector3*)~System.Numerics.Vector3*"
);
pub const ABI_55c9088287e0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x54, 0x70, 0xd6, 0x5b, 0x1a, 0xab, 0x18, 0xff, 0x8e, 0x97, 0x60, 0x2d, 0xda, 0xba, 0x35, 0x6a, 0x2b, 0xf2, 0x3c,
  0xa6, 0x6e, 0x2a, 0xa5, 0xed, 0x20, 0xe9, 0x3e, 0x21, 0xcb, 0xf0, 0x30, 0x10
]);
pub const SPEC_55c9088287e0: BindingSpec = BindingSpec::new(
  ID_55c9088287e0,
  BindingKind::Virtual,
  ABI_55c9088287e0,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_55c9088287e0 {
  const SPEC: BindingSpec = SPEC_55c9088287e0;
}

pub struct Binding_44e1dcb9a84d;
pub const ID_44e1dcb9a84d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "GetTranslationImpl",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.GetTranslationImpl~System.Numerics.Vector3*"
);
pub const ABI_44e1dcb9a84d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x84, 0xdc, 0x93, 0xb9, 0x14, 0xa8, 0xa3, 0x2b, 0xb1, 0xb3, 0x3e, 0x2d, 0xa9, 0xe3, 0xdc, 0x91, 0xfb, 0x3f, 0xa1,
  0xcb, 0x75, 0xb2, 0x7b, 0x69, 0xa3, 0x20, 0x1a, 0xef, 0xf9, 0xa6, 0xbc, 0xd1
]);
pub const SPEC_44e1dcb9a84d: BindingSpec = BindingSpec::new(
  ID_44e1dcb9a84d,
  BindingKind::Virtual,
  ABI_44e1dcb9a84d,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_44e1dcb9a84d {
  const SPEC: BindingSpec = SPEC_44e1dcb9a84d;
}

pub struct Binding_69da980e997f;
pub const ID_69da980e997f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "HavePrimary",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.HavePrimary~System.Boolean"
);
pub const ABI_69da980e997f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf6, 0x4b, 0x32, 0x10, 0x32, 0x6e, 0x57, 0x79, 0xa1, 0x97, 0xcc, 0xe5, 0x6f, 0x74, 0x21, 0xf4, 0xf3, 0x69, 0x56,
  0x80, 0x8b, 0xbb, 0x4c, 0x78, 0x14, 0x38, 0x8d, 0x3b, 0x2e, 0x2b, 0x92, 0x94
]);
pub const SPEC_69da980e997f: BindingSpec = BindingSpec::new(
  ID_69da980e997f,
  BindingKind::Virtual,
  ABI_69da980e997f,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_69da980e997f {
  const SPEC: BindingSpec = SPEC_69da980e997f;
}

pub struct Binding_f819c00ec7d9;
pub const ID_f819c00ec7d9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "HaveSecondary",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.HaveSecondary~System.Boolean"
);
pub const ABI_f819c00ec7d9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1d, 0x54, 0xaa, 0xf9, 0x36, 0x8b, 0xfa, 0xe4, 0x97, 0x31, 0x43, 0xa2, 0x14, 0x9d, 0xce, 0xac, 0x1b, 0x88, 0x06,
  0xcb, 0xea, 0x48, 0x24, 0x9c, 0x44, 0xfb, 0xf8, 0x5a, 0xa4, 0xda, 0x1e, 0x16
]);
pub const SPEC_f819c00ec7d9: BindingSpec = BindingSpec::new(
  ID_f819c00ec7d9,
  BindingKind::Virtual,
  ABI_f819c00ec7d9,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_f819c00ec7d9 {
  const SPEC: BindingSpec = SPEC_f819c00ec7d9;
}

pub struct Binding_34271ca9c2b4;
pub const ID_34271ca9c2b4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "Init",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.Init(System.Void*,System.Byte*)"
);
pub const ABI_34271ca9c2b4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4c, 0x07, 0x80, 0x2a, 0xb4, 0xa0, 0x6e, 0xf7, 0xb1, 0x92, 0x49, 0x65, 0x9f, 0x82, 0xa7, 0x67, 0xc4, 0x3d, 0x8e,
  0x6b, 0x34, 0xcf, 0x54, 0xa1, 0x28, 0xc0, 0x0a, 0xce, 0xb1, 0x46, 0xe4, 0x78
]);
pub const SPEC_34271ca9c2b4: BindingSpec = BindingSpec::new(
  ID_34271ca9c2b4,
  BindingKind::Virtual,
  ABI_34271ca9c2b4,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_34271ca9c2b4 {
  const SPEC: BindingSpec = SPEC_34271ca9c2b4;
}

pub struct Binding_78e0c63f1bf5;
pub const ID_78e0c63f1bf5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "IsColliderActive",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.IsColliderActive~System.Boolean"
);
pub const ABI_78e0c63f1bf5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb4, 0xa9, 0x4e, 0x6e, 0x97, 0x40, 0x5c, 0xd4, 0x8f, 0x59, 0x07, 0x52, 0x22, 0x69, 0x3a, 0x6b, 0xf0, 0xb5, 0x1d,
  0x48, 0xe8, 0x75, 0x6a, 0x7b, 0x04, 0xc6, 0xbd, 0xd2, 0xd6, 0x58, 0x0f, 0x81
]);
pub const SPEC_78e0c63f1bf5: BindingSpec = BindingSpec::new(
  ID_78e0c63f1bf5,
  BindingKind::Virtual,
  ABI_78e0c63f1bf5,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_78e0c63f1bf5 {
  const SPEC: BindingSpec = SPEC_78e0c63f1bf5;
}

pub struct Binding_1753eab82bd0;
pub const ID_1753eab82bd0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "IsColliderLoaded",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.IsColliderLoaded~System.Boolean"
);
pub const ABI_1753eab82bd0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb7, 0x16, 0xe9, 0x8b, 0xce, 0x6b, 0xab, 0xec, 0x40, 0x17, 0xe7, 0x62, 0x28, 0x88, 0xc7, 0x2b, 0xf5, 0xf5, 0x0e,
  0x09, 0x06, 0x21, 0x22, 0xa0, 0x52, 0x34, 0x3c, 0x76, 0x77, 0x6c, 0x9b, 0x7a
]);
pub const SPEC_1753eab82bd0: BindingSpec = BindingSpec::new(
  ID_1753eab82bd0,
  BindingKind::Virtual,
  ABI_1753eab82bd0,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_1753eab82bd0 {
  const SPEC: BindingSpec = SPEC_1753eab82bd0;
}

pub struct Binding_5b5c6eee5600;
pub const ID_5b5c6eee5600: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "IsPrimaryLoaded",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.IsPrimaryLoaded~System.Boolean"
);
pub const ABI_5b5c6eee5600: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb2, 0x5c, 0xa6, 0xee, 0x2c, 0x3a, 0xfb, 0xd8, 0xf4, 0x48, 0xf4, 0xee, 0x9b, 0x6a, 0x49, 0x4c, 0xa2, 0xb7, 0x56,
  0xde, 0xc3, 0x03, 0x70, 0x07, 0x4a, 0xf3, 0x0d, 0x96, 0x08, 0x5d, 0x30, 0xeb
]);
pub const SPEC_5b5c6eee5600: BindingSpec = BindingSpec::new(
  ID_5b5c6eee5600,
  BindingKind::Virtual,
  ABI_5b5c6eee5600,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_5b5c6eee5600 {
  const SPEC: BindingSpec = SPEC_5b5c6eee5600;
}

pub struct Binding_f7276877a664;
pub const ID_f7276877a664: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "IsPrimaryReady",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.IsPrimaryReady~System.Boolean"
);
pub const ABI_f7276877a664: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8e, 0x02, 0xb5, 0x4e, 0xfe, 0x39, 0x07, 0x64, 0x09, 0x8c, 0x7b, 0x86, 0xf4, 0x2d, 0xb1, 0xe7, 0x47, 0x3e, 0x70,
  0x1d, 0xd1, 0xf5, 0x81, 0xd6, 0xcf, 0xeb, 0x0d, 0xac, 0xd0, 0x6a, 0x8f, 0xdf
]);
pub const SPEC_f7276877a664: BindingSpec = BindingSpec::new(
  ID_f7276877a664,
  BindingKind::Direct,
  ABI_f7276877a664,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_f7276877a664 {
  const SPEC: BindingSpec = SPEC_f7276877a664;
}

pub struct Binding_d1fa499e9c11;
pub const ID_d1fa499e9c11: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "SetActive",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.SetActive(System.Boolean)"
);
pub const ABI_d1fa499e9c11: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa4, 0xc1, 0x25, 0x72, 0x98, 0x66, 0x24, 0xc7, 0x53, 0xec, 0xfe, 0x91, 0xbf, 0x90, 0xf1, 0xe4, 0x39, 0x43, 0x58,
  0xd2, 0xe3, 0x7b, 0x6f, 0xd7, 0xdf, 0x3a, 0xc3, 0x08, 0x82, 0xec, 0x44, 0x16
]);
pub const SPEC_d1fa499e9c11: BindingSpec = BindingSpec::new(
  ID_d1fa499e9c11,
  BindingKind::Virtual,
  ABI_d1fa499e9c11,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_d1fa499e9c11 {
  const SPEC: BindingSpec = SPEC_d1fa499e9c11;
}

pub struct Binding_6ceb4a398684;
pub const ID_6ceb4a398684: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "SetColliderActive",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.SetColliderActive(System.Boolean)"
);
pub const ABI_6ceb4a398684: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe0, 0x8d, 0x3d, 0x7a, 0x79, 0xc3, 0x32, 0x8e, 0xc9, 0x1d, 0x77, 0x1c, 0x28, 0xac, 0x5a, 0x69, 0x7f, 0x4c, 0x9e,
  0x96, 0xba, 0x25, 0x10, 0x41, 0x4a, 0xad, 0xd2, 0x9b, 0x93, 0xa8, 0x26, 0xb9
]);
pub const SPEC_6ceb4a398684: BindingSpec = BindingSpec::new(
  ID_6ceb4a398684,
  BindingKind::Virtual,
  ABI_6ceb4a398684,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_6ceb4a398684 {
  const SPEC: BindingSpec = SPEC_6ceb4a398684;
}

pub struct Binding_35311e7ac91b;
pub const ID_35311e7ac91b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "SetColor",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.SetColor(System.Numerics.Vector4*)"
);
pub const ABI_35311e7ac91b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x68, 0x11, 0x43, 0xdb, 0x67, 0x36, 0xee, 0x9f, 0x94, 0x3d, 0xfc, 0x57, 0xa2, 0x7c, 0xf8, 0xb1, 0xc2, 0x51, 0x6b,
  0xa2, 0x58, 0x8b, 0x64, 0xba, 0x78, 0x7e, 0x31, 0x98, 0x42, 0xab, 0x5a, 0x71
]);
pub const SPEC_35311e7ac91b: BindingSpec = BindingSpec::new(
  ID_35311e7ac91b,
  BindingKind::Virtual,
  ABI_35311e7ac91b,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_35311e7ac91b {
  const SPEC: BindingSpec = SPEC_35311e7ac91b;
}

pub struct Binding_b6686e6553f7;
pub const ID_b6686e6553f7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "SetGraphics",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.SetGraphics(FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Object*,FFXIVClientStructs.FFXIV.Client.LayoutEngine.Transform*)"
);
pub const ABI_b6686e6553f7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe6, 0xc2, 0x39, 0xb9, 0xb9, 0x6d, 0x58, 0xa6, 0x1b, 0x0b, 0x87, 0xf4, 0x08, 0xa3, 0x27, 0x69, 0xa9, 0x23, 0x4f,
  0x42, 0x71, 0x34, 0x1f, 0x4b, 0xda, 0xe5, 0x89, 0x61, 0xb6, 0x05, 0x16, 0xf0
]);
pub const SPEC_b6686e6553f7: BindingSpec = BindingSpec::new(
  ID_b6686e6553f7,
  BindingKind::Virtual,
  ABI_b6686e6553f7,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_b6686e6553f7 {
  const SPEC: BindingSpec = SPEC_b6686e6553f7;
}

pub struct Binding_f4e155b58875;
pub const ID_f4e155b58875: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "SetLayer",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.SetLayer(FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.LayerManager*)"
);
pub const ABI_f4e155b58875: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x00, 0x61, 0xc5, 0x65, 0x03, 0x08, 0xd6, 0x6d, 0x27, 0x2f, 0xdc, 0x2a, 0xd4, 0x87, 0x95, 0x03, 0xdb, 0x64, 0xff,
  0x36, 0xba, 0x06, 0xf3, 0x86, 0xca, 0x7a, 0x06, 0xa2, 0x5b, 0x81, 0xa3, 0x42
]);
pub const SPEC_f4e155b58875: BindingSpec = BindingSpec::new(
  ID_f4e155b58875,
  BindingKind::Virtual,
  ABI_f4e155b58875,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_f4e155b58875 {
  const SPEC: BindingSpec = SPEC_f4e155b58875;
}

pub struct Binding_506d78954ae1;
pub const ID_506d78954ae1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "SetProperties",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.SetProperties(FFXIVClientStructs.FFXIV.Client.LayoutEngine.FileLayerGroupInstance*)"
);
pub const ABI_506d78954ae1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3d, 0x7c, 0x61, 0x2d, 0x99, 0x11, 0x6c, 0xc5, 0xdb, 0x9d, 0x0a, 0x7c, 0x08, 0x80, 0x10, 0x0f, 0x5f, 0x5d, 0xc9,
  0xe6, 0x0d, 0x4f, 0xa2, 0x23, 0x46, 0x79, 0x41, 0xbc, 0xb5, 0x7a, 0x51, 0x6f
]);
pub const SPEC_506d78954ae1: BindingSpec = BindingSpec::new(
  ID_506d78954ae1,
  BindingKind::Virtual,
  ABI_506d78954ae1,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_506d78954ae1 {
  const SPEC: BindingSpec = SPEC_506d78954ae1;
}

pub struct Binding_6e92f4c68b2c;
pub const ID_6e92f4c68b2c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "SetRotationImpl",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.SetRotationImpl(System.Numerics.Quaternion*)"
);
pub const ABI_6e92f4c68b2c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcc, 0x20, 0xae, 0x23, 0x87, 0xae, 0x05, 0x4f, 0x65, 0x03, 0xdf, 0xb7, 0xd7, 0x39, 0x14, 0x5c, 0x67, 0x95, 0x4e,
  0xf5, 0x6b, 0xac, 0x0d, 0x6a, 0xcb, 0x98, 0x8f, 0x37, 0x61, 0xb2, 0x1b, 0x64
]);
pub const SPEC_6e92f4c68b2c: BindingSpec = BindingSpec::new(
  ID_6e92f4c68b2c,
  BindingKind::Virtual,
  ABI_6e92f4c68b2c,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_6e92f4c68b2c {
  const SPEC: BindingSpec = SPEC_6e92f4c68b2c;
}

pub struct Binding_3cd0b09de67c;
pub const ID_3cd0b09de67c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "SetScaleImpl",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.SetScaleImpl(System.Numerics.Vector3*)"
);
pub const ABI_3cd0b09de67c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfb, 0xe8, 0x3e, 0x04, 0xde, 0x74, 0xbc, 0x84, 0x70, 0xa9, 0xb8, 0x6b, 0x0e, 0x02, 0x9f, 0x10, 0x72, 0xbf, 0xe9,
  0x55, 0xc3, 0x94, 0x90, 0xc3, 0x5b, 0xe9, 0xb4, 0x3d, 0x80, 0xb9, 0x8e, 0xda
]);
pub const SPEC_3cd0b09de67c: BindingSpec = BindingSpec::new(
  ID_3cd0b09de67c,
  BindingKind::Virtual,
  ABI_3cd0b09de67c,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_3cd0b09de67c {
  const SPEC: BindingSpec = SPEC_3cd0b09de67c;
}

pub struct Binding_36a62dddaf72;
pub const ID_36a62dddaf72: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "SetTransform",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.SetTransform(FFXIVClientStructs.FFXIV.Client.LayoutEngine.Transform*)"
);
pub const ABI_36a62dddaf72: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xea, 0xaa, 0xaf, 0x3a, 0x4f, 0xfa, 0xcc, 0xe1, 0x97, 0xf1, 0xf3, 0xc0, 0xac, 0xee, 0xe9, 0x40, 0x63, 0x27, 0x83,
  0x8d, 0x6d, 0x05, 0x67, 0x85, 0xbc, 0x9c, 0x9d, 0xf3, 0xf2, 0x0a, 0x3b, 0x5b
]);
pub const SPEC_36a62dddaf72: BindingSpec = BindingSpec::new(
  ID_36a62dddaf72,
  BindingKind::Virtual,
  ABI_36a62dddaf72,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_36a62dddaf72 {
  const SPEC: BindingSpec = SPEC_36a62dddaf72;
}

pub struct Binding_c924c93a52de;
pub const ID_c924c93a52de: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "SetTransformImpl",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.SetTransformImpl(FFXIVClientStructs.FFXIV.Client.LayoutEngine.Transform*)"
);
pub const ABI_c924c93a52de: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0d, 0x9a, 0x07, 0x32, 0xe2, 0xc7, 0x69, 0xb0, 0xeb, 0xc0, 0xc0, 0x65, 0x1d, 0x76, 0x27, 0x24, 0x89, 0x3f, 0x03,
  0xd4, 0x8e, 0xdb, 0x39, 0xb7, 0xff, 0x10, 0x46, 0x4c, 0x97, 0xd8, 0x6f, 0xfc
]);
pub const SPEC_c924c93a52de: BindingSpec = BindingSpec::new(
  ID_c924c93a52de,
  BindingKind::Virtual,
  ABI_c924c93a52de,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_c924c93a52de {
  const SPEC: BindingSpec = SPEC_c924c93a52de;
}

pub struct Binding_25e9fcc03bc2;
pub const ID_25e9fcc03bc2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "SetTranslationImpl",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.SetTranslationImpl(System.Numerics.Vector3*)"
);
pub const ABI_25e9fcc03bc2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x78, 0xb9, 0xf7, 0xdf, 0xc6, 0xcb, 0x6f, 0x14, 0x1b, 0x5e, 0x7d, 0x10, 0x6b, 0xed, 0xee, 0x1b, 0x50, 0x85, 0x6e,
  0x31, 0x91, 0x85, 0xd1, 0x18, 0xe9, 0x9e, 0xcf, 0xda, 0x23, 0x51, 0xc7, 0xab
]);
pub const SPEC_25e9fcc03bc2: BindingSpec = BindingSpec::new(
  ID_25e9fcc03bc2,
  BindingKind::Virtual,
  ABI_25e9fcc03bc2,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_25e9fcc03bc2 {
  const SPEC: BindingSpec = SPEC_25e9fcc03bc2;
}

pub struct Binding_771b664a6db1;
pub const ID_771b664a6db1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "UpdateCollider",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.UpdateCollider"
);
pub const ABI_771b664a6db1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x10, 0x1c, 0xf4, 0x7f, 0x1a, 0x43, 0x34, 0xa6, 0xed, 0x77, 0x37, 0x09, 0x62, 0x40, 0x26, 0x71, 0x21, 0x9f, 0x57,
  0xb5, 0x29, 0xea, 0xba, 0x9c, 0x2d, 0xb4, 0x54, 0x09, 0x63, 0x77, 0xfe, 0x76
]);
pub const SPEC_771b664a6db1: BindingSpec = BindingSpec::new(
  ID_771b664a6db1,
  BindingKind::Virtual,
  ABI_771b664a6db1,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_771b664a6db1 {
  const SPEC: BindingSpec = SPEC_771b664a6db1;
}

pub struct Binding_5ced91b29663;
pub const ID_5ced91b29663: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "ILayoutInstance",
  "WantToBeActive",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance.WantToBeActive~System.Boolean"
);
pub const ABI_5ced91b29663: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd8, 0xb3, 0xe6, 0x10, 0x50, 0x34, 0x82, 0xdd, 0x57, 0xa2, 0x48, 0xed, 0x9d, 0xf1, 0x2a, 0x64, 0x33, 0x34, 0xa3,
  0xc3, 0x35, 0xad, 0xbe, 0xc6, 0xf3, 0x3e, 0x7e, 0x24, 0xb6, 0x81, 0xfd, 0x30
]);
pub const SPEC_5ced91b29663: BindingSpec = BindingSpec::new(
  ID_5ced91b29663,
  BindingKind::Virtual,
  ABI_5ced91b29663,
  super::layouts_009::Layout_26e997309844
);
impl Binding for Binding_5ced91b29663 {
  const SPEC: BindingSpec = SPEC_5ced91b29663;
}

pub struct Binding_df787c7147b5;
pub const ID_df787c7147b5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "IManagerBase",
  "Deinitialize",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.IManagerBase.Deinitialize"
);
pub const ABI_df787c7147b5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x45, 0xd4, 0xbc, 0x50, 0x30, 0x18, 0x16, 0x18, 0x16, 0x8d, 0x36, 0x6f, 0x3a, 0xbb, 0x23, 0x19, 0xac, 0x18, 0x98,
  0x0e, 0x98, 0xaf, 0x05, 0xfd, 0x5b, 0x29, 0xff, 0xf5, 0xe1, 0x66, 0x70, 0xe4
]);
pub const SPEC_df787c7147b5: BindingSpec = BindingSpec::new(
  ID_df787c7147b5,
  BindingKind::Virtual,
  ABI_df787c7147b5,
  super::layouts_009::Layout_af67014cf576
);
impl Binding for Binding_df787c7147b5 {
  const SPEC: BindingSpec = SPEC_df787c7147b5;
}

pub struct Binding_54c39ae9858a;
pub const ID_54c39ae9858a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "IManagerBase",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.IManagerBase.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.LayoutEngine.IManagerBase*"
);
pub const ABI_54c39ae9858a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2c, 0xd2, 0x6c, 0x92, 0xc5, 0x64, 0x22, 0x52, 0xce, 0xb9, 0xae, 0x99, 0x69, 0x12, 0x12, 0x2c, 0x5b, 0x2f, 0x98,
  0x29, 0x09, 0x9a, 0x63, 0x7e, 0x5e, 0x3f, 0x53, 0x68, 0xfa, 0x7b, 0x9c, 0x0c
]);
pub const SPEC_54c39ae9858a: BindingSpec = BindingSpec::new(
  ID_54c39ae9858a,
  BindingKind::Virtual,
  ABI_54c39ae9858a,
  super::layouts_009::Layout_af67014cf576
);
impl Binding for Binding_54c39ae9858a {
  const SPEC: BindingSpec = SPEC_54c39ae9858a;
}

pub struct Binding_e1ac12aa36c2;
pub const ID_e1ac12aa36c2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "IManagerBase",
  "Initialize",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.IManagerBase.Initialize"
);
pub const ABI_e1ac12aa36c2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9a, 0x46, 0x72, 0x14, 0x84, 0x85, 0x98, 0xe1, 0xae, 0x45, 0xc4, 0xc2, 0x30, 0xe4, 0x8b, 0x38, 0x8c, 0x8c, 0x98,
  0x30, 0x1d, 0x64, 0x8e, 0x50, 0x67, 0x5f, 0x80, 0x7a, 0x02, 0xbd, 0x03, 0xd1
]);
pub const SPEC_e1ac12aa36c2: BindingSpec = BindingSpec::new(
  ID_e1ac12aa36c2,
  BindingKind::Virtual,
  ABI_e1ac12aa36c2,
  super::layouts_009::Layout_af67014cf576
);
impl Binding for Binding_e1ac12aa36c2 {
  const SPEC: BindingSpec = SPEC_e1ac12aa36c2;
}
