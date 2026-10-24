use sokol::{app as sapp, gfx as sg, gl as sgl, glue as sglue};

use crate::scene;

pub struct Renderer {
  pipeline: sgl::Pipeline,
  elapsed_seconds: f64
}

#[derive(Debug)]
pub struct RendererError(pub String);

impl std::fmt::Display for RendererError {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str(&self.0)
  }
}

impl std::error::Error for RendererError {}

impl Renderer {
  pub fn new() -> Result<Self, RendererError> {
    sg::setup(&sg::Desc {
      environment: sglue::environment(),
      logger: sg::Logger {
        func: Some(sokol::log::slog_func),
        ..Default::default()
      },
      ..Default::default()
    });
    if !sg::isvalid() {
      sg::shutdown();
      return Err(RendererError(String::from("Sokol graphics context is invalid")));
    }
    if sg::query_backend() != sg::Backend::D3d11 {
      sg::shutdown();
      return Err(RendererError(format!(
        "Sokol selected unsupported backend {:?}; D3D11 is required",
        sg::query_backend()
      )));
    }

    sgl::setup(&sgl::Desc {
      logger: sgl::Logger {
        func: Some(sokol::log::slog_func),
        ..Default::default()
      },
      ..Default::default()
    });
    let pipeline = sgl::make_pipeline(&sg::PipelineDesc {
      depth: sg::DepthState {
        write_enabled: true,
        compare: sg::CompareFunc::LessEqual,
        ..Default::default()
      },
      cull_mode: sg::CullMode::Back,
      ..Default::default()
    });
    if pipeline.id == 0 {
      sgl::shutdown();
      sg::shutdown();
      return Err(RendererError(String::from("Sokol GL pipeline was not created")));
    }

    Ok(Self {
      pipeline,
      elapsed_seconds: 0.0
    })
  }

  pub fn backend_name(&self) -> &'static str {
    "D3d11"
  }

  pub fn render(&mut self, dt: f64) -> bool {
    let width = sapp::width();
    let height = sapp::height();
    if width <= 0 || height <= 0 {
      return false;
    }

    self.elapsed_seconds += dt;
    let pose = scene::pose(self.elapsed_seconds);
    let aspect = width as f32 / height as f32;

    sgl::defaults();
    sgl::load_pipeline(self.pipeline);
    sgl::matrix_mode_projection();
    sgl::perspective(sgl::rad(pose.fov_degrees), aspect, 0.1, 100.0);
    sgl::matrix_mode_modelview();
    sgl::lookat(
      pose.eye[0],
      pose.eye[1],
      pose.eye[2],
      pose.target[0],
      pose.target[1],
      pose.target[2],
      pose.up[0],
      pose.up[1],
      pose.up[2]
    );
    sgl::rotate(sgl::rad(pose.rotation_degrees[0]), 1.0, 0.0, 0.0);
    sgl::rotate(sgl::rad(pose.rotation_degrees[1]), 0.0, 1.0, 0.0);
    for face in scene::FACES.iter() {
      sgl::begin_quads();
      sgl::c3f(face.color[0], face.color[1], face.color[2]);
      for vertex in face.vertices {
        sgl::v3f(vertex[0], vertex[1], vertex[2]);
      }
      sgl::end();
    }

    sg::reset_state_cache();
    let mut pass_action = sg::PassAction::new();
    pass_action.colors[0] = sg::ColorAttachmentAction {
      load_action: sg::LoadAction::Clear,
      clear_value: sg::Color {
        r: scene::CLEAR_COLOR[0],
        g: scene::CLEAR_COLOR[1],
        b: scene::CLEAR_COLOR[2],
        a: scene::CLEAR_COLOR[3]
      },
      ..Default::default()
    };
    pass_action.depth = sg::DepthAttachmentAction {
      load_action: sg::LoadAction::Clear,
      clear_value: 1.0,
      ..Default::default()
    };
    sg::begin_pass(&sg::Pass {
      action: pass_action,
      swapchain: sglue::swapchain(),
      ..Default::default()
    });
    sgl::draw();
    sg::end_pass();
    sg::commit();
    true
  }

  pub fn shutdown(&mut self) {
    if self.pipeline.id != 0 {
      sgl::destroy_pipeline(self.pipeline);
      self.pipeline = sgl::Pipeline::new();
    }
    sgl::shutdown();
    sg::shutdown();
  }
}
