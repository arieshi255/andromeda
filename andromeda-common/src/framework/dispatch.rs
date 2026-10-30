use super::*;

struct DispatchGuard<'a>(&'a AtomicBool);
impl Drop for DispatchGuard<'_> {
  fn drop(&mut self) {
    self.0.store(false, Ordering::Release);
  }
}

impl FrameworkService {
  /// Drive one update from the adapter's native update hook.
  /// # Safety
  /// The caller must be on the selected engine's actual update thread, before
  /// its original update. Calling from a worker/timer would falsely grant affinity.
  pub unsafe fn tick(&self) -> Result<u32, AnStatus> {
    if self.registry.is_closed() {
      return Err(AN_STATUS_NOT_READY);
    }
    if self
      .dispatching
      .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
      .is_err()
    {
      return Err(AN_STATUS_NOT_READY);
    }
    let _dispatch = DispatchGuard(&self.dispatching);
    // Capture the registration cutoff before the tick clock changes. A task
    // scheduled inside this tick cannot run recursively or join this snapshot.
    let cutoff = self.registry.cutoff();
    let packet = {
      let mut clock = self.clock.lock().map_err(|_| AN_STATUS_FAULT)?;
      let current = std::thread::current().id();
      if clock.thread.is_some_and(|selected| selected != current) {
        return Err(AN_STATUS_NOT_READY);
      }
      clock.thread = Some(current);
      let now = Instant::now();
      let Some(tick) = clock.tick.checked_add(1) else {
        self.registry.close_owner();
        return Err(AN_STATUS_FAULT);
      };
      clock.tick = tick;
      let delta_ns = clock
        .previous
        .map_or(0, |p| now.duration_since(p).as_nanos().min(u64::MAX as u128) as u64);
      let elapsed_ns = now
        .duration_since(*clock.first.get_or_insert(now))
        .as_nanos()
        .min(u64::MAX as u128) as u64;
      clock.previous = Some(now);
      AnFrameworkTickV1 {
        header: header::<AnFrameworkTickV1>(),
        reserved: 0,
        tick,
        delta_ns,
        elapsed_ns
      }
    };
    let mut candidates = self.registry.snapshot(cutoff, |_| true)?;
    candidates.sort_by_key(|c| (!c.registration.data.once, c.registration.serial));
    let mut called = 0;
    for candidate in candidates {
      let Ok(_lease) = self.registry.admit(&candidate) else {
        continue;
      };
      let registration = &candidate.registration;
      if registration.data.once {
        registration.close();
      }
      let status = unsafe { (registration.data.callback)(registration.data.userdata as *mut c_void, &packet) };
      called += 1;
      if status != AN_OK {
        self.registry.fault(&candidate, status);
      }
    }
    Ok(called)
  }
}
