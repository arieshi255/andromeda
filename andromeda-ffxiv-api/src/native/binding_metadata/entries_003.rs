#![allow(non_upper_case_globals)]

use crate::native::support::{
  BindingEntry, BindingRoute, DirectRoute, RelativeFollow, Signature, StaticIndirection, StaticRoute, TargetDomain,
  VirtualRoute
};

pub static ENTRY_b73464920ddc: BindingEntry = BindingEntry::new(
  super::specs_006::ID_b73464920ddc,
  super::specs_006::ABI_b73464920ddc,
  super::layouts_003::Layout_39ba88a02ea5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x0b, 0x0f, 0xb6, 0xc8, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f,
        0xb6, 0xd8
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4386ab767798: BindingEntry = BindingEntry::new(
  super::specs_006::ID_4386ab767798,
  super::specs_006::ABI_4386ab767798,
  super::layouts_003::Layout_39ba88a02ea5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0xd8, 0x3c, 0xff],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c638d0408332: BindingEntry = BindingEntry::new(
  super::specs_006::ID_c638d0408332,
  super::specs_006::ABI_c638d0408332,
  super::layouts_003::Layout_39ba88a02ea5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x83, 0xec, 0x20, 0x48, 0x8b, 0x59, 0x10, 0x48, 0x85, 0xdb, 0x74, 0x24
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_779eaa2985da: BindingEntry = BindingEntry::new(
  super::specs_006::ID_779eaa2985da,
  super::specs_006::ABI_779eaa2985da,
  super::layouts_003::Layout_39ba88a02ea5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0xc0, 0x3b, 0x46, 0x3c],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d003eba9d1c9: BindingEntry = BindingEntry::new(
  super::specs_006::ID_d003eba9d1c9,
  super::specs_006::ABI_d003eba9d1c9,
  super::layouts_003::Layout_39ba88a02ea5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb7, 0x56, 0x00, 0x41, 0xb0],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b3e56254b648: BindingEntry = BindingEntry::new(
  super::specs_006::ID_b3e56254b648,
  super::specs_006::ABI_b3e56254b648,
  super::layouts_003::Layout_39ba88a02ea5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0xc0, 0xbb],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_15b1cebd3f31: BindingEntry = BindingEntry::new(
  super::specs_006::ID_15b1cebd3f31,
  super::specs_006::ABI_15b1cebd3f31,
  super::layouts_003::Layout_39ba88a02ea5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb7, 0xc8, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x89, 0x74, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a9c3567c014a: BindingEntry = BindingEntry::new(
  super::specs_006::ID_a9c3567c014a,
  super::specs_006::ABI_a9c3567c014a,
  super::layouts_003::Layout_39ba88a02ea5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x7d, 0x0f],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_cf24715106c2: BindingEntry = BindingEntry::new(
  super::specs_006::ID_cf24715106c2,
  super::specs_006::ABI_cf24715106c2,
  super::layouts_003::Layout_39ba88a02ea5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x01, 0x7b, 0x10],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2c54687781fd: BindingEntry = BindingEntry::new(
  super::specs_006::ID_2c54687781fd,
  super::specs_006::ABI_2c54687781fd,
  super::layouts_003::Layout_39ba88a02ea5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x03, 0xf8, 0x48, 0x8d, 0x55],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_35bd93e2d0d3: BindingEntry = BindingEntry::new(
  super::specs_006::ID_35bd93e2d0d3,
  super::specs_006::ABI_35bd93e2d0d3,
  super::layouts_003::Layout_39ba88a02ea5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x41, 0x8b, 0xf5],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c3af06a5eae5: BindingEntry = BindingEntry::new(
  super::specs_006::ID_c3af06a5eae5,
  super::specs_006::ABI_c3af06a5eae5,
  super::layouts_003::Layout_39ba88a02ea5,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x89, 0x1d, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x07],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 232u64
  })
);

pub static ENTRY_b97cfac2dfea: BindingEntry = BindingEntry::new(
  super::specs_006::ID_b97cfac2dfea,
  super::specs_006::ABI_b97cfac2dfea,
  super::layouts_003::Layout_39ba88a02ea5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x0e, 0x48, 0x8b, 0xcb],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7aa0d7d4cb04: BindingEntry = BindingEntry::new(
  super::specs_006::ID_7aa0d7d4cb04,
  super::specs_006::ABI_7aa0d7d4cb04,
  super::layouts_003::Layout_39ba88a02ea5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8b, 0xce, 0xba],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1de08e0c3ae8: BindingEntry = BindingEntry::new(
  super::specs_006::ID_1de08e0c3ae8,
  super::specs_006::ABI_1de08e0c3ae8,
  super::layouts_003::Layout_39ba88a02ea5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xcb, 0x84, 0xc0, 0x74, 0x00, 0x8b, 0x95
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f357687e46a8: BindingEntry = BindingEntry::new(
  super::specs_006::ID_f357687e46a8,
  super::specs_006::ABI_f357687e46a8,
  super::layouts_003::Layout_39ba88a02ea5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x88, 0x45, 0x38],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_807b6ce258b5: BindingEntry = BindingEntry::new(
  super::specs_006::ID_807b6ce258b5,
  super::specs_006::ABI_807b6ce258b5,
  super::layouts_003::Layout_39ba88a02ea5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x00, 0x49, 0x8b, 0x56, 0x00, 0x8b, 0x82
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6ed15d501962: BindingEntry = BindingEntry::new(
  super::specs_006::ID_6ed15d501962,
  super::specs_006::ABI_6ed15d501962,
  super::layouts_003::Layout_39ba88a02ea5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x00, 0x45, 0x32, 0xf6, 0xe9
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_dd41dac88980: BindingEntry = BindingEntry::new(
  super::specs_006::ID_dd41dac88980,
  super::specs_006::ABI_dd41dac88980,
  super::layouts_003::Layout_39ba88a02ea5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x83, 0xec, 0x00, 0x45, 0x0f, 0xb6, 0xc0, 0x45, 0x33, 0xc9, 0x0f, 0xb7, 0xd2
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_32eab424a136: BindingEntry = BindingEntry::new(
  super::specs_006::ID_32eab424a136,
  super::specs_006::ABI_32eab424a136,
  super::layouts_003::Layout_b97998bf4b48,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x00, 0x8b, 0x4b],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_de508c969b2e: BindingEntry = BindingEntry::new(
  super::specs_006::ID_de508c969b2e,
  super::specs_006::ABI_de508c969b2e,
  super::layouts_003::Layout_6e8623c029df,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5dbd412d55c0: BindingEntry = BindingEntry::new(
  super::specs_006::ID_5dbd412d55c0,
  super::specs_006::ABI_5dbd412d55c0,
  super::layouts_003::Layout_6e8623c029df,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_aa99030a6a49: BindingEntry = BindingEntry::new(
  super::specs_006::ID_aa99030a6a49,
  super::specs_006::ABI_aa99030a6a49,
  super::layouts_003::Layout_6e8623c029df,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bd7600155097: BindingEntry = BindingEntry::new(
  super::specs_006::ID_bd7600155097,
  super::specs_006::ABI_bd7600155097,
  super::layouts_003::Layout_6dd44aa367cc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x6c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83,
        0xec, 0x00, 0x8b, 0xfa, 0x41, 0x0f, 0xb7, 0xe8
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

pub static ENTRY_8ea48129d412: BindingEntry = BindingEntry::new(
  super::specs_006::ID_8ea48129d412,
  super::specs_006::ABI_8ea48129d412,
  super::layouts_003::Layout_6dd44aa367cc,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 329u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_122b3eabcddd: BindingEntry = BindingEntry::new(
  super::specs_006::ID_122b3eabcddd,
  super::specs_006::ABI_122b3eabcddd,
  super::layouts_003::Layout_6dd44aa367cc,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 304u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1e5691c93e2f: BindingEntry = BindingEntry::new(
  super::specs_006::ID_1e5691c93e2f,
  super::specs_006::ABI_1e5691c93e2f,
  super::layouts_003::Layout_6dd44aa367cc,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 354u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f3ea41f926f2: BindingEntry = BindingEntry::new(
  super::specs_006::ID_f3ea41f926f2,
  super::specs_006::ABI_f3ea41f926f2,
  super::layouts_003::Layout_6dd44aa367cc,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 305u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a2ef85fb9798: BindingEntry = BindingEntry::new(
  super::specs_006::ID_a2ef85fb9798,
  super::specs_006::ABI_a2ef85fb9798,
  super::layouts_003::Layout_6dd44aa367cc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x80, 0xab, 0x00, 0x00, 0x00, 0x00, 0x00, 0x75
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_15ebbca9bf56: BindingEntry = BindingEntry::new(
  super::specs_006::ID_15ebbca9bf56,
  super::specs_006::ABI_15ebbca9bf56,
  super::layouts_003::Layout_6dd44aa367cc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x3a, 0xc3, 0x74, 0x00, 0x44, 0x0f, 0xb7, 0xc5
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a2bfbb712005: BindingEntry = BindingEntry::new(
  super::specs_006::ID_a2bfbb712005,
  super::specs_006::ABI_a2bfbb712005,
  super::layouts_003::Layout_6dd44aa367cc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x6c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x00, 0x81, 0xc2, 0x00,
        0x00, 0x00, 0x00, 0x41, 0x8b, 0xe9
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0x00,
        0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4742bd4c39f6: BindingEntry = BindingEntry::new(
  super::specs_006::ID_4742bd4c39f6,
  super::specs_006::ABI_4742bd4c39f6,
  super::layouts_003::Layout_6dd44aa367cc,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 325u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_90ae3081fa79: BindingEntry = BindingEntry::new(
  super::specs_006::ID_90ae3081fa79,
  super::specs_006::ABI_90ae3081fa79,
  super::layouts_003::Layout_ed8713020bd8,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x00, 0x44, 0x0f, 0xb7, 0x03
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_47ec08720c80: BindingEntry = BindingEntry::new(
  super::specs_006::ID_47ec08720c80,
  super::specs_006::ABI_47ec08720c80,
  super::layouts_003::Layout_e2f4bf4e2be6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x0f, 0xbe, 0x81, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd1, 0x84, 0xc0, 0x79
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2f64c106bb6b: BindingEntry = BindingEntry::new(
  super::specs_006::ID_2f64c106bb6b,
  super::specs_006::ABI_2f64c106bb6b,
  super::layouts_003::Layout_e2f4bf4e2be6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xe8, 0x48, 0x85, 0xc0, 0x74, 0x00, 0x0f, 0xb7, 0x56
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_10d3c299c625: BindingEntry = BindingEntry::new(
  super::specs_006::ID_10d3c299c625,
  super::specs_006::ABI_10d3c299c625,
  super::layouts_003::Layout_271ffed02f18,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x83, 0x7f, 0x44, 0x00, 0x48, 0x8d, 0x57, 0x44
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c60490b8a060: BindingEntry = BindingEntry::new(
  super::specs_006::ID_c60490b8a060,
  super::specs_006::ABI_c60490b8a060,
  super::layouts_003::Layout_0534c3c82d52,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x4f, 0x10, 0xe8, 0x00, 0x00, 0x00,
        0x00, 0x48, 0x63, 0xf8
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00,
        0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e949d46248fc: BindingEntry = BindingEntry::new(
  super::specs_006::ID_e949d46248fc,
  super::specs_006::ABI_e949d46248fc,
  super::layouts_003::Layout_0534c3c82d52,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x00, 0x48, 0x8d, 0x4f, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x85, 0xc0,
        0x48, 0x8b, 0x43
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff,
        0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_03ad6ba89b79: BindingEntry = BindingEntry::new(
  super::specs_006::ID_03ad6ba89b79,
  super::specs_006::ABI_03ad6ba89b79,
  super::layouts_003::Layout_2048f80ee7bd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 380u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4db2a0b369c0: BindingEntry = BindingEntry::new(
  super::specs_006::ID_4db2a0b369c0,
  super::specs_006::ABI_4db2a0b369c0,
  super::layouts_003::Layout_2048f80ee7bd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 381u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_51ce90207f4c: BindingEntry = BindingEntry::new(
  super::specs_006::ID_51ce90207f4c,
  super::specs_006::ABI_51ce90207f4c,
  super::layouts_003::Layout_edac4e41b332,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xf8, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xff, 0x74, 0x1d
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_eab8bfcce2b9: BindingEntry = BindingEntry::new(
  super::specs_006::ID_eab8bfcce2b9,
  super::specs_006::ABI_eab8bfcce2b9,
  super::layouts_003::Layout_edac4e41b332,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xff, 0x74, 0x1d],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_453a5540d964: BindingEntry = BindingEntry::new(
  super::specs_006::ID_453a5540d964,
  super::specs_006::ABI_453a5540d964,
  super::layouts_003::Layout_edac4e41b332,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x40, 0x53, 0x55, 0x57, 0x48, 0x83, 0xec, 0x40, 0x8b, 0xfa],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8693458e6ef3: BindingEntry = BindingEntry::new(
  super::specs_006::ID_8693458e6ef3,
  super::specs_006::ABI_8693458e6ef3,
  super::layouts_003::Layout_d933649081e4,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 373u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_418578f4e239: BindingEntry = BindingEntry::new(
  super::specs_006::ID_418578f4e239,
  super::specs_006::ABI_418578f4e239,
  super::layouts_003::Layout_d933649081e4,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 374u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f662583ee74a: BindingEntry = BindingEntry::new(
  super::specs_006::ID_f662583ee74a,
  super::specs_006::ABI_f662583ee74a,
  super::layouts_003::Layout_d744f8c1a19c,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x06, 0x48, 0x8b, 0xce, 0xff, 0x50, 0x00, 0xeb, 0x00, 0x48, 0x8b,
        0x06, 0x48, 0x8b, 0xce, 0xc7, 0x46
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b790fa57c48f: BindingEntry = BindingEntry::new(
  super::specs_006::ID_b790fa57c48f,
  super::specs_006::ABI_b790fa57c48f,
  super::layouts_003::Layout_d744f8c1a19c,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xc0, 0x74, 0x08, 0x0f, 0xb6, 0xcb
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_030003182b0a: BindingEntry = BindingEntry::new(
  super::specs_006::ID_030003182b0a,
  super::specs_006::ABI_030003182b0a,
  super::layouts_003::Layout_d744f8c1a19c,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0xc0, 0x48, 0x85, 0xc0, 0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x48,
        0x89, 0xad
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_406c41801e11: BindingEntry = BindingEntry::new(
  super::specs_006::ID_406c41801e11,
  super::specs_006::ABI_406c41801e11,
  super::layouts_003::Layout_d744f8c1a19c,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xe8, 0x48, 0x85, 0xc0, 0x75, 0x12
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3742f58bb3d1: BindingEntry = BindingEntry::new(
  super::specs_006::ID_3742f58bb3d1,
  super::specs_006::ABI_3742f58bb3d1,
  super::layouts_003::Layout_d744f8c1a19c,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x00, 0xbf, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x00, 0x41, 0x0f,
        0xb6, 0x45
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0xff,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8459a95d9e52: BindingEntry = BindingEntry::new(
  super::specs_007::ID_8459a95d9e52,
  super::specs_007::ABI_8459a95d9e52,
  super::layouts_003::Layout_aa379b379630,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8e2fe0f74ca5: BindingEntry = BindingEntry::new(
  super::specs_007::ID_8e2fe0f74ca5,
  super::specs_007::ABI_8e2fe0f74ca5,
  super::layouts_003::Layout_aa379b379630,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_097db3520583: BindingEntry = BindingEntry::new(
  super::specs_007::ID_097db3520583,
  super::specs_007::ABI_097db3520583,
  super::layouts_003::Layout_aa379b379630,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 5u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_dcccc5a3cdcd: BindingEntry = BindingEntry::new(
  super::specs_007::ID_dcccc5a3cdcd,
  super::specs_007::ABI_dcccc5a3cdcd,
  super::layouts_003::Layout_aa379b379630,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1f0bcd196bfc: BindingEntry = BindingEntry::new(
  super::specs_007::ID_1f0bcd196bfc,
  super::specs_007::ABI_1f0bcd196bfc,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_cfd1b20d1dac: BindingEntry = BindingEntry::new(
  super::specs_007::ID_cfd1b20d1dac,
  super::specs_007::ABI_cfd1b20d1dac,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_327715ec5028: BindingEntry = BindingEntry::new(
  super::specs_007::ID_327715ec5028,
  super::specs_007::ABI_327715ec5028,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xc0, 0x48, 0x8d, 0x4b, 0x58],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_419c87541eb1: BindingEntry = BindingEntry::new(
  super::specs_007::ID_419c87541eb1,
  super::specs_007::ABI_419c87541eb1,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_176d09132ea9: BindingEntry = BindingEntry::new(
  super::specs_007::ID_176d09132ea9,
  super::specs_007::ABI_176d09132ea9,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a5d97fffbcb7: BindingEntry = BindingEntry::new(
  super::specs_007::ID_a5d97fffbcb7,
  super::specs_007::ABI_a5d97fffbcb7,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 5u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7b633b47eab0: BindingEntry = BindingEntry::new(
  super::specs_007::ID_7b633b47eab0,
  super::specs_007::ABI_7b633b47eab0,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 23u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_cc66ab9759e7: BindingEntry = BindingEntry::new(
  super::specs_007::ID_cc66ab9759e7,
  super::specs_007::ABI_cc66ab9759e7,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x0f, 0xb6, 0xc0, 0x41, 0x8d, 0x57],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_aba4361eb1cb: BindingEntry = BindingEntry::new(
  super::specs_007::ID_aba4361eb1cb,
  super::specs_007::ABI_aba4361eb1cb,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe9, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb7, 0x43, 0x1a],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_271a2aa34aa0: BindingEntry = BindingEntry::new(
  super::specs_007::ID_271a2aa34aa0,
  super::specs_007::ABI_271a2aa34aa0,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x04, 0x49, 0x8b, 0x47, 0x20],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5936e88690f0: BindingEntry = BindingEntry::new(
  super::specs_007::ID_5936e88690f0,
  super::specs_007::ABI_5936e88690f0,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x3b, 0x47, 0xfb],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f905a6869a5b: BindingEntry = BindingEntry::new(
  super::specs_007::ID_f905a6869a5b,
  super::specs_007::ABI_f905a6869a5b,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 6u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_077d0f31343d: BindingEntry = BindingEntry::new(
  super::specs_007::ID_077d0f31343d,
  super::specs_007::ABI_077d0f31343d,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xc0, 0x74, 0x44, 0x48, 0x8b, 0xcb
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4752385cecd7: BindingEntry = BindingEntry::new(
  super::specs_007::ID_4752385cecd7,
  super::specs_007::ABI_4752385cecd7,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0xe8, 0x83, 0xfd],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7828c236f9b3: BindingEntry = BindingEntry::new(
  super::specs_007::ID_7828c236f9b3,
  super::specs_007::ABI_7828c236f9b3,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe9, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0x44, 0x1f, 0x00],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f7ce2924923c: BindingEntry = BindingEntry::new(
  super::specs_007::ID_f7ce2924923c,
  super::specs_007::ABI_f7ce2924923c,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x10, 0x32, 0xc0],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f1b346c4bdcc: BindingEntry = BindingEntry::new(
  super::specs_007::ID_f1b346c4bdcc,
  super::specs_007::ABI_f1b346c4bdcc,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x66, 0x89, 0x46, 0x12],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b8e4222f1410: BindingEntry = BindingEntry::new(
  super::specs_007::ID_b8e4222f1410,
  super::specs_007::ABI_b8e4222f1410,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x80, 0x7f, 0x5e, 0x01],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d2f2a2827261: BindingEntry = BindingEntry::new(
  super::specs_007::ID_d2f2a2827261,
  super::specs_007::ABI_d2f2a2827261,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 12u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0e7ca221f821: BindingEntry = BindingEntry::new(
  super::specs_007::ID_0e7ca221f821,
  super::specs_007::ABI_0e7ca221f821,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 10u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_34749be768cb: BindingEntry = BindingEntry::new(
  super::specs_007::ID_34749be768cb,
  super::specs_007::ABI_34749be768cb,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 14u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_04a65832ffe6: BindingEntry = BindingEntry::new(
  super::specs_007::ID_04a65832ffe6,
  super::specs_007::ABI_04a65832ffe6,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x38, 0x45, 0xf6],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e00efb76583d: BindingEntry = BindingEntry::new(
  super::specs_007::ID_e00efb76583d,
  super::specs_007::ABI_e00efb76583d,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 22u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_71115de5e07b: BindingEntry = BindingEntry::new(
  super::specs_007::ID_71115de5e07b,
  super::specs_007::ABI_71115de5e07b,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9957548a4edf: BindingEntry = BindingEntry::new(
  super::specs_007::ID_9957548a4edf,
  super::specs_007::ABI_9957548a4edf,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 18u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9d5e1ca717c9: BindingEntry = BindingEntry::new(
  super::specs_007::ID_9d5e1ca717c9,
  super::specs_007::ABI_9d5e1ca717c9,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 24u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_85a89430baec: BindingEntry = BindingEntry::new(
  super::specs_007::ID_85a89430baec,
  super::specs_007::ABI_85a89430baec,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 19u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_55ec1c4f233b: BindingEntry = BindingEntry::new(
  super::specs_007::ID_55ec1c4f233b,
  super::specs_007::ABI_55ec1c4f233b,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 7u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_97897b1fad22: BindingEntry = BindingEntry::new(
  super::specs_007::ID_97897b1fad22,
  super::specs_007::ABI_97897b1fad22,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 13u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f5609e636afa: BindingEntry = BindingEntry::new(
  super::specs_007::ID_f5609e636afa,
  super::specs_007::ABI_f5609e636afa,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 11u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_99162680d190: BindingEntry = BindingEntry::new(
  super::specs_007::ID_99162680d190,
  super::specs_007::ABI_99162680d190,
  super::layouts_003::Layout_203d97603be1,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 15u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8628b84d0c9a: BindingEntry = BindingEntry::new(
  super::specs_007::ID_8628b84d0c9a,
  super::specs_007::ABI_8628b84d0c9a,
  super::layouts_003::Layout_4df4015a1285,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x85, 0xc0, 0x75, 0x00, 0x80, 0x7e],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_75a2f2769bb7: BindingEntry = BindingEntry::new(
  super::specs_007::ID_75a2f2769bb7,
  super::specs_007::ABI_75a2f2769bb7,
  super::layouts_003::Layout_4df4015a1285,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe9, 0x00, 0x00, 0x00, 0x00, 0x83, 0xfb, 0x1d, 0x75, 0x16],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3e7e926d0459: BindingEntry = BindingEntry::new(
  super::specs_007::ID_3e7e926d0459,
  super::specs_007::ABI_3e7e926d0459,
  super::layouts_003::Layout_4df4015a1285,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb7, 0x4e, 0x6c],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c684fef6801b: BindingEntry = BindingEntry::new(
  super::specs_007::ID_c684fef6801b,
  super::specs_007::ABI_c684fef6801b,
  super::layouts_003::Layout_4df4015a1285,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x85, 0xc0, 0x74, 0x39, 0x48, 0x8b, 0x06],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a49e84d8b53d: BindingEntry = BindingEntry::new(
  super::specs_007::ID_a49e84d8b53d,
  super::specs_007::ABI_a49e84d8b53d,
  super::layouts_003::Layout_4df4015a1285,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x85, 0xc0, 0x7f, 0x66],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a5afcdb38af4: BindingEntry = BindingEntry::new(
  super::specs_007::ID_a5afcdb38af4,
  super::specs_007::ABI_a5afcdb38af4,
  super::layouts_003::Layout_4df4015a1285,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x4b, 0x00, 0x44, 0x8b, 0xf8, 0x00, 0x00, 0x00, 0xff, 0x52, 0x00,
        0x80, 0xbb
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d7bb7bb682a3: BindingEntry = BindingEntry::new(
  super::specs_007::ID_d7bb7bb682a3,
  super::specs_007::ABI_d7bb7bb682a3,
  super::layouts_003::Layout_4df4015a1285,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x3b, 0x44, 0x24, 0x58],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_03ab3711f5ba: BindingEntry = BindingEntry::new(
  super::specs_007::ID_03ab3711f5ba,
  super::specs_007::ABI_03ab3711f5ba,
  super::layouts_003::Layout_4df4015a1285,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x3b, 0xc3, 0x73, 0x25],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2ca0c5a57c36: BindingEntry = BindingEntry::new(
  super::specs_007::ID_2ca0c5a57c36,
  super::specs_007::ABI_2ca0c5a57c36,
  super::layouts_003::Layout_4df4015a1285,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x53, 0xf1],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_be20416ec6c6: BindingEntry = BindingEntry::new(
  super::specs_007::ID_be20416ec6c6,
  super::specs_007::ABI_be20416ec6c6,
  super::layouts_003::Layout_4df4015a1285,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xd8, 0xe8, 0x00, 0x00, 0x00,
        0x00, 0x42, 0x8d, 0x0c, 0x23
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

pub static ENTRY_4673c60ffc94: BindingEntry = BindingEntry::new(
  super::specs_007::ID_4673c60ffc94,
  super::specs_007::ABI_4673c60ffc94,
  super::layouts_003::Layout_4df4015a1285,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x42, 0x8d, 0x0c, 0x2b],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_737b8e7b6e8e: BindingEntry = BindingEntry::new(
  super::specs_007::ID_737b8e7b6e8e,
  super::specs_007::ABI_737b8e7b6e8e,
  super::layouts_003::Layout_4df4015a1285,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x4c, 0x24, 0x48, 0x03, 0xcf],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_094b06839e86: BindingEntry = BindingEntry::new(
  super::specs_007::ID_094b06839e86,
  super::specs_007::ABI_094b06839e86,
  super::layouts_003::Layout_4df4015a1285,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0xc0, 0x85, 0xf6],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_dbec970e63e0: BindingEntry = BindingEntry::new(
  super::specs_007::ID_dbec970e63e0,
  super::specs_007::ABI_dbec970e63e0,
  super::layouts_003::Layout_4df4015a1285,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xf8, 0x39, 0x43, 0x78],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ede9b1459f3a: BindingEntry = BindingEntry::new(
  super::specs_007::ID_ede9b1459f3a,
  super::specs_007::ABI_ede9b1459f3a,
  super::layouts_003::Layout_4df4015a1285,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x89, 0x84, 0x3c],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);
