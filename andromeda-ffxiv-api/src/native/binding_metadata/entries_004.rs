#![allow(non_upper_case_globals)]

use crate::native::support::{
  BindingEntry, BindingRoute, DirectRoute, RelativeFollow, Signature, StaticIndirection, StaticRoute, TargetDomain,
  VirtualRoute
};

pub static ENTRY_ab334a3ce68e: BindingEntry = BindingEntry::new(
  super::specs_008::ID_ab334a3ce68e,
  super::specs_008::ABI_ab334a3ce68e,
  super::layouts_003::Layout_4df4015a1285,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8d, 0x4f, 0xdd],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b4e9bcf1a8b7: BindingEntry = BindingEntry::new(
  super::specs_008::ID_b4e9bcf1a8b7,
  super::specs_008::ABI_b4e9bcf1a8b7,
  super::layouts_003::Layout_4df4015a1285,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xcd, 0x2b, 0xf0],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7e37b43cd94d: BindingEntry = BindingEntry::new(
  super::specs_008::ID_7e37b43cd94d,
  super::specs_008::ABI_7e37b43cd94d,
  super::layouts_003::Layout_4df4015a1285,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe9, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xcb, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x16
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_07d8381eed87: BindingEntry = BindingEntry::new(
  super::specs_008::ID_07d8381eed87,
  super::specs_008::ABI_07d8381eed87,
  super::layouts_003::Layout_4df4015a1285,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x81, 0xc2],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 14128u64
  })
);

pub static ENTRY_d2b747cb5fb0: BindingEntry = BindingEntry::new(
  super::specs_008::ID_d2b747cb5fb0,
  super::specs_008::ABI_d2b747cb5fb0,
  super::layouts_003::Layout_4df4015a1285,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x80, 0xbf, 0x00, 0x00, 0x00, 0x00, 0x00, 0x74, 0x57, 0x44, 0x0f, 0xb6, 0x8f,
        0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0x00, 0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_41bba697791b: BindingEntry = BindingEntry::new(
  super::specs_008::ID_41bba697791b,
  super::specs_008::ABI_41bba697791b,
  super::layouts_003::Layout_4df4015a1285,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x6c, 0x24, 0x00, 0x56, 0x57, 0x41, 0x56, 0x48, 0x83, 0xec, 0x50, 0x48, 0x8b, 0xe9, 0x44, 0x8b,
        0xf2
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a7f84442b75a: BindingEntry = BindingEntry::new(
  super::specs_008::ID_a7f84442b75a,
  super::specs_008::ABI_a7f84442b75a,
  super::layouts_003::Layout_4df4015a1285,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x4e, 0x00, 0x40, 0x88, 0x69],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_055fca2f65f9: BindingEntry = BindingEntry::new(
  super::specs_008::ID_055fca2f65f9,
  super::specs_008::ABI_055fca2f65f9,
  super::layouts_003::Layout_4df4015a1285,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xc0, 0x89, 0x87, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x47, 0x20
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0932a31e2d1c: BindingEntry = BindingEntry::new(
  super::specs_008::ID_0932a31e2d1c,
  super::specs_008::ABI_0932a31e2d1c,
  super::layouts_003::Layout_ab893e0fc1ba,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0xb8, 0x00, 0x00, 0x00, 0x00, 0x66,
        0x3b, 0xf0
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 96u64
  })
);

pub static ENTRY_3a8e0dffed50: BindingEntry = BindingEntry::new(
  super::specs_008::ID_3a8e0dffed50,
  super::specs_008::ABI_3a8e0dffed50,
  super::layouts_003::Layout_8668b78fabff,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xc7, 0x03, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x1a
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_98e492b73375: BindingEntry = BindingEntry::new(
  super::specs_008::ID_98e492b73375,
  super::specs_008::ABI_98e492b73375,
  super::layouts_003::Layout_8668b78fabff,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xc0,
        0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x88, 0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff,
        0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9c6d89d26334: BindingEntry = BindingEntry::new(
  super::specs_008::ID_9c6d89d26334,
  super::specs_008::ABI_9c6d89d26334,
  super::layouts_003::Layout_8668b78fabff,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x83, 0xec, 0x30, 0x8b, 0xda, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xc0, 0x74, 0x26
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9d963ad82cb8: BindingEntry = BindingEntry::new(
  super::specs_008::ID_9d963ad82cb8,
  super::specs_008::ABI_9d963ad82cb8,
  super::layouts_003::Layout_8668b78fabff,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x4f, 0x10, 0xe8, 0x00, 0x00, 0x00,
        0x00, 0x48, 0x8d, 0x4f, 0x20, 0x8b, 0xf0, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00,
        0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_644366f578d3: BindingEntry = BindingEntry::new(
  super::specs_008::ID_644366f578d3,
  super::specs_008::ABI_644366f578d3,
  super::layouts_003::Layout_8668b78fabff,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x30, 0x41, 0x8b, 0xd8, 0x8b, 0xfa, 0xe8, 0x00, 0x00,
        0x00, 0x00, 0x48, 0x85, 0xc0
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

pub static ENTRY_c6b81d169cad: BindingEntry = BindingEntry::new(
  super::specs_008::ID_c6b81d169cad,
  super::specs_008::ABI_c6b81d169cad,
  super::layouts_003::Layout_8668b78fabff,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x4f, 0x20, 0xe8, 0x00, 0x00, 0x00,
        0x00, 0x0f, 0xb6, 0xf8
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

pub static ENTRY_9fd1402a36c2: BindingEntry = BindingEntry::new(
  super::specs_008::ID_9fd1402a36c2,
  super::specs_008::ABI_9fd1402a36c2,
  super::layouts_003::Layout_c83ad416f518,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xf6, 0x89, 0xb7, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00,
        0x48, 0x8d, 0x55
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00,
        0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_471a76821a16: BindingEntry = BindingEntry::new(
  super::specs_008::ID_471a76821a16,
  super::specs_008::ABI_471a76821a16,
  super::layouts_003::Layout_c83ad416f518,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0xfe, 0xc6, 0x49, 0xff, 0xc7],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6291ff9354fc: BindingEntry = BindingEntry::new(
  super::specs_008::ID_6291ff9354fc,
  super::specs_008::ABI_6291ff9354fc,
  super::layouts_003::Layout_8cc6cd7bb827,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x45, 0x33, 0xf6, 0x0f, 0xb6, 0xd0],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ae77c42a275c: BindingEntry = BindingEntry::new(
  super::specs_008::ID_ae77c42a275c,
  super::specs_008::ABI_ae77c42a275c,
  super::layouts_003::Layout_8cc6cd7bb827,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x0f, 0xb6, 0xe0, 0x49, 0x8d, 0xbd, 0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d1e76b3af486: BindingEntry = BindingEntry::new(
  super::specs_008::ID_d1e76b3af486,
  super::specs_008::ABI_d1e76b3af486,
  super::layouts_003::Layout_8cc6cd7bb827,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0x44, 0x01],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 1088u64
  })
);

pub static ENTRY_667ac921e11d: BindingEntry = BindingEntry::new(
  super::specs_008::ID_667ac921e11d,
  super::specs_008::ABI_667ac921e11d,
  super::layouts_003::Layout_8cc6cd7bb827,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x40, 0x88, 0x77, 0x30],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e72267cb030f: BindingEntry = BindingEntry::new(
  super::specs_008::ID_e72267cb030f,
  super::specs_008::ABI_e72267cb030f,
  super::layouts_003::Layout_8cc6cd7bb827,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x04, 0x33, 0xed],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7b355f4416c2: BindingEntry = BindingEntry::new(
  super::specs_008::ID_7b355f4416c2,
  super::specs_008::ABI_7b355f4416c2,
  super::layouts_003::Layout_8cc6cd7bb827,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x0f, 0xb7, 0xc2, 0x0f, 0xb6, 0x44, 0x08],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_196aae04ee55: BindingEntry = BindingEntry::new(
  super::specs_008::ID_196aae04ee55,
  super::specs_008::ABI_196aae04ee55,
  super::layouts_003::Layout_8cc6cd7bb827,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x0f, 0xb7, 0xc2, 0x80, 0xe2, 0x07],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_49663a3138f8: BindingEntry = BindingEntry::new(
  super::specs_008::ID_49663a3138f8,
  super::specs_008::ABI_49663a3138f8,
  super::layouts_003::Layout_8cc6cd7bb827,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x83, 0xec, 0x38, 0x80, 0xb9, 0x00, 0x00, 0x00, 0x00, 0x00, 0xc7, 0x81, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x74, 0x1f
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_368ab60c94cb: BindingEntry = BindingEntry::new(
  super::specs_008::ID_368ab60c94cb,
  super::specs_008::ABI_368ab60c94cb,
  super::layouts_003::Layout_8cc6cd7bb827,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8b, 0x46, 0x28, 0xc7, 0x00],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_47f577740551: BindingEntry = BindingEntry::new(
  super::specs_008::ID_47f577740551,
  super::specs_008::ABI_47f577740551,
  super::layouts_003::Layout_8cc6cd7bb827,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x47, 0x00, 0x8d, 0x4b, 0x00, 0x48, 0x69, 0xd1
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_289f6d4bb47d: BindingEntry = BindingEntry::new(
  super::specs_008::ID_289f6d4bb47d,
  super::specs_008::ABI_289f6d4bb47d,
  super::layouts_003::Layout_c376ae449bb2,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x83, 0xec, 0x38, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x45, 0x33, 0xc9, 0xc7, 0x44, 0x24, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x45, 0x33, 0xc0, 0x8b, 0xd0, 0xb9, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48,
        0x83, 0xc4, 0x38, 0xc3, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0x40, 0x53
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00,
        0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5d6b050b5f57: BindingEntry = BindingEntry::new(
  super::specs_008::ID_5d6b050b5f57,
  super::specs_008::ABI_5d6b050b5f57,
  super::layouts_003::Layout_c376ae449bb2,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x32, 0xc0, 0x4c, 0x8d, 0x81, 0x00, 0x00, 0x00, 0x00, 0x41, 0xb9, 0x00, 0x00, 0x00, 0x00, 0x90, 0x41, 0x81,
        0x38, 0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff,
        0xff, 0x00, 0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_30d6e2767c96: BindingEntry = BindingEntry::new(
  super::specs_008::ID_30d6e2767c96,
  super::specs_008::ABI_30d6e2767c96,
  super::layouts_003::Layout_246ea5c3981d,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x47
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 4132u64
  })
);

pub static ENTRY_7ef3518c4377: BindingEntry = BindingEntry::new(
  super::specs_008::ID_7ef3518c4377,
  super::specs_008::ABI_7ef3518c4377,
  super::layouts_003::Layout_246ea5c3981d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x00, 0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x8b,
        0xfa
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7da08fa96d04: BindingEntry = BindingEntry::new(
  super::specs_008::ID_7da08fa96d04,
  super::specs_008::ABI_7da08fa96d04,
  super::layouts_003::Layout_246ea5c3981d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x00, 0x44, 0x0b, 0xf7],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5745e80fbaee: BindingEntry = BindingEntry::new(
  super::specs_008::ID_5745e80fbaee,
  super::specs_008::ABI_5745e80fbaee,
  super::layouts_003::Layout_246ea5c3981d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x33, 0xc0, 0x4c, 0x8b, 0xd1, 0x66, 0x3b, 0xc2, 0x7f, 0x00, 0x45, 0x84, 0xc9, 0x74, 0x00, 0xb8, 0x00, 0x00,
        0x00, 0x00, 0x66, 0x3b, 0xd0, 0x73, 0x00, 0x48, 0x0f, 0xbf, 0xc2
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0x00,
        0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_feae6de53c02: BindingEntry = BindingEntry::new(
  super::specs_008::ID_feae6de53c02,
  super::specs_008::ABI_feae6de53c02,
  super::layouts_003::Layout_e8b096e09a86,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x00, 0x81, 0xc2, 0x00, 0x00, 0x00, 0x00, 0x41, 0x8b,
        0xf8
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5f02b1ef8f73: BindingEntry = BindingEntry::new(
  super::specs_008::ID_5f02b1ef8f73,
  super::specs_008::ABI_5f02b1ef8f73,
  super::layouts_003::Layout_e8b096e09a86,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 325u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4da708f30bb6: BindingEntry = BindingEntry::new(
  super::specs_008::ID_4da708f30bb6,
  super::specs_008::ABI_4da708f30bb6,
  super::layouts_003::Layout_6f35180b37d9,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x44, 0x24, 0x00, 0x0f, 0x57, 0xc0
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 6280u64
  })
);

pub static ENTRY_27e684e44e81: BindingEntry = BindingEntry::new(
  super::specs_008::ID_27e684e44e81,
  super::specs_008::ABI_27e684e44e81,
  super::layouts_003::Layout_6f35180b37d9,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x00, 0x0b, 0xf3],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_54c108165b22: BindingEntry = BindingEntry::new(
  super::specs_008::ID_54c108165b22,
  super::specs_008::ABI_54c108165b22,
  super::layouts_003::Layout_6f35180b37d9,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x41, 0xb0, 0x00, 0x48, 0x8b,
        0xce
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0xff, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_772ce70b0099: BindingEntry = BindingEntry::new(
  super::specs_008::ID_772ce70b0099,
  super::specs_008::ABI_772ce70b0099,
  super::layouts_003::Layout_6f35180b37d9,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x85, 0xd2, 0x0f, 0x85, 0x00, 0x00, 0x00, 0x00,
        0x48, 0x8b, 0x46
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

pub static ENTRY_14cd3a5c93b3: BindingEntry = BindingEntry::new(
  super::specs_008::ID_14cd3a5c93b3,
  super::specs_008::ABI_14cd3a5c93b3,
  super::layouts_003::Layout_6f35180b37d9,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x1a, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x57, 0x40
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3868eab44ea6: BindingEntry = BindingEntry::new(
  super::specs_008::ID_3868eab44ea6,
  super::specs_008::ABI_3868eab44ea6,
  super::layouts_003::Layout_6f35180b37d9,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x08, 0x48, 0x8b, 0x47, 0x28
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0602010fafee: BindingEntry = BindingEntry::new(
  super::specs_008::ID_0602010fafee,
  super::specs_008::ABI_0602010fafee,
  super::layouts_003::Layout_f923392bed61,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0xb8, 0x00, 0x00, 0x00,
        0x00, 0x0f, 0x45, 0xf8
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00,
        0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 1120u64
  })
);

pub static ENTRY_967c274dd427: BindingEntry = BindingEntry::new(
  super::specs_008::ID_967c274dd427,
  super::specs_008::ABI_967c274dd427,
  super::layouts_003::Layout_22215edd67ed,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xc0, 0x75, 0x0d, 0x32,
        0xc0
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 29620u64
  })
);

pub static ENTRY_105a38a1aea9: BindingEntry = BindingEntry::new(
  super::specs_008::ID_105a38a1aea9,
  super::specs_008::ABI_105a38a1aea9,
  super::layouts_003::Layout_22215edd67ed,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x20, 0x45, 0x33, 0xd2, 0x48, 0x8d, 0x41, 0x44
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_48762be823ec: BindingEntry = BindingEntry::new(
  super::specs_008::ID_48762be823ec,
  super::specs_008::ABI_48762be823ec,
  super::layouts_003::Layout_22215edd67ed,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x0d, 0x48, 0x8d, 0x05],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_80ca2d8152f6: BindingEntry = BindingEntry::new(
  super::specs_008::ID_80ca2d8152f6,
  super::specs_008::ABI_80ca2d8152f6,
  super::layouts_004::Layout_dda8de0fa025,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x66, 0x3b, 0xbb, 0x00, 0x00, 0x00, 0x00, 0x75
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_df4bad154474: BindingEntry = BindingEntry::new(
  super::specs_008::ID_df4bad154474,
  super::specs_008::ABI_df4bad154474,
  super::layouts_004::Layout_76eb42ac65dc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xf8, 0x48, 0x8b, 0xcb, 0x83, 0xf8, 0xff
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2221bdd9ee80: BindingEntry = BindingEntry::new(
  super::specs_008::ID_2221bdd9ee80,
  super::specs_008::ABI_2221bdd9ee80,
  super::layouts_004::Layout_76eb42ac65dc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x89, 0x44, 0xfc, 0x00],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_08fb636ec1db: BindingEntry = BindingEntry::new(
  super::specs_008::ID_08fb636ec1db,
  super::specs_008::ABI_08fb636ec1db,
  super::layouts_004::Layout_76eb42ac65dc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0xc7, 0x44, 0xbe],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ca5845988274: BindingEntry = BindingEntry::new(
  super::specs_008::ID_ca5845988274,
  super::specs_008::ABI_ca5845988274,
  super::layouts_004::Layout_76eb42ac65dc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xe8, 0x4c, 0x8d, 0x35],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9fb6a93e08d1: BindingEntry = BindingEntry::new(
  super::specs_009::ID_9fb6a93e08d1,
  super::specs_009::ABI_9fb6a93e08d1,
  super::layouts_004::Layout_76eb42ac65dc,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0xc0, 0x4d, 0x85, 0xc0],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_eea647596b8b: BindingEntry = BindingEntry::new(
  super::specs_009::ID_eea647596b8b,
  super::specs_009::ABI_eea647596b8b,
  super::layouts_004::Layout_76eb42ac65dc,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0xc7, 0x43, 0x60, 0xff, 0xff, 0xff,
        0xff
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 4000u64
  })
);

pub static ENTRY_bfd21ffe6134: BindingEntry = BindingEntry::new(
  super::specs_009::ID_bfd21ffe6134,
  super::specs_009::ABI_bfd21ffe6134,
  super::layouts_004::Layout_d24a59230677,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xdb, 0x8b, 0xf8, 0x85, 0xc0, 0x74, 0x00, 0x66, 0x90, 0x48, 0x8b, 0x4c
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4c85281431fe: BindingEntry = BindingEntry::new(
  super::specs_009::ID_4c85281431fe,
  super::specs_009::ABI_4c85281431fe,
  super::layouts_004::Layout_d24a59230677,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x4c, 0x8b, 0xdc, 0x53, 0x48, 0x81, 0xec, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00,
        0x48, 0x33, 0xc4, 0x48, 0x89, 0x84, 0x24, 0x00, 0x00, 0x00, 0x00, 0x49, 0x89, 0x6b, 0x00, 0x48, 0x8b, 0xd9,
        0x49, 0x89, 0x7b
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_dfa7e4189ad5: BindingEntry = BindingEntry::new(
  super::specs_009::ID_dfa7e4189ad5,
  super::specs_009::ABI_dfa7e4189ad5,
  super::layouts_004::Layout_d24a59230677,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8b, 0x06, 0x44, 0x0f, 0xb6, 0xc5],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_14a362f316b3: BindingEntry = BindingEntry::new(
  super::specs_009::ID_14a362f316b3,
  super::specs_009::ABI_14a362f316b3,
  super::layouts_004::Layout_d24a59230677,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x41, 0x56, 0x48, 0x83, 0xec, 0x00, 0x48, 0x89, 0x6c, 0x24, 0x00, 0x44, 0x0f,
        0xb7, 0xf2
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_51c4bd0b75c2: BindingEntry = BindingEntry::new(
  super::specs_009::ID_51c4bd0b75c2,
  super::specs_009::ABI_51c4bd0b75c2,
  super::layouts_004::Layout_316c2049c7b6,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xc0, 0x74, 0x00, 0x48,
        0x39, 0xb0, 0x00, 0x00, 0x00, 0x00, 0x74, 0x00, 0xff, 0xc3
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff,
        0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 336u64
  })
);

pub static ENTRY_d5514046f723: BindingEntry = BindingEntry::new(
  super::specs_009::ID_d5514046f723,
  super::specs_009::ABI_d5514046f723,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 13u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_223e27e7b886: BindingEntry = BindingEntry::new(
  super::specs_009::ID_223e27e7b886,
  super::specs_009::ABI_223e27e7b886,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 61u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e2bc2a151fe1: BindingEntry = BindingEntry::new(
  super::specs_009::ID_e2bc2a151fe1,
  super::specs_009::ABI_e2bc2a151fe1,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 12u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4e79abc36a14: BindingEntry = BindingEntry::new(
  super::specs_009::ID_4e79abc36a14,
  super::specs_009::ABI_4e79abc36a14,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0xf8, 0xb8],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a7e13b8e29a7: BindingEntry = BindingEntry::new(
  super::specs_009::ID_a7e13b8e29a7,
  super::specs_009::ABI_a7e13b8e29a7,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 47u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_87f740aab8cb: BindingEntry = BindingEntry::new(
  super::specs_009::ID_87f740aab8cb,
  super::specs_009::ABI_87f740aab8cb,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 24u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5ae9e9baa3ce: BindingEntry = BindingEntry::new(
  super::specs_009::ID_5ae9e9baa3ce,
  super::specs_009::ABI_5ae9e9baa3ce,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 23u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8191fe7f7fd1: BindingEntry = BindingEntry::new(
  super::specs_009::ID_8191fe7f7fd1,
  super::specs_009::ABI_8191fe7f7fd1,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 30u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7642c6ce548b: BindingEntry = BindingEntry::new(
  super::specs_009::ID_7642c6ce548b,
  super::specs_009::ABI_7642c6ce548b,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 8u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e9215b3273be: BindingEntry = BindingEntry::new(
  super::specs_009::ID_e9215b3273be,
  super::specs_009::ABI_e9215b3273be,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c1db5a25c631: BindingEntry = BindingEntry::new(
  super::specs_009::ID_c1db5a25c631,
  super::specs_009::ABI_c1db5a25c631,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 48u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d7da04b30392: BindingEntry = BindingEntry::new(
  super::specs_009::ID_d7da04b30392,
  super::specs_009::ABI_d7da04b30392,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x6c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83,
        0xec, 0x20, 0x48, 0x8b, 0x35, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xf9
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7addb16d031a: BindingEntry = BindingEntry::new(
  super::specs_009::ID_7addb16d031a,
  super::specs_009::ABI_7addb16d031a,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xff, 0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0xf3, 0x0f, 0x10, 0x97
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9179d54df536: BindingEntry = BindingEntry::new(
  super::specs_009::ID_9179d54df536,
  super::specs_009::ABI_9179d54df536,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x89, 0x85, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x57, 0xc0
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_96d78e30c514: BindingEntry = BindingEntry::new(
  super::specs_009::ID_96d78e30c514,
  super::specs_009::ABI_96d78e30c514,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x63, 0xf4],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a43c28590bc6: BindingEntry = BindingEntry::new(
  super::specs_009::ID_a43c28590bc6,
  super::specs_009::ABI_a43c28590bc6,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 7u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_45d4d5df0afb: BindingEntry = BindingEntry::new(
  super::specs_009::ID_45d4d5df0afb,
  super::specs_009::ABI_45d4d5df0afb,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 11u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_cec4b996dcb4: BindingEntry = BindingEntry::new(
  super::specs_009::ID_cec4b996dcb4,
  super::specs_009::ABI_cec4b996dcb4,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 70u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4cb4b3a54f94: BindingEntry = BindingEntry::new(
  super::specs_009::ID_4cb4b3a54f94,
  super::specs_009::ABI_4cb4b3a54f94,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 62u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_608efeba16eb: BindingEntry = BindingEntry::new(
  super::specs_009::ID_608efeba16eb,
  super::specs_009::ABI_608efeba16eb,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 58u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ecb8de7def12: BindingEntry = BindingEntry::new(
  super::specs_009::ID_ecb8de7def12,
  super::specs_009::ABI_ecb8de7def12,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 59u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_86d5d9d9fe1e: BindingEntry = BindingEntry::new(
  super::specs_009::ID_86d5d9d9fe1e,
  super::specs_009::ABI_86d5d9d9fe1e,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x00, 0x48, 0x8b, 0x17, 0x45, 0x33, 0xc9
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2ffde339cd02: BindingEntry = BindingEntry::new(
  super::specs_009::ID_2ffde339cd02,
  super::specs_009::ABI_2ffde339cd02,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x00, 0x33, 0xff, 0x48, 0x89, 0xb4, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8bf7f04ec945: BindingEntry = BindingEntry::new(
  super::specs_009::ID_8bf7f04ec945,
  super::specs_009::ABI_8bf7f04ec945,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 22u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_306ba1755b2e: BindingEntry = BindingEntry::new(
  super::specs_009::ID_306ba1755b2e,
  super::specs_009::ABI_306ba1755b2e,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 69u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ea5823727234: BindingEntry = BindingEntry::new(
  super::specs_009::ID_ea5823727234,
  super::specs_009::ABI_ea5823727234,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 20u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d66bc1497465: BindingEntry = BindingEntry::new(
  super::specs_009::ID_d66bc1497465,
  super::specs_009::ABI_d66bc1497465,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 55u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d4a9a7363a2d: BindingEntry = BindingEntry::new(
  super::specs_009::ID_d4a9a7363a2d,
  super::specs_009::ABI_d4a9a7363a2d,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 56u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_cd3eba0f6058: BindingEntry = BindingEntry::new(
  super::specs_009::ID_cd3eba0f6058,
  super::specs_009::ABI_cd3eba0f6058,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 16u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1e67d8694391: BindingEntry = BindingEntry::new(
  super::specs_009::ID_1e67d8694391,
  super::specs_009::ABI_1e67d8694391,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 17u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_46f9f515f391: BindingEntry = BindingEntry::new(
  super::specs_009::ID_46f9f515f391,
  super::specs_009::ABI_46f9f515f391,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x28, 0x74, 0x24, 0x00, 0x80, 0x3d],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8b6656a3c947: BindingEntry = BindingEntry::new(
  super::specs_009::ID_8b6656a3c947,
  super::specs_009::ABI_8b6656a3c947,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x80, 0x89, 0x00, 0x00, 0x00, 0x00, 0x00, 0x88, 0x51],
      &[0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_68871cf45184: BindingEntry = BindingEntry::new(
  super::specs_009::ID_68871cf45184,
  super::specs_009::ABI_68871cf45184,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x83, 0x4b, 0x70, 0x01],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_167971190315: BindingEntry = BindingEntry::new(
  super::specs_009::ID_167971190315,
  super::specs_009::ABI_167971190315,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 34u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0c4fe4b01723: BindingEntry = BindingEntry::new(
  super::specs_009::ID_0c4fe4b01723,
  super::specs_009::ABI_0c4fe4b01723,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x3b, 0xff, 0x75],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_157fc01e89b4: BindingEntry = BindingEntry::new(
  super::specs_009::ID_157fc01e89b4,
  super::specs_009::ABI_157fc01e89b4,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 15u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e29083a07ba5: BindingEntry = BindingEntry::new(
  super::specs_009::ID_e29083a07ba5,
  super::specs_009::ABI_e29083a07ba5,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x4f, 0x00, 0x89, 0x8e],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_df1c8afba716: BindingEntry = BindingEntry::new(
  super::specs_009::ID_df1c8afba716,
  super::specs_009::ABI_df1c8afba716,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 21u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0e328d158c61: BindingEntry = BindingEntry::new(
  super::specs_009::ID_0e328d158c61,
  super::specs_009::ABI_0e328d158c61,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 60u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0fe2f26b8348: BindingEntry = BindingEntry::new(
  super::specs_009::ID_0fe2f26b8348,
  super::specs_009::ABI_0fe2f26b8348,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 36u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_43fcf97c8590: BindingEntry = BindingEntry::new(
  super::specs_009::ID_43fcf97c8590,
  super::specs_009::ABI_43fcf97c8590,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 14u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_dedf2b8e3360: BindingEntry = BindingEntry::new(
  super::specs_009::ID_dedf2b8e3360,
  super::specs_009::ABI_dedf2b8e3360,
  super::layouts_004::Layout_30b8ab87bc9e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 49u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0bcf66239cae: BindingEntry = BindingEntry::new(
  super::specs_009::ID_0bcf66239cae,
  super::specs_009::ABI_0bcf66239cae,
  super::layouts_004::Layout_ef9b34617288,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x56, 0x48, 0x83, 0xec, 0x00, 0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x48, 0x33, 0xc4, 0x48, 0x89,
        0x44, 0x24, 0x00, 0x8b, 0x41
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);
