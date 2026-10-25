#![allow(non_upper_case_globals)]

use crate::native::support::{
  BindingEntry, BindingRoute, DirectRoute, RelativeFollow, Signature, StaticIndirection, StaticRoute, TargetDomain,
  VirtualRoute
};

pub static ENTRY_c17b6685d624: BindingEntry = BindingEntry::new(
  super::specs_012::ID_c17b6685d624,
  super::specs_012::ABI_c17b6685d624,
  super::layouts_005::Layout_7b293212c579,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe9, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb7, 0x50, 0x02, 0x41, 0xb8],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_71c72657776b: BindingEntry = BindingEntry::new(
  super::specs_012::ID_71c72657776b,
  super::specs_012::ABI_71c72657776b,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_531c2bf0d967: BindingEntry = BindingEntry::new(
  super::specs_012::ID_531c2bf0d967,
  super::specs_012::ABI_531c2bf0d967,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 33u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_54b22a67475a: BindingEntry = BindingEntry::new(
  super::specs_012::ID_54b22a67475a,
  super::specs_012::ABI_54b22a67475a,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 46u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a68ec89fe840: BindingEntry = BindingEntry::new(
  super::specs_012::ID_a68ec89fe840,
  super::specs_012::ABI_a68ec89fe840,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 18u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_123491600a89: BindingEntry = BindingEntry::new(
  super::specs_012::ID_123491600a89,
  super::specs_012::ABI_123491600a89,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 76u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6479ccc82459: BindingEntry = BindingEntry::new(
  super::specs_012::ID_6479ccc82459,
  super::specs_012::ABI_6479ccc82459,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 8u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8367282a27e1: BindingEntry = BindingEntry::new(
  super::specs_012::ID_8367282a27e1,
  super::specs_012::ABI_8367282a27e1,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3dacb8e9a228: BindingEntry = BindingEntry::new(
  super::specs_012::ID_3dacb8e9a228,
  super::specs_012::ABI_3dacb8e9a228,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 60u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3a8fe96f2c1c: BindingEntry = BindingEntry::new(
  super::specs_012::ID_3a8fe96f2c1c,
  super::specs_012::ABI_3a8fe96f2c1c,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 85u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_115b60cafeed: BindingEntry = BindingEntry::new(
  super::specs_012::ID_115b60cafeed,
  super::specs_012::ABI_115b60cafeed,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 84u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_979b02ca3db8: BindingEntry = BindingEntry::new(
  super::specs_012::ID_979b02ca3db8,
  super::specs_012::ABI_979b02ca3db8,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 55u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_11bfb70015a6: BindingEntry = BindingEntry::new(
  super::specs_012::ID_11bfb70015a6,
  super::specs_012::ABI_11bfb70015a6,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 70u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a7de7f28c0ee: BindingEntry = BindingEntry::new(
  super::specs_012::ID_a7de7f28c0ee,
  super::specs_012::ABI_a7de7f28c0ee,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 69u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_01961a54a0dc: BindingEntry = BindingEntry::new(
  super::specs_012::ID_01961a54a0dc,
  super::specs_012::ABI_01961a54a0dc,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 28u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_79b02ca6241f: BindingEntry = BindingEntry::new(
  super::specs_012::ID_79b02ca6241f,
  super::specs_012::ABI_79b02ca6241f,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 7u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d2f41c4bc66a: BindingEntry = BindingEntry::new(
  super::specs_012::ID_d2f41c4bc66a,
  super::specs_012::ABI_d2f41c4bc66a,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 6u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a70fd5828c92: BindingEntry = BindingEntry::new(
  super::specs_012::ID_a70fd5828c92,
  super::specs_012::ABI_a70fd5828c92,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 11u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_149c14360e98: BindingEntry = BindingEntry::new(
  super::specs_012::ID_149c14360e98,
  super::specs_012::ABI_149c14360e98,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 12u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_dae70a4c3709: BindingEntry = BindingEntry::new(
  super::specs_012::ID_dae70a4c3709,
  super::specs_012::ABI_dae70a4c3709,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 61u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ad7935ec44bb: BindingEntry = BindingEntry::new(
  super::specs_012::ID_ad7935ec44bb,
  super::specs_012::ABI_ad7935ec44bb,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 40u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_898e5daa299d: BindingEntry = BindingEntry::new(
  super::specs_012::ID_898e5daa299d,
  super::specs_012::ABI_898e5daa299d,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 30u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c35baaeb7973: BindingEntry = BindingEntry::new(
  super::specs_012::ID_c35baaeb7973,
  super::specs_012::ABI_c35baaeb7973,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 24u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1b67fa57ace4: BindingEntry = BindingEntry::new(
  super::specs_012::ID_1b67fa57ace4,
  super::specs_012::ABI_1b67fa57ace4,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 32u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1ec4169a0c61: BindingEntry = BindingEntry::new(
  super::specs_012::ID_1ec4169a0c61,
  super::specs_012::ABI_1ec4169a0c61,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 89u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a9f9b358c65a: BindingEntry = BindingEntry::new(
  super::specs_012::ID_a9f9b358c65a,
  super::specs_012::ABI_a9f9b358c65a,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 25u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b994fb3cd126: BindingEntry = BindingEntry::new(
  super::specs_012::ID_b994fb3cd126,
  super::specs_012::ABI_b994fb3cd126,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 26u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a51eb999ca25: BindingEntry = BindingEntry::new(
  super::specs_012::ID_a51eb999ca25,
  super::specs_012::ABI_a51eb999ca25,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 31u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_90d2d3299e03: BindingEntry = BindingEntry::new(
  super::specs_012::ID_90d2d3299e03,
  super::specs_012::ABI_90d2d3299e03,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 56u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_03fa45df6a90: BindingEntry = BindingEntry::new(
  super::specs_012::ID_03fa45df6a90,
  super::specs_012::ABI_03fa45df6a90,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 9u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3c1daf146da5: BindingEntry = BindingEntry::new(
  super::specs_012::ID_3c1daf146da5,
  super::specs_012::ABI_3c1daf146da5,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 54u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d453b13d8c5c: BindingEntry = BindingEntry::new(
  super::specs_012::ID_d453b13d8c5c,
  super::specs_012::ABI_d453b13d8c5c,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 68u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c266d8cd6026: BindingEntry = BindingEntry::new(
  super::specs_012::ID_c266d8cd6026,
  super::specs_012::ABI_c266d8cd6026,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 10u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d4ea6d7e1993: BindingEntry = BindingEntry::new(
  super::specs_012::ID_d4ea6d7e1993,
  super::specs_012::ABI_d4ea6d7e1993,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 27u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_cef8e8b63034: BindingEntry = BindingEntry::new(
  super::specs_012::ID_cef8e8b63034,
  super::specs_012::ABI_cef8e8b63034,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 63u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_75391a096b14: BindingEntry = BindingEntry::new(
  super::specs_012::ID_75391a096b14,
  super::specs_012::ABI_75391a096b14,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 58u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b051f2235549: BindingEntry = BindingEntry::new(
  super::specs_012::ID_b051f2235549,
  super::specs_012::ABI_b051f2235549,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 57u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_59edc1909fba: BindingEntry = BindingEntry::new(
  super::specs_012::ID_59edc1909fba,
  super::specs_012::ABI_59edc1909fba,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 29u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_991c9860998f: BindingEntry = BindingEntry::new(
  super::specs_012::ID_991c9860998f,
  super::specs_012::ABI_991c9860998f,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 87u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_444616a313fe: BindingEntry = BindingEntry::new(
  super::specs_012::ID_444616a313fe,
  super::specs_012::ABI_444616a313fe,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 86u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c32b6e3dd81a: BindingEntry = BindingEntry::new(
  super::specs_012::ID_c32b6e3dd81a,
  super::specs_012::ABI_c32b6e3dd81a,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 19u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6ba61435c955: BindingEntry = BindingEntry::new(
  super::specs_012::ID_6ba61435c955,
  super::specs_012::ABI_6ba61435c955,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 41u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e201292e82e5: BindingEntry = BindingEntry::new(
  super::specs_012::ID_e201292e82e5,
  super::specs_012::ABI_e201292e82e5,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 44u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2a04b43e47b1: BindingEntry = BindingEntry::new(
  super::specs_012::ID_2a04b43e47b1,
  super::specs_012::ABI_2a04b43e47b1,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 49u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e7fd1a75ef78: BindingEntry = BindingEntry::new(
  super::specs_012::ID_e7fd1a75ef78,
  super::specs_012::ABI_e7fd1a75ef78,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 16u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6c7d20930d37: BindingEntry = BindingEntry::new(
  super::specs_012::ID_6c7d20930d37,
  super::specs_012::ABI_6c7d20930d37,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 67u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3eb2214f2feb: BindingEntry = BindingEntry::new(
  super::specs_012::ID_3eb2214f2feb,
  super::specs_012::ABI_3eb2214f2feb,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 22u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_df00eafdbdde: BindingEntry = BindingEntry::new(
  super::specs_012::ID_df00eafdbdde,
  super::specs_012::ABI_df00eafdbdde,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 82u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_15fbf46cfa14: BindingEntry = BindingEntry::new(
  super::specs_012::ID_15fbf46cfa14,
  super::specs_012::ABI_15fbf46cfa14,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 77u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_cc1f30fa2905: BindingEntry = BindingEntry::new(
  super::specs_012::ID_cc1f30fa2905,
  super::specs_012::ABI_cc1f30fa2905,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 53u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_773a14e65dff: BindingEntry = BindingEntry::new(
  super::specs_013::ID_773a14e65dff,
  super::specs_013::ABI_773a14e65dff,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 36u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5fb4bfb5eedc: BindingEntry = BindingEntry::new(
  super::specs_013::ID_5fb4bfb5eedc,
  super::specs_013::ABI_5fb4bfb5eedc,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 48u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_34b585bb018d: BindingEntry = BindingEntry::new(
  super::specs_013::ID_34b585bb018d,
  super::specs_013::ABI_34b585bb018d,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 66u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_420fd12496e2: BindingEntry = BindingEntry::new(
  super::specs_013::ID_420fd12496e2,
  super::specs_013::ABI_420fd12496e2,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 13u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_800ae1281638: BindingEntry = BindingEntry::new(
  super::specs_013::ID_800ae1281638,
  super::specs_013::ABI_800ae1281638,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 17u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_09cbe859df3b: BindingEntry = BindingEntry::new(
  super::specs_013::ID_09cbe859df3b,
  super::specs_013::ABI_09cbe859df3b,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 65u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bcbd748aa009: BindingEntry = BindingEntry::new(
  super::specs_013::ID_bcbd748aa009,
  super::specs_013::ABI_bcbd748aa009,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 23u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5eb4105a0912: BindingEntry = BindingEntry::new(
  super::specs_013::ID_5eb4105a0912,
  super::specs_013::ABI_5eb4105a0912,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 90u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8aa05672991e: BindingEntry = BindingEntry::new(
  super::specs_013::ID_8aa05672991e,
  super::specs_013::ABI_8aa05672991e,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 38u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1ea8ffc57226: BindingEntry = BindingEntry::new(
  super::specs_013::ID_1ea8ffc57226,
  super::specs_013::ABI_1ea8ffc57226,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 39u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_224a574adf9a: BindingEntry = BindingEntry::new(
  super::specs_013::ID_224a574adf9a,
  super::specs_013::ABI_224a574adf9a,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 42u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_829f4a4596b4: BindingEntry = BindingEntry::new(
  super::specs_013::ID_829f4a4596b4,
  super::specs_013::ABI_829f4a4596b4,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 74u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8f609fab1c69: BindingEntry = BindingEntry::new(
  super::specs_013::ID_8f609fab1c69,
  super::specs_013::ABI_8f609fab1c69,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 91u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f24a897ca787: BindingEntry = BindingEntry::new(
  super::specs_013::ID_f24a897ca787,
  super::specs_013::ABI_f24a897ca787,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 5u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_00d07727179e: BindingEntry = BindingEntry::new(
  super::specs_013::ID_00d07727179e,
  super::specs_013::ABI_00d07727179e,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 83u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ef3bedff45ab: BindingEntry = BindingEntry::new(
  super::specs_013::ID_ef3bedff45ab,
  super::specs_013::ABI_ef3bedff45ab,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 52u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c505209598e3: BindingEntry = BindingEntry::new(
  super::specs_013::ID_c505209598e3,
  super::specs_013::ABI_c505209598e3,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 78u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_31b5941fa1e8: BindingEntry = BindingEntry::new(
  super::specs_013::ID_31b5941fa1e8,
  super::specs_013::ABI_31b5941fa1e8,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 62u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_71726671d850: BindingEntry = BindingEntry::new(
  super::specs_013::ID_71726671d850,
  super::specs_013::ABI_71726671d850,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 35u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_927014e847e6: BindingEntry = BindingEntry::new(
  super::specs_013::ID_927014e847e6,
  super::specs_013::ABI_927014e847e6,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 20u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7bb0af2915a8: BindingEntry = BindingEntry::new(
  super::specs_013::ID_7bb0af2915a8,
  super::specs_013::ABI_7bb0af2915a8,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 21u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0efe29143405: BindingEntry = BindingEntry::new(
  super::specs_013::ID_0efe29143405,
  super::specs_013::ABI_0efe29143405,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 14u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_967cfaf4f411: BindingEntry = BindingEntry::new(
  super::specs_013::ID_967cfaf4f411,
  super::specs_013::ABI_967cfaf4f411,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 37u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_cbed4280e177: BindingEntry = BindingEntry::new(
  super::specs_013::ID_cbed4280e177,
  super::specs_013::ABI_cbed4280e177,
  super::layouts_005::Layout_1cdc96976405,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 64u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c87fb6a79247: BindingEntry = BindingEntry::new(
  super::specs_013::ID_c87fb6a79247,
  super::specs_013::ABI_c87fb6a79247,
  super::layouts_005::Layout_71a2d2741df5,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xff, 0x0f, 0xb6, 0x48],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e5894238ef1b: BindingEntry = BindingEntry::new(
  super::specs_013::ID_e5894238ef1b,
  super::specs_013::ABI_e5894238ef1b,
  super::layouts_005::Layout_71a2d2741df5,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x0f, 0xb6, 0xfa, 0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x80, 0x78, 0x59,
        0x02
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[6u16] }),
    indirection: StaticIndirection::Address,
    length: 176u64
  })
);

pub static ENTRY_853d4e6912c9: BindingEntry = BindingEntry::new(
  super::specs_013::ID_853d4e6912c9,
  super::specs_013::ABI_853d4e6912c9,
  super::layouts_005::Layout_757db32dfa28,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x83, 0xec, 0x00, 0x48, 0x8b, 0xd9, 0x0f, 0xb6, 0x49, 0x00, 0x8d, 0x41
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9de534f9200f: BindingEntry = BindingEntry::new(
  super::specs_013::ID_9de534f9200f,
  super::specs_013::ABI_9de534f9200f,
  super::layouts_005::Layout_757db32dfa28,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x4c, 0x8b, 0xdc, 0x53, 0x41, 0x56, 0x41, 0x57, 0x48, 0x81, 0xec, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x05,
        0x00, 0x00, 0x00, 0x00, 0x48, 0x33, 0xc4, 0x48, 0x89, 0x84, 0x24, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0xf1
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff,
        0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3a25a010cd34: BindingEntry = BindingEntry::new(
  super::specs_013::ID_3a25a010cd34,
  super::specs_013::ABI_3a25a010cd34,
  super::layouts_005::Layout_757db32dfa28,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xb0, 0x00, 0x45, 0x88, 0xa7, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00,
        0x00, 0x45, 0x0f, 0xb6, 0x87
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00,
        0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d594857e68fc: BindingEntry = BindingEntry::new(
  super::specs_013::ID_d594857e68fc,
  super::specs_013::ABI_d594857e68fc,
  super::layouts_005::Layout_757db32dfa28,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x4c, 0x8b, 0xdc, 0x55, 0x41, 0x54, 0x41, 0x56, 0x49, 0x8d, 0x6b, 0x00, 0x48, 0x81, 0xec, 0x00, 0x00, 0x00,
        0x00, 0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x48, 0x33, 0xc4, 0x48, 0x89, 0x45, 0x00, 0x80, 0x79, 0x00,
        0x00
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00,
        0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0x00,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2099cef86f5f: BindingEntry = BindingEntry::new(
  super::specs_013::ID_2099cef86f5f,
  super::specs_013::ABI_2099cef86f5f,
  super::layouts_005::Layout_757db32dfa28,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xc6, 0x01, 0x00, 0x44, 0x8b, 0xca],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_32412eb281ec: BindingEntry = BindingEntry::new(
  super::specs_013::ID_32412eb281ec,
  super::specs_013::ABI_32412eb281ec,
  super::layouts_005::Layout_757db32dfa28,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x41, 0x0f, 0xb6, 0xc0, 0x89, 0x51, 0x28],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ff79f8a4c4c1: BindingEntry = BindingEntry::new(
  super::specs_013::ID_ff79f8a4c4c1,
  super::specs_013::ABI_ff79f8a4c4c1,
  super::layouts_005::Layout_757db32dfa28,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0x13, 0x44, 0x0f, 0xb6, 0xc7],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9b9f0c919f3b: BindingEntry = BindingEntry::new(
  super::specs_013::ID_9b9f0c919f3b,
  super::specs_013::ABI_9b9f0c919f3b,
  super::layouts_005::Layout_8bc8466df925,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x83, 0xf8, 0x02, 0x75, 0x16
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 184u64
  })
);

pub static ENTRY_d399b1d59242: BindingEntry = BindingEntry::new(
  super::specs_013::ID_d399b1d59242,
  super::specs_013::ABI_d399b1d59242,
  super::layouts_005::Layout_670bb862166a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x83, 0xec, 0x38, 0x33, 0xd2, 0xc7, 0x44, 0x24, 0x00, 0x00, 0x00, 0x00, 0x00, 0x45, 0x33, 0xc9
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2a1f1083b92c: BindingEntry = BindingEntry::new(
  super::specs_013::ID_2a1f1083b92c,
  super::specs_013::ABI_2a1f1083b92c,
  super::layouts_005::Layout_670bb862166a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x55, 0x41, 0x56, 0x48, 0x81, 0xec, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x05, 0x00, 0x00, 0x00,
        0x00, 0x48, 0x33, 0xc4, 0x48, 0x89, 0x84, 0x24, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x0d, 0x00, 0x00, 0x00,
        0x00
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00,
        0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00,
        0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c8b4d8028937: BindingEntry = BindingEntry::new(
  super::specs_013::ID_c8b4d8028937,
  super::specs_013::ABI_c8b4d8028937,
  super::layouts_005::Layout_670bb862166a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x40, 0x55, 0x57, 0x48, 0x83, 0xec, 0x00, 0x48, 0x8b, 0x0d],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_871568ae1990: BindingEntry = BindingEntry::new(
  super::specs_013::ID_871568ae1990,
  super::specs_013::ABI_871568ae1990,
  super::layouts_005::Layout_c609823dcf5f,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x45, 0x33, 0xc0, 0xc6, 0x41, 0x08, 0x00],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0a78edcade2a: BindingEntry = BindingEntry::new(
  super::specs_013::ID_0a78edcade2a,
  super::specs_013::ABI_0a78edcade2a,
  super::layouts_005::Layout_c609823dcf5f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_33e5316587de: BindingEntry = BindingEntry::new(
  super::specs_013::ID_33e5316587de,
  super::specs_013::ABI_33e5316587de,
  super::layouts_005::Layout_c609823dcf5f,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x89, 0xbb, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xcd
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e1a1f8302696: BindingEntry = BindingEntry::new(
  super::specs_013::ID_e1a1f8302696,
  super::specs_013::ABI_e1a1f8302696,
  super::layouts_005::Layout_c609823dcf5f,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe9, 0x00, 0x00, 0x00, 0x00, 0x44, 0x0f, 0xb6, 0x43, 0x00, 0x48, 0x8d, 0x51
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_99f67476dbce: BindingEntry = BindingEntry::new(
  super::specs_013::ID_99f67476dbce,
  super::specs_013::ABI_99f67476dbce,
  super::layouts_005::Layout_c609823dcf5f,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x00, 0x48, 0x8d, 0x4e, 0x00, 0x48, 0x8b, 0x5c, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_84f77175ee27: BindingEntry = BindingEntry::new(
  super::specs_013::ID_84f77175ee27,
  super::specs_013::ABI_84f77175ee27,
  super::layouts_005::Layout_1e90245c68f6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x0e, 0x3b, 0xc8],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_044eb1d0f681: BindingEntry = BindingEntry::new(
  super::specs_013::ID_044eb1d0f681,
  super::specs_013::ABI_044eb1d0f681,
  super::layouts_005::Layout_1e90245c68f6,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x0f, 0x94, 0xc3
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 120u64
  })
);

pub static ENTRY_579491ac681d: BindingEntry = BindingEntry::new(
  super::specs_013::ID_579491ac681d,
  super::specs_013::ABI_579491ac681d,
  super::layouts_005::Layout_1e90245c68f6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x83, 0xec, 0x28, 0x84, 0xd2, 0x74, 0x33],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e6644003fec5: BindingEntry = BindingEntry::new(
  super::specs_013::ID_e6644003fec5,
  super::specs_013::ABI_e6644003fec5,
  super::layouts_005::Layout_1e90245c68f6,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x8b, 0x02, 0x4c, 0x8b, 0xc9, 0x89, 0x41],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c9fff6f665a2: BindingEntry = BindingEntry::new(
  super::specs_013::ID_c9fff6f665a2,
  super::specs_013::ABI_c9fff6f665a2,
  super::layouts_005::Layout_91b2c3f51677,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x66, 0x89, 0x83],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 18280u64
  })
);

pub static ENTRY_ea007788861a: BindingEntry = BindingEntry::new(
  super::specs_013::ID_ea007788861a,
  super::specs_013::ABI_ea007788861a,
  super::layouts_005::Layout_91b2c3f51677,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x35, 0x41, 0x8b, 0xce],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_41195842b489: BindingEntry = BindingEntry::new(
  super::specs_013::ID_41195842b489,
  super::specs_013::ABI_41195842b489,
  super::layouts_005::Layout_5784733f5519,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xf8, 0x85, 0xc0, 0x75, 0x00, 0x45, 0x33, 0xc0
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5271154f3bc3: BindingEntry = BindingEntry::new(
  super::specs_013::ID_5271154f3bc3,
  super::specs_013::ABI_5271154f3bc3,
  super::layouts_005::Layout_5784733f5519,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x44, 0x8b, 0xc7, 0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd3
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[6u16] }),
    indirection: StaticIndirection::Address,
    length: 16u64
  })
);
