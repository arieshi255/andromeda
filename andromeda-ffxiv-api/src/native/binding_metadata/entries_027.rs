#![allow(non_upper_case_globals)]

use crate::native::support::{
  BindingEntry, BindingRoute, DirectRoute, RelativeFollow, Signature, StaticIndirection, StaticRoute, TargetDomain,
  VirtualRoute
};

pub static ENTRY_61b00d726d45: BindingEntry = BindingEntry::new(
  super::specs_054::ID_61b00d726d45,
  super::specs_054::ABI_61b00d726d45,
  super::layouts_023::Layout_6750a84d5929,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x83, 0xec, 0x28, 0x48, 0x8b, 0x49, 0x08, 0x48, 0x85, 0xc9, 0x74, 0x0c
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b2fa05b73dd7: BindingEntry = BindingEntry::new(
  super::specs_054::ID_b2fa05b73dd7,
  super::specs_054::ABI_b2fa05b73dd7,
  super::layouts_023::Layout_6750a84d5929,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x4c, 0x24, 0x00, 0xeb, 0x5c],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9b6e1de8b759: BindingEntry = BindingEntry::new(
  super::specs_054::ID_9b6e1de8b759,
  super::specs_054::ABI_9b6e1de8b759,
  super::layouts_023::Layout_9cddb04f23c6,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5e2eaa342387: BindingEntry = BindingEntry::new(
  super::specs_054::ID_5e2eaa342387,
  super::specs_054::ABI_5e2eaa342387,
  super::layouts_023::Layout_629d6672ff5d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xdd, 0x8b, 0xf5],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6dbad5dcd8d8: BindingEntry = BindingEntry::new(
  super::specs_054::ID_6dbad5dcd8d8,
  super::specs_054::ABI_6dbad5dcd8d8,
  super::layouts_023::Layout_629d6672ff5d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(&[0x3b, 0x51, 0x08, 0x7d, 0x20], &[0xff, 0xff, 0xff, 0xff, 0xff])
      .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_403d4ff28278: BindingEntry = BindingEntry::new(
  super::specs_054::ID_403d4ff28278,
  super::specs_054::ABI_403d4ff28278,
  super::layouts_023::Layout_629d6672ff5d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xf7, 0xd7, 0x21, 0xbe],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0b827149bfd3: BindingEntry = BindingEntry::new(
  super::specs_054::ID_0b827149bfd3,
  super::specs_054::ABI_0b827149bfd3,
  super::layouts_023::Layout_629d6672ff5d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x84, 0x1e],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e6cd4f85a8a5: BindingEntry = BindingEntry::new(
  super::specs_054::ID_e6cd4f85a8a5,
  super::specs_054::ABI_e6cd4f85a8a5,
  super::layouts_023::Layout_629d6672ff5d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x00, 0x81, 0xbf],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_044257f42bf7: BindingEntry = BindingEntry::new(
  super::specs_054::ID_044257f42bf7,
  super::specs_054::ABI_044257f42bf7,
  super::layouts_024::Layout_80b9067cd835,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x44, 0x24, 0x00, 0x83, 0xc5],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_563043a5268c: BindingEntry = BindingEntry::new(
  super::specs_054::ID_563043a5268c,
  super::specs_054::ABI_563043a5268c,
  super::layouts_024::Layout_80b9067cd835,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(&[0x3b, 0x51, 0x08, 0x7d, 0x29], &[0xff, 0xff, 0xff, 0xff, 0xff])
      .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_955f4f50eace: BindingEntry = BindingEntry::new(
  super::specs_054::ID_955f4f50eace,
  super::specs_054::ABI_955f4f50eace,
  super::layouts_024::Layout_80b9067cd835,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x00, 0x48, 0x8b, 0xd9,
        0x48, 0x63, 0xfa, 0x49, 0x8b, 0xc8
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4e05b13be504: BindingEntry = BindingEntry::new(
  super::specs_054::ID_4e05b13be504,
  super::specs_054::ABI_4e05b13be504,
  super::layouts_024::Layout_80b9067cd835,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8d, 0x56, 0x5d],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_087153154eb4: BindingEntry = BindingEntry::new(
  super::specs_054::ID_087153154eb4,
  super::specs_054::ABI_087153154eb4,
  super::layouts_024::Layout_80b9067cd835,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xff, 0xc5, 0x89, 0x6c, 0x24, 0x70],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_81caa0392acd: BindingEntry = BindingEntry::new(
  super::specs_054::ID_81caa0392acd,
  super::specs_054::ABI_81caa0392acd,
  super::layouts_024::Layout_80b9067cd835,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x40, 0x84, 0xff, 0x41, 0x0f, 0x95, 0xc6],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_938c92f3c2a9: BindingEntry = BindingEntry::new(
  super::specs_054::ID_938c92f3c2a9,
  super::specs_054::ABI_938c92f3c2a9,
  super::layouts_024::Layout_ed925e13537f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 6u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1e1b3d2399fe: BindingEntry = BindingEntry::new(
  super::specs_054::ID_1e1b3d2399fe,
  super::specs_054::ABI_1e1b3d2399fe,
  super::layouts_024::Layout_ed925e13537f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c0be2c9c658d: BindingEntry = BindingEntry::new(
  super::specs_054::ID_c0be2c9c658d,
  super::specs_054::ABI_c0be2c9c658d,
  super::layouts_024::Layout_ed925e13537f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_71c6001be98a: BindingEntry = BindingEntry::new(
  super::specs_054::ID_71c6001be98a,
  super::specs_054::ABI_71c6001be98a,
  super::layouts_024::Layout_ed925e13537f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 5u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_afea2b357cf3: BindingEntry = BindingEntry::new(
  super::specs_054::ID_afea2b357cf3,
  super::specs_054::ABI_afea2b357cf3,
  super::layouts_024::Layout_ed925e13537f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6b3746180040: BindingEntry = BindingEntry::new(
  super::specs_054::ID_6b3746180040,
  super::specs_054::ABI_6b3746180040,
  super::layouts_024::Layout_ed925e13537f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 9u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_438946fd9bae: BindingEntry = BindingEntry::new(
  super::specs_054::ID_438946fd9bae,
  super::specs_054::ABI_438946fd9bae,
  super::layouts_024::Layout_ed925e13537f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 8u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4ac776132637: BindingEntry = BindingEntry::new(
  super::specs_054::ID_4ac776132637,
  super::specs_054::ABI_4ac776132637,
  super::layouts_024::Layout_ed925e13537f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_851bbc7dd785: BindingEntry = BindingEntry::new(
  super::specs_054::ID_851bbc7dd785,
  super::specs_054::ABI_851bbc7dd785,
  super::layouts_024::Layout_4911bbdf9885,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_80d338fa2542: BindingEntry = BindingEntry::new(
  super::specs_054::ID_80d338fa2542,
  super::specs_054::ABI_80d338fa2542,
  super::layouts_024::Layout_11a2ebf0aaca,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xb9, 0x00, 0x00, 0x00, 0x00, 0x66, 0x39, 0x4c, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d3421df55cbf: BindingEntry = BindingEntry::new(
  super::specs_054::ID_d3421df55cbf,
  super::specs_054::ABI_d3421df55cbf,
  super::layouts_024::Layout_11a2ebf0aaca,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x4c, 0x24, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x89, 0x6e
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6a5bf4ede911: BindingEntry = BindingEntry::new(
  super::specs_054::ID_6a5bf4ede911,
  super::specs_054::ABI_6a5bf4ede911,
  super::layouts_024::Layout_30fc4db1ad86,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x83, 0xf8, 0x00, 0x74, 0x00, 0x83, 0xf8, 0x00, 0x0f, 0x85, 0x00, 0x00, 0x00,
        0x00, 0x48, 0x8b, 0x06
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0xff, 0x00, 0xff, 0xff, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00,
        0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5bd0fd7772c6: BindingEntry = BindingEntry::new(
  super::specs_054::ID_5bd0fd7772c6,
  super::specs_054::ABI_5bd0fd7772c6,
  super::layouts_024::Layout_8f213773285e,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xff, 0x15, 0x00, 0x00, 0x00, 0x00, 0xc7, 0x44, 0x24
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 24u64
  })
);

pub static ENTRY_2a30f54fcad1: BindingEntry = BindingEntry::new(
  super::specs_054::ID_2a30f54fcad1,
  super::specs_054::ABI_2a30f54fcad1,
  super::layouts_024::Layout_2f33eedf05ab,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x10, 0x48, 0x89, 0x93
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 24u64
  })
);

pub static ENTRY_b5bc5c30a1b5: BindingEntry = BindingEntry::new(
  super::specs_054::ID_b5bc5c30a1b5,
  super::specs_054::ABI_b5bc5c30a1b5,
  super::layouts_024::Layout_3db81d32d2d3,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xff, 0x15, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x54, 0x24, 0x00,
        0x48, 0x8b, 0x08
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00,
        0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 24u64
  })
);

pub static ENTRY_a01957d5d14d: BindingEntry = BindingEntry::new(
  super::specs_054::ID_a01957d5d14d,
  super::specs_054::ABI_a01957d5d14d,
  super::layouts_024::Layout_abe8ea5589cf,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xff, 0x15, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x08, 0x48, 0x8b,
        0x01, 0x48, 0x83, 0xc4, 0x28, 0x48, 0xff, 0xa0, 0x10, 0x01, 0x00, 0x00
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 24u64
  })
);

pub static ENTRY_2d34c9cf0194: BindingEntry = BindingEntry::new(
  super::specs_054::ID_2d34c9cf0194,
  super::specs_054::ABI_2d34c9cf0194,
  super::layouts_024::Layout_12b35a5209bc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd8, 0x48, 0x8b, 0xcb, 0x48, 0x89, 0x9f
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a0593378ad66: BindingEntry = BindingEntry::new(
  super::specs_054::ID_a0593378ad66,
  super::specs_054::ABI_a0593378ad66,
  super::layouts_024::Layout_12b35a5209bc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x83, 0xec, 0x00, 0x48, 0x8b, 0xd9, 0xff, 0x15, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x8b
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d0b8b7165a7f: BindingEntry = BindingEntry::new(
  super::specs_054::ID_d0b8b7165a7f,
  super::specs_054::ABI_d0b8b7165a7f,
  super::layouts_024::Layout_12b35a5209bc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x83, 0xec, 0x28, 0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xff, 0x15, 0x00, 0x00, 0x00, 0x00, 0x48,
        0x8b, 0x08
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_fdec2001971f: BindingEntry = BindingEntry::new(
  super::specs_054::ID_fdec2001971f,
  super::specs_054::ABI_fdec2001971f,
  super::layouts_024::Layout_12b35a5209bc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x00, 0x48, 0x8d, 0x15, 0x00, 0x00, 0x00, 0x00, 0xeb
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_933cf445dcb4: BindingEntry = BindingEntry::new(
  super::specs_054::ID_933cf445dcb4,
  super::specs_054::ABI_933cf445dcb4,
  super::layouts_024::Layout_12b35a5209bc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x6c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83,
        0xec, 0x30, 0x48, 0x8b, 0xe9, 0x41, 0x8b, 0xd9, 0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x41, 0x8b, 0xf8
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f401bf5995da: BindingEntry = BindingEntry::new(
  super::specs_054::ID_f401bf5995da,
  super::specs_054::ABI_f401bf5995da,
  super::layouts_024::Layout_12b35a5209bc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x30, 0x48, 0x8b, 0xf1,
        0x8b, 0xfa, 0x48, 0x81, 0xc1
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e85d17135f96: BindingEntry = BindingEntry::new(
  super::specs_054::ID_e85d17135f96,
  super::specs_054::ABI_e85d17135f96,
  super::layouts_024::Layout_21f6f3af8d49,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6db5ce63e8ec: BindingEntry = BindingEntry::new(
  super::specs_054::ID_6db5ce63e8ec,
  super::specs_054::ABI_6db5ce63e8ec,
  super::layouts_024::Layout_21f6f3af8d49,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e7053c969a2b: BindingEntry = BindingEntry::new(
  super::specs_054::ID_e7053c969a2b,
  super::specs_054::ABI_e7053c969a2b,
  super::layouts_024::Layout_21f6f3af8d49,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_444392e9cf3e: BindingEntry = BindingEntry::new(
  super::specs_054::ID_444392e9cf3e,
  super::specs_054::ABI_444392e9cf3e,
  super::layouts_024::Layout_21f6f3af8d49,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_fcb667bc91dc: BindingEntry = BindingEntry::new(
  super::specs_054::ID_fcb667bc91dc,
  super::specs_054::ABI_fcb667bc91dc,
  super::layouts_024::Layout_1b08c717cd7c,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b9e338c3506c: BindingEntry = BindingEntry::new(
  super::specs_054::ID_b9e338c3506c,
  super::specs_054::ABI_b9e338c3506c,
  super::layouts_024::Layout_1b08c717cd7c,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x8b, 0x63, 0x00, 0x8b, 0xf0],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bdad795339ca: BindingEntry = BindingEntry::new(
  super::specs_054::ID_bdad795339ca,
  super::specs_054::ABI_bdad795339ca,
  super::layouts_024::Layout_1b08c717cd7c,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_46c9f8538817: BindingEntry = BindingEntry::new(
  super::specs_054::ID_46c9f8538817,
  super::specs_054::ABI_46c9f8538817,
  super::layouts_024::Layout_3b2663277012,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8d, 0x4d
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e061c7b55ead: BindingEntry = BindingEntry::new(
  super::specs_054::ID_e061c7b55ead,
  super::specs_054::ABI_e061c7b55ead,
  super::layouts_024::Layout_acd5eb16fd6c,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x48, 0x89, 0x44, 0x24, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48,
        0x83, 0xc4
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 96u64
  })
);

pub static ENTRY_7bd551529050: BindingEntry = BindingEntry::new(
  super::specs_054::ID_7bd551529050,
  super::specs_054::ABI_7bd551529050,
  super::layouts_024::Layout_29b26747f553,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xff, 0xce, 0x89, 0x74, 0x24],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_abca9d271be8: BindingEntry = BindingEntry::new(
  super::specs_054::ID_abca9d271be8,
  super::specs_054::ABI_abca9d271be8,
  super::layouts_024::Layout_b66c720d2b96,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7c5378c0c433: BindingEntry = BindingEntry::new(
  super::specs_054::ID_7c5378c0c433,
  super::specs_054::ABI_7c5378c0c433,
  super::layouts_024::Layout_86406c9dd907,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 15u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2f24205a907a: BindingEntry = BindingEntry::new(
  super::specs_054::ID_2f24205a907a,
  super::specs_054::ABI_2f24205a907a,
  super::layouts_024::Layout_a0d26a5eac40,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 7u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5e0e947d6d13: BindingEntry = BindingEntry::new(
  super::specs_054::ID_5e0e947d6d13,
  super::specs_054::ABI_5e0e947d6d13,
  super::layouts_024::Layout_a0d26a5eac40,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b02b2ba1f8cb: BindingEntry = BindingEntry::new(
  super::specs_055::ID_b02b2ba1f8cb,
  super::specs_055::ABI_b02b2ba1f8cb,
  super::layouts_024::Layout_a0d26a5eac40,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_02447f235c41: BindingEntry = BindingEntry::new(
  super::specs_055::ID_02447f235c41,
  super::specs_055::ABI_02447f235c41,
  super::layouts_024::Layout_a0d26a5eac40,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 13u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b3bd18521b9b: BindingEntry = BindingEntry::new(
  super::specs_055::ID_b3bd18521b9b,
  super::specs_055::ABI_b3bd18521b9b,
  super::layouts_024::Layout_0c76f5213129,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x20, 0x48, 0x8b, 0xda, 0x48, 0x8b, 0xf9, 0x48, 0x8b,
        0x52, 0x38
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3c6ea70ac89c: BindingEntry = BindingEntry::new(
  super::specs_055::ID_3c6ea70ac89c,
  super::specs_055::ABI_3c6ea70ac89c,
  super::layouts_024::Layout_df774cb00472,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b84ff3167fe1: BindingEntry = BindingEntry::new(
  super::specs_055::ID_b84ff3167fe1,
  super::specs_055::ABI_b84ff3167fe1,
  super::layouts_024::Layout_df774cb00472,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b766d34543b5: BindingEntry = BindingEntry::new(
  super::specs_055::ID_b766d34543b5,
  super::specs_055::ABI_b766d34543b5,
  super::layouts_024::Layout_df774cb00472,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_512f1b77d453: BindingEntry = BindingEntry::new(
  super::specs_055::ID_512f1b77d453,
  super::specs_055::ABI_512f1b77d453,
  super::layouts_024::Layout_df774cb00472,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2b0cf05e170b: BindingEntry = BindingEntry::new(
  super::specs_055::ID_2b0cf05e170b,
  super::specs_055::ABI_2b0cf05e170b,
  super::layouts_024::Layout_df774cb00472,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d04adffd79a9: BindingEntry = BindingEntry::new(
  super::specs_055::ID_d04adffd79a9,
  super::specs_055::ABI_d04adffd79a9,
  super::layouts_024::Layout_b123045bd38b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x05, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xcb, 0x48, 0x89, 0x07
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e283ae9360e7: BindingEntry = BindingEntry::new(
  super::specs_055::ID_e283ae9360e7,
  super::specs_055::ABI_e283ae9360e7,
  super::layouts_024::Layout_b123045bd38b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x63, 0x41, 0x48, 0x45, 0x33, 0xc9],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ceca6fb9ee88: BindingEntry = BindingEntry::new(
  super::specs_055::ID_ceca6fb9ee88,
  super::specs_055::ABI_ceca6fb9ee88,
  super::layouts_024::Layout_1de802dcb32a,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8cf846090343: BindingEntry = BindingEntry::new(
  super::specs_055::ID_8cf846090343,
  super::specs_055::ABI_8cf846090343,
  super::layouts_024::Layout_1de802dcb32a,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_89f40c81f564: BindingEntry = BindingEntry::new(
  super::specs_055::ID_89f40c81f564,
  super::specs_055::ABI_89f40c81f564,
  super::layouts_024::Layout_45b0d85b7fa4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xf8, 0x48, 0x89, 0xbb, 0x00, 0x00, 0x00, 0x00, 0xc7, 0x43, 0x00,
        0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00,
        0x00, 0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_580172d0400d: BindingEntry = BindingEntry::new(
  super::specs_055::ID_580172d0400d,
  super::specs_055::ABI_580172d0400d,
  super::layouts_024::Layout_45b0d85b7fa4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x41, 0x56, 0x48, 0x83, 0xec, 0x20, 0x48, 0x8d, 0x05
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c240befbdc70: BindingEntry = BindingEntry::new(
  super::specs_055::ID_c240befbdc70,
  super::specs_055::ABI_c240befbdc70,
  super::layouts_024::Layout_45b0d85b7fa4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x20, 0x8b, 0x41, 0x2c,
        0x48, 0x8b, 0xda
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

pub static ENTRY_b2ac69443924: BindingEntry = BindingEntry::new(
  super::specs_055::ID_b2ac69443924,
  super::specs_055::ABI_b2ac69443924,
  super::layouts_024::Layout_45b0d85b7fa4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0xc4, 0x48, 0x81, 0xec, 0x00, 0x00, 0x00, 0x00, 0x48, 0x89, 0x58, 0x10, 0x49, 0x8b, 0xd8
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_307e8605b6c2: BindingEntry = BindingEntry::new(
  super::specs_055::ID_307e8605b6c2,
  super::specs_055::ABI_307e8605b6c2,
  super::layouts_024::Layout_45b0d85b7fa4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x40, 0x53, 0x48, 0x83, 0xec, 0x20, 0x48, 0x63, 0x41, 0x28],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_294e4698baa0: BindingEntry = BindingEntry::new(
  super::specs_055::ID_294e4698baa0,
  super::specs_055::ABI_294e4698baa0,
  super::layouts_024::Layout_45b0d85b7fa4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x83, 0xec, 0x38, 0x4d, 0x8b, 0xc8, 0xc6, 0x44, 0x24, 0x00, 0x00, 0x4c, 0x8b, 0x41, 0x30
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ee44aee153ee: BindingEntry = BindingEntry::new(
  super::specs_055::ID_ee44aee153ee,
  super::specs_055::ABI_ee44aee153ee,
  super::layouts_024::Layout_45b0d85b7fa4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0xc4, 0x4c, 0x89, 0x48, 0x20, 0x4c, 0x89, 0x40, 0x18, 0x89, 0x50, 0x10, 0x48, 0x89, 0x48, 0x08,
        0x55, 0x53, 0x56, 0x57, 0x41, 0x54
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7c2dbce8694c: BindingEntry = BindingEntry::new(
  super::specs_055::ID_7c2dbce8694c,
  super::specs_055::ABI_7c2dbce8694c,
  super::layouts_024::Layout_45b0d85b7fa4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x83, 0xec, 0x48, 0x41, 0x8b, 0xc1],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_419d827b6073: BindingEntry = BindingEntry::new(
  super::specs_055::ID_419d827b6073,
  super::specs_055::ABI_419d827b6073,
  super::layouts_024::Layout_45b0d85b7fa4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x83, 0xec, 0x48, 0x48, 0x89, 0x54, 0x24, 0x00, 0x33, 0xd2],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9b6107c5446d: BindingEntry = BindingEntry::new(
  super::specs_055::ID_9b6107c5446d,
  super::specs_055::ABI_9b6107c5446d,
  super::layouts_024::Layout_45b0d85b7fa4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x4c, 0x89, 0x4c, 0x24, 0x00, 0x44, 0x89, 0x44, 0x24, 0x00, 0x48, 0x89, 0x4c,
        0x24, 0x00, 0x55, 0x56, 0x57, 0x41, 0x54, 0x41, 0x55, 0x41, 0x56, 0x41, 0x57, 0x48, 0x8d, 0xac, 0x24
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_92fdfcde4e9f: BindingEntry = BindingEntry::new(
  super::specs_055::ID_92fdfcde4e9f,
  super::specs_055::ABI_92fdfcde4e9f,
  super::layouts_024::Layout_45b0d85b7fa4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x83, 0xec, 0x38, 0x8b, 0x44, 0x24, 0x60, 0xc6, 0x44, 0x24, 0x00, 0x00, 0x89, 0x44, 0x24, 0x20, 0xe8,
        0x00, 0x00, 0x00, 0x00, 0x48, 0x83, 0xc4, 0x38, 0xc3, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc,
        0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0x66, 0x44, 0x89, 0x44, 0x24
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff,
        0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6cb54acdc32c: BindingEntry = BindingEntry::new(
  super::specs_055::ID_6cb54acdc32c,
  super::specs_055::ABI_6cb54acdc32c,
  super::layouts_024::Layout_45b0d85b7fa4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x66, 0x44, 0x89, 0x44, 0x24, 0x00, 0x48, 0x83, 0xec, 0x48, 0x33, 0xc0],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7768e1b1508e: BindingEntry = BindingEntry::new(
  super::specs_055::ID_7768e1b1508e,
  super::specs_055::ABI_7768e1b1508e,
  super::layouts_024::Layout_45b0d85b7fa4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x66, 0x44, 0x89, 0x44, 0x24, 0x00, 0x48, 0x83, 0xec, 0x48, 0x48, 0x89, 0x54, 0x24
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_87bb0fa0939e: BindingEntry = BindingEntry::new(
  super::specs_055::ID_87bb0fa0939e,
  super::specs_055::ABI_87bb0fa0939e,
  super::layouts_024::Layout_45b0d85b7fa4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x83, 0xec, 0x38, 0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b13c3fd10f64: BindingEntry = BindingEntry::new(
  super::specs_055::ID_b13c3fd10f64,
  super::specs_055::ABI_b13c3fd10f64,
  super::layouts_024::Layout_14da3b370cce,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x5b, 0x00, 0xf3, 0x0f, 0x11, 0x30
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_824feb5e15b7: BindingEntry = BindingEntry::new(
  super::specs_055::ID_824feb5e15b7,
  super::specs_055::ABI_824feb5e15b7,
  super::layouts_024::Layout_14da3b370cce,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x4d, 0x8b, 0x4e, 0x40],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bb990af4bfb2: BindingEntry = BindingEntry::new(
  super::specs_055::ID_bb990af4bfb2,
  super::specs_055::ABI_bb990af4bfb2,
  super::layouts_024::Layout_14da3b370cce,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8b, 0x8d, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x58, 0x08
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_fd3da27759e4: BindingEntry = BindingEntry::new(
  super::specs_055::ID_fd3da27759e4,
  super::specs_055::ABI_fd3da27759e4,
  super::layouts_024::Layout_14da3b370cce,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x05, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x4d, 0x8b, 0x4e, 0x40
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_dcffd844cfde: BindingEntry = BindingEntry::new(
  super::specs_055::ID_dcffd844cfde,
  super::specs_055::ABI_dcffd844cfde,
  super::layouts_024::Layout_14da3b370cce,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x28, 0x2f],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f39914ec5891: BindingEntry = BindingEntry::new(
  super::specs_055::ID_f39914ec5891,
  super::specs_055::ABI_f39914ec5891,
  super::layouts_024::Layout_14da3b370cce,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x6c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x48, 0x89, 0x7c,
        0x24, 0x00, 0x41, 0x56, 0x48, 0x83, 0xec, 0x30, 0x48, 0x8b, 0x01, 0x33, 0xff, 0x0f, 0x29, 0x74, 0x24, 0x00
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_df2b6060f01b: BindingEntry = BindingEntry::new(
  super::specs_055::ID_df2b6060f01b,
  super::specs_055::ABI_df2b6060f01b,
  super::layouts_024::Layout_14da3b370cce,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x8b, 0x01, 0x45, 0x33, 0xc0],
      &[0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1c31f12a8692: BindingEntry = BindingEntry::new(
  super::specs_055::ID_1c31f12a8692,
  super::specs_055::ABI_1c31f12a8692,
  super::layouts_024::Layout_14da3b370cce,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x20, 0x48, 0x8b, 0x01, 0x48, 0x8b, 0xd9, 0x48, 0x63,
        0x78, 0x30
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_886e65c4e779: BindingEntry = BindingEntry::new(
  super::specs_055::ID_886e65c4e779,
  super::specs_055::ABI_886e65c4e779,
  super::layouts_024::Layout_14da3b370cce,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x83, 0xec, 0x30, 0x48, 0x8b, 0x01, 0x48, 0x8b, 0xd9, 0x48, 0x89, 0x74, 0x24
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f8c2e4ca8290: BindingEntry = BindingEntry::new(
  super::specs_055::ID_f8c2e4ca8290,
  super::specs_055::ABI_f8c2e4ca8290,
  super::layouts_024::Layout_14da3b370cce,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x20, 0x0f, 0x28, 0x05
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_52b802163c63: BindingEntry = BindingEntry::new(
  super::specs_055::ID_52b802163c63,
  super::specs_055::ABI_52b802163c63,
  super::layouts_024::Layout_14da3b370cce,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x4c, 0x24, 0x00, 0x48, 0x8b, 0xd0, 0xe8, 0x00, 0x00, 0x00, 0x00,
        0x48, 0x83, 0xc4, 0x20
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00,
        0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4a45e31726ff: BindingEntry = BindingEntry::new(
  super::specs_055::ID_4a45e31726ff,
  super::specs_055::ABI_4a45e31726ff,
  super::layouts_024::Layout_14da3b370cce,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x83, 0xec, 0x20, 0x48, 0x8b, 0xd9, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x43, 0x18
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_73450403ecd8: BindingEntry = BindingEntry::new(
  super::specs_055::ID_73450403ecd8,
  super::specs_055::ABI_73450403ecd8,
  super::layouts_024::Layout_14da3b370cce,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0x01, 0x4c, 0x8b, 0xc1, 0x4c, 0x63, 0x48, 0x30, 0x48, 0x8b, 0x02, 0x48, 0x8b, 0x51, 0x08
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_30e4d66d1caa: BindingEntry = BindingEntry::new(
  super::specs_055::ID_30e4d66d1caa,
  super::specs_055::ABI_30e4d66d1caa,
  super::layouts_024::Layout_14da3b370cce,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0x01, 0x4c, 0x8b, 0xc1, 0x4c, 0x63, 0x48, 0x30, 0x48, 0x8b, 0x02, 0x48, 0x8b, 0x51, 0x18
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_00669fc7a39b: BindingEntry = BindingEntry::new(
  super::specs_055::ID_00669fc7a39b,
  super::specs_055::ABI_00669fc7a39b,
  super::layouts_024::Layout_14da3b370cce,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x8b, 0x01, 0x4c, 0x8b, 0xc9, 0x4c, 0x8b, 0x41, 0x08],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4cdad164396f: BindingEntry = BindingEntry::new(
  super::specs_055::ID_4cdad164396f,
  super::specs_055::ABI_4cdad164396f,
  super::layouts_024::Layout_14da3b370cce,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x4c, 0x8b, 0xdc, 0x53, 0x48, 0x81, 0xec, 0x00, 0x00, 0x00, 0x00, 0x80, 0x79, 0x39, 0x00
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f7b98b7d9306: BindingEntry = BindingEntry::new(
  super::specs_055::ID_f7b98b7d9306,
  super::specs_055::ABI_f7b98b7d9306,
  super::layouts_024::Layout_14da3b370cce,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x83, 0xec, 0x18, 0x80, 0x79, 0x38, 0x00],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6ed89513a3ae: BindingEntry = BindingEntry::new(
  super::specs_055::ID_6ed89513a3ae,
  super::specs_055::ABI_6ed89513a3ae,
  super::layouts_024::Layout_7745b31fc158,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x4c, 0x8b, 0xdc, 0x49, 0x89, 0x5b, 0x10, 0x49, 0x89, 0x6b, 0x18, 0x49, 0x89, 0x73, 0x20, 0x57, 0x41, 0x56,
        0x41, 0x57, 0x48, 0x83, 0xec, 0x40
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7ddafb642936: BindingEntry = BindingEntry::new(
  super::specs_055::ID_7ddafb642936,
  super::specs_055::ABI_7ddafb642936,
  super::layouts_024::Layout_7745b31fc158,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x40, 0x57, 0x48, 0x83, 0xec, 0x10, 0x48, 0x63, 0x79, 0x30],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_eb1db7ce4c35: BindingEntry = BindingEntry::new(
  super::specs_055::ID_eb1db7ce4c35,
  super::specs_055::ABI_eb1db7ce4c35,
  super::layouts_024::Layout_7745b31fc158,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x20, 0x48, 0x8b, 0x41,
        0x18, 0x49, 0x8b, 0xd8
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

pub static ENTRY_ef480ab82ec8: BindingEntry = BindingEntry::new(
  super::specs_055::ID_ef480ab82ec8,
  super::specs_055::ABI_ef480ab82ec8,
  super::layouts_024::Layout_7745b31fc158,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x80, 0x38, 0x00, 0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0x4b, 0x08
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c3c932953eb9: BindingEntry = BindingEntry::new(
  super::specs_055::ID_c3c932953eb9,
  super::specs_055::ABI_c3c932953eb9,
  super::layouts_024::Layout_7745b31fc158,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x89, 0x7c, 0x24, 0x00, 0x45, 0x0f, 0xb6, 0xd9],
      &[0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_cb9b9aa70a1d: BindingEntry = BindingEntry::new(
  super::specs_055::ID_cb9b9aa70a1d,
  super::specs_055::ABI_cb9b9aa70a1d,
  super::layouts_024::Layout_7745b31fc158,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x8b, 0xff, 0x85, 0xdb],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_09264dc9c755: BindingEntry = BindingEntry::new(
  super::specs_055::ID_09264dc9c755,
  super::specs_055::ABI_09264dc9c755,
  super::layouts_024::Layout_7745b31fc158,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x40, 0x57, 0x48, 0x83, 0xec, 0x10, 0x48, 0x63, 0xf9],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);
