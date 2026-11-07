use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0xfd,
      0xc9,
      0xd6,
      0xdd,
      0x5a,
      0x8a,
      0x26,
      0x39,
      0x8e,
      0x61,
      0x03,
      0xea,
      0x4d,
      0xb8,
      0x40,
      0xc3
    ] => Some((
      2080,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9f, 0x7a, 0x2c, 0x47, 0x80, 0x42, 0x23, 0xda, 0xed, 0x42, 0xce, 0x1e, 0xd6, 0x51, 0xed, 0xdb, 0xbc, 0x3a,
            0xff, 0x56, 0x88, 0xdb, 0xf1, 0xec, 0x42, 0xfc, 0xae, 0x18, 0x1c, 0xb7, 0xad, 0xbe
          ]
        },
        argument_count: 0,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x9c,
      0x3f,
      0xe5,
      0x7a,
      0x78,
      0x3a,
      0x7b,
      0xc4,
      0x00,
      0x11,
      0x8b,
      0xcb,
      0x5b,
      0x1b,
      0x57,
      0x20
    ] => Some((
      2081,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2d, 0x92, 0xf1, 0x62, 0x94, 0xc0, 0x3f, 0x16, 0x5c, 0x76, 0x99, 0xdf, 0x29, 0x11, 0xbd, 0x51, 0x38, 0xf9,
            0x35, 0x77, 0x2f, 0xb8, 0xc3, 0xf6, 0x58, 0x7f, 0xd1, 0x31, 0x76, 0x2c, 0x95, 0x9b
          ]
        },
        argument_count: 0,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x9c,
      0x6b,
      0xa2,
      0x18,
      0x92,
      0x83,
      0xf9,
      0xa7,
      0x4d,
      0xb0,
      0x63,
      0xe8,
      0xec,
      0x2a,
      0xf6,
      0x10
    ] => Some((
      2082,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9b, 0x22, 0x6c, 0x12, 0x4d, 0x3f, 0x70, 0xe4, 0x3a, 0x8d, 0xd6, 0x91, 0xe8, 0x76, 0x62, 0x33, 0x17, 0x98,
            0x5b, 0xd7, 0xcf, 0x9a, 0x52, 0x3a, 0x04, 0xa5, 0x73, 0x71, 0xe8, 0x3c, 0x51, 0x11
          ]
        },
        argument_count: 0,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xd2,
      0x92,
      0x46,
      0x6a,
      0x64,
      0xd5,
      0xcb,
      0x1e,
      0xab,
      0x39,
      0xee,
      0x3e,
      0xb6,
      0x2b,
      0xad,
      0x9e
    ] => Some((
      2083,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0d, 0xde, 0xf0, 0x68, 0x90, 0xf1, 0x6c, 0xa0, 0xa0, 0x42, 0x9f, 0x19, 0x28, 0xcd, 0x55, 0x1c, 0x62, 0x56,
            0xb5, 0x09, 0xaa, 0xc0, 0xc9, 0xe8, 0x2a, 0xf7, 0xd8, 0x64, 0x2d, 0xa2, 0x95, 0x32
          ]
        },
        argument_count: 0,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x3b,
      0x04,
      0xfe,
      0x3e,
      0xf0,
      0x1d,
      0x32,
      0x92,
      0xe1,
      0xab,
      0x06,
      0x27,
      0xea,
      0x45,
      0x03,
      0x2c
    ] => Some((
      2084,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x98, 0x6e, 0xc7, 0x31, 0xcd, 0xc8, 0x51, 0x12, 0x15, 0x9f, 0x44, 0xca, 0xdd, 0xd0, 0xb2, 0xf1, 0x8d, 0x10,
            0xc2, 0xc4, 0xe7, 0x78, 0xa1, 0x3e, 0x7e, 0x02, 0x8c, 0x20, 0xaa, 0xe9, 0x0f, 0x77
          ]
        },
        argument_count: 0,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x87,
      0xe4,
      0x46,
      0xce,
      0x5b,
      0x79,
      0x12,
      0x5f,
      0xd4,
      0xaf,
      0xb3,
      0xcc,
      0x5a,
      0xa2,
      0xb5,
      0xa1
    ] => Some((
      2085,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x4d, 0xc2, 0x57, 0xde, 0x37, 0xa1, 0xa8, 0xb8, 0x2a, 0x3b, 0xf2, 0x73, 0x52, 0xb6, 0x91, 0xb2, 0xd6, 0xd5,
            0xca, 0xe8, 0xe0, 0xa8, 0x7c, 0xd9, 0x41, 0xb8, 0x43, 0xb2, 0x8d, 0x7a, 0xeb, 0x08
          ]
        },
        argument_count: 0,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x4b,
      0xab,
      0x5f,
      0xb3,
      0x65,
      0x74,
      0x04,
      0x4e,
      0xd2,
      0x2e,
      0x62,
      0xfd,
      0xb2,
      0x05,
      0x41,
      0xe6
    ] => Some((
      2086,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0d, 0x57, 0x2b, 0x58, 0x22, 0x64, 0x30, 0xcb, 0xa7, 0x40, 0xb0, 0x96, 0x97, 0x1a, 0xbd, 0xe5, 0x91, 0xc7,
            0x92, 0xba, 0x96, 0x91, 0xae, 0x9d, 0xbc, 0x07, 0xa0, 0xb9, 0x23, 0xea, 0x7b, 0xb2
          ]
        },
        argument_count: 0,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x24,
      0x6c,
      0x29,
      0x04,
      0xf6,
      0xe3,
      0x3b,
      0xac,
      0x66,
      0xd1,
      0xdc,
      0xbc,
      0xfc,
      0x3a,
      0x8b,
      0xc9
    ] => Some((
      2087,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcc, 0xd6, 0xa2, 0xe8, 0xcd, 0xa1, 0x1c, 0x48, 0x1d, 0xb5, 0xfd, 0xd9, 0x2d, 0xb3, 0x0b, 0xe6, 0x49, 0xed,
            0xa6, 0x6a, 0xc9, 0x29, 0xca, 0xaa, 0x2d, 0x20, 0xef, 0x5d, 0xbe, 0x4f, 0xb8, 0x08
          ]
        },
        argument_count: 0,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x7b,
      0x90,
      0x19,
      0xa7,
      0xd3,
      0xff,
      0xe2,
      0xec,
      0x6b,
      0x71,
      0xd9,
      0xe8,
      0x1d,
      0x04,
      0xc7,
      0x54
    ] => Some((
      2088,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x26, 0xe4, 0x90, 0x2e, 0x73, 0x48, 0xf5, 0x56, 0x26, 0xd3, 0x34, 0x1b, 0x9d, 0x95, 0xc5, 0xc0, 0xa7, 0xe5,
            0x9e, 0xed, 0x37, 0xe9, 0xa7, 0xda, 0x58, 0xcb, 0xf5, 0xe5, 0xd7, 0x2b, 0x73, 0xa8
          ]
        },
        argument_count: 0,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x48,
      0x5a,
      0xdf,
      0x16,
      0xf0,
      0x30,
      0x3f,
      0x91,
      0xe2,
      0x10,
      0x38,
      0x5a,
      0x7c,
      0xce,
      0x68,
      0x41
    ] => Some((
      2089,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x0c, 0x3c, 0x8d, 0xec, 0x14, 0x94, 0xc6, 0x4a, 0x60, 0x00, 0x49, 0xf5, 0xa5, 0x3e, 0xd4, 0xfb, 0x10, 0x67,
            0x22, 0x5c, 0x21, 0xd8, 0x94, 0xd8, 0x29, 0xf4, 0x6c, 0xa1, 0xd3, 0xf8, 0xbf, 0xf8
          ]
        },
        argument_count: 0,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xe8,
      0xe1,
      0x0f,
      0x2a,
      0x0f,
      0xa2,
      0x22,
      0x57,
      0xec,
      0x71,
      0xf9,
      0x45,
      0x8a,
      0x8d,
      0x52,
      0x9c
    ] => Some((
      2090,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfd, 0x4d, 0xa3, 0xb7, 0xc1, 0x22, 0x9b, 0x11, 0xb2, 0x83, 0xd4, 0x8c, 0x7c, 0x98, 0x9e, 0x76, 0xe0, 0x17,
            0x21, 0x2a, 0xcc, 0x9c, 0x56, 0x48, 0x24, 0xf1, 0x85, 0xb2, 0x50, 0x5a, 0x2d, 0x11
          ]
        },
        argument_count: 0,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xe6,
      0x06,
      0x81,
      0x7f,
      0x80,
      0x8e,
      0xa8,
      0xf8,
      0xd8,
      0xbb,
      0x9a,
      0x8d,
      0x9d,
      0xae,
      0x91,
      0xd4
    ] => Some((
      2091,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x43, 0x15, 0x5b, 0xa1, 0xb1, 0x6d, 0xde, 0x5b, 0x51, 0x6e, 0x83, 0x29, 0x5e, 0x21, 0xab, 0x11, 0x5e, 0x5f,
            0xd7, 0x88, 0x43, 0x73, 0x0f, 0xe6, 0x15, 0xab, 0xfa, 0x39, 0xa6, 0x51, 0x7f, 0xfc
          ]
        },
        argument_count: 0,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x5d,
      0x5e,
      0xee,
      0x83,
      0xc2,
      0x83,
      0xd2,
      0x46,
      0xd5,
      0xf1,
      0xb0,
      0xb8,
      0xc5,
      0x97,
      0xdc,
      0xae
    ] => Some((
      2092,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xca, 0x87, 0xa9, 0x02, 0x47, 0x8c, 0x84, 0xed, 0xd4, 0x10, 0x83, 0xca, 0x51, 0xbe, 0xf2, 0x26, 0xfc, 0x27,
            0xa5, 0xa6, 0x32, 0xe7, 0x2d, 0x04, 0xac, 0xc7, 0xbe, 0xe0, 0x28, 0xff, 0xa7, 0x4f
          ]
        },
        argument_count: 0,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x54,
      0xa0,
      0xcf,
      0xcb,
      0xa5,
      0x88,
      0xe1,
      0x01,
      0x82,
      0x9c,
      0xb2,
      0x4d,
      0x2f,
      0xa2,
      0xf2,
      0xa7
    ] => Some((
      2093,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbf, 0x59, 0x26, 0x94, 0x3c, 0x8a, 0xaa, 0x1d, 0x8b, 0x8d, 0xb3, 0x49, 0xfd, 0x57, 0xee, 0x73, 0x73, 0xa2,
            0xfe, 0xf2, 0xb7, 0x98, 0x74, 0x72, 0xbd, 0x37, 0x08, 0x35, 0xa0, 0xe4, 0xbf, 0xa0
          ]
        },
        argument_count: 0,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x08,
      0xfa,
      0x0a,
      0x76,
      0xb4,
      0x3b,
      0xd8,
      0x2a,
      0x08,
      0x1a,
      0x64,
      0xc6,
      0x86,
      0x60,
      0xcb,
      0x59
    ] => Some((
      2094,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc5, 0x71, 0x20, 0xa3, 0x15, 0xa6, 0x11, 0x85, 0x5a, 0xad, 0x0d, 0x98, 0x85, 0x0e, 0x17, 0x8e, 0xb3, 0xa7,
            0xb1, 0x78, 0x22, 0x44, 0xc4, 0x4a, 0x05, 0xf9, 0x4b, 0x5e, 0x5d, 0x9d, 0x1e, 0x45
          ]
        },
        argument_count: 1,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xfb,
      0x6d,
      0x50,
      0x69,
      0xbe,
      0x2b,
      0x3c,
      0x3a,
      0x96,
      0xa9,
      0xa7,
      0x41,
      0xdf,
      0xfe,
      0x2f,
      0x7d
    ] => Some((
      2095,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3b, 0xeb, 0x94, 0xf8, 0x6b, 0xc5, 0x9b, 0x31, 0xa4, 0xf9, 0x97, 0xf1, 0x3d, 0x9f, 0xaa, 0x73, 0x56, 0xc1,
            0xfb, 0xb2, 0x9c, 0xe4, 0x2a, 0x5e, 0x01, 0x49, 0x9c, 0xb0, 0xaf, 0x91, 0xa4, 0x29
          ]
        },
        argument_count: 0,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x46,
      0x2c,
      0xc2,
      0x04,
      0x0d,
      0x57,
      0x6e,
      0xe8,
      0x2c,
      0x6f,
      0x96,
      0x84,
      0xe0,
      0x42,
      0x1f,
      0x9a
    ] => Some((
      2096,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x32, 0x20, 0x04, 0xd4, 0x69, 0x45, 0x86, 0x32, 0x2e, 0x3a, 0x6e, 0xa1, 0xad, 0xdf, 0x1f, 0xa7, 0x93, 0x8c,
            0x74, 0x3d, 0x57, 0x72, 0x70, 0xf6, 0xc6, 0xf2, 0xe7, 0x82, 0x45, 0x81, 0xc0, 0x91
          ]
        },
        argument_count: 0,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xb5,
      0x6e,
      0xb0,
      0x47,
      0x0f,
      0xb2,
      0x12,
      0x0d,
      0xf9,
      0x2b,
      0x3c,
      0x63,
      0xb3,
      0xfb,
      0xdd,
      0x0e
    ] => Some((
      2097,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x63, 0x8e, 0x18, 0xc0, 0x40, 0x3b, 0xf1, 0xf9, 0x95, 0x41, 0x82, 0xda, 0x22, 0xad, 0x0d, 0x49, 0x46, 0x52,
            0x22, 0x0c, 0x30, 0x02, 0xfc, 0xb0, 0x84, 0x2f, 0xe6, 0x99, 0xee, 0x53, 0xe8, 0x7e
          ]
        },
        argument_count: 0,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x37,
      0xe8,
      0x77,
      0x5c,
      0x57,
      0x64,
      0xe3,
      0xcc,
      0x76,
      0xc9,
      0x87,
      0xc5,
      0x33,
      0x0c,
      0xc5,
      0xc0
    ] => Some((
      2098,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x77, 0x11, 0x76, 0x2a, 0x3e, 0xce, 0xe7, 0x29, 0x17, 0x65, 0xcc, 0xe4, 0xa0, 0x6f, 0xb9, 0x02, 0x33, 0x5f,
            0xe0, 0x84, 0xb1, 0x4a, 0xb2, 0x21, 0x9b, 0x45, 0xf0, 0xef, 0x49, 0x8a, 0xef, 0x17
          ]
        },
        argument_count: 1,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x19,
      0x25,
      0x14,
      0xa0,
      0x13,
      0x70,
      0x65,
      0xe4,
      0xc8,
      0x2f,
      0xbc,
      0x27,
      0x77,
      0x12,
      0xa9,
      0x94
    ] => Some((
      2099,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa3, 0x4a, 0x57, 0x6b, 0x85, 0x06, 0x9e, 0x47, 0xb4, 0xa9, 0xab, 0xaa, 0x02, 0xbd, 0xef, 0xc0, 0xdb, 0x76,
            0xc0, 0x52, 0x77, 0xfe, 0xf4, 0x41, 0xd4, 0x62, 0xc1, 0xff, 0x99, 0xb5, 0x74, 0x81
          ]
        },
        argument_count: 1,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xb4,
      0xad,
      0x63,
      0x4f,
      0x72,
      0x3d,
      0xef,
      0xd9,
      0xb2,
      0x05,
      0x08,
      0x45,
      0x8c,
      0xc4,
      0x43,
      0xe7
    ] => Some((
      2100,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x12, 0x8f, 0x16, 0xef, 0x14, 0xf0, 0x7c, 0xea, 0x24, 0xaa, 0xbe, 0x1a, 0x92, 0x8c, 0xe5, 0x70, 0x1a, 0x68,
            0x93, 0xf1, 0xc9, 0xeb, 0x83, 0xc6, 0x5f, 0xd2, 0x3a, 0x35, 0x8d, 0x7a, 0xbe, 0x31
          ]
        },
        argument_count: 1,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x30,
      0x04,
      0x2a,
      0xbb,
      0xd9,
      0xe1,
      0xf6,
      0x80,
      0x0a,
      0x60,
      0xc2,
      0x68,
      0x8c,
      0x4a,
      0x35,
      0xf9
    ] => Some((
      2101,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xff, 0xbb, 0x19, 0x14, 0x76, 0x86, 0xf0, 0xbc, 0xe4, 0xb5, 0xc8, 0x21, 0x4d, 0x50, 0x74, 0xbf, 0xe9, 0xe9,
            0x91, 0x19, 0xa1, 0x71, 0x62, 0x72, 0x57, 0xa0, 0xfa, 0x51, 0x18, 0x90, 0xf2, 0xb7
          ]
        },
        argument_count: 1,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x6c,
      0x65,
      0x7e,
      0x08,
      0x74,
      0x3b,
      0xcd,
      0x90,
      0x6e,
      0xc4,
      0xd4,
      0xd9,
      0xd8,
      0x79,
      0xa7,
      0x12
    ] => Some((
      2102,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xef, 0x1e, 0x66, 0x1c, 0x00, 0xd2, 0x72, 0x57, 0xf9, 0x2e, 0x33, 0xbf, 0x3e, 0x27, 0x89, 0xc4, 0x40, 0xa8,
            0xcb, 0xfe, 0xf7, 0x35, 0x98, 0xb9, 0x22, 0xf9, 0x00, 0x58, 0xb3, 0xf2, 0x61, 0x09
          ]
        },
        argument_count: 1,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x03,
      0x0e,
      0xc3,
      0x85,
      0x4e,
      0x5b,
      0x2a,
      0xc0,
      0x22,
      0xbb,
      0x6b,
      0x7f,
      0xe4,
      0xe7,
      0x7a,
      0x20
    ] => Some((
      2103,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x69, 0x1f, 0x51, 0x21, 0x99, 0x06, 0x8c, 0x8a, 0x4a, 0x81, 0xc4, 0x55, 0x71, 0xd9, 0xab, 0x50, 0x0b, 0xa5,
            0xc6, 0x88, 0xb1, 0x23, 0x66, 0x7c, 0xe9, 0xf1, 0x69, 0x45, 0xb5, 0x1c, 0x4a, 0x00
          ]
        },
        argument_count: 1,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xf1,
      0x86,
      0x38,
      0x51,
      0x83,
      0x65,
      0x92,
      0x29,
      0xc0,
      0x32,
      0x9a,
      0xd2,
      0xf5,
      0x33,
      0xb6,
      0x43
    ] => Some((
      2104,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8d, 0x32, 0xe0, 0x45, 0x99, 0x30, 0x35, 0x38, 0x57, 0xe8, 0xd1, 0xac, 0xbf, 0x84, 0xa7, 0x7c, 0xc5, 0xce,
            0x9d, 0x9e, 0xa0, 0xeb, 0x73, 0x3d, 0x1c, 0xaf, 0x09, 0x6a, 0x61, 0x96, 0xc0, 0x04
          ]
        },
        argument_count: 1,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x70,
      0xa2,
      0xfd,
      0x1b,
      0xc9,
      0x8c,
      0xbe,
      0xac,
      0xdd,
      0x96,
      0x69,
      0xdc,
      0xaf,
      0x38,
      0x8a,
      0xac
    ] => Some((
      2105,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x80, 0x3c, 0x8d, 0x68, 0xac, 0xef, 0xa2, 0x01, 0xf5, 0xf8, 0xae, 0xaf, 0x9a, 0x36, 0xcc, 0xd3, 0x03, 0x24,
            0xfe, 0xd9, 0x0a, 0x05, 0x5a, 0xea, 0x2c, 0x19, 0xbb, 0x11, 0x59, 0x05, 0x4b, 0x71
          ]
        },
        argument_count: 1,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xf5,
      0xb5,
      0xb5,
      0x22,
      0x0c,
      0x8f,
      0x11,
      0xff,
      0x0c,
      0xbe,
      0x24,
      0x3d,
      0x0c,
      0x51,
      0xf0,
      0x16
    ] => Some((
      2106,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x34, 0xc4, 0x25, 0xb6, 0x09, 0x6b, 0xac, 0x4c, 0x16, 0xc0, 0xe8, 0xf5, 0xa6, 0x57, 0xd6, 0x42, 0x5e, 0x7b,
            0x83, 0xc4, 0x2f, 0x9f, 0x0f, 0x0d, 0x00, 0xd0, 0x0a, 0x60, 0x58, 0x11, 0x02, 0x1c
          ]
        },
        argument_count: 0,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x2f,
      0x87,
      0x74,
      0x9f,
      0xd3,
      0xc2,
      0x68,
      0x95,
      0xeb,
      0x6a,
      0x4d,
      0x71,
      0xa5,
      0x3c,
      0x9a,
      0x8a
    ] => Some((
      2107,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xeb, 0xa2, 0x8e, 0x5d, 0x07, 0x25, 0xe1, 0x68, 0x3c, 0x0e, 0x80, 0xa3, 0x91, 0x41, 0xe7, 0x67, 0xf8, 0x3c,
            0x7c, 0x62, 0x0d, 0xa3, 0xe8, 0x67, 0xed, 0x53, 0xe8, 0xca, 0x84, 0x62, 0x59, 0x46
          ]
        },
        argument_count: 2,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xef,
      0x33,
      0x71,
      0x05,
      0xd6,
      0xb8,
      0xb9,
      0x14,
      0x7d,
      0xe6,
      0x31,
      0x7b,
      0x2d,
      0xde,
      0x32,
      0xcf
    ] => Some((
      2108,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x49, 0xc4, 0x01, 0xd5, 0xb2, 0x98, 0xf8, 0x79, 0x87, 0x58, 0xfd, 0xe7, 0x4b, 0x1c, 0xf6, 0x24, 0x54, 0x7b,
            0xc7, 0xe1, 0x99, 0x97, 0x9a, 0x05, 0xc1, 0x37, 0x92, 0x5b, 0x00, 0x34, 0x79, 0xc2
          ]
        },
        argument_count: 1,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xf6,
      0x34,
      0xcf,
      0x69,
      0x2a,
      0xa7,
      0xa2,
      0x4f,
      0x2c,
      0x97,
      0x0f,
      0x76,
      0xec,
      0xf6,
      0x5e,
      0xad
    ] => Some((
      2109,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x14, 0x6d, 0x3d, 0x02, 0x11, 0x26, 0x5f, 0xff, 0x51, 0x22, 0x8f, 0xd1, 0x93, 0x6a, 0xa9, 0x55, 0xd1, 0x1e,
            0x39, 0xcc, 0xcc, 0xcb, 0xe3, 0x0a, 0xd0, 0x79, 0xe0, 0x3b, 0x2f, 0xdb, 0x11, 0x10
          ]
        },
        argument_count: 3,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x75,
      0xc7,
      0xa4,
      0x08,
      0x84,
      0x1d,
      0xee,
      0x54,
      0x08,
      0x86,
      0xe8,
      0xc2,
      0xa3,
      0x5f,
      0x18,
      0xfb
    ] => Some((
      2110,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x61, 0x84, 0xb6, 0xac, 0xf8, 0xbf, 0x94, 0x40, 0xb3, 0x1d, 0x8b, 0xa9, 0x33, 0x51, 0xa9, 0x4c, 0xb8, 0xd5,
            0x1b, 0x28, 0xc0, 0xea, 0xe8, 0x0c, 0x91, 0xd4, 0x37, 0x25, 0x1c, 0x1e, 0x0e, 0x26
          ]
        },
        argument_count: 0,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x0a,
      0x1f,
      0xeb,
      0x05,
      0x82,
      0xf8,
      0x8e,
      0x62,
      0xc8,
      0x60,
      0x55,
      0xf4,
      0xa2,
      0x3c,
      0x41,
      0x43
    ] => Some((
      2111,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x80, 0x95, 0xf4, 0x53, 0x2c, 0x9b, 0xfb, 0xc5, 0x50, 0x01, 0xc9, 0x0e, 0x32, 0xd8, 0xba, 0xe0, 0x7e, 0x4c,
            0x47, 0xc5, 0xb5, 0xa0, 0xbd, 0xdf, 0x31, 0xa8, 0xd4, 0x93, 0x37, 0x4a, 0xa9, 0x41
          ]
        },
        argument_count: 0,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    _ => None
  }
}

pub(super) unsafe fn invoke<P: NativeProvider>(
  context: &NativeExecutionContext<'_, P>,
  index: usize,
  receiver: u64,
  args: &[Value]
) -> core::result::Result<Value, AnStatus> {
  match index {
    2080 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_vvd_notebook_module_fdc9d6dd5a(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2081 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_world_helper_9c3fe57a78(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2082 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_xbm_module_9c6ba21892(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2083 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::get_xbm_note_module_d292466a64(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2084 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::hide_deep_dungeon_hud_3b04fe3ef0(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2085 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::hide_eureka_hud_87e446ce5b(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2086 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::hide_fate_reward_4bab5fb365(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2087 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::hide_gold_saucer_reward_246c2904f6(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2088 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::hide_how_to_7b9019a7d3(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2089 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::hide_talk_subtitle_485adf16f0(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2090 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::in_contents_replay_e8e10f2a0f(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2091 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::is_in_g_pose_e606817f80(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2092 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::is_in_idle_cam_5d5eee83c2(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2093 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::is_inventory_open_54a0cfcba5(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2094 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::is_main_command_unlocked_08fa0a76b4(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check(args, 0, 5, 32)?) as u32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2095 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::is_pad_mode_enabled_fb6d5069be(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2096 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::is_pad_mouse_mode_enabled_462cc2040d(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2097 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::is_performing_b56eb0470f(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2098 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::is_ui_ready_37e8775c57(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2099 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::open_inventory_192514a013(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2100 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::rotate_cross_linkshell_history_b4ad634f72(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    2101 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::rotate_linkshell_history_30042abbd9(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    2102 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::set_cross_world_linkshell_cycle_6c657e0874(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2103 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::set_cursor_visibility_030ec3854e(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2104 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::set_linkshell_cycle_f186385183(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2105 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::set_pad_mode_70a2fd1bc9(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2106 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::should_limit_fps_f5b5b5220c(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2107 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::show_addon_kill_streak_for_maneuvers_2f87749fd3(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2108 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::show_adventure_notice_ef337105d6(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2109 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::show_balloon_message_f634cf692a(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context,
        (check(args, 0, 11, 8)?) as *mut f32,
        (check(args, 1, 1, 8)?) as u8,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2110 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::show_deep_dungeon_hud_75c7a40884(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2111 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::UIModuleInterface::show_eureka_hud_0a1feb0582(
        receiver as *mut crate::native::client::ui::UIModuleInterface,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
