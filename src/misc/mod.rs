//! Random stuff.

pub(crate) mod default_buffer;
pub(crate) mod ids;
pub(crate) mod thread_ptr;

mod camera;
pub use self::camera::{Camera, Projection};

#[macro_export]
macro_rules! include_shader {
    ($($shader:literal),*) => {
        include_shader!("" => $($shader),*)
    };
    (/$base:literal => $($shader:literal),*) => {
        $crate::export::wgpu::ShaderModuleDescriptor {
            label: None,
            source: $crate::export::wgpu::ShaderSource::Wgsl(concat!(
                $(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/", $base, "/", $shader))),*
            ).into()),
        }
    };
    ($base:literal => $($shader:literal),*) => {
        $crate::export::wgpu::ShaderModuleDescriptor {
            label: None,
            source: $crate::export::wgpu::ShaderSource::Wgsl(concat!(
                $(include_str!(concat!($base, $shader))),*
            ).into()),
        }
    };
}
