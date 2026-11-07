use super::*;

pub(super) fn metadata(binding: Binding) -> Option<(usize, Info)> {
  match binding.bytes {
    [
      0x44,
      0xac,
      0x43,
      0x6e,
      0x17,
      0x15,
      0x85,
      0xe1,
      0xe8,
      0xfd,
      0x35,
      0xec,
      0x00,
      0x2f,
      0x83,
      0xea
    ] => Some((
      1856,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x68, 0x92, 0xd1, 0xad, 0x4d, 0xbd, 0x0b, 0x27, 0xb3, 0x23, 0x60, 0x7a, 0x9b, 0x33, 0xdb, 0xaa, 0x7a, 0xba,
            0x09, 0xe8, 0xe9, 0xd2, 0x4d, 0x3d, 0x52, 0xd2, 0x4f, 0xd6, 0x32, 0x22, 0x08, 0x63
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
      0x4b,
      0x8a,
      0x71,
      0x37,
      0x14,
      0x20,
      0x12,
      0x65,
      0x33,
      0x0d,
      0x5a,
      0xa6,
      0x23,
      0x47,
      0x59,
      0x25
    ] => Some((
      1857,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xff, 0xdf, 0x97, 0x35, 0xf3, 0xe8, 0xcb, 0x90, 0x5b, 0x4e, 0x5b, 0xc5, 0x85, 0x5d, 0xd0, 0x42, 0x39, 0x03,
            0x40, 0x99, 0x25, 0x18, 0x9c, 0x80, 0x76, 0xce, 0xc3, 0xf4, 0x0b, 0xa9, 0x42, 0x90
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
      0xb3,
      0xe6,
      0x87,
      0xb2,
      0xa7,
      0x11,
      0xd5,
      0xc1,
      0x31,
      0x7e,
      0xbe,
      0x56,
      0x9c,
      0xa5,
      0x4d,
      0xf3
    ] => Some((
      1858,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x68, 0xfa, 0xfa, 0x31, 0xce, 0xe1, 0xd7, 0x5d, 0xb8, 0x61, 0x0c, 0xd6, 0x6d, 0x69, 0x43, 0x22, 0x0a, 0x3a,
            0xeb, 0xa5, 0xd2, 0xff, 0xcd, 0xe9, 0x23, 0x5a, 0x51, 0xff, 0x23, 0x6d, 0x7c, 0xe2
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
      0xce,
      0x39,
      0xf9,
      0x4c,
      0x75,
      0xc1,
      0x88,
      0x15,
      0x07,
      0xca,
      0xe8,
      0x28,
      0xf6,
      0xef,
      0xf1,
      0xc3
    ] => Some((
      1859,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xfc, 0x14, 0x77, 0xbf, 0x24, 0x2e, 0x6b, 0xbd, 0x81, 0xa6, 0x5a, 0x4f, 0x8b, 0xf9, 0x1d, 0x66, 0x66, 0x0e,
            0xbf, 0x3b, 0xae, 0x3a, 0x8f, 0x4f, 0x74, 0x66, 0x0a, 0x21, 0x99, 0xb5, 0xe9, 0x64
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
      0xff,
      0x1c,
      0xb7,
      0x8e,
      0x89,
      0x4f,
      0x0a,
      0x41,
      0x74,
      0xca,
      0x29,
      0x04,
      0xc3,
      0x45,
      0x23,
      0x7c
    ] => Some((
      1860,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x07, 0x68, 0x8f, 0x97, 0xc4, 0xc6, 0x9e, 0xa1, 0x55, 0xfc, 0x90, 0x16, 0x92, 0xcd, 0xf0, 0xe4, 0xd5, 0x84,
            0x5c, 0x10, 0x3a, 0xf4, 0xf0, 0x26, 0x55, 0x25, 0xa1, 0x39, 0x2b, 0xdd, 0x22, 0xa7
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
      0x5a,
      0xe7,
      0x3b,
      0xa1,
      0xa6,
      0x4b,
      0x1c,
      0xc5,
      0x8c,
      0x82,
      0x65,
      0x71,
      0xbe,
      0xbe,
      0x40,
      0x55
    ] => Some((
      1861,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xda, 0x57, 0x57, 0x56, 0xf6, 0xdf, 0x62, 0x4d, 0x38, 0x2d, 0x61, 0x27, 0xf8, 0x86, 0x4d, 0x47, 0xac, 0x08,
            0x61, 0x9a, 0x8d, 0x53, 0x00, 0x30, 0xf8, 0x2f, 0x6c, 0x20, 0x9b, 0x81, 0x16, 0x49
          ]
        },
        argument_count: 0,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x23,
      0xf1,
      0x7b,
      0x92,
      0x8a,
      0x84,
      0x64,
      0xcf,
      0x90,
      0x35,
      0xc2,
      0xfa,
      0xf9,
      0x4c,
      0x52,
      0x95
    ] => Some((
      1862,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xf1, 0x42, 0xa2, 0x27, 0x87, 0xdd, 0xf6, 0xa3, 0x88, 0x1c, 0x15, 0x0e, 0x13, 0x16, 0xd9, 0xc7, 0x5d, 0x85,
            0xb2, 0xf4, 0x91, 0x20, 0xb4, 0x3e, 0x18, 0x20, 0xbf, 0xbc, 0x23, 0xac, 0x54, 0xad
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
      0x59,
      0xff,
      0x7d,
      0x92,
      0x65,
      0xa2,
      0xe4,
      0x21,
      0xc8,
      0x2c,
      0x96,
      0xfd,
      0x5d,
      0x22,
      0xac,
      0x03
    ] => Some((
      1863,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x22, 0xb5, 0x8b, 0x30, 0xf2, 0x11, 0x43, 0xb2, 0x8d, 0x8a, 0x03, 0x63, 0x3d, 0xee, 0x02, 0x44, 0xe1, 0xfb,
            0x62, 0x63, 0x46, 0x4d, 0xfa, 0x69, 0x36, 0x0b, 0xcb, 0xd0, 0x47, 0x10, 0x0b, 0xba
          ]
        },
        argument_count: 2,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x9d,
      0xb4,
      0x2a,
      0x74,
      0x32,
      0x0d,
      0x8a,
      0x50,
      0x97,
      0xf2,
      0xcd,
      0x6f,
      0xd1,
      0x89,
      0x27,
      0x70
    ] => Some((
      1864,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x84, 0x53, 0x41, 0x6e, 0x5e, 0xb9, 0x0c, 0x6e, 0xab, 0x84, 0x1c, 0x7d, 0x3f, 0xe9, 0xd5, 0x85, 0x9f, 0x14,
            0xbf, 0xa9, 0x84, 0xf6, 0xdb, 0xfd, 0x2f, 0xf2, 0xc0, 0x38, 0x79, 0x72, 0x36, 0x6d
          ]
        },
        argument_count: 2,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xde,
      0x3c,
      0x20,
      0xbe,
      0xa2,
      0x4c,
      0x8b,
      0xb4,
      0x5f,
      0x0d,
      0x1a,
      0x3b,
      0xb4,
      0xd0,
      0x6e,
      0x2d
    ] => Some((
      1865,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xbd, 0x56, 0xa1, 0xff, 0xce, 0x2c, 0xe9, 0xbf, 0x0b, 0xd6, 0xf6, 0x02, 0xb7, 0x76, 0x2b, 0x91, 0x56, 0x72,
            0x23, 0xed, 0xb2, 0x47, 0x78, 0xd4, 0x9e, 0x91, 0x87, 0xed, 0x26, 0x17, 0x5d, 0x8d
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
      0x2b,
      0xe3,
      0x16,
      0x9f,
      0x6c,
      0x20,
      0xfb,
      0xc5,
      0x2f,
      0x56,
      0x39,
      0xd8,
      0xe3,
      0x5f,
      0x17,
      0xa8
    ] => Some((
      1866,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x6c, 0x80, 0x14, 0xf5, 0x23, 0x23, 0xc1, 0x80, 0x18, 0x29, 0xf5, 0x94, 0xd8, 0xc9, 0x99, 0xba, 0x9c, 0xa1,
            0x12, 0xd9, 0xfa, 0x5e, 0x82, 0x7b, 0x1b, 0x87, 0x45, 0x6c, 0xc2, 0xf2, 0x15, 0x3d
          ]
        },
        argument_count: 0,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x8d,
      0x68,
      0x1c,
      0x28,
      0xba,
      0xec,
      0x84,
      0x09,
      0xc8,
      0x72,
      0xd0,
      0x61,
      0xef,
      0x2e,
      0xce,
      0xcd
    ] => Some((
      1867,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xeb, 0x8a, 0x7d, 0x6a, 0xd9, 0x9b, 0x0d, 0x8b, 0x4a, 0x2e, 0xa6, 0x05, 0x7b, 0x31, 0x25, 0xe7, 0xf8, 0xed,
            0x1f, 0x43, 0x6a, 0xf9, 0x2e, 0x29, 0xa8, 0xcb, 0x12, 0x4a, 0x69, 0xc7, 0xec, 0xa0
          ]
        },
        argument_count: 1,
        result_kind: 2,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0xa5,
      0xb2,
      0x64,
      0xa8,
      0x98,
      0x19,
      0xce,
      0x0c,
      0x1d,
      0x36,
      0x8a,
      0xb6,
      0xd8,
      0x41,
      0xc0,
      0x84
    ] => Some((
      1868,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x10, 0x2b, 0x3b, 0x2e, 0x34, 0x1c, 0x6f, 0xa2, 0xc3, 0x46, 0x35, 0xda, 0xe4, 0xd0, 0xbe, 0xc4, 0xda, 0x14,
            0x25, 0x97, 0x4c, 0xdd, 0xd6, 0x66, 0x0b, 0x12, 0x2a, 0xf9, 0x26, 0x57, 0xbc, 0x7a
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
      0xf7,
      0x6b,
      0xe1,
      0x46,
      0x67,
      0x33,
      0x91,
      0x16,
      0x4b,
      0xc1,
      0xfc,
      0xc4,
      0x15,
      0xf4,
      0x9f,
      0xcb
    ] => Some((
      1869,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8a, 0xe7, 0x2a, 0x4a, 0x9a, 0xff, 0xc9, 0x2e, 0x8b, 0xb0, 0xa8, 0x79, 0x88, 0xba, 0xcc, 0x75, 0x13, 0x97,
            0x79, 0x62, 0x6e, 0xd0, 0x26, 0x38, 0x55, 0x62, 0xb5, 0x63, 0xb3, 0x5a, 0x28, 0x6e
          ]
        },
        argument_count: 1,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x54,
      0x04,
      0x51,
      0x30,
      0xaf,
      0x26,
      0xb2,
      0x1a,
      0xf1,
      0x8f,
      0x15,
      0xb6,
      0xde,
      0xfe,
      0x85,
      0x15
    ] => Some((
      1870,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x98, 0xa7, 0xf2, 0x8c, 0x9b, 0x61, 0xd3, 0xf1, 0x39, 0x48, 0x17, 0x68, 0x37, 0xd4, 0xec, 0x90, 0x17, 0xd3,
            0x07, 0xe1, 0xac, 0x85, 0x53, 0xdc, 0x5a, 0x99, 0xb2, 0xa9, 0xc3, 0xd9, 0x2b, 0x4b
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
      0x8f,
      0xae,
      0xa9,
      0x06,
      0x9a,
      0x50,
      0xd0,
      0x34,
      0x77,
      0xbe,
      0xc3,
      0x44,
      0x54,
      0xde,
      0xb1,
      0x2b
    ] => Some((
      1871,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x59, 0xa9, 0x54, 0xb2, 0xcf, 0xaa, 0x97, 0xf5, 0xc2, 0x5d, 0x2d, 0x21, 0x59, 0x74, 0xcc, 0x40, 0xad, 0x11,
            0xe1, 0x99, 0x12, 0x1a, 0xb6, 0x7a, 0xc0, 0x90, 0x6c, 0x7e, 0x29, 0xc1, 0xe1, 0x25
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
      0xb4,
      0x6e,
      0xba,
      0x97,
      0x51,
      0x15,
      0x4c,
      0xa6,
      0x71,
      0x3b,
      0x20,
      0xae,
      0x5f,
      0xa3,
      0xf2,
      0xa8
    ] => Some((
      1872,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x10, 0xba, 0x22, 0x04, 0x1a, 0xa7, 0x02, 0x33, 0xc4, 0x58, 0x63, 0xf5, 0x3f, 0xf8, 0xed, 0x80, 0xf9, 0x9c,
            0xa4, 0xa5, 0x18, 0xa1, 0xaa, 0x1e, 0xbf, 0xea, 0x18, 0x08, 0x8c, 0xd2, 0x53, 0xe3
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
      0xae,
      0x88,
      0x15,
      0x23,
      0x07,
      0x70,
      0xe0,
      0x7c,
      0x28,
      0x7a,
      0x15,
      0xb9,
      0xdf,
      0xd3,
      0xbb,
      0xb3
    ] => Some((
      1873,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1a, 0xd4, 0x83, 0xf6, 0xb5, 0xbe, 0xe8, 0x00, 0x03, 0xf6, 0x76, 0xb7, 0xc2, 0xa3, 0x5a, 0x18, 0xb7, 0x6c,
            0xd3, 0x6e, 0xc9, 0xd7, 0x9b, 0xe4, 0x24, 0x52, 0x35, 0xe1, 0x7f, 0xbb, 0xb9, 0x39
          ]
        },
        argument_count: 3,
        result_kind: 1,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x6d,
      0x3a,
      0x5e,
      0xd6,
      0x89,
      0x41,
      0xe0,
      0xa6,
      0xdb,
      0x40,
      0xe1,
      0xb1,
      0x2b,
      0xaa,
      0xaf,
      0x41
    ] => Some((
      1874,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x2e, 0xb8, 0x42, 0x66, 0xb7, 0x91, 0xbd, 0x2a, 0x76, 0x0c, 0x63, 0x0f, 0xe5, 0x9d, 0xc4, 0xf3, 0x8d, 0x1a,
            0x42, 0x56, 0x9f, 0x9d, 0xa9, 0x6b, 0xda, 0x19, 0xaa, 0xe2, 0xbc, 0x04, 0xed, 0xa4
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
      0x95,
      0x73,
      0x7d,
      0x89,
      0xbe,
      0xd5,
      0x23,
      0xb2,
      0x42,
      0xa5,
      0x60,
      0x46,
      0xfc,
      0xa7,
      0xb4,
      0x96
    ] => Some((
      1875,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x14, 0x44, 0xdc, 0x47, 0x29, 0xd1, 0x2a, 0x24, 0x03, 0x83, 0xdb, 0x40, 0x5d, 0x5a, 0x5b, 0xf5, 0xf2, 0x90,
            0x56, 0x07, 0x8a, 0x0a, 0x58, 0x61, 0xa6, 0x1f, 0x6d, 0xd4, 0x5a, 0xda, 0xf1, 0xf1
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
      0x7c,
      0x36,
      0x61,
      0x1d,
      0xed,
      0x73,
      0xa1,
      0x00,
      0xe3,
      0xac,
      0x3b,
      0x3b,
      0x9e,
      0xad,
      0x3d,
      0xa4
    ] => Some((
      1876,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x1c, 0xff, 0x30, 0x51, 0xae, 0xf0, 0x89, 0xbb, 0x57, 0x2e, 0x26, 0xd5, 0xfe, 0x9e, 0x6a, 0x92, 0x80, 0x3b,
            0x68, 0xbf, 0xf5, 0x03, 0xdb, 0x92, 0x61, 0x52, 0x8f, 0x12, 0x99, 0x1f, 0x04, 0x5e
          ]
        },
        argument_count: 2,
        result_kind: 6,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x3d,
      0xb4,
      0x0a,
      0xab,
      0x2f,
      0xdf,
      0x86,
      0x69,
      0x4e,
      0x5e,
      0x5b,
      0x5f,
      0xa2,
      0xe5,
      0x3e,
      0xd2
    ] => Some((
      1877,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xcd, 0x66, 0x3c, 0x4b, 0x87, 0xd0, 0xe5, 0x10, 0x2c, 0xa5, 0x99, 0xcf, 0x98, 0xa7, 0xc2, 0x8f, 0x7d, 0x48,
            0x8a, 0x24, 0xae, 0x94, 0xce, 0x08, 0x11, 0x63, 0xc8, 0x65, 0xea, 0xe4, 0xb9, 0x78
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
      0xf7,
      0x81,
      0x84,
      0x89,
      0x64,
      0x28,
      0x61,
      0xfb,
      0x49,
      0xd8,
      0x4f,
      0xae,
      0x4a,
      0xa8,
      0xc9,
      0x44
    ] => Some((
      1878,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x58, 0xc5, 0x15, 0x8e, 0x7b, 0x76, 0x9a, 0xb9, 0x96, 0x50, 0x50, 0x13, 0x88, 0x36, 0xc3, 0x53, 0xe1, 0xd8,
            0x67, 0x0d, 0xbe, 0x56, 0x06, 0x5d, 0x7a, 0x35, 0x8f, 0x15, 0xe4, 0xa7, 0x70, 0x39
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
      0xe1,
      0xcf,
      0x34,
      0xb8,
      0x39,
      0x53,
      0x0e,
      0xcb,
      0xd4,
      0xe8,
      0x74,
      0x6f,
      0xb2,
      0x5c,
      0x3b,
      0xca
    ] => Some((
      1879,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x51, 0x5e, 0xcd, 0xc6, 0x6f, 0xe1, 0x97, 0x56, 0xde, 0xad, 0xa3, 0xea, 0xef, 0x63, 0xd2, 0xc0, 0x2f, 0xee,
            0x94, 0x52, 0xdb, 0x97, 0x27, 0x5a, 0xba, 0x10, 0x42, 0xf6, 0xd8, 0xd8, 0xa8, 0x84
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
      0x1c,
      0x6d,
      0xef,
      0x72,
      0x14,
      0x00,
      0x47,
      0xcb,
      0x6a,
      0xb8,
      0xc1,
      0x0c,
      0xe2,
      0xe5,
      0x3c,
      0x1b
    ] => Some((
      1880,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0xd8, 0xe5, 0x21, 0x54, 0xd3, 0x2a, 0x2e, 0x1f, 0xe1, 0x70, 0x1a, 0x85, 0xa2, 0xec, 0x9d, 0xd8, 0xb7, 0xae,
            0xb7, 0x41, 0x79, 0x8a, 0x6e, 0xe7, 0x0c, 0x80, 0x83, 0xbd, 0x42, 0xa6, 0x62, 0x8a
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
      0x31,
      0xb4,
      0xfb,
      0x14,
      0xb0,
      0x95,
      0xa9,
      0x57,
      0x62,
      0x67,
      0x2b,
      0x95,
      0xa2,
      0x16,
      0x25,
      0xe8
    ] => Some((
      1881,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x10, 0xab, 0x2e, 0x39, 0x8d, 0xa7, 0xea, 0x0f, 0x39, 0x0a, 0x06, 0xb8, 0xc8, 0x84, 0x0b, 0xff, 0xc2, 0x55,
            0x9e, 0x79, 0x0f, 0x61, 0x9a, 0xcc, 0xcd, 0x37, 0x0a, 0xbb, 0xb6, 0xba, 0x87, 0xe1
          ]
        },
        argument_count: 1,
        result_kind: 11,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x38,
      0xa3,
      0x3f,
      0x72,
      0x63,
      0xd1,
      0xaf,
      0x8f,
      0xff,
      0xcf,
      0xc7,
      0x07,
      0xa9,
      0x39,
      0xc8,
      0x45
    ] => Some((
      1882,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x23, 0xa2, 0xad, 0x2a, 0x56, 0x8f, 0x63, 0xd6, 0x97, 0xdd, 0x3e, 0x08, 0xc3, 0xa6, 0x08, 0xcd, 0x33, 0xe9,
            0x8d, 0x39, 0x4a, 0x44, 0xb7, 0x01, 0x9a, 0x56, 0x4e, 0x86, 0xe8, 0x93, 0xa9, 0x0e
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
      0x54,
      0xfb,
      0xb8,
      0xae,
      0xc2,
      0xde,
      0x68,
      0xd3,
      0xda,
      0x8c,
      0x57,
      0x9d,
      0x51,
      0x81,
      0x4a,
      0x55
    ] => Some((
      1883,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x93, 0xef, 0x9d, 0xcc, 0x0e, 0x39, 0x9e, 0xfa, 0x42, 0xee, 0x70, 0xe5, 0x0d, 0x23, 0x1a, 0x5e, 0x36, 0xfa,
            0xbb, 0x9e, 0x6f, 0xfb, 0x5b, 0xbf, 0x35, 0x9e, 0x3a, 0xaa, 0x2e, 0x19, 0x08, 0xc9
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
      0x01,
      0xca,
      0xe6,
      0x8b,
      0x20,
      0x88,
      0xbc,
      0x68,
      0xc5,
      0x0f,
      0x2d,
      0x0c,
      0x2c,
      0x1c,
      0x29,
      0x95
    ] => Some((
      1884,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x8e, 0xbe, 0x9b, 0xbe, 0x98, 0x21, 0x94, 0x8e, 0xe3, 0x0b, 0x40, 0x0e, 0x59, 0x07, 0x28, 0x6c, 0xc2, 0x6d,
            0xf6, 0x4e, 0x6a, 0x3f, 0x43, 0xb1, 0x11, 0x7e, 0xe7, 0x91, 0x4a, 0xc9, 0x5b, 0x84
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
      0x19,
      0x3c,
      0x14,
      0xa4,
      0x41,
      0x62,
      0xae,
      0x0f,
      0x84,
      0x66,
      0xa2,
      0xa2,
      0x7a,
      0xf0,
      0x54,
      0xaf
    ] => Some((
      1885,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x42, 0x8c, 0x59, 0x61, 0x1a, 0xb3, 0xad, 0xea, 0xe5, 0xdb, 0x7e, 0x06, 0x0c, 0xca, 0xf6, 0xe4, 0xb5, 0x2e,
            0xd1, 0x8a, 0x6a, 0xd5, 0x26, 0x57, 0xf0, 0xc8, 0x2e, 0xff, 0x62, 0xa9, 0x7d, 0x0e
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
      0x64,
      0xf4,
      0x49,
      0x09,
      0x54,
      0xdb,
      0xfc,
      0xf3,
      0x6c,
      0x59,
      0x6f,
      0x78,
      0x26,
      0x40,
      0xb8,
      0x0c
    ] => Some((
      1886,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x42, 0xda, 0x9c, 0xc3, 0x02, 0x14, 0x9d, 0x47, 0xa2, 0x93, 0x73, 0xe5, 0x9d, 0x9b, 0xd9, 0x4d, 0x5c, 0x9c,
            0xe1, 0x04, 0xa6, 0xcf, 0x58, 0xa6, 0x57, 0xd4, 0x95, 0x58, 0x8e, 0xf3, 0x16, 0xc0
          ]
        },
        argument_count: 0,
        result_kind: 5,
        flags: 0,
        reason: 0,
        marshal_status: andromeda_abi::AN_OK,
        reserved: 0
      }
    )),
    [
      0x5d,
      0x9d,
      0xe4,
      0xf9,
      0x63,
      0x11,
      0x12,
      0x88,
      0x5e,
      0x33,
      0x5c,
      0xf0,
      0x05,
      0x52,
      0x52,
      0x74
    ] => Some((
      1887,
      Info {
        header: andromeda_abi::AnHeader {
          struct_size: core::mem::size_of::<Info>() as u32,
          major: andromeda_abi::ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        },
        binding,
        wire_contract: AnNativeHash {
          bytes: [
            0x50, 0xf9, 0xa3, 0xd9, 0xe4, 0x73, 0x3b, 0x69, 0x81, 0xd3, 0xc7, 0x67, 0xcb, 0xba, 0xc4, 0x83, 0x9d, 0xed,
            0xc8, 0x6a, 0x16, 0x07, 0xa3, 0x1a, 0xd5, 0x64, 0x28, 0x3b, 0xe1, 0x7b, 0x31, 0x1a
          ]
        },
        argument_count: 2,
        result_kind: 6,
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
    1856 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::MountListModule::add_to_unseen_mounts_44ac436e17(
        receiver as *mut crate::native::client::ui::misc::MountListModule,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1857 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::MountListModule::remove_from_favorites_4b8a713714(
        receiver as *mut crate::native::client::ui::misc::MountListModule,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1858 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::MountListModule::remove_from_unseen_mounts_b3e687b2a7(
        receiver as *mut crate::native::client::ui::misc::MountListModule,
        context,
        (check(args, 0, 3, 16)?) as u16
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1859 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::PronounModule::process_string_ce39f94c75(
        receiver as *mut crate::native::client::ui::misc::PronounModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String,
        (check_bool(args, 1)?) as u8,
        (check(args, 2, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1860 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RaptureGearsetModule::create_gearset_internal_ff1cb78e89(
        receiver as *mut crate::native::client::ui::misc::RaptureGearsetModule,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1861 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RaptureGearsetModule::create_gearset_5ae73ba1a6(
        receiver as *mut crate::native::client::ui::misc::RaptureGearsetModule,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1862 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RaptureGearsetModule::delete_gearset_23f17b928a(
        receiver as *mut crate::native::client::ui::misc::RaptureGearsetModule,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1863 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RaptureGearsetModule::equip_gearset_59ff7d9265(
        receiver as *mut crate::native::client::ui::misc::RaptureGearsetModule,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1864 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RaptureGearsetModule::equip_gearset_internal_9db42a7432(
        receiver as *mut crate::native::client::ui::misc::RaptureGearsetModule,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1865 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RaptureGearsetModule::find_gearset_id_by_name_de3c20bea2(
        receiver as *mut crate::native::client::ui::misc::RaptureGearsetModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::system::string::Utf8String
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1866 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RaptureGearsetModule::first_empty_gearset_slot_2be3169f6c(
        receiver as *mut crate::native::client::ui::misc::RaptureGearsetModule,
        context
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1867 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RaptureGearsetModule::get_banner_index_8d681c28ba(
        receiver as *mut crate::native::client::ui::misc::RaptureGearsetModule,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(2, result as u64))
      .map_err(status)
    }
    1868 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RaptureGearsetModule::get_class_job_icon_for_gearset_a5b264a898(
        receiver as *mut crate::native::client::ui::misc::RaptureGearsetModule,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1869 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RaptureGearsetModule::get_gearset_f76be14667(
        receiver as *mut crate::native::client::ui::misc::RaptureGearsetModule,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1870 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RaptureGearsetModule::has_linked_banner_54045130af(
        receiver as *mut crate::native::client::ui::misc::RaptureGearsetModule,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1871 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RaptureGearsetModule::has_linked_banner_by_enabled_index_8faea9069a(
        receiver as *mut crate::native::client::ui::misc::RaptureGearsetModule,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1872 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RaptureGearsetModule::has_linked_glamour_plate_b46eba9751(
        receiver as *mut crate::native::client::ui::misc::RaptureGearsetModule,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1873 => {
      if args.len() != 3 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RaptureGearsetModule::is_item_registered_to_gearset_ae88152307(
        receiver as *mut crate::native::client::ui::misc::RaptureGearsetModule,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::game::InventoryItem,
        (check(args, 1, 11, 8)?) as *mut core::ffi::c_void,
        (check(args, 2, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1874 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RaptureGearsetModule::is_valid_gearset_6d3a5ed689(
        receiver as *mut crate::native::client::ui::misc::RaptureGearsetModule,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1875 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RaptureGearsetModule::link_glamour_plate_95737d89be(
        receiver as *mut crate::native::client::ui::misc::RaptureGearsetModule,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 1, 8)?) as u8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1876 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RaptureGearsetModule::reassign_gearset_id_7c36611ded(
        receiver as *mut crate::native::client::ui::misc::RaptureGearsetModule,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 6, 32)?) as i32
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1877 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RaptureGearsetModule::rename_gearset_3db40aab2f(
        receiver as *mut crate::native::client::ui::misc::RaptureGearsetModule,
        context,
        (check(args, 0, 6, 32)?) as i32,
        (check(args, 1, 11, 8)?) as *mut crate::native::client::system::string::Utf8String
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1878 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RaptureGearsetModule::resolve_id_from_enabled_index_f781848964(
        receiver as *mut crate::native::client::ui::misc::RaptureGearsetModule,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1879 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RaptureGearsetModule::set_banner_index_e1cf34b839(
        receiver as *mut crate::native::client::ui::misc::RaptureGearsetModule,
        context,
        (check(args, 0, 1, 8)?) as u8,
        (check(args, 1, 2, 8)?) as i8
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1880 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::RaptureGearsetModule::update_gearset_1c6def7214(
        receiver as *mut crate::native::client::ui::misc::RaptureGearsetModule,
        context,
        (check(args, 0, 6, 32)?) as i32
      )
      .map(|result| value(6, result as u64))
      .map_err(status)
    }
    1881 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::rapture_hotbar_module_members::ClearCallback::dtor_31b4fb14b0(
        receiver as *mut crate::native::client::ui::misc::rapture_hotbar_module_members::ClearCallback,
        context,
        (check(args, 0, 1, 8)?) as u8
      )
      .map(|result| value(VALUE_ADDRESS, result as u64))
      .map_err(status)
    }
    1882 => {
      if args.len() != 1 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::rapture_hotbar_module_members::ClearCallback::reset_all_hotbars_38a33f7263(
        receiver as *mut crate::native::client::ui::misc::rapture_hotbar_module_members::ClearCallback,
        context,
        (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::misc::RaptureHotbarModule
      )
      .map(|result| result as u64)
      .map_err(status)
      .and_then(bool_result)
    }
    1883 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::rapture_hotbar_module_members::ClearCallback::reset_pv_e_hotbars_for_class_54fbb8aec2(receiver as *mut crate::native::client::ui::misc::rapture_hotbar_module_members::ClearCallback, context, (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::misc::RaptureHotbarModule, (check(args, 1, 5, 32)?) as u32).map(|result| result as u64).map_err(status).and_then(bool_result)
    }
    1884 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::rapture_hotbar_module_members::ClearCallback::reset_pv_p_hotbars_for_class_01cae68b20(receiver as *mut crate::native::client::ui::misc::rapture_hotbar_module_members::ClearCallback, context, (check(args, 0, 11, 8)?) as *mut crate::native::client::ui::misc::RaptureHotbarModule, (check(args, 1, 5, 32)?) as u32).map(|result| value(1, result as u64)).map_err(status)
    }
    1885 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot::clear_193c14a441(
        receiver as *mut crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot,
        context
      )
      .map(|_| value(VALUE_VOID, 0))
      .map_err(status)
    }
    1886 => {
      if args.len() != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot::get_apparent_icon_recast_charges_64f4490954(receiver as *mut crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot, context).map(|result| value(5, result as u64)).map_err(status)
    }
    1887 => {
      if args.len() != 2 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
      crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot::get_slot_action_cooldown_percentage_5d9de4f963(receiver as *mut crate::native::client::ui::misc::rapture_hotbar_module_members::HotbarSlot, context, (check(args, 0, 11, 8)?) as *mut i32, (check(args, 1, 6, 32)?) as i32).map(|result| value(6, result as u64)).map_err(status)
    }
    _ => Err(AN_STATUS_NOT_FOUND)
  }
}
