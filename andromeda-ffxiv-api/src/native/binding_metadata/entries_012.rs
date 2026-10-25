#![allow(non_upper_case_globals)]

use crate::native::support::{
  BindingEntry, BindingRoute, DirectRoute, RelativeFollow, Signature, StaticIndirection, StaticRoute, TargetDomain,
  VirtualRoute
};

pub static ENTRY_ae7883992d46: BindingEntry = BindingEntry::new(
  super::specs_024::ID_ae7883992d46,
  super::specs_024::ABI_ae7883992d46,
  super::layouts_010::Layout_691e9d7e432a,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x8b, 0x1d, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xc6],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 184u64
  })
);

pub static ENTRY_205f99038d64: BindingEntry = BindingEntry::new(
  super::specs_024::ID_205f99038d64,
  super::specs_024::ABI_205f99038d64,
  super::layouts_010::Layout_6a752c116277,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x83, 0xec, 0x00, 0x48, 0x8b, 0xd9, 0x48, 0x8b, 0x49, 0x00, 0xff, 0x15, 0x00, 0x00, 0x00,
        0x00, 0x85, 0xc0
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00,
        0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bd0e9e395e1f: BindingEntry = BindingEntry::new(
  super::specs_024::ID_bd0e9e395e1f,
  super::specs_024::ABI_bd0e9e395e1f,
  super::layouts_010::Layout_6a752c116277,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xf6, 0x45, 0x32, 0xf6],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9650ac528166: BindingEntry = BindingEntry::new(
  super::specs_024::ID_9650ac528166,
  super::specs_024::ABI_9650ac528166,
  super::layouts_010::Layout_6a752c116277,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_49471a46b39c: BindingEntry = BindingEntry::new(
  super::specs_024::ID_49471a46b39c,
  super::specs_024::ABI_49471a46b39c,
  super::layouts_010::Layout_6a752c116277,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x2b, 0xc6],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bfb33cc92ec9: BindingEntry = BindingEntry::new(
  super::specs_024::ID_bfb33cc92ec9,
  super::specs_024::ABI_bfb33cc92ec9,
  super::layouts_010::Layout_6a752c116277,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x89, 0x1f, 0x33, 0xc0],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0fa39cf6a21d: BindingEntry = BindingEntry::new(
  super::specs_024::ID_0fa39cf6a21d,
  super::specs_024::ABI_0fa39cf6a21d,
  super::layouts_010::Layout_6a752c116277,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x44, 0x24, 0x00, 0x48, 0x03, 0xe8
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_46135c3fff18: BindingEntry = BindingEntry::new(
  super::specs_024::ID_46135c3fff18,
  super::specs_024::ABI_46135c3fff18,
  super::layouts_010::Layout_6a752c116277,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x3a, 0xc7, 0x75, 0x0e],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d6851ba61d2a: BindingEntry = BindingEntry::new(
  super::specs_024::ID_d6851ba61d2a,
  super::specs_024::ABI_d6851ba61d2a,
  super::layouts_010::Layout_82121e5551b6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x40, 0x56, 0x41, 0x56, 0x48, 0x83, 0xec, 0x00, 0x0f, 0xbe, 0x02],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_69a944100489: BindingEntry = BindingEntry::new(
  super::specs_024::ID_69a944100489,
  super::specs_024::ABI_69a944100489,
  super::layouts_010::Layout_82121e5551b6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x44, 0x88, 0x4c, 0x24, 0x00, 0x44, 0x89, 0x44, 0x24, 0x00, 0x53, 0x56],
      &[0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e264fa5c3178: BindingEntry = BindingEntry::new(
  super::specs_024::ID_e264fa5c3178,
  super::specs_024::ABI_e264fa5c3178,
  super::layouts_010::Layout_e63c1db44e69,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x8f, 0x00, 0x00, 0x00, 0x00, 0x41, 0xb1, 0x01, 0xba, 0x00, 0x00,
        0x00, 0x00, 0x41, 0xb8
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00,
        0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a8d674cdd0c3: BindingEntry = BindingEntry::new(
  super::specs_024::ID_a8d674cdd0c3,
  super::specs_024::ABI_a8d674cdd0c3,
  super::layouts_010::Layout_e63c1db44e69,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x8f, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48,
        0x8b, 0x8f, 0x00, 0x00, 0x00, 0x00, 0x41, 0xb0
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_632e5958eee8: BindingEntry = BindingEntry::new(
  super::specs_024::ID_632e5958eee8,
  super::specs_024::ABI_632e5958eee8,
  super::layouts_010::Layout_e63c1db44e69,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x9f, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xcb, 0xe8, 0x00, 0x00,
        0x00, 0x00, 0x8b, 0xd0
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00,
        0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a563b12da6e6: BindingEntry = BindingEntry::new(
  super::specs_024::ID_a563b12da6e6,
  super::specs_024::ABI_a563b12da6e6,
  super::layouts_010::Layout_e63c1db44e69,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe9, 0x00, 0x00, 0x00, 0x00, 0x85, 0xd2, 0x75, 0x00, 0x48, 0x8b, 0xcb],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3d48f4111f38: BindingEntry = BindingEntry::new(
  super::specs_024::ID_3d48f4111f38,
  super::specs_024::ABI_3d48f4111f38,
  super::layouts_010::Layout_e63c1db44e69,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x44, 0x8b, 0x91, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8d, 0x89],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5a2edf4bc69f: BindingEntry = BindingEntry::new(
  super::specs_024::ID_5a2edf4bc69f,
  super::specs_024::ABI_5a2edf4bc69f,
  super::layouts_010::Layout_5db7ed03632c,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x89, 0x15, 0x00, 0x00, 0x00, 0x00, 0x48, 0xf7, 0xe1],
      &[0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[2u16] }),
    indirection: StaticIndirection::Address,
    length: 104u64
  })
);

pub static ENTRY_28ed21252f58: BindingEntry = BindingEntry::new(
  super::specs_024::ID_28ed21252f58,
  super::specs_024::ABI_28ed21252f58,
  super::layouts_010::Layout_93810d7e69e9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b5c623340d7b: BindingEntry = BindingEntry::new(
  super::specs_024::ID_b5c623340d7b,
  super::specs_024::ABI_b5c623340d7b,
  super::layouts_010::Layout_93810d7e69e9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_53760e04a5ce: BindingEntry = BindingEntry::new(
  super::specs_024::ID_53760e04a5ce,
  super::specs_024::ABI_53760e04a5ce,
  super::layouts_010::Layout_93810d7e69e9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d7a69947e139: BindingEntry = BindingEntry::new(
  super::specs_024::ID_d7a69947e139,
  super::specs_024::ABI_d7a69947e139,
  super::layouts_010::Layout_93810d7e69e9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6442f36829cf: BindingEntry = BindingEntry::new(
  super::specs_024::ID_6442f36829cf,
  super::specs_024::ABI_6442f36829cf,
  super::layouts_010::Layout_598d02d22787,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xff, 0x15, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x05, 0x00, 0x00, 0x00,
        0x00, 0x4c, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x0b, 0x0f, 0x57, 0xc9
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00,
        0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[15u16] }),
    indirection: StaticIndirection::Address,
    length: 19504u64
  })
);

pub static ENTRY_666452b7abc9: BindingEntry = BindingEntry::new(
  super::specs_024::ID_666452b7abc9,
  super::specs_024::ABI_666452b7abc9,
  super::layouts_010::Layout_a72814a50c0f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_65f520cffb49: BindingEntry = BindingEntry::new(
  super::specs_024::ID_65f520cffb49,
  super::specs_024::ABI_65f520cffb49,
  super::layouts_010::Layout_b3ccc7cf79ec,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x4c, 0x24, 0x00, 0xba, 0x00, 0x00, 0x00, 0x00, 0xff, 0x15
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_11fe65a6ca10: BindingEntry = BindingEntry::new(
  super::specs_024::ID_11fe65a6ca10,
  super::specs_024::ABI_11fe65a6ca10,
  super::layouts_010::Layout_91766a8f5039,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a9f3394074a1: BindingEntry = BindingEntry::new(
  super::specs_024::ID_a9f3394074a1,
  super::specs_024::ABI_a9f3394074a1,
  super::layouts_010::Layout_91766a8f5039,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bbee8529342e: BindingEntry = BindingEntry::new(
  super::specs_024::ID_bbee8529342e,
  super::specs_024::ABI_bbee8529342e,
  super::layouts_010::Layout_91766a8f5039,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_90db73b32b0f: BindingEntry = BindingEntry::new(
  super::specs_024::ID_90db73b32b0f,
  super::specs_024::ABI_90db73b32b0f,
  super::layouts_010::Layout_91766a8f5039,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_cbb0da1a8408: BindingEntry = BindingEntry::new(
  super::specs_024::ID_cbb0da1a8408,
  super::specs_024::ABI_cbb0da1a8408,
  super::layouts_010::Layout_f23d6d4139d2,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x75, 0x36, 0x48, 0x8b, 0x15, 0x00, 0x00, 0x00, 0x00],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[5u16] }),
    indirection: StaticIndirection::Pointer,
    length: 888u64
  })
);

pub static ENTRY_66cbb1411a64: BindingEntry = BindingEntry::new(
  super::specs_024::ID_66cbb1411a64,
  super::specs_024::ABI_66cbb1411a64,
  super::layouts_010::Layout_2bc819aca82b,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xc9, 0x74, 0x23, 0x48, 0x8b, 0x49, 0x08
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 56u64
  })
);

pub static ENTRY_d171493adbe0: BindingEntry = BindingEntry::new(
  super::specs_024::ID_d171493adbe0,
  super::specs_024::ABI_d171493adbe0,
  super::layouts_010::Layout_89c0e6045867,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x55, 0x56, 0x57, 0x41, 0x56, 0x41, 0x57, 0x48, 0x8d, 0x6c, 0x24, 0x00, 0x48,
        0x81, 0xec, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x48, 0x33, 0xc4, 0x48, 0x89,
        0x45, 0x00, 0x4d, 0x8b, 0xf9
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff,
        0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_08b81eaf5d0e: BindingEntry = BindingEntry::new(
  super::specs_024::ID_08b81eaf5d0e,
  super::specs_024::ABI_08b81eaf5d0e,
  super::layouts_011::Layout_8a7ecbf67883,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_73564559ef91: BindingEntry = BindingEntry::new(
  super::specs_024::ID_73564559ef91,
  super::specs_024::ABI_73564559ef91,
  super::layouts_011::Layout_8a7ecbf67883,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b60bbc2b0171: BindingEntry = BindingEntry::new(
  super::specs_024::ID_b60bbc2b0171,
  super::specs_024::ABI_b60bbc2b0171,
  super::layouts_011::Layout_8a7ecbf67883,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e56c1d4d5d4c: BindingEntry = BindingEntry::new(
  super::specs_024::ID_e56c1d4d5d4c,
  super::specs_024::ABI_e56c1d4d5d4c,
  super::layouts_011::Layout_8a7ecbf67883,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 7u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1bac2a4a7e7f: BindingEntry = BindingEntry::new(
  super::specs_024::ID_1bac2a4a7e7f,
  super::specs_024::ABI_1bac2a4a7e7f,
  super::layouts_011::Layout_8a7ecbf67883,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_145f62754c80: BindingEntry = BindingEntry::new(
  super::specs_024::ID_145f62754c80,
  super::specs_024::ABI_145f62754c80,
  super::layouts_011::Layout_8a7ecbf67883,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 5u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b47617344538: BindingEntry = BindingEntry::new(
  super::specs_024::ID_b47617344538,
  super::specs_024::ABI_b47617344538,
  super::layouts_011::Layout_8a7ecbf67883,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_047581e92825: BindingEntry = BindingEntry::new(
  super::specs_024::ID_047581e92825,
  super::specs_024::ABI_047581e92825,
  super::layouts_011::Layout_69ec6cc1a3be,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x00, 0x49, 0x8b, 0xd8,
        0xc6, 0x05
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_fcfe49a33ba5: BindingEntry = BindingEntry::new(
  super::specs_024::ID_fcfe49a33ba5,
  super::specs_024::ABI_fcfe49a33ba5,
  super::layouts_011::Layout_69ec6cc1a3be,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x89, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x89, 0x15, 0x00, 0x00, 0x00, 0x00, 0xc6, 0x05, 0x00, 0x00, 0x00, 0x00,
        0x01, 0xc3
      ],
      &[
        0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c09d247f9106: BindingEntry = BindingEntry::new(
  super::specs_024::ID_c09d247f9106,
  super::specs_024::ABI_c09d247f9106,
  super::layouts_011::Layout_9ff56e322c0a,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e2c6566c5e28: BindingEntry = BindingEntry::new(
  super::specs_024::ID_e2c6566c5e28,
  super::specs_024::ABI_e2c6566c5e28,
  super::layouts_011::Layout_9ff56e322c0a,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_aeea3ad76ba6: BindingEntry = BindingEntry::new(
  super::specs_024::ID_aeea3ad76ba6,
  super::specs_024::ABI_aeea3ad76ba6,
  super::layouts_011::Layout_9ff56e322c0a,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_106a7db8615f: BindingEntry = BindingEntry::new(
  super::specs_024::ID_106a7db8615f,
  super::specs_024::ABI_106a7db8615f,
  super::layouts_011::Layout_9ff56e322c0a,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f7c874eec46a: BindingEntry = BindingEntry::new(
  super::specs_024::ID_f7c874eec46a,
  super::specs_024::ABI_f7c874eec46a,
  super::layouts_011::Layout_9ff56e322c0a,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 5u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1ad7ea27f02f: BindingEntry = BindingEntry::new(
  super::specs_024::ID_1ad7ea27f02f,
  super::specs_024::ABI_1ad7ea27f02f,
  super::layouts_011::Layout_9ff56e322c0a,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 6u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_57bdfc08e027: BindingEntry = BindingEntry::new(
  super::specs_024::ID_57bdfc08e027,
  super::specs_024::ABI_57bdfc08e027,
  super::layouts_011::Layout_9ff56e322c0a,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a968adc729e1: BindingEntry = BindingEntry::new(
  super::specs_024::ID_a968adc729e1,
  super::specs_024::ABI_a968adc729e1,
  super::layouts_011::Layout_90c72c3fffcd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 8u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_60924713e18c: BindingEntry = BindingEntry::new(
  super::specs_024::ID_60924713e18c,
  super::specs_024::ABI_60924713e18c,
  super::layouts_011::Layout_90c72c3fffcd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 9u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_80710d2432e9: BindingEntry = BindingEntry::new(
  super::specs_024::ID_80710d2432e9,
  super::specs_024::ABI_80710d2432e9,
  super::layouts_011::Layout_90c72c3fffcd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 12u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_81457e5f140b: BindingEntry = BindingEntry::new(
  super::specs_024::ID_81457e5f140b,
  super::specs_024::ABI_81457e5f140b,
  super::layouts_011::Layout_90c72c3fffcd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_893b4d44e76c: BindingEntry = BindingEntry::new(
  super::specs_025::ID_893b4d44e76c,
  super::specs_025::ABI_893b4d44e76c,
  super::layouts_011::Layout_90c72c3fffcd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_72dbc5015c08: BindingEntry = BindingEntry::new(
  super::specs_025::ID_72dbc5015c08,
  super::specs_025::ABI_72dbc5015c08,
  super::layouts_011::Layout_90c72c3fffcd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 7u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_497be0758486: BindingEntry = BindingEntry::new(
  super::specs_025::ID_497be0758486,
  super::specs_025::ABI_497be0758486,
  super::layouts_011::Layout_90c72c3fffcd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 5u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ef5547dee4b9: BindingEntry = BindingEntry::new(
  super::specs_025::ID_ef5547dee4b9,
  super::specs_025::ABI_ef5547dee4b9,
  super::layouts_011::Layout_90c72c3fffcd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1f99adc9577d: BindingEntry = BindingEntry::new(
  super::specs_025::ID_1f99adc9577d,
  super::specs_025::ABI_1f99adc9577d,
  super::layouts_011::Layout_90c72c3fffcd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 15u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_af6b8c2a4f16: BindingEntry = BindingEntry::new(
  super::specs_025::ID_af6b8c2a4f16,
  super::specs_025::ABI_af6b8c2a4f16,
  super::layouts_011::Layout_90c72c3fffcd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_39fe0ac76daa: BindingEntry = BindingEntry::new(
  super::specs_025::ID_39fe0ac76daa,
  super::specs_025::ABI_39fe0ac76daa,
  super::layouts_011::Layout_90c72c3fffcd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 25u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3504156251d1: BindingEntry = BindingEntry::new(
  super::specs_025::ID_3504156251d1,
  super::specs_025::ABI_3504156251d1,
  super::layouts_011::Layout_90c72c3fffcd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 26u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_861aa7d9419b: BindingEntry = BindingEntry::new(
  super::specs_025::ID_861aa7d9419b,
  super::specs_025::ABI_861aa7d9419b,
  super::layouts_011::Layout_90c72c3fffcd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 10u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9a1e3529cfb5: BindingEntry = BindingEntry::new(
  super::specs_025::ID_9a1e3529cfb5,
  super::specs_025::ABI_9a1e3529cfb5,
  super::layouts_011::Layout_90c72c3fffcd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_86c1f844864a: BindingEntry = BindingEntry::new(
  super::specs_025::ID_86c1f844864a,
  super::specs_025::ABI_86c1f844864a,
  super::layouts_011::Layout_90c72c3fffcd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 11u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b783cdc166b3: BindingEntry = BindingEntry::new(
  super::specs_025::ID_b783cdc166b3,
  super::specs_025::ABI_b783cdc166b3,
  super::layouts_011::Layout_90c72c3fffcd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 6u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8022079d38c1: BindingEntry = BindingEntry::new(
  super::specs_025::ID_8022079d38c1,
  super::specs_025::ABI_8022079d38c1,
  super::layouts_011::Layout_90c72c3fffcd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 14u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ca1a12a559e6: BindingEntry = BindingEntry::new(
  super::specs_025::ID_ca1a12a559e6,
  super::specs_025::ABI_ca1a12a559e6,
  super::layouts_011::Layout_90c72c3fffcd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 13u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ea2f719ab130: BindingEntry = BindingEntry::new(
  super::specs_025::ID_ea2f719ab130,
  super::specs_025::ABI_ea2f719ab130,
  super::layouts_011::Layout_90c72c3fffcd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0e74841ae27c: BindingEntry = BindingEntry::new(
  super::specs_025::ID_0e74841ae27c,
  super::specs_025::ABI_0e74841ae27c,
  super::layouts_011::Layout_09b89d7bf0e3,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 6u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ab7e6efdd70f: BindingEntry = BindingEntry::new(
  super::specs_025::ID_ab7e6efdd70f,
  super::specs_025::ABI_ab7e6efdd70f,
  super::layouts_011::Layout_09b89d7bf0e3,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d211903afab8: BindingEntry = BindingEntry::new(
  super::specs_025::ID_d211903afab8,
  super::specs_025::ABI_d211903afab8,
  super::layouts_011::Layout_09b89d7bf0e3,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_735ac2723f53: BindingEntry = BindingEntry::new(
  super::specs_025::ID_735ac2723f53,
  super::specs_025::ABI_735ac2723f53,
  super::layouts_011::Layout_09b89d7bf0e3,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_685cf16a65ae: BindingEntry = BindingEntry::new(
  super::specs_025::ID_685cf16a65ae,
  super::specs_025::ABI_685cf16a65ae,
  super::layouts_011::Layout_09b89d7bf0e3,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ed47399a2268: BindingEntry = BindingEntry::new(
  super::specs_025::ID_ed47399a2268,
  super::specs_025::ABI_ed47399a2268,
  super::layouts_011::Layout_09b89d7bf0e3,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_78fa63572198: BindingEntry = BindingEntry::new(
  super::specs_025::ID_78fa63572198,
  super::specs_025::ABI_78fa63572198,
  super::layouts_011::Layout_09b89d7bf0e3,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 7u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_885d4cff63bd: BindingEntry = BindingEntry::new(
  super::specs_025::ID_885d4cff63bd,
  super::specs_025::ABI_885d4cff63bd,
  super::layouts_011::Layout_09b89d7bf0e3,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 5u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7297a43f3e48: BindingEntry = BindingEntry::new(
  super::specs_025::ID_7297a43f3e48,
  super::specs_025::ABI_7297a43f3e48,
  super::layouts_011::Layout_134f750880de,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_caee2ac16b9c: BindingEntry = BindingEntry::new(
  super::specs_025::ID_caee2ac16b9c,
  super::specs_025::ABI_caee2ac16b9c,
  super::layouts_011::Layout_134f750880de,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2af2d2ec78ff: BindingEntry = BindingEntry::new(
  super::specs_025::ID_2af2d2ec78ff,
  super::specs_025::ABI_2af2d2ec78ff,
  super::layouts_011::Layout_134f750880de,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a366c3f13b29: BindingEntry = BindingEntry::new(
  super::specs_025::ID_a366c3f13b29,
  super::specs_025::ABI_a366c3f13b29,
  super::layouts_011::Layout_75a14dba0854,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2895880c35a2: BindingEntry = BindingEntry::new(
  super::specs_025::ID_2895880c35a2,
  super::specs_025::ABI_2895880c35a2,
  super::layouts_011::Layout_75a14dba0854,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 5u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_38491c00e540: BindingEntry = BindingEntry::new(
  super::specs_025::ID_38491c00e540,
  super::specs_025::ABI_38491c00e540,
  super::layouts_011::Layout_75a14dba0854,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 6u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_952dab9eeb29: BindingEntry = BindingEntry::new(
  super::specs_025::ID_952dab9eeb29,
  super::specs_025::ABI_952dab9eeb29,
  super::layouts_011::Layout_75a14dba0854,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f643ed3d863f: BindingEntry = BindingEntry::new(
  super::specs_025::ID_f643ed3d863f,
  super::specs_025::ABI_f643ed3d863f,
  super::layouts_011::Layout_75a14dba0854,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 7u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ff9ad04a351b: BindingEntry = BindingEntry::new(
  super::specs_025::ID_ff9ad04a351b,
  super::specs_025::ABI_ff9ad04a351b,
  super::layouts_011::Layout_46133772b417,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 7u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_89d22f02ac14: BindingEntry = BindingEntry::new(
  super::specs_025::ID_89d22f02ac14,
  super::specs_025::ABI_89d22f02ac14,
  super::layouts_011::Layout_46133772b417,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 5u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_99f97fb6db74: BindingEntry = BindingEntry::new(
  super::specs_025::ID_99f97fb6db74,
  super::specs_025::ABI_99f97fb6db74,
  super::layouts_011::Layout_46133772b417,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 6u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ef75aef6ff9f: BindingEntry = BindingEntry::new(
  super::specs_025::ID_ef75aef6ff9f,
  super::specs_025::ABI_ef75aef6ff9f,
  super::layouts_011::Layout_46133772b417,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x49, 0x3b, 0xc6
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9e002d02551f: BindingEntry = BindingEntry::new(
  super::specs_025::ID_9e002d02551f,
  super::specs_025::ABI_9e002d02551f,
  super::layouts_011::Layout_46133772b417,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1d6e58579724: BindingEntry = BindingEntry::new(
  super::specs_025::ID_1d6e58579724,
  super::specs_025::ABI_1d6e58579724,
  super::layouts_011::Layout_46133772b417,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xff, 0x4b, 0x78],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_db8fa736491a: BindingEntry = BindingEntry::new(
  super::specs_025::ID_db8fa736491a,
  super::specs_025::ABI_db8fa736491a,
  super::layouts_011::Layout_46133772b417,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x89, 0x44, 0x24, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x89, 0x44,
        0x24, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x89, 0x44, 0x24, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48,
        0x89, 0x44, 0x24, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x89, 0x44, 0x24, 0x00, 0xe8, 0x00, 0x00, 0x00,
        0x00, 0x48, 0x89, 0x44, 0x24, 0x00, 0x48, 0x8d, 0xb3, 0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff,
        0xff, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0x00, 0x00,
        0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_52727d9a57d0: BindingEntry = BindingEntry::new(
  super::specs_025::ID_52727d9a57d0,
  super::specs_025::ABI_52727d9a57d0,
  super::layouts_011::Layout_46133772b417,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xc8, 0x41, 0x8d, 0x55],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_27a94206925c: BindingEntry = BindingEntry::new(
  super::specs_025::ID_27a94206925c,
  super::specs_025::ABI_27a94206925c,
  super::layouts_011::Layout_46133772b417,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x89, 0x44, 0x24, 0x00, 0x48, 0x8d, 0xb3
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8bf38f8b9eea: BindingEntry = BindingEntry::new(
  super::specs_025::ID_8bf38f8b9eea,
  super::specs_025::ABI_8bf38f8b9eea,
  super::layouts_011::Layout_46133772b417,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 9u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a7521fec2afa: BindingEntry = BindingEntry::new(
  super::specs_025::ID_a7521fec2afa,
  super::specs_025::ABI_a7521fec2afa,
  super::layouts_011::Layout_46133772b417,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0xc0, 0x8b, 0xcb],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_593cab33c8a3: BindingEntry = BindingEntry::new(
  super::specs_025::ID_593cab33c8a3,
  super::specs_025::ABI_593cab33c8a3,
  super::layouts_011::Layout_46133772b417,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd7, 0x41, 0xb8],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0ab99268227d: BindingEntry = BindingEntry::new(
  super::specs_025::ID_0ab99268227d,
  super::specs_025::ABI_0ab99268227d,
  super::layouts_011::Layout_46133772b417,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f7b260cba37b: BindingEntry = BindingEntry::new(
  super::specs_025::ID_f7b260cba37b,
  super::specs_025::ABI_f7b260cba37b,
  super::layouts_011::Layout_46133772b417,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x4c, 0x8b, 0xd9, 0x0f, 0xb6, 0xd2],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_98cc25876c22: BindingEntry = BindingEntry::new(
  super::specs_025::ID_98cc25876c22,
  super::specs_025::ABI_98cc25876c22,
  super::layouts_011::Layout_46133772b417,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xc0, 0x48, 0x89, 0x84, 0xfb],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_254bef74269c: BindingEntry = BindingEntry::new(
  super::specs_025::ID_254bef74269c,
  super::specs_025::ABI_254bef74269c,
  super::layouts_011::Layout_46133772b417,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xf0, 0x48, 0x85, 0xc0, 0x74, 0x1b, 0x48, 0x89, 0x28
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c661730bf13d: BindingEntry = BindingEntry::new(
  super::specs_025::ID_c661730bf13d,
  super::specs_025::ABI_c661730bf13d,
  super::layouts_011::Layout_274dcdf739c6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x6b, 0xf3],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_fe398ef45f11: BindingEntry = BindingEntry::new(
  super::specs_025::ID_fe398ef45f11,
  super::specs_025::ABI_fe398ef45f11,
  super::layouts_011::Layout_274dcdf739c6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x3b, 0x77],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_15939208c70d: BindingEntry = BindingEntry::new(
  super::specs_025::ID_15939208c70d,
  super::specs_025::ABI_15939208c70d,
  super::layouts_011::Layout_610240564e26,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0x1d, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xdb, 0x74, 0x00, 0x41, 0xb0
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 648u64
  })
);
