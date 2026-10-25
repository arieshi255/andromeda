#![allow(non_upper_case_globals)]

use crate::native::support::{
  BindingEntry, BindingRoute, DirectRoute, RelativeFollow, Signature, StaticIndirection, StaticRoute, TargetDomain,
  VirtualRoute
};

pub static ENTRY_0c097fcefc9a: BindingEntry = BindingEntry::new(
  super::specs_016::ID_0c097fcefc9a,
  super::specs_016::ABI_0c097fcefc9a,
  super::layouts_006::Layout_dee676e8f9d4,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f17b351d7937: BindingEntry = BindingEntry::new(
  super::specs_016::ID_f17b351d7937,
  super::specs_016::ABI_f17b351d7937,
  super::layouts_006::Layout_dee676e8f9d4,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c45a53a525e9: BindingEntry = BindingEntry::new(
  super::specs_016::ID_c45a53a525e9,
  super::specs_016::ABI_c45a53a525e9,
  super::layouts_006::Layout_dee676e8f9d4,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b6f67612a08b: BindingEntry = BindingEntry::new(
  super::specs_016::ID_b6f67612a08b,
  super::specs_016::ABI_b6f67612a08b,
  super::layouts_006::Layout_b39a37be1852,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xba, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb7, 0xd8, 0x48, 0x8b, 0xcf, 0xe8, 0x00,
        0x00, 0x00, 0x00, 0x48, 0x8b, 0x4c, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00,
        0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_838636bd3948: BindingEntry = BindingEntry::new(
  super::specs_016::ID_838636bd3948,
  super::specs_016::ABI_838636bd3948,
  super::layouts_006::Layout_b39a37be1852,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xba, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb7, 0xd8, 0x48, 0x8b, 0xcf, 0xe8, 0x00,
        0x00, 0x00, 0x00, 0x89, 0x5f, 0x00, 0x41, 0xfe, 0xc4
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00,
        0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0c89be907158: BindingEntry = BindingEntry::new(
  super::specs_016::ID_0c89be907158,
  super::specs_016::ABI_0c89be907158,
  super::layouts_006::Layout_b39a37be1852,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x48, 0x89, 0x7c, 0x24, 0x00, 0x41, 0x56, 0x48,
        0x83, 0xec, 0x20, 0x41, 0x0f, 0xb6, 0xd8
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_84dd4fcdbd8e: BindingEntry = BindingEntry::new(
  super::specs_016::ID_84dd4fcdbd8e,
  super::specs_016::ABI_84dd4fcdbd8e,
  super::layouts_006::Layout_b39a37be1852,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0x4e, 0xfd
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ee86c8b0140e: BindingEntry = BindingEntry::new(
  super::specs_016::ID_ee86c8b0140e,
  super::specs_016::ABI_ee86c8b0140e,
  super::layouts_006::Layout_50a503137295,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0xc8, 0x83, 0xe9, 0x07],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a79c5c4a2ab6: BindingEntry = BindingEntry::new(
  super::specs_016::ID_a79c5c4a2ab6,
  super::specs_016::ABI_a79c5c4a2ab6,
  super::layouts_006::Layout_50a503137295,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x0f, 0xb6, 0xf0, 0x33, 0xf6],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a34c57f47cda: BindingEntry = BindingEntry::new(
  super::specs_016::ID_a34c57f47cda,
  super::specs_016::ABI_a34c57f47cda,
  super::layouts_006::Layout_50a503137295,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x46, 0x8d, 0x04, 0xc5, 0x00, 0x00, 0x00, 0x00, 0xe9],
      &[0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_44ea9f5b56e8: BindingEntry = BindingEntry::new(
  super::specs_016::ID_44ea9f5b56e8,
  super::specs_016::ABI_44ea9f5b56e8,
  super::layouts_006::Layout_50a503137295,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x20, 0x0f, 0xb7, 0xca,
        0x41, 0x8b, 0xf0
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_14ae1429e34d: BindingEntry = BindingEntry::new(
  super::specs_016::ID_14ae1429e34d,
  super::specs_016::ABI_14ae1429e34d,
  super::layouts_006::Layout_50a503137295,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0xe8, 0x4c, 0x8d, 0x73, 0x04],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0094475eb390: BindingEntry = BindingEntry::new(
  super::specs_016::ID_0094475eb390,
  super::specs_016::ABI_0094475eb390,
  super::layouts_006::Layout_50a503137295,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x44, 0x0f, 0xb7, 0x45],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 112u64
  })
);

pub static ENTRY_7f12456a2fa9: BindingEntry = BindingEntry::new(
  super::specs_016::ID_7f12456a2fa9,
  super::specs_016::ABI_7f12456a2fa9,
  super::layouts_006::Layout_82b3b5b189a3,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_130f6f2862cd: BindingEntry = BindingEntry::new(
  super::specs_016::ID_130f6f2862cd,
  super::specs_016::ABI_130f6f2862cd,
  super::layouts_006::Layout_82b3b5b189a3,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_225284de26a5: BindingEntry = BindingEntry::new(
  super::specs_016::ID_225284de26a5,
  super::specs_016::ABI_225284de26a5,
  super::layouts_006::Layout_82b3b5b189a3,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 6u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6962f3157a54: BindingEntry = BindingEntry::new(
  super::specs_016::ID_6962f3157a54,
  super::specs_016::ABI_6962f3157a54,
  super::layouts_006::Layout_82b3b5b189a3,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 7u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0f8fa66a325c: BindingEntry = BindingEntry::new(
  super::specs_016::ID_0f8fa66a325c,
  super::specs_016::ABI_0f8fa66a325c,
  super::layouts_006::Layout_82b3b5b189a3,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 8u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0b715d7d0385: BindingEntry = BindingEntry::new(
  super::specs_016::ID_0b715d7d0385,
  super::specs_016::ABI_0b715d7d0385,
  super::layouts_006::Layout_82b3b5b189a3,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0d16e1110250: BindingEntry = BindingEntry::new(
  super::specs_016::ID_0d16e1110250,
  super::specs_016::ABI_0d16e1110250,
  super::layouts_006::Layout_82b3b5b189a3,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b1bd6cc72bae: BindingEntry = BindingEntry::new(
  super::specs_016::ID_b1bd6cc72bae,
  super::specs_016::ABI_b1bd6cc72bae,
  super::layouts_006::Layout_82b3b5b189a3,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2b23e757335e: BindingEntry = BindingEntry::new(
  super::specs_016::ID_2b23e757335e,
  super::specs_016::ABI_2b23e757335e,
  super::layouts_006::Layout_82b3b5b189a3,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 5u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4f6c3519fefb: BindingEntry = BindingEntry::new(
  super::specs_016::ID_4f6c3519fefb,
  super::specs_016::ABI_4f6c3519fefb,
  super::layouts_006::Layout_83c6dc7aa81b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x00, 0x00, 0x00, 0x00, 0xbf, 0x00, 0x00, 0x00, 0x00,
        0xc7, 0x41
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a046018ddd65: BindingEntry = BindingEntry::new(
  super::specs_016::ID_a046018ddd65,
  super::specs_016::ABI_a046018ddd65,
  super::layouts_006::Layout_83c6dc7aa81b,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x83, 0xec, 0x00, 0x48, 0x83, 0x3d, 0x00, 0x00, 0x00, 0x00, 0x00, 0x75, 0x00, 0x33, 0xd2, 0x45, 0x33,
        0xc0, 0x8d, 0x4a, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xc0, 0x74, 0x00, 0x48, 0xc7, 0x40, 0x00,
        0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00,
        0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[47u16] }),
    indirection: StaticIndirection::Pointer,
    length: 32u64
  })
);

pub static ENTRY_8f7b12f21cf3: BindingEntry = BindingEntry::new(
  super::specs_016::ID_8f7b12f21cf3,
  super::specs_016::ABI_8f7b12f21cf3,
  super::layouts_006::Layout_83c6dc7aa81b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x00, 0x48, 0x8b, 0x44, 0x24, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x32, 0xc0
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1b7be7df1b45: BindingEntry = BindingEntry::new(
  super::specs_016::ID_1b7be7df1b45,
  super::specs_016::ABI_1b7be7df1b45,
  super::layouts_006::Layout_83c6dc7aa81b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0xba, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xc8,
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xc0, 0x74, 0x00, 0x48, 0x8b, 0xc8
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff,
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_05549d8d1897: BindingEntry = BindingEntry::new(
  super::specs_016::ID_05549d8d1897,
  super::specs_016::ABI_05549d8d1897,
  super::layouts_006::Layout_69e5cf189688,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x33, 0xc0, 0x4c, 0x8b, 0xc9, 0x38, 0x41, 0x32],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b1ed0dd0db3d: BindingEntry = BindingEntry::new(
  super::specs_016::ID_b1ed0dd0db3d,
  super::specs_016::ABI_b1ed0dd0db3d,
  super::layouts_006::Layout_09c04dedac3c,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_fb1f5cc2a150: BindingEntry = BindingEntry::new(
  super::specs_016::ID_fb1f5cc2a150,
  super::specs_016::ABI_fb1f5cc2a150,
  super::layouts_006::Layout_09c04dedac3c,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1905aab17b45: BindingEntry = BindingEntry::new(
  super::specs_016::ID_1905aab17b45,
  super::specs_016::ABI_1905aab17b45,
  super::layouts_006::Layout_09c04dedac3c,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x0f, 0xb6, 0xcd, 0xe8],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_cd6226dfe085: BindingEntry = BindingEntry::new(
  super::specs_016::ID_cd6226dfe085,
  super::specs_016::ABI_cd6226dfe085,
  super::layouts_006::Layout_09c04dedac3c,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x74, 0x12, 0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x48, 0x38
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[5u16] }),
    indirection: StaticIndirection::Pointer,
    length: 440u64
  })
);

pub static ENTRY_684fa120ab68: BindingEntry = BindingEntry::new(
  super::specs_016::ID_684fa120ab68,
  super::specs_016::ABI_684fa120ab68,
  super::layouts_006::Layout_32e7e5d6cf33,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x80, 0x79, 0x52, 0x00, 0x74, 0x49],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_92f3ed80eefe: BindingEntry = BindingEntry::new(
  super::specs_016::ID_92f3ed80eefe,
  super::specs_016::ABI_92f3ed80eefe,
  super::layouts_006::Layout_32e7e5d6cf33,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xf3, 0x41, 0x0f, 0x10, 0x46, 0x00, 0x38, 0x5e, 0x53
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_fd6996889bdf: BindingEntry = BindingEntry::new(
  super::specs_016::ID_fd6996889bdf,
  super::specs_016::ABI_fd6996889bdf,
  super::layouts_006::Layout_32e7e5d6cf33,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x83, 0xec, 0x18, 0x48, 0x8b, 0x51, 0x38],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_304a786466a1: BindingEntry = BindingEntry::new(
  super::specs_016::ID_304a786466a1,
  super::specs_016::ABI_304a786466a1,
  super::layouts_006::Layout_32e7e5d6cf33,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8b, 0x0f, 0x48, 0x8b, 0xd3],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_338fbc27c06f: BindingEntry = BindingEntry::new(
  super::specs_016::ID_338fbc27c06f,
  super::specs_016::ABI_338fbc27c06f,
  super::layouts_006::Layout_32e7e5d6cf33,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x83, 0xec, 0x38, 0x4c, 0x8b, 0x41, 0x38],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_014190cdcab2: BindingEntry = BindingEntry::new(
  super::specs_016::ID_014190cdcab2,
  super::specs_016::ABI_014190cdcab2,
  super::layouts_006::Layout_fa0d212d901a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xff, 0xc3, 0x3b, 0x5f, 0x04, 0x72, 0xd1],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_40ae04455849: BindingEntry = BindingEntry::new(
  super::specs_016::ID_40ae04455849,
  super::specs_016::ABI_40ae04455849,
  super::layouts_006::Layout_fa0d212d901a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0x49, 0x18, 0x48, 0x8b, 0x01, 0x48, 0x3b, 0xc1, 0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x57,
        0xed
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ca968a578648: BindingEntry = BindingEntry::new(
  super::specs_016::ID_ca968a578648,
  super::specs_016::ABI_ca968a578648,
  super::layouts_006::Layout_fa0d212d901a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x40, 0x56, 0x48, 0x83, 0xec, 0x30, 0x33, 0xf6],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9c00e6a061cb: BindingEntry = BindingEntry::new(
  super::specs_016::ID_9c00e6a061cb,
  super::specs_016::ABI_9c00e6a061cb,
  super::layouts_006::Layout_fa0d212d901a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x80, 0x79, 0x14, 0x00, 0x4c, 0x8b, 0xc9, 0x0f, 0x85, 0x00, 0x00, 0x00, 0x00, 0x44, 0x8b, 0x51, 0x20, 0x0f,
        0x57, 0xc9
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_34869dce95ca: BindingEntry = BindingEntry::new(
  super::specs_016::ID_34869dce95ca,
  super::specs_016::ABI_34869dce95ca,
  super::layouts_006::Layout_fa0d212d901a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x54, 0x24, 0x00, 0x53, 0x48, 0x83, 0xec, 0x20, 0x48, 0x8b, 0xda
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ab57622990fc: BindingEntry = BindingEntry::new(
  super::specs_016::ID_ab57622990fc,
  super::specs_016::ABI_ab57622990fc,
  super::layouts_006::Layout_fa0d212d901a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x20, 0x48, 0x8b, 0x79,
        0x18, 0x0f, 0xb7, 0xf2
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c2132ad2bc3b: BindingEntry = BindingEntry::new(
  super::specs_016::ID_c2132ad2bc3b,
  super::specs_016::ABI_c2132ad2bc3b,
  super::layouts_006::Layout_fa0d212d901a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x40, 0xf3, 0x0f, 0x10, 0x49
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7577c4983345: BindingEntry = BindingEntry::new(
  super::specs_016::ID_7577c4983345,
  super::specs_016::ABI_7577c4983345,
  super::layouts_006::Layout_fa0d212d901a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0x49, 0x18, 0x48, 0x8b, 0x01, 0x48, 0x3b, 0xc1, 0x74, 0x78, 0x0f, 0xb7, 0xd2
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_feab01f25c8d: BindingEntry = BindingEntry::new(
  super::specs_016::ID_feab01f25c8d,
  super::specs_016::ABI_feab01f25c8d,
  super::layouts_006::Layout_fa0d212d901a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x8b, 0x49, 0x18, 0x44, 0x8b, 0xd2],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_deecf6a9855f: BindingEntry = BindingEntry::new(
  super::specs_016::ID_deecf6a9855f,
  super::specs_016::ABI_deecf6a9855f,
  super::layouts_006::Layout_fa0d212d901a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe9, 0x00, 0x00, 0x00, 0x00, 0xf3, 0x0f, 0x10, 0x51, 0x00, 0x32, 0xc0],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2d1ef0e42385: BindingEntry = BindingEntry::new(
  super::specs_016::ID_2d1ef0e42385,
  super::specs_016::ABI_2d1ef0e42385,
  super::layouts_006::Layout_fa0d212d901a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0x49, 0x18, 0x48, 0x8b, 0x01, 0x48, 0x3b, 0xc1, 0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb7,
        0xd2
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8f49cda81862: BindingEntry = BindingEntry::new(
  super::specs_016::ID_8f49cda81862,
  super::specs_016::ABI_8f49cda81862,
  super::layouts_006::Layout_fa0d212d901a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0xf6, 0x45, 0x00, 0x00, 0x74, 0x0d],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3a794e842b77: BindingEntry = BindingEntry::new(
  super::specs_016::ID_3a794e842b77,
  super::specs_016::ABI_3a794e842b77,
  super::layouts_006::Layout_fa0d212d901a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x80, 0x79, 0x14, 0x00, 0x4c, 0x8b, 0xc9, 0x0f, 0x85, 0x00, 0x00, 0x00, 0x00, 0x44, 0x8b, 0x51, 0x20, 0x0f,
        0x57, 0xd2
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_640d24cc5c25: BindingEntry = BindingEntry::new(
  super::specs_016::ID_640d24cc5c25,
  super::specs_016::ABI_640d24cc5c25,
  super::layouts_006::Layout_fa0d212d901a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xf3, 0x0f, 0x10, 0x49, 0x00, 0xc6, 0x41, 0x14, 0x00],
      &[0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_73845cd54bfb: BindingEntry = BindingEntry::new(
  super::specs_017::ID_73845cd54bfb,
  super::specs_017::ABI_73845cd54bfb,
  super::layouts_006::Layout_2d4ee25ca1f8,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 8u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6982e24907ce: BindingEntry = BindingEntry::new(
  super::specs_017::ID_6982e24907ce,
  super::specs_017::ABI_6982e24907ce,
  super::layouts_006::Layout_2d4ee25ca1f8,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9ec7f5a55504: BindingEntry = BindingEntry::new(
  super::specs_017::ID_9ec7f5a55504,
  super::specs_017::ABI_9ec7f5a55504,
  super::layouts_006::Layout_2d4ee25ca1f8,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0048a3a452a0: BindingEntry = BindingEntry::new(
  super::specs_017::ID_0048a3a452a0,
  super::specs_017::ABI_0048a3a452a0,
  super::layouts_006::Layout_2d4ee25ca1f8,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_40a1a86a6727: BindingEntry = BindingEntry::new(
  super::specs_017::ID_40a1a86a6727,
  super::specs_017::ABI_40a1a86a6727,
  super::layouts_006::Layout_2d4ee25ca1f8,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 5u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_deac10690dae: BindingEntry = BindingEntry::new(
  super::specs_017::ID_deac10690dae,
  super::specs_017::ABI_deac10690dae,
  super::layouts_006::Layout_2d4ee25ca1f8,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 7u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_36b0786e5fba: BindingEntry = BindingEntry::new(
  super::specs_017::ID_36b0786e5fba,
  super::specs_017::ABI_36b0786e5fba,
  super::layouts_006::Layout_e7541f4a585b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x08, 0x48, 0x89, 0x74, 0x24, 0x10, 0x57, 0x48, 0x83, 0xec, 0x40, 0x48, 0x8d, 0xb1
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_11c8287eb7f0: BindingEntry = BindingEntry::new(
  super::specs_017::ID_11c8287eb7f0,
  super::specs_017::ABI_11c8287eb7f0,
  super::layouts_006::Layout_e7541f4a585b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x56, 0x41, 0x54, 0x41, 0x55, 0x41, 0x56, 0x48, 0x81, 0xec, 0x90, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c32e97ff5462: BindingEntry = BindingEntry::new(
  super::specs_017::ID_c32e97ff5462,
  super::specs_017::ABI_c32e97ff5462,
  super::layouts_006::Layout_e7541f4a585b,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x8b, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xb2, 0x06],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 9824u64
  })
);

pub static ENTRY_3086d3011bd9: BindingEntry = BindingEntry::new(
  super::specs_017::ID_3086d3011bd9,
  super::specs_017::ABI_3086d3011bd9,
  super::layouts_006::Layout_e7541f4a585b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x54, 0x24, 0x10, 0x48, 0x83, 0xec, 0x28, 0x48, 0x81, 0xc1, 0x80, 0x24, 0x00, 0x00
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_180d003aae82: BindingEntry = BindingEntry::new(
  super::specs_017::ID_180d003aae82,
  super::specs_017::ABI_180d003aae82,
  super::layouts_006::Layout_3e501525f390,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x46, 0x78, 0x48, 0x8d, 0x55, 0x00, 0xf3, 0x0f, 0x10, 0x45, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b6b0426842f0: BindingEntry = BindingEntry::new(
  super::specs_017::ID_b6b0426842f0,
  super::specs_017::ABI_b6b0426842f0,
  super::layouts_006::Layout_d05592627530,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x0f, 0x28, 0xf2, 0x48, 0x8b, 0x05],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[6u16] }),
    indirection: StaticIndirection::Pointer,
    length: 3056u64
  })
);

pub static ENTRY_5719bf51d8c9: BindingEntry = BindingEntry::new(
  super::specs_017::ID_5719bf51d8c9,
  super::specs_017::ABI_5719bf51d8c9,
  super::layouts_007::Layout_1f15d523b2f6,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_98fb2a0b8e85: BindingEntry = BindingEntry::new(
  super::specs_017::ID_98fb2a0b8e85,
  super::specs_017::ABI_98fb2a0b8e85,
  super::layouts_007::Layout_1f15d523b2f6,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ab88484aafd8: BindingEntry = BindingEntry::new(
  super::specs_017::ID_ab88484aafd8,
  super::specs_017::ABI_ab88484aafd8,
  super::layouts_007::Layout_1f15d523b2f6,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e16be109bd56: BindingEntry = BindingEntry::new(
  super::specs_017::ID_e16be109bd56,
  super::specs_017::ABI_e16be109bd56,
  super::layouts_007::Layout_1f15d523b2f6,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_475f896d6bf2: BindingEntry = BindingEntry::new(
  super::specs_017::ID_475f896d6bf2,
  super::specs_017::ABI_475f896d6bf2,
  super::layouts_007::Layout_1f15d523b2f6,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 9u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_136bbd34215f: BindingEntry = BindingEntry::new(
  super::specs_017::ID_136bbd34215f,
  super::specs_017::ABI_136bbd34215f,
  super::layouts_007::Layout_1f15d523b2f6,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6016f022e819: BindingEntry = BindingEntry::new(
  super::specs_017::ID_6016f022e819,
  super::specs_017::ABI_6016f022e819,
  super::layouts_007::Layout_2d962a197019,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x45, 0x33, 0xdb, 0x48, 0x85, 0xc0],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b47c0da6ec17: BindingEntry = BindingEntry::new(
  super::specs_017::ID_b47c0da6ec17,
  super::specs_017::ABI_b47c0da6ec17,
  super::layouts_007::Layout_cb7d59eb167a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x4c, 0x8b, 0xd1, 0x4c, 0x8d, 0x42, 0x0f],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_eebfc31bf10d: BindingEntry = BindingEntry::new(
  super::specs_017::ID_eebfc31bf10d,
  super::specs_017::ABI_eebfc31bf10d,
  super::layouts_007::Layout_cb7d59eb167a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x54, 0x24, 0x10, 0x55, 0x41, 0x54, 0x41, 0x56, 0x48, 0x83, 0xec, 0x30, 0x41, 0x8b, 0xc0, 0x4d,
        0x8b, 0xf1, 0x48, 0xff, 0xc0, 0xc7, 0x02, 0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e8858f72b167: BindingEntry = BindingEntry::new(
  super::specs_017::ID_e8858f72b167,
  super::specs_017::ABI_e8858f72b167,
  super::layouts_007::Layout_cb7d59eb167a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x6e, 0x6c],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5f4ce090e6cb: BindingEntry = BindingEntry::new(
  super::specs_017::ID_5f4ce090e6cb,
  super::specs_017::ABI_5f4ce090e6cb,
  super::layouts_007::Layout_cb7d59eb167a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xd6, 0x41, 0xb8],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_502f10c11ce8: BindingEntry = BindingEntry::new(
  super::specs_017::ID_502f10c11ce8,
  super::specs_017::ABI_502f10c11ce8,
  super::layouts_007::Layout_041597a48624,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x6c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x48, 0x89, 0x7c,
        0x24, 0x00, 0x41, 0x56, 0x48, 0x83, 0xec, 0x00, 0x48, 0x8b, 0xf1, 0x49, 0x8b, 0xe8, 0x48, 0x83, 0xc1
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_475eb5a0af92: BindingEntry = BindingEntry::new(
  super::specs_017::ID_475eb5a0af92,
  super::specs_017::ABI_475eb5a0af92,
  super::layouts_007::Layout_041597a48624,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x5b, 0x00, 0x48, 0x8b, 0x4b],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bc9af0b415d1: BindingEntry = BindingEntry::new(
  super::specs_017::ID_bc9af0b415d1,
  super::specs_017::ABI_bc9af0b415d1,
  super::layouts_007::Layout_041597a48624,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x00, 0x48, 0x8b, 0xf1,
        0x8b, 0xfa, 0x48, 0x83, 0xc1, 0x00, 0xff, 0x15
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c0d28ce4cc05: BindingEntry = BindingEntry::new(
  super::specs_017::ID_c0d28ce4cc05,
  super::specs_017::ABI_c0d28ce4cc05,
  super::layouts_007::Layout_1de1e360ca81,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x6c, 0x24, 0x00, 0x56, 0x48, 0x83, 0xec, 0x40, 0x48, 0x83, 0x7a
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_691c4bf8fd34: BindingEntry = BindingEntry::new(
  super::specs_017::ID_691c4bf8fd34,
  super::specs_017::ABI_691c4bf8fd34,
  super::layouts_007::Layout_1de1e360ca81,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x48, 0x83, 0x7f, 0x00, 0x00, 0x0f, 0x84, 0x00,
        0x00, 0x00, 0x00, 0x48, 0x83, 0x7f
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0xff, 0xff, 0x00,
        0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_eb54365098b0: BindingEntry = BindingEntry::new(
  super::specs_017::ID_eb54365098b0,
  super::specs_017::ABI_eb54365098b0,
  super::layouts_007::Layout_1de1e360ca81,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0xf3, 0x0f, 0x10, 0x5f
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_da8ead6eb506: BindingEntry = BindingEntry::new(
  super::specs_017::ID_da8ead6eb506,
  super::specs_017::ABI_da8ead6eb506,
  super::layouts_007::Layout_1de1e360ca81,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0x83, 0x00, 0x00, 0x00, 0x00, 0x3c,
        0x01, 0x73, 0x70
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a0180a64b782: BindingEntry = BindingEntry::new(
  super::specs_017::ID_a0180a64b782,
  super::specs_017::ABI_a0180a64b782,
  super::layouts_007::Layout_1de1e360ca81,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x7b, 0x18, 0x45, 0x33, 0xff],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c8f6fe02822b: BindingEntry = BindingEntry::new(
  super::specs_017::ID_c8f6fe02822b,
  super::specs_017::ABI_c8f6fe02822b,
  super::layouts_007::Layout_1de1e360ca81,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x4b, 0x30, 0xff, 0x15],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6e53c45dbe0f: BindingEntry = BindingEntry::new(
  super::specs_017::ID_6e53c45dbe0f,
  super::specs_017::ABI_6e53c45dbe0f,
  super::layouts_007::Layout_1de1e360ca81,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x4f, 0x00, 0xff, 0x57],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_aec1c51f34c9: BindingEntry = BindingEntry::new(
  super::specs_017::ID_aec1c51f34c9,
  super::specs_017::ABI_aec1c51f34c9,
  super::layouts_007::Layout_1de1e360ca81,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd7, 0x48, 0x8b, 0xcb, 0xe8, 0x00,
        0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x48, 0x83, 0x7f
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00,
        0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_481d77a0b428: BindingEntry = BindingEntry::new(
  super::specs_017::ID_481d77a0b428,
  super::specs_017::ABI_481d77a0b428,
  super::layouts_007::Layout_1de1e360ca81,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x4d, 0x8b, 0x46, 0x78],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ee4ebc54b672: BindingEntry = BindingEntry::new(
  super::specs_017::ID_ee4ebc54b672,
  super::specs_017::ABI_ee4ebc54b672,
  super::layouts_007::Layout_1de1e360ca81,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x4d, 0x8b, 0x46, 0x68],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0c84f0f2ad2f: BindingEntry = BindingEntry::new(
  super::specs_017::ID_0c84f0f2ad2f,
  super::specs_017::ABI_0c84f0f2ad2f,
  super::layouts_007::Layout_1de1e360ca81,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x57, 0x7c
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_acb42f383c14: BindingEntry = BindingEntry::new(
  super::specs_017::ID_acb42f383c14,
  super::specs_017::ABI_acb42f383c14,
  super::layouts_007::Layout_431d6d1ec8fe,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_dd04dd1a9a33: BindingEntry = BindingEntry::new(
  super::specs_017::ID_dd04dd1a9a33,
  super::specs_017::ABI_dd04dd1a9a33,
  super::layouts_007::Layout_431d6d1ec8fe,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8431ad4e0d09: BindingEntry = BindingEntry::new(
  super::specs_017::ID_8431ad4e0d09,
  super::specs_017::ABI_8431ad4e0d09,
  super::layouts_007::Layout_431d6d1ec8fe,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x0f, 0xb6, 0xc5, 0xe9],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a20e2eed4158: BindingEntry = BindingEntry::new(
  super::specs_017::ID_a20e2eed4158,
  super::specs_017::ABI_a20e2eed4158,
  super::layouts_007::Layout_431d6d1ec8fe,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xff, 0x15, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x1d, 0x00, 0x00,
        0x00, 0x00, 0x48, 0x85, 0xdb, 0x74, 0x00, 0x48, 0x8b, 0x03, 0x48, 0x8b, 0xcb, 0xff, 0x50, 0x10
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00,
        0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[16u16] }),
    indirection: StaticIndirection::Pointer,
    length: 24u64
  })
);

pub static ENTRY_dafdad8c0531: BindingEntry = BindingEntry::new(
  super::specs_017::ID_dafdad8c0531,
  super::specs_017::ABI_dafdad8c0531,
  super::layouts_007::Layout_431d6d1ec8fe,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x45, 0x33, 0xf6, 0x48, 0x8d, 0x5e],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_23dd9ea36200: BindingEntry = BindingEntry::new(
  super::specs_017::ID_23dd9ea36200,
  super::specs_017::ABI_23dd9ea36200,
  super::layouts_007::Layout_ae1890330f6f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3aa8c6e4b627: BindingEntry = BindingEntry::new(
  super::specs_017::ID_3aa8c6e4b627,
  super::specs_017::ABI_3aa8c6e4b627,
  super::layouts_007::Layout_37b09c29eedd,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xc6, 0x46, 0x79, 0x00, 0xeb, 0x40],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d3f54ef95106: BindingEntry = BindingEntry::new(
  super::specs_017::ID_d3f54ef95106,
  super::specs_017::ABI_d3f54ef95106,
  super::layouts_007::Layout_6eeb916833e4,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4420b146190b: BindingEntry = BindingEntry::new(
  super::specs_017::ID_4420b146190b,
  super::specs_017::ABI_4420b146190b,
  super::layouts_007::Layout_6eeb916833e4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xfd, 0x44, 0x8b, 0xf0],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f8c817658db1: BindingEntry = BindingEntry::new(
  super::specs_017::ID_f8c817658db1,
  super::specs_017::ABI_f8c817658db1,
  super::layouts_007::Layout_6eeb916833e4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x44, 0x8b, 0x41, 0x38, 0x48, 0x8b, 0xc1, 0x8b, 0xca],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_71afdac62288: BindingEntry = BindingEntry::new(
  super::specs_017::ID_71afdac62288,
  super::specs_017::ABI_71afdac62288,
  super::layouts_007::Layout_6eeb916833e4,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6dab33ea7618: BindingEntry = BindingEntry::new(
  super::specs_017::ID_6dab33ea7618,
  super::specs_017::ABI_6dab33ea7618,
  super::layouts_007::Layout_6eeb916833e4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x00, 0x00, 0x00, 0x25, 0x00, 0x00, 0x00, 0x00, 0x3d
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_684b0af8da55: BindingEntry = BindingEntry::new(
  super::specs_017::ID_684b0af8da55,
  super::specs_017::ABI_684b0af8da55,
  super::layouts_007::Layout_6eeb916833e4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0xd8, 0x48, 0x39, 0x7d],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);
