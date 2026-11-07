use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x87,
      0x3c,
      0xa6,
      0x7d,
      0x3c,
      0xeb,
      0x1c,
      0xee,
      0x9b,
      0x3a,
      0x98,
      0xba,
      0x01,
      0xf1,
      0x0f,
      0x90
    ] => Some((
      2304,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa0, 0x9a, 0x23, 0xcf, 0xa8, 0x52, 0xe1, 0xdc, 0x49, 0xef, 0x0a, 0x88, 0xe3, 0x5b, 0xa5, 0x9c, 0x73, 0x69,
            0x65, 0x63, 0x2e, 0x01, 0x86, 0x35, 0xdf, 0x4b, 0x95, 0x85, 0x65, 0x5a, 0x0e, 0xc3
          ]
        },
        argument_count: 2,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x5c,
      0xc9,
      0x85,
      0xde,
      0x24,
      0x6b,
      0x06,
      0xc5,
      0xb0,
      0x52,
      0x31,
      0x96,
      0x29,
      0xb7,
      0xdc,
      0x5e
    ] => Some((
      2305,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xc8, 0x3c, 0x1b, 0x34, 0xc9, 0x6b, 0x7d, 0x34, 0x43, 0x66, 0x3a, 0xa3, 0x9e, 0x58, 0xeb, 0xec, 0x21, 0x07,
            0x6a, 0x4d, 0xf5, 0xb8, 0x06, 0x3b, 0x4c, 0xdb, 0xb1, 0xa9, 0x15, 0x87, 0x69, 0xc3
          ]
        },
        argument_count: 4,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x21,
      0x62,
      0xcc,
      0xb1,
      0x42,
      0x29,
      0x94,
      0x08,
      0xd2,
      0x1f,
      0xbe,
      0xa6,
      0x53,
      0x9d,
      0x8d,
      0x02
    ] => Some((
      2306,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xb1, 0x45, 0xd7, 0x9c, 0x24, 0x7c, 0x15, 0xdc, 0x05, 0x05, 0xdc, 0xff, 0x0c, 0x4c, 0x26, 0x81, 0x0a, 0x67,
            0x9c, 0x69, 0x08, 0xc3, 0xfe, 0xae, 0x09, 0x5c, 0x83, 0x73, 0x53, 0x4f, 0x7c, 0x9e
          ]
        },
        argument_count: 2,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x3b,
      0x7d,
      0x63,
      0xd9,
      0xab,
      0x9d,
      0x31,
      0xd0,
      0xaf,
      0x44,
      0xe1,
      0x02,
      0xfe,
      0xbc,
      0xa0,
      0x32
    ] => Some((
      2307,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x59, 0xd3, 0x38, 0x5a, 0xd5, 0x3a, 0xa3, 0xf5, 0x5f, 0x55, 0xab, 0x4a, 0x2b, 0x6d, 0xb2, 0xdf, 0x79, 0x29,
            0x99, 0x5a, 0x02, 0xf9, 0x59, 0x69, 0x39, 0xa1, 0xcf, 0x7f, 0x8f, 0x43, 0x68, 0x6a
          ]
        },
        argument_count: 2,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x6f,
      0x3d,
      0x22,
      0x08,
      0x64,
      0x11,
      0xeb,
      0x3e,
      0x4f,
      0x3d,
      0x77,
      0xe1,
      0xdf,
      0x5f,
      0xcf,
      0x26
    ] => Some((
      2308,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd9, 0x7a, 0xb5, 0xf0, 0xa0, 0x10, 0x40, 0xaf, 0x80, 0x86, 0xba, 0xc5, 0x64, 0x4e, 0x06, 0x4f, 0xa3, 0x98,
            0xa6, 0xe0, 0xf1, 0x96, 0x5d, 0x96, 0x7c, 0x70, 0x31, 0xde, 0x56, 0x67, 0xf6, 0x81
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
      0x64,
      0xaf,
      0x88,
      0xbd,
      0x60,
      0xe4,
      0x3f,
      0xd9,
      0xa2,
      0xc8,
      0x1c,
      0x69,
      0xa1,
      0xcd,
      0x28,
      0xd1
    ] => Some((
      2309,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x78, 0x62, 0xc8, 0x4f, 0x29, 0x35, 0x17, 0x42, 0xc2, 0xa5, 0x0a, 0xd2, 0x9d, 0x46, 0x38, 0x9f, 0xcf, 0xbb,
            0xdd, 0x31, 0x6c, 0xa0, 0x3d, 0xeb, 0x32, 0x7d, 0xd8, 0x3b, 0x7c, 0x49, 0x10, 0xb0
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
      0x52,
      0xe0,
      0xc5,
      0x57,
      0xca,
      0x81,
      0x9c,
      0x27,
      0xad,
      0x9c,
      0x2d,
      0x83,
      0x90,
      0x84,
      0xf0,
      0xef
    ] => Some((
      2310,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa1, 0x30, 0xe2, 0xef, 0x4c, 0x47, 0x0c, 0x61, 0x6b, 0x22, 0x7a, 0xad, 0x36, 0xc7, 0x66, 0xc3, 0x6f, 0x01,
            0x35, 0x88, 0x87, 0xe7, 0x81, 0x12, 0x5c, 0x27, 0xa4, 0xb8, 0x02, 0x6c, 0x0f, 0xf6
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
      0x0f,
      0xbc,
      0x82,
      0x88,
      0xca,
      0xd3,
      0x40,
      0xd2,
      0xc5,
      0x78,
      0x3f,
      0x4e,
      0xe6,
      0x29,
      0x6e,
      0xa8
    ] => Some((
      2311,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x36, 0x3c, 0x95, 0x3c, 0x6b, 0x31, 0xce, 0x0a, 0x5c, 0xc1, 0x30, 0x04, 0x3b, 0x4a, 0x56, 0x59, 0x4d, 0xf6,
            0xdf, 0xa1, 0xf4, 0x92, 0x33, 0xb2, 0x2f, 0xd4, 0x97, 0x9c, 0xde, 0x51, 0x5e, 0xf8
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
      0xf7,
      0x15,
      0xdc,
      0xa2,
      0x24,
      0x23,
      0xd9,
      0xb9,
      0xd3,
      0xae,
      0x60,
      0x3e,
      0x80,
      0x8c,
      0xae,
      0x19
    ] => Some((
      2312,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x41, 0x3f, 0x5a, 0xc1, 0x53, 0xdc, 0x43, 0x3c, 0x6d, 0xb2, 0x2a, 0xa0, 0x16, 0xaf, 0x49, 0x7d, 0xe1, 0xc7,
            0xdf, 0x1a, 0x7e, 0x03, 0x05, 0xa1, 0xf2, 0x1e, 0xd4, 0x92, 0x0c, 0xdf, 0xb3, 0x4a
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
      0x66,
      0x52,
      0x36,
      0x97,
      0x04,
      0x52,
      0x22,
      0x3a,
      0xd0,
      0xaa,
      0x56,
      0x09,
      0xee,
      0x35,
      0x41,
      0xac
    ] => Some((
      2313,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x33, 0xf6, 0x98, 0xfd, 0x2c, 0x90, 0x94, 0x16, 0x70, 0x3c, 0x67, 0x55, 0xd2, 0x22, 0x2c, 0x8c, 0x86, 0x64,
            0xcd, 0x42, 0x80, 0x48, 0xba, 0xbc, 0x84, 0xb3, 0x53, 0xc1, 0xc0, 0xe5, 0xa5, 0x68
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
      0x8f,
      0x35,
      0xd3,
      0x76,
      0x6d,
      0xd7,
      0xfe,
      0xba,
      0x68,
      0xd5,
      0x32,
      0xc0,
      0x4a,
      0x45,
      0xd1,
      0xcf
    ] => Some((
      2314,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd0, 0x03, 0x51, 0x03, 0x8b, 0x28, 0xca, 0x10, 0x5e, 0xd0, 0x70, 0x12, 0xb0, 0xb9, 0x54, 0xe9, 0xc8, 0x8e,
            0x93, 0xe9, 0x0a, 0xe7, 0xce, 0xd9, 0xd3, 0xce, 0x93, 0x19, 0x57, 0x0d, 0xb5, 0xf4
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
      0x3f,
      0x59,
      0x08,
      0xb1,
      0x64,
      0xfe,
      0x42,
      0x33,
      0x7b,
      0x0b,
      0x4d,
      0xd8,
      0x59,
      0x49,
      0x77,
      0x57
    ] => Some((
      2315,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xad, 0xf3, 0xb4, 0xb2, 0x64, 0x9a, 0x96, 0x70, 0x8b, 0x2f, 0xfa, 0xdd, 0xda, 0x00, 0xe5, 0xa3, 0x04, 0xa7,
            0xe2, 0x9e, 0x3e, 0x4b, 0x3d, 0xfc, 0x2f, 0x58, 0xd3, 0xcb, 0xca, 0x8b, 0x3a, 0xb6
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
      0x32,
      0xcb,
      0x88,
      0xd0,
      0xca,
      0x2c,
      0x6a,
      0x6f,
      0xc0,
      0x2b,
      0x50,
      0xb8,
      0x64,
      0x7b,
      0xe5,
      0x04
    ] => Some((
      2316,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x19, 0xc3, 0x07, 0xf3, 0x5b, 0x58, 0x6b, 0xb7, 0x14, 0x3d, 0x56, 0xab, 0x09, 0x8d, 0x07, 0x28, 0x93, 0x98,
            0xdb, 0x82, 0xb4, 0x36, 0x7c, 0xeb, 0x4a, 0x0e, 0x74, 0xc6, 0xa5, 0x59, 0x4f, 0xb3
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
      0x60,
      0x0d,
      0xf4,
      0x66,
      0xb0,
      0x85,
      0xaa,
      0xc5,
      0xb1,
      0xa3,
      0x59,
      0x16,
      0xe5,
      0x31,
      0x3f,
      0xe7
    ] => Some((
      2317,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x23, 0x5e, 0xf1, 0x8d, 0x5a, 0x92, 0x17, 0xf7, 0x9c, 0x9a, 0xd6, 0xf5, 0x25, 0x7a, 0x2d, 0xcc, 0x38, 0x98,
            0x04, 0x6b, 0xf0, 0xbd, 0x65, 0x70, 0x40, 0x3a, 0x5d, 0xb4, 0x73, 0xce, 0x67, 0x1f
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
      0xd6,
      0x8e,
      0x8a,
      0xa5,
      0x13,
      0xca,
      0x41,
      0xc7,
      0x37,
      0x08,
      0x79,
      0xee,
      0xcb,
      0xd5,
      0xed,
      0x8e
    ] => Some((
      2318,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xe9, 0x60, 0x89, 0x3e, 0xcd, 0xc4, 0x89, 0x3b, 0x44, 0x00, 0x89, 0x49, 0xec, 0xd4, 0xd0, 0x41, 0x5d, 0xfe,
            0xf6, 0xb3, 0x8f, 0xda, 0x2f, 0x8c, 0x03, 0x1f, 0xe7, 0xbc, 0x39, 0x0d, 0xe7, 0xac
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
      0x70,
      0x06,
      0x94,
      0xfc,
      0x2b,
      0xe1,
      0xf1,
      0xcb,
      0x26,
      0x29,
      0x53,
      0xf2,
      0xab,
      0xde,
      0xd2,
      0xe7
    ] => Some((
      2319,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x44, 0x07, 0xde, 0x4e, 0xbb, 0x9a, 0x10, 0xc7, 0x76, 0xf0, 0xc9, 0x3e, 0xf1, 0x6c, 0x98, 0x10, 0x22, 0x3e,
            0x64, 0x31, 0xe3, 0x24, 0x05, 0x77, 0xab, 0x15, 0x6d, 0x08, 0x40, 0x87, 0x5b, 0x82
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
      0xe5,
      0xce,
      0x2b,
      0xe6,
      0x1c,
      0x3b,
      0x7b,
      0xa6,
      0x53,
      0x88,
      0x15,
      0x51,
      0x47,
      0xda,
      0x5b,
      0x66
    ] => Some((
      2320,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd6, 0x05, 0xd1, 0x67, 0x1f, 0xcf, 0xed, 0x9b, 0x62, 0x62, 0x17, 0xce, 0x04, 0x1c, 0xd5, 0x6a, 0xe1, 0xed,
            0x0c, 0x02, 0x5b, 0x6e, 0xfc, 0xf6, 0xe0, 0x27, 0x96, 0x86, 0x20, 0x24, 0x6a, 0x64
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
      0x68,
      0xda,
      0x08,
      0xc6,
      0x25,
      0x3c,
      0xc2,
      0xe1,
      0x0a,
      0xc4,
      0x1b,
      0xa6,
      0xf8,
      0xa5,
      0x08,
      0x3a
    ] => Some((
      2321,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x08, 0x6e, 0xf9, 0xd1, 0xcf, 0xca, 0xb1, 0x0e, 0x44, 0xdb, 0x08, 0xb8, 0xc2, 0x0d, 0x77, 0x11, 0x21, 0x81,
            0x9d, 0xd0, 0x1f, 0xca, 0xba, 0xaf, 0xf8, 0xfa, 0x44, 0x0d, 0xda, 0xf2, 0xf6, 0x7a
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
      0xe8,
      0xbd,
      0x47,
      0xb0,
      0x9d,
      0xc0,
      0x45,
      0x6e,
      0x85,
      0x4c,
      0x9b,
      0x49,
      0x39,
      0xb3,
      0xfe,
      0x86
    ] => Some((
      2322,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x91, 0x3e, 0x16, 0x96, 0x6d, 0xa2, 0xc8, 0xec, 0x53, 0x99, 0xa4, 0xbf, 0x7c, 0x83, 0x66, 0x40, 0xf5, 0x75,
            0xb3, 0xfb, 0x4d, 0x88, 0x1d, 0xd4, 0xa9, 0xf2, 0x64, 0x06, 0x2b, 0x2e, 0x09, 0xa1
          ]
        },
        argument_count: 4,
        result_kind: 0,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xb1,
      0xf9,
      0xc6,
      0x2e,
      0x31,
      0x66,
      0x04,
      0xab,
      0x1c,
      0xd4,
      0xcb,
      0xc4,
      0x59,
      0x77,
      0xc0,
      0x6d
    ] => Some((
      2323,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x09, 0x6e, 0xcc, 0x8d, 0x20, 0x2e, 0x88, 0xfd, 0xb4, 0xc8, 0xfd, 0xce, 0x5a, 0x19, 0x3d, 0x91, 0x84, 0xf1,
            0xc3, 0xc6, 0x27, 0x05, 0x8d, 0x66, 0x0a, 0x54, 0x96, 0x1c, 0x70, 0xdc, 0x98, 0x9e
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
      0xa2,
      0x5b,
      0xbd,
      0xbc,
      0x8c,
      0xeb,
      0x03,
      0x88,
      0xb1,
      0xd4,
      0xcf,
      0xd5,
      0x53,
      0xac,
      0xe5,
      0x9a
    ] => Some((
      2324,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x85, 0x8d, 0xfd, 0x7f, 0xcb, 0x8a, 0xa7, 0xc5, 0x10, 0x0b, 0x93, 0x26, 0xe1, 0x65, 0x4e, 0x14, 0x04, 0x26,
            0xfc, 0xed, 0x4b, 0xf0, 0x21, 0x11, 0x61, 0xcc, 0x63, 0x0e, 0x47, 0x12, 0xc0, 0xe8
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
      0xd8,
      0x65,
      0x0b,
      0xb9,
      0xc1,
      0xd0,
      0xfe,
      0x97,
      0x82,
      0x8d,
      0xde,
      0x76,
      0x73,
      0xd5,
      0xbd,
      0xbf
    ] => Some((
      2325,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x5e, 0x07, 0x70, 0x09, 0x10, 0xce, 0x12, 0x1b, 0x6f, 0xb2, 0x4c, 0x47, 0x32, 0x2e, 0xfc, 0x39, 0xae, 0x39,
            0x72, 0x09, 0x8d, 0xe3, 0x17, 0xe1, 0x24, 0x6e, 0xc2, 0x98, 0x0f, 0xc4, 0x61, 0xdb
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
      0xfc,
      0xdf,
      0x8d,
      0xeb,
      0x15,
      0x70,
      0xaa,
      0xb2,
      0xcf,
      0x25,
      0xa8,
      0xdd,
      0x37,
      0x86,
      0xa4,
      0xcd
    ] => Some((
      2326,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2f, 0x5b, 0x91, 0xf9, 0x6b, 0xe6, 0x9a, 0xa8, 0x57, 0x40, 0x74, 0x74, 0x08, 0x84, 0xc3, 0x00, 0x15, 0x1b,
            0x41, 0xff, 0x19, 0xbb, 0xf3, 0xf3, 0xb0, 0xa3, 0x50, 0x37, 0x72, 0xde, 0x4c, 0x02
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
      0x8e,
      0x5f,
      0xeb,
      0xea,
      0x28,
      0x65,
      0x7c,
      0x62,
      0x03,
      0x8a,
      0x56,
      0x88,
      0xae,
      0x05,
      0x5e,
      0x3e
    ] => Some((
      2327,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xa4, 0x8c, 0x1a, 0x90, 0x3f, 0x52, 0x1b, 0x9a, 0xeb, 0xec, 0x36, 0x3e, 0xce, 0x10, 0x7b, 0x2e, 0x4e, 0x57,
            0xbd, 0xce, 0xff, 0x62, 0x2f, 0x22, 0x04, 0xb0, 0x22, 0x23, 0x90, 0xfc, 0xa0, 0x9d
          ]
        },
        argument_count: 2,
        result_kind: 11,
        flags: 1,
        reason: 1,
        marshal_status: AN_STATUS_UNSUPPORTED,
        reserved: 0
      }
    )),
    [
      0x1c,
      0xec,
      0x16,
      0x56,
      0x66,
      0x60,
      0x6b,
      0xf7,
      0x49,
      0xca,
      0x48,
      0xda,
      0x56,
      0xa7,
      0x25,
      0x0e
    ] => Some((
      2328,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x11, 0x1b, 0x0a, 0x88, 0x3a, 0xdd, 0x97, 0xb0, 0xc1, 0x98, 0x32, 0xfd, 0x3a, 0x20, 0x0c, 0x1a, 0x2f, 0xdb,
            0x8d, 0x78, 0xff, 0x1f, 0x1b, 0xdc, 0x8c, 0xa0, 0xd7, 0x9a, 0xce, 0x3f, 0xe1, 0x66
          ]
        },
        argument_count: 2,
        result_kind: 11,
        flags: 1,
        reason: 1,
        marshal_status: AN_STATUS_UNSUPPORTED,
        reserved: 0
      }
    )),
    [
      0xc2,
      0x33,
      0x4d,
      0xc5,
      0x39,
      0x02,
      0x71,
      0x15,
      0xb7,
      0x7c,
      0x96,
      0x5d,
      0xbf,
      0x86,
      0x88,
      0x74
    ] => Some((
      2329,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf5, 0x61, 0x23, 0x04, 0x7c, 0xc2, 0xf6, 0x62, 0x3b, 0x12, 0x20, 0xec, 0xa8, 0xf9, 0x1c, 0xd3, 0xac, 0x59,
            0xfe, 0x86, 0x03, 0x80, 0x88, 0xae, 0x7f, 0xdd, 0xa8, 0xb3, 0xdb, 0xc6, 0x15, 0x4c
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
      0xb2,
      0x8c,
      0x8e,
      0x19,
      0x95,
      0x98,
      0xef,
      0x72,
      0xbf,
      0x06,
      0xbe,
      0xb8,
      0xdf,
      0xad,
      0x00,
      0x42
    ] => Some((
      2330,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x71, 0xb2, 0xaa, 0x10, 0xad, 0x54, 0x87, 0x1d, 0x36, 0x17, 0x75, 0xe3, 0xff, 0xa1, 0x95, 0x5c, 0xe0, 0x4c,
            0xed, 0xef, 0x09, 0xfb, 0xa5, 0x60, 0x05, 0x49, 0x39, 0x7f, 0x49, 0x9a, 0x29, 0x40
          ]
        },
        argument_count: 3,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x93,
      0xd4,
      0xd0,
      0x1e,
      0xe1,
      0xa3,
      0xff,
      0x72,
      0xc3,
      0xb0,
      0xd0,
      0x83,
      0x57,
      0x9e,
      0xd1,
      0x1e
    ] => Some((
      2331,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xce, 0xe6, 0x0b, 0xca, 0x7f, 0x43, 0xfe, 0xb2, 0xfc, 0x9f, 0xd3, 0xa1, 0x92, 0x02, 0xee, 0x09, 0xbc, 0xf5,
            0xca, 0x69, 0x81, 0x2c, 0x44, 0x16, 0x3b, 0x6d, 0x99, 0x61, 0xbd, 0xf2, 0xd6, 0x80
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
      0xf5,
      0x89,
      0x9b,
      0x0a,
      0x48,
      0x1f,
      0x1e,
      0xca,
      0x90,
      0x7c,
      0x6d,
      0x1a,
      0xe6,
      0x24,
      0xde,
      0x64
    ] => Some((
      2332,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf5, 0x15, 0xd8, 0xff, 0x91, 0x16, 0x3a, 0x54, 0xf7, 0x14, 0xce, 0x45, 0x51, 0x12, 0x02, 0xbd, 0x3b, 0x5f,
            0x33, 0x7a, 0xb1, 0x74, 0xe8, 0x54, 0xb8, 0x5c, 0x62, 0x03, 0x70, 0x39, 0xb6, 0x49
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
      0xe7,
      0x40,
      0xbb,
      0x8e,
      0x6e,
      0xc6,
      0xe2,
      0x66,
      0x3e,
      0x77,
      0xe2,
      0xe0,
      0x1f,
      0x57,
      0xc0,
      0xab
    ] => Some((
      2333,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x9d, 0xc1, 0x9e, 0x82, 0x87, 0x05, 0xac, 0x6b, 0xa1, 0xf9, 0x24, 0x20, 0xc2, 0x04, 0x6f, 0xaf, 0x08, 0x25,
            0x4e, 0xc9, 0xe9, 0xf1, 0xdf, 0xd1, 0x1f, 0x56, 0x01, 0x80, 0xd8, 0xa2, 0xd4, 0x50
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
      0xe4,
      0x90,
      0x54,
      0x01,
      0xf9,
      0x47,
      0x47,
      0x19,
      0xc5,
      0x5c,
      0x3a,
      0xfe,
      0xc4,
      0x44,
      0xd1,
      0xcf
    ] => Some((
      2334,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x3a, 0x51, 0x45, 0x4c, 0x98, 0x15, 0xe8, 0xe5, 0x23, 0x77, 0x07, 0x3b, 0xba, 0x81, 0xd9, 0x9e, 0x01, 0x04,
            0x74, 0xd9, 0x74, 0x04, 0xa1, 0x26, 0x69, 0xcb, 0xd3, 0xa9, 0xc4, 0x0d, 0xf6, 0x26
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
      0xac,
      0x89,
      0xd0,
      0x23,
      0x4c,
      0xdf,
      0x48,
      0xc7,
      0x1b,
      0xe3,
      0xa1,
      0x72,
      0xd1,
      0xca,
      0x55,
      0xd3
    ] => Some((
      2335,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbc, 0x8d, 0x1a, 0xae, 0xc8, 0x35, 0x31, 0x56, 0xb7, 0xef, 0x20, 0x47, 0xd4, 0x49, 0x3d, 0xb6, 0x65, 0x76,
            0x5c, 0x9a, 0x02, 0xd5, 0x13, 0x3d, 0x66, 0x85, 0xef, 0x63, 0x5e, 0xf0, 0x61, 0x22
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
    2304 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::handle_mouse_down_873ca67d3c(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkEvent,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::atk_event_data_members::AtkMouseData
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2305 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::handle_mouse_up_5cc985de24(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkEvent,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::atk_event_data_members::AtkMouseData,
        (check(args, 2, 6, 32)?) as i32,
        (check(args, 3, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2306 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::handle_mouse_wheel_2162ccb142(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkEvent,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::atk_event_data_members::AtkMouseData
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2307 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::is_item_visible_3b7d63d9ab(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check_bool(args, 1)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2308 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::is_scroll_bar_being_dragged_6f3d220864(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    2309 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::recalculate_visible_items_64af88bd60(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2310 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::scroll_to_item_52e0c557ca(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check(args, 0, 4, 16)?) as i16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2311 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::select_item_0fbc8288ca(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2312 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::set_drag_drop_payload_data_f715dca224(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check(args, 1, 6, 32)?) as i32,
        (check(args, 2, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2313 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::set_item_count_6652369704(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check(args, 0, 4, 16)?) as i16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2314 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::set_item_disabled_state_8f35d3766d(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check_bool(args, 1)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2315 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::set_item_highlighted_state_3f5908b164(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check_bool(args, 1)?) as u8,
        (check_bool(args, 2)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2316 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::set_item_icon_32cb88d0ca(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2317 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::set_item_labels_600df466b0(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check(args, 0, 4, 16)?) as i16,
        (check(args, 1, 11, 8)?) as *mut *const core::ffi::c_char,
        (check_bool(args, 2)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2318 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::set_item_renderer_flags_d68e8aa513(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check(args, 0, 5, 32)?) as u32,
        (check_bool(args, 1)?) as u8,
        (check(args, 2, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2319 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::set_size_700694fc2b(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check(args, 0, 3, 16)?) as u16,
        (check(args, 1, 3, 16)?) as u16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2320 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::set_visible_column_count_e5ce2be61c(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check(args, 0, 4, 16)?) as i16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2321 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::set_visible_row_count_68da08c625(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check(args, 0, 4, 16)?) as i16
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2322 => {
      if args.len() != 4 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::setup_renderer_e8bd47b09d(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::component::gui::AtkComponentListItemPopulator,
        (check(args, 1, 11, 8)?) as *mut crate::native::component::gui::atk_component_list_members::ColumnNodeInfo,
        (check(args, 2, 1, 8)?) as u8,
        (check(args, 3, 5, 32)?) as u32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2323 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::toggle_dropping_disabled_b1f9c62e31(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2324 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::toggle_scroll_bar_visibility_a25bbdbc8c(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2325 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::toggle_scroll_snapping_d8650bb9c1(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context,
        (check_bool(args, 0)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2326 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentList::update_list_items_fcdf8deb15(
        receiver as *mut crate::native::component::gui::AtkComponentList,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2327 => Err(AN_STATUS_UNSUPPORTED),
    2328 => Err(AN_STATUS_UNSUPPORTED),
    2329 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentListItemRenderer::ctor_c2334dc539(
        receiver as *mut crate::native::component::gui::AtkComponentListItemRenderer,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2330 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentListItemRenderer::start_drag_drop_b28c8e1995(
        receiver as *mut crate::native::component::gui::AtkComponentListItemRenderer,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 5, 32)?) as u32,
        (check(args, 2, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2331 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentMap::ctor_93d4d01ee1(
        receiver as *mut crate::native::component::gui::AtkComponentMap,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    2332 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentMap::set_map_offset_f5899b0a48(
        receiver as *mut crate::native::component::gui::AtkComponentMap,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32),
        f32::from_bits((check(args, 1, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2333 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentMap::set_map_scale_e740bb8e6e(
        receiver as *mut crate::native::component::gui::AtkComponentMap,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2334 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentMap::set_map_size_e4905401f9(
        receiver as *mut crate::native::component::gui::AtkComponentMap,
        context,
        f32::from_bits((check(args, 0, 9, 32)?) as u32),
        f32::from_bits((check(args, 1, 9, 32)?) as u32)
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    2335 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::component::gui::AtkComponentNumericInput::ctor_ac89d0234c(
        receiver as *mut crate::native::component::gui::AtkComponentNumericInput,
        context
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
