//! Random stuff.

pub(crate) mod default_buffer;
pub(crate) mod ids;
pub(crate) mod thread_ptr;

mod camera;
pub use self::camera::{Camera, Projection};

#[macro_export]
macro_rules! include_shader {
    ($($shader:literal),*) => {
        include_shader!("" ++ $($shader),*)
    };
    ($base:literal ++ $($shader:literal),*) => {
        wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(concat!(
                $(include_str!(concat!($base, $shader))),*
            ).into()),
        }
    };
}
