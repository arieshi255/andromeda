#![allow(non_upper_case_globals)]

use crate::native::support::{
  BindingEntry, BindingRoute, DirectRoute, RelativeFollow, Signature, StaticIndirection, StaticRoute, TargetDomain,
  VirtualRoute
};

pub static ENTRY_302ad1ed6520: BindingEntry = BindingEntry::new(
  super::specs_048::ID_302ad1ed6520,
  super::specs_048::ABI_302ad1ed6520,
  super::layouts_022::Layout_d8d0449e3146,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x5b, 0x20, 0x41, 0xb2, 0x01],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5cf5d919a4c7: BindingEntry = BindingEntry::new(
  super::specs_048::ID_5cf5d919a4c7,
  super::specs_048::ABI_5cf5d919a4c7,
  super::layouts_022::Layout_c2b3c7a518c3,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f137ede4cc41: BindingEntry = BindingEntry::new(
  super::specs_048::ID_f137ede4cc41,
  super::specs_048::ABI_f137ede4cc41,
  super::layouts_022::Layout_538dfc9b6ec1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x89, 0x3b, 0x48, 0x85, 0xf6],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8e19d6f3a7f6: BindingEntry = BindingEntry::new(
  super::specs_048::ID_8e19d6f3a7f6,
  super::specs_048::ABI_8e19d6f3a7f6,
  super::layouts_022::Layout_bcd4cacfbff2,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e9e6e4c10548: BindingEntry = BindingEntry::new(
  super::specs_048::ID_e9e6e4c10548,
  super::specs_048::ABI_e9e6e4c10548,
  super::layouts_022::Layout_bcd4cacfbff2,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_48202c9ae893: BindingEntry = BindingEntry::new(
  super::specs_048::ID_48202c9ae893,
  super::specs_048::ABI_48202c9ae893,
  super::layouts_022::Layout_17d5c1a4ed30,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x55, 0x56, 0x57, 0x41, 0x54, 0x41, 0x55, 0x41, 0x56, 0x48, 0x83, 0xec, 0x70, 0x4c, 0x8b, 0x0a,
        0x49, 0x8b, 0xf8, 0x48, 0x8b, 0x69, 0x40
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e78157cb1df3: BindingEntry = BindingEntry::new(
  super::specs_048::ID_e78157cb1df3,
  super::specs_048::ABI_e78157cb1df3,
  super::layouts_022::Layout_102b979fe137,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0xc4, 0x53, 0x41, 0x56, 0x48, 0x83, 0xec, 0x68, 0x48, 0x89, 0x68, 0x08, 0x33, 0xed, 0x48, 0x89,
        0x70, 0x10
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bb2ffa28bc75: BindingEntry = BindingEntry::new(
  super::specs_048::ID_bb2ffa28bc75,
  super::specs_048::ABI_bb2ffa28bc75,
  super::layouts_022::Layout_102b979fe137,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x20, 0x56, 0x57, 0x41, 0x57, 0x48, 0x83, 0xec, 0x30, 0x49, 0x8b, 0xf1, 0x44, 0x8b,
        0xc2, 0x44, 0x8b, 0x89, 0x50, 0x01, 0x00, 0x00
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_71c2f3c9b2b6: BindingEntry = BindingEntry::new(
  super::specs_048::ID_71c2f3c9b2b6,
  super::specs_048::ABI_71c2f3c9b2b6,
  super::layouts_022::Layout_6dc1e9f55095,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x56, 0x48, 0x83, 0xec, 0x60, 0x66, 0x3b, 0x51, 0x10, 0x0f, 0x83, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb7,
        0xc2, 0x48, 0x69, 0xf0, 0xf8, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c955a61cfcd2: BindingEntry = BindingEntry::new(
  super::specs_048::ID_c955a61cfcd2,
  super::specs_048::ABI_c955a61cfcd2,
  super::layouts_022::Layout_7ef553780ea6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x89, 0x54, 0x24, 0x10, 0x48, 0x83, 0xec, 0x38, 0x41, 0xf6, 0x80, 0xf2, 0x00, 0x00, 0x00, 0x04
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_291eb4d27a70: BindingEntry = BindingEntry::new(
  super::specs_048::ID_291eb4d27a70,
  super::specs_048::ABI_291eb4d27a70,
  super::layouts_022::Layout_7ef553780ea6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x83, 0xb9, 0x58, 0x01, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0xc1, 0xf3, 0x0f, 0x10, 0x91, 0x2c, 0x01, 0x00, 0x00
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5cffd538c5d8: BindingEntry = BindingEntry::new(
  super::specs_048::ID_5cffd538c5d8,
  super::specs_048::ABI_5cffd538c5d8,
  super::layouts_022::Layout_6dc1e9f55095,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x1d, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x05, 0x00, 0x00, 0x00, 0x00, 0x48, 0x0f, 0x45, 0xd8,
        0xeb, 0x07, 0x48, 0x8d, 0x1d, 0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[23u16] }),
    indirection: StaticIndirection::Address,
    length: 144u64
  })
);

pub static ENTRY_76741cd3c81d: BindingEntry = BindingEntry::new(
  super::specs_048::ID_76741cd3c81d,
  super::specs_048::ABI_76741cd3c81d,
  super::layouts_022::Layout_6dc1e9f55095,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x1d, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x05, 0x00, 0x00, 0x00, 0x00, 0x48, 0x0f, 0x45, 0xd8,
        0xeb, 0x07, 0x48, 0x8d, 0x1d, 0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[10u16] }),
    indirection: StaticIndirection::Address,
    length: 144u64
  })
);

pub static ENTRY_07ae4059cfc0: BindingEntry = BindingEntry::new(
  super::specs_048::ID_07ae4059cfc0,
  super::specs_048::ABI_07ae4059cfc0,
  super::layouts_022::Layout_6dc1e9f55095,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x1d, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x05, 0x00, 0x00, 0x00, 0x00, 0x48, 0x0f, 0x45, 0xd8,
        0xeb, 0x07, 0x48, 0x8d, 0x1d, 0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 144u64
  })
);

pub static ENTRY_fb9b676ba8bb: BindingEntry = BindingEntry::new(
  super::specs_048::ID_fb9b676ba8bb,
  super::specs_048::ABI_fb9b676ba8bb,
  super::layouts_022::Layout_6dc1e9f55095,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xcf, 0x4c, 0x89, 0xbf, 0x00, 0x00, 0x00, 0x00, 0xe8
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c46d4df553b3: BindingEntry = BindingEntry::new(
  super::specs_048::ID_c46d4df553b3,
  super::specs_048::ABI_c46d4df553b3,
  super::layouts_022::Layout_733ee526ebff,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x83, 0xe7, 0x0f],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_17a31949fcd4: BindingEntry = BindingEntry::new(
  super::specs_048::ID_17a31949fcd4,
  super::specs_048::ABI_17a31949fcd4,
  super::layouts_022::Layout_733ee526ebff,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x85, 0xff, 0x78, 0x1e],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a3941c042ed9: BindingEntry = BindingEntry::new(
  super::specs_048::ID_a3941c042ed9,
  super::specs_048::ABI_a3941c042ed9,
  super::layouts_022::Layout_f01d9ef4b193,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x4c, 0x89, 0x44, 0x24, 0x00, 0x55, 0x56, 0x57, 0x41, 0x54, 0x41, 0x57],
      &[0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_78c3f3a5f6fe: BindingEntry = BindingEntry::new(
  super::specs_048::ID_78c3f3a5f6fe,
  super::specs_048::ABI_78c3f3a5f6fe,
  super::layouts_022::Layout_f01d9ef4b193,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xc0, 0x48, 0x89, 0x86, 0x00, 0x00, 0x00, 0x00, 0x88, 0x86, 0x00, 0x00,
        0x00, 0x00, 0x38, 0x86
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00,
        0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d218e08f0bde: BindingEntry = BindingEntry::new(
  super::specs_048::ID_d218e08f0bde,
  super::specs_048::ABI_d218e08f0bde,
  super::layouts_022::Layout_f01d9ef4b193,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8b, 0x84, 0xff, 0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_445cde7d4947: BindingEntry = BindingEntry::new(
  super::specs_048::ID_445cde7d4947,
  super::specs_048::ABI_445cde7d4947,
  super::layouts_022::Layout_c66f5dea53d2,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_dd02d60008f3: BindingEntry = BindingEntry::new(
  super::specs_048::ID_dd02d60008f3,
  super::specs_048::ABI_dd02d60008f3,
  super::layouts_022::Layout_c66f5dea53d2,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1243c5d1f4ea: BindingEntry = BindingEntry::new(
  super::specs_048::ID_1243c5d1f4ea,
  super::specs_048::ABI_1243c5d1f4ea,
  super::layouts_022::Layout_c66f5dea53d2,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_74e34cb1cde8: BindingEntry = BindingEntry::new(
  super::specs_048::ID_74e34cb1cde8,
  super::specs_048::ABI_74e34cb1cde8,
  super::layouts_023::Layout_34ec7b8fe97d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x40, 0x56, 0x48, 0x83, 0xec, 0x00, 0x48, 0x8b, 0xf2, 0x48, 0x8b, 0xd1],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f873051ad85a: BindingEntry = BindingEntry::new(
  super::specs_048::ID_f873051ad85a,
  super::specs_048::ABI_f873051ad85a,
  super::layouts_023::Layout_34ec7b8fe97d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0xb6, 0x01, 0x40, 0xb5, 0x02],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_01e3b0cfdfe6: BindingEntry = BindingEntry::new(
  super::specs_048::ID_01e3b0cfdfe6,
  super::specs_048::ABI_01e3b0cfdfe6,
  super::layouts_023::Layout_34ec7b8fe97d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 45u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e688e87390e1: BindingEntry = BindingEntry::new(
  super::specs_048::ID_e688e87390e1,
  super::specs_048::ABI_e688e87390e1,
  super::layouts_023::Layout_34ec7b8fe97d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x0f, 0xb6, 0x44, 0x24, 0x00, 0x8b, 0xd3
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6e17ecfe70a5: BindingEntry = BindingEntry::new(
  super::specs_048::ID_6e17ecfe70a5,
  super::specs_048::ABI_6e17ecfe70a5,
  super::layouts_023::Layout_34ec7b8fe97d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 47u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0675bd500ca0: BindingEntry = BindingEntry::new(
  super::specs_048::ID_0675bd500ca0,
  super::specs_048::ABI_0675bd500ca0,
  super::layouts_023::Layout_34ec7b8fe97d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 61u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b0b2b16ba211: BindingEntry = BindingEntry::new(
  super::specs_048::ID_b0b2b16ba211,
  super::specs_048::ABI_b0b2b16ba211,
  super::layouts_023::Layout_027155ce2413,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ddb6b8b77bf0: BindingEntry = BindingEntry::new(
  super::specs_048::ID_ddb6b8b77bf0,
  super::specs_048::ABI_ddb6b8b77bf0,
  super::layouts_023::Layout_f21f224ade32,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f4558cc479a0: BindingEntry = BindingEntry::new(
  super::specs_048::ID_f4558cc479a0,
  super::specs_048::ABI_f4558cc479a0,
  super::layouts_023::Layout_f21f224ade32,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_02ee569aa067: BindingEntry = BindingEntry::new(
  super::specs_048::ID_02ee569aa067,
  super::specs_048::ABI_02ee569aa067,
  super::layouts_023::Layout_d0c37d0c793b,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 14u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9192008e061a: BindingEntry = BindingEntry::new(
  super::specs_048::ID_9192008e061a,
  super::specs_048::ABI_9192008e061a,
  super::layouts_023::Layout_d0c37d0c793b,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 28u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_490b68ac53f7: BindingEntry = BindingEntry::new(
  super::specs_048::ID_490b68ac53f7,
  super::specs_048::ABI_490b68ac53f7,
  super::layouts_023::Layout_d0c37d0c793b,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 12u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_19fce569bba2: BindingEntry = BindingEntry::new(
  super::specs_048::ID_19fce569bba2,
  super::specs_048::ABI_19fce569bba2,
  super::layouts_023::Layout_d0c37d0c793b,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 13u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2293a4a2ea90: BindingEntry = BindingEntry::new(
  super::specs_048::ID_2293a4a2ea90,
  super::specs_048::ABI_2293a4a2ea90,
  super::layouts_023::Layout_d0c37d0c793b,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 21u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e73b1d61b93b: BindingEntry = BindingEntry::new(
  super::specs_048::ID_e73b1d61b93b,
  super::specs_048::ABI_e73b1d61b93b,
  super::layouts_023::Layout_d0c37d0c793b,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_06a7ae334ccc: BindingEntry = BindingEntry::new(
  super::specs_048::ID_06a7ae334ccc,
  super::specs_048::ABI_06a7ae334ccc,
  super::layouts_023::Layout_d0c37d0c793b,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 27u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1f26ae60f295: BindingEntry = BindingEntry::new(
  super::specs_048::ID_1f26ae60f295,
  super::specs_048::ABI_1f26ae60f295,
  super::layouts_023::Layout_d0c37d0c793b,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 11u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d3eabbc48cee: BindingEntry = BindingEntry::new(
  super::specs_048::ID_d3eabbc48cee,
  super::specs_048::ABI_d3eabbc48cee,
  super::layouts_023::Layout_d0c37d0c793b,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 9u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_43d0793527e4: BindingEntry = BindingEntry::new(
  super::specs_048::ID_43d0793527e4,
  super::specs_048::ABI_43d0793527e4,
  super::layouts_023::Layout_d0c37d0c793b,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 40u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_627c8ed4918d: BindingEntry = BindingEntry::new(
  super::specs_048::ID_627c8ed4918d,
  super::specs_048::ABI_627c8ed4918d,
  super::layouts_023::Layout_d0c37d0c793b,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 10u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_63ebd8ac883d: BindingEntry = BindingEntry::new(
  super::specs_048::ID_63ebd8ac883d,
  super::specs_048::ABI_63ebd8ac883d,
  super::layouts_023::Layout_d0c37d0c793b,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 26u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e3ba47fe7632: BindingEntry = BindingEntry::new(
  super::specs_048::ID_e3ba47fe7632,
  super::specs_048::ABI_e3ba47fe7632,
  super::layouts_023::Layout_d0c37d0c793b,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 33u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_156cea06011e: BindingEntry = BindingEntry::new(
  super::specs_048::ID_156cea06011e,
  super::specs_048::ABI_156cea06011e,
  super::layouts_023::Layout_d0c37d0c793b,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_dd235fa39054: BindingEntry = BindingEntry::new(
  super::specs_048::ID_dd235fa39054,
  super::specs_048::ABI_dd235fa39054,
  super::layouts_023::Layout_d0c37d0c793b,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 23u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ffbe0d3ebe43: BindingEntry = BindingEntry::new(
  super::specs_048::ID_ffbe0d3ebe43,
  super::specs_048::ABI_ffbe0d3ebe43,
  super::layouts_023::Layout_d0c37d0c793b,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 15u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c5621f4afe5a: BindingEntry = BindingEntry::new(
  super::specs_048::ID_c5621f4afe5a,
  super::specs_048::ABI_c5621f4afe5a,
  super::layouts_023::Layout_d0c37d0c793b,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 16u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7447cb6f5073: BindingEntry = BindingEntry::new(
  super::specs_048::ID_7447cb6f5073,
  super::specs_048::ABI_7447cb6f5073,
  super::layouts_023::Layout_d0c37d0c793b,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 25u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e810e106bc92: BindingEntry = BindingEntry::new(
  super::specs_049::ID_e810e106bc92,
  super::specs_049::ABI_e810e106bc92,
  super::layouts_023::Layout_d0c37d0c793b,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 39u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6d52eb3fbe41: BindingEntry = BindingEntry::new(
  super::specs_049::ID_6d52eb3fbe41,
  super::specs_049::ABI_6d52eb3fbe41,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x48, 0x32, 0xdb],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b5a3e6b8d95d: BindingEntry = BindingEntry::new(
  super::specs_049::ID_b5a3e6b8d95d,
  super::specs_049::ABI_b5a3e6b8d95d,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x85, 0xc9, 0x74, 0x09, 0x48, 0x83, 0xc1, 0x18],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c3d9d1d691cd: BindingEntry = BindingEntry::new(
  super::specs_049::ID_c3d9d1d691cd,
  super::specs_049::ABI_c3d9d1d691cd,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd8, 0x48, 0x83, 0xc4, 0x00, 0x5b, 0xc3, 0x33, 0xdb
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3aabbb9ccc26: BindingEntry = BindingEntry::new(
  super::specs_049::ID_3aabbb9ccc26,
  super::specs_049::ABI_3aabbb9ccc26,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e03124d9b8fe: BindingEntry = BindingEntry::new(
  super::specs_049::ID_e03124d9b8fe,
  super::specs_049::ABI_e03124d9b8fe,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xff, 0x39, 0xbd],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4bdc00e262b3: BindingEntry = BindingEntry::new(
  super::specs_049::ID_4bdc00e262b3,
  super::specs_049::ABI_4bdc00e262b3,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x96, 0xcc],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b0f9192aa853: BindingEntry = BindingEntry::new(
  super::specs_049::ID_b0f9192aa853,
  super::specs_049::ABI_b0f9192aa853,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x8b, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xc9, 0x74, 0x00, 0x8b,
        0xd5
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bf8c955ca4af: BindingEntry = BindingEntry::new(
  super::specs_049::ID_bf8c955ca4af,
  super::specs_049::ABI_bf8c955ca4af,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x85, 0xc9, 0x74, 0x0b, 0x66, 0x83, 0x79, 0x00, 0x0a, 0x75, 0x04, 0x48, 0x8b, 0xc1, 0xc3, 0x33, 0xc0,
        0xc3
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_21ca9165bbe3: BindingEntry = BindingEntry::new(
  super::specs_049::ID_21ca9165bbe3,
  super::specs_049::ABI_21ca9165bbe3,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x6b, 0xce, 0x68],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0ed2fc2e9f55: BindingEntry = BindingEntry::new(
  super::specs_049::ID_0ed2fc2e9f55,
  super::specs_049::ABI_0ed2fc2e9f55,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x89, 0x43, 0xd0],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_56dd09f6db27: BindingEntry = BindingEntry::new(
  super::specs_049::ID_56dd09f6db27,
  super::specs_049::ABI_56dd09f6db27,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x0f, 0xa3, 0xdd],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c8ea0fa5b75c: BindingEntry = BindingEntry::new(
  super::specs_049::ID_c8ea0fa5b75c,
  super::specs_049::ABI_c8ea0fa5b75c,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x54, 0x34, 0x20],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7db7c6d9a388: BindingEntry = BindingEntry::new(
  super::specs_049::ID_7db7c6d9a388,
  super::specs_049::ABI_7db7c6d9a388,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x4c, 0x35, 0x97],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3f004a2c6137: BindingEntry = BindingEntry::new(
  super::specs_049::ID_3f004a2c6137,
  super::specs_049::ABI_3f004a2c6137,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xd5, 0x48, 0x89, 0x87],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_dba1f7de71a2: BindingEntry = BindingEntry::new(
  super::specs_049::ID_dba1f7de71a2,
  super::specs_049::ABI_dba1f7de71a2,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x85, 0xdb, 0x7e, 0x1e, 0x49, 0x8b, 0x4f, 0x28
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_323382b4f7dc: BindingEntry = BindingEntry::new(
  super::specs_049::ID_323382b4f7dc,
  super::specs_049::ABI_323382b4f7dc,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x8e, 0x00, 0x00, 0x00, 0x00, 0xba, 0x00, 0x00, 0x00, 0x00, 0x48,
        0x89, 0x86, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x86
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_80746a4ca260: BindingEntry = BindingEntry::new(
  super::specs_049::ID_80746a4ca260,
  super::specs_049::ABI_80746a4ca260,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xff, 0xc3, 0x48, 0x89, 0x07, 0x48, 0x8d, 0x7f, 0x08, 0x83, 0xfb, 0x10
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4dd80251a84a: BindingEntry = BindingEntry::new(
  super::specs_049::ID_4dd80251a84a,
  super::specs_049::ABI_4dd80251a84a,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x8d, 0x7e],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c7f15a0d3f98: BindingEntry = BindingEntry::new(
  super::specs_049::ID_c7f15a0d3f98,
  super::specs_049::ABI_c7f15a0d3f98,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x0b, 0x41, 0xb8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x89, 0x83
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_483a65fba689: BindingEntry = BindingEntry::new(
  super::specs_049::ID_483a65fba689,
  super::specs_049::ABI_483a65fba689,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb7, 0xcf, 0x49, 0x89, 0x44, 0xce],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_10c107b35430: BindingEntry = BindingEntry::new(
  super::specs_049::ID_10c107b35430,
  super::specs_049::ABI_10c107b35430,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x0f, 0xb7, 0xff],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5390ce80f1f3: BindingEntry = BindingEntry::new(
  super::specs_049::ID_5390ce80f1f3,
  super::specs_049::ABI_5390ce80f1f3,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x89, 0x43, 0x20, 0x48, 0x8d, 0xbb],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_eca62b3e1f18: BindingEntry = BindingEntry::new(
  super::specs_049::ID_eca62b3e1f18,
  super::specs_049::ABI_eca62b3e1f18,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x85, 0xc9, 0x74, 0x3d, 0xb8, 0x00, 0x00, 0x00, 0x00, 0x66, 0x39, 0x41, 0x40, 0x72, 0x2c, 0x48, 0x8b,
        0x89, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xc9, 0x74, 0x20, 0x0f, 0xb6, 0x81, 0x00, 0x00, 0x00, 0x00, 0x24,
        0x05, 0x3c, 0x05, 0x75, 0x13, 0x80, 0xb9, 0x00, 0x00, 0x00, 0x00, 0x00, 0x75, 0x0a, 0x48, 0x8b, 0x41, 0x18,
        0x80, 0x78, 0x10, 0x15
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_24e4b7e644d1: BindingEntry = BindingEntry::new(
  super::specs_049::ID_24e4b7e644d1,
  super::specs_049::ABI_24e4b7e644d1,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x8d, 0x4f, 0x30],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6e3f853154d7: BindingEntry = BindingEntry::new(
  super::specs_049::ID_6e3f853154d7,
  super::specs_049::ABI_6e3f853154d7,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0xe8, 0x33, 0xc0],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_cb10cdf9e013: BindingEntry = BindingEntry::new(
  super::specs_049::ID_cb10cdf9e013,
  super::specs_049::ABI_cb10cdf9e013,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x0e, 0xba, 0x00, 0x00, 0x00, 0x00, 0x48, 0x89, 0x46, 0x60
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2131afc4ec1c: BindingEntry = BindingEntry::new(
  super::specs_049::ID_2131afc4ec1c,
  super::specs_049::ABI_2131afc4ec1c,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x8d, 0x56, 0x03, 0x4a, 0x89, 0x84, 0x2e
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8497b7ac7560: BindingEntry = BindingEntry::new(
  super::specs_049::ID_8497b7ac7560,
  super::specs_049::ABI_8497b7ac7560,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x45, 0x0f, 0xb6, 0xef],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ee1f6bf582ba: BindingEntry = BindingEntry::new(
  super::specs_049::ID_ee1f6bf582ba,
  super::specs_049::ABI_ee1f6bf582ba,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xba, 0xfb, 0x01, 0x00, 0x00, 0x48, 0x89, 0x83
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a3a46e28ac26: BindingEntry = BindingEntry::new(
  super::specs_049::ID_a3a46e28ac26,
  super::specs_049::ABI_a3a46e28ac26,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x4c, 0x3d, 0x80],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_88497bb446e5: BindingEntry = BindingEntry::new(
  super::specs_049::ID_88497bb446e5,
  super::specs_049::ABI_88497bb446e5,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x89, 0x07, 0x48, 0x8b, 0xf8, 0x48, 0x85, 0xc0
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_894120081114: BindingEntry = BindingEntry::new(
  super::specs_049::ID_894120081114,
  super::specs_049::ABI_894120081114,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8d, 0x55, 0x0d, 0x48, 0x89, 0x83],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7a08690ef77c: BindingEntry = BindingEntry::new(
  super::specs_049::ID_7a08690ef77c,
  super::specs_049::ABI_7a08690ef77c,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x8d, 0x57, 0x1b],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0dfc3d612af5: BindingEntry = BindingEntry::new(
  super::specs_049::ID_0dfc3d612af5,
  super::specs_049::ABI_0dfc3d612af5,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x89, 0x86, 0x00, 0x00, 0x00, 0x00, 0x45, 0x33, 0xc9
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2bf66e190488: BindingEntry = BindingEntry::new(
  super::specs_049::ID_2bf66e190488,
  super::specs_049::ABI_2bf66e190488,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xb4, 0x24, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xfd
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e740e8688880: BindingEntry = BindingEntry::new(
  super::specs_049::ID_e740e8688880,
  super::specs_049::ABI_e740e8688880,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8d, 0x0c, 0xbf, 0x03, 0xc9],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a93ac45fc5d3: BindingEntry = BindingEntry::new(
  super::specs_049::ID_a93ac45fc5d3,
  super::specs_049::ABI_a93ac45fc5d3,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x54, 0xfb, 0x04],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_49d70e6bd11f: BindingEntry = BindingEntry::new(
  super::specs_049::ID_49d70e6bd11f,
  super::specs_049::ABI_49d70e6bd11f,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xb2, 0x01, 0x48, 0x89, 0x47, 0x08],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f998ef0db1fa: BindingEntry = BindingEntry::new(
  super::specs_049::ID_f998ef0db1fa,
  super::specs_049::ABI_f998ef0db1fa,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x45, 0x6b, 0xe7],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_693f7cae9921: BindingEntry = BindingEntry::new(
  super::specs_049::ID_693f7cae9921,
  super::specs_049::ABI_693f7cae9921,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x45, 0x39, 0xb7],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_224259b603ab: BindingEntry = BindingEntry::new(
  super::specs_049::ID_224259b603ab,
  super::specs_049::ABI_224259b603ab,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x5c, 0x24, 0x2c],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f3ea0027218c: BindingEntry = BindingEntry::new(
  super::specs_049::ID_f3ea0027218c,
  super::specs_049::ABI_f3ea0027218c,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x63, 0xdf],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_26f733a5741a: BindingEntry = BindingEntry::new(
  super::specs_049::ID_26f733a5741a,
  super::specs_049::ABI_26f733a5741a,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x66, 0x03, 0x85],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3fe274032e4b: BindingEntry = BindingEntry::new(
  super::specs_049::ID_3fe274032e4b,
  super::specs_049::ABI_3fe274032e4b,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x85, 0xc9, 0x74, 0x0b, 0x8b, 0x41, 0x44],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0eb719b2e50d: BindingEntry = BindingEntry::new(
  super::specs_049::ID_0eb719b2e50d,
  super::specs_049::ABI_0eb719b2e50d,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x8b, 0xfc, 0x4c, 0x8d, 0xb5],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f98d5760b2a5: BindingEntry = BindingEntry::new(
  super::specs_049::ID_f98d5760b2a5,
  super::specs_049::ABI_f98d5760b2a5,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x4d, 0x00, 0x0f, 0xb7, 0xc0],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_30a327b2853a: BindingEntry = BindingEntry::new(
  super::specs_049::ID_30a327b2853a,
  super::specs_049::ABI_30a327b2853a,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x00, 0x0f, 0x57, 0xc0, 0xf3, 0x0f, 0x59, 0xc6
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a5ec451180fa: BindingEntry = BindingEntry::new(
  super::specs_049::ID_a5ec451180fa,
  super::specs_049::ABI_a5ec451180fa,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x0f, 0x28, 0x8c, 0x24, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x9f
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0ef665373060: BindingEntry = BindingEntry::new(
  super::specs_049::ID_0ef665373060,
  super::specs_049::ABI_0ef665373060,
  super::layouts_023::Layout_b7eaf5007eb6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x85, 0xc9, 0x74, 0x0b, 0x8b, 0x41, 0x4c],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);
