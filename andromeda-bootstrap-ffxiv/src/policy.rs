pub(crate) const PROCESS_VM_WRITE: u32 = 0x20;
pub(crate) const FFXIV_EXECUTABLE: &str = "ffxiv_dx11.exe";

pub(crate) fn is_self_process(pid: u32, current_pid: u32) -> bool {
  pid == current_pid
}
