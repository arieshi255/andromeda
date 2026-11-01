use std::ffi::{CString, c_void};

use sokol::app as sapp;

use crate::cli::{Backend, FrameworkMode, Options};
use crate::dx12;
use crate::framework::{self, Framework};
use crate::renderer::Renderer;
use crate::scene;

pub struct RunSummary {
  pub backend: &'static str,
  pub frames: u32,
  pub framework_loaded: bool,
  pub cleanup: bool,
  pub returned: bool
}

impl std::fmt::Display for RunSummary {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(
      f,
      "backend={} frames={} framework_loaded={} cleanup={} returned={}",
      self.backend, self.frames, self.framework_loaded, self.cleanup, self.returned
    )
  }
}

#[derive(Debug)]
pub struct AppError(pub String);

impl std::fmt::Display for AppError {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str(&self.0)
  }
}

impl std::error::Error for AppError {}

struct State {
  options: Options,
  framework: Option<Framework>,
  renderer: Option<Renderer>,
  backend: Option<&'static str>,
  frames: u32,
  cleanup: bool,
  fatal: Option<String>
}

impl State {
  fn new(options: Options, framework: Option<Framework>) -> Self {
    Self {
      options,
      framework,
      renderer: None,
      backend: None,
      frames: 0,
      cleanup: false,
      fatal: None
    }
  }

  fn initialize(&mut self) -> Result<(), AppError> {
    let renderer = Renderer::new().map_err(|error| AppError(error.to_string()))?;
    self.backend = Some(renderer.backend_name());
    self.renderer = Some(renderer);
    Ok(())
  }

  fn frame(&mut self) -> Result<(), AppError> {
    let dt = self.options.fixed_dt.unwrap_or_else(sapp::frame_duration);
    if !dt.is_finite() || dt < 0.0 {
      return Err(AppError(String::from("Sokol reported an invalid frame duration")));
    }
    let renderer = self
      .renderer
      .as_mut()
      .ok_or_else(|| AppError(String::from("renderer was not initialized")))?;
    if renderer.render(dt) {
      self.frames = self.frames.saturating_add(1);
      if self.options.frames.is_some_and(|limit| self.frames >= limit) {
        sapp::quit();
      }
    }
    Ok(())
  }

  fn cleanup(&mut self) {
    if let Some(renderer) = self.renderer.as_mut() {
      renderer.shutdown();
    }
    self.renderer = None;
    self.cleanup = true;
  }

  fn fail(&mut self, message: String) {
    if self.fatal.is_none() {
      self.fatal = Some(message);
    }
    sapp::request_quit();
  }

  fn summary(&self) -> RunSummary {
    RunSummary {
      backend: self
        .backend
        .expect("backend must be recorded after Sokol initialization"),
      frames: self.frames,
      framework_loaded: self.framework.is_some(),
      cleanup: self.cleanup,
      returned: true
    }
  }
}

extern "C" fn init_callback(user_data: *mut c_void) {
  let state = unsafe { &mut *(user_data as *mut State) };
  let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| state.initialize()));
  match result {
    Ok(Ok(())) => {}
    Ok(Err(error)) => state.fail(error.to_string()),
    Err(_) => state.fail(String::from("panic in Sokol init callback"))
  }
}

extern "C" fn frame_callback(user_data: *mut c_void) {
  let state = unsafe { &mut *(user_data as *mut State) };
  let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| state.frame()));
  match result {
    Ok(Ok(())) => {}
    Ok(Err(error)) => state.fail(error.to_string()),
    Err(_) => state.fail(String::from("panic in Sokol frame callback"))
  }
}

extern "C" fn cleanup_callback(user_data: *mut c_void) {
  let state = unsafe { &mut *(user_data as *mut State) };
  let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| state.cleanup()));
  if result.is_err() {
    state.fatal = Some(String::from("panic in Sokol cleanup callback"));
  }
}

pub fn run(options: Options) -> Result<RunSummary, AppError> {
  let framework = match &options.framework {
    FrameworkMode::Standalone => None,
    FrameworkMode::DefaultNeighbor => {
      let path = framework::default_payload_path().map_err(|error| AppError(error.to_string()))?;
      Some(framework::load(&path).map_err(|error| AppError(error.to_string()))?)
    }
    FrameworkMode::Explicit(path) => Some(framework::load(path).map_err(|error| AppError(error.to_string()))?)
  };
  if options.backend == Backend::Dx12 {
    return dx12::run(options, framework).map_err(|error| AppError(error.to_string()));
  }
  let title =
    CString::new(scene::WINDOW_TITLE).map_err(|_| AppError(String::from("scene window title contains a NUL byte")))?;
  let mut state = Box::new(State::new(options.clone(), framework));
  let state_ptr = (&mut *state) as *mut State as *mut c_void;
  sapp::run(&sapp::Desc {
    init_userdata_cb: Some(init_callback),
    frame_userdata_cb: Some(frame_callback),
    cleanup_userdata_cb: Some(cleanup_callback),
    user_data: state_ptr,
    width: options.width as i32,
    height: options.height as i32,
    depth_format: sapp::PixelFormat::DepthStencil,
    window_title: title.as_ptr(),
    logger: sapp::Logger {
      func: Some(sokol::log::slog_func),
      ..Default::default()
    },
    ..Default::default()
  });

  if let Some(error) = state.fatal.take() {
    return Err(AppError(error));
  }
  if !state.cleanup {
    return Err(AppError(String::from("Sokol did not invoke cleanup")));
  }
  let summary = state.summary();
  if options.frames.is_some_and(|limit| summary.frames < limit) {
    return Err(AppError(format!(
      "window closed before requested frame count: {}",
      summary.frames
    )));
  }
  if summary.frames == 0 {
    return Err(AppError(String::from("no render frame was submitted")));
  }
  Ok(summary)
}
