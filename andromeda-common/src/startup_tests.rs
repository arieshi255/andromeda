use super::*;
use std::cell::Cell;

fn request() -> Request {
  Request::new(StartupConfig::default(), GATE_COMPLETE | PLAN_NOT_APPLICABLE)
}

fn invoke(request: &Request, capacity: u32, ready: bool) -> (u32, Acknowledgement, bool) {
  let called = Cell::new(false);
  let mut ack = Acknowledgement::default();
  let status = unsafe {
    receive(
      request,
      capacity,
      &mut ack,
      size_of::<Acknowledgement>() as u32,
      |_, _| {
        called.set(true);
        ready
      }
    )
  };
  (status, ack, called.get())
}

#[test]
fn startup_layout_is_x64_c() {
  assert_eq!(size_of::<Request>(), 48);
  assert_eq!(std::mem::offset_of!(Request, process_name), 16);
  assert_eq!(std::mem::offset_of!(Request, version), 32);
  assert_eq!(size_of::<Acknowledgement>(), 20);
}

#[test]
fn startup_sizes_and_versions_reject_before_initialization() {
  for capacity in [0, 11, 12, 32, 47] {
    assert_eq!(invoke(&request(), capacity, true).0, INVALID);
    assert!(!invoke(&request(), capacity, true).2);
  }
  for size in [0, 12, 32, 47, 49, u32::MAX] {
    let mut request = request();
    request.header.struct_size = size;
    assert_eq!(invoke(&request, 48, true).0, INVALID);
    assert!(!invoke(&request, 48, true).2);
  }
  for (major, minor) in [(0, 0), (2, 0), (1, 1), (1, u32::MAX)] {
    let mut request = request();
    request.header.major = major;
    request.header.minor = minor;
    let (status, ack, called) = invoke(&request, 48, true);
    assert_eq!(status, UNSUPPORTED);
    assert_eq!(ack.payload_results, 0);
    assert!(!called);
  }
}

#[test]
fn startup_larger_same_version_prefix_preserves_output_tail() {
  #[repr(C)]
  struct Extended {
    request: Request,
    tail: u64
  }
  #[repr(C)]
  struct Output {
    ack: Acknowledgement,
    tail: u32
  }
  let mut input = Extended {
    request: request(),
    tail: u64::MAX
  };
  input.request.header.struct_size = size_of::<Extended>() as u32;
  let mut output = Output {
    ack: Acknowledgement::default(),
    tail: 0xabcdef12
  };
  assert_eq!(
    unsafe {
      receive(
        &input.request,
        size_of::<Extended>() as u32,
        &mut output.ack,
        size_of::<Output>() as u32,
        |name, version| name.is_empty() && version.is_empty()
      )
    },
    OK
  );
  assert!(output.ack.accepts(&input.request));
  assert_eq!(output.tail, 0xabcdef12);
}

#[test]
fn startup_spans_validate_both_fields_before_callback() {
  let invalid_utf8 = [0xff];
  for span in [
    StartupStr {
      ptr: std::ptr::null(),
      len: 1
    },
    StartupStr {
      ptr: invalid_utf8.as_ptr(),
      len: 1
    },
    StartupStr {
      ptr: std::ptr::null(),
      len: usize::MAX
    }
  ] {
    for second in [false, true] {
      let mut request = request();
      if second {
        request.version = span;
      } else {
        request.process_name = span;
      }
      let (status, _, called) = invoke(&request, 48, true);
      assert_eq!(status, INVALID);
      assert!(!called);
    }
  }
  let mut request = request();
  request.process_name = StartupStr {
    ptr: invalid_utf8.as_ptr(),
    len: 0
  };
  assert_eq!(invoke(&request, 48, true).0, OK);
}

#[test]
fn startup_copies_borrowed_utf8_and_reports_failure() {
  let name = String::from("host-λ.exe");
  let mut request = request();
  request.process_name = StartupStr {
    ptr: name.as_ptr(),
    len: name.len()
  };
  let mut ack = Acknowledgement::default();
  let mut retained = None;
  assert_eq!(
    unsafe {
      receive(&request, 48, &mut ack, 20, |owned, _| {
        retained = Some(owned);
        false
      })
    },
    FAILED
  );
  drop(name);
  assert_eq!(retained.unwrap(), "host-λ.exe");
  assert_eq!(ack.payload_results, STRINGS_COPIED);
  assert!(!ack.accepts(&request));
}

#[test]
fn startup_null_and_short_output_do_not_initialize_or_overwrite() {
  let mut ack = Acknowledgement {
    payload_results: 99,
    ..Default::default()
  };
  for capacity in [0, 19] {
    assert_eq!(
      unsafe { receive(&request(), 48, &mut ack, capacity, |_, _| panic!("called")) },
      INVALID
    );
    assert_eq!(ack.payload_results, 99);
  }
  assert_eq!(
    unsafe { receive(&request(), 48, std::ptr::null_mut(), 20, |_, _| panic!("called")) },
    INVALID
  );
  assert_eq!(
    unsafe { receive(std::ptr::null(), 48, &mut ack, 20, |_, _| panic!("called")) },
    INVALID
  );
  assert_eq!(ack.payload_results, 0);
}

#[test]
fn startup_gate_bits_and_acknowledgement_are_exact() {
  for bits in 0..16 {
    let mut request = request();
    request.bootstrap_results = bits;
    let (status, mut ack, called) = invoke(&request, 48, true);
    if bits == 3 || bits == 5 {
      assert_eq!(status, OK);
      assert!(called && ack.accepts(&request));
      ack.bootstrap_results ^= 6;
      assert!(!ack.accepts(&request));
    } else {
      assert_eq!(status, INVALID);
      assert!(!called);
    }
  }
  let request = request();
  let (_, ack, _) = invoke(&request, 48, true);
  for field in 0..5 {
    let mut bad = ack;
    match field {
      0 => bad.struct_size += 1,
      1 => bad.major += 1,
      2 => bad.minor += 1,
      3 => bad.bootstrap_results = 0,
      _ => bad.payload_results |= 4
    }
    assert!(!bad.accepts(&request));
  }
}
