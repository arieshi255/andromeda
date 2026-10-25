#![allow(non_upper_case_globals)]

use crate::native::support::{
  BindingEntry, BindingRoute, DirectRoute, RelativeFollow, Signature, StaticIndirection, StaticRoute, TargetDomain,
  VirtualRoute
};

pub static ENTRY_6802dc9be2cf: BindingEntry = BindingEntry::new(
  super::specs_002::ID_6802dc9be2cf,
  super::specs_002::ABI_6802dc9be2cf,
  super::layouts_001::Layout_6b6e49270d9d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c6d95713957e: BindingEntry = BindingEntry::new(
  super::specs_002::ID_c6d95713957e,
  super::specs_002::ABI_c6d95713957e,
  super::layouts_001::Layout_6b6e49270d9d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_110507f5707d: BindingEntry = BindingEntry::new(
  super::specs_002::ID_110507f5707d,
  super::specs_002::ABI_110507f5707d,
  super::layouts_001::Layout_6b6e49270d9d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_588fcee05e9e: BindingEntry = BindingEntry::new(
  super::specs_002::ID_588fcee05e9e,
  super::specs_002::ABI_588fcee05e9e,
  super::layouts_001::Layout_6b6e49270d9d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 5u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e9bb2d2c6f1d: BindingEntry = BindingEntry::new(
  super::specs_002::ID_e9bb2d2c6f1d,
  super::specs_002::ABI_e9bb2d2c6f1d,
  super::layouts_001::Layout_8d52718c8a18,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x44, 0x89, 0x77, 0x04],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 64u64
  })
);

pub static ENTRY_492172921786: BindingEntry = BindingEntry::new(
  super::specs_002::ID_492172921786,
  super::specs_002::ABI_492172921786,
  super::layouts_001::Layout_3343782645f2,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x57, 0xff, 0x3c
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 140u64
  })
);

pub static ENTRY_145e4612c0b1: BindingEntry = BindingEntry::new(
  super::specs_002::ID_145e4612c0b1,
  super::specs_002::ABI_145e4612c0b1,
  super::layouts_001::Layout_3fe33d35846b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x00, 0x8b, 0xfb],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c55cdb79d3f0: BindingEntry = BindingEntry::new(
  super::specs_002::ID_c55cdb79d3f0,
  super::specs_002::ABI_c55cdb79d3f0,
  super::layouts_001::Layout_3fe33d35846b,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x66, 0x2b, 0xd8],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 116u64
  })
);

pub static ENTRY_3da7c0e142f6: BindingEntry = BindingEntry::new(
  super::specs_002::ID_3da7c0e142f6,
  super::specs_002::ABI_3da7c0e142f6,
  super::layouts_001::Layout_899cd9047f3c,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x00, 0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x6c, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_22e2dbe7bbdf: BindingEntry = BindingEntry::new(
  super::specs_002::ID_22e2dbe7bbdf,
  super::specs_002::ABI_22e2dbe7bbdf,
  super::layouts_001::Layout_899cd9047f3c,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x1d, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x5c, 0x24
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 192u64
  })
);

pub static ENTRY_ca31cba9bf14: BindingEntry = BindingEntry::new(
  super::specs_002::ID_ca31cba9bf14,
  super::specs_002::ABI_ca31cba9bf14,
  super::layouts_001::Layout_d2a794c4e529,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e27c0362153c: BindingEntry = BindingEntry::new(
  super::specs_002::ID_e27c0362153c,
  super::specs_002::ABI_e27c0362153c,
  super::layouts_001::Layout_d2a794c4e529,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x00, 0x48, 0x8b, 0x43, 0x00, 0x80, 0x78, 0x00, 0x00, 0x74,
        0x00, 0x48, 0x8b, 0x43, 0x00, 0x80, 0x78, 0x00, 0x00, 0x75, 0x00, 0x0f, 0x1f, 0x40
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0x00, 0x00, 0xff,
        0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0x00, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_261a94d3fb35: BindingEntry = BindingEntry::new(
  super::specs_002::ID_261a94d3fb35,
  super::specs_002::ABI_261a94d3fb35,
  super::layouts_001::Layout_d2a794c4e529,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 2u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9ef9cbaf62c3: BindingEntry = BindingEntry::new(
  super::specs_002::ID_9ef9cbaf62c3,
  super::specs_002::ABI_9ef9cbaf62c3,
  super::layouts_001::Layout_d2a794c4e529,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6aef7c36afdd: BindingEntry = BindingEntry::new(
  super::specs_002::ID_6aef7c36afdd,
  super::specs_002::ABI_6aef7c36afdd,
  super::layouts_001::Layout_d2a794c4e529,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 5u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_fe68ae202a01: BindingEntry = BindingEntry::new(
  super::specs_002::ID_fe68ae202a01,
  super::specs_002::ABI_fe68ae202a01,
  super::layouts_001::Layout_74b4d2d602d0,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x0f, 0x84, 0x00, 0x00,
        0x00, 0x00, 0x48, 0x8b, 0x4e, 0x00, 0x00, 0x00, 0x00, 0xff, 0x50
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00,
        0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 1864u64
  })
);

pub static ENTRY_ccd912cde0d0: BindingEntry = BindingEntry::new(
  super::specs_002::ID_ccd912cde0d0,
  super::specs_002::ABI_ccd912cde0d0,
  super::layouts_001::Layout_18af00004736,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x47, 0x08, 0x0f, 0x28, 0xd0],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_aa7e6390098f: BindingEntry = BindingEntry::new(
  super::specs_002::ID_aa7e6390098f,
  super::specs_002::ABI_aa7e6390098f,
  super::layouts_001::Layout_18af00004736,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x66, 0x83, 0xf8, 0x4d],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5d547ed8f76b: BindingEntry = BindingEntry::new(
  super::specs_002::ID_5d547ed8f76b,
  super::specs_002::ABI_5d547ed8f76b,
  super::layouts_001::Layout_18af00004736,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0xbc, 0x24, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8d, 0x9c, 0x24, 0x00,
        0x00, 0x00, 0x00, 0x49, 0x8b, 0x5b, 0x40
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

pub static ENTRY_710a002737b7: BindingEntry = BindingEntry::new(
  super::specs_002::ID_710a002737b7,
  super::specs_002::ABI_710a002737b7,
  super::layouts_001::Layout_18af00004736,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(&[0x83, 0xfa, 0x0e, 0x73, 0x22], &[0xff, 0xff, 0xff, 0xff, 0xff])
      .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e864c6ade8d1: BindingEntry = BindingEntry::new(
  super::specs_002::ID_e864c6ade8d1,
  super::specs_002::ABI_e864c6ade8d1,
  super::layouts_001::Layout_18af00004736,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x0f, 0xb7, 0xc6, 0x4d, 0x8b, 0xcc],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e3f072e39df9: BindingEntry = BindingEntry::new(
  super::specs_002::ID_e3f072e39df9,
  super::specs_002::ABI_e3f072e39df9,
  super::layouts_001::Layout_b48e5d9011ca,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x45, 0x32, 0xff, 0x40, 0x32, 0xff],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_cf74d9b555fc: BindingEntry = BindingEntry::new(
  super::specs_002::ID_cf74d9b555fc,
  super::specs_002::ABI_cf74d9b555fc,
  super::layouts_001::Layout_6e802c0ba7ac,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xdb, 0x48, 0x8b, 0xfd, 0x66, 0x90],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_14c22c60e2f1: BindingEntry = BindingEntry::new(
  super::specs_002::ID_14c22c60e2f1,
  super::specs_002::ABI_14c22c60e2f1,
  super::layouts_001::Layout_6e802c0ba7ac,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xd2, 0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00,
        0x00, 0x48, 0x8b, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xf0
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00,
        0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_840d00bde4be: BindingEntry = BindingEntry::new(
  super::specs_002::ID_840d00bde4be,
  super::specs_002::ABI_840d00bde4be,
  super::layouts_001::Layout_6e802c0ba7ac,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x8b, 0x2d, 0x00, 0x00, 0x00, 0x00, 0x75],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 30448u64
  })
);

pub static ENTRY_a24b1984104c: BindingEntry = BindingEntry::new(
  super::specs_002::ID_a24b1984104c,
  super::specs_002::ABI_a24b1984104c,
  super::layouts_001::Layout_6e802c0ba7ac,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x4c, 0x8d, 0x35, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x09],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 30448u64
  })
);

pub static ENTRY_dc87ad0ef70b: BindingEntry = BindingEntry::new(
  super::specs_002::ID_dc87ad0ef70b,
  super::specs_002::ABI_dc87ad0ef70b,
  super::layouts_001::Layout_6ff3d0788dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xf8, 0x83, 0xf8, 0xff, 0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xcf
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_92bd4cb5ba07: BindingEntry = BindingEntry::new(
  super::specs_002::ID_92bd4cb5ba07,
  super::specs_002::ABI_92bd4cb5ba07,
  super::layouts_001::Layout_6ff3d0788dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x00, 0x48, 0x39, 0x5d],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_74d2d23c0de9: BindingEntry = BindingEntry::new(
  super::specs_002::ID_74d2d23c0de9,
  super::specs_002::ABI_74d2d23c0de9,
  super::layouts_001::Layout_6ff3d0788dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x00, 0x33, 0xd2, 0x48, 0x8d, 0x8e
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_94c2a7848d1f: BindingEntry = BindingEntry::new(
  super::specs_002::ID_94c2a7848d1f,
  super::specs_002::ABI_94c2a7848d1f,
  super::layouts_001::Layout_6ff3d0788dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x0f, 0xb7, 0x44, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_222e05b36e67: BindingEntry = BindingEntry::new(
  super::specs_002::ID_222e05b36e67,
  super::specs_002::ABI_222e05b36e67,
  super::layouts_001::Layout_6ff3d0788dbf,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x0f, 0xb6, 0xe8, 0x41, 0xb7],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_288666412fda: BindingEntry = BindingEntry::new(
  super::specs_002::ID_288666412fda,
  super::specs_002::ABI_288666412fda,
  super::layouts_001::Layout_2df5e222ef2f,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xf6, 0x74, 0x05
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5a73e28f4a90: BindingEntry = BindingEntry::new(
  super::specs_002::ID_5a73e28f4a90,
  super::specs_002::ABI_5a73e28f4a90,
  super::layouts_001::Layout_2df5e222ef2f,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x0f, 0x85, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0x1d
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_fab799df3b12: BindingEntry = BindingEntry::new(
  super::specs_002::ID_fab799df3b12,
  super::specs_002::ABI_fab799df3b12,
  super::layouts_001::Layout_2df5e222ef2f,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x48, 0x83, 0xc4, 0x00, 0x5e, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x80,
        0x7e
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 64u64
  })
);

pub static ENTRY_05f1494e86c9: BindingEntry = BindingEntry::new(
  super::specs_002::ID_05f1494e86c9,
  super::specs_002::ABI_05f1494e86c9,
  super::layouts_001::Layout_cbc44d0a1c56,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x8b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x41, 0x8b, 0xdf],
      &[0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[2u16] }),
    indirection: StaticIndirection::Address,
    length: 96u64
  })
);

pub static ENTRY_862ad92bc4b6: BindingEntry = BindingEntry::new(
  super::specs_002::ID_862ad92bc4b6,
  super::specs_002::ABI_862ad92bc4b6,
  super::layouts_001::Layout_cbc44d0a1c56,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x28, 0xf0, 0x45, 0x0f, 0x57,
        0xc0
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 96u64
  })
);

pub static ENTRY_415cae627fea: BindingEntry = BindingEntry::new(
  super::specs_002::ID_415cae627fea,
  super::specs_002::ABI_415cae627fea,
  super::layouts_001::Layout_cbc44d0a1c56,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x0f, 0xb6, 0xc8, 0x4c, 0x8b, 0xc7],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e803678ac1a5: BindingEntry = BindingEntry::new(
  super::specs_002::ID_e803678ac1a5,
  super::specs_002::ABI_e803678ac1a5,
  super::layouts_001::Layout_c0a4a2a2d59f,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0xf8, 0x40, 0x80, 0xe6],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bae027c35d34: BindingEntry = BindingEntry::new(
  super::specs_002::ID_bae027c35d34,
  super::specs_002::ABI_bae027c35d34,
  super::layouts_001::Layout_c0a4a2a2d59f,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x38, 0x05],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_690420417676: BindingEntry = BindingEntry::new(
  super::specs_002::ID_690420417676,
  super::specs_002::ABI_690420417676,
  super::layouts_001::Layout_2194a29137a7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x83, 0x00, 0x00, 0x00, 0x00, 0x45, 0x85, 0xff
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1025229f0d80: BindingEntry = BindingEntry::new(
  super::specs_002::ID_1025229f0d80,
  super::specs_002::ABI_1025229f0d80,
  super::layouts_001::Layout_2194a29137a7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0x86, 0x00, 0x00, 0x00, 0x00, 0x3b,
        0xd8
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_acae3b655e04: BindingEntry = BindingEntry::new(
  super::specs_002::ID_acae3b655e04,
  super::specs_002::ABI_acae3b655e04,
  super::layouts_001::Layout_fbef89cee8fe,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x3b, 0xc7, 0x75, 0x00, 0x32, 0xc0],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_09054905370a: BindingEntry = BindingEntry::new(
  super::specs_002::ID_09054905370a,
  super::specs_002::ABI_09054905370a,
  super::layouts_001::Layout_fbef89cee8fe,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd8, 0x48, 0x85, 0xc0, 0x74, 0x50, 0x48, 0x8b, 0xcb
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_85315db80e10: BindingEntry = BindingEntry::new(
  super::specs_002::ID_85315db80e10,
  super::specs_002::ABI_85315db80e10,
  super::layouts_001::Layout_fbef89cee8fe,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x3b, 0xc3, 0x74, 0x00, 0xb0, 0x01],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_92ee26719f50: BindingEntry = BindingEntry::new(
  super::specs_002::ID_92ee26719f50,
  super::specs_002::ABI_92ee26719f50,
  super::layouts_001::Layout_fbef89cee8fe,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x45, 0x33, 0xf6, 0x48, 0x8b, 0xf8, 0x45, 0x0f, 0x57, 0xc0
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6bf4c46fef02: BindingEntry = BindingEntry::new(
  super::specs_002::ID_6bf4c46fef02,
  super::specs_002::ABI_6bf4c46fef02,
  super::layouts_001::Layout_fbef89cee8fe,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x81, 0xec, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x48, 0x33,
        0xc4, 0x48, 0x89, 0x44, 0x24, 0x00, 0x48, 0x63, 0x05
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a8b898120684: BindingEntry = BindingEntry::new(
  super::specs_002::ID_a8b898120684,
  super::specs_002::ABI_a8b898120684,
  super::layouts_001::Layout_fbef89cee8fe,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x3b, 0xc6, 0x0f, 0x95, 0xc0
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 28400u64
  })
);

pub static ENTRY_cca40b6461b9: BindingEntry = BindingEntry::new(
  super::specs_002::ID_cca40b6461b9,
  super::specs_002::ABI_cca40b6461b9,
  super::layouts_001::Layout_fbef89cee8fe,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe9, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x01, 0xff, 0x50, 0x08, 0x48, 0x8b, 0xc8
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7bf319022b9f: BindingEntry = BindingEntry::new(
  super::specs_002::ID_7bf319022b9f,
  super::specs_002::ABI_7bf319022b9f,
  super::layouts_001::Layout_fbef89cee8fe,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x85, 0xd2, 0x74, 0x2c, 0x4c, 0x63, 0x89],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bb3ffb18117a: BindingEntry = BindingEntry::new(
  super::specs_002::ID_bb3ffb18117a,
  super::specs_002::ABI_bb3ffb18117a,
  super::layouts_001::Layout_fbef89cee8fe,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x3c, 0x00, 0x75, 0x00, 0x48, 0x63, 0x87],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d4c47ec153fa: BindingEntry = BindingEntry::new(
  super::specs_003::ID_d4c47ec153fa,
  super::specs_003::ABI_d4c47ec153fa,
  super::layouts_001::Layout_fbef89cee8fe,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x94
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5aba1b5a359f: BindingEntry = BindingEntry::new(
  super::specs_003::ID_5aba1b5a359f,
  super::specs_003::ABI_5aba1b5a359f,
  super::layouts_001::Layout_fbef89cee8fe,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x5c, 0x24, 0x00, 0x48, 0x83, 0xc4, 0x30, 0x5f, 0xc3, 0x8b, 0x83
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_585fd9613560: BindingEntry = BindingEntry::new(
  super::specs_003::ID_585fd9613560,
  super::specs_003::ABI_585fd9613560,
  super::layouts_001::Layout_fbef89cee8fe,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x81, 0xc4, 0xe0, 0x19, 0x00, 0x00, 0x41, 0x5f, 0x41, 0x5d
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_39d7c65ca875: BindingEntry = BindingEntry::new(
  super::specs_003::ID_39d7c65ca875,
  super::specs_003::ABI_39d7c65ca875,
  super::layouts_001::Layout_60cf9bd3b371,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x3b, 0xc3, 0x76, 0x0a],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_45a1dfb447dd: BindingEntry = BindingEntry::new(
  super::specs_003::ID_45a1dfb447dd,
  super::specs_003::ABI_45a1dfb447dd,
  super::layouts_001::Layout_60cf9bd3b371,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x44, 0x8b, 0xc2, 0x4c, 0x8b, 0xd1, 0x48, 0x8b, 0x11],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e0c622ec0f59: BindingEntry = BindingEntry::new(
  super::specs_003::ID_e0c622ec0f59,
  super::specs_003::ABI_e0c622ec0f59,
  super::layouts_001::Layout_60cf9bd3b371,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x89, 0x47, 0x0c],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a272c7e6be8c: BindingEntry = BindingEntry::new(
  super::specs_003::ID_a272c7e6be8c,
  super::specs_003::ABI_a272c7e6be8c,
  super::layouts_001::Layout_60cf9bd3b371,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x3b, 0xd8, 0x0f, 0x86],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d1455b19691a: BindingEntry = BindingEntry::new(
  super::specs_003::ID_d1455b19691a,
  super::specs_003::ABI_d1455b19691a,
  super::layouts_001::Layout_60cf9bd3b371,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x89, 0xb7],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_70ce30b4a4ee: BindingEntry = BindingEntry::new(
  super::specs_003::ID_70ce30b4a4ee,
  super::specs_003::ABI_70ce30b4a4ee,
  super::layouts_001::Layout_60cf9bd3b371,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0x1d, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xdb, 0x74, 0x27, 0x48, 0x8d, 0x4b, 0x20, 0xe8, 0x00,
        0x00, 0x00, 0x00, 0x48, 0x8d, 0x4b, 0x10, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xcb, 0xe8, 0x00, 0x00,
        0x00, 0x00, 0xba, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xcb, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xd2
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00,
        0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00,
        0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 48u64
  })
);

pub static ENTRY_8c14d80bc4ad: BindingEntry = BindingEntry::new(
  super::specs_003::ID_8c14d80bc4ad,
  super::specs_003::ABI_8c14d80bc4ad,
  super::layouts_001::Layout_60cf9bd3b371,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x32, 0x8b, 0xd7],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_edd37cfc2670: BindingEntry = BindingEntry::new(
  super::specs_003::ID_edd37cfc2670,
  super::specs_003::ABI_edd37cfc2670,
  super::layouts_001::Layout_60cf9bd3b371,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x44, 0x24, 0x70, 0x83, 0xf8, 0x01
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7151d9a6c714: BindingEntry = BindingEntry::new(
  super::specs_003::ID_7151d9a6c714,
  super::specs_003::ABI_7151d9a6c714,
  super::layouts_001::Layout_7e7dc658fcf0,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0x15, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xc8, 0x48, 0x83, 0xc4, 0x28
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 168u64
  })
);

pub static ENTRY_c72a51fb20e7: BindingEntry = BindingEntry::new(
  super::specs_003::ID_c72a51fb20e7,
  super::specs_003::ABI_c72a51fb20e7,
  super::layouts_001::Layout_c019a2f3a26c,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xf0, 0xeb, 0x41],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_cf474e84e8a8: BindingEntry = BindingEntry::new(
  super::specs_003::ID_cf474e84e8a8,
  super::specs_003::ABI_cf474e84e8a8,
  super::layouts_001::Layout_c019a2f3a26c,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xc0, 0x74, 0x00, 0x8b, 0xd3, 0x48, 0x8b, 0xc8, 0xe8, 0x00, 0x00,
        0x00, 0x00, 0x3c, 0x01
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00,
        0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d33528d9e293: BindingEntry = BindingEntry::new(
  super::specs_003::ID_d33528d9e293,
  super::specs_003::ABI_d33528d9e293,
  super::layouts_001::Layout_6bbd8fd4d70d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4271a6942bee: BindingEntry = BindingEntry::new(
  super::specs_003::ID_4271a6942bee,
  super::specs_003::ABI_4271a6942bee,
  super::layouts_001::Layout_6bbd8fd4d70d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ad2ce6e24e8e: BindingEntry = BindingEntry::new(
  super::specs_003::ID_ad2ce6e24e8e,
  super::specs_003::ABI_ad2ce6e24e8e,
  super::layouts_001::Layout_ee8bd586ac42,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xb0, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8b, 0xd6
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_af647c2bb841: BindingEntry = BindingEntry::new(
  super::specs_003::ID_af647c2bb841,
  super::specs_003::ABI_af647c2bb841,
  super::layouts_001::Layout_a607d19f1518,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x40, 0x88, 0x7d, 0x90, 0x48, 0x8b, 0xd8],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_33a37025e896: BindingEntry = BindingEntry::new(
  super::specs_003::ID_33a37025e896,
  super::specs_003::ABI_33a37025e896,
  super::layouts_002::Layout_d37286b795cd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 278u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a836f44d3248: BindingEntry = BindingEntry::new(
  super::specs_003::ID_a836f44d3248,
  super::specs_003::ABI_a836f44d3248,
  super::layouts_002::Layout_ef1f464af96b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x83, 0xec, 0x28, 0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xc0, 0x74, 0x2c
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b414dad74a3a: BindingEntry = BindingEntry::new(
  super::specs_003::ID_b414dad74a3a,
  super::specs_003::ABI_b414dad74a3a,
  super::layouts_002::Layout_ef1f464af96b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x00, 0x80, 0x4b, 0x00, 0x00, 0x48, 0x8b, 0xcb
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_428b462021cf: BindingEntry = BindingEntry::new(
  super::specs_003::ID_428b462021cf,
  super::specs_003::ABI_428b462021cf,
  super::layouts_002::Layout_ef1f464af96b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xd2, 0x48, 0x8b, 0xd8, 0x48, 0x85, 0xc0, 0x0f, 0x84
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5bbb88cb3ff3: BindingEntry = BindingEntry::new(
  super::specs_003::ID_5bbb88cb3ff3,
  super::specs_003::ABI_5bbb88cb3ff3,
  super::layouts_002::Layout_ef1f464af96b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xd8, 0x3b, 0x85],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_beb9ae87f6eb: BindingEntry = BindingEntry::new(
  super::specs_003::ID_beb9ae87f6eb,
  super::specs_003::ABI_beb9ae87f6eb,
  super::layouts_002::Layout_ef1f464af96b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x0f, 0xb6, 0x65, 0x00, 0x4c, 0x8b, 0xf8
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4ed5d82f4f4a: BindingEntry = BindingEntry::new(
  super::specs_003::ID_4ed5d82f4f4a,
  super::specs_003::ABI_4ed5d82f4f4a,
  super::layouts_002::Layout_ef1f464af96b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0x46, 0x00, 0x49, 0xbf],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2c5513dd877a: BindingEntry = BindingEntry::new(
  super::specs_003::ID_2c5513dd877a,
  super::specs_003::ABI_2c5513dd877a,
  super::layouts_002::Layout_ef1f464af96b,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x80, 0xa3],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 18432u64
  })
);

pub static ENTRY_94cad3a3772e: BindingEntry = BindingEntry::new(
  super::specs_003::ID_94cad3a3772e,
  super::specs_003::ABI_94cad3a3772e,
  super::layouts_002::Layout_ef1f464af96b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x8b, 0x5e, 0x18, 0x48, 0x8b, 0xf8],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e93d5e271d91: BindingEntry = BindingEntry::new(
  super::specs_003::ID_e93d5e271d91,
  super::specs_003::ABI_e93d5e271d91,
  super::layouts_002::Layout_ef1f464af96b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xdb, 0x74, 0x00, 0x48, 0x8d, 0x83
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c2ba6f4ccd21: BindingEntry = BindingEntry::new(
  super::specs_003::ID_c2ba6f4ccd21,
  super::specs_003::ABI_c2ba6f4ccd21,
  super::layouts_002::Layout_ef1f464af96b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd0, 0x48, 0x85, 0xc0, 0x74, 0x00, 0x80, 0xb8
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e0472ba73d1c: BindingEntry = BindingEntry::new(
  super::specs_003::ID_e0472ba73d1c,
  super::specs_003::ABI_e0472ba73d1c,
  super::layouts_002::Layout_ef1f464af96b,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xc0, 0x74, 0x00, 0x83, 0xb8, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x7c
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00,
        0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 18432u64
  })
);

pub static ENTRY_905c87cc820b: BindingEntry = BindingEntry::new(
  super::specs_003::ID_905c87cc820b,
  super::specs_003::ABI_905c87cc820b,
  super::layouts_002::Layout_ef1f464af96b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x89, 0xae, 0x00, 0x00, 0x00, 0x00, 0x80, 0xbe
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_98d7c3c31440: BindingEntry = BindingEntry::new(
  super::specs_003::ID_98d7c3c31440,
  super::specs_003::ABI_98d7c3c31440,
  super::layouts_002::Layout_ef1f464af96b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x00, 0x48, 0x8b, 0xfa, 0x48, 0x8b, 0xd9, 0xe8, 0x00,
        0x00, 0x00, 0x00, 0x4c, 0x8d, 0x83
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00,
        0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_371748f48415: BindingEntry = BindingEntry::new(
  super::specs_003::ID_371748f48415,
  super::specs_003::ABI_371748f48415,
  super::layouts_002::Layout_ef1f464af96b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x43, 0x00, 0x41, 0xb2],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_69e2bd6b1bec: BindingEntry = BindingEntry::new(
  super::specs_003::ID_69e2bd6b1bec,
  super::specs_003::ABI_69e2bd6b1bec,
  super::layouts_002::Layout_ef1f464af96b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x7c, 0x24, 0x00, 0x41, 0x56, 0x48, 0x83, 0xec, 0x00, 0x48, 0x8b,
        0xd9, 0x48, 0x89, 0x6c, 0x24
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9614bf40a798: BindingEntry = BindingEntry::new(
  super::specs_003::ID_9614bf40a798,
  super::specs_003::ABI_9614bf40a798,
  super::layouts_002::Layout_bed470238a95,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x57, 0x41, 0x54, 0x41, 0x56, 0x48, 0x83, 0xec, 0x20, 0x33, 0xff
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2b7f43465896: BindingEntry = BindingEntry::new(
  super::specs_003::ID_2b7f43465896,
  super::specs_003::ABI_2b7f43465896,
  super::layouts_002::Layout_bed470238a95,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x83, 0xec, 0x28, 0x83, 0xfa, 0x03, 0x73, 0x43],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d9424c2e3ff1: BindingEntry = BindingEntry::new(
  super::specs_003::ID_d9424c2e3ff1,
  super::specs_003::ABI_d9424c2e3ff1,
  super::layouts_002::Layout_bed470238a95,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x39, 0x27],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ecaff89f2f36: BindingEntry = BindingEntry::new(
  super::specs_003::ID_ecaff89f2f36,
  super::specs_003::ABI_ecaff89f2f36,
  super::layouts_002::Layout_bed470238a95,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x88, 0x86, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8b, 0xcc
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c83e170b9761: BindingEntry = BindingEntry::new(
  super::specs_003::ID_c83e170b9761,
  super::specs_003::ABI_c83e170b9761,
  super::layouts_002::Layout_bed470238a95,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x0f, 0xb6, 0x9e, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x4e
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5d32adb37f6e: BindingEntry = BindingEntry::new(
  super::specs_003::ID_5d32adb37f6e,
  super::specs_003::ABI_5d32adb37f6e,
  super::layouts_002::Layout_bed470238a95,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x45, 0x33, 0xd2, 0x4c, 0x8d, 0x81, 0x00, 0x00, 0x00, 0x00, 0x41, 0x8b, 0xc2, 0x4c, 0x8b, 0xc9, 0x49, 0x3b,
        0x10
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c957760b2ebb: BindingEntry = BindingEntry::new(
  super::specs_003::ID_c957760b2ebb,
  super::specs_003::ABI_c957760b2ebb,
  super::layouts_002::Layout_bed470238a95,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x33, 0xd2, 0x48, 0x8b, 0xcb, 0xe8, 0x00, 0x00,
        0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0xb2, 0x00, 0xe8
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00,
        0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d96ca7c2b1e8: BindingEntry = BindingEntry::new(
  super::specs_003::ID_d96ca7c2b1e8,
  super::specs_003::ABI_d96ca7c2b1e8,
  super::layouts_002::Layout_bed470238a95,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x83, 0xec, 0x20, 0x48, 0x83, 0x3d, 0x00, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd9, 0x74,
        0x39
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6e36ae93c164: BindingEntry = BindingEntry::new(
  super::specs_003::ID_6e36ae93c164,
  super::specs_003::ABI_6e36ae93c164,
  super::layouts_002::Layout_bed470238a95,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00,
        0x00, 0x00, 0xf3, 0x0f, 0x10, 0x9e
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00,
        0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_cecb24052e60: BindingEntry = BindingEntry::new(
  super::specs_003::ID_cecb24052e60,
  super::specs_003::ABI_cecb24052e60,
  super::layouts_002::Layout_dd96d96185fd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 70u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_310b3f848d86: BindingEntry = BindingEntry::new(
  super::specs_003::ID_310b3f848d86,
  super::specs_003::ABI_310b3f848d86,
  super::layouts_002::Layout_dd96d96185fd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 159u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bd928eb6b241: BindingEntry = BindingEntry::new(
  super::specs_003::ID_bd928eb6b241,
  super::specs_003::ABI_bd928eb6b241,
  super::layouts_002::Layout_dd96d96185fd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bfeaaf56ec33: BindingEntry = BindingEntry::new(
  super::specs_003::ID_bfeaaf56ec33,
  super::specs_003::ABI_bfeaaf56ec33,
  super::layouts_002::Layout_dd96d96185fd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 58u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e3b0f080906e: BindingEntry = BindingEntry::new(
  super::specs_003::ID_e3b0f080906e,
  super::specs_003::ABI_e3b0f080906e,
  super::layouts_002::Layout_dd96d96185fd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 28u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_515cc8d4b728: BindingEntry = BindingEntry::new(
  super::specs_003::ID_515cc8d4b728,
  super::specs_003::ABI_515cc8d4b728,
  super::layouts_002::Layout_dd96d96185fd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 258u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_cdc620da7559: BindingEntry = BindingEntry::new(
  super::specs_003::ID_cdc620da7559,
  super::specs_003::ABI_cdc620da7559,
  super::layouts_002::Layout_dd96d96185fd,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 266u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);
