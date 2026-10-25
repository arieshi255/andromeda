#![allow(non_upper_case_globals)]

use crate::native::support::{
  BindingEntry, BindingRoute, DirectRoute, RelativeFollow, Signature, StaticIndirection, StaticRoute, TargetDomain,
  VirtualRoute
};

pub static ENTRY_62139cec1871: BindingEntry = BindingEntry::new(
  super::specs_020::ID_62139cec1871,
  super::specs_020::ABI_62139cec1871,
  super::layouts_008::Layout_d3188ef52870,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 28u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6530f4be29bf: BindingEntry = BindingEntry::new(
  super::specs_020::ID_6530f4be29bf,
  super::specs_020::ABI_6530f4be29bf,
  super::layouts_008::Layout_d3188ef52870,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 26u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c2f72439cafb: BindingEntry = BindingEntry::new(
  super::specs_020::ID_c2f72439cafb,
  super::specs_020::ABI_c2f72439cafb,
  super::layouts_008::Layout_d3188ef52870,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 6u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_492f855e11b1: BindingEntry = BindingEntry::new(
  super::specs_020::ID_492f855e11b1,
  super::specs_020::ABI_492f855e11b1,
  super::layouts_008::Layout_d3188ef52870,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 11u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_62cf08c74c36: BindingEntry = BindingEntry::new(
  super::specs_020::ID_62cf08c74c36,
  super::specs_020::ABI_62cf08c74c36,
  super::layouts_008::Layout_d3188ef52870,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 7u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5a11b6390626: BindingEntry = BindingEntry::new(
  super::specs_020::ID_5a11b6390626,
  super::specs_020::ABI_5a11b6390626,
  super::layouts_008::Layout_7dea47ca33ea,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x83, 0xec, 0x20, 0x83, 0x3d, 0x00, 0x00, 0x00, 0x00, 0x00, 0x7d, 0x4e
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0e081241d37f: BindingEntry = BindingEntry::new(
  super::specs_020::ID_0e081241d37f,
  super::specs_020::ABI_0e081241d37f,
  super::layouts_008::Layout_7dea47ca33ea,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe9, 0x00, 0x00, 0x00, 0x00, 0x48, 0x83, 0xc4, 0x20, 0x5b, 0xc3, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xc2,
        0x00, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0a8d1066f907: BindingEntry = BindingEntry::new(
  super::specs_020::ID_0a8d1066f907,
  super::specs_020::ABI_0a8d1066f907,
  super::layouts_008::Layout_1a935a46abc9,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x4c, 0x8b, 0xd1, 0x48, 0x85, 0xd2, 0x74, 0x3f],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9ef034582c65: BindingEntry = BindingEntry::new(
  super::specs_020::ID_9ef034582c65,
  super::specs_020::ABI_9ef034582c65,
  super::layouts_008::Layout_1a935a46abc9,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x4c, 0x8b, 0xd1, 0x48, 0x85, 0xd2, 0x74, 0x25, 0x44, 0x8b, 0x81],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_fbe598c8e9df: BindingEntry = BindingEntry::new(
  super::specs_020::ID_fbe598c8e9df,
  super::specs_020::ABI_fbe598c8e9df,
  super::layouts_008::Layout_d78e65ee3315,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xf8, 0x48, 0x85, 0xc0, 0x74, 0x00, 0x48, 0x8d, 0x55, 0x00, 0x48,
        0x8b, 0xc8, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x0d
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff,
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ef4d82cb1297: BindingEntry = BindingEntry::new(
  super::specs_020::ID_ef4d82cb1297,
  super::specs_020::ABI_ef4d82cb1297,
  super::layouts_008::Layout_94f7cd0b923f,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x66, 0x0f, 0x6f, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x57, 0xc0],
      &[0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8b087ec368cf: BindingEntry = BindingEntry::new(
  super::specs_020::ID_8b087ec368cf,
  super::specs_020::ABI_8b087ec368cf,
  super::layouts_008::Layout_d78e65ee3315,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x6c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83,
        0xec, 0x00, 0x48, 0x8b, 0xf9, 0x48, 0x8b, 0xea, 0x48, 0x81, 0xc1
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_88135d148e0e: BindingEntry = BindingEntry::new(
  super::specs_020::ID_88135d148e0e,
  super::specs_020::ABI_88135d148e0e,
  super::layouts_008::Layout_d78e65ee3315,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x8b, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x57, 0xff
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_79fe7427261e: BindingEntry = BindingEntry::new(
  super::specs_020::ID_79fe7427261e,
  super::specs_020::ABI_79fe7427261e,
  super::layouts_008::Layout_d78e65ee3315,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x83, 0xbf, 0x00, 0x00, 0x00, 0x00, 0x00, 0x75, 0x34
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_517e1cdffda6: BindingEntry = BindingEntry::new(
  super::specs_020::ID_517e1cdffda6,
  super::specs_020::ABI_517e1cdffda6,
  super::layouts_009::Layout_9efa5d7a4b6d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xe8, 0x48, 0x89, 0xae],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_db79774bbdce: BindingEntry = BindingEntry::new(
  super::specs_020::ID_db79774bbdce,
  super::specs_020::ABI_db79774bbdce,
  super::layouts_009::Layout_780b81789a3f,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xcb, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd8, 0x48, 0x85, 0xc0,
        0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0x48, 0x10
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e9d98eb97cbb: BindingEntry = BindingEntry::new(
  super::specs_020::ID_e9d98eb97cbb,
  super::specs_020::ABI_e9d98eb97cbb,
  super::layouts_009::Layout_780b81789a3f,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x83, 0xfe, 0x00, 0x48, 0x8d, 0x4c, 0x24, 0x00, 0x0f, 0x94, 0xc2, 0xe8,
        0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x54, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff,
        0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1bbd4a4fec4d: BindingEntry = BindingEntry::new(
  super::specs_020::ID_1bbd4a4fec4d,
  super::specs_020::ABI_1bbd4a4fec4d,
  super::layouts_009::Layout_780b81789a3f,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x54, 0x24, 0x00, 0x48, 0x8b, 0xcf, 0xe8, 0x00, 0x00, 0x00, 0x00,
        0xe9
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4c7012fdd403: BindingEntry = BindingEntry::new(
  super::specs_020::ID_4c7012fdd403,
  super::specs_020::ABI_4c7012fdd403,
  super::layouts_009::Layout_9efa5d7a4b6d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x57, 0xc0, 0x48, 0x8d, 0x4c, 0x24, 0x00,
        0x0f, 0x11, 0x44, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00,
        0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_32b950512e65: BindingEntry = BindingEntry::new(
  super::specs_020::ID_32b950512e65,
  super::specs_020::ABI_32b950512e65,
  super::layouts_009::Layout_6bef37dda572,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xf6, 0x43, 0x38, 0x01],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7261b62b84bb: BindingEntry = BindingEntry::new(
  super::specs_020::ID_7261b62b84bb,
  super::specs_020::ABI_7261b62b84bb,
  super::layouts_009::Layout_6bef37dda572,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_08f4fe292b27: BindingEntry = BindingEntry::new(
  super::specs_020::ID_08f4fe292b27,
  super::specs_020::ABI_08f4fe292b27,
  super::layouts_009::Layout_6bef37dda572,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_235d452cebf5: BindingEntry = BindingEntry::new(
  super::specs_020::ID_235d452cebf5,
  super::specs_020::ABI_235d452cebf5,
  super::layouts_009::Layout_6bef37dda572,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xf6, 0x41, 0x38, 0x01, 0x74, 0x2f],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_acb7ae298d56: BindingEntry = BindingEntry::new(
  super::specs_020::ID_acb7ae298d56,
  super::specs_020::ABI_acb7ae298d56,
  super::layouts_009::Layout_6bef37dda572,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_719693e22e1c: BindingEntry = BindingEntry::new(
  super::specs_020::ID_719693e22e1c,
  super::specs_020::ABI_719693e22e1c,
  super::layouts_009::Layout_e2c14e4e94b4,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x0f, 0x44, 0xfe, 0x48, 0x8b, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xc9, 0x74, 0x05
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[6u16] }),
    indirection: StaticIndirection::Pointer,
    length: 40u64
  })
);

pub static ENTRY_6a77b77e7c34: BindingEntry = BindingEntry::new(
  super::specs_020::ID_6a77b77e7c34,
  super::specs_020::ABI_6a77b77e7c34,
  super::layouts_009::Layout_7f486a773503,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0x74, 0x24, 0x00, 0x48, 0x8b, 0x6c, 0x24, 0x00, 0x84, 0xc0, 0x0f,
        0x84, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xcb
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bbf5dde814c5: BindingEntry = BindingEntry::new(
  super::specs_020::ID_bbf5dde814c5,
  super::specs_020::ABI_bbf5dde814c5,
  super::layouts_009::Layout_7f486a773503,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x7d, 0x80, 0xbb],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e8d86c2922a7: BindingEntry = BindingEntry::new(
  super::specs_020::ID_e8d86c2922a7,
  super::specs_020::ABI_e8d86c2922a7,
  super::layouts_009::Layout_7f486a773503,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xcb, 0xe8, 0x00,
        0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x7d
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00,
        0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5e59c4c0d018: BindingEntry = BindingEntry::new(
  super::specs_020::ID_5e59c4c0d018,
  super::specs_020::ABI_5e59c4c0d018,
  super::layouts_009::Layout_7f486a773503,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x33, 0xd2, 0xc7, 0x40
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_16faf2bce8de: BindingEntry = BindingEntry::new(
  super::specs_020::ID_16faf2bce8de,
  super::specs_020::ABI_16faf2bce8de,
  super::layouts_009::Layout_7f486a773503,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x41, 0x56, 0x48, 0x81, 0xec, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00,
        0x48, 0x33, 0xc4, 0x48, 0x89, 0x84, 0x24, 0x00, 0x00, 0x00, 0x00, 0x45, 0x33, 0xf6
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e0444e6fe597: BindingEntry = BindingEntry::new(
  super::specs_020::ID_e0444e6fe597,
  super::specs_020::ABI_e0444e6fe597,
  super::layouts_009::Layout_94352ab39687,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x4a, 0x00, 0x85, 0xc9
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_dfe12f8517eb: BindingEntry = BindingEntry::new(
  super::specs_020::ID_dfe12f8517eb,
  super::specs_020::ABI_dfe12f8517eb,
  super::layouts_009::Layout_7f89d291de2c,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x89, 0x07, 0x4c, 0x8b, 0xe0],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_458a747cec18: BindingEntry = BindingEntry::new(
  super::specs_020::ID_458a747cec18,
  super::specs_020::ABI_458a747cec18,
  super::layouts_009::Layout_7f89d291de2c,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0xf0, 0x48, 0x8d, 0x54, 0x24],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a855f6568f3a: BindingEntry = BindingEntry::new(
  super::specs_020::ID_a855f6568f3a,
  super::specs_020::ABI_a855f6568f3a,
  super::layouts_009::Layout_7f89d291de2c,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8b, 0x16, 0x48, 0x8b, 0x0d, 0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_fd980b339253: BindingEntry = BindingEntry::new(
  super::specs_020::ID_fd980b339253,
  super::specs_020::ABI_fd980b339253,
  super::layouts_009::Layout_9ed3e00d5748,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x50, 0x40],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 352u64
  })
);

pub static ENTRY_8022b0e6251a: BindingEntry = BindingEntry::new(
  super::specs_020::ID_8022b0e6251a,
  super::specs_020::ABI_8022b0e6251a,
  super::layouts_009::Layout_20282fd77499,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a2bd5c679365: BindingEntry = BindingEntry::new(
  super::specs_020::ID_a2bd5c679365,
  super::specs_020::ABI_a2bd5c679365,
  super::layouts_009::Layout_2ce316840916,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x81, 0x39, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xc1],
      &[0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f7e58b746a76: BindingEntry = BindingEntry::new(
  super::specs_020::ID_f7e58b746a76,
  super::specs_020::ABI_f7e58b746a76,
  super::layouts_009::Layout_4421c41cc8b4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x80, 0x7f, 0x42, 0x00],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_772886b0d9fe: BindingEntry = BindingEntry::new(
  super::specs_020::ID_772886b0d9fe,
  super::specs_020::ABI_772886b0d9fe,
  super::layouts_009::Layout_4421c41cc8b4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x81, 0xec, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0xca, 0x48, 0x85, 0xd2, 0x0f, 0x84, 0x00, 0x00, 0x00,
        0x00, 0x48, 0x8b, 0x51, 0x00, 0x48, 0x85, 0xd2, 0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x82, 0x00,
        0x00, 0x00, 0x00, 0x41, 0x0f, 0xb6, 0x49, 0x00, 0x48, 0x89, 0x9c, 0x24, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x48, 0x8b, 0xca, 0xc7, 0x44, 0x24, 0x00, 0x00, 0x00, 0x00, 0x00, 0xc7, 0x44, 0x24, 0x00, 0x00,
        0x00, 0x00, 0x00, 0xf3, 0x0f, 0x10, 0x43, 0x00, 0xf3, 0x0f, 0x11, 0x44, 0x24, 0x00, 0xf3, 0x0f, 0x10, 0x4b,
        0x00, 0xf3, 0x0f, 0x11, 0x4c, 0x24, 0x00, 0xf3, 0x0f, 0x10, 0x43, 0x00, 0xf3, 0x0f, 0x11, 0x44, 0x24, 0x00,
        0x0f, 0x10, 0x4b
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00,
        0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00,
        0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff,
        0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00,
        0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f48b34c5c845: BindingEntry = BindingEntry::new(
  super::specs_020::ID_f48b34c5c845,
  super::specs_020::ABI_f48b34c5c845,
  super::layouts_009::Layout_4421c41cc8b4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x85, 0xd2, 0x74, 0x5d, 0x57],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_312d4380f474: BindingEntry = BindingEntry::new(
  super::specs_020::ID_312d4380f474,
  super::specs_020::ABI_312d4380f474,
  super::layouts_009::Layout_4421c41cc8b4,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xff, 0xc7, 0x3b, 0xbb, 0x00, 0x00, 0x00, 0x00, 0x72, 0x9a
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b31d4d4341f0: BindingEntry = BindingEntry::new(
  super::specs_020::ID_b31d4d4341f0,
  super::specs_020::ABI_b31d4d4341f0,
  super::layouts_009::Layout_4421c41cc8b4,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 11u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_330471056502: BindingEntry = BindingEntry::new(
  super::specs_020::ID_330471056502,
  super::specs_020::ABI_330471056502,
  super::layouts_009::Layout_f95763359e5a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x0f, 0xb6, 0x97, 0x00, 0x00, 0x00, 0x00, 0x45, 0x33, 0xc0
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ce2d6c95a145: BindingEntry = BindingEntry::new(
  super::specs_020::ID_ce2d6c95a145,
  super::specs_020::ABI_ce2d6c95a145,
  super::layouts_009::Layout_9baf4bf6dac6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x33, 0xc0, 0x81, 0xf9, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x42, 0xc1],
      &[0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f51cd6563717: BindingEntry = BindingEntry::new(
  super::specs_020::ID_f51cd6563717,
  super::specs_020::ABI_f51cd6563717,
  super::layouts_009::Layout_9baf4bf6dac6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0xff, 0xc7, 0x4d, 0x8d, 0x76, 0x00, 0x44, 0x3b, 0x7b
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ade5b90218d6: BindingEntry = BindingEntry::new(
  super::specs_020::ID_ade5b90218d6,
  super::specs_020::ABI_ade5b90218d6,
  super::layouts_009::Layout_9baf4bf6dac6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xbe, 0x8f, 0x00, 0x00, 0x00, 0x00, 0x83, 0xe9, 0x01
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3b5c4725bc31: BindingEntry = BindingEntry::new(
  super::specs_020::ID_3b5c4725bc31,
  super::specs_020::ABI_3b5c4725bc31,
  super::layouts_009::Layout_9baf4bf6dac6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x00, 0x3b, 0xfd],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4f193928b946: BindingEntry = BindingEntry::new(
  super::specs_020::ID_4f193928b946,
  super::specs_020::ABI_4f193928b946,
  super::layouts_009::Layout_9baf4bf6dac6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x85, 0xef, 0x74, 0x00, 0x84, 0xc0],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_205121d71cde: BindingEntry = BindingEntry::new(
  super::specs_020::ID_205121d71cde,
  super::specs_020::ABI_205121d71cde,
  super::layouts_009::Layout_9baf4bf6dac6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0xb6],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_07a8f9fa658a: BindingEntry = BindingEntry::new(
  super::specs_020::ID_07a8f9fa658a,
  super::specs_020::ABI_07a8f9fa658a,
  super::layouts_009::Layout_9baf4bf6dac6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x8b, 0x46, 0x0c, 0x48, 0x8b, 0xce],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0b50314c8f59: BindingEntry = BindingEntry::new(
  super::specs_021::ID_0b50314c8f59,
  super::specs_021::ABI_0b50314c8f59,
  super::layouts_009::Layout_9baf4bf6dac6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x00, 0x41, 0x80, 0xf9],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5f152afc91a9: BindingEntry = BindingEntry::new(
  super::specs_021::ID_5f152afc91a9,
  super::specs_021::ABI_5f152afc91a9,
  super::layouts_009::Layout_c3167de6eae7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x8b, 0x41, 0x08, 0x44, 0x8b, 0xca],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e7e7aa058e29: BindingEntry = BindingEntry::new(
  super::specs_021::ID_e7e7aa058e29,
  super::specs_021::ABI_e7e7aa058e29,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 58u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2dacaedc8a4d: BindingEntry = BindingEntry::new(
  super::specs_021::ID_2dacaedc8a4d,
  super::specs_021::ABI_2dacaedc8a4d,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 27u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b83719a92f66: BindingEntry = BindingEntry::new(
  super::specs_021::ID_b83719a92f66,
  super::specs_021::ABI_b83719a92f66,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 32u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_fabacd351948: BindingEntry = BindingEntry::new(
  super::specs_021::ID_fabacd351948,
  super::specs_021::ABI_fabacd351948,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_db5dd7b2710e: BindingEntry = BindingEntry::new(
  super::specs_021::ID_db5dd7b2710e,
  super::specs_021::ABI_db5dd7b2710e,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 28u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ea54797cd145: BindingEntry = BindingEntry::new(
  super::specs_021::ID_ea54797cd145,
  super::specs_021::ABI_ea54797cd145,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 33u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ac90c812de7c: BindingEntry = BindingEntry::new(
  super::specs_021::ID_ac90c812de7c,
  super::specs_021::ABI_ac90c812de7c,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6595afca7cd8: BindingEntry = BindingEntry::new(
  super::specs_021::ID_6595afca7cd8,
  super::specs_021::ABI_6595afca7cd8,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 73u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4595a01baa1d: BindingEntry = BindingEntry::new(
  super::specs_021::ID_4595a01baa1d,
  super::specs_021::ABI_4595a01baa1d,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 72u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a9f4d77848ad: BindingEntry = BindingEntry::new(
  super::specs_021::ID_a9f4d77848ad,
  super::specs_021::ABI_a9f4d77848ad,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 35u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6233d58888db: BindingEntry = BindingEntry::new(
  super::specs_021::ID_6233d58888db,
  super::specs_021::ABI_6233d58888db,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 34u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c869537c0d08: BindingEntry = BindingEntry::new(
  super::specs_021::ID_c869537c0d08,
  super::specs_021::ABI_c869537c0d08,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 45u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_870d3bc4b639: BindingEntry = BindingEntry::new(
  super::specs_021::ID_870d3bc4b639,
  super::specs_021::ABI_870d3bc4b639,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 24u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e4b7fc82c9ea: BindingEntry = BindingEntry::new(
  super::specs_021::ID_e4b7fc82c9ea,
  super::specs_021::ABI_e4b7fc82c9ea,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 23u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_293214d0be45: BindingEntry = BindingEntry::new(
  super::specs_021::ID_293214d0be45,
  super::specs_021::ABI_293214d0be45,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 74u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_35f189a5d0fb: BindingEntry = BindingEntry::new(
  super::specs_021::ID_35f189a5d0fb,
  super::specs_021::ABI_35f189a5d0fb,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 15u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c28dd716ddc6: BindingEntry = BindingEntry::new(
  super::specs_021::ID_c28dd716ddc6,
  super::specs_021::ABI_c28dd716ddc6,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 66u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ff08d57fe564: BindingEntry = BindingEntry::new(
  super::specs_021::ID_ff08d57fe564,
  super::specs_021::ABI_ff08d57fe564,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 16u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_218c50339ca1: BindingEntry = BindingEntry::new(
  super::specs_021::ID_218c50339ca1,
  super::specs_021::ABI_218c50339ca1,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 68u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ede7d5302be2: BindingEntry = BindingEntry::new(
  super::specs_021::ID_ede7d5302be2,
  super::specs_021::ABI_ede7d5302be2,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 6u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_362884784f0a: BindingEntry = BindingEntry::new(
  super::specs_021::ID_362884784f0a,
  super::specs_021::ABI_362884784f0a,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 13u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b65e8066cfeb: BindingEntry = BindingEntry::new(
  super::specs_021::ID_b65e8066cfeb,
  super::specs_021::ABI_b65e8066cfeb,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 17u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e911d77beedc: BindingEntry = BindingEntry::new(
  super::specs_021::ID_e911d77beedc,
  super::specs_021::ABI_e911d77beedc,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 70u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_55c9088287e0: BindingEntry = BindingEntry::new(
  super::specs_021::ID_55c9088287e0,
  super::specs_021::ABI_55c9088287e0,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 14u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_44e1dcb9a84d: BindingEntry = BindingEntry::new(
  super::specs_021::ID_44e1dcb9a84d,
  super::specs_021::ABI_44e1dcb9a84d,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 64u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_69da980e997f: BindingEntry = BindingEntry::new(
  super::specs_021::ID_69da980e997f,
  super::specs_021::ABI_69da980e997f,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 21u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f819c00ec7d9: BindingEntry = BindingEntry::new(
  super::specs_021::ID_f819c00ec7d9,
  super::specs_021::ABI_f819c00ec7d9,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 29u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_34271ca9c2b4: BindingEntry = BindingEntry::new(
  super::specs_021::ID_34271ca9c2b4,
  super::specs_021::ABI_34271ca9c2b4,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_78e0c63f1bf5: BindingEntry = BindingEntry::new(
  super::specs_021::ID_78e0c63f1bf5,
  super::specs_021::ABI_78e0c63f1bf5,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 36u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1753eab82bd0: BindingEntry = BindingEntry::new(
  super::specs_021::ID_1753eab82bd0,
  super::specs_021::ABI_1753eab82bd0,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 30u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5b5c6eee5600: BindingEntry = BindingEntry::new(
  super::specs_021::ID_5b5c6eee5600,
  super::specs_021::ABI_5b5c6eee5600,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 22u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f7276877a664: BindingEntry = BindingEntry::new(
  super::specs_021::ID_f7276877a664,
  super::specs_021::ABI_f7276877a664,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x3c, 0x00, 0x75, 0x00, 0x8b, 0xd5],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d1fa499e9c11: BindingEntry = BindingEntry::new(
  super::specs_021::ID_d1fa499e9c11,
  super::specs_021::ABI_d1fa499e9c11,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 63u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6ceb4a398684: BindingEntry = BindingEntry::new(
  super::specs_021::ID_6ceb4a398684,
  super::specs_021::ABI_6ceb4a398684,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 37u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_35311e7ac91b: BindingEntry = BindingEntry::new(
  super::specs_021::ID_35311e7ac91b,
  super::specs_021::ABI_35311e7ac91b,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 46u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b6686e6553f7: BindingEntry = BindingEntry::new(
  super::specs_021::ID_b6686e6553f7,
  super::specs_021::ABI_b6686e6553f7,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 25u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f4e155b58875: BindingEntry = BindingEntry::new(
  super::specs_021::ID_f4e155b58875,
  super::specs_021::ABI_f4e155b58875,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 5u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_506d78954ae1: BindingEntry = BindingEntry::new(
  super::specs_021::ID_506d78954ae1,
  super::specs_021::ABI_506d78954ae1,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6e92f4c68b2c: BindingEntry = BindingEntry::new(
  super::specs_021::ID_6e92f4c68b2c,
  super::specs_021::ABI_6e92f4c68b2c,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 67u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3cd0b09de67c: BindingEntry = BindingEntry::new(
  super::specs_021::ID_3cd0b09de67c,
  super::specs_021::ABI_3cd0b09de67c,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 69u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_36a62dddaf72: BindingEntry = BindingEntry::new(
  super::specs_021::ID_36a62dddaf72,
  super::specs_021::ABI_36a62dddaf72,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 18u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c924c93a52de: BindingEntry = BindingEntry::new(
  super::specs_021::ID_c924c93a52de,
  super::specs_021::ABI_c924c93a52de,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 71u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_25e9fcc03bc2: BindingEntry = BindingEntry::new(
  super::specs_021::ID_25e9fcc03bc2,
  super::specs_021::ABI_25e9fcc03bc2,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 65u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_771b664a6db1: BindingEntry = BindingEntry::new(
  super::specs_021::ID_771b664a6db1,
  super::specs_021::ABI_771b664a6db1,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 38u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5ced91b29663: BindingEntry = BindingEntry::new(
  super::specs_021::ID_5ced91b29663,
  super::specs_021::ABI_5ced91b29663,
  super::layouts_009::Layout_26e997309844,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 55u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_df787c7147b5: BindingEntry = BindingEntry::new(
  super::specs_021::ID_df787c7147b5,
  super::specs_021::ABI_df787c7147b5,
  super::layouts_009::Layout_af67014cf576,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_54c39ae9858a: BindingEntry = BindingEntry::new(
  super::specs_021::ID_54c39ae9858a,
  super::specs_021::ABI_54c39ae9858a,
  super::layouts_009::Layout_af67014cf576,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e1ac12aa36c2: BindingEntry = BindingEntry::new(
  super::specs_021::ID_e1ac12aa36c2,
  super::specs_021::ABI_e1ac12aa36c2,
  super::layouts_009::Layout_af67014cf576,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);
