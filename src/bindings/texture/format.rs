//! The pixel format of a texture.

pub trait TextureFormat {
    fn as_format() -> wgpu::TextureFormat;
    fn bytes() -> usize;
}

macro_rules! texture_formats {
    [$($name:ident => ($import:ident, $bytes:literal)),*] => {
        $(
            pub struct $name;
            impl TextureFormat for $name {
                fn as_format() -> wgpu::TextureFormat {
                    wgpu::TextureFormat::$import
                }

                fn bytes() -> usize {
                    $bytes
                }
            }
        )*
    };
}

texture_formats![
    Color => (Rgba8Unorm, 4),
    Depth => (Depth24PlusStencil8, 4),
    Ru8 => (R8Uint, 1),
    Rf8 => (R8Unorm, 1)
];
