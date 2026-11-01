use std::{cell::Cell, mem::ManuallyDrop, time::Duration};

use egui_directx11::RendererOutput;
use windows::Win32::{
  Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT},
  Graphics::{
    Direct3D11::{
      D3D11_BIND_RENDER_TARGET, D3D11_RESOURCE_MISC_FLAG, ID3D11DepthStencilView, ID3D11Device, ID3D11DeviceContext,
      ID3D11RenderTargetView, ID3D11Resource
    },
    Direct3D11on12::{D3D11_RESOURCE_FLAGS, D3D11On12CreateDevice, ID3D11On12Device},
    Direct3D12::{
      D3D12_CLEAR_VALUE, D3D12_COMMAND_LIST_TYPE_DIRECT, D3D12_COMMAND_QUEUE_DESC, D3D12_CPU_DESCRIPTOR_HANDLE,
      D3D12_DESCRIPTOR_HEAP_DESC, D3D12_DESCRIPTOR_HEAP_FLAG_NONE, D3D12_DESCRIPTOR_HEAP_TYPE_RTV,
      D3D12_FENCE_FLAG_NONE, D3D12_HEAP_FLAG_NONE, D3D12_HEAP_PROPERTIES, D3D12_HEAP_TYPE_DEFAULT,
      D3D12_RESOURCE_BARRIER, D3D12_RESOURCE_BARRIER_0, D3D12_RESOURCE_BARRIER_FLAG_NONE,
      D3D12_RESOURCE_BARRIER_TYPE_TRANSITION, D3D12_RESOURCE_DESC, D3D12_RESOURCE_DIMENSION_TEXTURE2D,
      D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_RENDER_TARGET,
      D3D12_RESOURCE_STATES, D3D12_TEXTURE_COPY_LOCATION, D3D12_TEXTURE_LAYOUT_UNKNOWN, ID3D12CommandAllocator,
      ID3D12CommandList, ID3D12CommandQueue, ID3D12Device, ID3D12Fence, ID3D12GraphicsCommandList, ID3D12Resource
    },
    Dxgi::Common::{DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_SAMPLE_DESC}
  },
  System::Threading::{CreateEventW, WaitForSingleObject}
};
use windows_core::{Error, HRESULT, IUnknown, Interface, PCWSTR, Result};

const MAX_TEXTURE_DIMENSION: u32 = 16_384;
const FENCE_TIMEOUT: Duration = Duration::from_secs(5);

/// The deliberately small texture contract of this first gate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct TextureShape {
  pub(crate) width: u32,
  pub(crate) height: u32,
  pub(crate) format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT
}

/// Validate the shape before any native resource is created.
pub(crate) fn validate_texture_shape(shape: TextureShape) -> Result<()> {
  if shape.width == 0 ||
    shape.height == 0 ||
    shape.width > MAX_TEXTURE_DIMENSION ||
    shape.height > MAX_TEXTURE_DIMENSION
  {
    return Err(Error::new(
      HRESULT(0x80070057u32 as i32),
      "DX12 texture dimensions are outside the bounded gate"
    ));
  }
  if shape.format != DXGI_FORMAT_R8G8B8A8_UNORM {
    return Err(Error::new(
      HRESULT(0x80070057u32 as i32),
      "DX12 gate only accepts R8G8B8A8_UNORM"
    ));
  }
  Ok(())
}

fn canonical_identity<T: Interface>(value: &T) -> Result<usize> {
  Ok(value.cast::<IUnknown>()?.as_raw() as usize)
}

/// A private D3D11On12 renderer paired with one explicit D3D12 direct queue.
pub(crate) struct Dx12Bridge {
  pub(super) device: ID3D12Device,
  pub(super) queue: ID3D12CommandQueue,
  on12: ID3D11On12Device,
  d3d11_device: ID3D11Device,
  context: ID3D11DeviceContext,
  renderer: egui_directx11::Renderer,
  fence: ID3D12Fence,
  next_fence: u64,
  uncertain_targets: Vec<WrappedTarget>,
  uncertain_submissions: Vec<PendingSubmission>
}

/// A D3D12 resource and its D3D11On12 wrapper/RTV.  The wrapped states are
/// fixed to `RENDER_TARGET` on acquire and `COPY_SOURCE` on release.
#[derive(Clone)]
pub(crate) struct WrappedTarget {
  pub(super) resource: ID3D12Resource,
  pub(super) wrapped: ID3D11Resource,
  pub(super) rtv: ID3D11RenderTargetView,
  pub(super) d3d12_rtv: D3D12_CPU_DESCRIPTOR_HANDLE,
  pub(super) shape: TextureShape,
  out_state: D3D12_RESOURCE_STATES,
  state: Cell<D3D12_RESOURCE_STATES>,
  _rtv_heap: windows::Win32::Graphics::Direct3D12::ID3D12DescriptorHeap
}

struct PendingSubmission {
  allocator: Option<ID3D12CommandAllocator>,
  list: Option<ID3D12GraphicsCommandList>,
  event: HANDLE
}

impl Dx12Bridge {
  /// Construct the bridge from the caller's exact device and queue.
  ///
  /// The queue must be DIRECT and must be created by the same canonical COM
  /// device identity.  D3D11On12 gets only this queue; no implicit queue or
  /// device is created.
  pub(crate) fn new(device: ID3D12Device, queue: ID3D12CommandQueue) -> Result<Self> {
    let device_identity = canonical_identity(&device)?;
    let queue_desc: D3D12_COMMAND_QUEUE_DESC = unsafe { queue.GetDesc() };
    if queue_desc.Type != D3D12_COMMAND_LIST_TYPE_DIRECT {
      return Err(Error::new(
        HRESULT(0x80070057u32 as i32),
        "DX12 bridge requires a DIRECT queue"
      ));
    }
    let mut queue_device = None;
    unsafe {
      queue.GetDevice::<ID3D12Device>(&mut queue_device)?;
    }
    let queue_device =
      queue_device.ok_or_else(|| Error::new(HRESULT(0x80004003u32 as i32), "DX12 queue returned no device"))?;
    if canonical_identity(&queue_device)? != device_identity {
      return Err(Error::new(
        HRESULT(0x80070057u32 as i32),
        "DX12 queue/device COM identity mismatch"
      ));
    }

    let queue_unknown = queue.cast::<IUnknown>()?;
    let queues = [Some(queue_unknown)];
    let mut d3d11_device = None;
    let mut context = None;
    unsafe {
      D3D11On12CreateDevice(
        &device,
        0,
        None,
        Some(&queues),
        0,
        Some(&mut d3d11_device),
        Some(&mut context),
        None
      )
      .map_err(|error| Error::new(error.code(), format!("D3D11On12CreateDevice: {error:?}")))?;
    }
    let d3d11_device =
      d3d11_device.ok_or_else(|| Error::new(HRESULT(0x80004003u32 as i32), "D3D11On12 returned no D3D11 device"))?;
    let context =
      context.ok_or_else(|| Error::new(HRESULT(0x80004003u32 as i32), "D3D11On12 returned no immediate context"))?;
    let on12 = d3d11_device.cast::<ID3D11On12Device>()?;
    let renderer = egui_directx11::Renderer::new(&d3d11_device)
      .map_err(|error| Error::new(error.code(), format!("egui renderer creation: {error:?}")))?;
    let fence = unsafe { device.CreateFence::<ID3D12Fence>(0, D3D12_FENCE_FLAG_NONE) }?;
    Ok(Self {
      device,
      queue,
      on12,
      d3d11_device,
      context,
      renderer,
      fence,
      next_fence: 0,
      uncertain_targets: Vec::new(),
      uncertain_submissions: Vec::new()
    })
  }

  pub(super) fn create_target(&self, shape: TextureShape) -> Result<WrappedTarget> {
    validate_texture_shape(shape)?;
    let desc = D3D12_RESOURCE_DESC {
      Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
      Width: shape.width as u64,
      Height: shape.height,
      DepthOrArraySize: 1,
      MipLevels: 1,
      Format: shape.format,
      SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
      Layout: D3D12_TEXTURE_LAYOUT_UNKNOWN,
      Flags: D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,
      ..Default::default()
    };
    let heap = D3D12_HEAP_PROPERTIES {
      Type: D3D12_HEAP_TYPE_DEFAULT,
      CreationNodeMask: 1,
      VisibleNodeMask: 1,
      ..Default::default()
    };
    let clear = D3D12_CLEAR_VALUE {
      Format: shape.format,
      Anonymous: windows::Win32::Graphics::Direct3D12::D3D12_CLEAR_VALUE_0 {
        Color: [0.0, 0.0, 0.0, 1.0]
      }
    };
    let mut resource = None;
    unsafe {
      self.device.CreateCommittedResource::<ID3D12Resource>(
        &heap,
        D3D12_HEAP_FLAG_NONE,
        &desc,
        D3D12_RESOURCE_STATE_RENDER_TARGET,
        Some(&clear),
        &mut resource
      )?;
    }
    let resource =
      resource.ok_or_else(|| Error::new(HRESULT(0x80004003u32 as i32), "D3D12 returned no target resource"))?;
    self.wrap_target(resource, shape)
  }

  /// Wrap a caller-owned resource whose handoff state is `RENDER_TARGET`.
  /// The resource is retained by the returned target and is never transitioned
  /// by this validation step.
  pub(super) fn wrap_target(&self, resource: ID3D12Resource, shape: TextureShape) -> Result<WrappedTarget> {
    self.wrap_target_states(
      resource,
      shape,
      D3D12_RESOURCE_STATE_RENDER_TARGET,
      D3D12_RESOURCE_STATE_COPY_SOURCE
    )
  }

  pub(super) fn wrap_target_states(
    &self,
    resource: ID3D12Resource,
    shape: TextureShape,
    in_state: D3D12_RESOURCE_STATES,
    out_state: D3D12_RESOURCE_STATES
  ) -> Result<WrappedTarget> {
    validate_texture_shape(shape)?;
    let resource_desc = unsafe { resource.GetDesc() };
    if resource_desc.Dimension != D3D12_RESOURCE_DIMENSION_TEXTURE2D ||
      resource_desc.Width != shape.width as u64 ||
      resource_desc.Height != shape.height ||
      resource_desc.DepthOrArraySize != 1 ||
      resource_desc.MipLevels != 1 ||
      resource_desc.Format != shape.format ||
      resource_desc.SampleDesc.Count != 1 ||
      resource_desc.Flags != D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET
    {
      return Err(Error::new(
        HRESULT(0x80070057u32 as i32),
        "caller resource does not satisfy the bounded DX12 target contract"
      ));
    }
    let flags = D3D11_RESOURCE_FLAGS {
      BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
      MiscFlags: D3D11_RESOURCE_MISC_FLAG(0).0 as u32,
      CPUAccessFlags: 0,
      StructureByteStride: 0
    };
    let mut wrapped = None;
    unsafe {
      self
        .on12
        .CreateWrappedResource(&resource, &flags, in_state, out_state, &mut wrapped)?;
    }
    let wrapped =
      wrapped.ok_or_else(|| Error::new(HRESULT(0x80004003u32 as i32), "D3D11On12 returned no wrapped resource"))?;
    let mut rtv = None;
    unsafe {
      self
        .d3d11_device
        .CreateRenderTargetView(&wrapped, None, Some(&mut rtv))?;
    }
    let rtv = rtv.ok_or_else(|| Error::new(HRESULT(0x80004003u32 as i32), "D3D11On12 returned no RTV"))?;
    let heap_desc = D3D12_DESCRIPTOR_HEAP_DESC {
      Type: D3D12_DESCRIPTOR_HEAP_TYPE_RTV,
      NumDescriptors: 1,
      Flags: D3D12_DESCRIPTOR_HEAP_FLAG_NONE,
      NodeMask: 0
    };
    let rtv_heap = unsafe {
      self
        .device
        .CreateDescriptorHeap::<windows::Win32::Graphics::Direct3D12::ID3D12DescriptorHeap>(&heap_desc)
    }?;
    let d3d12_rtv = unsafe { rtv_heap.GetCPUDescriptorHandleForHeapStart() };
    unsafe {
      self.device.CreateRenderTargetView(&resource, None, d3d12_rtv);
    }
    Ok(WrappedTarget {
      resource,
      wrapped,
      rtv,
      d3d12_rtv,
      shape,
      out_state,
      state: Cell::new(in_state),
      _rtv_heap: rtv_heap
    })
  }

  pub(crate) fn prepare_present_target(
    &mut self,
    resource: ID3D12Resource,
    shape: TextureShape
  ) -> Result<WrappedTarget> {
    // Create every fallible wrapper/descriptor object before submitting any
    // native work.  If the following transition becomes uncertain, the
    // wrapper is retained with the bridge rather than being dropped.
    let target = self.wrap_target_states(
      resource,
      shape,
      D3D12_RESOURCE_STATE_RENDER_TARGET,
      windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_STATE_PRESENT
    )?;
    match self.transition_resource(
      &target.resource,
      windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_STATE_PRESENT,
      D3D12_RESOURCE_STATE_RENDER_TARGET
    ) {
      Ok(_) => Ok(target),
      Err(error) => {
        self.retain_uncertain_target(target);
        Err(error)
      }
    }
  }

  pub(super) fn transition_resource(
    &mut self,
    resource: &ID3D12Resource,
    before: D3D12_RESOURCE_STATES,
    after: D3D12_RESOURCE_STATES
  ) -> Result<u64> {
    self.execute_direct(|list| transition(list, resource, before, after))
  }

  /// Acquire the wrapped resource, render one normal egui output, then always
  /// release and flush.  Flush submits work but does not prove completion;
  /// callers must retain `WrappedTarget` and all D3D12 resources until
  /// `wait_for_gpu` (or an equivalent known completion fence) succeeds.
  pub(crate) fn render(
    &mut self,
    target: &WrappedTarget,
    egui: &egui::Context,
    output: RendererOutput,
    pixels_per_point: f32
  ) -> Result<()> {
    if let Some((before, after)) = incoming_transition_plan(target.state.get()) {
      if let Err(error) = self.transition_resource(&target.resource, before, after) {
        // The command may have been submitted before completion became
        // uncertain.  Retain a complete wrapper/resource owner in the bridge;
        // the production caller permanently retains the bridge on this path.
        self.retain_uncertain_target(target.clone());
        return Err(error);
      }
      target.state.set(after);
    }
    // The incoming barrier is now complete before this guard is established.
    // ReleaseWrappedResources is the sole outgoing state transition: it uses
    // the wrapper's exact out_state (PRESENT for a swapchain, COPY_SOURCE for
    // the existing offscreen bridge contract).
    // Keeping this guard around the whole renderer call guarantees one and
    // only one release/Flush sequence on errors or panics.
    let _lease = WrappedLease::acquire(&self.on12, &self.context, target);
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
      self
        .renderer
        .render(&self.context, &target.rtv, egui, output, pixels_per_point)
    })) {
      Ok(Ok(_)) => Ok(()),
      Ok(Err(error)) => Err(Error::new(error.code(), format!("egui renderer render: {error:?}"))),
      Err(_) => Err(Error::new(HRESULT(0x8000_4005u32 as i32), "egui renderer panicked"))
    }
  }

  /// Clear through the explicit D3D12 queue.  The transition is explicit in
  /// this test/helper operation; acquire itself intentionally does not invent
  /// a PRESENT barrier.
  pub(super) fn clear_target(&mut self, target: &WrappedTarget, color: [f32; 4]) -> Result<u64> {
    let before = target.state.get();
    self
      .execute_direct(|list| {
        if before != D3D12_RESOURCE_STATE_RENDER_TARGET {
          transition(list, &target.resource, before, D3D12_RESOURCE_STATE_RENDER_TARGET);
        }
        unsafe {
          list.ClearRenderTargetView(target.d3d12_rtv, &color, None);
        }
        transition(
          list,
          &target.resource,
          D3D12_RESOURCE_STATE_RENDER_TARGET,
          D3D12_RESOURCE_STATE_COPY_SOURCE
        );
      })
      .map(|fence| {
        target.state.set(D3D12_RESOURCE_STATE_COPY_SOURCE);
        fence
      })
  }

  /// Submit a direct-queue fence and wait with a hard bound.  A timeout is an
  /// error: callers must not continue with uncertain resource/device state.
  pub(crate) fn wait_for_gpu(&mut self) -> Result<u64> {
    self.next_fence = self
      .next_fence
      .checked_add(1)
      .ok_or_else(|| Error::new(HRESULT(0x80070057u32 as i32), "DX12 fence value overflow"))?;
    let value = self.next_fence;
    let event = unsafe { CreateEventW(None, false, false, PCWSTR::null())? };
    if let Err(error) = unsafe { self.queue.Signal(&self.fence, value) } {
      self.uncertain_submissions.push(PendingSubmission {
        allocator: None,
        list: None,
        event
      });
      return Err(error);
    }
    self.wait_for_value(
      value,
      PendingSubmission {
        allocator: None,
        list: None,
        event
      }
    )
  }

  pub(crate) fn flush_deferred(&self) {
    // Called only after the frame wrapper/RTV has been dropped.  The first
    // Flush in WrappedLease drains D3D11On12 release work; this second flush
    // drains deferred view/wrapper destruction before the native backbuffer
    // reference and Present lease are released.
    unsafe {
      self.context.Flush();
    }
  }

  fn wait_for_value(&mut self, value: u64, pending: PendingSubmission) -> Result<u64> {
    let set_event = unsafe { self.fence.SetEventOnCompletion(value, pending.event) };
    if let Err(error) = set_event {
      self.uncertain_submissions.push(pending);
      return Err(error);
    }
    let wait = unsafe { WaitForSingleObject(pending.event, FENCE_TIMEOUT.as_millis() as u32) };
    let removal = unsafe { self.device.GetDeviceRemovedReason() };
    if let Err(error) = removal {
      self.uncertain_submissions.push(pending);
      return Err(error);
    }
    if wait == WAIT_OBJECT_0 {
      let completed = unsafe { self.fence.GetCompletedValue() };
      if completed < value || completed == u64::MAX {
        self.uncertain_submissions.push(pending);
        return Err(Error::new(
          HRESULT(0x887A0005u32 as i32),
          "DX12 fence completion is uncertain"
        ));
      }
      unsafe {
        CloseHandle(pending.event).ok();
      }
      Ok(value)
    } else if wait == WAIT_TIMEOUT {
      self.uncertain_submissions.push(pending);
      Err(Error::new(HRESULT(0x800705B4u32 as i32), "DX12 fence wait timed out"))
    } else {
      self.uncertain_submissions.push(pending);
      Err(Error::new(
        HRESULT(0x80070006u32 as i32),
        "DX12 fence wait returned an uncertain result"
      ))
    }
  }

  pub(super) fn execute_copy_for_test(
    &mut self,
    source: &D3D12_TEXTURE_COPY_LOCATION,
    destination: &D3D12_TEXTURE_COPY_LOCATION
  ) -> Result<u64> {
    self.execute_direct(|list| unsafe { list.CopyTextureRegion(destination, 0, 0, 0, source, None) })
  }

  fn execute_direct(&mut self, record: impl FnOnce(&ID3D12GraphicsCommandList)) -> Result<u64> {
    self.next_fence = self
      .next_fence
      .checked_add(1)
      .ok_or_else(|| Error::new(HRESULT(0x80070057u32 as i32), "DX12 fence value overflow"))?;
    let value = self.next_fence;
    let event = unsafe { CreateEventW(None, false, false, PCWSTR::null())? };
    let allocator = unsafe {
      self
        .device
        .CreateCommandAllocator::<windows::Win32::Graphics::Direct3D12::ID3D12CommandAllocator>(
          D3D12_COMMAND_LIST_TYPE_DIRECT
        )
    };
    let allocator = match allocator {
      Ok(allocator) => allocator,
      Err(error) => {
        unsafe {
          CloseHandle(event).ok();
        }
        return Err(error);
      }
    };
    let list = unsafe {
      self.device.CreateCommandList::<_, _, ID3D12GraphicsCommandList>(
        0,
        D3D12_COMMAND_LIST_TYPE_DIRECT,
        &allocator,
        None::<&windows::Win32::Graphics::Direct3D12::ID3D12PipelineState>
      )
    };
    let list = match list {
      Ok(list) => list,
      Err(error) => {
        unsafe {
          CloseHandle(event).ok();
        }
        return Err(error);
      }
    };
    record(&list);
    if let Err(error) = unsafe { list.Close() } {
      unsafe {
        CloseHandle(event).ok();
      }
      return Err(error);
    }
    let base: ID3D12CommandList = match list.cast() {
      Ok(base) => base,
      Err(error) => {
        unsafe {
          CloseHandle(event).ok();
        }
        return Err(error);
      }
    };
    unsafe {
      self.queue.ExecuteCommandLists(&[Some(base)]);
    }
    // From ExecuteCommandLists onward every failure path retains the complete
    // submitted native owner before returning.
    if let Err(error) = unsafe { self.queue.Signal(&self.fence, value) } {
      self.uncertain_submissions.push(PendingSubmission {
        allocator: Some(allocator),
        list: Some(list),
        event
      });
      return Err(error);
    }
    self.wait_for_value(
      value,
      PendingSubmission {
        allocator: Some(allocator),
        list: Some(list),
        event
      }
    )
  }

  pub(crate) fn retain_uncertain_target(&mut self, target: WrappedTarget) {
    self.uncertain_targets.push(target);
  }

  pub(crate) fn has_uncertain_work(&self) -> bool {
    !self.uncertain_targets.is_empty() || !self.uncertain_submissions.is_empty()
  }
}

struct WrappedLease<'a> {
  on12: &'a ID3D11On12Device,
  context: &'a ID3D11DeviceContext,
  target: &'a WrappedTarget,
  acquired: bool
}

impl<'a> WrappedLease<'a> {
  fn acquire(on12: &'a ID3D11On12Device, context: &'a ID3D11DeviceContext, target: &'a WrappedTarget) -> Self {
    unsafe {
      on12.AcquireWrappedResources(&[Some(target.wrapped.clone())]);
    }
    Self {
      on12,
      context,
      target,
      acquired: true
    }
  }
}

impl Drop for WrappedLease<'_> {
  fn drop(&mut self) {
    if self.acquired {
      unsafe {
        self
          .context
          .OMSetRenderTargets::<Option<&ID3D11DepthStencilView>>(None, None);
        self.on12.ReleaseWrappedResources(&[Some(self.target.wrapped.clone())]);
      }
      // D3D11 Flush is intentionally unconditional after acquisition, even
      // when renderer code returned an error or unwound through this guard.
      unsafe {
        self.context.Flush();
      }
      self.target.state.set(self.target.out_state);
    }
  }
}

fn transition(
  list: &ID3D12GraphicsCommandList,
  resource: &ID3D12Resource,
  before: D3D12_RESOURCE_STATES,
  after: D3D12_RESOURCE_STATES
) {
  let mut barrier = D3D12_RESOURCE_BARRIER {
    Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
    Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
    Anonymous: D3D12_RESOURCE_BARRIER_0 {
      Transition: ManuallyDrop::new(
        windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_TRANSITION_BARRIER {
          pResource: ManuallyDrop::new(Some(resource.clone())),
          Subresource: windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
          StateBefore: before,
          StateAfter: after
        }
      )
    }
  };
  unsafe {
    list.ResourceBarrier(std::slice::from_ref(&barrier));
    let transition = &mut *barrier.Anonymous.Transition;
    ManuallyDrop::drop(&mut transition.pResource);
    ManuallyDrop::drop(&mut barrier.Anonymous.Transition);
  }
}

fn incoming_transition_plan(current: D3D12_RESOURCE_STATES) -> Option<(D3D12_RESOURCE_STATES, D3D12_RESOURCE_STATES)> {
  (current != D3D12_RESOURCE_STATE_RENDER_TARGET).then_some((current, D3D12_RESOURCE_STATE_RENDER_TARGET))
}

#[cfg(test)]
mod policy_tests {
  use super::*;

  #[test]
  fn bounded_gate_accepts_only_single_sample_rgba8() {
    assert!(
      validate_texture_shape(TextureShape {
        width: 73,
        height: 41,
        format: DXGI_FORMAT_R8G8B8A8_UNORM
      })
      .is_ok()
    );
    assert!(
      validate_texture_shape(TextureShape {
        width: 0,
        height: 41,
        format: DXGI_FORMAT_R8G8B8A8_UNORM
      })
      .is_err()
    );
    assert!(
      validate_texture_shape(TextureShape {
        width: MAX_TEXTURE_DIMENSION + 1,
        height: 41,
        format: DXGI_FORMAT_R8G8B8A8_UNORM
      })
      .is_err()
    );
    assert!(
      validate_texture_shape(TextureShape {
        width: 73,
        height: 41,
        format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM
      })
      .is_err()
    );
  }

  #[test]
  fn incoming_transition_plan_is_used_for_offscreen_and_skipped_for_present_path() {
    assert_eq!(
      incoming_transition_plan(D3D12_RESOURCE_STATE_COPY_SOURCE),
      Some((D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_RENDER_TARGET))
    );
    assert_eq!(incoming_transition_plan(D3D12_RESOURCE_STATE_RENDER_TARGET), None);
    assert_eq!(
      incoming_transition_plan(windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_STATE_PRESENT),
      Some((
        windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_STATE_PRESENT,
        D3D12_RESOURCE_STATE_RENDER_TARGET
      ))
    );
  }
}
