pub(crate) mod dx11;

#[cfg(feature = "dx12")]
pub(crate) mod dx12;

#[cfg(feature = "dx12")]
pub(crate) fn creation_scope_active() -> bool {
  dx12::creation_scope_active()
}

#[cfg(not(feature = "dx12"))]
pub(crate) fn creation_scope_active() -> bool {
  false
}
