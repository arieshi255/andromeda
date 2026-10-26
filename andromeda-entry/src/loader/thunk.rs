use std::mem::{offset_of, size_of};

// This is the fixed-width state exchanged with the suspended target.  Pointers
// are target-process addresses, never addresses from the controller.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct Context {
  pub(crate) magic: u32,
  pub(crate) version: u32,
  pub(crate) size: u32,
  pub(crate) control: u32,
  pub(crate) at_entry: u32,
  pub(crate) init_result: u32,
  pub(crate) query_result: u32,
  pub(crate) _reserved: u32,
  pub(crate) module: u64,
  pub(crate) load_library_w: u64,
  pub(crate) get_proc_address: u64,
  pub(crate) set_event: u64,
  pub(crate) wait_for_single_object: u64,
  pub(crate) completion_event: u64,
  pub(crate) release_event: u64,
  pub(crate) entry: u64,
  pub(crate) path: u64,
  pub(crate) initialize_name: u64,
  pub(crate) query_name: u64,
  pub(crate) xsave_mask: u64,
  pub(crate) xsave: u64,
  pub(crate) status: [u32; 4],
  pub(crate) completion_signal_result: u32,
  pub(crate) release_wait_result: u32,
  // rax, rbx, rcx, rdx, rsp, rbp, rsi, rdi, r8..r15
  pub(crate) gpr: [u64; 16],
  pub(crate) rflags: u64
}

pub(crate) const CONTEXT_MAGIC: u32 = 0x414e_4452;
pub(crate) const CONTEXT_VERSION: u32 = 1;
pub(crate) const CONTROL_AT_ENTRY: u32 = 1;
pub(crate) const CONTROL_AUTHORIZE: u32 = 2;
pub(crate) const CONTROL_COMPLETE: u32 = 3;
pub(crate) const CONTROL_CONTINUE: u32 = 4;
pub(crate) const CONTROL_ABORTED: u32 = 5;
pub(crate) const CONTEXT_XSAVE_ALIGNMENT: usize = 64;

pub(crate) fn xsave_offset() -> usize {
  align_up(size_of::<Context>(), CONTEXT_XSAVE_ALIGNMENT)
}

pub(crate) fn context_size() -> usize {
  xsave_offset()
}

pub(crate) fn build(context: usize, entry: usize) -> Result<Vec<u8>, String> {
  let mut code = Code::default();

  // Save the two scratch values before installing R15 as the stable context
  // base.  The original RSP is reconstructed from these two pushes.
  code.push(&[0x41, 0x57, 0x50]); // push r15; push rax
  code.mov_rax_imm64(context as u64);
  code.mov_r15_rax();
  code.load_stack(0, 0);
  code.store(0, gpr_offset(GPR_RAX));
  code.load_stack(0, 8);
  code.store(0, gpr_offset(GPR_R15));
  code.lea_stack(0, 16);
  code.store(0, gpr_offset(GPR_RSP));
  for (register, index) in [
    (3, GPR_RBX),
    (1, GPR_RCX),
    (2, GPR_RDX),
    (5, GPR_RBP),
    (6, GPR_RSI),
    (7, GPR_RDI),
    (8, GPR_R8),
    (9, GPR_R9),
    (10, GPR_R10),
    (11, GPR_R11),
    (12, GPR_R12),
    (13, GPR_R13),
    (14, GPR_R14)
  ] {
    code.store(register, gpr_offset(index));
  }
  code.pushfq_pop_rax();
  code.store_rax(offset_of!(Context, rflags));
  code.xsave();
  code.mov_dword(offset_of!(Context, control), CONTROL_AT_ENTRY);
  code.mov_dword(offset_of!(Context, at_entry), 1);

  // No target API is called before this bounded controller handshake.
  let wait = code.position();
  code.cmp_dword(offset_of!(Context, control), CONTROL_AUTHORIZE);
  code.jne_short(wait);
  code.align_stack();

  code.call_load_library();
  code.store_rax(offset_of!(Context, module));
  code.test_rax();
  let load_failed = code.je_placeholder();

  code.call_get_proc(offset_of!(Context, module), offset_of!(Context, initialize_name));
  code.store_rax(offset_of!(Context, initialize_name));
  code.test_rax();
  let init_export_failed = code.je_placeholder();
  code.call_initialize();
  code.store_eax(offset_of!(Context, init_result));
  code.test_eax();
  let init_failed = code.jne_placeholder();

  code.call_get_proc(offset_of!(Context, module), offset_of!(Context, query_name));
  code.store_rax(offset_of!(Context, query_name));
  code.test_rax();
  let query_export_failed = code.je_placeholder();
  code.write_status_header();
  code.call_query();
  code.store_eax(offset_of!(Context, query_result));
  let finish = code.jmp_placeholder();

  let failure = code.position();
  for jump in [load_failed, init_export_failed, init_failed, query_export_failed] {
    code.patch_jump(jump, failure)?;
  }
  let finish_position = code.position();
  code.mov_dword(offset_of!(Context, control), CONTROL_COMPLETE);
  code.call_event(offset_of!(Context, completion_event));
  code.store_eax(offset_of!(Context, completion_signal_result));
  code.test_eax();
  let completion_failed = code.je_placeholder();
  code.call_wait(offset_of!(Context, release_event));
  code.store_eax(offset_of!(Context, release_wait_result));
  code.test_eax();
  let release_failed = code.jne_placeholder();
  code.cmp_dword(offset_of!(Context, control), CONTROL_CONTINUE);
  let not_authorized = code.jne_placeholder();
  code.restore_and_jump(entry);
  let closed = code.position();
  code.mov_dword(offset_of!(Context, control), CONTROL_ABORTED);
  let closed_loop = code.position();
  code.push(&[0xf3, 0x90]); // pause; a failed target never reaches the original entry
  let closed_loop_jump = code.jmp_placeholder();
  code.patch_jump(closed_loop_jump, closed_loop)?;
  for jump in [completion_failed, release_failed, not_authorized] {
    code.patch_jump(jump, closed)?;
  }
  code.patch_jump(finish, finish_position)?;
  code.finish()
}

const GPR_RAX: usize = 0;
const GPR_RBX: usize = 1;
const GPR_RCX: usize = 2;
const GPR_RDX: usize = 3;
const GPR_RSP: usize = 4;
const GPR_RBP: usize = 5;
const GPR_RSI: usize = 6;
const GPR_RDI: usize = 7;
const GPR_R8: usize = 8;
const GPR_R9: usize = 9;
const GPR_R10: usize = 10;
const GPR_R11: usize = 11;
const GPR_R12: usize = 12;
const GPR_R13: usize = 13;
const GPR_R14: usize = 14;
const GPR_R15: usize = 15;

fn gpr_offset(index: usize) -> usize {
  assert!(index < 16);
  offset_of!(Context, gpr) + index * size_of::<u64>()
}

fn align_up(value: usize, alignment: usize) -> usize {
  (value + alignment - 1) & !(alignment - 1)
}

#[derive(Default)]
struct Code {
  bytes: Vec<u8>
}

impl Code {
  fn push(&mut self, value: &[u8]) {
    self.bytes.extend_from_slice(value);
  }
  fn position(&self) -> usize {
    self.bytes.len()
  }
  fn disp(&mut self, value: usize) {
    self.bytes.extend_from_slice(&(value as u32).to_le_bytes());
  }
  fn mov_rax_imm64(&mut self, value: u64) {
    self.push(&[0x48, 0xb8]);
    self.bytes.extend_from_slice(&value.to_le_bytes());
  }
  fn mov_r15_rax(&mut self) {
    self.push(&[0x49, 0x89, 0xc7]);
  }
  fn load_stack(&mut self, register: u8, offset: u8) {
    self.push(&[0x48, 0x8b, 0x44, 0x24, offset]);
    self.assert_register(register);
  }
  fn lea_stack(&mut self, register: u8, offset: u8) {
    self.push(&[0x48, 0x8d, 0x44, 0x24, offset]);
    self.assert_register(register);
  }
  fn assert_register(&mut self, register: u8) {
    debug_assert_eq!(register, 0);
  }
  fn store_rax(&mut self, offset: usize) {
    self.store(0, offset);
  }
  fn store_eax(&mut self, offset: usize) {
    self.push(&[0x41, 0x89, 0x87]);
    self.disp(offset);
  }
  fn store(&mut self, register: u8, offset: usize) {
    let rex = 0x49 | if register >= 8 { 0x04 } else { 0 };
    self.push(&[rex, 0x89, 0x87 | ((register & 7) << 3)]);
    self.disp(offset);
  }
  fn mov_dword(&mut self, offset: usize, value: u32) {
    self.push(&[0x41, 0xc7, 0x87]);
    self.disp(offset);
    self.bytes.extend_from_slice(&value.to_le_bytes());
  }
  fn cmp_dword(&mut self, offset: usize, value: u32) {
    self.push(&[0x41, 0x83, 0xbf]);
    self.disp(offset);
    self.bytes.push(value as u8);
  }
  fn pushfq_pop_rax(&mut self) {
    self.push(&[0x9c, 0x58]);
  }
  fn test_rax(&mut self) {
    self.push(&[0x48, 0x85, 0xc0]);
  }
  fn test_eax(&mut self) {
    self.push(&[0x85, 0xc0]);
  }
  fn align_stack(&mut self) {
    self.push(&[0x48, 0x83, 0xe4, 0xf0, 0x48, 0x83, 0xec, 0x20]);
  }
  fn jne_short(&mut self, target: usize) {
    let next = self.position() + 2;
    let delta = target as isize - next as isize;
    self.push(&[0x75, i8::try_from(delta).expect("bounded thunk loop") as u8]);
  }
  fn je_placeholder(&mut self) -> usize {
    self.push(&[0x0f, 0x84, 0, 0, 0, 0]);
    self.position() - 4
  }
  fn jne_placeholder(&mut self) -> usize {
    self.push(&[0x0f, 0x85, 0, 0, 0, 0]);
    self.position() - 4
  }
  fn jmp_placeholder(&mut self) -> usize {
    self.push(&[0xe9, 0, 0, 0, 0]);
    self.position() - 4
  }
  fn patch_jump(&mut self, displacement: usize, target: usize) -> Result<(), String> {
    let next = displacement + 4;
    let delta = i32::try_from(target as isize - next as isize).map_err(|_| "thunk jump out of range")?;
    self.bytes[displacement..displacement + 4].copy_from_slice(&delta.to_le_bytes());
    Ok(())
  }
  fn call_load_library(&mut self) {
    self.load_context_arg(offset_of!(Context, path), 1);
    self.call_context_function(offset_of!(Context, load_library_w));
  }
  fn call_get_proc(&mut self, module: usize, name: usize) {
    self.load_context_arg(module, 1);
    self.load_context_arg(name, 2);
    self.call_context_function(offset_of!(Context, get_proc_address));
  }
  fn call_initialize(&mut self) {
    self.push(&[0x48, 0x31, 0xc9]);
    self.load_function(offset_of!(Context, initialize_name));
    self.call_rax();
  }
  fn call_query(&mut self) {
    self.lea_context_arg(offset_of!(Context, status), 1);
    self.load_function(offset_of!(Context, query_name));
    self.call_rax();
  }
  fn write_status_header(&mut self) {
    self.mov_dword(offset_of!(Context, status), 16);
    self.mov_dword(offset_of!(Context, status) + 4, 1);
  }
  fn call_event(&mut self, event: usize) {
    self.load_context_arg(event, 1);
    self.call_context_function(offset_of!(Context, set_event));
  }
  fn call_wait(&mut self, event: usize) {
    self.load_context_arg(event, 1);
    self.mov_dword_register(2, 0xffff_ffff);
    self.call_context_function(offset_of!(Context, wait_for_single_object));
  }
  fn mov_dword_register(&mut self, register: u8, value: u32) {
    debug_assert_eq!(value, 0xffff_ffff);
    if register == 2 {
      self.push(&[0xba, 0xff, 0xff, 0xff, 0xff]);
    }
  }
  fn load_context_arg(&mut self, offset: usize, register: u8) {
    let opcode = if register == 1 { 0x8f } else { 0x97 };
    self.push(&[0x49, 0x8b, opcode]);
    self.disp(offset);
  }
  fn lea_context_arg(&mut self, offset: usize, register: u8) {
    debug_assert_eq!(register, 1);
    self.push(&[0x49, 0x8d, 0x8f]);
    self.disp(offset);
  }
  fn load_function(&mut self, offset: usize) {
    self.push(&[0x49, 0x8b, 0x87]);
    self.disp(offset);
  }
  fn call_context_function(&mut self, offset: usize) {
    self.push(&[0x41, 0xff, 0x97]);
    self.disp(offset);
  }
  fn call_rax(&mut self) {
    self.push(&[0xff, 0xd0]);
  }
  fn xsave(&mut self) {
    self.push(&[0x49, 0x8b, 0x87]);
    self.disp(offset_of!(Context, xsave_mask));
    self.push(&[0x48, 0x89, 0xc2, 0x48, 0xc1, 0xea, 0x20]);
    self.push(&[0x49, 0x8b, 0x8f]);
    self.disp(offset_of!(Context, xsave));
    self.push(&[0x48, 0x0f, 0xae, 0x21]); // xsave64 [rcx]
  }
  fn restore_and_jump(&mut self, entry: usize) {
    self.push(&[0x49, 0x8b, 0x87]);
    self.disp(offset_of!(Context, xsave_mask));
    self.push(&[0x48, 0x89, 0xc2, 0x48, 0xc1, 0xea, 0x20]);
    self.push(&[0x49, 0x8b, 0x8f]);
    self.disp(offset_of!(Context, xsave));
    self.push(&[0x48, 0x0f, 0xae, 0x29]); // xrstor64 [rcx]
    self.push(&[0x49, 0x8b, 0x8f]);
    self.disp(offset_of!(Context, gpr) + GPR_RSP * 8);
    self.push(&[0x48, 0x89, 0xcc]); // mov rsp, [saved original RSP]
    self.push(&[0x41, 0xff, 0xb7]);
    self.disp(offset_of!(Context, rflags));
    self.push(&[0x9d]);
    for (register, index) in [
      (3, GPR_RBX),
      (1, GPR_RCX),
      (2, GPR_RDX),
      (5, GPR_RBP),
      (6, GPR_RSI),
      (7, GPR_RDI),
      (8, GPR_R8),
      (9, GPR_R9),
      (10, GPR_R10),
      (11, GPR_R11),
      (12, GPR_R12),
      (13, GPR_R13),
      (14, GPR_R14),
      (0, GPR_RAX)
    ] {
      self.load_reg(register, index);
    }
    self.load_reg(15, GPR_R15);
    self.push(&[0xff, 0x25, 0, 0, 0, 0]);
    self.bytes.extend_from_slice(&(entry as u64).to_le_bytes());
  }
  fn load_reg(&mut self, register: u8, index: usize) {
    let rex = 0x49 | if register >= 8 { 0x04 } else { 0 };
    self.push(&[rex, 0x8b, 0x87 | ((register & 7) << 3)]);
    self.disp(offset_of!(Context, gpr) + index * 8);
  }
  fn finish(self) -> Result<Vec<u8>, String> {
    if self.bytes.len() > 4096 {
      return Err("thunk exceeds bounded size".into());
    }
    Ok(self.bytes)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn context_is_fixed_width_and_xsave_aligned() {
    assert_eq!(xsave_offset() % CONTEXT_XSAVE_ALIGNMENT, 0);
    assert!(context_size() < 4096);
    assert_eq!(gpr_offset(GPR_RAX), offset_of!(Context, gpr));
    assert_eq!(gpr_offset(GPR_R15), offset_of!(Context, gpr) + 15 * size_of::<u64>());
  }

  #[test]
  fn thunk_is_bounded_and_contains_xsave() {
    let code = build(0x1000, 0x8877_6655_4433_2211).unwrap();
    assert!(code.len() < 4096);
    assert!(code.windows(4).any(|bytes| bytes == [0x48, 0x0f, 0xae, 0x21]));
    assert!(code.windows(4).any(|bytes| bytes == [0x48, 0x0f, 0xae, 0x29]));
    let status = (offset_of!(Context, status) as u32).to_le_bytes();
    assert!(
      code
        .windows(7)
        .any(|bytes| bytes[..3] == [0x49, 0x8d, 0x8f] && bytes[3..] == status)
    );
    assert!(!code.contains(&0xc3));
    let tail = code
      .windows(6)
      .position(|bytes| bytes == [0xff, 0x25, 0, 0, 0, 0])
      .unwrap();
    assert_eq!(
      u64::from_le_bytes(code[tail + 6..tail + 14].try_into().unwrap()),
      0x8877_6655_4433_2211
    );
    let rsp = (gpr_offset(GPR_RSP) as u32).to_le_bytes();
    assert!(
      code
        .windows(7)
        .any(|bytes| bytes[..3] == [0x49, 0x8b, 0x8f] && bytes[3..] == rsp)
    );
  }

  #[test]
  fn dump_thunk_reference_fixture() {
    const CONTEXT_ADDRESS: usize = 0x1122_3344_5566_7788;
    const ENTRY_ADDRESS: usize = 0x8877_6655_4433_2211;
    let code = build(CONTEXT_ADDRESS, ENTRY_ADDRESS).expect("reference thunk must build");
    assert!(code.len() < 4096);

    // This is deliberately a dump-only test.  The independent assembler
    // reference consumes this stable, text-based metadata under Wine; it does
    // not call the thunk or launch a target process.
    if std::env::var_os("ANDROMEDA_THUNK_REFERENCE_DUMP").is_some() {
      let fields = [
        ("magic", offset_of!(Context, magic)),
        ("version", offset_of!(Context, version)),
        ("size", offset_of!(Context, size)),
        ("control", offset_of!(Context, control)),
        ("at_entry", offset_of!(Context, at_entry)),
        ("init_result", offset_of!(Context, init_result)),
        ("query_result", offset_of!(Context, query_result)),
        ("reserved", offset_of!(Context, _reserved)),
        ("module", offset_of!(Context, module)),
        ("load_library_w", offset_of!(Context, load_library_w)),
        ("get_proc_address", offset_of!(Context, get_proc_address)),
        ("set_event", offset_of!(Context, set_event)),
        ("wait_for_single_object", offset_of!(Context, wait_for_single_object)),
        ("completion_event", offset_of!(Context, completion_event)),
        ("release_event", offset_of!(Context, release_event)),
        ("entry_offset", offset_of!(Context, entry)),
        ("path", offset_of!(Context, path)),
        ("initialize_name", offset_of!(Context, initialize_name)),
        ("query_name", offset_of!(Context, query_name)),
        ("xsave_mask", offset_of!(Context, xsave_mask)),
        ("xsave", offset_of!(Context, xsave)),
        ("status", offset_of!(Context, status)),
        (
          "completion_signal_result",
          offset_of!(Context, completion_signal_result)
        ),
        ("release_wait_result", offset_of!(Context, release_wait_result)),
        ("gpr", offset_of!(Context, gpr)),
        ("rflags", offset_of!(Context, rflags))
      ];
      print!(
        "THUNK_REFERENCE_META context=0x{CONTEXT_ADDRESS:016x} entry=0x{ENTRY_ADDRESS:016x} context_size={} xsave_offset={}",
        size_of::<Context>(),
        xsave_offset()
      );
      for (name, offset) in fields {
        print!(" {name}={offset}");
      }
      println!();
      println!(
        "THUNK_REFERENCE_BYTES {}",
        code.iter().map(|byte| format!("{byte:02x}")).collect::<String>()
      );
    }
  }
}
