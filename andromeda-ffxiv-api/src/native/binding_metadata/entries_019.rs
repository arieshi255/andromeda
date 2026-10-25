#![allow(non_upper_case_globals)]

use crate::native::support::{
  BindingEntry, BindingRoute, DirectRoute, RelativeFollow, Signature, TargetDomain, VirtualRoute
};

pub static ENTRY_1e64c8a08481: BindingEntry = BindingEntry::new(
  super::specs_038::ID_1e64c8a08481,
  super::specs_038::ABI_1e64c8a08481,
  super::layouts_019::Layout_0ca78cf61dde,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xd0, 0x48, 0x8b, 0xce, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x83, 0xbb
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_599266a0a27f: BindingEntry = BindingEntry::new(
  super::specs_038::ID_599266a0a27f,
  super::specs_038::ABI_599266a0a27f,
  super::layouts_019::Layout_0ca78cf61dde,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xc0, 0xb9, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x45, 0xf9
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c60c23a2cebf: BindingEntry = BindingEntry::new(
  super::specs_038::ID_c60c23a2cebf,
  super::specs_038::ABI_c60c23a2cebf,
  super::layouts_019::Layout_0ca78cf61dde,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x00, 0x41, 0x83, 0xce, 0x00, 0x0f, 0xb6, 0xb5
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d89cc9068f3a: BindingEntry = BindingEntry::new(
  super::specs_038::ID_d89cc9068f3a,
  super::specs_038::ABI_d89cc9068f3a,
  super::layouts_019::Layout_0ca78cf61dde,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x0f, 0xb6, 0x4c, 0x24, 0x00, 0x48, 0x8b, 0x74, 0x24, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1eb94c2ce67d: BindingEntry = BindingEntry::new(
  super::specs_038::ID_1eb94c2ce67d,
  super::specs_038::ABI_1eb94c2ce67d,
  super::layouts_019::Layout_4e345ba50cba,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x20, 0x33, 0xf6, 0x66,
        0xc7, 0x01
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ad06e9ba9529: BindingEntry = BindingEntry::new(
  super::specs_038::ID_ad06e9ba9529,
  super::specs_038::ABI_ad06e9ba9529,
  super::layouts_019::Layout_4e345ba50cba,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x07, 0xc7, 0x43, 0x00, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x03
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a3e3d999b9a9: BindingEntry = BindingEntry::new(
  super::specs_038::ID_a3e3d999b9a9,
  super::specs_038::ABI_a3e3d999b9a9,
  super::layouts_019::Layout_4e345ba50cba,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x41, 0x54, 0x41, 0x55, 0x41, 0x56, 0x41, 0x57, 0x48, 0x83, 0xec, 0x28, 0x80, 0x39, 0x00
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_fed8612ef798: BindingEntry = BindingEntry::new(
  super::specs_038::ID_fed8612ef798,
  super::specs_038::ABI_fed8612ef798,
  super::layouts_019::Layout_4e345ba50cba,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x56, 0x41, 0x54, 0x41, 0x55, 0x41, 0x57, 0x48, 0x83, 0xec, 0x48, 0x48, 0x8b, 0xf1
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_cc62e5f5a9f3: BindingEntry = BindingEntry::new(
  super::specs_038::ID_cc62e5f5a9f3,
  super::specs_038::ABI_cc62e5f5a9f3,
  super::layouts_019::Layout_be612eaa2369,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x66, 0x85, 0xff, 0x0f, 0x84],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2612b0e709e2: BindingEntry = BindingEntry::new(
  super::specs_038::ID_2612b0e709e2,
  super::specs_038::ABI_2612b0e709e2,
  super::layouts_019::Layout_be612eaa2369,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x45, 0x85, 0xe4, 0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x0d
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1bed76da7e0f: BindingEntry = BindingEntry::new(
  super::specs_038::ID_1bed76da7e0f,
  super::specs_038::ABI_1bed76da7e0f,
  super::layouts_019::Layout_be612eaa2369,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x73, 0x00, 0x85, 0xf6, 0x74, 0x00, 0x8b, 0xc6
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d9e0b0029d36: BindingEntry = BindingEntry::new(
  super::specs_038::ID_d9e0b0029d36,
  super::specs_038::ABI_d9e0b0029d36,
  super::layouts_019::Layout_be612eaa2369,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x15, 0x00, 0x00, 0x00, 0x00, 0x44, 0x8b, 0xc0
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_801146345b5b: BindingEntry = BindingEntry::new(
  super::specs_038::ID_801146345b5b,
  super::specs_038::ABI_801146345b5b,
  super::layouts_019::Layout_4c0d3fbc115b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x5c, 0x24, 0x00, 0x48, 0x83, 0xc4, 0x00, 0x5f, 0xc3, 0xff, 0x50
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_caf5e1763aaf: BindingEntry = BindingEntry::new(
  super::specs_038::ID_caf5e1763aaf,
  super::specs_038::ABI_caf5e1763aaf,
  super::layouts_019::Layout_4c0d3fbc115b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xd2, 0xc6, 0x44, 0x24, 0x00, 0x00, 0x84, 0xc0
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_21b4eb96c969: BindingEntry = BindingEntry::new(
  super::specs_038::ID_21b4eb96c969,
  super::specs_038::ABI_21b4eb96c969,
  super::layouts_019::Layout_12cfe4e8758f,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x85, 0xd2, 0x78, 0x2d, 0x83, 0xfa, 0x0a],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4af80eb10364: BindingEntry = BindingEntry::new(
  super::specs_038::ID_4af80eb10364,
  super::specs_038::ABI_4af80eb10364,
  super::layouts_019::Layout_12cfe4e8758f,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x45, 0x84, 0xc9, 0x74, 0x16, 0x45, 0x85, 0xc0],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_64c6891f263c: BindingEntry = BindingEntry::new(
  super::specs_038::ID_64c6891f263c,
  super::specs_038::ABI_64c6891f263c,
  super::layouts_019::Layout_5a5de980b65d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xff, 0x85, 0xc0, 0x75, 0x00, 0x44, 0x8b, 0xf7
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a0bb5bcb9519: BindingEntry = BindingEntry::new(
  super::specs_038::ID_a0bb5bcb9519,
  super::specs_038::ABI_a0bb5bcb9519,
  super::layouts_019::Layout_e80b985d10f7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x4c, 0x8b, 0xdc, 0x49, 0x89, 0x5b, 0x00, 0x55, 0x57, 0x41, 0x57, 0x48, 0x81, 0xec
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_443b484d5089: BindingEntry = BindingEntry::new(
  super::specs_038::ID_443b484d5089,
  super::specs_038::ABI_443b484d5089,
  super::layouts_019::Layout_e80b985d10f7,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b875fae7bbff: BindingEntry = BindingEntry::new(
  super::specs_038::ID_b875fae7bbff,
  super::specs_038::ABI_b875fae7bbff,
  super::layouts_019::Layout_e80b985d10f7,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 5u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_aab4f43a33ea: BindingEntry = BindingEntry::new(
  super::specs_038::ID_aab4f43a33ea,
  super::specs_038::ABI_aab4f43a33ea,
  super::layouts_019::Layout_e80b985d10f7,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_30cdbc332da9: BindingEntry = BindingEntry::new(
  super::specs_038::ID_30cdbc332da9,
  super::specs_038::ABI_30cdbc332da9,
  super::layouts_019::Layout_e80b985d10f7,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3179bbb400d8: BindingEntry = BindingEntry::new(
  super::specs_038::ID_3179bbb400d8,
  super::specs_038::ABI_3179bbb400d8,
  super::layouts_019::Layout_e80b985d10f7,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_26c06811e321: BindingEntry = BindingEntry::new(
  super::specs_038::ID_26c06811e321,
  super::specs_038::ABI_26c06811e321,
  super::layouts_019::Layout_53c92f697e0c,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x07, 0x48, 0x8b, 0xcf, 0xff, 0x90,
        0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd6, 0x48, 0x8b, 0x48, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0fb4fc5bcdd2: BindingEntry = BindingEntry::new(
  super::specs_038::ID_0fb4fc5bcdd2,
  super::specs_038::ABI_0fb4fc5bcdd2,
  super::layouts_019::Layout_53c92f697e0c,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x00, 0xb8, 0x00, 0x00, 0x00, 0x00, 0x66, 0x41, 0x39, 0x41
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e95fc03374ec: BindingEntry = BindingEntry::new(
  super::specs_038::ID_e95fc03374ec,
  super::specs_038::ABI_e95fc03374ec,
  super::layouts_019::Layout_53c92f697e0c,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x66, 0x0f, 0x6f, 0x05, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x8b
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0ba7a599bb62: BindingEntry = BindingEntry::new(
  super::specs_038::ID_0ba7a599bb62,
  super::specs_038::ABI_0ba7a599bb62,
  super::layouts_019::Layout_53c92f697e0c,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x83, 0xec, 0x00, 0x4c, 0x8b, 0x51, 0x00, 0x4d, 0x85, 0xd2, 0x0f, 0x84
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_98816c225475: BindingEntry = BindingEntry::new(
  super::specs_038::ID_98816c225475,
  super::specs_038::ABI_98816c225475,
  super::layouts_019::Layout_52a4cf3db1cc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x55, 0x56, 0x57, 0x41, 0x54, 0x41, 0x55, 0x41, 0x56, 0x41, 0x57, 0xb8, 0x00,
        0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x2b, 0xe0, 0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00,
        0x48, 0x33, 0xc4, 0x48, 0x89, 0x84, 0x24, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8d, 0x78
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00,
        0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_597e2b684cb1: BindingEntry = BindingEntry::new(
  super::specs_038::ID_597e2b684cb1,
  super::specs_038::ABI_597e2b684cb1,
  super::layouts_019::Layout_52a4cf3db1cc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x40, 0x80, 0xf5],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_160bb04878a4: BindingEntry = BindingEntry::new(
  super::specs_038::ID_160bb04878a4,
  super::specs_038::ABI_160bb04878a4,
  super::layouts_019::Layout_52a4cf3db1cc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x8b, 0xce, 0x44, 0x89, 0x6c, 0x24],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ad34f8acdb7f: BindingEntry = BindingEntry::new(
  super::specs_038::ID_ad34f8acdb7f,
  super::specs_038::ABI_ad34f8acdb7f,
  super::layouts_019::Layout_52a4cf3db1cc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x6c, 0x24, 0x00, 0x56, 0x41, 0x56, 0x41, 0x57, 0x48, 0x83, 0xec, 0x00, 0x4c, 0x8b, 0xf9, 0x0f,
        0xb6, 0xea
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_499a5feaf2bb: BindingEntry = BindingEntry::new(
  super::specs_038::ID_499a5feaf2bb,
  super::specs_038::ABI_499a5feaf2bb,
  super::layouts_019::Layout_35fc8058bb3a,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 10u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_83e4ca342be7: BindingEntry = BindingEntry::new(
  super::specs_038::ID_83e4ca342be7,
  super::specs_038::ABI_83e4ca342be7,
  super::layouts_019::Layout_b6495dcc0894,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x85, 0xc0, 0x75, 0x00, 0x39, 0x6c, 0x24],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a703afe81c38: BindingEntry = BindingEntry::new(
  super::specs_038::ID_a703afe81c38,
  super::specs_038::ABI_a703afe81c38,
  super::layouts_019::Layout_e63193419853,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x4c, 0x8b, 0xd1, 0x41, 0x83, 0xf9, 0x06],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7bc2af6df3f3: BindingEntry = BindingEntry::new(
  super::specs_038::ID_7bc2af6df3f3,
  super::specs_038::ABI_7bc2af6df3f3,
  super::layouts_019::Layout_f31f09c28244,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0xb4, 0x24, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xc0
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_cfda4888289a: BindingEntry = BindingEntry::new(
  super::specs_038::ID_cfda4888289a,
  super::specs_038::ABI_cfda4888289a,
  super::layouts_019::Layout_f31f09c28244,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x40, 0x0f, 0xb6, 0xff, 0x41, 0x0f, 0x45, 0xfd, 0xff, 0xc3
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9e8eaa84969b: BindingEntry = BindingEntry::new(
  super::specs_038::ID_9e8eaa84969b,
  super::specs_038::ABI_9e8eaa84969b,
  super::layouts_019::Layout_dfb2541a9fcc,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 15u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ed8eac470028: BindingEntry = BindingEntry::new(
  super::specs_038::ID_ed8eac470028,
  super::specs_038::ABI_ed8eac470028,
  super::layouts_019::Layout_24541b2ca56f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 6u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e6b01af5ddbd: BindingEntry = BindingEntry::new(
  super::specs_038::ID_e6b01af5ddbd,
  super::specs_038::ABI_e6b01af5ddbd,
  super::layouts_019::Layout_24541b2ca56f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 5u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f23561b7a527: BindingEntry = BindingEntry::new(
  super::specs_038::ID_f23561b7a527,
  super::specs_038::ABI_f23561b7a527,
  super::layouts_019::Layout_24541b2ca56f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 8u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9c8842bceb95: BindingEntry = BindingEntry::new(
  super::specs_038::ID_9c8842bceb95,
  super::specs_038::ABI_9c8842bceb95,
  super::layouts_019::Layout_24541b2ca56f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 7u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_474bbd210604: BindingEntry = BindingEntry::new(
  super::specs_038::ID_474bbd210604,
  super::specs_038::ABI_474bbd210604,
  super::layouts_019::Layout_24541b2ca56f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 11u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_184cfccf59ad: BindingEntry = BindingEntry::new(
  super::specs_038::ID_184cfccf59ad,
  super::specs_038::ABI_184cfccf59ad,
  super::layouts_019::Layout_24541b2ca56f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 12u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1e59ff81d778: BindingEntry = BindingEntry::new(
  super::specs_038::ID_1e59ff81d778,
  super::specs_038::ABI_1e59ff81d778,
  super::layouts_019::Layout_24541b2ca56f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2e8ebfb9b1f1: BindingEntry = BindingEntry::new(
  super::specs_038::ID_2e8ebfb9b1f1,
  super::specs_038::ABI_2e8ebfb9b1f1,
  super::layouts_019::Layout_24541b2ca56f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 14u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4eaa2a416eff: BindingEntry = BindingEntry::new(
  super::specs_038::ID_4eaa2a416eff,
  super::specs_038::ABI_4eaa2a416eff,
  super::layouts_019::Layout_24541b2ca56f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 13u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5d15a4f28668: BindingEntry = BindingEntry::new(
  super::specs_038::ID_5d15a4f28668,
  super::specs_038::ABI_5d15a4f28668,
  super::layouts_019::Layout_24541b2ca56f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bf5833f10857: BindingEntry = BindingEntry::new(
  super::specs_038::ID_bf5833f10857,
  super::specs_038::ABI_bf5833f10857,
  super::layouts_019::Layout_5beb57d30696,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0xba, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xcd, 0x0f, 0x94, 0xc3
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c9bb690c4352: BindingEntry = BindingEntry::new(
  super::specs_038::ID_c9bb690c4352,
  super::specs_038::ABI_c9bb690c4352,
  super::layouts_019::Layout_cf61060c493e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x80, 0xa6, 0x00, 0x00, 0x00, 0x00, 0x00, 0xb8
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_acfe7c98b43d: BindingEntry = BindingEntry::new(
  super::specs_038::ID_acfe7c98b43d,
  super::specs_038::ABI_acfe7c98b43d,
  super::layouts_019::Layout_cf61060c493e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xcd, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xf0
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_01fc62663633: BindingEntry = BindingEntry::new(
  super::specs_039::ID_01fc62663633,
  super::specs_039::ABI_01fc62663633,
  super::layouts_019::Layout_cf61060c493e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x45, 0x33, 0xe4, 0x41, 0x8b, 0xcc, 0x48, 0x85, 0xf6
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3d5d9dea276a: BindingEntry = BindingEntry::new(
  super::specs_039::ID_3d5d9dea276a,
  super::specs_039::ABI_3d5d9dea276a,
  super::layouts_019::Layout_cf61060c493e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xff, 0x48, 0x85, 0xf6, 0x8b, 0xcf],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_191978b4ddcc: BindingEntry = BindingEntry::new(
  super::specs_039::ID_191978b4ddcc,
  super::specs_039::ABI_191978b4ddcc,
  super::layouts_019::Layout_cf61060c493e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x8d, 0x54, 0x24, 0x00, 0x48, 0x8b, 0xcf, 0xe8, 0x00, 0x00, 0x00, 0x00,
        0x48, 0x8b, 0xd0
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00,
        0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7f760ce28ec0: BindingEntry = BindingEntry::new(
  super::specs_039::ID_7f760ce28ec0,
  super::specs_039::ABI_7f760ce28ec0,
  super::layouts_019::Layout_cf61060c493e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x85, 0xd2, 0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x53, 0x48, 0x83, 0xec, 0x00, 0x48, 0x8b, 0xd9, 0x48,
        0x8b, 0xca
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_27d40fff652f: BindingEntry = BindingEntry::new(
  super::specs_039::ID_27d40fff652f,
  super::specs_039::ABI_27d40fff652f,
  super::layouts_019::Layout_cf61060c493e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x45, 0x8d, 0x44, 0x24, 0x00, 0x48, 0x8b, 0xd7
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6dd8e487dffe: BindingEntry = BindingEntry::new(
  super::specs_039::ID_6dd8e487dffe,
  super::specs_039::ABI_6dd8e487dffe,
  super::layouts_019::Layout_cf61060c493e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8d, 0x8e, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48,
        0x8b, 0x8e, 0x00, 0x00, 0x00, 0x00, 0x85, 0xc0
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

pub static ENTRY_ea36b237465c: BindingEntry = BindingEntry::new(
  super::specs_039::ID_ea36b237465c,
  super::specs_039::ABI_ea36b237465c,
  super::layouts_019::Layout_cf61060c493e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x66, 0x0f, 0x6f, 0x05, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0xbb
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9333292855a1: BindingEntry = BindingEntry::new(
  super::specs_039::ID_9333292855a1,
  super::specs_039::ABI_9333292855a1,
  super::layouts_019::Layout_cf61060c493e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xba, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xcb, 0xe8, 0x00, 0x00, 0x00, 0x00,
        0x48, 0x8b, 0xc8, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0xb8
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00,
        0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c00b4cafcf55: BindingEntry = BindingEntry::new(
  super::specs_039::ID_c00b4cafcf55,
  super::specs_039::ABI_c00b4cafcf55,
  super::layouts_019::Layout_7a25f2a7a45a,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 5u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bec7e325e327: BindingEntry = BindingEntry::new(
  super::specs_039::ID_bec7e325e327,
  super::specs_039::ABI_bec7e325e327,
  super::layouts_019::Layout_7a25f2a7a45a,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9d04518659ce: BindingEntry = BindingEntry::new(
  super::specs_039::ID_9d04518659ce,
  super::specs_039::ABI_9d04518659ce,
  super::layouts_019::Layout_7a25f2a7a45a,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2c4a844d551c: BindingEntry = BindingEntry::new(
  super::specs_039::ID_2c4a844d551c,
  super::specs_039::ABI_2c4a844d551c,
  super::layouts_019::Layout_7a25f2a7a45a,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8f66d8d40fea: BindingEntry = BindingEntry::new(
  super::specs_039::ID_8f66d8d40fea,
  super::specs_039::ABI_8f66d8d40fea,
  super::layouts_019::Layout_7a25f2a7a45a,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a754b88835f6: BindingEntry = BindingEntry::new(
  super::specs_039::ID_a754b88835f6,
  super::specs_039::ABI_a754b88835f6,
  super::layouts_019::Layout_5ea67d632760,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_148a41839985: BindingEntry = BindingEntry::new(
  super::specs_039::ID_148a41839985,
  super::specs_039::ABI_148a41839985,
  super::layouts_019::Layout_5ea67d632760,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5431f7b5c471: BindingEntry = BindingEntry::new(
  super::specs_039::ID_5431f7b5c471,
  super::specs_039::ABI_5431f7b5c471,
  super::layouts_019::Layout_5ea67d632760,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b49e47b46599: BindingEntry = BindingEntry::new(
  super::specs_039::ID_b49e47b46599,
  super::specs_039::ABI_b49e47b46599,
  super::layouts_019::Layout_5ea67d632760,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_426b8f3bdbb9: BindingEntry = BindingEntry::new(
  super::specs_039::ID_426b8f3bdbb9,
  super::specs_039::ABI_426b8f3bdbb9,
  super::layouts_019::Layout_dee3946dd377,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xc0, 0x75, 0x00, 0x8b, 0xd3],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_702cd41e83aa: BindingEntry = BindingEntry::new(
  super::specs_039::ID_702cd41e83aa,
  super::specs_039::ABI_702cd41e83aa,
  super::layouts_019::Layout_7eec835052a1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x42, 0x4c, 0x8b, 0xc6],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bdda169ff19e: BindingEntry = BindingEntry::new(
  super::specs_039::ID_bdda169ff19e,
  super::specs_039::ABI_bdda169ff19e,
  super::layouts_019::Layout_7eec835052a1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb7, 0x44, 0x37, 0x00],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_66ea42f1e389: BindingEntry = BindingEntry::new(
  super::specs_039::ID_66ea42f1e389,
  super::specs_039::ABI_66ea42f1e389,
  super::layouts_019::Layout_7eec835052a1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x41, 0x56, 0x48, 0x83, 0xec, 0x00, 0x80, 0xb9, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x4c, 0x8b, 0xf2
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00,
        0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_96d408f2cd9c: BindingEntry = BindingEntry::new(
  super::specs_039::ID_96d408f2cd9c,
  super::specs_039::ABI_96d408f2cd9c,
  super::layouts_019::Layout_7eec835052a1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x8b, 0x00, 0x00, 0x00, 0x00, 0xe8,
        0x00, 0x00, 0x00, 0x00, 0x8b, 0xd0, 0x44, 0x89, 0x6c, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_810de1c75001: BindingEntry = BindingEntry::new(
  super::specs_039::ID_810de1c75001,
  super::specs_039::ABI_810de1c75001,
  super::layouts_019::Layout_7eec835052a1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0x7c, 0x24, 0x00, 0xeb, 0x34],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d8cce7b14435: BindingEntry = BindingEntry::new(
  super::specs_039::ID_d8cce7b14435,
  super::specs_039::ABI_d8cce7b14435,
  super::layouts_019::Layout_7eec835052a1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8b, 0x45, 0x00, 0x66, 0x83, 0xf9
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_cfd3990a85fe: BindingEntry = BindingEntry::new(
  super::specs_039::ID_cfd3990a85fe,
  super::specs_039::ABI_cfd3990a85fe,
  super::layouts_019::Layout_7eec835052a1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x55, 0x56, 0x57, 0x48, 0x81, 0xec, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x05,
        0x00, 0x00, 0x00, 0x00, 0x48, 0x33, 0xc4, 0x48, 0x89, 0x84, 0x24, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x02,
        0x41, 0x0f, 0xb7, 0xe9
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff,
        0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3f160c508d2f: BindingEntry = BindingEntry::new(
  super::specs_039::ID_3f160c508d2f,
  super::specs_039::ABI_3f160c508d2f,
  super::layouts_019::Layout_7eec835052a1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0xba, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7b173f432135: BindingEntry = BindingEntry::new(
  super::specs_039::ID_7b173f432135,
  super::specs_039::ABI_7b173f432135,
  super::layouts_019::Layout_a4102164b10e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x83, 0xb9, 0x00, 0x00, 0x00, 0x00, 0x00, 0x7e, 0x00, 0x48, 0x8b, 0x41],
      &[0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4d25a9316458: BindingEntry = BindingEntry::new(
  super::specs_039::ID_4d25a9316458,
  super::specs_039::ABI_4d25a9316458,
  super::layouts_019::Layout_a4102164b10e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x8b, 0x41, 0x00, 0x48, 0x85, 0xc0, 0x75, 0x00, 0x48, 0x63, 0x81],
      &[0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_afc6ec12b189: BindingEntry = BindingEntry::new(
  super::specs_039::ID_afc6ec12b189,
  super::specs_039::ABI_afc6ec12b189,
  super::layouts_019::Layout_a4102164b10e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x3b, 0xc7, 0x7c, 0x00, 0x8d, 0x47],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_357f702019a2: BindingEntry = BindingEntry::new(
  super::specs_039::ID_357f702019a2,
  super::specs_039::ABI_357f702019a2,
  super::layouts_019::Layout_a4102164b10e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xfe, 0x4c, 0x8d, 0xb3],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d57a274bf7ba: BindingEntry = BindingEntry::new(
  super::specs_039::ID_d57a274bf7ba,
  super::specs_039::ABI_d57a274bf7ba,
  super::layouts_019::Layout_a4102164b10e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x83, 0xec, 0x38, 0x48, 0x89, 0x91, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0xc9
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7c7e6d5805f3: BindingEntry = BindingEntry::new(
  super::specs_039::ID_7c7e6d5805f3,
  super::specs_039::ABI_7c7e6d5805f3,
  super::layouts_019::Layout_a4102164b10e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0x47, 0x00, 0x41, 0x8b, 0x50],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_fbe5f9d266b8: BindingEntry = BindingEntry::new(
  super::specs_039::ID_fbe5f9d266b8,
  super::specs_039::ABI_fbe5f9d266b8,
  super::layouts_019::Layout_a4102164b10e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x83, 0x79, 0x00, 0x00, 0x74, 0x00, 0x3b, 0x91],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c3bccc407f94: BindingEntry = BindingEntry::new(
  super::specs_039::ID_c3bccc407f94,
  super::specs_039::ABI_c3bccc407f94,
  super::layouts_019::Layout_a4102164b10e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x20, 0x48, 0x83, 0x79, 0x00, 0x00, 0x8b, 0xfa, 0x48,
        0x8b, 0xd9, 0x74, 0x00, 0x3b, 0x91
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_995e60a729ff: BindingEntry = BindingEntry::new(
  super::specs_039::ID_995e60a729ff,
  super::specs_039::ABI_995e60a729ff,
  super::layouts_019::Layout_a4102164b10e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x6c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83,
        0xec, 0x30, 0x0f, 0x10, 0x02, 0x48, 0x8b, 0xf1
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c3d74895ed04: BindingEntry = BindingEntry::new(
  super::specs_039::ID_c3d74895ed04,
  super::specs_039::ABI_c3d74895ed04,
  super::layouts_019::Layout_a4102164b10e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe9, 0x00, 0x00, 0x00, 0x00, 0x32, 0xc0, 0x89, 0x91],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_26066375e383: BindingEntry = BindingEntry::new(
  super::specs_039::ID_26066375e383,
  super::specs_039::ABI_26066375e383,
  super::layouts_019::Layout_2f4b77df71c2,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x80, 0x3d, 0x00, 0x00, 0x00, 0x00, 0x00, 0x74,
        0x29
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1f3a3aface02: BindingEntry = BindingEntry::new(
  super::specs_039::ID_1f3a3aface02,
  super::specs_039::ABI_1f3a3aface02,
  super::layouts_019::Layout_2f4b77df71c2,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0xc1, 0x48, 0x8b, 0x89, 0x00, 0x00, 0x00, 0x00, 0x48, 0x3b, 0xd1
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f78e30ea9743: BindingEntry = BindingEntry::new(
  super::specs_039::ID_f78e30ea9743,
  super::specs_039::ABI_f78e30ea9743,
  super::layouts_020::Layout_25317ab480bc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x21, 0x48, 0x8b, 0x4f, 0x10
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2dcb0104454b: BindingEntry = BindingEntry::new(
  super::specs_039::ID_2dcb0104454b,
  super::specs_039::ABI_2dcb0104454b,
  super::layouts_020::Layout_25317ab480bc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x39, 0x43, 0x30, 0x75, 0x08],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4bf8f21a725f: BindingEntry = BindingEntry::new(
  super::specs_039::ID_4bf8f21a725f,
  super::specs_039::ABI_4bf8f21a725f,
  super::layouts_020::Layout_25317ab480bc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x2f, 0x33],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_61128154ec65: BindingEntry = BindingEntry::new(
  super::specs_039::ID_61128154ec65,
  super::specs_039::ABI_61128154ec65,
  super::layouts_020::Layout_25317ab480bc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x00, 0x8b, 0xcf, 0x83, 0xe9
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e3b3a906bda5: BindingEntry = BindingEntry::new(
  super::specs_039::ID_e3b3a906bda5,
  super::specs_039::ABI_e3b3a906bda5,
  super::layouts_020::Layout_25317ab480bc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x45, 0x0f, 0xb7, 0xc5],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1f17aeaad5c4: BindingEntry = BindingEntry::new(
  super::specs_039::ID_1f17aeaad5c4,
  super::specs_039::ABI_1f17aeaad5c4,
  super::layouts_020::Layout_e4952bf29122,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x45, 0x84, 0xff, 0x74, 0x08, 0x49, 0x8b, 0xce
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ccaad929aa3d: BindingEntry = BindingEntry::new(
  super::specs_039::ID_ccaad929aa3d,
  super::specs_039::ABI_ccaad929aa3d,
  super::layouts_020::Layout_e4952bf29122,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x80, 0xbe, 0x00, 0x00, 0x00, 0x00, 0x00, 0x74, 0x0c
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2a804fe0f02c: BindingEntry = BindingEntry::new(
  super::specs_039::ID_2a804fe0f02c,
  super::specs_039::ABI_2a804fe0f02c,
  super::layouts_020::Layout_ae2538dbee6a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x4b, 0x00, 0x00, 0x00, 0x00, 0xff, 0x90, 0x00, 0x00, 0x00, 0x00,
        0x48, 0x8b, 0xc8, 0x33, 0xd2, 0x48, 0x83, 0xc4
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_362828139042: BindingEntry = BindingEntry::new(
  super::specs_039::ID_362828139042,
  super::specs_039::ABI_362828139042,
  super::layouts_020::Layout_ae2538dbee6a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xcf, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xcf, 0xe8, 0x00,
        0x00, 0x00, 0x00, 0x84, 0xc0
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00,
        0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c1febf5444ac: BindingEntry = BindingEntry::new(
  super::specs_039::ID_c1febf5444ac,
  super::specs_039::ABI_c1febf5444ac,
  super::layouts_020::Layout_4ec95d60556a,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 121u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b7279d59648f: BindingEntry = BindingEntry::new(
  super::specs_039::ID_b7279d59648f,
  super::specs_039::ABI_b7279d59648f,
  super::layouts_020::Layout_4ec95d60556a,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 119u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_233f6f96bcf0: BindingEntry = BindingEntry::new(
  super::specs_039::ID_233f6f96bcf0,
  super::specs_039::ABI_233f6f96bcf0,
  super::layouts_020::Layout_4ec95d60556a,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 122u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);
