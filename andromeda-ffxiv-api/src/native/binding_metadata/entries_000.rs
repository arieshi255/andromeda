#![allow(non_upper_case_globals)]

use crate::native::support::{
  BindingEntry, BindingRoute, DirectRoute, RelativeFollow, Signature, StaticIndirection, StaticRoute, TargetDomain,
  VirtualRoute
};

pub static ENTRY_d008b05ce903: BindingEntry = BindingEntry::new(
  super::specs_000::ID_d008b05ce903,
  super::specs_000::ABI_d008b05ce903,
  super::layouts_000::Layout_1a74dae1d2f3,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a03f77a815e1: BindingEntry = BindingEntry::new(
  super::specs_000::ID_a03f77a815e1,
  super::specs_000::ABI_a03f77a815e1,
  super::layouts_000::Layout_1a74dae1d2f3,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_aaf5ef350894: BindingEntry = BindingEntry::new(
  super::specs_000::ID_aaf5ef350894,
  super::specs_000::ABI_aaf5ef350894,
  super::layouts_000::Layout_7fa74b4e7145,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e518dca0fd1c: BindingEntry = BindingEntry::new(
  super::specs_000::ID_e518dca0fd1c,
  super::specs_000::ABI_e518dca0fd1c,
  super::layouts_000::Layout_5b07bb265a5f,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x83, 0xec, 0x00, 0x48, 0x8b, 0x89, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xc9, 0x74, 0x00, 0x44, 0x89,
        0x44, 0x24, 0x00, 0x4c, 0x8d, 0x44, 0x24, 0x00, 0x44, 0x89, 0x4c, 0x24, 0x00, 0x44, 0x0f, 0xb6, 0x4c, 0x24
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff,
        0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1db594fa2b27: BindingEntry = BindingEntry::new(
  super::specs_000::ID_1db594fa2b27,
  super::specs_000::ABI_1db594fa2b27,
  super::layouts_000::Layout_809835c893d3,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a63edad40360: BindingEntry = BindingEntry::new(
  super::specs_000::ID_a63edad40360,
  super::specs_000::ABI_a63edad40360,
  super::layouts_000::Layout_67ee213ecdf2,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xb0, 0x01, 0xeb, 0xd6],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_188bb0d4265d: BindingEntry = BindingEntry::new(
  super::specs_000::ID_188bb0d4265d,
  super::specs_000::ABI_188bb0d4265d,
  super::layouts_000::Layout_67ee213ecdf2,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x6c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83,
        0xec, 0x00, 0x48, 0x8b, 0x3d, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8b, 0xe8
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f8d74cc5fc2f: BindingEntry = BindingEntry::new(
  super::specs_000::ID_f8d74cc5fc2f,
  super::specs_000::ABI_f8d74cc5fc2f,
  super::layouts_000::Layout_67ee213ecdf2,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x20, 0x48, 0x8b, 0xda, 0x8b, 0xf9, 0xe8, 0x00, 0x00,
        0x00, 0x00, 0x4c, 0x8b, 0xc3
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00,
        0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_35af922e132c: BindingEntry = BindingEntry::new(
  super::specs_000::ID_35af922e132c,
  super::specs_000::ABI_35af922e132c,
  super::layouts_000::Layout_67ee213ecdf2,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x85, 0xc0, 0x75, 0x02, 0x33, 0xc0],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c47af653cbea: BindingEntry = BindingEntry::new(
  super::specs_000::ID_c47af653cbea,
  super::specs_000::ABI_c47af653cbea,
  super::layouts_000::Layout_67ee213ecdf2,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xf3, 0x41, 0x0f, 0x11, 0x06, 0x80, 0x3b],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e42761e8d18e: BindingEntry = BindingEntry::new(
  super::specs_000::ID_e42761e8d18e,
  super::specs_000::ABI_e42761e8d18e,
  super::layouts_000::Layout_67ee213ecdf2,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xf0, 0x8b, 0xef],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_21fb2f3969fd: BindingEntry = BindingEntry::new(
  super::specs_000::ID_21fb2f3969fd,
  super::specs_000::ABI_21fb2f3969fd,
  super::layouts_000::Layout_67ee213ecdf2,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x89, 0x03, 0x8b, 0x03],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a60f1f51f7e2: BindingEntry = BindingEntry::new(
  super::specs_000::ID_a60f1f51f7e2,
  super::specs_000::ABI_a60f1f51f7e2,
  super::layouts_000::Layout_67ee213ecdf2,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x6c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x41, 0x56, 0x48, 0x83, 0xec, 0x00, 0x8b, 0xea,
        0x48, 0x89, 0x5c, 0x24
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6f18dc62b62a: BindingEntry = BindingEntry::new(
  super::specs_000::ID_6f18dc62b62a,
  super::specs_000::ABI_6f18dc62b62a,
  super::layouts_000::Layout_67ee213ecdf2,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0xc0, 0xba, 0x00, 0x00, 0x00, 0x00, 0xe9
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_18a1aebae562: BindingEntry = BindingEntry::new(
  super::specs_000::ID_18a1aebae562,
  super::specs_000::ABI_18a1aebae562,
  super::layouts_000::Layout_67ee213ecdf2,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x44, 0x8b, 0x84, 0x24, 0x80, 0x00, 0x00, 0x00,
        0x33, 0xc0
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_878755d64d41: BindingEntry = BindingEntry::new(
  super::specs_000::ID_878755d64d41,
  super::specs_000::ABI_878755d64d41,
  super::layouts_000::Layout_67ee213ecdf2,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe9, 0x00, 0x00, 0x00, 0x00, 0x41, 0xb0, 0x00, 0x8b, 0xd3],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7102db5aa317: BindingEntry = BindingEntry::new(
  super::specs_000::ID_7102db5aa317,
  super::specs_000::ABI_7102db5aa317,
  super::layouts_000::Layout_67ee213ecdf2,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xd0, 0x48, 0x8b, 0xcd, 0x8b, 0xf0],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_21be38c63a60: BindingEntry = BindingEntry::new(
  super::specs_000::ID_21be38c63a60,
  super::specs_000::ABI_21be38c63a60,
  super::layouts_000::Layout_67ee213ecdf2,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x40, 0x53, 0x48, 0x83, 0xec, 0x20, 0x48, 0x63, 0xda, 0x85, 0xd2],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_096e20ee48b8: BindingEntry = BindingEntry::new(
  super::specs_000::ID_096e20ee48b8,
  super::specs_000::ABI_096e20ee48b8,
  super::layouts_000::Layout_67ee213ecdf2,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x28, 0xf8, 0xf3, 0x0f, 0x5c, 0xfe],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e7c41fa3bcea: BindingEntry = BindingEntry::new(
  super::specs_000::ID_e7c41fa3bcea,
  super::specs_000::ABI_e7c41fa3bcea,
  super::layouts_000::Layout_67ee213ecdf2,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xf3, 0x0f, 0x10, 0x13],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 2048u64
  })
);

pub static ENTRY_f9ab032d701c: BindingEntry = BindingEntry::new(
  super::specs_000::ID_f9ab032d701c,
  super::specs_000::ABI_f9ab032d701c,
  super::layouts_000::Layout_67ee213ecdf2,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x8b, 0xc4, 0x48, 0x83, 0xec, 0x48, 0x48, 0x89, 0x58],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_886fbbd07561: BindingEntry = BindingEntry::new(
  super::specs_000::ID_886fbbd07561,
  super::specs_000::ABI_886fbbd07561,
  super::layouts_000::Layout_67ee213ecdf2,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8b, 0x4e, 0x00, 0x00,
        0x00, 0x00, 0xff, 0x90, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xc8, 0x41, 0x8b, 0xd4
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00,
        0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_224cc8cd94b4: BindingEntry = BindingEntry::new(
  super::specs_000::ID_224cc8cd94b4,
  super::specs_000::ABI_224cc8cd94b4,
  super::layouts_000::Layout_67ee213ecdf2,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x6c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x50, 0x48, 0x63, 0xf2
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0a5666853147: BindingEntry = BindingEntry::new(
  super::specs_000::ID_0a5666853147,
  super::specs_000::ABI_0a5666853147,
  super::layouts_000::Layout_67ee213ecdf2,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0xc4, 0x48, 0x89, 0x58, 0x00, 0x56, 0x48, 0x81, 0xec, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x35
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_904ac1753839: BindingEntry = BindingEntry::new(
  super::specs_000::ID_904ac1753839,
  super::specs_000::ABI_904ac1753839,
  super::layouts_000::Layout_74b75bba4588,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x4c, 0x8b, 0x15, 0x00, 0x00, 0x00, 0x00, 0x4d, 0x85, 0xd2, 0x74, 0x77, 0x41, 0x83, 0x7a
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 256u64
  })
);

pub static ENTRY_d10e471dee15: BindingEntry = BindingEntry::new(
  super::specs_000::ID_d10e471dee15,
  super::specs_000::ABI_d10e471dee15,
  super::layouts_000::Layout_74b75bba4588,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x4c, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x4d, 0x85, 0xc0, 0x74, 0x3d],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0c0ebad8b7c6: BindingEntry = BindingEntry::new(
  super::specs_000::ID_0c0ebad8b7c6,
  super::specs_000::ABI_0c0ebad8b7c6,
  super::layouts_000::Layout_74b75bba4588,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x4c, 0x8b, 0x1d, 0x00, 0x00, 0x00, 0x00, 0x4d, 0x85, 0xdb, 0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x41, 0x3b,
        0x53
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2535b25e6fe5: BindingEntry = BindingEntry::new(
  super::specs_000::ID_2535b25e6fe5,
  super::specs_000::ABI_2535b25e6fe5,
  super::layouts_000::Layout_c0fb55946213,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0xf3, 0x0f, 0x11, 0x44, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7d0afdafd9a5: BindingEntry = BindingEntry::new(
  super::specs_000::ID_7d0afdafd9a5,
  super::specs_000::ABI_7d0afdafd9a5,
  super::layouts_000::Layout_c0fb55946213,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x83, 0xb8],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b4db93c8d1ea: BindingEntry = BindingEntry::new(
  super::specs_000::ID_b4db93c8d1ea,
  super::specs_000::ABI_b4db93c8d1ea,
  super::layouts_000::Layout_c0fb55946213,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x00, 0x85, 0xf6, 0x0f, 0x84],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b037f005f6c6: BindingEntry = BindingEntry::new(
  super::specs_000::ID_b037f005f6c6,
  super::specs_000::ABI_b037f005f6c6,
  super::layouts_000::Layout_c0fb55946213,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xbf, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x39],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1fa4a3b55dcf: BindingEntry = BindingEntry::new(
  super::specs_000::ID_1fa4a3b55dcf,
  super::specs_000::ABI_1fa4a3b55dcf,
  super::layouts_000::Layout_8b2f4fa5d7f0,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x63, 0xd0
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 376u64
  })
);

pub static ENTRY_b80c83774417: BindingEntry = BindingEntry::new(
  super::specs_000::ID_b80c83774417,
  super::specs_000::ABI_b80c83774417,
  super::layouts_000::Layout_32aa5b582f9d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 18u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1a85528cb43f: BindingEntry = BindingEntry::new(
  super::specs_000::ID_1a85528cb43f,
  super::specs_000::ABI_1a85528cb43f,
  super::layouts_000::Layout_32aa5b582f9d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 30u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_689d12130919: BindingEntry = BindingEntry::new(
  super::specs_000::ID_689d12130919,
  super::specs_000::ABI_689d12130919,
  super::layouts_000::Layout_32aa5b582f9d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 31u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_daf7c2889c01: BindingEntry = BindingEntry::new(
  super::specs_000::ID_daf7c2889c01,
  super::specs_000::ABI_daf7c2889c01,
  super::layouts_000::Layout_32aa5b582f9d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 21u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_445d5c17e6e1: BindingEntry = BindingEntry::new(
  super::specs_000::ID_445d5c17e6e1,
  super::specs_000::ABI_445d5c17e6e1,
  super::layouts_000::Layout_32aa5b582f9d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 19u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b2ac61dd9fea: BindingEntry = BindingEntry::new(
  super::specs_000::ID_b2ac61dd9fea,
  super::specs_000::ABI_b2ac61dd9fea,
  super::layouts_000::Layout_32aa5b582f9d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 29u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c91cc2e7fa00: BindingEntry = BindingEntry::new(
  super::specs_000::ID_c91cc2e7fa00,
  super::specs_000::ABI_c91cc2e7fa00,
  super::layouts_000::Layout_32aa5b582f9d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 28u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_59735356137e: BindingEntry = BindingEntry::new(
  super::specs_000::ID_59735356137e,
  super::specs_000::ABI_59735356137e,
  super::layouts_000::Layout_32aa5b582f9d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 25u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b29cae3b277e: BindingEntry = BindingEntry::new(
  super::specs_000::ID_b29cae3b277e,
  super::specs_000::ABI_b29cae3b277e,
  super::layouts_000::Layout_32aa5b582f9d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 26u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8820c3a240a4: BindingEntry = BindingEntry::new(
  super::specs_000::ID_8820c3a240a4,
  super::specs_000::ABI_8820c3a240a4,
  super::layouts_000::Layout_32aa5b582f9d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 24u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_97d653d420c3: BindingEntry = BindingEntry::new(
  super::specs_000::ID_97d653d420c3,
  super::specs_000::ABI_97d653d420c3,
  super::layouts_000::Layout_32aa5b582f9d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 27u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0937642f4412: BindingEntry = BindingEntry::new(
  super::specs_000::ID_0937642f4412,
  super::specs_000::ABI_0937642f4412,
  super::layouts_000::Layout_32aa5b582f9d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 14u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4f86845d18f7: BindingEntry = BindingEntry::new(
  super::specs_000::ID_4f86845d18f7,
  super::specs_000::ABI_4f86845d18f7,
  super::layouts_000::Layout_79bfbd45ea8f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 7u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_66f098571a94: BindingEntry = BindingEntry::new(
  super::specs_000::ID_66f098571a94,
  super::specs_000::ABI_66f098571a94,
  super::layouts_000::Layout_79bfbd45ea8f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 8u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7743d826fa63: BindingEntry = BindingEntry::new(
  super::specs_000::ID_7743d826fa63,
  super::specs_000::ABI_7743d826fa63,
  super::layouts_000::Layout_79bfbd45ea8f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 6u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4416ce20334b: BindingEntry = BindingEntry::new(
  super::specs_000::ID_4416ce20334b,
  super::specs_000::ABI_4416ce20334b,
  super::layouts_000::Layout_79bfbd45ea8f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 9u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1cee47285906: BindingEntry = BindingEntry::new(
  super::specs_000::ID_1cee47285906,
  super::specs_000::ABI_1cee47285906,
  super::layouts_000::Layout_79bfbd45ea8f,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x18, 0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xb3, 0x01
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_70a5a97179aa: BindingEntry = BindingEntry::new(
  super::specs_000::ID_70a5a97179aa,
  super::specs_000::ABI_70a5a97179aa,
  super::layouts_000::Layout_79bfbd45ea8f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a4aa2020476e: BindingEntry = BindingEntry::new(
  super::specs_001::ID_a4aa2020476e,
  super::specs_001::ABI_a4aa2020476e,
  super::layouts_000::Layout_79bfbd45ea8f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6902abffb848: BindingEntry = BindingEntry::new(
  super::specs_001::ID_6902abffb848,
  super::specs_001::ABI_6902abffb848,
  super::layouts_000::Layout_94692a1887fd,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x8d, 0x00, 0x00, 0x00, 0x00, 0x48, 0x33, 0xcc, 0xe8, 0x00, 0x00,
        0x00, 0x00, 0x48, 0x81, 0xc4, 0x00, 0x05, 0x00, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00,
        0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_662ba1f4bd6d: BindingEntry = BindingEntry::new(
  super::specs_001::ID_662ba1f4bd6d,
  super::specs_001::ABI_662ba1f4bd6d,
  super::layouts_000::Layout_bfd0333fea6e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x85, 0xc9, 0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x48, 0x89, 0x6c, 0x24, 0x00, 0x56, 0x48, 0x83, 0xec,
        0x30
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2050a71a1296: BindingEntry = BindingEntry::new(
  super::specs_001::ID_2050a71a1296,
  super::specs_001::ABI_2050a71a1296,
  super::layouts_000::Layout_7ecf03a9ce4d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 82u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7fb331a06148: BindingEntry = BindingEntry::new(
  super::specs_001::ID_7fb331a06148,
  super::specs_001::ABI_7fb331a06148,
  super::layouts_000::Layout_7ecf03a9ce4d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 81u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_223a2652f056: BindingEntry = BindingEntry::new(
  super::specs_001::ID_223a2652f056,
  super::specs_001::ABI_223a2652f056,
  super::layouts_000::Layout_7ecf03a9ce4d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 80u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6d033ec0865c: BindingEntry = BindingEntry::new(
  super::specs_001::ID_6d033ec0865c,
  super::specs_001::ABI_6d033ec0865c,
  super::layouts_000::Layout_7ecf03a9ce4d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 85u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f0f1cb287737: BindingEntry = BindingEntry::new(
  super::specs_001::ID_f0f1cb287737,
  super::specs_001::ABI_f0f1cb287737,
  super::layouts_000::Layout_7ecf03a9ce4d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 84u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3371ce315e7a: BindingEntry = BindingEntry::new(
  super::specs_001::ID_3371ce315e7a,
  super::specs_001::ABI_3371ce315e7a,
  super::layouts_000::Layout_7ecf03a9ce4d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x3b, 0x47, 0x00, 0x75, 0x00, 0x48, 0x8b, 0xce
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_389b3bc49bf2: BindingEntry = BindingEntry::new(
  super::specs_001::ID_389b3bc49bf2,
  super::specs_001::ABI_389b3bc49bf2,
  super::layouts_000::Layout_7ecf03a9ce4d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 83u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_fd93c62393ce: BindingEntry = BindingEntry::new(
  super::specs_001::ID_fd93c62393ce,
  super::specs_001::ABI_fd93c62393ce,
  super::layouts_000::Layout_7ecf03a9ce4d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 79u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5c4d2bfe670d: BindingEntry = BindingEntry::new(
  super::specs_001::ID_5c4d2bfe670d,
  super::specs_001::ABI_5c4d2bfe670d,
  super::layouts_000::Layout_7ecf03a9ce4d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 78u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a7b0a2463129: BindingEntry = BindingEntry::new(
  super::specs_001::ID_a7b0a2463129,
  super::specs_001::ABI_a7b0a2463129,
  super::layouts_000::Layout_7ecf03a9ce4d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x38, 0x43, 0x00, 0x0f, 0x85],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6d7964f281a7: BindingEntry = BindingEntry::new(
  super::specs_001::ID_6d7964f281a7,
  super::specs_001::ABI_6d7964f281a7,
  super::layouts_000::Layout_7ecf03a9ce4d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x05, 0x8b, 0x4d, 0xf4],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8de216b1d139: BindingEntry = BindingEntry::new(
  super::specs_001::ID_8de216b1d139,
  super::specs_001::ABI_8de216b1d139,
  super::layouts_000::Layout_7ecf03a9ce4d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x46, 0x48, 0x8b, 0x4b, 0x08
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_42a4d1887fb1: BindingEntry = BindingEntry::new(
  super::specs_001::ID_42a4d1887fb1,
  super::specs_001::ABI_42a4d1887fb1,
  super::layouts_000::Layout_7ecf03a9ce4d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x00, 0x40, 0x0f, 0xb6, 0xc6
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_be2c063603cc: BindingEntry = BindingEntry::new(
  super::specs_001::ID_be2c063603cc,
  super::specs_001::ABI_be2c063603cc,
  super::layouts_000::Layout_7ecf03a9ce4d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x00, 0x80, 0x4e, 0x00, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b,
        0xcb, 0xff, 0x92
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff,
        0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_09dd38439c9e: BindingEntry = BindingEntry::new(
  super::specs_001::ID_09dd38439c9e,
  super::specs_001::ABI_09dd38439c9e,
  super::layouts_000::Layout_7ecf03a9ce4d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x8b, 0xcf],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_714c8c412ecf: BindingEntry = BindingEntry::new(
  super::specs_001::ID_714c8c412ecf,
  super::specs_001::ABI_714c8c412ecf,
  super::layouts_000::Layout_7ecf03a9ce4d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x5d, 0x00, 0x0f, 0xb7, 0xf8],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b9588de298c2: BindingEntry = BindingEntry::new(
  super::specs_001::ID_b9588de298c2,
  super::specs_001::ABI_b9588de298c2,
  super::layouts_000::Layout_a3831b49e37f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_89679095c3bf: BindingEntry = BindingEntry::new(
  super::specs_001::ID_89679095c3bf,
  super::specs_001::ABI_89679095c3bf,
  super::layouts_000::Layout_a3831b49e37f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7bdf0d7097fd: BindingEntry = BindingEntry::new(
  super::specs_001::ID_7bdf0d7097fd,
  super::specs_001::ABI_7bdf0d7097fd,
  super::layouts_000::Layout_1bb3d31356e9,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x8b, 0xd0, 0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xc0, 0x0f,
        0x84, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd0
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff,
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[5u16] }),
    indirection: StaticIndirection::Address,
    length: 936u64
  })
);

pub static ENTRY_f2b0d31805ee: BindingEntry = BindingEntry::new(
  super::specs_001::ID_f2b0d31805ee,
  super::specs_001::ABI_f2b0d31805ee,
  super::layouts_000::Layout_1bb3d31356e9,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x89, 0x84, 0x3d, 0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_190f6f0badbc: BindingEntry = BindingEntry::new(
  super::specs_001::ID_190f6f0badbc,
  super::specs_001::ABI_190f6f0badbc,
  super::layouts_000::Layout_1bb3d31356e9,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8d, 0x4f, 0x20, 0x48, 0x89, 0x44, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6148e900c904: BindingEntry = BindingEntry::new(
  super::specs_001::ID_6148e900c904,
  super::specs_001::ABI_6148e900c904,
  super::layouts_000::Layout_1bb3d31356e9,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x41, 0x83, 0xff, 0x1c],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4564ecd13d96: BindingEntry = BindingEntry::new(
  super::specs_001::ID_4564ecd13d96,
  super::specs_001::ABI_4564ecd13d96,
  super::layouts_000::Layout_89c7a17b0b82,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 5u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_eefd38d6cba6: BindingEntry = BindingEntry::new(
  super::specs_001::ID_eefd38d6cba6,
  super::specs_001::ABI_eefd38d6cba6,
  super::layouts_000::Layout_388374991ae8,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x45, 0x0f, 0xb6, 0x86, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x8f
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_902c052d6a86: BindingEntry = BindingEntry::new(
  super::specs_001::ID_902c052d6a86,
  super::specs_001::ABI_902c052d6a86,
  super::layouts_000::Layout_8d974fa34f25,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xcf, 0xe8, 0x00, 0x00, 0x00, 0x00,
        0xe9, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0x87
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00,
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_aeaa7b1a1490: BindingEntry = BindingEntry::new(
  super::specs_001::ID_aeaa7b1a1490,
  super::specs_001::ABI_aeaa7b1a1490,
  super::layouts_000::Layout_8d974fa34f25,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe9, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xcf, 0xe8, 0x00, 0x00, 0x00, 0x00, 0xf3, 0x0f, 0x58, 0x87, 0x00,
        0x00, 0x00, 0x00, 0x0f, 0x2f, 0x05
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

pub static ENTRY_5479f5955776: BindingEntry = BindingEntry::new(
  super::specs_001::ID_5479f5955776,
  super::specs_001::ABI_5479f5955776,
  super::layouts_000::Layout_037d03f294b7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xb3, 0x00, 0x41, 0x0f, 0xba, 0xe6],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7aee83840f01: BindingEntry = BindingEntry::new(
  super::specs_001::ID_7aee83840f01,
  super::specs_001::ABI_7aee83840f01,
  super::layouts_000::Layout_2093207c665d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x40, 0x53, 0x48, 0x83, 0xec, 0x00, 0x48, 0x8b, 0xd9, 0x48, 0x8d, 0x42],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9032f7c7ade4: BindingEntry = BindingEntry::new(
  super::specs_001::ID_9032f7c7ade4,
  super::specs_001::ABI_9032f7c7ade4,
  super::layouts_000::Layout_989f6cb7fd1a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x55, 0x56, 0x57, 0x41, 0x54, 0x41, 0x55, 0x41, 0x56, 0x41, 0x57, 0x48, 0x81,
        0xec, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x48, 0x33, 0xc4, 0x48, 0x89, 0x84,
        0x24, 0x00, 0x00, 0x00, 0x00, 0x44, 0x0f, 0xb6, 0xb9
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_215dd517071b: BindingEntry = BindingEntry::new(
  super::specs_001::ID_215dd517071b,
  super::specs_001::ABI_215dd517071b,
  super::layouts_000::Layout_989f6cb7fd1a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0x55, 0xc9],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b65ed7e67907: BindingEntry = BindingEntry::new(
  super::specs_001::ID_b65ed7e67907,
  super::specs_001::ABI_b65ed7e67907,
  super::layouts_000::Layout_989f6cb7fd1a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x44, 0x0f, 0xb6, 0x81, 0x00, 0x00, 0x00, 0x00, 0x41, 0x0f, 0xb6, 0xc0, 0x41, 0x80, 0xe0, 0x7f
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ded9d01d3b4f: BindingEntry = BindingEntry::new(
  super::specs_001::ID_ded9d01d3b4f,
  super::specs_001::ABI_ded9d01d3b4f,
  super::layouts_000::Layout_989f6cb7fd1a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x80, 0xbf, 0x00, 0x00, 0x00, 0x00, 0x00, 0x41, 0xbd
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9e9fa1fc651d: BindingEntry = BindingEntry::new(
  super::specs_001::ID_9e9fa1fc651d,
  super::specs_001::ABI_9e9fa1fc651d,
  super::layouts_000::Layout_989f6cb7fd1a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x46, 0x54, 0x0f, 0xba, 0xe0, 0x08],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4c8acda7884a: BindingEntry = BindingEntry::new(
  super::specs_001::ID_4c8acda7884a,
  super::specs_001::ABI_4c8acda7884a,
  super::layouts_000::Layout_989f6cb7fd1a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x50, 0x44, 0x8b, 0x03],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_efb2520532a8: BindingEntry = BindingEntry::new(
  super::specs_001::ID_efb2520532a8,
  super::specs_001::ABI_efb2520532a8,
  super::layouts_000::Layout_989f6cb7fd1a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x0f, 0xb6, 0xd6, 0x48, 0x8b, 0xcb],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e28ec0ada55d: BindingEntry = BindingEntry::new(
  super::specs_001::ID_e28ec0ada55d,
  super::specs_001::ABI_e28ec0ada55d,
  super::layouts_000::Layout_d98d4e691a1f,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x89, 0x5c, 0x24, 0x00, 0x55, 0x48, 0x83, 0xec, 0x00, 0xc6, 0x41],
      &[0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b524f8bc39ca: BindingEntry = BindingEntry::new(
  super::specs_001::ID_b524f8bc39ca,
  super::specs_001::ABI_b524f8bc39ca,
  super::layouts_000::Layout_d98d4e691a1f,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xc6, 0x83, 0x00, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x45
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_29af35d9dc2a: BindingEntry = BindingEntry::new(
  super::specs_001::ID_29af35d9dc2a,
  super::specs_001::ABI_29af35d9dc2a,
  super::layouts_000::Layout_6cc3b273f080,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x28, 0xf8, 0x0f, 0x57, 0xc9],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e9b4ab0b96ba: BindingEntry = BindingEntry::new(
  super::specs_001::ID_e9b4ab0b96ba,
  super::specs_001::ABI_e9b4ab0b96ba,
  super::layouts_000::Layout_f2c5e0e809d3,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb7, 0x56, 0x66],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a8baefbd865a: BindingEntry = BindingEntry::new(
  super::specs_001::ID_a8baefbd865a,
  super::specs_001::ABI_a8baefbd865a,
  super::layouts_000::Layout_f2c5e0e809d3,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x45, 0x08, 0x0f, 0xb6, 0x90, 0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_efc52959e255: BindingEntry = BindingEntry::new(
  super::specs_001::ID_efc52959e255,
  super::specs_001::ABI_efc52959e255,
  super::layouts_000::Layout_f8089d7792be,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x7b, 0x00, 0x48, 0x8b, 0x74, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_82b12d6d07ad: BindingEntry = BindingEntry::new(
  super::specs_001::ID_82b12d6d07ad,
  super::specs_001::ABI_82b12d6d07ad,
  super::layouts_001::Layout_a8ce2c56b78b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x83, 0xec, 0x30, 0x48, 0x8b, 0xd9, 0x0f, 0x29, 0x74, 0x24, 0x00, 0x48, 0x8b, 0x49, 0x08,
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x28, 0xf0, 0x0f, 0x57, 0xc9, 0x0f, 0x2f, 0xf1, 0x0f, 0x86, 0x00, 0x00,
        0x00, 0x00, 0x48, 0x8b, 0x4b, 0x08, 0x48, 0x8b, 0x01, 0xff, 0x50, 0x10, 0x83, 0xf8, 0x08, 0x75, 0x60, 0x48,
        0x8b, 0x4b, 0x08, 0x48, 0x89, 0x7c, 0x24, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xf8, 0x48, 0x85,
        0xc0, 0x74, 0x45, 0x66, 0x83, 0xb8, 0x00, 0x00, 0x00, 0x00, 0x00, 0x74, 0x3b, 0x48, 0x8d, 0x88, 0x00, 0x00,
        0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x2b, 0x0f, 0xb7, 0x8f, 0x00, 0x00, 0x00, 0x00,
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xc0, 0x74, 0x1a, 0x0f, 0xb6, 0x40, 0x50, 0x66, 0x0f, 0x6e, 0xc0,
        0x0f, 0x5b, 0xc0, 0xf3, 0x0f, 0x59, 0xc6, 0x0f, 0x28, 0xf0, 0xf3, 0x0f, 0x5e, 0x35, 0x00, 0x00, 0x00, 0x00,
        0x48, 0x8b, 0x7c, 0x24, 0x00, 0xf6, 0x83
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff,
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00,
        0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00,
        0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00,
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00,
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4c9c2dd3951b: BindingEntry = BindingEntry::new(
  super::specs_001::ID_4c9c2dd3951b,
  super::specs_001::ABI_4c9c2dd3951b,
  super::layouts_001::Layout_a8ce2c56b78b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x8f, 0x00, 0x00, 0x00, 0x00, 0xb2, 0x12
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a1100c178ed7: BindingEntry = BindingEntry::new(
  super::specs_001::ID_a1100c178ed7,
  super::specs_001::ABI_a1100c178ed7,
  super::layouts_001::Layout_a8ce2c56b78b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x0f, 0xb7, 0xc2, 0x4c, 0x8b, 0xc9, 0x3d, 0x72, 0x02, 0x00, 0x00],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_dc9cf568561c: BindingEntry = BindingEntry::new(
  super::specs_001::ID_dc9cf568561c,
  super::specs_001::ABI_dc9cf568561c,
  super::layouts_001::Layout_fa55c66629be,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xbf, 0x00, 0x00, 0x00, 0x00, 0x40, 0x84, 0x7b
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2d7e881c3f02: BindingEntry = BindingEntry::new(
  super::specs_001::ID_2d7e881c3f02,
  super::specs_001::ABI_2d7e881c3f02,
  super::layouts_001::Layout_1150bbde2729,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x6a, 0x0f, 0xbe, 0x83, 0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1689b23e613c: BindingEntry = BindingEntry::new(
  super::specs_001::ID_1689b23e613c,
  super::specs_001::ABI_1689b23e613c,
  super::layouts_001::Layout_6b6e49270d9d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 6u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);
