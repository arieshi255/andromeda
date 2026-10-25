#[repr(C, packed(1))]
struct Pack1 { prefix: u8, value: u64 }
#[repr(C, packed(2))]
struct Pack2 { prefix: u8, value: u64 }
#[repr(C, packed(4))]
struct Pack4 { prefix: u8, value: u64 }
#[repr(C)]
struct Natural { prefix: u8, value: u64 }

const _: () = assert!(core::mem::size_of::<Pack1>() == 9);
const _: () = assert!(core::mem::align_of::<Pack1>() == 1);
const _: () = assert!(core::mem::size_of::<Pack2>() == 10);
const _: () = assert!(core::mem::align_of::<Pack2>() == 2);
const _: () = assert!(core::mem::size_of::<Pack4>() == 12);
const _: () = assert!(core::mem::align_of::<Pack4>() == 4);
const _: () = assert!(core::mem::size_of::<Natural>() == 16);
const _: () = assert!(core::mem::align_of::<Natural>() == 8);

fn main() {}
