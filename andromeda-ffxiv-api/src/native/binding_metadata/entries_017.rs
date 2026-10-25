#![allow(non_upper_case_globals)]

use crate::native::support::{
  BindingEntry, BindingRoute, DirectRoute, RelativeFollow, Signature, TargetDomain, VirtualRoute
};

pub static ENTRY_a7ed272c2959: BindingEntry = BindingEntry::new(
  super::specs_034::ID_a7ed272c2959,
  super::specs_034::ABI_a7ed272c2959,
  super::layouts_017::Layout_777cd9387c69,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_584c8557de3a: BindingEntry = BindingEntry::new(
  super::specs_034::ID_584c8557de3a,
  super::specs_034::ABI_584c8557de3a,
  super::layouts_017::Layout_777cd9387c69,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 5u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_63466b1230ba: BindingEntry = BindingEntry::new(
  super::specs_034::ID_63466b1230ba,
  super::specs_034::ABI_63466b1230ba,
  super::layouts_017::Layout_777cd9387c69,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 10u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b80433b32656: BindingEntry = BindingEntry::new(
  super::specs_034::ID_b80433b32656,
  super::specs_034::ABI_b80433b32656,
  super::layouts_017::Layout_777cd9387c69,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b5942c56e51e: BindingEntry = BindingEntry::new(
  super::specs_034::ID_b5942c56e51e,
  super::specs_034::ABI_b5942c56e51e,
  super::layouts_017::Layout_777cd9387c69,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 7u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b78ef8fffba5: BindingEntry = BindingEntry::new(
  super::specs_034::ID_b78ef8fffba5,
  super::specs_034::ABI_b78ef8fffba5,
  super::layouts_017::Layout_777cd9387c69,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e8699af14b2e: BindingEntry = BindingEntry::new(
  super::specs_034::ID_e8699af14b2e,
  super::specs_034::ABI_e8699af14b2e,
  super::layouts_017::Layout_6e04871e3ad1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x27, 0x49, 0x8b, 0x07],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b0fedd95d5df: BindingEntry = BindingEntry::new(
  super::specs_034::ID_b0fedd95d5df,
  super::specs_034::ABI_b0fedd95d5df,
  super::layouts_017::Layout_6e04871e3ad1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x0f, 0x45, 0x33, 0xff],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_67c0b52865ca: BindingEntry = BindingEntry::new(
  super::specs_034::ID_67c0b52865ca,
  super::specs_034::ABI_67c0b52865ca,
  super::layouts_017::Layout_6e04871e3ad1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x41, 0x8b, 0x57, 0x30, 0x45, 0x33, 0xc0
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_adf7c8570981: BindingEntry = BindingEntry::new(
  super::specs_034::ID_adf7c8570981,
  super::specs_034::ABI_adf7c8570981,
  super::layouts_017::Layout_1a5ff992460a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x3b, 0x51, 0x10, 0x73, 0x0f, 0x8b, 0xc2, 0x48, 0x83, 0xc0, 0x0b],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5e409dca667d: BindingEntry = BindingEntry::new(
  super::specs_034::ID_5e409dca667d,
  super::specs_034::ABI_5e409dca667d,
  super::layouts_017::Layout_2804bd8cb625,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x89, 0x7b, 0x00, 0xc6, 0x43],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d2d46973bc60: BindingEntry = BindingEntry::new(
  super::specs_034::ID_d2d46973bc60,
  super::specs_034::ABI_d2d46973bc60,
  super::layouts_017::Layout_2804bd8cb625,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe9, 0x00, 0x00, 0x00, 0x00, 0x33, 0xd2, 0x48, 0x83, 0xc4, 0x28],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d6671dcd9442: BindingEntry = BindingEntry::new(
  super::specs_034::ID_d6671dcd9442,
  super::specs_034::ABI_d6671dcd9442,
  super::layouts_017::Layout_ac0abe97fa88,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 11u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a764c50e08d9: BindingEntry = BindingEntry::new(
  super::specs_034::ID_a764c50e08d9,
  super::specs_034::ABI_a764c50e08d9,
  super::layouts_017::Layout_4d7cd63f391d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x83, 0xec, 0x38, 0x41, 0xb1, 0x09],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ce7aebed5f0f: BindingEntry = BindingEntry::new(
  super::specs_034::ID_ce7aebed5f0f,
  super::specs_034::ABI_ce7aebed5f0f,
  super::layouts_017::Layout_4d7cd63f391d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x83, 0x00, 0x00, 0x00, 0x00, 0x48,
        0x85, 0xc0, 0x74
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

pub static ENTRY_ba6abaadfd3d: BindingEntry = BindingEntry::new(
  super::specs_034::ID_ba6abaadfd3d,
  super::specs_034::ABI_ba6abaadfd3d,
  super::layouts_017::Layout_4d7cd63f391d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x93, 0x00, 0x00, 0x00, 0x00, 0x48,
        0x8b, 0xce, 0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x83
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_aed937337e36: BindingEntry = BindingEntry::new(
  super::specs_034::ID_aed937337e36,
  super::specs_034::ABI_aed937337e36,
  super::layouts_017::Layout_3450eae195eb,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xb3, 0x01, 0x88, 0x5c, 0x24, 0x60],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c38016b435bb: BindingEntry = BindingEntry::new(
  super::specs_034::ID_c38016b435bb,
  super::specs_034::ABI_c38016b435bb,
  super::layouts_017::Layout_3450eae195eb,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x40, 0x88, 0xb7, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x0b, 0xc6, 0x87, 0x00, 0x00,
        0x00, 0x00, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00,
        0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_67c2402a1fdd: BindingEntry = BindingEntry::new(
  super::specs_034::ID_67c2402a1fdd,
  super::specs_034::ABI_67c2402a1fdd,
  super::layouts_017::Layout_3450eae195eb,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xc0, 0x48, 0x83, 0xc4, 0x20, 0x5b, 0xc3, 0xb8, 0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_59c4383461d8: BindingEntry = BindingEntry::new(
  super::specs_034::ID_59c4383461d8,
  super::specs_034::ABI_59c4383461d8,
  super::layouts_017::Layout_8301c42f784d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xcb, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x66, 0x39, 0x47, 0x20
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b43a57266097: BindingEntry = BindingEntry::new(
  super::specs_034::ID_b43a57266097,
  super::specs_034::ABI_b43a57266097,
  super::layouts_017::Layout_8301c42f784d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x7d, 0xbf],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8fb575eeb073: BindingEntry = BindingEntry::new(
  super::specs_034::ID_8fb575eeb073,
  super::specs_034::ABI_8fb575eeb073,
  super::layouts_017::Layout_8301c42f784d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x8b, 0x41, 0x08, 0x48, 0x89, 0x41, 0x10, 0x33, 0xc0],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_30716933a754: BindingEntry = BindingEntry::new(
  super::specs_034::ID_30716933a754,
  super::specs_034::ABI_30716933a754,
  super::layouts_017::Layout_8301c42f784d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x80, 0x8f, 0x00, 0x00, 0x00, 0x00, 0x00, 0x33, 0xf6, 0x80, 0x8f, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x41, 0xb0, 0x00, 0x80, 0x8f, 0x00, 0x00, 0x00, 0x00, 0x00, 0xba
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00,
        0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7a44a9f751fe: BindingEntry = BindingEntry::new(
  super::specs_034::ID_7a44a9f751fe,
  super::specs_034::ABI_7a44a9f751fe,
  super::layouts_017::Layout_8301c42f784d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3aa68c0f92cc: BindingEntry = BindingEntry::new(
  super::specs_034::ID_3aa68c0f92cc,
  super::specs_034::ABI_3aa68c0f92cc,
  super::layouts_017::Layout_8301c42f784d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x86, 0x00, 0x00, 0x00, 0x00, 0x48, 0x2b, 0x86, 0x00, 0x00, 0x00,
        0x00, 0x48, 0xc1, 0xf8, 0x04
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00,
        0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d3bfe61a77de: BindingEntry = BindingEntry::new(
  super::specs_034::ID_d3bfe61a77de,
  super::specs_034::ABI_d3bfe61a77de,
  super::layouts_017::Layout_05e3c9ae793b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x85, 0xd2, 0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0xdc, 0x55, 0x41, 0x54
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ac9cbdb3deb8: BindingEntry = BindingEntry::new(
  super::specs_034::ID_ac9cbdb3deb8,
  super::specs_034::ABI_ac9cbdb3deb8,
  super::layouts_017::Layout_c4845524906e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x83, 0xec, 0x28, 0x33, 0xc0, 0x4c, 0x8d, 0x41, 0x4a],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1db63c4b7d31: BindingEntry = BindingEntry::new(
  super::specs_034::ID_1db63c4b7d31,
  super::specs_034::ABI_1db63c4b7d31,
  super::layouts_017::Layout_c4845524906e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x41, 0xb9, 0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_00c6dd596dd4: BindingEntry = BindingEntry::new(
  super::specs_034::ID_00c6dd596dd4,
  super::specs_034::ABI_00c6dd596dd4,
  super::layouts_017::Layout_c4845524906e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x33, 0xd2, 0x48, 0x8d, 0x41, 0x4a],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5bff1ffb94e9: BindingEntry = BindingEntry::new(
  super::specs_034::ID_5bff1ffb94e9,
  super::specs_034::ABI_5bff1ffb94e9,
  super::layouts_017::Layout_c4845524906e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x84, 0xdb, 0x0f, 0x84, 0x00, 0x00, 0x00, 0x00,
        0x0f, 0xb6, 0x45
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00,
        0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c24f07cb1e83: BindingEntry = BindingEntry::new(
  super::specs_034::ID_c24f07cb1e83,
  super::specs_034::ABI_c24f07cb1e83,
  super::layouts_017::Layout_c4845524906e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xc6, 0x81, 0x00, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x41, 0x4a],
      &[0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a8c399e76535: BindingEntry = BindingEntry::new(
  super::specs_034::ID_a8c399e76535,
  super::specs_034::ABI_a8c399e76535,
  super::layouts_017::Layout_ed50468e051f,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8b, 0x45, 0x00, 0x49, 0x8b, 0xcd, 0xff, 0x50, 0x48, 0x45, 0x33, 0xc0
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e340f4e8e237: BindingEntry = BindingEntry::new(
  super::specs_034::ID_e340f4e8e237,
  super::specs_034::ABI_e340f4e8e237,
  super::layouts_017::Layout_ed50468e051f,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x4c, 0x8b, 0xc1, 0x8b, 0x89, 0x00, 0x00, 0x00, 0x00, 0x85, 0xc9],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_71c8959d89ea: BindingEntry = BindingEntry::new(
  super::specs_034::ID_71c8959d89ea,
  super::specs_034::ABI_71c8959d89ea,
  super::layouts_017::Layout_3d3865f131f3,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0x7c, 0x24, 0x00, 0x41, 0xc6, 0x46, 0x00, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7dbb39db3e7d: BindingEntry = BindingEntry::new(
  super::specs_034::ID_7dbb39db3e7d,
  super::specs_034::ABI_7dbb39db3e7d,
  super::layouts_017::Layout_3d3865f131f3,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xc0, 0xeb, 0x12],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_95de1a8a6e06: BindingEntry = BindingEntry::new(
  super::specs_034::ID_95de1a8a6e06,
  super::specs_034::ABI_95de1a8a6e06,
  super::layouts_017::Layout_3d3865f131f3,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x00, 0x48, 0x8b, 0x41,
        0x00, 0x48, 0x8b, 0xf2, 0x48, 0x8b, 0xf9, 0x00, 0x00, 0x00, 0x48, 0x3b, 0xd8, 0x74, 0x00, 0x48, 0x8b, 0x4b,
        0x00, 0x48, 0x8b, 0xd6
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_298ff2a1f792: BindingEntry = BindingEntry::new(
  super::specs_034::ID_298ff2a1f792,
  super::specs_034::ABI_298ff2a1f792,
  super::layouts_017::Layout_3d3865f131f3,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x4c, 0x24, 0x00, 0x49, 0x89, 0x47
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_418496653888: BindingEntry = BindingEntry::new(
  super::specs_034::ID_418496653888,
  super::specs_034::ABI_418496653888,
  super::layouts_017::Layout_3d3865f131f3,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x83, 0xec, 0x00, 0x48, 0x8b, 0xd9, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x89, 0x43
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e2ce65b7163a: BindingEntry = BindingEntry::new(
  super::specs_034::ID_e2ce65b7163a,
  super::specs_034::ABI_e2ce65b7163a,
  super::layouts_017::Layout_3d3865f131f3,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xdb, 0x74, 0x00, 0x48, 0x85, 0xf6],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_38adbe46bf0b: BindingEntry = BindingEntry::new(
  super::specs_034::ID_38adbe46bf0b,
  super::specs_034::ABI_38adbe46bf0b,
  super::layouts_017::Layout_30d2c57778d1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x19, 0x8b, 0xd3],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_03a17525a68f: BindingEntry = BindingEntry::new(
  super::specs_034::ID_03a17525a68f,
  super::specs_034::ABI_03a17525a68f,
  super::layouts_017::Layout_30d2c57778d1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xd2, 0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00,
        0x00, 0x8b, 0x74, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00,
        0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8f06d8cf9a37: BindingEntry = BindingEntry::new(
  super::specs_034::ID_8f06d8cf9a37,
  super::specs_034::ABI_8f06d8cf9a37,
  super::layouts_017::Layout_30d2c57778d1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x69, 0xf6],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_212567703540: BindingEntry = BindingEntry::new(
  super::specs_034::ID_212567703540,
  super::specs_034::ABI_212567703540,
  super::layouts_018::Layout_083f05620da7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x54, 0x24, 0x00, 0x48, 0x8b, 0xcb, 0xe8, 0x00, 0x00, 0x00, 0x00,
        0xb0, 0x00, 0xeb
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00,
        0xff, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d6c677119484: BindingEntry = BindingEntry::new(
  super::specs_034::ID_d6c677119484,
  super::specs_034::ABI_d6c677119484,
  super::layouts_018::Layout_083f05620da7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x43, 0x54],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8aff3fb0aa66: BindingEntry = BindingEntry::new(
  super::specs_034::ID_8aff3fb0aa66,
  super::specs_034::ABI_8aff3fb0aa66,
  super::layouts_018::Layout_083f05620da7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x40, 0x53, 0x48, 0x83, 0xec, 0x40, 0x0f, 0xb6, 0x42, 0x63],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_fcad223da6f0: BindingEntry = BindingEntry::new(
  super::specs_034::ID_fcad223da6f0,
  super::specs_034::ABI_fcad223da6f0,
  super::layouts_018::Layout_083f05620da7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xfe, 0xc3, 0x41, 0x3a, 0xde],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f747f0e99ebf: BindingEntry = BindingEntry::new(
  super::specs_034::ID_f747f0e99ebf,
  super::specs_034::ABI_f747f0e99ebf,
  super::layouts_018::Layout_083f05620da7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x4b, 0x64, 0x48, 0x8d, 0x54, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7c7ae9e26a13: BindingEntry = BindingEntry::new(
  super::specs_034::ID_7c7ae9e26a13,
  super::specs_034::ABI_7c7ae9e26a13,
  super::layouts_018::Layout_083f05620da7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x12, 0x4d, 0x8b, 0xc6],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_da64df94589e: BindingEntry = BindingEntry::new(
  super::specs_034::ID_da64df94589e,
  super::specs_034::ABI_da64df94589e,
  super::layouts_018::Layout_083f05620da7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x41, 0x0f, 0xb7, 0x40, 0x00, 0x4c, 0x8b, 0xd2],
      &[0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_85ddf49f3944: BindingEntry = BindingEntry::new(
  super::specs_034::ID_85ddf49f3944,
  super::specs_034::ABI_85ddf49f3944,
  super::layouts_018::Layout_083f05620da7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x41, 0x0f, 0xb6, 0x80, 0x00, 0x00, 0x00, 0x00, 0x88, 0x42, 0x60],
      &[0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0f79162792ca: BindingEntry = BindingEntry::new(
  super::specs_035::ID_0f79162792ca,
  super::specs_035::ABI_0f79162792ca,
  super::layouts_018::Layout_083f05620da7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x00, 0x66, 0xc7, 0x86],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e82661c73131: BindingEntry = BindingEntry::new(
  super::specs_035::ID_e82661c73131,
  super::specs_035::ABI_e82661c73131,
  super::layouts_018::Layout_083f05620da7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x00, 0x44, 0x0f, 0xb6, 0xc3
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5e7ead2097e4: BindingEntry = BindingEntry::new(
  super::specs_035::ID_5e7ead2097e4,
  super::specs_035::ABI_5e7ead2097e4,
  super::layouts_018::Layout_083f05620da7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x89, 0x5c, 0x24, 0x00, 0x41, 0x80, 0x78],
      &[0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_33dbf2064292: BindingEntry = BindingEntry::new(
  super::specs_035::ID_33dbf2064292,
  super::specs_035::ABI_33dbf2064292,
  super::layouts_018::Layout_083f05620da7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0xb8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x54, 0x24, 0x00, 0x49, 0x8b,
        0xce
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_506aa5a0a758: BindingEntry = BindingEntry::new(
  super::specs_035::ID_506aa5a0a758,
  super::specs_035::ABI_506aa5a0a758,
  super::layouts_018::Layout_083f05620da7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xf6, 0x45, 0x72, 0x01],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a96b17e7dde8: BindingEntry = BindingEntry::new(
  super::specs_035::ID_a96b17e7dde8,
  super::specs_035::ABI_a96b17e7dde8,
  super::layouts_018::Layout_083f05620da7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x4e, 0x00, 0x48, 0x8d, 0x54, 0x24, 0x00, 0xe8, 0x00, 0x00, 0x00,
        0x00, 0x49, 0x8b, 0xde
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0x00, 0x00,
        0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a175801c9407: BindingEntry = BindingEntry::new(
  super::specs_035::ID_a175801c9407,
  super::specs_035::ABI_a175801c9407,
  super::layouts_018::Layout_083f05620da7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x4c, 0x48, 0x8d, 0x54, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_cdb03fbe3fa4: BindingEntry = BindingEntry::new(
  super::specs_035::ID_cdb03fbe3fa4,
  super::specs_035::ABI_cdb03fbe3fa4,
  super::layouts_018::Layout_083f05620da7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8b, 0x4f, 0x28, 0x4c,
        0x89, 0x6c, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ed70a233e0bf: BindingEntry = BindingEntry::new(
  super::specs_035::ID_ed70a233e0bf,
  super::specs_035::ABI_ed70a233e0bf,
  super::layouts_018::Layout_083f05620da7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x17, 0x48, 0x8b, 0x4f, 0x28
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f77fb3525c66: BindingEntry = BindingEntry::new(
  super::specs_035::ID_f77fb3525c66,
  super::specs_035::ABI_f77fb3525c66,
  super::layouts_018::Layout_083f05620da7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0x75, 0x28, 0x49, 0x8b, 0x8e],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_440fcc4434b7: BindingEntry = BindingEntry::new(
  super::specs_035::ID_440fcc4434b7,
  super::specs_035::ABI_440fcc4434b7,
  super::layouts_018::Layout_083f05620da7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0x77, 0x00, 0x49, 0x8b, 0x4e],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_10df0074cd47: BindingEntry = BindingEntry::new(
  super::specs_035::ID_10df0074cd47,
  super::specs_035::ABI_10df0074cd47,
  super::layouts_018::Layout_083f05620da7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xb0, 0x00, 0xeb, 0x00, 0x80, 0xbb],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3b6e3e2c4953: BindingEntry = BindingEntry::new(
  super::specs_035::ID_3b6e3e2c4953,
  super::specs_035::ABI_3b6e3e2c4953,
  super::layouts_018::Layout_a67d1563fda5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x6c, 0x24, 0x00, 0x56, 0x48, 0x83, 0xec, 0x20, 0x48, 0x8b, 0x71, 0x48
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1676dc230ea5: BindingEntry = BindingEntry::new(
  super::specs_035::ID_1676dc230ea5,
  super::specs_035::ABI_1676dc230ea5,
  super::layouts_018::Layout_a67d1563fda5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x0a, 0xf0, 0xff, 0xc3, 0x48, 0xff, 0xc7, 0x83, 0xfb, 0x6e, 0x72, 0xd6,
        0x48, 0x8b, 0x5c, 0x24, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c051529192ad: BindingEntry = BindingEntry::new(
  super::specs_035::ID_c051529192ad,
  super::specs_035::ABI_c051529192ad,
  super::layouts_018::Layout_a67d1563fda5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xf8, 0x0f, 0xb6, 0x80],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9e4f1bb770b5: BindingEntry = BindingEntry::new(
  super::specs_035::ID_9e4f1bb770b5,
  super::specs_035::ABI_9e4f1bb770b5,
  super::layouts_018::Layout_a67d1563fda5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xd0, 0x49, 0x8b, 0xce, 0x8b, 0xe8],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7936dc783f09: BindingEntry = BindingEntry::new(
  super::specs_035::ID_7936dc783f09,
  super::specs_035::ABI_7936dc783f09,
  super::layouts_018::Layout_a67d1563fda5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x83, 0xf8, 0x6e, 0x7d, 0x58],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9bf6579ba9d5: BindingEntry = BindingEntry::new(
  super::specs_035::ID_9bf6579ba9d5,
  super::specs_035::ABI_9bf6579ba9d5,
  super::layouts_018::Layout_64a094a1a228,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x0f, 0xb7, 0x42, 0x7c, 0x4c, 0x8b, 0xc1],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ddfec8800118: BindingEntry = BindingEntry::new(
  super::specs_035::ID_ddfec8800118,
  super::specs_035::ABI_ddfec8800118,
  super::layouts_018::Layout_67971ea8170c,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x44, 0x8b, 0x81, 0x00, 0x00, 0x00, 0x00, 0x44, 0x8b, 0xca],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_46fcde669ee7: BindingEntry = BindingEntry::new(
  super::specs_035::ID_46fcde669ee7,
  super::specs_035::ABI_46fcde669ee7,
  super::layouts_018::Layout_67971ea8170c,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x89, 0xaf, 0x00, 0x00, 0x00, 0x00, 0xeb
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b533b4384b58: BindingEntry = BindingEntry::new(
  super::specs_035::ID_b533b4384b58,
  super::specs_035::ABI_b533b4384b58,
  super::layouts_018::Layout_58016313e4f9,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xed, 0xc6, 0x86, 0x00, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x05
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_42c207e1c904: BindingEntry = BindingEntry::new(
  super::specs_035::ID_42c207e1c904,
  super::specs_035::ABI_42c207e1c904,
  super::layouts_018::Layout_58016313e4f9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0ad8902f3fae: BindingEntry = BindingEntry::new(
  super::specs_035::ID_0ad8902f3fae,
  super::specs_035::ABI_0ad8902f3fae,
  super::layouts_018::Layout_58016313e4f9,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x0f, 0xb6, 0xc3, 0x40, 0x0f, 0xb6, 0xd7, 0x48, 0x8d, 0x88
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_827b74cc7af6: BindingEntry = BindingEntry::new(
  super::specs_035::ID_827b74cc7af6,
  super::specs_035::ABI_827b74cc7af6,
  super::layouts_018::Layout_58016313e4f9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_cb0f9767aa97: BindingEntry = BindingEntry::new(
  super::specs_035::ID_cb0f9767aa97,
  super::specs_035::ABI_cb0f9767aa97,
  super::layouts_018::Layout_58016313e4f9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 8u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_418801983545: BindingEntry = BindingEntry::new(
  super::specs_035::ID_418801983545,
  super::specs_035::ABI_418801983545,
  super::layouts_018::Layout_58016313e4f9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_29ab7c617098: BindingEntry = BindingEntry::new(
  super::specs_035::ID_29ab7c617098,
  super::specs_035::ABI_29ab7c617098,
  super::layouts_018::Layout_58016313e4f9,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8b, 0x4c, 0x24, 0x00, 0x8b, 0x51, 0x04
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f7cb867b3aa3: BindingEntry = BindingEntry::new(
  super::specs_035::ID_f7cb867b3aa3,
  super::specs_035::ABI_f7cb867b3aa3,
  super::layouts_018::Layout_58016313e4f9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9360ba92db92: BindingEntry = BindingEntry::new(
  super::specs_035::ID_9360ba92db92,
  super::specs_035::ABI_9360ba92db92,
  super::layouts_018::Layout_58016313e4f9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4d486bb302e4: BindingEntry = BindingEntry::new(
  super::specs_035::ID_4d486bb302e4,
  super::specs_035::ABI_4d486bb302e4,
  super::layouts_018::Layout_58016313e4f9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 6u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_53d86cd56cf0: BindingEntry = BindingEntry::new(
  super::specs_035::ID_53d86cd56cf0,
  super::specs_035::ABI_53d86cd56cf0,
  super::layouts_018::Layout_58016313e4f9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 5u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_079474628d9e: BindingEntry = BindingEntry::new(
  super::specs_035::ID_079474628d9e,
  super::specs_035::ABI_079474628d9e,
  super::layouts_018::Layout_58016313e4f9,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xff, 0xc5, 0x48, 0x83, 0xc3, 0x1c],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_32034b42d8ec: BindingEntry = BindingEntry::new(
  super::specs_035::ID_32034b42d8ec,
  super::specs_035::ABI_32034b42d8ec,
  super::layouts_018::Layout_58016313e4f9,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0x4c, 0x24, 0x00, 0x45, 0x8b, 0xc5
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_182d36831229: BindingEntry = BindingEntry::new(
  super::specs_035::ID_182d36831229,
  super::specs_035::ABI_182d36831229,
  super::layouts_018::Layout_58016313e4f9,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x45, 0x0f, 0xb6, 0x8e, 0x00, 0x00, 0x00, 0x00, 0xb0, 0x01
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d018ed6d5299: BindingEntry = BindingEntry::new(
  super::specs_035::ID_d018ed6d5299,
  super::specs_035::ABI_d018ed6d5299,
  super::layouts_018::Layout_58016313e4f9,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xdb, 0x48, 0x8d, 0x3d, 0x00, 0x00, 0x00, 0x00, 0xbd
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_40242c15c8b0: BindingEntry = BindingEntry::new(
  super::specs_035::ID_40242c15c8b0,
  super::specs_035::ABI_40242c15c8b0,
  super::layouts_018::Layout_58016313e4f9,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 10u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7256fabb812e: BindingEntry = BindingEntry::new(
  super::specs_035::ID_7256fabb812e,
  super::specs_035::ABI_7256fabb812e,
  super::layouts_018::Layout_8a8dbf54a025,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x4d, 0x8d, 0x4e, 0x30, 0x49, 0x8b, 0xd6],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2fd6a31b86ef: BindingEntry = BindingEntry::new(
  super::specs_035::ID_2fd6a31b86ef,
  super::specs_035::ABI_2fd6a31b86ef,
  super::layouts_018::Layout_8a8dbf54a025,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x57, 0x28, 0x45, 0x33, 0xf6],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_301aed00ced9: BindingEntry = BindingEntry::new(
  super::specs_035::ID_301aed00ced9,
  super::specs_035::ABI_301aed00ced9,
  super::layouts_018::Layout_22cd11a3fba9,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x28, 0x55, 0x87],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_681cb2c0dcd8: BindingEntry = BindingEntry::new(
  super::specs_035::ID_681cb2c0dcd8,
  super::specs_035::ABI_681cb2c0dcd8,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xf3, 0x0f, 0x10, 0x57, 0x00, 0x48, 0x8b, 0xcb
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2d8f01685bac: BindingEntry = BindingEntry::new(
  super::specs_035::ID_2d8f01685bac,
  super::specs_035::ABI_2d8f01685bac,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x7c, 0x24, 0x00, 0xeb, 0x00, 0x33, 0xf6
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_528411ceb6e4: BindingEntry = BindingEntry::new(
  super::specs_035::ID_528411ceb6e4,
  super::specs_035::ABI_528411ceb6e4,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb7, 0x45, 0x00, 0xf3, 0x0f, 0x10, 0x45
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6b944656151b: BindingEntry = BindingEntry::new(
  super::specs_035::ID_6b944656151b,
  super::specs_035::ABI_6b944656151b,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb7, 0x97, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x28, 0xd0
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7db97087a210: BindingEntry = BindingEntry::new(
  super::specs_035::ID_7db97087a210,
  super::specs_035::ABI_7db97087a210,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8b, 0xde, 0xba],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7c186189637f: BindingEntry = BindingEntry::new(
  super::specs_035::ID_7c186189637f,
  super::specs_035::ABI_7c186189637f,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8d, 0x4f, 0x10, 0x88, 0x85],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4721e4da364d: BindingEntry = BindingEntry::new(
  super::specs_035::ID_4721e4da364d,
  super::specs_035::ABI_4721e4da364d,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x00, 0x48, 0x89, 0xb3, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x8c, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e939b0613d12: BindingEntry = BindingEntry::new(
  super::specs_035::ID_e939b0613d12,
  super::specs_035::ABI_e939b0613d12,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x8e, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0xff, 0x90, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x48
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ec01e66bf4a5: BindingEntry = BindingEntry::new(
  super::specs_035::ID_ec01e66bf4a5,
  super::specs_035::ABI_ec01e66bf4a5,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x8e, 0x00, 0x00, 0x00, 0x00, 0xe8,
        0x00, 0x00, 0x00, 0x00, 0xe9
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0x00, 0x00, 0x00, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2eb131fee3ed: BindingEntry = BindingEntry::new(
  super::specs_035::ID_2eb131fee3ed,
  super::specs_035::ABI_2eb131fee3ed,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xbb, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x45, 0x00, 0x8b, 0xd3, 0x33, 0xc9,
        0x0f, 0x1f, 0x44, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_82013b45851b: BindingEntry = BindingEntry::new(
  super::specs_035::ID_82013b45851b,
  super::specs_035::ABI_82013b45851b,
  super::layouts_018::Layout_285d79b55dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0x96, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x8e, 0x00, 0x00, 0x00,
        0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0xbb
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00,
        0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);
