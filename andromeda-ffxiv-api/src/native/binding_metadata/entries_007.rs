#![allow(non_upper_case_globals)]

use crate::native::support::{
  BindingEntry, BindingRoute, DirectRoute, RelativeFollow, Signature, StaticIndirection, StaticRoute, TargetDomain,
  VirtualRoute
};

pub static ENTRY_b76a788a7875: BindingEntry = BindingEntry::new(
  super::specs_014::ID_b76a788a7875,
  super::specs_014::ABI_b76a788a7875,
  super::layouts_005::Layout_86c2d9babd4f,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x89, 0x44, 0x24, 0x60
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 1760u64
  })
);

pub static ENTRY_91f14694ae35: BindingEntry = BindingEntry::new(
  super::specs_014::ID_91f14694ae35,
  super::specs_014::ABI_91f14694ae35,
  super::layouts_005::Layout_06859a66bbff,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(&[0x83, 0xfa, 0x3e, 0x0f, 0x83], &[0xff, 0xff, 0xff, 0xff, 0xff])
      .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5900ca00cadd: BindingEntry = BindingEntry::new(
  super::specs_014::ID_5900ca00cadd,
  super::specs_014::ABI_5900ca00cadd,
  super::layouts_005::Layout_06859a66bbff,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xcf, 0xe8, 0x00, 0x00,
        0x00, 0x00, 0x40, 0x84, 0xf6
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00,
        0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 16416u64
  })
);

pub static ENTRY_f26ca640b6cd: BindingEntry = BindingEntry::new(
  super::specs_014::ID_f26ca640b6cd,
  super::specs_014::ABI_f26ca640b6cd,
  super::layouts_005::Layout_29e1bb0ad0f1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x53, 0x00, 0x8b, 0x86],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e48d9ef8dd3a: BindingEntry = BindingEntry::new(
  super::specs_014::ID_e48d9ef8dd3a,
  super::specs_014::ABI_e48d9ef8dd3a,
  super::layouts_005::Layout_53b96b6a1923,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0xd8, 0x83, 0xfb, 0x09],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4dd87ca594dd: BindingEntry = BindingEntry::new(
  super::specs_014::ID_4dd87ca594dd,
  super::specs_014::ABI_4dd87ca594dd,
  super::layouts_005::Layout_53b96b6a1923,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x41, 0x55, 0x48, 0x83, 0xec, 0x50, 0x4c, 0x8b, 0xe9],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a5275d4a8e12: BindingEntry = BindingEntry::new(
  super::specs_014::ID_a5275d4a8e12,
  super::specs_014::ABI_a5275d4a8e12,
  super::layouts_005::Layout_53b96b6a1923,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0x85],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 736u64
  })
);

pub static ENTRY_156f8d5c76b9: BindingEntry = BindingEntry::new(
  super::specs_014::ID_156f8d5c76b9,
  super::specs_014::ABI_156f8d5c76b9,
  super::layouts_005::Layout_53b96b6a1923,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0xeb, 0x5c],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7198f767cea9: BindingEntry = BindingEntry::new(
  super::specs_014::ID_7198f767cea9,
  super::specs_014::ABI_7198f767cea9,
  super::layouts_005::Layout_53b96b6a1923,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x1b, 0xb0, 0x01],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_978815b39bd7: BindingEntry = BindingEntry::new(
  super::specs_014::ID_978815b39bd7,
  super::specs_014::ABI_978815b39bd7,
  super::layouts_005::Layout_6b367304319b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x57, 0x00, 0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xd8
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_44bc6c034728: BindingEntry = BindingEntry::new(
  super::specs_014::ID_44bc6c034728,
  super::specs_014::ABI_44bc6c034728,
  super::layouts_005::Layout_6b367304319b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(&[0x80, 0xfa, 0x16, 0x73, 0x19], &[0xff, 0xff, 0xff, 0xff, 0xff])
      .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9df1a53bfea0: BindingEntry = BindingEntry::new(
  super::specs_014::ID_9df1a53bfea0,
  super::specs_014::ABI_9df1a53bfea0,
  super::layouts_005::Layout_6b367304319b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0xd0, 0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x44, 0x0f, 0xb6,
        0xe8
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0120067e71a0: BindingEntry = BindingEntry::new(
  super::specs_014::ID_0120067e71a0,
  super::specs_014::ABI_0120067e71a0,
  super::layouts_005::Layout_6b367304319b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x4b, 0x00, 0x39, 0x41],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f39ce2781205: BindingEntry = BindingEntry::new(
  super::specs_014::ID_f39ce2781205,
  super::specs_014::ABI_f39ce2781205,
  super::layouts_005::Layout_6b367304319b,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0x50, 0x08, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0,
        0x48, 0x8b, 0x47, 0x28
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 496u64
  })
);

pub static ENTRY_ee47c492238f: BindingEntry = BindingEntry::new(
  super::specs_014::ID_ee47c492238f,
  super::specs_014::ABI_ee47c492238f,
  super::layouts_005::Layout_6b367304319b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x4c, 0x8b, 0xdc, 0x49, 0x89, 0x53, 0x00, 0x53, 0x41, 0x55],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_72f10322c3dc: BindingEntry = BindingEntry::new(
  super::specs_014::ID_72f10322c3dc,
  super::specs_014::ABI_72f10322c3dc,
  super::layouts_005::Layout_6b367304319b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x56, 0x48, 0x83, 0xec, 0x20, 0x0f, 0xb6, 0xda, 0x40, 0x32, 0xf6
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ed45cfc4d1d9: BindingEntry = BindingEntry::new(
  super::specs_014::ID_ed45cfc4d1d9,
  super::specs_014::ABI_ed45cfc4d1d9,
  super::layouts_005::Layout_fe23541dffe6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x0f, 0xb6, 0x91, 0x00, 0x00, 0x00, 0x00, 0xc6, 0x81, 0x00, 0x00, 0x00, 0x00, 0x00, 0x48, 0x83, 0xc1, 0x08
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_30646f68734e: BindingEntry = BindingEntry::new(
  super::specs_014::ID_30646f68734e,
  super::specs_014::ABI_30646f68734e,
  super::layouts_005::Layout_fe23541dffe6,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0d65fcc8f4d2: BindingEntry = BindingEntry::new(
  super::specs_014::ID_0d65fcc8f4d2,
  super::specs_014::ABI_0d65fcc8f4d2,
  super::layouts_005::Layout_0d3627399581,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x11, 0x44, 0x24, 0x00, 0xc6, 0x44, 0x24
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 10320u64
  })
);

pub static ENTRY_1604959f28f7: BindingEntry = BindingEntry::new(
  super::specs_014::ID_1604959f28f7,
  super::specs_014::ABI_1604959f28f7,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x3a, 0xde],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0bedf2c3072a: BindingEntry = BindingEntry::new(
  super::specs_014::ID_0bedf2c3072a,
  super::specs_014::ABI_0bedf2c3072a,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x66, 0x3b, 0xd8, 0x8b, 0xce],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_aadb6e6730a9: BindingEntry = BindingEntry::new(
  super::specs_014::ID_aadb6e6730a9,
  super::specs_014::ABI_aadb6e6730a9,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x3a, 0x43, 0x29, 0x72, 0x08],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_96011246f80a: BindingEntry = BindingEntry::new(
  super::specs_014::ID_96011246f80a,
  super::specs_014::ABI_96011246f80a,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x83, 0xec, 0x00, 0x48, 0x8b, 0xd9, 0x83, 0xfa, 0x00, 0x77, 0x00, 0x8b, 0xca
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1f9e4869f25e: BindingEntry = BindingEntry::new(
  super::specs_014::ID_1f9e4869f25e,
  super::specs_014::ABI_1f9e4869f25e,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8d, 0x3d
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7253ab207580: BindingEntry = BindingEntry::new(
  super::specs_014::ID_7253ab207580,
  super::specs_014::ABI_7253ab207580,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x40, 0x0f, 0xb6, 0xd7, 0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x44, 0x8b,
        0xe8
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2e6b3a000354: BindingEntry = BindingEntry::new(
  super::specs_014::ID_2e6b3a000354,
  super::specs_014::ABI_2e6b3a000354,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0xc8, 0x66, 0x3b, 0xf1],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ce7a02a852a4: BindingEntry = BindingEntry::new(
  super::specs_014::ID_ce7a02a852a4,
  super::specs_014::ABI_ce7a02a852a4,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x42, 0x8d, 0x1c
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_df5fb7be0440: BindingEntry = BindingEntry::new(
  super::specs_014::ID_df5fb7be0440,
  super::specs_014::ABI_df5fb7be0440,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x0f, 0xb6, 0x51, 0x7e, 0x80, 0xfa, 0x24],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0e57fbccbc2e: BindingEntry = BindingEntry::new(
  super::specs_014::ID_0e57fbccbc2e,
  super::specs_014::ABI_0e57fbccbc2e,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xe8, 0xf3, 0x0f, 0x10, 0x35],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_940383b52855: BindingEntry = BindingEntry::new(
  super::specs_014::ID_940383b52855,
  super::specs_014::ABI_940383b52855,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x3a, 0x43, 0x01],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e29f41818dbb: BindingEntry = BindingEntry::new(
  super::specs_014::ID_e29f41818dbb,
  super::specs_014::ABI_e29f41818dbb,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0xc0, 0x0f, 0xaf, 0xc3],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0918976cf71e: BindingEntry = BindingEntry::new(
  super::specs_014::ID_0918976cf71e,
  super::specs_014::ABI_0918976cf71e,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x8b, 0x81, 0x00, 0x00, 0x00, 0x00, 0xc1, 0xe8, 0x04, 0x25],
      &[0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e98aab9511c9: BindingEntry = BindingEntry::new(
  super::specs_014::ID_e98aab9511c9,
  super::specs_014::ABI_e98aab9511c9,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x3b, 0xc3, 0x0f, 0x93, 0xc0],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1b7e53f4bf6e: BindingEntry = BindingEntry::new(
  super::specs_014::ID_1b7e53f4bf6e,
  super::specs_014::ABI_1b7e53f4bf6e,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x06, 0xf6, 0x43,
        0x18, 0x02
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 2344u64
  })
);

pub static ENTRY_b2bb1526db81: BindingEntry = BindingEntry::new(
  super::specs_014::ID_b2bb1526db81,
  super::specs_014::ABI_b2bb1526db81,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x88, 0x84, 0x24, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xff
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_93914ec7eb60: BindingEntry = BindingEntry::new(
  super::specs_014::ID_93914ec7eb60,
  super::specs_014::ABI_93914ec7eb60,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x4c, 0x8b, 0xc9, 0x85, 0xd2, 0x74, 0x1d],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8cbfb21cdf64: BindingEntry = BindingEntry::new(
  super::specs_014::ID_8cbfb21cdf64,
  super::specs_014::ABI_8cbfb21cdf64,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x00, 0x80, 0x3d, 0x00, 0x00, 0x00, 0x00, 0x00, 0x75, 0x00,
        0x8d, 0x56
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b96aee00e5b3: BindingEntry = BindingEntry::new(
  super::specs_014::ID_b96aee00e5b3,
  super::specs_014::ABI_b96aee00e5b3,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe9, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb7, 0x57, 0x70],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2e22590c4019: BindingEntry = BindingEntry::new(
  super::specs_014::ID_2e22590c4019,
  super::specs_014::ABI_2e22590c4019,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x00, 0x33, 0xed, 0x66, 0x0f, 0x1f, 0x44, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b6a549d45cdd: BindingEntry = BindingEntry::new(
  super::specs_014::ID_b6a549d45cdd,
  super::specs_014::ABI_b6a549d45cdd,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x3a, 0xfe, 0x75, 0x00, 0x84, 0xc0],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d97426e02b76: BindingEntry = BindingEntry::new(
  super::specs_014::ID_d97426e02b76,
  super::specs_014::ABI_d97426e02b76,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x0b, 0x66, 0xff, 0xc3],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_af724f768825: BindingEntry = BindingEntry::new(
  super::specs_014::ID_af724f768825,
  super::specs_014::ABI_af724f768825,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x48, 0x8d, 0x76],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_303ff435d358: BindingEntry = BindingEntry::new(
  super::specs_014::ID_303ff435d358,
  super::specs_014::ABI_303ff435d358,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x00, 0x8b, 0xcf, 0x8b, 0xc5
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3cc417796edb: BindingEntry = BindingEntry::new(
  super::specs_014::ID_3cc417796edb,
  super::specs_014::ABI_3cc417796edb,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x38, 0x43, 0x45],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b86c180c20d3: BindingEntry = BindingEntry::new(
  super::specs_014::ID_b86c180c20d3,
  super::specs_014::ABI_b86c180c20d3,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x0f, 0xb6, 0x81, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8d, 0x05, 0x00, 0x00, 0x00, 0x00, 0x89, 0x44, 0x24, 0x08
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d8ecdbaa19b5: BindingEntry = BindingEntry::new(
  super::specs_014::ID_d8ecdbaa19b5,
  super::specs_014::ABI_d8ecdbaa19b5,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x00, 0x48, 0x8b, 0x3d],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d2c86c6d9bd7: BindingEntry = BindingEntry::new(
  super::specs_014::ID_d2c86c6d9bd7,
  super::specs_014::ABI_d2c86c6d9bd7,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x00, 0x48, 0x0b, 0xee],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_30a7475ee468: BindingEntry = BindingEntry::new(
  super::specs_014::ID_30a7475ee468,
  super::specs_014::ABI_30a7475ee468,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x88, 0x05, 0x00, 0x00, 0x00, 0x00, 0x66, 0xc7, 0x43, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_017b1c444c18: BindingEntry = BindingEntry::new(
  super::specs_014::ID_017b1c444c18,
  super::specs_014::ABI_017b1c444c18,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0xd8, 0x0f, 0xb6, 0x87],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2de8f7b0bb79: BindingEntry = BindingEntry::new(
  super::specs_014::ID_2de8f7b0bb79,
  super::specs_014::ABI_2de8f7b0bb79,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xba, 0x00, 0x00, 0x00, 0x00, 0x41, 0x0f, 0xb6, 0xce
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4d2a8f9df3a6: BindingEntry = BindingEntry::new(
  super::specs_015::ID_4d2a8f9df3a6,
  super::specs_015::ABI_4d2a8f9df3a6,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x88, 0x46, 0x00, 0x41, 0x38, 0x76],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_87b3ab04eef5: BindingEntry = BindingEntry::new(
  super::specs_015::ID_87b3ab04eef5,
  super::specs_015::ABI_87b3ab04eef5,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0x4d, 0x9a],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e8bb00eb9a08: BindingEntry = BindingEntry::new(
  super::specs_015::ID_e8bb00eb9a08,
  super::specs_015::ABI_e8bb00eb9a08,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x53, 0x00, 0xf6, 0xd8],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_25a0607adacd: BindingEntry = BindingEntry::new(
  super::specs_015::ID_25a0607adacd,
  super::specs_015::ABI_25a0607adacd,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x83, 0xec, 0x20, 0x48, 0x8b, 0xd9, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x8d, 0x90, 0x00, 0x00,
        0x00, 0x00
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00,
        0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4ab123941d17: BindingEntry = BindingEntry::new(
  super::specs_015::ID_4ab123941d17,
  super::specs_015::ABI_4ab123941d17,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xd3, 0x41, 0x88, 0x06],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a36db0e433a2: BindingEntry = BindingEntry::new(
  super::specs_015::ID_a36db0e433a2,
  super::specs_015::ABI_a36db0e433a2,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x00, 0x0f, 0xbf, 0xda, 0x41, 0x0f, 0xb6, 0xf8
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b12bba3498be: BindingEntry = BindingEntry::new(
  super::specs_015::ID_b12bba3498be,
  super::specs_015::ABI_b12bba3498be,
  super::layouts_005::Layout_41f96857872e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x00, 0x8b, 0xda, 0x41, 0x0f, 0xb6, 0xf8, 0xc1, 0xea
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7667fd9d169c: BindingEntry = BindingEntry::new(
  super::specs_015::ID_7667fd9d169c,
  super::specs_015::ABI_7667fd9d169c,
  super::layouts_005::Layout_045e38ea72e6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x83, 0xec, 0x00, 0x48, 0x8b, 0xd9, 0x48, 0x8b, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00,
        0x00, 0x00, 0x00, 0x48, 0x85, 0xc0, 0x74, 0x00, 0x83, 0x3b, 0x00, 0x74, 0x00, 0x48, 0x8b, 0x10, 0x48, 0x8b,
        0xc8, 0xff, 0x52, 0x00, 0x8b, 0x13, 0x48, 0x8b, 0xc8, 0x4c, 0x8b, 0x00, 0x41, 0xff, 0x90
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00,
        0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3507d718e637: BindingEntry = BindingEntry::new(
  super::specs_015::ID_3507d718e637,
  super::specs_015::ABI_3507d718e637,
  super::layouts_005::Layout_045e38ea72e6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x4d, 0x85, 0xc9, 0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x89, 0x54, 0x24],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c0be46dcf442: BindingEntry = BindingEntry::new(
  super::specs_015::ID_c0be46dcf442,
  super::specs_015::ABI_c0be46dcf442,
  super::layouts_006::Layout_58fde7ece905,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x8d, 0x54, 0x24, 0x00, 0x0f, 0xb6, 0xd8, 0x49, 0x8d, 0x4e, 0x50
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_37af9b72a325: BindingEntry = BindingEntry::new(
  super::specs_015::ID_37af9b72a325,
  super::specs_015::ABI_37af9b72a325,
  super::layouts_006::Layout_58fde7ece905,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0xd8, 0xeb, 0x00, 0xba],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a41bfd0e6ff2: BindingEntry = BindingEntry::new(
  super::specs_015::ID_a41bfd0e6ff2,
  super::specs_015::ABI_a41bfd0e6ff2,
  super::layouts_006::Layout_58fde7ece905,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x83, 0xec, 0x20, 0x0f, 0xb6, 0x05, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd9, 0xfe, 0xc8
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_80f39fc41768: BindingEntry = BindingEntry::new(
  super::specs_015::ID_80f39fc41768,
  super::specs_015::ABI_80f39fc41768,
  super::layouts_006::Layout_58fde7ece905,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x83, 0xec, 0x28, 0x0f, 0xb6, 0x05, 0x00, 0x00, 0x00, 0x00, 0xfe, 0xc8
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e5acfef01a2b: BindingEntry = BindingEntry::new(
  super::specs_015::ID_e5acfef01a2b,
  super::specs_015::ABI_e5acfef01a2b,
  super::layouts_006::Layout_58fde7ece905,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x38, 0x43, 0x4f],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2019ba3d4878: BindingEntry = BindingEntry::new(
  super::specs_015::ID_2019ba3d4878,
  super::specs_015::ABI_2019ba3d4878,
  super::layouts_006::Layout_58fde7ece905,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x0f, 0xb6, 0x05, 0x00, 0x00, 0x00, 0x00, 0xfe, 0xc8, 0x3c, 0x02, 0x77, 0x08
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ff3390a7cf5e: BindingEntry = BindingEntry::new(
  super::specs_015::ID_ff3390a7cf5e,
  super::specs_015::ABI_ff3390a7cf5e,
  super::layouts_006::Layout_58fde7ece905,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0xc0, 0xff, 0xc0, 0x3b, 0xd8],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_52347b139c06: BindingEntry = BindingEntry::new(
  super::specs_015::ID_52347b139c06,
  super::specs_015::ABI_52347b139c06,
  super::layouts_006::Layout_58fde7ece905,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x8d, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0xd0
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_23bd040ba33f: BindingEntry = BindingEntry::new(
  super::specs_015::ID_23bd040ba33f,
  super::specs_015::ABI_23bd040ba33f,
  super::layouts_006::Layout_58fde7ece905,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb7, 0xf8, 0xba, 0x00, 0x00, 0x00, 0x00, 0x44, 0x8b, 0xc7
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4d21a187e10b: BindingEntry = BindingEntry::new(
  super::specs_015::ID_4d21a187e10b,
  super::specs_015::ABI_4d21a187e10b,
  super::layouts_006::Layout_58fde7ece905,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8b, 0x4f, 0x00, 0x0f, 0xb6, 0xf0, 0x00, 0x00, 0x00, 0x41, 0xff, 0x52
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_966809dd0b71: BindingEntry = BindingEntry::new(
  super::specs_015::ID_966809dd0b71,
  super::specs_015::ABI_966809dd0b71,
  super::layouts_006::Layout_58fde7ece905,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x3c, 0x00, 0x75, 0x00, 0xb8, 0x00,
        0x00, 0x00, 0x00, 0xeb, 0x00, 0xb8
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0x00, 0xff, 0x00,
        0x00, 0x00, 0x00, 0xff, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 140u64
  })
);

pub static ENTRY_39ad1b6a3d2b: BindingEntry = BindingEntry::new(
  super::specs_015::ID_39ad1b6a3d2b,
  super::specs_015::ABI_39ad1b6a3d2b,
  super::layouts_006::Layout_aa46004a15af,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb7, 0xf8, 0x6b, 0x83],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_de02521b57e7: BindingEntry = BindingEntry::new(
  super::specs_015::ID_de02521b57e7,
  super::specs_015::ABI_de02521b57e7,
  super::layouts_006::Layout_aa46004a15af,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x63, 0x76],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_74e2f6860f0c: BindingEntry = BindingEntry::new(
  super::specs_015::ID_74e2f6860f0c,
  super::specs_015::ABI_74e2f6860f0c,
  super::layouts_006::Layout_aa46004a15af,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x4c, 0x24, 0x00, 0x53, 0x55, 0x56, 0x57, 0x41, 0x54, 0x41, 0x55, 0x41, 0x56, 0x41, 0x57, 0x48,
        0x83, 0xec, 0x00, 0x4c, 0x8b, 0xe1, 0xe8
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5239051b04c9: BindingEntry = BindingEntry::new(
  super::specs_015::ID_5239051b04c9,
  super::specs_015::ABI_5239051b04c9,
  super::layouts_006::Layout_aa46004a15af,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xd6, 0x85, 0xff],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 2880u64
  })
);

pub static ENTRY_2e5a6bc09ef9: BindingEntry = BindingEntry::new(
  super::specs_015::ID_2e5a6bc09ef9,
  super::specs_015::ABI_2e5a6bc09ef9,
  super::layouts_006::Layout_aa46004a15af,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x4c, 0x8b, 0x81, 0x00, 0x00, 0x00, 0x00, 0x4d, 0x85, 0xc0, 0x74, 0x00, 0x00, 0x00, 0x00, 0x4d, 0x85, 0xc9
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_592167c0e369: BindingEntry = BindingEntry::new(
  super::specs_015::ID_592167c0e369,
  super::specs_015::ABI_592167c0e369,
  super::layouts_006::Layout_8eb0fb5e22f6,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xf8, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x45, 0x33, 0xf6
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 24u64
  })
);

pub static ENTRY_179771cd4b12: BindingEntry = BindingEntry::new(
  super::specs_015::ID_179771cd4b12,
  super::specs_015::ABI_179771cd4b12,
  super::layouts_006::Layout_8eb0fb5e22f6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x6c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x41, 0x54,
        0x41, 0x55, 0x41, 0x56, 0x41, 0x57, 0x48, 0x83, 0xec, 0x00, 0x48, 0x8b, 0xda, 0x4c, 0x8b, 0xf1
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7c65cdd06dc8: BindingEntry = BindingEntry::new(
  super::specs_015::ID_7c65cdd06dc8,
  super::specs_015::ABI_7c65cdd06dc8,
  super::layouts_006::Layout_aab9e5815f08,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x89, 0x44, 0x24, 0x00, 0x49, 0x8d, 0x4d],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a9048194ff14: BindingEntry = BindingEntry::new(
  super::specs_015::ID_a9048194ff14,
  super::specs_015::ABI_a9048194ff14,
  super::layouts_006::Layout_aab9e5815f08,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x12],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 88u64
  })
);

pub static ENTRY_8974fa76518b: BindingEntry = BindingEntry::new(
  super::specs_015::ID_8974fa76518b,
  super::specs_015::ABI_8974fa76518b,
  super::layouts_006::Layout_f087411a7c8c,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x00, 0x80, 0x79, 0x00,
        0x00, 0x41, 0x0f, 0xb6, 0xf8, 0x8b, 0xf2
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0x00,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ee5019da10f2: BindingEntry = BindingEntry::new(
  super::specs_015::ID_ee5019da10f2,
  super::specs_015::ABI_ee5019da10f2,
  super::layouts_006::Layout_aab9e5815f08,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x4b, 0x10, 0x84, 0xc0, 0x48, 0x8b, 0x01, 0x74, 0x2c
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_91e0e3161c4f: BindingEntry = BindingEntry::new(
  super::specs_015::ID_91e0e3161c4f,
  super::specs_015::ABI_91e0e3161c4f,
  super::layouts_006::Layout_aab9e5815f08,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x89, 0x47, 0x00, 0xba],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_fae1954e2cda: BindingEntry = BindingEntry::new(
  super::specs_015::ID_fae1954e2cda,
  super::specs_015::ABI_fae1954e2cda,
  super::layouts_006::Layout_fe1ae03e6689,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xba, 0x00, 0x00, 0x00, 0x00, 0xf3, 0x0f, 0x5c, 0x05
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 96u64
  })
);

pub static ENTRY_924a135055d5: BindingEntry = BindingEntry::new(
  super::specs_015::ID_924a135055d5,
  super::specs_015::ABI_924a135055d5,
  super::layouts_006::Layout_fe1ae03e6689,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x56, 0x48, 0x83, 0xec, 0x40, 0x48, 0x83, 0x79, 0x00, 0x00, 0x8b, 0xf2
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d50f41f610ab: BindingEntry = BindingEntry::new(
  super::specs_015::ID_d50f41f610ab,
  super::specs_015::ABI_d50f41f610ab,
  super::layouts_006::Layout_4e879bd75500,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x66, 0x0f, 0x1f, 0x44, 0x00, 0x00, 0x48, 0xc7, 0x87, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_76c7ac8b7bc4: BindingEntry = BindingEntry::new(
  super::specs_015::ID_76c7ac8b7bc4,
  super::specs_015::ABI_76c7ac8b7bc4,
  super::layouts_006::Layout_4e879bd75500,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x00, 0x48, 0x8b,
        0xd7
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 232u64
  })
);

pub static ENTRY_2116f4ef9616: BindingEntry = BindingEntry::new(
  super::specs_015::ID_2116f4ef9616,
  super::specs_015::ABI_2116f4ef9616,
  super::layouts_006::Layout_b63867d364fc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x0f, 0x85, 0x00, 0x00, 0x00, 0x00, 0x45, 0x33, 0xc0, 0x48, 0x8d,
        0x8b
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_96b9c8f77d19: BindingEntry = BindingEntry::new(
  super::specs_015::ID_96b9c8f77d19,
  super::specs_015::ABI_96b9c8f77d19,
  super::layouts_006::Layout_b63867d364fc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x00, 0x84, 0xc0, 0x79],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1721e207ab80: BindingEntry = BindingEntry::new(
  super::specs_015::ID_1721e207ab80,
  super::specs_015::ABI_1721e207ab80,
  super::layouts_006::Layout_b63867d364fc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x6c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83,
        0xec, 0x00, 0x48, 0x8b, 0x3d, 0x00, 0x00, 0x00, 0x00, 0x41, 0x0f, 0xb6, 0xe8, 0x0f, 0xb6, 0xda
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2e4e3b75859c: BindingEntry = BindingEntry::new(
  super::specs_015::ID_2e4e3b75859c,
  super::specs_015::ABI_2e4e3b75859c,
  super::layouts_006::Layout_b63867d364fc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0x47, 0x00, 0x3c, 0x00, 0x77],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1c05ea798a81: BindingEntry = BindingEntry::new(
  super::specs_015::ID_1c05ea798a81,
  super::specs_015::ABI_1c05ea798a81,
  super::layouts_006::Layout_b63867d364fc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe9, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x8e, 0x00, 0x00, 0x00, 0x00, 0x40, 0x84, 0xff
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2bebbc046a7b: BindingEntry = BindingEntry::new(
  super::specs_015::ID_2bebbc046a7b,
  super::specs_015::ABI_2bebbc046a7b,
  super::layouts_006::Layout_b63867d364fc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x8f, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48,
        0x8b, 0x87, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x18
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1275691998b8: BindingEntry = BindingEntry::new(
  super::specs_015::ID_1275691998b8,
  super::specs_015::ABI_1275691998b8,
  super::layouts_006::Layout_aa03057dd7c2,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 7u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_634756dbae05: BindingEntry = BindingEntry::new(
  super::specs_015::ID_634756dbae05,
  super::specs_015::ABI_634756dbae05,
  super::layouts_006::Layout_2304dba1b065,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x89, 0x05, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xf8],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 4688u64
  })
);

pub static ENTRY_2e030fd637ea: BindingEntry = BindingEntry::new(
  super::specs_015::ID_2e030fd637ea,
  super::specs_015::ABI_2e030fd637ea,
  super::layouts_006::Layout_2304dba1b065,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0xf8, 0x49, 0x8b, 0x4e],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_30bdaa480aed: BindingEntry = BindingEntry::new(
  super::specs_015::ID_30bdaa480aed,
  super::specs_015::ABI_30bdaa480aed,
  super::layouts_006::Layout_2304dba1b065,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x6c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83,
        0xec, 0x20, 0x0f, 0xb7, 0xda, 0x48, 0x8b, 0xf9, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xcb
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c7211ff9f159: BindingEntry = BindingEntry::new(
  super::specs_015::ID_c7211ff9f159,
  super::specs_015::ABI_c7211ff9f159,
  super::layouts_006::Layout_8f2bd71cc348,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_349db367389a: BindingEntry = BindingEntry::new(
  super::specs_015::ID_349db367389a,
  super::specs_015::ABI_349db367389a,
  super::layouts_006::Layout_1e1d53855d18,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xb0, 0x01, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8b, 0xc8
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_01a7b37197aa: BindingEntry = BindingEntry::new(
  super::specs_015::ID_01a7b37197aa,
  super::specs_015::ABI_01a7b37197aa,
  super::layouts_006::Layout_1e1d53855d18,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0xb2, 0x00, 0xeb, 0x00, 0x49, 0x8b, 0xd0
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_58aadf1e82b8: BindingEntry = BindingEntry::new(
  super::specs_015::ID_58aadf1e82b8,
  super::specs_015::ABI_58aadf1e82b8,
  super::layouts_006::Layout_1e1d53855d18,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x83, 0xec, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x0f, 0x84
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);
