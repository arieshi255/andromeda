use andromeda_abi::{
  ABI_MAJOR, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_UNSUPPORTED, AN_STATUS_VERSION, AnHeader, AnPluginFrameFn,
  AnPluginStartFn, AnPluginStopFn, AnStatus, field_present
};
use core::{
  ffi::c_void,
  mem::{offset_of, size_of},
  ptr
};

#[derive(Clone, Copy, Debug)]
pub(crate) struct ParsedPluginDescriptor {
  pub(crate) context: usize,
  pub(crate) start: AnPluginStartFn,
  pub(crate) frame: AnPluginFrameFn,
  pub(crate) stop: AnPluginStopFn
}

fn field_end(offset: usize, size: usize) -> Option<usize> {
  offset.checked_add(size)
}

unsafe fn read_u32(raw: *const u8, offset: usize) -> u32 {
  unsafe { ptr::read_unaligned(raw.add(offset).cast::<u32>()) }
}

unsafe fn read_context(raw: *const u8, offset: usize) -> *mut c_void {
  unsafe { ptr::read_unaligned(raw.add(offset).cast::<*mut c_void>()) }
}

unsafe fn read_start(raw: *const u8, offset: usize) -> Option<AnPluginStartFn> {
  unsafe { ptr::read_unaligned(raw.add(offset).cast::<Option<AnPluginStartFn>>()) }
}

unsafe fn read_frame(raw: *const u8, offset: usize) -> Option<AnPluginFrameFn> {
  unsafe { ptr::read_unaligned(raw.add(offset).cast::<Option<AnPluginFrameFn>>()) }
}

unsafe fn read_stop(raw: *const u8, offset: usize) -> Option<AnPluginStopFn> {
  unsafe { ptr::read_unaligned(raw.add(offset).cast::<Option<AnPluginStopFn>>()) }
}

/// Parses only complete ABI fields from caller-owned raw storage.
///
/// # Safety
/// `raw` must point to at least `available` readable bytes, or be null when
/// `available` is zero. The parser never creates a slice or reads padding.
pub(crate) unsafe fn parse_plugin_descriptor(
  raw: *const u8,
  available: u32
) -> Result<ParsedPluginDescriptor, AnStatus> {
  let header_size = size_of::<AnHeader>();
  if raw.is_null() {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  if (available as usize) < header_size {
    return Err(AN_STATUS_VERSION);
  }

  let declared = unsafe { read_u32(raw, offset_of!(AnHeader, struct_size)) };
  if (declared as usize) > available as usize || (declared as usize) < header_size {
    return Err(AN_STATUS_VERSION);
  }
  let major = unsafe { read_u32(raw, offset_of!(AnHeader, major)) };
  let minor = unsafe { read_u32(raw, offset_of!(AnHeader, minor)) };
  #[allow(clippy::absurd_extreme_comparisons)]
  if major != ABI_MAJOR || minor < andromeda_abi::ABI_MINOR {
    return Err(AN_STATUS_VERSION);
  }

  let context_offset = offset_of!(andromeda_abi::AnPluginV1, plugin_context);
  let start_offset = offset_of!(andromeda_abi::AnPluginV1, start);
  let frame_offset = offset_of!(andromeda_abi::AnPluginV1, frame);
  let stop_offset = offset_of!(andromeda_abi::AnPluginV1, stop);
  let fields = [
    (context_offset, size_of::<*mut c_void>()),
    (start_offset, size_of::<Option<AnPluginStartFn>>()),
    (frame_offset, size_of::<Option<AnPluginFrameFn>>()),
    (stop_offset, size_of::<Option<AnPluginStopFn>>())
  ];
  if fields.iter().any(|(offset, size)| {
    field_end(*offset, *size).is_none() ||
      !field_present(declared, *offset, *size) ||
      *offset + *size > available as usize
  }) {
    return Err(AN_STATUS_UNSUPPORTED);
  }

  let context = unsafe { read_context(raw, context_offset) };
  let start = unsafe { read_start(raw, start_offset) }.ok_or(AN_STATUS_INVALID_ARGUMENT)?;
  let frame = unsafe { read_frame(raw, frame_offset) }.ok_or(AN_STATUS_INVALID_ARGUMENT)?;
  let stop = unsafe { read_stop(raw, stop_offset) }.ok_or(AN_STATUS_INVALID_ARGUMENT)?;
  Ok(ParsedPluginDescriptor {
    context: context as usize,
    start,
    frame,
    stop
  })
}

#[cfg(test)]
mod tests {
  use super::*;
  use andromeda_abi::AnHostV1;
  use core::mem::MaybeUninit;

  unsafe extern "C" fn start(_: *mut c_void, _: *const AnHostV1) -> AnStatus {
    0
  }
  unsafe extern "C" fn frame(_: *mut c_void, _: u64, _: u64) -> AnStatus {
    0
  }
  unsafe extern "C" fn stop(_: *mut c_void, _: u32) -> AnStatus {
    0
  }

  #[test]
  fn parses_fieldwise_descriptor_without_reading_padding() {
    let mut output = MaybeUninit::<andromeda_abi::AnPluginV1>::uninit();
    let raw = output.as_mut_ptr().cast::<u8>();
    unsafe {
      ptr::write_unaligned(
        raw.cast::<AnHeader>(),
        AnHeader {
          struct_size: size_of::<andromeda_abi::AnPluginV1>() as u32,
          major: ABI_MAJOR,
          minor: andromeda_abi::ABI_MINOR
        }
      );
      ptr::write_unaligned(
        raw
          .add(offset_of!(andromeda_abi::AnPluginV1, plugin_context))
          .cast::<*mut c_void>(),
        0x1234usize as *mut c_void
      );
      ptr::write_unaligned(
        raw
          .add(offset_of!(andromeda_abi::AnPluginV1, start))
          .cast::<Option<AnPluginStartFn>>(),
        Some(start as AnPluginStartFn)
      );
      ptr::write_unaligned(
        raw
          .add(offset_of!(andromeda_abi::AnPluginV1, frame))
          .cast::<Option<AnPluginFrameFn>>(),
        Some(frame as AnPluginFrameFn)
      );
      ptr::write_unaligned(
        raw
          .add(offset_of!(andromeda_abi::AnPluginV1, stop))
          .cast::<Option<AnPluginStopFn>>(),
        Some(stop as AnPluginStopFn)
      );
      let descriptor = parse_plugin_descriptor(raw, size_of::<andromeda_abi::AnPluginV1>() as u32).unwrap();
      assert_eq!(descriptor.context, 0x1234);
    }
  }
}
