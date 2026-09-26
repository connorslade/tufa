use wgpu::{
    Color as DefaultColor, LoadOp, Operations, RenderPass, RenderPassColorAttachment,
    RenderPassDepthStencilAttachment, RenderPassDescriptor, StoreOp,
};

use crate::{
    bindings::texture::{
        format::{Color, Depth},
        Texture,
    },
    gpu::Gpu,
};

impl Gpu {
    pub fn render_pass(
        &self,
        texture: &Texture<Color>,
        depth: &Texture<Depth>,
        callback: impl FnOnce(&mut RenderPass),
    ) {
        self.immediate_dispatch(|encoder| {
            let manager = &self.binding_manager;

            let view = manager.get_resource(texture.id);
            let view = view.expect_texture_view();

            let depth = manager.get_resource(depth.id);
            let depth = depth.expect_texture_view();

            let mut render_pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(DefaultColor::BLACK),
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: depth,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.0),
                        store: StoreOp::Store,
                    }),
                    stencil_ops: Some(Operations {
                        load: LoadOp::Clear(0),
                        store: StoreOp::Store,
                    }),
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            callback(&mut render_pass);
        });
    }
}
