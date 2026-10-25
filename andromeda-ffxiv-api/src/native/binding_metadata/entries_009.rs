#![allow(non_upper_case_globals)]

use crate::native::support::{
  BindingEntry, BindingRoute, DirectRoute, RelativeFollow, Signature, StaticIndirection, StaticRoute, TargetDomain,
  VirtualRoute
};

pub static ENTRY_6a84a77949c9: BindingEntry = BindingEntry::new(
  super::specs_018::ID_6a84a77949c9,
  super::specs_018::ABI_6a84a77949c9,
  super::layouts_007::Layout_6eeb916833e4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xe8, 0x48, 0x85, 0xc0, 0x74, 0x00, 0x41, 0x8b, 0xd5
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1998b5c4788e: BindingEntry = BindingEntry::new(
  super::specs_018::ID_1998b5c4788e,
  super::specs_018::ABI_1998b5c4788e,
  super::layouts_007::Layout_6eeb916833e4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8b, 0x56, 0x08, 0x8b, 0xcb],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c3aeb7692a7c: BindingEntry = BindingEntry::new(
  super::specs_018::ID_c3aeb7692a7c,
  super::specs_018::ABI_c3aeb7692a7c,
  super::layouts_007::Layout_6eeb916833e4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x89, 0x7c, 0x24, 0x00, 0x48, 0x8b, 0xf0],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0c96947f288a: BindingEntry = BindingEntry::new(
  super::specs_018::ID_0c96947f288a,
  super::specs_018::ABI_0c96947f288a,
  super::layouts_007::Layout_6eeb916833e4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xe8, 0x48, 0x85, 0xc0, 0x74, 0x00, 0x8b, 0xd7, 0x49, 0x8b, 0xcd
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a3d6f603c638: BindingEntry = BindingEntry::new(
  super::specs_018::ID_a3d6f603c638,
  super::specs_018::ABI_a3d6f603c638,
  super::layouts_007::Layout_6eeb916833e4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0x5c, 0x24, 0x00, 0xeb],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_01157e28a167: BindingEntry = BindingEntry::new(
  super::specs_018::ID_01157e28a167,
  super::specs_018::ABI_01157e28a167,
  super::layouts_007::Layout_6eeb916833e4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x0f, 0xb6, 0x45, 0x0f],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_adb5e334a12a: BindingEntry = BindingEntry::new(
  super::specs_018::ID_adb5e334a12a,
  super::specs_018::ABI_adb5e334a12a,
  super::layouts_007::Layout_6eeb916833e4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb7, 0xc6, 0xff, 0xc5],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_67e760bbe854: BindingEntry = BindingEntry::new(
  super::specs_018::ID_67e760bbe854,
  super::specs_018::ABI_67e760bbe854,
  super::layouts_007::Layout_6eeb916833e4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0x54, 0x24, 0x00, 0xff, 0xc3],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3a9a6735079c: BindingEntry = BindingEntry::new(
  super::specs_018::ID_3a9a6735079c,
  super::specs_018::ABI_3a9a6735079c,
  super::layouts_007::Layout_6eeb916833e4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xff, 0xc3, 0x41, 0x3b, 0xde, 0x72, 0x00, 0xff, 0xc6
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d4c669fbe0ea: BindingEntry = BindingEntry::new(
  super::specs_018::ID_d4c669fbe0ea,
  super::specs_018::ABI_d4c669fbe0ea,
  super::layouts_007::Layout_5c88a92beb9a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x7f, 0x00, 0x48, 0x83, 0xeb, 0x00, 0x75, 0x00, 0x48, 0x8b, 0x45
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ced5616fcf4b: BindingEntry = BindingEntry::new(
  super::specs_018::ID_ced5616fcf4b,
  super::specs_018::ABI_ced5616fcf4b,
  super::layouts_007::Layout_5c88a92beb9a,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x38, 0x1d, 0x00, 0x00, 0x00, 0x00, 0xf3, 0x0f, 0x10, 0x3d],
      &[0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[2u16] }),
    indirection: StaticIndirection::Address,
    length: 1424u64
  })
);

pub static ENTRY_daa82067c88f: BindingEntry = BindingEntry::new(
  super::specs_018::ID_daa82067c88f,
  super::specs_018::ABI_daa82067c88f,
  super::layouts_007::Layout_5c88a92beb9a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x2f, 0xc6, 0x76, 0x00, 0x48, 0x8b, 0xce
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2bf390976f9a: BindingEntry = BindingEntry::new(
  super::specs_018::ID_2bf390976f9a,
  super::specs_018::ABI_2bf390976f9a,
  super::layouts_007::Layout_5c88a92beb9a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xf3, 0x0f, 0x5e, 0xf0, 0xf3, 0x0f, 0x11, 0x43
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1f79d621619c: BindingEntry = BindingEntry::new(
  super::specs_018::ID_1f79d621619c,
  super::specs_018::ABI_1f79d621619c,
  super::layouts_007::Layout_5c88a92beb9a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x00, 0x0f, 0x29, 0x74,
        0x24, 0x00, 0x48, 0x8b, 0xfa, 0x48, 0x8b, 0xd9
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a3f3a0682c58: BindingEntry = BindingEntry::new(
  super::specs_018::ID_a3f3a0682c58,
  super::specs_018::ABI_a3f3a0682c58,
  super::layouts_007::Layout_5c88a92beb9a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x03, 0x48, 0x8b, 0xcb, 0xff, 0xc6
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d511f8de78f0: BindingEntry = BindingEntry::new(
  super::specs_018::ID_d511f8de78f0,
  super::specs_018::ABI_d511f8de78f0,
  super::layouts_007::Layout_8c079ca85a91,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x6c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x48, 0x89, 0x7c,
        0x24, 0x00, 0x41, 0x56, 0x48, 0x83, 0xec, 0x00, 0x00, 0x00, 0x00, 0x33, 0xed, 0x4c, 0x8b, 0xf2
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0243f6aab985: BindingEntry = BindingEntry::new(
  super::specs_018::ID_0243f6aab985,
  super::specs_018::ABI_0243f6aab985,
  super::layouts_007::Layout_8c079ca85a91,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x00, 0x48, 0x8b, 0x3a, 0x48, 0x8b, 0x5f
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9758da971ee9: BindingEntry = BindingEntry::new(
  super::specs_018::ID_9758da971ee9,
  super::specs_018::ABI_9758da971ee9,
  super::layouts_007::Layout_68a04cfdf451,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f46fe42f7d5a: BindingEntry = BindingEntry::new(
  super::specs_018::ID_f46fe42f7d5a,
  super::specs_018::ABI_f46fe42f7d5a,
  super::layouts_007::Layout_68a04cfdf451,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x74, 0x24, 0x00, 0x4c, 0x8b, 0xe8
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3b5f7a06cb05: BindingEntry = BindingEntry::new(
  super::specs_018::ID_3b5f7a06cb05,
  super::specs_018::ABI_3b5f7a06cb05,
  super::layouts_007::Layout_68a04cfdf451,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5376ce1df5b7: BindingEntry = BindingEntry::new(
  super::specs_018::ID_5376ce1df5b7,
  super::specs_018::ABI_5376ce1df5b7,
  super::layouts_007::Layout_68a04cfdf451,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x00, 0x48, 0x8d, 0x05, 0x00, 0x00, 0x00, 0x00, 0x48,
        0x8b, 0xd9, 0x48, 0x89, 0x01, 0x48, 0x81, 0xc1, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48,
        0x8b, 0x93
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b93596e247c1: BindingEntry = BindingEntry::new(
  super::specs_018::ID_b93596e247c1,
  super::specs_018::ABI_b93596e247c1,
  super::layouts_007::Layout_68a04cfdf451,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x77, 0x00, 0x48, 0x8d, 0x8e],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_16214e0e4f1e: BindingEntry = BindingEntry::new(
  super::specs_018::ID_16214e0e4f1e,
  super::specs_018::ABI_16214e0e4f1e,
  super::layouts_007::Layout_68a04cfdf451,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x0f, 0xb6, 0x44, 0x24, 0x00, 0x41, 0x89, 0x45
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_cf98e41a19c0: BindingEntry = BindingEntry::new(
  super::specs_018::ID_cf98e41a19c0,
  super::specs_018::ABI_cf98e41a19c0,
  super::layouts_007::Layout_68a04cfdf451,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x55, 0x53, 0x56, 0x41, 0x57, 0x48, 0x8d, 0xac, 0x24, 0x00, 0x00, 0x00, 0x00, 0x48, 0x81, 0xec, 0x00,
        0x00, 0x00, 0x00, 0x44, 0x0f, 0x29, 0x94, 0x24
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00,
        0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_04c5cc4b6d86: BindingEntry = BindingEntry::new(
  super::specs_018::ID_04c5cc4b6d86,
  super::specs_018::ABI_04c5cc4b6d86,
  super::layouts_007::Layout_68a04cfdf451,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x55, 0x57, 0x41, 0x54, 0x41, 0x56, 0x48, 0x83, 0xec, 0x00, 0x4c, 0x89, 0xac, 0x24
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_327fe0cfcee8: BindingEntry = BindingEntry::new(
  super::specs_018::ID_327fe0cfcee8,
  super::specs_018::ABI_327fe0cfcee8,
  super::layouts_007::Layout_77b0693f9ed7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd8, 0x48, 0x89, 0x5c, 0x24],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ab92365d8814: BindingEntry = BindingEntry::new(
  super::specs_018::ID_ab92365d8814,
  super::specs_018::ABI_ab92365d8814,
  super::layouts_007::Layout_034ea0521e03,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x83, 0xec, 0x00, 0xb2, 0x00, 0x48, 0x8b, 0xd9, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d,
        0x05, 0x00, 0x00, 0x00, 0x00, 0x48, 0x89, 0x03, 0xb8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x28, 0x05
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff,
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2b003dfd3f2a: BindingEntry = BindingEntry::new(
  super::specs_018::ID_2b003dfd3f2a,
  super::specs_018::ABI_2b003dfd3f2a,
  super::layouts_007::Layout_238450d7b14a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x83, 0xec, 0x00, 0xb2, 0x00, 0x48, 0x8b, 0xd9, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d,
        0x05, 0x00, 0x00, 0x00, 0x00, 0x48, 0x89, 0x03, 0xb8, 0x00, 0x00, 0x00, 0x00, 0x66, 0x89, 0x83
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff,
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d0b87251d8e5: BindingEntry = BindingEntry::new(
  super::specs_018::ID_d0b87251d8e5,
  super::specs_018::ABI_d0b87251d8e5,
  super::layouts_007::Layout_1adbd5704661,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x83, 0xec, 0x00, 0xb2, 0x00, 0x48, 0x8b, 0xd9, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xc9
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_14d878abd843: BindingEntry = BindingEntry::new(
  super::specs_018::ID_14d878abd843,
  super::specs_018::ABI_14d878abd843,
  super::layouts_007::Layout_27f4a306113c,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x83, 0xec, 0x00, 0xb2, 0x00, 0x48, 0x8b, 0xd9, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d,
        0x05, 0x00, 0x00, 0x00, 0x00, 0xba
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff,
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d3a033d1682f: BindingEntry = BindingEntry::new(
  super::specs_018::ID_d3a033d1682f,
  super::specs_018::ABI_d3a033d1682f,
  super::layouts_007::Layout_b65cbc3dca25,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xf0, 0xeb, 0x00, 0x33, 0xf6, 0xf3, 0x0f, 0x10, 0x44, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_35b17aa5f432: BindingEntry = BindingEntry::new(
  super::specs_018::ID_35b17aa5f432,
  super::specs_018::ABI_35b17aa5f432,
  super::layouts_007::Layout_abff872a3412,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f03c66878419: BindingEntry = BindingEntry::new(
  super::specs_018::ID_f03c66878419,
  super::specs_018::ABI_f03c66878419,
  super::layouts_007::Layout_abff872a3412,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f08b9a0454ac: BindingEntry = BindingEntry::new(
  super::specs_018::ID_f08b9a0454ac,
  super::specs_018::ABI_f08b9a0454ac,
  super::layouts_007::Layout_abff872a3412,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x00, 0xf3, 0x0f, 0x10, 0x44, 0x24, 0x00, 0xb0, 0x00, 0xf3,
        0x0f, 0x10, 0x4c, 0x24, 0x00, 0xf3, 0x0f, 0x11, 0x43
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0xff,
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_af8fbf481318: BindingEntry = BindingEntry::new(
  super::specs_018::ID_af8fbf481318,
  super::specs_018::ABI_af8fbf481318,
  super::layouts_007::Layout_243b7eeb1557,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xf0, 0x48, 0x8b, 0x57],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c0bdedee29a4: BindingEntry = BindingEntry::new(
  super::specs_018::ID_c0bdedee29a4,
  super::specs_018::ABI_c0bdedee29a4,
  super::layouts_007::Layout_445e614d38b5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xf0, 0xeb, 0x00, 0x33, 0xf6, 0xf3, 0x0f, 0x10, 0x84, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c36c0f1ccec7: BindingEntry = BindingEntry::new(
  super::specs_018::ID_c36c0f1ccec7,
  super::specs_018::ABI_c36c0f1ccec7,
  super::layouts_007::Layout_9f0b1a155753,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0xc4, 0x48, 0x89, 0x58, 0x00, 0x55, 0x56, 0x41, 0x56, 0x48, 0x8d, 0x68, 0x00, 0x48, 0x81, 0xec,
        0x00, 0x00, 0x00, 0x00, 0x0f, 0x29, 0x78
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f35531e0bdb4: BindingEntry = BindingEntry::new(
  super::specs_018::ID_f35531e0bdb4,
  super::specs_018::ABI_f35531e0bdb4,
  super::layouts_007::Layout_0772d85826d5,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x81, 0x70, 0x44, 0x00, 0x00, 0xc1, 0xe8, 0x08, 0xa8, 0x01,
        0x0f, 0x85
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 18624u64
  })
);

pub static ENTRY_fbf300b8dc9f: BindingEntry = BindingEntry::new(
  super::specs_018::ID_fbf300b8dc9f,
  super::specs_018::ABI_fbf300b8dc9f,
  super::layouts_007::Layout_1b0d9bd0355d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 5u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_23889f21cc53: BindingEntry = BindingEntry::new(
  super::specs_018::ID_23889f21cc53,
  super::specs_018::ABI_23889f21cc53,
  super::layouts_007::Layout_1b0d9bd0355d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_46ada289c6e4: BindingEntry = BindingEntry::new(
  super::specs_018::ID_46ada289c6e4,
  super::specs_018::ABI_46ada289c6e4,
  super::layouts_007::Layout_1b0d9bd0355d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4132fa113851: BindingEntry = BindingEntry::new(
  super::specs_018::ID_4132fa113851,
  super::specs_018::ABI_4132fa113851,
  super::layouts_007::Layout_0db3e1d05932,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0x44, 0xd0, 0x10, 0x4d, 0x85, 0xc0, 0x74, 0x00, 0x49,
        0x83, 0xb8, 0xb0, 0x00, 0x00, 0x00, 0x00, 0x74, 0x00, 0xf6, 0x81, 0x98, 0x00, 0x00, 0x00, 0x08, 0x74, 0x00,
        0x80, 0xb9, 0x8e, 0x00, 0x00, 0x00, 0x00, 0x76, 0x00, 0x48, 0x83, 0x79, 0x38, 0x00
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 208u64
  })
);

pub static ENTRY_d2d11561fa3a: BindingEntry = BindingEntry::new(
  super::specs_018::ID_d2d11561fa3a,
  super::specs_018::ABI_d2d11561fa3a,
  super::layouts_008::Layout_ec10d302daaf,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x8b, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x44, 0x2b],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 88u64
  })
);

pub static ENTRY_de3f0502f54c: BindingEntry = BindingEntry::new(
  super::specs_018::ID_de3f0502f54c,
  super::specs_018::ABI_de3f0502f54c,
  super::layouts_008::Layout_ff374d655755,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_92529a1195e1: BindingEntry = BindingEntry::new(
  super::specs_018::ID_92529a1195e1,
  super::specs_018::ABI_92529a1195e1,
  super::layouts_008::Layout_ff374d655755,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3274c71b1191: BindingEntry = BindingEntry::new(
  super::specs_018::ID_3274c71b1191,
  super::specs_018::ABI_3274c71b1191,
  super::layouts_008::Layout_ff374d655755,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_024ac1d59f1b: BindingEntry = BindingEntry::new(
  super::specs_018::ID_024ac1d59f1b,
  super::specs_018::ABI_024ac1d59f1b,
  super::layouts_008::Layout_ff374d655755,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_68ca36df764c: BindingEntry = BindingEntry::new(
  super::specs_018::ID_68ca36df764c,
  super::specs_018::ABI_68ca36df764c,
  super::layouts_008::Layout_81cf249bad9e,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0x8b, 0x00, 0x00, 0x00, 0x00, 0x88, 0x48
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 216u64
  })
);

pub static ENTRY_5c3e82f20871: BindingEntry = BindingEntry::new(
  super::specs_018::ID_5c3e82f20871,
  super::specs_018::ABI_5c3e82f20871,
  super::layouts_008::Layout_c80c4dd04695,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x29, 0x48, 0x8b, 0x13],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2913f06f02ab: BindingEntry = BindingEntry::new(
  super::specs_018::ID_2913f06f02ab,
  super::specs_018::ABI_2913f06f02ab,
  super::layouts_008::Layout_9af5c251b7b3,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x40, 0x38, 0x75, 0x00, 0x74, 0x00, 0x8b, 0x45
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8308708c878f: BindingEntry = BindingEntry::new(
  super::specs_019::ID_8308708c878f,
  super::specs_019::ABI_8308708c878f,
  super::layouts_008::Layout_b09bf894cb50,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x98, 0x00, 0x00, 0x00, 0x00, 0x48, 0x89, 0x05, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00,
        0x00
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00,
        0x00
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[10u16] }),
    indirection: StaticIndirection::Pointer,
    length: 400u64
  })
);

pub static ENTRY_2154bbbb478c: BindingEntry = BindingEntry::new(
  super::specs_019::ID_2154bbbb478c,
  super::specs_019::ABI_2154bbbb478c,
  super::layouts_008::Layout_20fcd3e65bea,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x4f, 0x00, 0x48, 0x8b, 0xd0, 0xff, 0xd3
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3406fd02f105: BindingEntry = BindingEntry::new(
  super::specs_019::ID_3406fd02f105,
  super::specs_019::ABI_3406fd02f105,
  super::layouts_008::Layout_20fcd3e65bea,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x44, 0x8b, 0x86],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 1856u64
  })
);

pub static ENTRY_97e5954a02c7: BindingEntry = BindingEntry::new(
  super::specs_019::ID_97e5954a02c7,
  super::specs_019::ABI_97e5954a02c7,
  super::layouts_008::Layout_524da16846a5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x18, 0x55, 0x48, 0x83, 0xec, 0x30, 0x48, 0x8b, 0xe9
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7c05c0505fbc: BindingEntry = BindingEntry::new(
  super::specs_019::ID_7c05c0505fbc,
  super::specs_019::ABI_7c05c0505fbc,
  super::layouts_008::Layout_524da16846a5,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x89, 0x35, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x3d, 0x00, 0x00, 0x00, 0x00, 0x83, 0xfe, 0x01
      ],
      &[
        0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[2u16] }),
    indirection: StaticIndirection::Address,
    length: 256u64
  })
);

pub static ENTRY_2c384023bb61: BindingEntry = BindingEntry::new(
  super::specs_019::ID_2c384023bb61,
  super::specs_019::ABI_2c384023bb61,
  super::layouts_008::Layout_524da16846a5,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x89, 0x35, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x3d, 0x00, 0x00, 0x00, 0x00, 0x83, 0xfe, 0x01
      ],
      &[
        0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[9u16] }),
    indirection: StaticIndirection::Address,
    length: 256u64
  })
);

pub static ENTRY_6a3f77a9ee59: BindingEntry = BindingEntry::new(
  super::specs_019::ID_6a3f77a9ee59,
  super::specs_019::ABI_6a3f77a9ee59,
  super::layouts_008::Layout_524da16846a5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x6c, 0x24, 0x58
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_66bd2545de5d: BindingEntry = BindingEntry::new(
  super::specs_019::ID_66bd2545de5d,
  super::specs_019::ABI_66bd2545de5d,
  super::layouts_008::Layout_a772009ee65f,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x8b, 0xff
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_61986d980499: BindingEntry = BindingEntry::new(
  super::specs_019::ID_61986d980499,
  super::specs_019::ABI_61986d980499,
  super::layouts_008::Layout_51128a7a3b67,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x55, 0x41, 0x54, 0x48, 0x83, 0xec, 0x20, 0x8b, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0xe2,
        0x65, 0x48, 0x8b, 0x04, 0x25, 0x00, 0x00, 0x00, 0x00, 0xbd, 0x98, 0x02, 0x00, 0x00
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b8ce227b1a70: BindingEntry = BindingEntry::new(
  super::specs_019::ID_b8ce227b1a70,
  super::specs_019::ABI_b8ce227b1a70,
  super::layouts_008::Layout_51128a7a3b67,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd9, 0xf3, 0x0f, 0x11, 0x88, 0xf0, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 256u64
  })
);

pub static ENTRY_4eefebb21879: BindingEntry = BindingEntry::new(
  super::specs_019::ID_4eefebb21879,
  super::specs_019::ABI_4eefebb21879,
  super::layouts_008::Layout_51128a7a3b67,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x08, 0x48, 0x89, 0x74, 0x24, 0x10, 0x57, 0x48, 0x83, 0xec, 0x20, 0x48, 0x8b, 0x05,
        0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd9, 0xf3, 0x0f, 0x11, 0x88, 0xf0, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a504e1919c15: BindingEntry = BindingEntry::new(
  super::specs_019::ID_a504e1919c15,
  super::specs_019::ABI_a504e1919c15,
  super::layouts_008::Layout_ebb680878cc4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x83, 0xec, 0x38, 0x48, 0x8b, 0x41, 0x30, 0x4c, 0x8b, 0xd2],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6a9118e12283: BindingEntry = BindingEntry::new(
  super::specs_019::ID_6a9118e12283,
  super::specs_019::ABI_6a9118e12283,
  super::layouts_008::Layout_8439f03fc84d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x83, 0xec, 0x38, 0x48, 0x8b, 0x41, 0x20, 0x0f, 0x57, 0xdb],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ef5bfded312a: BindingEntry = BindingEntry::new(
  super::specs_019::ID_ef5bfded312a,
  super::specs_019::ABI_ef5bfded312a,
  super::layouts_008::Layout_6985af381673,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x83, 0xec, 0x38, 0x48, 0x8b, 0x41, 0x28, 0x4c, 0x8b, 0xd2],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b2761219a6e3: BindingEntry = BindingEntry::new(
  super::specs_019::ID_b2761219a6e3,
  super::specs_019::ABI_b2761219a6e3,
  super::layouts_008::Layout_e4b0ec44a0d1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd3, 0xe8, 0x00, 0x00,
        0x00, 0x00, 0x48, 0x8b, 0xcb, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x4c, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00,
        0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c0925a2eefa7: BindingEntry = BindingEntry::new(
  super::specs_019::ID_c0925a2eefa7,
  super::specs_019::ABI_c0925a2eefa7,
  super::layouts_008::Layout_155a4ee447e9,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x07, 0x41, 0x0f, 0xb6, 0xd6],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c83fd479edec: BindingEntry = BindingEntry::new(
  super::specs_019::ID_c83fd479edec,
  super::specs_019::ABI_c83fd479edec,
  super::layouts_008::Layout_b0739c327b59,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0xe0, 0x4c, 0x8b, 0xfb],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_95edb80877a9: BindingEntry = BindingEntry::new(
  super::specs_019::ID_95edb80877a9,
  super::specs_019::ABI_95edb80877a9,
  super::layouts_008::Layout_b0739c327b59,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x28, 0xc7, 0x0f, 0x28, 0xce],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_00d450d7f64c: BindingEntry = BindingEntry::new(
  super::specs_019::ID_00d450d7f64c,
  super::specs_019::ABI_00d450d7f64c,
  super::layouts_008::Layout_76b97c0166bd,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x48, 0x83, 0xc1, 0x10, 0x48, 0xc7, 0x40, 0x00, 0x00, 0x00, 0x00,
        0x00
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00,
        0x00
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 304u64
  })
);

pub static ENTRY_09471c71c8aa: BindingEntry = BindingEntry::new(
  super::specs_019::ID_09471c71c8aa,
  super::specs_019::ABI_09471c71c8aa,
  super::layouts_008::Layout_b6fed7db79d9,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x4f, 0x08, 0x48, 0x8b, 0xd0, 0x4c, 0x8b, 0x01
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5ae5e126819b: BindingEntry = BindingEntry::new(
  super::specs_019::ID_5ae5e126819b,
  super::specs_019::ABI_5ae5e126819b,
  super::layouts_008::Layout_b6fed7db79d9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 101u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_da23291b08d3: BindingEntry = BindingEntry::new(
  super::specs_019::ID_da23291b08d3,
  super::specs_019::ABI_da23291b08d3,
  super::layouts_008::Layout_b6fed7db79d9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 102u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6adb9b363fac: BindingEntry = BindingEntry::new(
  super::specs_019::ID_6adb9b363fac,
  super::specs_019::ABI_6adb9b363fac,
  super::layouts_008::Layout_b6fed7db79d9,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x40, 0xf6, 0xc7, 0x01, 0x74, 0x3a, 0x40, 0xf6, 0xc7, 0x04, 0x75, 0x27, 0x48,
        0x85, 0xdb, 0x74, 0x2f, 0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd3, 0x48, 0x8b, 0x48, 0x30
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0a5aeee6d415: BindingEntry = BindingEntry::new(
  super::specs_019::ID_0a5aeee6d415,
  super::specs_019::ABI_0a5aeee6d415,
  super::layouts_008::Layout_b6fed7db79d9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 95u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a2778e577ba4: BindingEntry = BindingEntry::new(
  super::specs_019::ID_a2778e577ba4,
  super::specs_019::ABI_a2778e577ba4,
  super::layouts_008::Layout_b6fed7db79d9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 71u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c3f029bbbce1: BindingEntry = BindingEntry::new(
  super::specs_019::ID_c3f029bbbce1,
  super::specs_019::ABI_c3f029bbbce1,
  super::layouts_008::Layout_b6fed7db79d9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 72u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4c1716b46852: BindingEntry = BindingEntry::new(
  super::specs_019::ID_4c1716b46852,
  super::specs_019::ABI_4c1716b46852,
  super::layouts_008::Layout_b6fed7db79d9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 108u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_411d6f98730e: BindingEntry = BindingEntry::new(
  super::specs_019::ID_411d6f98730e,
  super::specs_019::ABI_411d6f98730e,
  super::layouts_008::Layout_b6fed7db79d9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 56u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8256ed90a125: BindingEntry = BindingEntry::new(
  super::specs_019::ID_8256ed90a125,
  super::specs_019::ABI_8256ed90a125,
  super::layouts_008::Layout_b6fed7db79d9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 64u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ba05a687cc8c: BindingEntry = BindingEntry::new(
  super::specs_019::ID_ba05a687cc8c,
  super::specs_019::ABI_ba05a687cc8c,
  super::layouts_008::Layout_b6fed7db79d9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 63u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6130f79ab847: BindingEntry = BindingEntry::new(
  super::specs_019::ID_6130f79ab847,
  super::specs_019::ABI_6130f79ab847,
  super::layouts_008::Layout_b6fed7db79d9,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x39, 0xbb, 0x00, 0x00, 0x00, 0x00, 0x75, 0x08, 0x48, 0x8b, 0xcb
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_64272c063730: BindingEntry = BindingEntry::new(
  super::specs_019::ID_64272c063730,
  super::specs_019::ABI_64272c063730,
  super::layouts_008::Layout_b6fed7db79d9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 69u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_94722321d3ab: BindingEntry = BindingEntry::new(
  super::specs_019::ID_94722321d3ab,
  super::specs_019::ABI_94722321d3ab,
  super::layouts_008::Layout_b6fed7db79d9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 110u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_878e5a5c0fae: BindingEntry = BindingEntry::new(
  super::specs_019::ID_878e5a5c0fae,
  super::specs_019::ABI_878e5a5c0fae,
  super::layouts_008::Layout_b6fed7db79d9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 109u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_68395dcb1aa0: BindingEntry = BindingEntry::new(
  super::specs_019::ID_68395dcb1aa0,
  super::specs_019::ABI_68395dcb1aa0,
  super::layouts_008::Layout_b6fed7db79d9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 70u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_565d224e3386: BindingEntry = BindingEntry::new(
  super::specs_019::ID_565d224e3386,
  super::specs_019::ABI_565d224e3386,
  super::layouts_008::Layout_b6fed7db79d9,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x89, 0x54, 0x24, 0x00, 0x55, 0x56, 0x41, 0x56, 0x48, 0x81, 0xec],
      &[0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9af6a753ddfe: BindingEntry = BindingEntry::new(
  super::specs_019::ID_9af6a753ddfe,
  super::specs_019::ABI_9af6a753ddfe,
  super::layouts_008::Layout_24daf306b56a,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x83, 0xb9],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 1424u64
  })
);

pub static ENTRY_e55bf0928d8b: BindingEntry = BindingEntry::new(
  super::specs_019::ID_e55bf0928d8b,
  super::specs_019::ABI_e55bf0928d8b,
  super::layouts_008::Layout_a840e42b2aa8,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xf8, 0x48, 0x85, 0xc0, 0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x48,
        0x8d, 0x54, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7cf5f27aad4c: BindingEntry = BindingEntry::new(
  super::specs_019::ID_7cf5f27aad4c,
  super::specs_019::ABI_7cf5f27aad4c,
  super::layouts_008::Layout_a840e42b2aa8,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x41, 0x0f, 0x10, 0x0f
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_fd902fa2e7bf: BindingEntry = BindingEntry::new(
  super::specs_019::ID_fd902fa2e7bf,
  super::specs_019::ABI_fd902fa2e7bf,
  super::layouts_008::Layout_d3188ef52870,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 13u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_472be4f22334: BindingEntry = BindingEntry::new(
  super::specs_019::ID_472be4f22334,
  super::specs_019::ABI_472be4f22334,
  super::layouts_008::Layout_d3188ef52870,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 14u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1c62793ffc6c: BindingEntry = BindingEntry::new(
  super::specs_019::ID_1c62793ffc6c,
  super::specs_019::ABI_1c62793ffc6c,
  super::layouts_008::Layout_d3188ef52870,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 12u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c2e7152dca0b: BindingEntry = BindingEntry::new(
  super::specs_019::ID_c2e7152dca0b,
  super::specs_019::ABI_c2e7152dca0b,
  super::layouts_008::Layout_d3188ef52870,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 19u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a447845c9788: BindingEntry = BindingEntry::new(
  super::specs_019::ID_a447845c9788,
  super::specs_019::ABI_a447845c9788,
  super::layouts_008::Layout_d3188ef52870,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 18u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2993ef37b538: BindingEntry = BindingEntry::new(
  super::specs_019::ID_2993ef37b538,
  super::specs_019::ABI_2993ef37b538,
  super::layouts_008::Layout_d3188ef52870,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 17u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b643520fb326: BindingEntry = BindingEntry::new(
  super::specs_019::ID_b643520fb326,
  super::specs_019::ABI_b643520fb326,
  super::layouts_008::Layout_d3188ef52870,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 29u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_fb7ec22f6ce0: BindingEntry = BindingEntry::new(
  super::specs_019::ID_fb7ec22f6ce0,
  super::specs_019::ABI_fb7ec22f6ce0,
  super::layouts_008::Layout_d3188ef52870,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 27u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_919ec7978ff4: BindingEntry = BindingEntry::new(
  super::specs_019::ID_919ec7978ff4,
  super::specs_019::ABI_919ec7978ff4,
  super::layouts_008::Layout_d3188ef52870,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 21u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_af6bf982d76c: BindingEntry = BindingEntry::new(
  super::specs_019::ID_af6bf982d76c,
  super::specs_019::ABI_af6bf982d76c,
  super::layouts_008::Layout_d3188ef52870,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 15u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0246b38739b4: BindingEntry = BindingEntry::new(
  super::specs_019::ID_0246b38739b4,
  super::specs_019::ABI_0246b38739b4,
  super::layouts_008::Layout_d3188ef52870,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 16u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);
