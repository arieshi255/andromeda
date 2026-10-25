#![allow(non_upper_case_globals)]

use crate::native::support::{
  BindingEntry, BindingRoute, DirectRoute, RelativeFollow, Signature, StaticIndirection, StaticRoute, TargetDomain,
  VirtualRoute
};

pub static ENTRY_c3bee097f118: BindingEntry = BindingEntry::new(
  super::specs_026::ID_c3bee097f118,
  super::specs_026::ABI_c3bee097f118,
  super::layouts_011::Layout_610240564e26,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x15, 0xc6, 0x05],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_557bd8174cdb: BindingEntry = BindingEntry::new(
  super::specs_026::ID_557bd8174cdb,
  super::specs_026::ABI_557bd8174cdb,
  super::layouts_011::Layout_368df619515e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x57, 0x48, 0x81, 0xec, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x05, 0x00, 0x00,
        0x00, 0x00, 0x48, 0x33, 0xc4, 0x48, 0x89, 0x84, 0x24, 0x00, 0x00, 0x00, 0x00, 0x44, 0x0f, 0xb7, 0x89
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00,
        0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5f8ffdb50dcb: BindingEntry = BindingEntry::new(
  super::specs_026::ID_5f8ffdb50dcb,
  super::specs_026::ABI_5f8ffdb50dcb,
  super::layouts_011::Layout_368df619515e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x4a, 0x0f, 0xb7, 0x46, 0x02
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_879792757a83: BindingEntry = BindingEntry::new(
  super::specs_026::ID_879792757a83,
  super::specs_026::ABI_879792757a83,
  super::layouts_011::Layout_368df619515e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x89, 0x04, 0x3e],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_48df02a5ca6c: BindingEntry = BindingEntry::new(
  super::specs_026::ID_48df02a5ca6c,
  super::specs_026::ABI_48df02a5ca6c,
  super::layouts_011::Layout_368df619515e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xfb, 0xeb, 0x07],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d4fa9b9192f0: BindingEntry = BindingEntry::new(
  super::specs_026::ID_d4fa9b9192f0,
  super::specs_026::ABI_d4fa9b9192f0,
  super::layouts_011::Layout_69505cdc277a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x12, 0xb0, 0xf6],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_726e1691fcba: BindingEntry = BindingEntry::new(
  super::specs_026::ID_726e1691fcba,
  super::specs_026::ABI_726e1691fcba,
  super::layouts_011::Layout_6abe876385ed,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 25u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_091e36c86edd: BindingEntry = BindingEntry::new(
  super::specs_026::ID_091e36c86edd,
  super::specs_026::ABI_091e36c86edd,
  super::layouts_011::Layout_6abe876385ed,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0xc7, 0x03, 0x00, 0x00, 0x00, 0x00, 0xc6, 0x83
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_36ddfb6c1311: BindingEntry = BindingEntry::new(
  super::specs_026::ID_36ddfb6c1311,
  super::specs_026::ABI_36ddfb6c1311,
  super::layouts_011::Layout_6abe876385ed,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x80, 0x3f, 0x0b, 0x75, 0x28],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b21f9ab4b286: BindingEntry = BindingEntry::new(
  super::specs_026::ID_b21f9ab4b286,
  super::specs_026::ABI_b21f9ab4b286,
  super::layouts_011::Layout_6abe876385ed,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 19u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2cc1b2bb26da: BindingEntry = BindingEntry::new(
  super::specs_026::ID_2cc1b2bb26da,
  super::specs_026::ABI_2cc1b2bb26da,
  super::layouts_011::Layout_6abe876385ed,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 23u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a0a1d1752781: BindingEntry = BindingEntry::new(
  super::specs_026::ID_a0a1d1752781,
  super::specs_026::ABI_a0a1d1752781,
  super::layouts_011::Layout_6abe876385ed,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 15u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f9f287aa9548: BindingEntry = BindingEntry::new(
  super::specs_026::ID_f9f287aa9548,
  super::specs_026::ABI_f9f287aa9548,
  super::layouts_011::Layout_6abe876385ed,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 17u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c1abad251bce: BindingEntry = BindingEntry::new(
  super::specs_026::ID_c1abad251bce,
  super::specs_026::ABI_c1abad251bce,
  super::layouts_011::Layout_6abe876385ed,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 6u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_65ba7cb50741: BindingEntry = BindingEntry::new(
  super::specs_026::ID_65ba7cb50741,
  super::specs_026::ABI_65ba7cb50741,
  super::layouts_011::Layout_6abe876385ed,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0x43, 0x1b],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bf7ef1037698: BindingEntry = BindingEntry::new(
  super::specs_026::ID_bf7ef1037698,
  super::specs_026::ABI_bf7ef1037698,
  super::layouts_011::Layout_6abe876385ed,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 33u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_dc16f46df2c1: BindingEntry = BindingEntry::new(
  super::specs_026::ID_dc16f46df2c1,
  super::specs_026::ABI_dc16f46df2c1,
  super::layouts_011::Layout_6abe876385ed,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 40u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_090510351431: BindingEntry = BindingEntry::new(
  super::specs_026::ID_090510351431,
  super::specs_026::ABI_090510351431,
  super::layouts_011::Layout_6abe876385ed,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 31u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_8c4911c38d42: BindingEntry = BindingEntry::new(
  super::specs_026::ID_8c4911c38d42,
  super::specs_026::ABI_8c4911c38d42,
  super::layouts_011::Layout_6abe876385ed,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 32u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_624670d70bd8: BindingEntry = BindingEntry::new(
  super::specs_026::ID_624670d70bd8,
  super::specs_026::ABI_624670d70bd8,
  super::layouts_011::Layout_6abe876385ed,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 34u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_86550005a3c3: BindingEntry = BindingEntry::new(
  super::specs_026::ID_86550005a3c3,
  super::specs_026::ABI_86550005a3c3,
  super::layouts_011::Layout_c7c41da4b1bd,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xf3, 0x0f, 0x59, 0xc0, 0xf3, 0x0f, 0x11, 0x87
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4b78f263fcff: BindingEntry = BindingEntry::new(
  super::specs_026::ID_4b78f263fcff,
  super::specs_026::ABI_4b78f263fcff,
  super::layouts_011::Layout_c7c41da4b1bd,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x83, 0xec, 0x28, 0x48, 0x8b, 0x01, 0xff, 0x90, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x00
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_817adc0ab311: BindingEntry = BindingEntry::new(
  super::specs_026::ID_817adc0ab311,
  super::specs_026::ABI_817adc0ab311,
  super::layouts_011::Layout_c7c41da4b1bd,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0xf8, 0x44, 0x8b, 0xd5],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d737f67035ae: BindingEntry = BindingEntry::new(
  super::specs_026::ID_d737f67035ae,
  super::specs_026::ABI_d737f67035ae,
  super::layouts_011::Layout_c7c41da4b1bd,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xd0, 0x81, 0xff],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ed8285619db2: BindingEntry = BindingEntry::new(
  super::specs_026::ID_ed8285619db2,
  super::specs_026::ABI_ed8285619db2,
  super::layouts_011::Layout_c7c41da4b1bd,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x89, 0x85, 0x00, 0x00, 0x00, 0x00, 0x44, 0x8b, 0xe0
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d5db8166ecfd: BindingEntry = BindingEntry::new(
  super::specs_026::ID_d5db8166ecfd,
  super::specs_026::ABI_d5db8166ecfd,
  super::layouts_011::Layout_c7c41da4b1bd,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xcb, 0xf3, 0x0f, 0x11, 0x87],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_c2605c2a5b66: BindingEntry = BindingEntry::new(
  super::specs_026::ID_c2605c2a5b66,
  super::specs_026::ABI_c2605c2a5b66,
  super::layouts_011::Layout_11ec381c574a,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9b01a17ceb83: BindingEntry = BindingEntry::new(
  super::specs_026::ID_9b01a17ceb83,
  super::specs_026::ABI_9b01a17ceb83,
  super::layouts_011::Layout_11ec381c574a,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 3u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e57b19d2b212: BindingEntry = BindingEntry::new(
  super::specs_026::ID_e57b19d2b212,
  super::specs_026::ABI_e57b19d2b212,
  super::layouts_011::Layout_581b6dcbaec1,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd8, 0x48, 0x85, 0xc0, 0x0f, 0x85, 0x00, 0x00, 0x00, 0x00, 0x48,
        0x8b, 0x84, 0x24
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_98b96b02d10e: BindingEntry = BindingEntry::new(
  super::specs_026::ID_98b96b02d10e,
  super::specs_026::ABI_98b96b02d10e,
  super::layouts_011::Layout_8bc41391953f,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x89, 0x05, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x08],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 5928u64
  })
);

pub static ENTRY_d90945417efe: BindingEntry = BindingEntry::new(
  super::specs_026::ID_d90945417efe,
  super::specs_026::ABI_d90945417efe,
  super::layouts_011::Layout_e11d159edbb0,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd0, 0x48, 0x8d, 0x4b, 0x30, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48,
        0x8b, 0x4d, 0x68
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2ec71e0495ef: BindingEntry = BindingEntry::new(
  super::specs_026::ID_2ec71e0495ef,
  super::specs_026::ABI_2ec71e0495ef,
  super::layouts_011::Layout_e11d159edbb0,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd7, 0x48, 0x8b, 0xd8],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ba8020544381: BindingEntry = BindingEntry::new(
  super::specs_026::ID_ba8020544381,
  super::specs_026::ABI_ba8020544381,
  super::layouts_011::Layout_e11d159edbb0,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x4c, 0x8b, 0x43, 0x48, 0x48, 0x8b, 0x0d, 0x00, 0x00, 0x00, 0x00],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[7u16] }),
    indirection: StaticIndirection::Pointer,
    length: 184u64
  })
);

pub static ENTRY_6f5cef5d5e5b: BindingEntry = BindingEntry::new(
  super::specs_026::ID_6f5cef5d5e5b,
  super::specs_026::ABI_6f5cef5d5e5b,
  super::layouts_011::Layout_e11d159edbb0,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x83, 0xec, 0x38, 0x48, 0x8b, 0x02, 0xc7, 0x44, 0x24],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1991fecf5a57: BindingEntry = BindingEntry::new(
  super::specs_026::ID_1991fecf5a57,
  super::specs_026::ABI_1991fecf5a57,
  super::layouts_011::Layout_a4632c144b94,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4a828d0e4ba9: BindingEntry = BindingEntry::new(
  super::specs_026::ID_4a828d0e4ba9,
  super::specs_026::ABI_4a828d0e4ba9,
  super::layouts_011::Layout_9be03633e06d,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 29u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_dedd406cb2f0: BindingEntry = BindingEntry::new(
  super::specs_026::ID_dedd406cb2f0,
  super::specs_026::ABI_dedd406cb2f0,
  super::layouts_011::Layout_9be03633e06d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x83, 0x7f, 0x78, 0x05],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_734118410874: BindingEntry = BindingEntry::new(
  super::specs_026::ID_734118410874,
  super::specs_026::ABI_734118410874,
  super::layouts_011::Layout_9be03633e06d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0xca, 0x48, 0x8b, 0x8c, 0x24, 0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f76c7c306059: BindingEntry = BindingEntry::new(
  super::specs_026::ID_f76c7c306059,
  super::specs_026::ABI_f76c7c306059,
  super::layouts_011::Layout_7065ded72d14,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 8u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_dda2c045323d: BindingEntry = BindingEntry::new(
  super::specs_026::ID_dda2c045323d,
  super::specs_026::ABI_dda2c045323d,
  super::layouts_011::Layout_191126b439bc,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 47u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2978af6b2ef3: BindingEntry = BindingEntry::new(
  super::specs_026::ID_2978af6b2ef3,
  super::specs_026::ABI_2978af6b2ef3,
  super::layouts_011::Layout_191126b439bc,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 49u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d3d28aeaa6b6: BindingEntry = BindingEntry::new(
  super::specs_026::ID_d3d28aeaa6b6,
  super::specs_026::ABI_d3d28aeaa6b6,
  super::layouts_011::Layout_191126b439bc,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 51u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_dffd6f696c10: BindingEntry = BindingEntry::new(
  super::specs_026::ID_dffd6f696c10,
  super::specs_026::ABI_dffd6f696c10,
  super::layouts_011::Layout_191126b439bc,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 7u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d76d760a6a25: BindingEntry = BindingEntry::new(
  super::specs_026::ID_d76d760a6a25,
  super::specs_026::ABI_d76d760a6a25,
  super::layouts_011::Layout_191126b439bc,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 9u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_0c4af3039ad3: BindingEntry = BindingEntry::new(
  super::specs_026::ID_0c4af3039ad3,
  super::specs_026::ABI_0c4af3039ad3,
  super::layouts_011::Layout_191126b439bc,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 31u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6025031643c9: BindingEntry = BindingEntry::new(
  super::specs_026::ID_6025031643c9,
  super::specs_026::ABI_6025031643c9,
  super::layouts_011::Layout_191126b439bc,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 16u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_80f5ce202c55: BindingEntry = BindingEntry::new(
  super::specs_026::ID_80f5ce202c55,
  super::specs_026::ABI_80f5ce202c55,
  super::layouts_011::Layout_99840e667418,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x6c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83,
        0xec, 0x00, 0x48, 0x8b, 0xd9, 0x48, 0x63, 0xea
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

pub static ENTRY_7c7900729d82: BindingEntry = BindingEntry::new(
  super::specs_026::ID_7c7900729d82,
  super::specs_026::ABI_7c7900729d82,
  super::layouts_011::Layout_99840e667418,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xed, 0x84, 0xc0, 0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x48, 0x89, 0x9c,
        0x24, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x44, 0x24, 0x00, 0xbb
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff,
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4fb94b3c1454: BindingEntry = BindingEntry::new(
  super::specs_026::ID_4fb94b3c1454,
  super::specs_026::ABI_4fb94b3c1454,
  super::layouts_011::Layout_94f694515e4e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 47u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_de7b0fbbe8ef: BindingEntry = BindingEntry::new(
  super::specs_026::ID_de7b0fbbe8ef,
  super::specs_026::ABI_de7b0fbbe8ef,
  super::layouts_011::Layout_94f694515e4e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 48u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_affb00c4f00d: BindingEntry = BindingEntry::new(
  super::specs_027::ID_affb00c4f00d,
  super::specs_027::ABI_affb00c4f00d,
  super::layouts_011::Layout_94f694515e4e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 49u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9cabd4f5f356: BindingEntry = BindingEntry::new(
  super::specs_027::ID_9cabd4f5f356,
  super::specs_027::ABI_9cabd4f5f356,
  super::layouts_011::Layout_94f694515e4e,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 50u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_35e6e8cff0cb: BindingEntry = BindingEntry::new(
  super::specs_027::ID_35e6e8cff0cb,
  super::specs_027::ABI_35e6e8cff0cb,
  super::layouts_011::Layout_23d51ead2f4e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x6b, 0x10],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_67b3d7a2ee67: BindingEntry = BindingEntry::new(
  super::specs_027::ID_67b3d7a2ee67,
  super::specs_027::ABI_67b3d7a2ee67,
  super::layouts_012::Layout_1192b567197c,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xe8, 0x48, 0x63, 0x8f],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_f90e635c9eb8: BindingEntry = BindingEntry::new(
  super::specs_027::ID_f90e635c9eb8,
  super::specs_027::ABI_f90e635c9eb8,
  super::layouts_012::Layout_e030e234320e,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x28, 0xce, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x83, 0x7e,
        0x00, 0x00
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff,
        0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 88u64
  })
);

pub static ENTRY_d40a22d08eab: BindingEntry = BindingEntry::new(
  super::specs_027::ID_d40a22d08eab,
  super::specs_027::ABI_d40a22d08eab,
  super::layouts_012::Layout_9677e68409fa,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd8, 0x48, 0x8b, 0x03, 0x48, 0x8b, 0xcb
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2ee570db3d84: BindingEntry = BindingEntry::new(
  super::specs_027::ID_2ee570db3d84,
  super::specs_027::ABI_2ee570db3d84,
  super::layouts_012::Layout_9677e68409fa,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x8b, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xc9, 0x74, 0x0e, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x84,
        0xc0, 0x40, 0x0f, 0xb6, 0xff, 0x0f, 0x44, 0xfe, 0x48, 0x8b, 0x8b, 0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 224u64
  })
);

pub static ENTRY_743bb7732e78: BindingEntry = BindingEntry::new(
  super::specs_027::ID_743bb7732e78,
  super::specs_027::ABI_743bb7732e78,
  super::layouts_012::Layout_9677e68409fa,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x85, 0xff, 0x75, 0x00, 0x84, 0xc0],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_383a5de8585f: BindingEntry = BindingEntry::new(
  super::specs_027::ID_383a5de8585f,
  super::specs_027::ABI_383a5de8585f,
  super::layouts_012::Layout_56df075a611d,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x89, 0x1d, 0x00, 0x00, 0x00, 0x00, 0xba, 0x02],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 64u64
  })
);

pub static ENTRY_46839fa3d7f3: BindingEntry = BindingEntry::new(
  super::specs_027::ID_46839fa3d7f3,
  super::specs_027::ABI_46839fa3d7f3,
  super::layouts_012::Layout_c1ea784d6eb7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x85, 0xed, 0x79],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_40bdb3575ae2: BindingEntry = BindingEntry::new(
  super::specs_027::ID_40bdb3575ae2,
  super::specs_027::ABI_40bdb3575ae2,
  super::layouts_012::Layout_c1ea784d6eb7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x40, 0x80, 0xff, 0x03, 0x73, 0x18],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2c5432945dee: BindingEntry = BindingEntry::new(
  super::specs_027::ID_2c5432945dee,
  super::specs_027::ABI_2c5432945dee,
  super::layouts_012::Layout_c1ea784d6eb7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0xb6, 0x87, 0x00, 0x00, 0x00, 0x00, 0x48, 0x83, 0xee, 0x80
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_bb89511d775c: BindingEntry = BindingEntry::new(
  super::specs_027::ID_bb89511d775c,
  super::specs_027::ABI_bb89511d775c,
  super::layouts_012::Layout_c1ea784d6eb7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xf8, 0x48, 0x3b, 0xc3],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_468365974658: BindingEntry = BindingEntry::new(
  super::specs_027::ID_468365974658,
  super::specs_027::ABI_468365974658,
  super::layouts_012::Layout_c1ea784d6eb7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0x8b, 0xcf, 0xeb, 0x15],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_173e5e4ab584: BindingEntry = BindingEntry::new(
  super::specs_027::ID_173e5e4ab584,
  super::specs_027::ABI_173e5e4ab584,
  super::layouts_012::Layout_c1ea784d6eb7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x0f, 0x5a, 0xd6],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4996d130d351: BindingEntry = BindingEntry::new(
  super::specs_027::ID_4996d130d351,
  super::specs_027::ABI_4996d130d351,
  super::layouts_012::Layout_c1ea784d6eb7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xc7, 0x44, 0xf5],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_26fbae4abaf1: BindingEntry = BindingEntry::new(
  super::specs_027::ID_26fbae4abaf1,
  super::specs_027::ABI_26fbae4abaf1,
  super::layouts_012::Layout_c1ea784d6eb7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x41, 0x8b, 0xf6],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_22c9ad3318eb: BindingEntry = BindingEntry::new(
  super::specs_027::ID_22c9ad3318eb,
  super::specs_027::ABI_22c9ad3318eb,
  super::layouts_012::Layout_c1ea784d6eb7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x55, 0x56, 0x57, 0x41, 0x54, 0x41, 0x55, 0x41, 0x56, 0x41, 0x57, 0x48, 0x8d,
        0x6c, 0x24, 0x00, 0x48, 0x81, 0xec, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x48,
        0x33, 0xc4, 0x48, 0x89, 0x45, 0x17, 0x45, 0x33, 0xed, 0x41, 0xba
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_b395dcdde028: BindingEntry = BindingEntry::new(
  super::specs_027::ID_b395dcdde028,
  super::specs_027::ABI_b395dcdde028,
  super::layouts_012::Layout_c1ea784d6eb7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x48, 0x89, 0x6c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x41, 0x54,
        0x41, 0x55, 0x41, 0x56, 0x41, 0x57, 0x48, 0x83, 0xec, 0x20, 0x48, 0x8b, 0xf9, 0x45, 0x0f, 0xb6, 0xe9
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_e3838bd1dbb0: BindingEntry = BindingEntry::new(
  super::specs_027::ID_e3838bd1dbb0,
  super::specs_027::ABI_e3838bd1dbb0,
  super::layouts_012::Layout_c1ea784d6eb7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x48, 0x8b, 0x01, 0x0f, 0xb6, 0x04],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_a08231c5322d: BindingEntry = BindingEntry::new(
  super::specs_027::ID_a08231c5322d,
  super::specs_027::ABI_a08231c5322d,
  super::layouts_012::Layout_c1ea784d6eb7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x4c, 0x8b, 0x74, 0x24, 0x00, 0x48, 0x8b, 0x74, 0x24, 0x00, 0x48, 0x89, 0x5c,
        0x24, 0x00, 0x48, 0x89, 0x5d, 0x80, 0x49, 0x8b, 0xde, 0x48, 0xc7, 0x45, 0x00, 0x00, 0x00, 0x00, 0x00, 0x4c,
        0x3b, 0xf6, 0x0f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x03, 0x80, 0x38, 0x00, 0x74, 0x1f, 0x41, 0x8b,
        0xc4
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff,
        0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_94ab88040f03: BindingEntry = BindingEntry::new(
  super::specs_027::ID_94ab88040f03,
  super::specs_027::ABI_94ab88040f03,
  super::layouts_012::Layout_c1ea784d6eb7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xb9, 0x00, 0x00, 0x00, 0x00, 0x45, 0x84, 0xed
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6a0997adf087: BindingEntry = BindingEntry::new(
  super::specs_027::ID_6a0997adf087,
  super::specs_027::ABI_6a0997adf087,
  super::layouts_012::Layout_c1ea784d6eb7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x4d, 0x00, 0xe8, 0x00, 0x00, 0x00, 0x00, 0x41, 0xb4
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_1c5e8d705710: BindingEntry = BindingEntry::new(
  super::specs_027::ID_1c5e8d705710,
  super::specs_027::ABI_1c5e8d705710,
  super::layouts_012::Layout_c1ea784d6eb7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x83, 0xec, 0x00, 0xb8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xda, 0x4c, 0x3b, 0xc8
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9c6b1f37b129: BindingEntry = BindingEntry::new(
  super::specs_027::ID_9c6b1f37b129,
  super::specs_027::ABI_9c6b1f37b129,
  super::layouts_012::Layout_c1ea784d6eb7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x5c, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x50, 0x48, 0x8b, 0x05, 0x00, 0x00, 0x00, 0x00, 0x48,
        0x33, 0xc4, 0x48, 0x89, 0x44, 0x24, 0x00, 0x33, 0xc0, 0x48, 0xc7, 0x44, 0x24
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7f37c0df76ed: BindingEntry = BindingEntry::new(
  super::specs_027::ID_7f37c0df76ed,
  super::specs_027::ABI_7f37c0df76ed,
  super::layouts_012::Layout_c1ea784d6eb7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0x45, 0x33, 0xc0, 0x4c, 0x8b, 0xc9, 0x4c, 0x39, 0x41],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_2cf231a1569f: BindingEntry = BindingEntry::new(
  super::specs_027::ID_2cf231a1569f,
  super::specs_027::ABI_2cf231a1569f,
  super::layouts_012::Layout_c1ea784d6eb7,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xc8, 0xeb, 0xa3],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3eab5da7f7dc: BindingEntry = BindingEntry::new(
  super::specs_027::ID_3eab5da7f7dc,
  super::specs_027::ABI_3eab5da7f7dc,
  super::layouts_012::Layout_e32528e9ec03,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 0u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5a0f981ba6a4: BindingEntry = BindingEntry::new(
  super::specs_027::ID_5a0f981ba6a4,
  super::specs_027::ABI_5a0f981ba6a4,
  super::layouts_012::Layout_e32528e9ec03,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 1u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_7d03b82980d6: BindingEntry = BindingEntry::new(
  super::specs_027::ID_7d03b82980d6,
  super::specs_027::ABI_7d03b82980d6,
  super::layouts_012::Layout_e32528e9ec03,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 5u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_6ca76d7b1b69: BindingEntry = BindingEntry::new(
  super::specs_027::ID_6ca76d7b1b69,
  super::specs_027::ABI_6ca76d7b1b69,
  super::layouts_012::Layout_c50d5bd11827,
  BindingRoute::Static(StaticRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0xb3, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00, 0x00,
        0x00, 0x48, 0x8b, 0x8b
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00,
        0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[10u16] }),
    indirection: StaticIndirection::Pointer,
    length: 4168u64
  })
);

pub static ENTRY_caf703468ce3: BindingEntry = BindingEntry::new(
  super::specs_027::ID_caf703468ce3,
  super::specs_027::ABI_caf703468ce3,
  super::layouts_012::Layout_2bb7b02177ed,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x33, 0xd2, 0x49, 0x8b, 0xce, 0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00,
        0x00, 0x00, 0x45, 0x8d, 0x78
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00,
        0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4b32007dd96c: BindingEntry = BindingEntry::new(
  super::specs_027::ID_4b32007dd96c,
  super::specs_027::ABI_4b32007dd96c,
  super::layouts_012::Layout_c68fd8b9081f,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 81u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_98e2cdb91db2: BindingEntry = BindingEntry::new(
  super::specs_027::ID_98e2cdb91db2,
  super::specs_027::ABI_98e2cdb91db2,
  super::layouts_012::Layout_c68fd8b9081f,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xeb, 0x4b, 0x48, 0x8b, 0xcb],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_97c4ce9a9cf8: BindingEntry = BindingEntry::new(
  super::specs_027::ID_97c4ce9a9cf8,
  super::specs_027::ABI_97c4ce9a9cf8,
  super::layouts_012::Layout_c68fd8b9081f,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x48, 0x81, 0xc6, 0x00, 0x00, 0x00, 0x00, 0x83, 0xc7, 0x11
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ccb17e8940b3: BindingEntry = BindingEntry::new(
  super::specs_027::ID_ccb17e8940b3,
  super::specs_027::ABI_ccb17e8940b3,
  super::layouts_012::Layout_c448a7fabd1d,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x8b, 0xd0, 0x83, 0xf8, 0x12],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_4ae29cab24d3: BindingEntry = BindingEntry::new(
  super::specs_027::ID_4ae29cab24d3,
  super::specs_027::ABI_4ae29cab24d3,
  super::layouts_012::Layout_8f8420095aae,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x74, 0x64, 0x8b, 0x85, 0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_103e013f5d39: BindingEntry = BindingEntry::new(
  super::specs_027::ID_103e013f5d39,
  super::specs_027::ABI_103e013f5d39,
  super::layouts_012::Layout_1d6e04db7626,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x83, 0xec, 0x20, 0x80, 0xb9, 0x00, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd9, 0x75, 0x10
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_ee17f7a53bf5: BindingEntry = BindingEntry::new(
  super::specs_027::ID_ee17f7a53bf5,
  super::specs_027::ABI_ee17f7a53bf5,
  super::layouts_012::Layout_1d6e04db7626,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x40, 0x53, 0x48, 0x83, 0xec, 0x20, 0x80, 0xb9, 0x00, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xd9, 0x0f, 0x85,
        0x00, 0x00, 0x00, 0x00, 0x8b, 0x81
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff,
        0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_045d86718353: BindingEntry = BindingEntry::new(
  super::specs_027::ID_045d86718353,
  super::specs_027::ABI_045d86718353,
  super::layouts_012::Layout_56017b078812,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x3b, 0xaf, 0x00, 0x00, 0x00, 0x00, 0x74, 0x27
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_27a65d92fc2f: BindingEntry = BindingEntry::new(
  super::specs_027::ID_27a65d92fc2f,
  super::specs_027::ABI_27a65d92fc2f,
  super::layouts_012::Layout_bdcae56d201e,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x83, 0xec, 0x38, 0x4c, 0x89, 0x4c, 0x24, 0x00, 0x4d, 0x8b, 0xc8, 0x44, 0x8b, 0xc2, 0x33, 0xd2
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_71eab134ae8e: BindingEntry = BindingEntry::new(
  super::specs_027::ID_71eab134ae8e,
  super::specs_027::ABI_71eab134ae8e,
  super::layouts_012::Layout_7f63603c251a,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x3b, 0xab, 0x00, 0x00, 0x00, 0x00, 0x74, 0x27
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_d5ea7429a468: BindingEntry = BindingEntry::new(
  super::specs_027::ID_d5ea7429a468,
  super::specs_027::ABI_d5ea7429a468,
  super::layouts_012::Layout_2aaf9e45c9c2,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0x48, 0x89, 0x6c, 0x24, 0x00, 0x48, 0x89, 0x74, 0x24, 0x00, 0x57, 0x48, 0x83, 0xec, 0x20, 0x48, 0x8b, 0x81,
        0x00, 0x00, 0x00, 0x00, 0x8b, 0xf2
      ],
      &[
        0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0x00, 0x00, 0x00, 0x00, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5cc0a7f40e9e: BindingEntry = BindingEntry::new(
  super::specs_027::ID_5cc0a7f40e9e,
  super::specs_027::ABI_5cc0a7f40e9e,
  super::layouts_012::Layout_369d3c2bc30b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8b, 0xcd, 0xb2],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5996c0ac53d1: BindingEntry = BindingEntry::new(
  super::specs_027::ID_5996c0ac53d1,
  super::specs_027::ABI_5996c0ac53d1,
  super::layouts_012::Layout_369d3c2bc30b,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x0f, 0x85, 0x00, 0x00, 0x00, 0x00, 0x49, 0x8b, 0xb6
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_3c6362ce13de: BindingEntry = BindingEntry::new(
  super::specs_027::ID_3c6362ce13de,
  super::specs_027::ABI_3c6362ce13de,
  super::layouts_012::Layout_87d343ef41da,
  BindingRoute::Virtual(VirtualRoute {
    module_id: super::PINNED_MODULE_ID,
    slot: 74u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_9b8607513759: BindingEntry = BindingEntry::new(
  super::specs_027::ID_9b8607513759,
  super::specs_027::ABI_9b8607513759,
  super::layouts_012::Layout_498f4d00f8c0,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe9, 0x00, 0x00, 0x00, 0x00, 0x41, 0x83, 0xfa, 0x00, 0x0f, 0x85, 0x00, 0x00, 0x00, 0x00, 0xe8
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_dd9b86187006: BindingEntry = BindingEntry::new(
  super::specs_027::ID_dd9b86187006,
  super::specs_027::ABI_dd9b86187006,
  super::layouts_012::Layout_1e88705cf160,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0xff, 0xc7, 0x41, 0xd1, 0xc7],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_5aa7b5b52cbb: BindingEntry = BindingEntry::new(
  super::specs_027::ID_5aa7b5b52cbb,
  super::specs_027::ABI_5aa7b5b52cbb,
  super::layouts_012::Layout_1cd07e0f6558,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xbe, 0x00, 0x00, 0x00, 0x00, 0x40, 0x84, 0xff
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static ENTRY_31fb2dc7f2d8: BindingEntry = BindingEntry::new(
  super::specs_027::ID_31fb2dc7f2d8,
  super::specs_027::ABI_31fb2dc7f2d8,
  super::layouts_012::Layout_9740d65a1997,
  BindingRoute::Direct(DirectRoute {
    module_id: super::PINNED_MODULE_ID,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0xe9, 0x00, 0x00, 0x00, 0x00, 0x80, 0xb9, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0f,
        0x85, 0x00, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x84, 0x24, 0x00, 0x00, 0x00, 0x00
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff,
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);
