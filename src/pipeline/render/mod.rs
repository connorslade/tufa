use std::ops::Range;

use consts::VERTEX_BUFFER_LAYOUT;
use encase::{internal::WriteInto, ShaderType, StorageBuffer};
use nalgebra::{Vector2, Vector4};
use wgpu::{
    BindGroup, BindGroupLayoutDescriptor, BindGroupLayoutEntry, BlendComponent, BlendState,
    ColorTargetState, ColorWrites, CompareFunction, DepthBiasState, DepthStencilState,
    FragmentState, IndexFormat, MultisampleState, PipelineCompilationOptions,
    PipelineLayoutDescriptor, PrimitiveState, PrimitiveTopology, PushConstantRange, RenderPass,
    ShaderModule, ShaderModuleDescriptor, ShaderStages, StencilState, VertexBufferLayout,
    VertexState,
};

use crate::{
    bindings::{
        buffer::{IndexBuffer, VertexBuffer},
        Bindable, BindableResourceId,
    },
    gpu::Gpu,
    misc::ids::PipelineId,
    DEPTH_TEXTURE_FORMAT, TEXTURE_FORMAT,
};

use super::PipelineStatus;
pub mod consts;
pub mod pass;

#[derive(Clone, Debug, ShaderType)]
pub struct Vertex {
    pub position: Vector4<f32>,
    pub uv: Vector2<f32>,
}

impl Vertex {
    pub const fn new(position: Vector4<f32>, uv: Vector2<f32>) -> Self {
        Self { position, uv }
    }
}

pub struct RenderPipeline {
    gpu: Gpu,

    id: PipelineId,
    pipeline: wgpu::RenderPipeline,
    entries: Vec<BindableResourceId>,
    bind_group: BindGroup,

    push_constants: Option<Vec<u8>>,
}

#[derive(Clone)]
pub struct RenderPipelineBuilder {
    gpu: Gpu,

    module: ShaderModule,
    vertex_layout: VertexBufferLayout<'static>,
    instance_layout: Option<VertexBufferLayout<'static>>,
    bind_group_layout: Vec<BindGroupLayoutEntry>,
    bind_group: Vec<BindableResourceId>,

    topology: PrimitiveTopology,
    depth_compare: CompareFunction,
    push_constants: Option<u32>,
}

impl RenderPipeline {
    fn recreate_bind_group(&mut self) {
        if self.gpu.binding_manager.get_pipeline(self.id).dirty {
            self.bind_group = self.gpu.binding_manager.create_bind_group(
                &self.gpu.device,
                &self.pipeline.get_bind_group_layout(0),
                &self.entries,
            );
        }
    }

    pub fn set_push_constants<T: ShaderType + WriteInto>(&mut self, data: &T) {
        let mut bytes = Vec::new();
        let mut storage = StorageBuffer::new(&mut bytes);
        storage.write(data).unwrap();

        self.push_constants = Some(bytes);
    }

    fn init_pass(&mut self, render_pass: &mut RenderPass) {
        render_pass.set_pipeline(&self.pipeline);
        render_pass.set_bind_group(0, Some(&self.bind_group), &[]);
        if let Some(data) = &self.push_constants {
            render_pass.set_push_constants(ShaderStages::VERTEX_FRAGMENT, 0, data);
        }
    }

    pub fn draw<T>(
        &mut self,
        render_pass: &mut RenderPass,
        index: &IndexBuffer,
        vertex: &VertexBuffer<T>,
        indices: Range<u32>,
    ) {
        self.recreate_bind_group();
        self.init_pass(render_pass);

        render_pass.set_index_buffer(index.get().slice(..), IndexFormat::Uint32);
        render_pass.set_vertex_buffer(0, vertex.get().slice(..));
        render_pass.draw_indexed(indices, 0, 0..1);
    }

    pub fn draw_quad(&mut self, render_pass: &mut RenderPass, instances: Range<u32>) {
        self.recreate_bind_group();
        self.init_pass(render_pass);

        let (vertex, index) = self.gpu.default_buffers();
        render_pass.set_index_buffer(index.get().slice(..), IndexFormat::Uint32);
        render_pass.set_vertex_buffer(0, vertex.get().slice(..));
        render_pass.draw_indexed(0..6, 0, instances);
    }

    pub fn instance_quad<T>(
        &mut self,
        render_pass: &mut RenderPass,
        instances: &VertexBuffer<T>,
        range: Range<u32>,
    ) {
        self.recreate_bind_group();
        self.init_pass(render_pass);

        let (vertex, index) = self.gpu.default_buffers();
        render_pass.set_index_buffer(index.get().slice(..), IndexFormat::Uint32);
        render_pass.set_vertex_buffer(0, vertex.get().slice(..));
        render_pass.set_vertex_buffer(1, instances.get().slice(..));
        render_pass.draw_indexed(0..6, 0, range);
    }
}

impl RenderPipelineBuilder {
    pub fn bind(mut self, entry: &impl Bindable, visibility: ShaderStages) -> Self {
        let binding = self.bind_group.len() as u32;

        self.bind_group.push(entry.resource_id());
        self.bind_group_layout.push(BindGroupLayoutEntry {
            binding,
            visibility,
            ty: entry.binding_type(),
            count: entry.count(),
        });

        self
    }

    pub fn vertex_layout(mut self, layout: VertexBufferLayout<'static>) -> Self {
        self.vertex_layout = layout;
        self
    }

    pub fn instance_layout(mut self, layout: VertexBufferLayout<'static>) -> Self {
        self.instance_layout = Some(layout);
        self
    }

    pub fn depth_compare(mut self, compare: CompareFunction) -> Self {
        self.depth_compare = compare;
        self
    }

    pub fn topology(mut self, topology: PrimitiveTopology) -> Self {
        self.topology = topology;
        self
    }

    pub fn push_constants<T: ShaderType>(mut self) -> Self {
        self.push_constants = Some(T::min_size().get() as u32);
        self
    }

    pub fn finish(self) -> RenderPipeline {
        let device = &self.gpu.device;

        let bind_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: None,
            entries: &self.bind_group_layout,
        });

        let mut push_constant_ranges = Vec::new();
        if let Some(bytes) = self.push_constants {
            push_constant_ranges.push(PushConstantRange {
                stages: ShaderStages::VERTEX_FRAGMENT,
                range: 0..bytes,
            });
        }

        let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[&bind_group_layout],
            push_constant_ranges: &push_constant_ranges,
        });

        let mut vertex_buffers = vec![self.vertex_layout];
        if let Some(layout) = self.instance_layout {
            vertex_buffers.push(layout);
        }

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&layout),
            vertex: VertexState {
                module: &self.module,
                entry_point: Some("vert"),
                buffers: &vertex_buffers,
                compilation_options: PipelineCompilationOptions::default(),
            },
            fragment: Some(FragmentState {
                module: &self.module,
                entry_point: Some("frag"),
                targets: &[Some(ColorTargetState {
                    format: TEXTURE_FORMAT,
                    blend: Some(BlendState {
                        color: BlendComponent::OVER,
                        alpha: BlendComponent::OVER,
                    }),
                    write_mask: ColorWrites::all(),
                })],
                compilation_options: PipelineCompilationOptions::default(),
            }),
            primitive: PrimitiveState {
                topology: self.topology,
                ..PrimitiveState::default()
            },
            depth_stencil: Some(DepthStencilState {
                format: DEPTH_TEXTURE_FORMAT,
                depth_write_enabled: true,
                depth_compare: self.depth_compare,
                stencil: StencilState::default(),
                bias: DepthBiasState::default(),
            }),
            multisample: MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let bind_group = self.gpu.binding_manager.create_bind_group(
            &self.gpu.device,
            &pipeline.get_bind_group_layout(0),
            &self.bind_group,
        );

        let id = PipelineId::new();
        self.gpu.binding_manager.add_pipeline(
            id,
            PipelineStatus {
                resources: self.bind_group.clone(),
                dirty: false,
            },
        );

        RenderPipeline {
            gpu: self.gpu,
            id,
            pipeline,
            bind_group,
            entries: self.bind_group,
            push_constants: None,
        }
    }
}

impl Gpu {
    pub fn render_pipeline(&self, source: ShaderModuleDescriptor) -> RenderPipelineBuilder {
        let module = self.device.create_shader_module(source);

        RenderPipelineBuilder {
            gpu: self.clone(),
            module,
            vertex_layout: VERTEX_BUFFER_LAYOUT,
            instance_layout: None,
            bind_group_layout: Vec::new(),
            bind_group: Vec::new(),

            topology: PrimitiveTopology::TriangleList,
            depth_compare: CompareFunction::LessEqual,
            push_constants: None,
        }
    }
}

impl Drop for RenderPipeline {
    fn drop(&mut self) {
        self.gpu.binding_manager.remove_pipeline(self.id);
    }
}
