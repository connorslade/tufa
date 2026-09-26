//! The pixel format of a texture.

use crate::{DEPTH_TEXTURE_FORMAT, TEXTURE_FORMAT};

pub trait TextureFormat {
    fn as_format() -> wgpu::TextureFormat;
}

/// Rgba8Unorm
pub struct Color;
impl TextureFormat for Color {
    fn as_format() -> wgpu::TextureFormat {
        TEXTURE_FORMAT
    }
}

/// Depth24PlusStencil8
pub struct Depth;
impl TextureFormat for Depth {
    fn as_format() -> wgpu::TextureFormat {
        DEPTH_TEXTURE_FORMAT
    }
}

macro_rules! texture_formats {
    [$($name:ident => $import:ident),*] => {
        $(
            pub struct $name;
            impl TextureFormat for $name {
                fn as_format() -> wgpu::TextureFormat {
                    wgpu::TextureFormat::$import
                }
            }
        )*
    };
}

texture_formats![
    Ru8 => R8Uint,
    Rf8 => R8Unorm
];
