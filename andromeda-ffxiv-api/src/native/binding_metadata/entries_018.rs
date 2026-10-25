#![allow(non_upper_case_globals)]

use crate::native::support::{
  BindingEntry, BindingRoute, DirectRoute, RelativeFollow, Signature, StaticIndirection, StaticRoute, TargetDomain,
  VirtualRoute
};

pub static ENTRY_abc4c22df1e7: BindingEntry = BindingEntry::new(
  super::specs_036::ID_abc4c22df1e7,
  super::specs_036::ABI_abc4c22df1e7,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0xb7, 0x01, 0x48, 0x63, 0x47, 0x48],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_cfcc2148ed59: BindingEntry = BindingEntry::new(
  super::specs_036::ID_cfcc2148ed59,
  super::specs_036::ABI_cfcc2148ed59,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb7, 0x47, 0x10, 0x41, 0xb9],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_16d81d5c4e2c: BindingEntry = BindingEntry::new(
  super::specs_036::ID_16d81d5c4e2c,
  super::specs_036::ABI_16d81d5c4e2c,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x00, 0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x8d, 0x4e
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2d152d2ff5bd: BindingEntry = BindingEntry::new(
  super::specs_036::ID_2d152d2ff5bd,
  super::specs_036::ABI_2d152d2ff5bd,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x00, 0x48, 0x8d, 0x4e, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb7,
        0x97
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_dbbebbeb02ea: BindingEntry = BindingEntry::new(
  super::specs_036::ID_dbbebbeb02ea,
  super::specs_036::ABI_dbbebbeb02ea,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x0f, 0xb7, 0x86, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb7, 0x96, 0x00, 0x00,
        0x00, 0x00, 0x48, 0x8b, 0x8e
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00,
        0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_76fe1d2ecae2: BindingEntry = BindingEntry::new(
  super::specs_036::ID_76fe1d2ecae2,
  super::specs_036::ABI_76fe1d2ecae2,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x4b, 0x18, 0x0f, 0xb6, 0x47, 0x29, 0xf3, 0x0f, 0x10, 0x35, 0x00,
        0x00, 0x00, 0x00, 0x48, 0x8b, 0x74, 0x24, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00,
        0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_78489ed2d5bf: BindingEntry = BindingEntry::new(
  super::specs_036::ID_78489ed2d5bf,
  super::specs_036::ABI_78489ed2d5bf,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x40, 0x84, 0xf6, 0x74, 0x4f, 0x48, 0x63, 0x83, 0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_06bb1051ceee: BindingEntry = BindingEntry::new(
  super::specs_036::ID_06bb1051ceee,
  super::specs_036::ABI_06bb1051ceee,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x0f, 0xb6, 0x4f, 0x00, 0x48, 0x8b, 0xcb, 0x44, 0x0f, 0xb6, 0x47, 0x00,
        0x0f, 0xb6, 0x57, 0x26, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x4b, 0x18, 0x0f, 0xb6, 0x47, 0x29, 0xf3,
        0x0f, 0x10, 0x35, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x74, 0x24, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00,
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bdc20e7f11a0: BindingEntry = BindingEntry::new(
  super::specs_036::ID_bdc20e7f11a0,
  super::specs_036::ABI_bdc20e7f11a0,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb7, 0x4f, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb7, 0x4f, 0x00,
        0x0f, 0x28, 0xf0, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x28, 0xc8, 0x0f, 0x28, 0xd6, 0x48, 0x8b, 0xcb, 0xe8,
        0x00, 0x00, 0x00, 0x00, 0x44, 0x0f, 0xb6, 0x4f, 0x00, 0x48, 0x8b, 0xcb, 0x44, 0x0f, 0xb6, 0x47, 0x00, 0x0f,
        0xb6, 0x57, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x4b, 0x00, 0x0f, 0xb6, 0x47, 0x00, 0xf3, 0x0f,
        0x10, 0x35, 0x00, 0x00, 0x00, 0x00, 0x88, 0x83
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00,
        0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff,
        0xff, 0xff, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff,
        0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e3d1117d8aa3: BindingEntry = BindingEntry::new(
  super::specs_036::ID_e3d1117d8aa3,
  super::specs_036::ABI_e3d1117d8aa3,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x40, 0x84, 0xff, 0x74, 0x00, 0x48, 0x63, 0x83
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_56f27d7aad5f: BindingEntry = BindingEntry::new(
  super::specs_036::ID_56f27d7aad5f,
  super::specs_036::ABI_56f27d7aad5f,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x40, 0x84, 0xed, 0x74, 0x00, 0x48, 0x63, 0x83
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_56309b4fc155: BindingEntry = BindingEntry::new(
  super::specs_036::ID_56309b4fc155,
  super::specs_036::ABI_56309b4fc155,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x43, 0x10, 0xc6, 0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b,
        0x4b, 0x10
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7551e7fec75e: BindingEntry = BindingEntry::new(
  super::specs_036::ID_7551e7fec75e,
  super::specs_036::ABI_7551e7fec75e,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xb2, 0x00, 0x48, 0x8b, 0xce, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x32, 0xc0
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ba484f49c845: BindingEntry = BindingEntry::new(
  super::specs_036::ID_ba484f49c845,
  super::specs_036::ABI_ba484f49c845,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xdf, 0xba, 0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b0d7a315341c: BindingEntry = BindingEntry::new(
  super::specs_036::ID_b0d7a315341c,
  super::specs_036::ABI_b0d7a315341c,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0x45, 0xa4],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b3d5112d06c7: BindingEntry = BindingEntry::new(
  super::specs_036::ID_b3d5112d06c7,
  super::specs_036::ABI_b3d5112d06c7,
  super::layouts_018::Layout_fc8b86e18514,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0a1d2f5f7a91: BindingEntry = BindingEntry::new(
  super::specs_036::ID_0a1d2f5f7a91,
  super::specs_036::ABI_0a1d2f5f7a91,
  super::layouts_018::Layout_1d6db4c903e6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xdb, 0x83, 0xe7],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c4aee7056c8a: BindingEntry = BindingEntry::new(
  super::specs_036::ID_c4aee7056c8a,
  super::specs_036::ABI_c4aee7056c8a,
  super::layouts_018::Layout_1d6db4c903e6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x6c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x41, 0x56, 0x48, 0x83, 0xec, 0x00, 0x45, 0x32,
        0xf6
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5cba4d1ab3f7: BindingEntry = BindingEntry::new(
  super::specs_036::ID_5cba4d1ab3f7,
  super::specs_036::ABI_5cba4d1ab3f7,
  super::layouts_018::Layout_1d6db4c903e6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0x81, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0xc1, 0x48, 0x3b, 0xc2
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4aa904b16e28: BindingEntry = BindingEntry::new(
  super::specs_036::ID_4aa904b16e28,
  super::specs_036::ABI_4aa904b16e28,
  super::layouts_018::Layout_1d6db4c903e6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xcf, 0xc6, 0x47, 0x00, 0x00, 0x48, 0x8b, 0x5c, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5259fb482f10: BindingEntry = BindingEntry::new(
  super::specs_036::ID_5259fb482f10,
  super::specs_036::ABI_5259fb482f10,
  super::layouts_018::Layout_1d6db4c903e6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x69, 0xc7],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e951820e054a: BindingEntry = BindingEntry::new(
  super::specs_036::ID_e951820e054a,
  super::specs_036::ABI_e951820e054a,
  super::layouts_018::Layout_1d6db4c903e6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0x81, 0x00, 0x00, 0x00, 0x00, 0x48, 0x3b, 0xc2, 0x75, 0x00, 0x48, 0x8b, 0x42
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bdf021066c53: BindingEntry = BindingEntry::new(
  super::specs_036::ID_bdf021066c53,
  super::specs_036::ABI_bdf021066c53,
  super::layouts_018::Layout_96b7d4f4fb62,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x83, 0xec, 0x20, 0x45, 0x33, 0xc9, 0x4c, 0x8d, 0x41, 0x56
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2d18aba23f28: BindingEntry = BindingEntry::new(
  super::specs_036::ID_2d18aba23f28,
  super::specs_036::ABI_2d18aba23f28,
  super::layouts_018::Layout_96b7d4f4fb62,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x83, 0x7b, 0x20, 0x00, 0x74, 0x18],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_79215854f13b: BindingEntry = BindingEntry::new(
  super::specs_036::ID_79215854f13b,
  super::specs_036::ABI_79215854f13b,
  super::layouts_018::Layout_96b7d4f4fb62,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x4c, 0x8b, 0xc1, 0x66, 0x85, 0xd2, 0x75, 0x07],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bcbc03ea2df8: BindingEntry = BindingEntry::new(
  super::specs_036::ID_bcbc03ea2df8,
  super::specs_036::ABI_bcbc03ea2df8,
  super::layouts_018::Layout_96b7d4f4fb62,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x83, 0xec, 0x28, 0x48, 0x89, 0x5c, 0x24, 0x00, 0x4c, 0x8d, 0x41, 0x4a
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d16012d92e20: BindingEntry = BindingEntry::new(
  super::specs_036::ID_d16012d92e20,
  super::specs_036::ABI_d16012d92e20,
  super::layouts_018::Layout_96b7d4f4fb62,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x83, 0xec, 0x28, 0x83, 0xfa, 0x14, 0x72, 0x07],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6f56870077ce: BindingEntry = BindingEntry::new(
  super::specs_036::ID_6f56870077ce,
  super::specs_036::ABI_6f56870077ce,
  super::layouts_018::Layout_96b7d4f4fb62,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x4c, 0x8b, 0xc9, 0x66, 0x85, 0xd2, 0x74, 0x4e],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_20b78a31babb: BindingEntry = BindingEntry::new(
  super::specs_036::ID_20b78a31babb,
  super::specs_036::ABI_20b78a31babb,
  super::layouts_018::Layout_96b7d4f4fb62,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x83, 0xec, 0x28, 0x83, 0xfa, 0x14, 0x73, 0x3d],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_04a1e50aa270: BindingEntry = BindingEntry::new(
  super::specs_036::ID_04a1e50aa270,
  super::specs_036::ABI_04a1e50aa270,
  super::layouts_018::Layout_a71b88495aeb,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8b, 0x4c, 0x24, 0x00, 0x0f, 0xb6, 0xe8, 0x00, 0x00, 0x00, 0xff, 0x50
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0898ca7c1ce9: BindingEntry = BindingEntry::new(
  super::specs_036::ID_0898ca7c1ce9,
  super::specs_036::ABI_0898ca7c1ce9,
  super::layouts_018::Layout_a71b88495aeb,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x8a, 0x00, 0x00, 0x00, 0x00, 0xe8
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f79399d91c04: BindingEntry = BindingEntry::new(
  super::specs_036::ID_f79399d91c04,
  super::specs_036::ABI_f79399d91c04,
  super::layouts_018::Layout_cc5c87fee1be,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x83, 0xec, 0x28, 0x33, 0xc0, 0x4c, 0x8d, 0x81],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_db17a9c415a9: BindingEntry = BindingEntry::new(
  super::specs_036::ID_db17a9c415a9,
  super::specs_036::ABI_db17a9c415a9,
  super::layouts_018::Layout_cc5c87fee1be,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xc9, 0x48, 0x2b, 0xd8],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2649fa754f9d: BindingEntry = BindingEntry::new(
  super::specs_036::ID_2649fa754f9d,
  super::specs_036::ABI_2649fa754f9d,
  super::layouts_018::Layout_cc5c87fee1be,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xd6, 0x0f, 0xb7, 0xd8],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ba7bdbd7e953: BindingEntry = BindingEntry::new(
  super::specs_036::ID_ba7bdbd7e953,
  super::specs_036::ABI_ba7bdbd7e953,
  super::layouts_018::Layout_cc5c87fee1be,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8d, 0x5d, 0x10],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_40ae59fb2ba9: BindingEntry = BindingEntry::new(
  super::specs_036::ID_40ae59fb2ba9,
  super::specs_036::ABI_40ae59fb2ba9,
  super::layouts_018::Layout_cc5c87fee1be,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x40, 0x57, 0x48, 0x83, 0xec, 0x20, 0x45, 0x33, 0xc9, 0x48, 0x8d, 0xb9],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3beed56baabe: BindingEntry = BindingEntry::new(
  super::specs_036::ID_3beed56baabe,
  super::specs_036::ABI_3beed56baabe,
  super::layouts_018::Layout_cc5c87fee1be,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(&[0x83, 0xfa, 0x09, 0x77, 0x1d], &[0xff, 0xff, 0xff, 0xff, 0xff])
      .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b080e3e0b286: BindingEntry = BindingEntry::new(
  super::specs_036::ID_b080e3e0b286,
  super::specs_036::ABI_b080e3e0b286,
  super::layouts_018::Layout_cc5c87fee1be,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x0f, 0xb7, 0xc3, 0x8b, 0xd6, 0x48, 0x8b, 0xcf
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b9544e60c1cb: BindingEntry = BindingEntry::new(
  super::specs_036::ID_b9544e60c1cb,
  super::specs_036::ABI_b9544e60c1cb,
  super::layouts_018::Layout_05b17d19d9f0,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_942767fcd690: BindingEntry = BindingEntry::new(
  super::specs_036::ID_942767fcd690,
  super::specs_036::ABI_942767fcd690,
  super::layouts_018::Layout_05b17d19d9f0,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_00fb7f9d1b4e: BindingEntry = BindingEntry::new(
  super::specs_036::ID_00fb7f9d1b4e,
  super::specs_036::ABI_00fb7f9d1b4e,
  super::layouts_018::Layout_05b17d19d9f0,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_46ca719cd905: BindingEntry = BindingEntry::new(
  super::specs_036::ID_46ca719cd905,
  super::specs_036::ABI_46ca719cd905,
  super::layouts_018::Layout_1e76ea4407a9,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x4c, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8d, 0x1d, 0x00, 0x00, 0x00, 0x00, 0x90
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 16u64
  })
);

pub static ENTRY_e1e5105828a0: BindingEntry = BindingEntry::new(
  super::specs_036::ID_e1e5105828a0,
  super::specs_036::ABI_e1e5105828a0,
  super::layouts_018::Layout_1e76ea4407a9,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xed, 0x44, 0x8b, 0xf8, 0x85, 0xc0, 0x0f, 0x84
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_26cba908bb13: BindingEntry = BindingEntry::new(
  super::specs_036::ID_26cba908bb13,
  super::specs_036::ABI_26cba908bb13,
  super::layouts_018::Layout_95a53e4561d8,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x8d, 0x7e, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xc9
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_fc1acb3b8f9d: BindingEntry = BindingEntry::new(
  super::specs_036::ID_fc1acb3b8f9d,
  super::specs_036::ABI_fc1acb3b8f9d,
  super::layouts_018::Layout_6e1cbbc39830,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x8d, 0x56, 0x00, 0x0f, 0xb6, 0xf0],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2c529cdf9b73: BindingEntry = BindingEntry::new(
  super::specs_036::ID_2c529cdf9b73,
  super::specs_036::ABI_2c529cdf9b73,
  super::layouts_018::Layout_6e1cbbc39830,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x45, 0x33, 0xe4, 0x83, 0xff],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6ce179af789f: BindingEntry = BindingEntry::new(
  super::specs_036::ID_6ce179af789f,
  super::specs_036::ABI_6ce179af789f,
  super::layouts_018::Layout_774aa7453301,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe9, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x41, 0x00, 0xc3],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b4f4348af795: BindingEntry = BindingEntry::new(
  super::specs_036::ID_b4f4348af795,
  super::specs_036::ABI_b4f4348af795,
  super::layouts_018::Layout_c150b4e63464,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8b, 0x4e, 0x00, 0x00, 0x00, 0x00, 0xff, 0x50, 0x00, 0x49, 0x8b, 0x8e,
        0x00, 0x00, 0x00, 0x00, 0xba
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0x00, 0x00, 0x00, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_73c43dec5472: BindingEntry = BindingEntry::new(
  super::specs_036::ID_73c43dec5472,
  super::specs_036::ABI_73c43dec5472,
  super::layouts_018::Layout_c150b4e63464,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x83, 0xec, 0x28, 0x44, 0x0f, 0xb7, 0xd2, 0x4c, 0x8b, 0xc9, 0x45, 0x32, 0xc0, 0x66, 0x90, 0x41, 0x0f,
        0xb6, 0xc0, 0x66, 0x44, 0x39, 0x54, 0x41, 0x00
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e42233a3f19a: BindingEntry = BindingEntry::new(
  super::specs_036::ID_e42233a3f19a,
  super::specs_036::ABI_e42233a3f19a,
  super::layouts_018::Layout_c150b4e63464,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x48, 0x8d, 0x93, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xcb
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4cbdf9b3a29b: BindingEntry = BindingEntry::new(
  super::specs_037::ID_4cbdf9b3a29b,
  super::specs_037::ABI_4cbdf9b3a29b,
  super::layouts_018::Layout_c150b4e63464,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8b, 0x96, 0x00, 0x00,
        0x00, 0x00, 0x49, 0x8b, 0xce
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00,
        0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c277544315e4: BindingEntry = BindingEntry::new(
  super::specs_037::ID_c277544315e4,
  super::specs_037::ABI_c277544315e4,
  super::layouts_018::Layout_c150b4e63464,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xc0, 0x41, 0x8d, 0x5e, 0x0b],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_67edc808c634: BindingEntry = BindingEntry::new(
  super::specs_037::ID_67edc808c634,
  super::specs_037::ABI_67edc808c634,
  super::layouts_018::Layout_c150b4e63464,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x83, 0xec, 0x28, 0x4c, 0x8b, 0xc9, 0x32, 0xc0],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_aa82f286f6c1: BindingEntry = BindingEntry::new(
  super::specs_037::ID_aa82f286f6c1,
  super::specs_037::ABI_aa82f286f6c1,
  super::layouts_018::Layout_c150b4e63464,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x40, 0x57, 0x48, 0x83, 0xec, 0x20, 0x4c, 0x8b, 0xc1],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_071a1677c8f9: BindingEntry = BindingEntry::new(
  super::specs_037::ID_071a1677c8f9,
  super::specs_037::ABI_071a1677c8f9,
  super::layouts_018::Layout_c150b4e63464,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0x8b, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8d, 0x44, 0x24, 0x00, 0x49,
        0x83, 0xc1
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5d2b7af1a1c5: BindingEntry = BindingEntry::new(
  super::specs_037::ID_5d2b7af1a1c5,
  super::specs_037::ABI_5d2b7af1a1c5,
  super::layouts_018::Layout_71fb3e7ba5e3,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x83, 0xec, 0x28, 0x44, 0x0f, 0xb7, 0xd2, 0x4c, 0x8b, 0xc9, 0x45, 0x32, 0xc0, 0x66, 0x90, 0x41, 0x0f,
        0xb6, 0xc0, 0x66, 0x83, 0x7c, 0x41, 0x00, 0x00, 0x74, 0x10, 0x41, 0xfe, 0xc0, 0x41, 0x80, 0xf8, 0x1e, 0x72,
        0xeb, 0x33, 0xc0, 0x48, 0x83, 0xc4, 0x28, 0xc3, 0x32, 0xc9, 0x45, 0x33, 0xdb
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_44ac436e1715: BindingEntry = BindingEntry::new(
  super::specs_037::ID_44ac436e1715,
  super::specs_037::ABI_44ac436e1715,
  super::layouts_018::Layout_71fb3e7ba5e3,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x83, 0xec, 0x28, 0x45, 0x32, 0xc0, 0x44, 0x0f, 0xb7, 0xda],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4b8a71371420: BindingEntry = BindingEntry::new(
  super::specs_037::ID_4b8a71371420,
  super::specs_037::ABI_4b8a71371420,
  super::layouts_018::Layout_71fb3e7ba5e3,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x83, 0xec, 0x28, 0x45, 0x32, 0xc0, 0x44, 0x0f, 0xb7, 0xca],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b3e687b2a711: BindingEntry = BindingEntry::new(
  super::specs_037::ID_b3e687b2a711,
  super::specs_037::ABI_b3e687b2a711,
  super::layouts_018::Layout_71fb3e7ba5e3,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x40, 0x57, 0x48, 0x83, 0xec, 0x20, 0x32, 0xc0],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ce39f94c75c1: BindingEntry = BindingEntry::new(
  super::specs_037::ID_ce39f94c75c1,
  super::specs_037::ABI_ce39f94c75c1,
  super::layouts_018::Layout_3ee1c0c79f2c,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ff1cb78e894f: BindingEntry = BindingEntry::new(
  super::specs_037::ID_ff1cb78e894f,
  super::specs_037::ABI_ff1cb78e894f,
  super::layouts_018::Layout_415bef62aeba,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x00, 0x48, 0x8b, 0xf9, 0x48, 0x63, 0xf2, 0x48, 0x8d,
        0x0d
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5ae73ba1a64b: BindingEntry = BindingEntry::new(
  super::specs_037::ID_5ae73ba1a64b,
  super::specs_037::ABI_5ae73ba1a64b,
  super::layouts_018::Layout_415bef62aeba,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x07, 0x8b, 0xd5, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xe8
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_23f17b928a84: BindingEntry = BindingEntry::new(
  super::specs_037::ID_23f17b928a84,
  super::specs_037::ABI_23f17b928a84,
  super::layouts_018::Layout_415bef62aeba,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x80, 0xbe, 0x00, 0x00, 0x00, 0x00, 0x00, 0x74, 0x00, 0x48, 0x8b, 0x16
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_59ff7d9265a2: BindingEntry = BindingEntry::new(
  super::specs_037::ID_59ff7d9265a2,
  super::specs_037::ABI_59ff7d9265a2,
  super::layouts_018::Layout_415bef62aeba,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xd6, 0x48, 0x8b, 0xcb, 0xe8, 0x00, 0x00,
        0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xd6, 0x48, 0x8b, 0xcb, 0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9,
        0x00, 0x00, 0x00, 0x00, 0x8b, 0xd6
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00,
        0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9db42a74320d: BindingEntry = BindingEntry::new(
  super::specs_037::ID_9db42a74320d,
  super::specs_037::ABI_9db42a74320d,
  super::layouts_018::Layout_415bef62aeba,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x55, 0x53, 0x56, 0x57, 0x41, 0x57, 0x48, 0x8d, 0xac, 0x24, 0x00, 0x00, 0x00, 0x00, 0x48, 0x81, 0xec,
        0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x48, 0x33, 0xc4, 0x48, 0x89, 0x85, 0x00,
        0x00, 0x00, 0x00, 0x4c, 0x63, 0xfa
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff,
        0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00,
        0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_de3c20bea24c: BindingEntry = BindingEntry::new(
  super::specs_037::ID_de3c20bea24c,
  super::specs_037::ABI_de3c20bea24c,
  super::layouts_018::Layout_415bef62aeba,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xf8, 0x81, 0xff],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2be3169f6c20: BindingEntry = BindingEntry::new(
  super::specs_037::ID_2be3169f6c20,
  super::specs_037::ABI_2be3169f6c20,
  super::layouts_018::Layout_415bef62aeba,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x89, 0x84, 0x24, 0x00, 0x00, 0x00, 0x00, 0x3d
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8d681c28baec: BindingEntry = BindingEntry::new(
  super::specs_037::ID_8d681c28baec,
  super::specs_037::ABI_8d681c28baec,
  super::layouts_018::Layout_415bef62aeba,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8b, 0x4e, 0x08, 0x0f, 0xb6, 0xd8],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a5b264a89819: BindingEntry = BindingEntry::new(
  super::specs_037::ID_a5b264a89819,
  super::specs_037::ABI_a5b264a89819,
  super::layouts_018::Layout_415bef62aeba,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x45, 0x33, 0xc0, 0x83, 0xfa, 0x64],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f76be1466733: BindingEntry = BindingEntry::new(
  super::specs_037::ID_f76be1466733,
  super::specs_037::ABI_f76be1466733,
  super::layouts_018::Layout_415bef62aeba,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0xf0, 0x48, 0x63, 0xcb],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_54045130af26: BindingEntry = BindingEntry::new(
  super::specs_037::ID_54045130af26,
  super::specs_037::ABI_54045130af26,
  super::layouts_018::Layout_415bef62aeba,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x68, 0x48, 0x8b, 0x4f, 0x48
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8faea9069a50: BindingEntry = BindingEntry::new(
  super::specs_037::ID_8faea9069a50,
  super::specs_037::ABI_8faea9069a50,
  super::layouts_018::Layout_415bef62aeba,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x4f, 0x0f, 0xb6, 0xd3],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b46eba975115: BindingEntry = BindingEntry::new(
  super::specs_037::ID_b46eba975115,
  super::specs_037::ABI_b46eba975115,
  super::layouts_018::Layout_415bef62aeba,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x0e, 0x8b, 0xd3],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ae8815230770: BindingEntry = BindingEntry::new(
  super::specs_037::ID_ae8815230770,
  super::specs_037::ABI_ae8815230770,
  super::layouts_018::Layout_415bef62aeba,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0x4c, 0x24, 0x00, 0x84, 0xc0, 0x4c, 0x8b, 0x5e, 0x28
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6d3a5ed68941: BindingEntry = BindingEntry::new(
  super::specs_037::ID_6d3a5ed68941,
  super::specs_037::ABI_6d3a5ed68941,
  super::layouts_018::Layout_415bef62aeba,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe9, 0x00, 0x00, 0x00, 0x00, 0x80, 0xbb, 0x00, 0x00, 0x00, 0x00, 0x00, 0x75, 0x00, 0x8b, 0xcf
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_95737d89bed5: BindingEntry = BindingEntry::new(
  super::specs_037::ID_95737d89bed5,
  super::specs_037::ABI_95737d89bed5,
  super::layouts_018::Layout_415bef62aeba,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x03, 0x48, 0x8b, 0xcb, 0xff, 0x50, 0x00, 0x41, 0xc6, 0x44, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7c36611ded73: BindingEntry = BindingEntry::new(
  super::specs_037::ID_7c36611ded73,
  super::specs_037::ABI_7c36611ded73,
  super::layouts_018::Layout_415bef62aeba,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xe8, 0x83, 0xf8, 0xfe, 0x0f, 0x8e, 0x00, 0x00, 0x00, 0x00, 0x80, 0xbf
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3db40aab2fdf: BindingEntry = BindingEntry::new(
  super::specs_037::ID_3db40aab2fdf,
  super::specs_037::ABI_3db40aab2fdf,
  super::layouts_018::Layout_415bef62aeba,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x8c, 0x24, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0xf8, 0xe8, 0x00,
        0x00, 0x00, 0x00, 0x40, 0x84, 0xff
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00,
        0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f78184896428: BindingEntry = BindingEntry::new(
  super::specs_037::ID_f78184896428,
  super::specs_037::ABI_f78184896428,
  super::layouts_018::Layout_415bef62aeba,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xc9, 0x83, 0xf8, 0x64],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e1cf34b83953: BindingEntry = BindingEntry::new(
  super::specs_037::ID_e1cf34b83953,
  super::specs_037::ABI_e1cf34b83953,
  super::layouts_018::Layout_415bef62aeba,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x62, 0x41, 0x0f, 0xb6, 0xd7],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1c6def721400: BindingEntry = BindingEntry::new(
  super::specs_037::ID_1c6def721400,
  super::specs_037::ABI_1c6def721400,
  super::layouts_018::Layout_415bef62aeba,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x6c, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x20, 0x48, 0x8b, 0xf9, 0x48, 0x63, 0xea
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_31b4fb14b095: BindingEntry = BindingEntry::new(
  super::specs_037::ID_31b4fb14b095,
  super::specs_037::ABI_31b4fb14b095,
  super::layouts_018::Layout_da745bc55106,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_38a33f7263d1: BindingEntry = BindingEntry::new(
  super::specs_037::ID_38a33f7263d1,
  super::specs_037::ABI_38a33f7263d1,
  super::layouts_018::Layout_da745bc55106,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_54fbb8aec2de: BindingEntry = BindingEntry::new(
  super::specs_037::ID_54fbb8aec2de,
  super::specs_037::ABI_54fbb8aec2de,
  super::layouts_018::Layout_da745bc55106,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_01cae68b2088: BindingEntry = BindingEntry::new(
  super::specs_037::ID_01cae68b2088,
  super::specs_037::ABI_01cae68b2088,
  super::layouts_018::Layout_da745bc55106,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_193c14a44162: BindingEntry = BindingEntry::new(
  super::specs_037::ID_193c14a44162,
  super::specs_037::ABI_193c14a44162,
  super::layouts_018::Layout_e041123bf056,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x8b, 0x0b, 0x48, 0x8b, 0xcd],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_64f4490954db: BindingEntry = BindingEntry::new(
  super::specs_037::ID_64f4490954db,
  super::specs_037::ABI_64f4490954db,
  super::layouts_018::Layout_e041123bf056,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x40, 0x53, 0x48, 0x83, 0xec, 0x40, 0x8b, 0x99],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5d9de4f96311: BindingEntry = BindingEntry::new(
  super::specs_037::ID_5d9de4f96311,
  super::specs_037::ABI_5d9de4f96311,
  super::layouts_018::Layout_e041123bf056,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x89, 0x47, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x80, 0xbb
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5a0ac9f0f7ea: BindingEntry = BindingEntry::new(
  super::specs_037::ID_5a0ac9f0f7ea,
  super::specs_037::ABI_5a0ac9f0f7ea,
  super::layouts_018::Layout_e041123bf056,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x81, 0xc6, 0xe8, 0x00, 0x00, 0x00, 0x48, 0x83, 0xed, 0x01, 0x75, 0x00,
        0x49, 0x8d, 0xb6
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00,
        0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9328766bfc64: BindingEntry = BindingEntry::new(
  super::specs_037::ID_9328766bfc64,
  super::specs_037::ABI_9328766bfc64,
  super::layouts_018::Layout_e041123bf056,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x83, 0xec, 0x20, 0x44, 0x0f, 0xb6, 0x81, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd9, 0x41,
        0x8b, 0xd0
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_fc08a86745e7: BindingEntry = BindingEntry::new(
  super::specs_037::ID_fc08a86745e7,
  super::specs_037::ABI_fc08a86745e7,
  super::layouts_018::Layout_e041123bf056,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x40, 0x0a, 0xf0, 0xc6, 0x47],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ddd334532afe: BindingEntry = BindingEntry::new(
  super::specs_037::ID_ddd334532afe,
  super::specs_037::ABI_ddd334532afe,
  super::layouts_018::Layout_e041123bf056,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x83, 0xec, 0x20, 0x44, 0x8b, 0x81, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd9, 0x0f, 0xb6,
        0x91, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x85, 0xc0
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a89feaa47fbd: BindingEntry = BindingEntry::new(
  super::specs_037::ID_a89feaa47fbd,
  super::specs_037::ABI_a89feaa47fbd,
  super::layouts_018::Layout_164d3f8f76ad,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x45, 0x00, 0x4c, 0x8d, 0x44, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_56a126df601f: BindingEntry = BindingEntry::new(
  super::specs_037::ID_56a126df601f,
  super::specs_037::ABI_56a126df601f,
  super::layouts_019::Layout_78ce438aba95,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x63, 0x97, 0x00, 0x00, 0x00, 0x00, 0x83, 0xfa, 0x11
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ebac38a805bc: BindingEntry = BindingEntry::new(
  super::specs_037::ID_ebac38a805bc,
  super::specs_037::ABI_ebac38a805bc,
  super::layouts_019::Layout_78ce438aba95,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x45, 0x84, 0xed, 0x48, 0x8d, 0x8b, 0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d247150d7330: BindingEntry = BindingEntry::new(
  super::specs_037::ID_d247150d7330,
  super::specs_037::ABI_d247150d7330,
  super::layouts_019::Layout_78ce438aba95,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xc6, 0x44, 0x24, 0x00, 0x00, 0x4c, 0x8b, 0xc3
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1b05587c64f2: BindingEntry = BindingEntry::new(
  super::specs_037::ID_1b05587c64f2,
  super::specs_037::ABI_1b05587c64f2,
  super::layouts_019::Layout_78ce438aba95,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x00, 0x8b, 0xfa, 0x89,
        0x11
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c7b468176226: BindingEntry = BindingEntry::new(
  super::specs_037::ID_c7b468176226,
  super::specs_037::ABI_c7b468176226,
  super::layouts_019::Layout_6d1b024c2aeb,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x4d, 0x00, 0x48, 0x8d, 0x95, 0x00, 0x00, 0x00, 0x00, 0xe8
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_70d531b28522: BindingEntry = BindingEntry::new(
  super::specs_037::ID_70d531b28522,
  super::specs_037::ABI_70d531b28522,
  super::layouts_019::Layout_6d1b024c2aeb,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x4d, 0x97, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0x5e, 0x05
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8b6161018824: BindingEntry = BindingEntry::new(
  super::specs_037::ID_8b6161018824,
  super::specs_037::ABI_8b6161018824,
  super::layouts_019::Layout_6d1b024c2aeb,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x4d, 0x97, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0x64, 0x24,
        0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff,
        0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);
