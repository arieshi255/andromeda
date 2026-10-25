#![allow(non_upper_case_globals)]

use crate::native::support::{
  BindingEntry, BindingRoute, DirectRoute, RelativeFollow, Signature, TargetDomain, VirtualRoute
};

pub static ENTRY_a7241d8fedce: BindingEntry = BindingEntry::new(
  super::specs_052::ID_a7241d8fedce,
  super::specs_052::ABI_a7241d8fedce,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 47u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b28c33ed599b: BindingEntry = BindingEntry::new(
  super::specs_052::ID_b28c33ed599b,
  super::specs_052::ABI_b28c33ed599b,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x8b, 0xcf, 0xbf],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_59c5b4594529: BindingEntry = BindingEntry::new(
  super::specs_052::ID_59c5b4594529,
  super::specs_052::ABI_59c5b4594529,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4570c70d9573: BindingEntry = BindingEntry::new(
  super::specs_052::ID_4570c70d9573,
  super::specs_052::ABI_4570c70d9573,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x85, 0xd2, 0x74, 0x1a, 0x48, 0x8b, 0x81, 0x00, 0x00, 0x00, 0x00],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0ed9c5c971de: BindingEntry = BindingEntry::new(
  super::specs_052::ID_0ed9c5c971de,
  super::specs_052::ABI_0ed9c5c971de,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xd2, 0x48, 0x8d, 0x9f],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d6f61f875713: BindingEntry = BindingEntry::new(
  super::specs_052::ID_d6f61f875713,
  super::specs_052::ABI_d6f61f875713,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x5c, 0x24, 0x00, 0x40, 0xf6, 0xc5, 0x01
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f29b3bfa3588: BindingEntry = BindingEntry::new(
  super::specs_052::ID_f29b3bfa3588,
  super::specs_052::ABI_f29b3bfa3588,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 44u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_007d01a8e9e5: BindingEntry = BindingEntry::new(
  super::specs_052::ID_007d01a8e9e5,
  super::specs_052::ABI_007d01a8e9e5,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 42u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3804b1774d77: BindingEntry = BindingEntry::new(
  super::specs_052::ID_3804b1774d77,
  super::specs_052::ABI_3804b1774d77,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0xe8, 0x8b, 0x44, 0x24, 0x20],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f366ff23b23b: BindingEntry = BindingEntry::new(
  super::specs_052::ID_f366ff23b23b,
  super::specs_052::ABI_f366ff23b23b,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe9, 0x00, 0x00, 0x00, 0x00, 0x83, 0xc3, 0xf9],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_25667c4a8c4a: BindingEntry = BindingEntry::new(
  super::specs_052::ID_25667c4a8c4a,
  super::specs_052::ABI_25667c4a8c4a,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xc8, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x4c, 0x24, 0x00,
        0x0f, 0xb6, 0xf8
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00,
        0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_cff959c8dde7: BindingEntry = BindingEntry::new(
  super::specs_052::ID_cff959c8dde7,
  super::specs_052::ABI_cff959c8dde7,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 54u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a395fd1c7abf: BindingEntry = BindingEntry::new(
  super::specs_052::ID_a395fd1c7abf,
  super::specs_052::ABI_a395fd1c7abf,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 37u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d8821dce15bf: BindingEntry = BindingEntry::new(
  super::specs_052::ID_d8821dce15bf,
  super::specs_052::ABI_d8821dce15bf,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8d, 0x3c, 0x36],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a2fd53190ab4: BindingEntry = BindingEntry::new(
  super::specs_052::ID_a2fd53190ab4,
  super::specs_052::ABI_a2fd53190ab4,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x85, 0xdd, 0x74],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_08c15f5bad30: BindingEntry = BindingEntry::new(
  super::specs_052::ID_08c15f5bad30,
  super::specs_052::ABI_08c15f5bad30,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x45, 0x33, 0xff, 0x48, 0x89, 0x43],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c079044cbc08: BindingEntry = BindingEntry::new(
  super::specs_052::ID_c079044cbc08,
  super::specs_052::ABI_c079044cbc08,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x66, 0x45, 0x2b, 0xe6],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ca17546630ce: BindingEntry = BindingEntry::new(
  super::specs_052::ID_ca17546630ce,
  super::specs_052::ABI_ca17546630ce,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x0f, 0x28, 0xfb],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ba1198762785: BindingEntry = BindingEntry::new(
  super::specs_052::ID_ba1198762785,
  super::specs_052::ABI_ba1198762785,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x84, 0xb7],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7717da1a06a3: BindingEntry = BindingEntry::new(
  super::specs_052::ID_7717da1a06a3,
  super::specs_052::ABI_7717da1a06a3,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 12u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_fc3340cbef9b: BindingEntry = BindingEntry::new(
  super::specs_052::ID_fc3340cbef9b,
  super::specs_052::ABI_fc3340cbef9b,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 30u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6626206f47af: BindingEntry = BindingEntry::new(
  super::specs_052::ID_6626206f47af,
  super::specs_052::ABI_6626206f47af,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 24u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_17f384a83603: BindingEntry = BindingEntry::new(
  super::specs_052::ID_17f384a83603,
  super::specs_052::ABI_17f384a83603,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x66, 0x2b, 0xde],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ab0cf87f8aac: BindingEntry = BindingEntry::new(
  super::specs_052::ID_ab0cf87f8aac,
  super::specs_052::ABI_ab0cf87f8aac,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x40, 0x2a, 0xc7],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_17b60af06c53: BindingEntry = BindingEntry::new(
  super::specs_052::ID_17b60af06c53,
  super::specs_052::ABI_17b60af06c53,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xbf, 0xcb, 0x0f, 0x28, 0xf8],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_510a3d56ed70: BindingEntry = BindingEntry::new(
  super::specs_052::ID_510a3d56ed70,
  super::specs_052::ABI_510a3d56ed70,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 15u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6c5cc56fd6d3: BindingEntry = BindingEntry::new(
  super::specs_052::ID_6c5cc56fd6d3,
  super::specs_052::ABI_6c5cc56fd6d3,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0xc1, 0xef],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_05a6a8b4d9db: BindingEntry = BindingEntry::new(
  super::specs_052::ID_05a6a8b4d9db,
  super::specs_052::ABI_05a6a8b4d9db,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 35u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5fdb1d3e67a7: BindingEntry = BindingEntry::new(
  super::specs_052::ID_5fdb1d3e67a7,
  super::specs_052::ABI_5fdb1d3e67a7,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 27u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5261e1d57811: BindingEntry = BindingEntry::new(
  super::specs_052::ID_5261e1d57811,
  super::specs_052::ABI_5261e1d57811,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 10u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_157558b3962d: BindingEntry = BindingEntry::new(
  super::specs_052::ID_157558b3962d,
  super::specs_052::ABI_157558b3962d,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 11u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_345e6506d4f4: BindingEntry = BindingEntry::new(
  super::specs_052::ID_345e6506d4f4,
  super::specs_052::ABI_345e6506d4f4,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 71u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1228173f9523: BindingEntry = BindingEntry::new(
  super::specs_052::ID_1228173f9523,
  super::specs_052::ABI_1228173f9523,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 22u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bc0ada252963: BindingEntry = BindingEntry::new(
  super::specs_052::ID_bc0ada252963,
  super::specs_052::ABI_bc0ada252963,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 57u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_45bab40fc14f: BindingEntry = BindingEntry::new(
  super::specs_052::ID_45bab40fc14f,
  super::specs_052::ABI_45bab40fc14f,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 69u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_648f5ffb8a3e: BindingEntry = BindingEntry::new(
  super::specs_052::ID_648f5ffb8a3e,
  super::specs_052::ABI_648f5ffb8a3e,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 6u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_61afed5b18c6: BindingEntry = BindingEntry::new(
  super::specs_052::ID_61afed5b18c6,
  super::specs_052::ABI_61afed5b18c6,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 16u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b1b8f47102d5: BindingEntry = BindingEntry::new(
  super::specs_052::ID_b1b8f47102d5,
  super::specs_052::ABI_b1b8f47102d5,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 41u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_514922f45307: BindingEntry = BindingEntry::new(
  super::specs_052::ID_514922f45307,
  super::specs_052::ABI_514922f45307,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 66u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3e8d42399c81: BindingEntry = BindingEntry::new(
  super::specs_052::ID_3e8d42399c81,
  super::specs_052::ABI_3e8d42399c81,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 46u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7c6586ad7f9d: BindingEntry = BindingEntry::new(
  super::specs_052::ID_7c6586ad7f9d,
  super::specs_052::ABI_7c6586ad7f9d,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xbf, 0x94, 0x24, 0x00, 0x00, 0x00, 0x00, 0x03, 0x96, 0x00, 0x00, 0x00,
        0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00,
        0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_835a8cd8f680: BindingEntry = BindingEntry::new(
  super::specs_052::ID_835a8cd8f680,
  super::specs_052::ABI_835a8cd8f680,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 61u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6304efde2e7d: BindingEntry = BindingEntry::new(
  super::specs_052::ID_6304efde2e7d,
  super::specs_052::ABI_6304efde2e7d,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 59u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_716523193b2f: BindingEntry = BindingEntry::new(
  super::specs_052::ID_716523193b2f,
  super::specs_052::ABI_716523193b2f,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 63u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9c96b961b88e: BindingEntry = BindingEntry::new(
  super::specs_052::ID_9c96b961b88e,
  super::specs_052::ABI_9c96b961b88e,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 62u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_df762109f5b2: BindingEntry = BindingEntry::new(
  super::specs_052::ID_df762109f5b2,
  super::specs_052::ABI_df762109f5b2,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 20u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_43515859568f: BindingEntry = BindingEntry::new(
  super::specs_052::ID_43515859568f,
  super::specs_052::ABI_43515859568f,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 51u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_10a553b57b8b: BindingEntry = BindingEntry::new(
  super::specs_052::ID_10a553b57b8b,
  super::specs_052::ABI_10a553b57b8b,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 52u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9a575b7b9cba: BindingEntry = BindingEntry::new(
  super::specs_052::ID_9a575b7b9cba,
  super::specs_052::ABI_9a575b7b9cba,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 60u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0f4d33940035: BindingEntry = BindingEntry::new(
  super::specs_052::ID_0f4d33940035,
  super::specs_052::ABI_0f4d33940035,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 49u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f8badcf1e6ef: BindingEntry = BindingEntry::new(
  super::specs_053::ID_f8badcf1e6ef,
  super::specs_053::ABI_f8badcf1e6ef,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a44e4d0e6a6d: BindingEntry = BindingEntry::new(
  super::specs_053::ID_a44e4d0e6a6d,
  super::specs_053::ABI_a44e4d0e6a6d,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 67u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8a202a2a8f03: BindingEntry = BindingEntry::new(
  super::specs_053::ID_8a202a2a8f03,
  super::specs_053::ABI_8a202a2a8f03,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 13u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b203684f52f5: BindingEntry = BindingEntry::new(
  super::specs_053::ID_b203684f52f5,
  super::specs_053::ABI_b203684f52f5,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x03, 0x8b, 0xd7, 0x4c, 0x8b, 0x83
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_405de7ea5594: BindingEntry = BindingEntry::new(
  super::specs_053::ID_405de7ea5594,
  super::specs_053::ABI_405de7ea5594,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x45, 0x33, 0xc0, 0x4c, 0x89, 0xbf],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7996753c8069: BindingEntry = BindingEntry::new(
  super::specs_053::ID_7996753c8069,
  super::specs_053::ABI_7996753c8069,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x39, 0xbc, 0x24],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_350cddcad8ab: BindingEntry = BindingEntry::new(
  super::specs_053::ID_350cddcad8ab,
  super::specs_053::ABI_350cddcad8ab,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 31u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3bbe4911140d: BindingEntry = BindingEntry::new(
  super::specs_053::ID_3bbe4911140d,
  super::specs_053::ABI_3bbe4911140d,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xba, 0xe7, 0x14],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a8a6c51f83a3: BindingEntry = BindingEntry::new(
  super::specs_053::ID_a8a6c51f83a3,
  super::specs_053::ABI_a8a6c51f83a3,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xf3, 0x0f, 0x10, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x45, 0x33, 0xc9, 0xf3, 0x0f,
        0x59, 0x0d
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bb5f42df499e: BindingEntry = BindingEntry::new(
  super::specs_053::ID_bb5f42df499e,
  super::specs_053::ABI_bb5f42df499e,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x8d, 0x6b],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_46a45a7593fb: BindingEntry = BindingEntry::new(
  super::specs_053::ID_46a45a7593fb,
  super::specs_053::ABI_46a45a7593fb,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 7u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b3dc08baba4b: BindingEntry = BindingEntry::new(
  super::specs_053::ID_b3dc08baba4b,
  super::specs_053::ABI_b3dc08baba4b,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 14u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0f31d83b85d5: BindingEntry = BindingEntry::new(
  super::specs_053::ID_0f31d83b85d5,
  super::specs_053::ABI_0f31d83b85d5,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 17u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d53b2499b5b3: BindingEntry = BindingEntry::new(
  super::specs_053::ID_d53b2499b5b3,
  super::specs_053::ABI_d53b2499b5b3,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb7, 0x55, 0xf3],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_74d0c79dfd20: BindingEntry = BindingEntry::new(
  super::specs_053::ID_74d0c79dfd20,
  super::specs_053::ABI_74d0c79dfd20,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 56u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_794f50d37902: BindingEntry = BindingEntry::new(
  super::specs_053::ID_794f50d37902,
  super::specs_053::ABI_794f50d37902,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 8u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9013c4d1bd90: BindingEntry = BindingEntry::new(
  super::specs_053::ID_9013c4d1bd90,
  super::specs_053::ABI_9013c4d1bd90,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 9u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7809479aae50: BindingEntry = BindingEntry::new(
  super::specs_053::ID_7809479aae50,
  super::specs_053::ABI_7809479aae50,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 32u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a6ccc6cc5aa3: BindingEntry = BindingEntry::new(
  super::specs_053::ID_a6ccc6cc5aa3,
  super::specs_053::ABI_a6ccc6cc5aa3,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 18u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bb7c8853b3e5: BindingEntry = BindingEntry::new(
  super::specs_053::ID_bb7c8853b3e5,
  super::specs_053::ABI_bb7c8853b3e5,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 23u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e3de768ee37e: BindingEntry = BindingEntry::new(
  super::specs_053::ID_e3de768ee37e,
  super::specs_053::ABI_e3de768ee37e,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 5u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_fbd29e8f31ac: BindingEntry = BindingEntry::new(
  super::specs_053::ID_fbd29e8f31ac,
  super::specs_053::ABI_fbd29e8f31ac,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x03, 0x4c, 0x8b, 0xc5, 0xba],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_930e0365d7fa: BindingEntry = BindingEntry::new(
  super::specs_053::ID_930e0365d7fa,
  super::specs_053::ABI_930e0365d7fa,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x45, 0x33, 0xc9, 0x8d, 0x56, 0x01],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1b5c86c313cb: BindingEntry = BindingEntry::new(
  super::specs_053::ID_1b5c86c313cb,
  super::specs_053::ABI_1b5c86c313cb,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 43u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0edf18c0d283: BindingEntry = BindingEntry::new(
  super::specs_053::ID_0edf18c0d283,
  super::specs_053::ABI_0edf18c0d283,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x44, 0x0f, 0xb6, 0x97
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_044583921f18: BindingEntry = BindingEntry::new(
  super::specs_053::ID_044583921f18,
  super::specs_053::ABI_044583921f18,
  super::layouts_023::Layout_86627f47a491,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x32, 0xc0, 0x88, 0x45, 0x67],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7372997d9667: BindingEntry = BindingEntry::new(
  super::specs_053::ID_7372997d9667,
  super::specs_053::ABI_7372997d9667,
  super::layouts_023::Layout_be6999b83907,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 11u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_67252051c198: BindingEntry = BindingEntry::new(
  super::specs_053::ID_67252051c198,
  super::specs_053::ABI_67252051c198,
  super::layouts_023::Layout_be6999b83907,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x6b, 0x20],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3151eb11ed0b: BindingEntry = BindingEntry::new(
  super::specs_053::ID_3151eb11ed0b,
  super::specs_053::ABI_3151eb11ed0b,
  super::layouts_023::Layout_be6999b83907,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x3b, 0xe8, 0x75, 0x0e],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e963c4cf4bfd: BindingEntry = BindingEntry::new(
  super::specs_053::ID_e963c4cf4bfd,
  super::specs_053::ABI_e963c4cf4bfd,
  super::layouts_023::Layout_be6999b83907,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 7u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9050f3def796: BindingEntry = BindingEntry::new(
  super::specs_053::ID_9050f3def796,
  super::specs_053::ABI_9050f3def796,
  super::layouts_023::Layout_be6999b83907,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 10u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ec0ea78ea97f: BindingEntry = BindingEntry::new(
  super::specs_053::ID_ec0ea78ea97f,
  super::specs_053::ABI_ec0ea78ea97f,
  super::layouts_023::Layout_be6999b83907,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x40, 0xb5, 0x00, 0x48, 0x83, 0xc3],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_aa8ddcd3e477: BindingEntry = BindingEntry::new(
  super::specs_053::ID_aa8ddcd3e477,
  super::specs_053::ABI_aa8ddcd3e477,
  super::layouts_023::Layout_be6999b83907,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x00, 0x48, 0x81, 0xc1, 0x00, 0x00, 0x00, 0x00, 0x41, 0xb9
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c1534cd446a0: BindingEntry = BindingEntry::new(
  super::specs_053::ID_c1534cd446a0,
  super::specs_053::ABI_c1534cd446a0,
  super::layouts_023::Layout_be6999b83907,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xb0, 0x00, 0xeb, 0x00, 0x41, 0xb0],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c48073bc28be: BindingEntry = BindingEntry::new(
  super::specs_053::ID_c48073bc28be,
  super::specs_053::ABI_c48073bc28be,
  super::layouts_023::Layout_be6999b83907,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 8u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_db1d7081a14f: BindingEntry = BindingEntry::new(
  super::specs_053::ID_db1d7081a14f,
  super::specs_053::ABI_db1d7081a14f,
  super::layouts_023::Layout_be6999b83907,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 40u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a633b34b7656: BindingEntry = BindingEntry::new(
  super::specs_053::ID_a633b34b7656,
  super::specs_053::ABI_a633b34b7656,
  super::layouts_023::Layout_be6999b83907,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 39u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1f3b38d5edbc: BindingEntry = BindingEntry::new(
  super::specs_053::ID_1f3b38d5edbc,
  super::specs_053::ABI_1f3b38d5edbc,
  super::layouts_023::Layout_be6999b83907,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x28, 0xce, 0x48, 0x8b, 0xcb, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b,
        0xcb, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x28, 0xce
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff,
        0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_95e9e4f77136: BindingEntry = BindingEntry::new(
  super::specs_053::ID_95e9e4f77136,
  super::specs_053::ABI_95e9e4f77136,
  super::layouts_023::Layout_be6999b83907,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xf6, 0x86, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x28, 0xb4, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6cd6885178c7: BindingEntry = BindingEntry::new(
  super::specs_053::ID_6cd6885178c7,
  super::specs_053::ABI_6cd6885178c7,
  super::layouts_023::Layout_6750a84d5929,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x8d, 0x55, 0x2a],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_679981d5a0f8: BindingEntry = BindingEntry::new(
  super::specs_053::ID_679981d5a0f8,
  super::specs_053::ABI_679981d5a0f8,
  super::layouts_023::Layout_6750a84d5929,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x4c, 0x24, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x8e
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_45c4a2111e56: BindingEntry = BindingEntry::new(
  super::specs_053::ID_45c4a2111e56,
  super::specs_053::ABI_45c4a2111e56,
  super::layouts_023::Layout_6750a84d5929,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xff, 0x89, 0x7c, 0x24],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b6d6fa62e9e0: BindingEntry = BindingEntry::new(
  super::specs_053::ID_b6d6fa62e9e0,
  super::specs_053::ABI_b6d6fa62e9e0,
  super::layouts_023::Layout_6750a84d5929,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x00, 0x83, 0xcb, 0x00, 0xc7, 0x45],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b63eac2bfbc8: BindingEntry = BindingEntry::new(
  super::specs_053::ID_b63eac2bfbc8,
  super::specs_053::ABI_b63eac2bfbc8,
  super::layouts_023::Layout_6750a84d5929,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x83, 0xff, 0xfe],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4b28631fbc9f: BindingEntry = BindingEntry::new(
  super::specs_053::ID_4b28631fbc9f,
  super::specs_053::ABI_4b28631fbc9f,
  super::layouts_023::Layout_6750a84d5929,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x44, 0x8b, 0x02, 0x4c, 0x8b, 0xc9, 0x8b, 0x01],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_18d67cd747ce: BindingEntry = BindingEntry::new(
  super::specs_053::ID_18d67cd747ce,
  super::specs_053::ABI_18d67cd747ce,
  super::layouts_023::Layout_6750a84d5929,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xf8, 0x83, 0xc0, 0x00, 0x83, 0xf8, 0x00, 0x77, 0x00, 0x48, 0x63, 0xc8
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_73499fd918e9: BindingEntry = BindingEntry::new(
  super::specs_053::ID_73499fd918e9,
  super::specs_053::ABI_73499fd918e9,
  super::layouts_023::Layout_6750a84d5929,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x3b, 0xd8, 0x73, 0x17],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2b0dc371014f: BindingEntry = BindingEntry::new(
  super::specs_053::ID_2b0dc371014f,
  super::specs_053::ABI_2b0dc371014f,
  super::layouts_023::Layout_6750a84d5929,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x08, 0x80, 0xe1, 0x0f],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f8fed2a9c94f: BindingEntry = BindingEntry::new(
  super::specs_053::ID_f8fed2a9c94f,
  super::specs_053::ABI_f8fed2a9c94f,
  super::layouts_023::Layout_6750a84d5929,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x4d, 0x39, 0xb7],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0165f36cf3a4: BindingEntry = BindingEntry::new(
  super::specs_053::ID_0165f36cf3a4,
  super::specs_053::ABI_0165f36cf3a4,
  super::layouts_023::Layout_6750a84d5929,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x83, 0x4d],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);
