use std::{
    f32::consts::PI,
    ops::{Deref, DerefMut},
};

use egui::{ComboBox, Context, DragValue, Grid, Key, Ui, Widget};
use nalgebra::{Matrix4, Vector3};
use winit::{event::DeviceEvent, window::CursorGrabMode};

use crate::{
    interactive::{ui::vec3_dragger, GraphicsCtx},
    misc::{Camera, Projection},
};

pub struct InteractiveCamera {
    camera: Camera,
    pub active: bool,
    pub speed: f32,
}

impl InteractiveCamera {
    pub fn with_active(self, active: bool) -> Self {
        Self { active, ..self }
    }

    pub fn with_speed(self, speed: f32) -> Self {
        Self { speed, ..self }
    }

    pub fn with_position(mut self, position: Vector3<f32>) -> Self {
        self.camera.position = position;
        self
    }

    pub fn with_projection(mut self, projection: Projection) -> Self {
        self.camera.projection = projection;
        self
    }

    pub fn with_planes(mut self, near: f32, far: f32) -> Self {
        self.camera.near = near;
        self.camera.far = far;
        self
    }

    pub fn with_fov(mut self, fov: f32) -> Self {
        self.camera.fov = fov;
        self
    }

    pub fn with_yaw(mut self, yaw: f32) -> Self {
        self.camera.yaw = yaw;
        self
    }

    pub fn with_pitch(mut self, pitch: f32) -> Self {
        self.camera.pitch = pitch;
        self
    }
}

impl InteractiveCamera {
    pub fn active_toggle(&mut self, ctx: &Context, key: Key) {
        self.active ^= ctx.input(|i| i.key_pressed(key));
    }

    pub fn update(&mut self, gcx: GraphicsCtx, ctx: &Context) {
        gcx.window.set_cursor_visible(!self.active);
        gcx.window
            .set_cursor_grab([CursorGrabMode::None, CursorGrabMode::Locked][self.active as usize])
            .unwrap();

        if !self.active {
            return;
        }

        ctx.input(|input| {
            let facing = self.camera.facing();
            let forward = Vector3::new(facing.x, 0.0, facing.z).normalize();
            let right = facing.cross(&Vector3::new(0.0, 1.0, 0.0));
            let directions = [
                (Key::W, forward),
                (Key::S, -forward),
                (Key::A, -right),
                (Key::D, right),
                (Key::Space, Vector3::new(0.0, 1.0, 0.0)),
            ];

            let mut delta = Vector3::zeros();
            delta -= Vector3::new(0.0, 1.0, 0.0) * input.modifiers.shift as u8 as f32;
            for (key, direction) in directions.iter() {
                delta += direction * input.key_down(*key) as u8 as f32;
            }

            let direction = delta.try_normalize(0.0).unwrap_or_default();
            self.camera.position += direction * self.speed * input.stable_dt;
        });
    }

    pub fn device_event(&mut self, event: &DeviceEvent) {
        if !self.active {
            return;
        }

        if let DeviceEvent::MouseMotion { delta } = event {
            self.camera.yaw -= delta.0 as f32 * 0.01;
            self.camera.pitch -= delta.1 as f32 * 0.01;
        }
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        Grid::new("camera")
            .striped(true)
            .num_columns(2)
            .min_col_width(100.0)
            .show(ui, |ui| {
                ui.label("Position");
                vec3_dragger(ui, &mut self.camera.position, |x| x.speed(0.1));
                ui.end_row();

                ui.label("Angle");
                ui.horizontal(|ui| {
                    angle_dragger(ui, &mut self.camera.pitch).ui(ui);
                    ui.label("×");
                    angle_dragger(ui, &mut self.camera.yaw).ui(ui);
                });
                ui.end_row();

                ui.label("Projection");
                ComboBox::from_id_salt("projection")
                    .selected_text(self.camera.projection.name())
                    .show_ui(ui, |ui| {
                        for projection in Projection::ALL {
                            ui.selectable_value(
                                &mut self.camera.projection,
                                projection,
                                projection.name(),
                            );
                        }
                    });
                ui.end_row();

                ui.label("View");
                angle_dragger(ui, &mut self.camera.fov)
                    .range(0.0..=PI)
                    .ui(ui);
                ui.end_row();

                ui.label("Speed");
                DragValue::new(&mut self.speed)
                    .speed(0.1)
                    .range(0.0..=f32::MAX)
                    .ui(ui);
                ui.end_row();
            });
    }
}

fn angle_dragger<'a>(ui: &mut Ui, value: &'a mut f32) -> DragValue<'a> {
    let fmt = ui.style().number_formatter.clone();
    DragValue::new(value)
        .custom_formatter(move |rad, _| fmt.format(rad.to_degrees(), 0..=1))
        .speed(PI / 180.0)
        .suffix("°")
}

impl InteractiveCamera {
    pub fn facing(&self) -> Vector3<f32> {
        self.camera.facing()
    }

    pub fn view_projection(&self, aspect: f32) -> Matrix4<f32> {
        self.camera.view_projection(aspect)
    }
}

impl From<Camera> for InteractiveCamera {
    fn from(camera: Camera) -> Self {
        Self {
            camera,
            ..Default::default()
        }
    }
}

impl Default for InteractiveCamera {
    fn default() -> Self {
        Self {
            camera: Default::default(),
            active: false,
            speed: 1.0,
        }
    }
}

impl DerefMut for InteractiveCamera {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.camera
    }
}

impl Deref for InteractiveCamera {
    type Target = Camera;

    fn deref(&self) -> &Self::Target {
        &self.camera
    }
}
