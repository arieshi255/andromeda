//! Backend-neutral scene handoff for the runner.
//!
//! The renderer owns projection, view, and submission. This module only supplies
//! centered cube geometry, a calm two-axis motion, and presentation defaults.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
  pub vertices: [[f32; 3]; 4],
  pub color: [f32; 3]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
  pub eye: [f32; 3],
  pub target: [f32; 3],
  pub up: [f32; 3],
  pub fov_degrees: f32,
  pub rotation_degrees: [f32; 2]
}

const S: f32 = 1.25;

/// Six outward-facing quads for a centered cube. Colors are deliberately
/// saturated but restrained so adjacent faces remain easy to distinguish.
pub const FACES: [Face; 6] = [
  Face {
    // front, +Z
    vertices: [[-S, -S, S], [S, -S, S], [S, S, S], [-S, S, S]],
    color: [0.13, 0.57, 0.86]
  },
  Face {
    // back, -Z
    vertices: [[S, -S, -S], [-S, -S, -S], [-S, S, -S], [S, S, -S]],
    color: [0.10, 0.28, 0.55]
  },
  Face {
    // right, +X
    vertices: [[S, -S, S], [S, -S, -S], [S, S, -S], [S, S, S]],
    color: [0.91, 0.42, 0.22]
  },
  Face {
    // left, -X
    vertices: [[-S, -S, -S], [-S, -S, S], [-S, S, S], [-S, S, -S]],
    color: [0.68, 0.20, 0.24]
  },
  Face {
    // top, +Y
    vertices: [[-S, S, S], [S, S, S], [S, S, -S], [-S, S, -S]],
    color: [0.25, 0.76, 0.58]
  },
  Face {
    // bottom, -Y
    vertices: [[-S, -S, -S], [S, -S, -S], [S, -S, S], [-S, -S, S]],
    color: [0.16, 0.43, 0.37]
  }
];

pub const CLEAR_COLOR: [f32; 4] = [0.035, 0.055, 0.085, 1.0];
pub const WINDOW_TITLE: &str = "Andromeda Runner (D3D11)";
pub const DEFAULT_WIDTH: u32 = 1280;
pub const DEFAULT_HEIGHT: u32 = 720;

/// Return a stable, continuously spinning pose. Yaw advances at a constant
/// angular speed; the periodic angle is only a representation for the renderer,
/// so its 360-to-0 boundary is continuous in orientation.
pub fn pose(elapsed_seconds: f64) -> Pose {
  let seconds = if elapsed_seconds.is_finite() { elapsed_seconds } else { 0.0 };
  const YAW_DEGREES_PER_SECOND: f64 = 28.0;
  let yaw = seconds.rem_euclid(360.0 / YAW_DEGREES_PER_SECOND) * YAW_DEGREES_PER_SECOND;
  let pitch = (seconds * 0.31 + 0.7).sin() * 24.0;
  Pose {
    eye: [4.7, 3.1, 6.2],
    target: [0.0, 0.0, 0.0],
    up: [0.0, 1.0, 0.0],
    fov_degrees: 48.0,
    rotation_degrees: [yaw as f32, pitch as f32]
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
      a[1] * b[2] - a[2] * b[1],
      a[2] * b[0] - a[0] * b[2],
      a[0] * b[1] - a[1] * b[0]
    ]
  }
  fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
  }
  fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
  }

  #[test]
  fn cube_faces_are_nondegenerate_and_wound_outward() {
    for face in FACES {
      let normal = cross(
        sub(face.vertices[1], face.vertices[0]),
        sub(face.vertices[2], face.vertices[0])
      );
      assert!(dot(normal, normal) > 0.01);
      let center = face.vertices.iter().fold([0.0; 3], |sum, point| {
        [sum[0] + point[0], sum[1] + point[1], sum[2] + point[2]]
      });
      assert!(dot(normal, center) > 0.0);
      assert!(face.color.iter().all(|component| (0.0..=1.0).contains(component)));
    }
  }

  #[test]
  fn poses_spin_steadily_and_remain_finite() {
    let first = pose(0.0);
    let quarter_turn = pose((360.0 / 28.0) / 4.0);
    let full_turn = pose(360.0 / 28.0);
    let huge = pose(1.0e30);
    assert!((quarter_turn.rotation_degrees[0] - 90.0).abs() < 0.001);
    assert!((first.rotation_degrees[0] - full_turn.rotation_degrees[0]).abs() < 0.001);
    assert!(huge.rotation_degrees.iter().all(|value| value.is_finite()));
    assert!(first.fov_degrees.is_finite());
  }

  #[test]
  fn yaw_orientation_is_continuous_across_periodic_boundary() {
    let period = 360.0 / 28.0;
    let before = pose(period - 0.000001).rotation_degrees[0].to_radians();
    let after = pose(period + 0.000001).rotation_degrees[0].to_radians();
    let before_unit = [before.cos(), before.sin()];
    let after_unit = [after.cos(), after.sin()];
    let distance = ((before_unit[0] - after_unit[0]).powi(2) + (before_unit[1] - after_unit[1]).powi(2)).sqrt();
    assert!(distance < 0.0002);
  }
}
