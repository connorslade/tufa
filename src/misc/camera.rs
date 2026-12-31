use std::f32::consts::FRAC_PI_2;

use nalgebra::{Matrix4, Point3, Vector3};

#[derive(Clone)]
pub struct Camera {
    pub projection: Projection,

    pub position: Vector3<f32>,
    pub pitch: f32,
    pub yaw: f32,

    pub fov: f32, // y
    pub near: f32,
    pub far: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Projection {
    Perspective,
    Orthographic,
}

impl Camera {
    pub fn with_position(self, position: Vector3<f32>) -> Self {
        Self { position, ..self }
    }

    pub fn with_projection(self, projection: Projection) -> Self {
        Self { projection, ..self }
    }

    pub fn with_planes(self, near: f32, far: f32) -> Self {
        Self { near, far, ..self }
    }

    pub fn with_fov(self, fov: f32) -> Self {
        Self { fov, ..self }
    }

    pub fn with_yaw(self, yaw: f32) -> Self {
        Self { yaw, ..self }
    }

    pub fn with_pitch(self, pitch: f32) -> Self {
        Self { pitch, ..self }
    }
}

impl Camera {
    pub fn facing(&self) -> Vector3<f32> {
        Vector3::new(
            self.pitch.cos() * self.yaw.sin(),
            self.pitch.sin(),
            self.pitch.cos() * self.yaw.cos(),
        )
    }

    pub fn view_projection(&self, aspect: f32) -> Matrix4<f32> {
        let facing = self.facing();

        let view = Matrix4::look_at_rh(
            &Point3::from(self.position),
            &Point3::from(self.position + facing),
            &Vector3::new(0.0, 1.0, 0.0),
        );

        let projection = match self.projection {
            Projection::Perspective => {
                Matrix4::new_perspective(aspect, self.fov, self.near, self.far)
            }
            // todo: fix
            Projection::Orthographic => {
                let height = self.fov;
                let width = aspect * height;
                Matrix4::new_orthographic(-width, width, -height, height, -self.far, self.far)
            }
        };

        projection * view
    }
}

impl Projection {
    pub const ALL: [Projection; 2] = [Projection::Perspective, Projection::Orthographic];

    pub fn name(&self) -> &'static str {
        match self {
            Projection::Perspective => "Perspective",
            Projection::Orthographic => "Orthographic",
        }
    }
}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            projection: Projection::Perspective,

            position: Vector3::zeros(),
            pitch: 0.0,
            yaw: 0.0,

            fov: FRAC_PI_2,
            near: 0.1,
            far: 10_000.0,
        }
    }
}
