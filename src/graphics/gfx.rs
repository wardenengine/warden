use glam::Vec3;
use std::sync::Arc;
use wgpu::util::DeviceExt;
use winit::window::Window;

use crate::{
    graphics::texture::DepthTexture,
    math::transform::{Transform, TransformError},
    scene::camera::Camera3D,
};

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Zeroable, bytemuck::Pod)]
struct CameraUniform {
    view: [[f32; 4]; 4],
    projection: [[f32; 4]; 4],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct ModelUniform {
    model: [[f32; 4]; 4],
}
impl ModelUniform {
    pub fn from_transfrom(transform: &Transform) -> Self {
        Self {
            model: transform.model_matrix().to_cols_array_2d(),
        }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    // f32 values for both position and color
    position: [f32; 3],
    color: [f32; 3],
}

impl Vertex {
    const ATTRIBUTE: [wgpu::VertexAttribute; 2] = wgpu::vertex_attr_array![
    0 => Float32x3,
    1 => Float32x3,
    ];
    fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Self>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &Self::ATTRIBUTE,
        }
    }
}

pub struct Gfx {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline_render: wgpu::RenderPipeline,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,

    index_count: u32,

    depth_texture: DepthTexture,

    camera_3d: Camera3D,
    camera_buffer: wgpu::Buffer,
    camera_bind_group: wgpu::BindGroup,

    //model bind group
    transform: Transform,
    model_buffer: wgpu::Buffer,
    model_bind_group: wgpu::BindGroup,
}

impl Gfx {
    pub fn new(window: Arc<Window>) -> Result<Self, TransformError> {
        let size = window.inner_size();
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let surface = instance.create_surface(window).unwrap();
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .expect("no suitable GPU adapter");

        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                .expect("failed to create device");

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Triangle Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/triangle.wgsl").into()),
        });

        let config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .expect("surface not supported by adapter");
        surface.configure(&device, &config);

        // let vertices = [
        //     // Back face (Z = -1)
        //     Vertex {
        //         position: [-1.0, -1.0, -1.0],
        //         color: [0.5, 0.5, 0.5],
        //     },
        //     Vertex {
        //         position: [1.0, -1.0, -1.0],
        //         color: [0.5, 0.5, 0.5],
        //     },
        //     Vertex {
        //         position: [1.0, 1.0, -1.0],
        //         color: [0.5, 0.5, 0.5],
        //     },
        //     Vertex {
        //         position: [-1.0, 1.0, -1.0],
        //         color: [0.5, 0.5, 0.5],
        //     },
        //     // Front face (Z = +1)
        //     Vertex {
        //         position: [-1.0, -1.0, 1.0],
        //         color: [0.5, 0.5, 0.5],
        //     },
        //     Vertex {
        //         position: [1.0, -1.0, 1.0],
        //         color: [0.5, 0.5, 0.5],
        //     },
        //     Vertex {
        //         position: [1.0, 1.0, 1.0],
        //         color: [0.5, 0.5, 0.5],
        //     },
        //     Vertex {
        //         position: [-1.0, 1.0, 1.0],
        //         color: [0.5, 0.5, 0.5],
        //     },
        // ];

        let aspect_ratio = config.width as f32 / config.height as f32;
        let mut camera_3d = Camera3D::new();
        camera_3d.recalculate_projection(aspect_ratio);
        let camera_uniform = CameraUniform {
            view: camera_3d.view_matrix.to_cols_array_2d(),
            projection: camera_3d.projection_matrix.to_cols_array_2d(),
        };

        // let indices: [u16; 36] = [
        //     0, 1, 2, 0, 2, 3, // Back face
        //     4, 5, 6, 4, 6, 7, // Front face
        //     0, 3, 7, 0, 7, 4, // Left face
        //     1, 5, 6, 1, 6, 2, // Right face
        //     0, 4, 5, 0, 5, 1, // Bottom face
        //     3, 2, 6, 3, 6, 7, // Top face
        // ];
        let vertices: [Vertex; 24] = [
            // Back face (Z = -1.0) - Dark
            Vertex {
                position: [-1.0, -1.0, -1.0],
                color: [0.08, 0.08, 0.08],
            },
            Vertex {
                position: [1.0, -1.0, -1.0],
                color: [0.08, 0.08, 0.08],
            },
            Vertex {
                position: [1.0, 1.0, -1.0],
                color: [0.08, 0.08, 0.08],
            },
            Vertex {
                position: [-1.0, 1.0, -1.0],
                color: [0.08, 0.08, 0.08],
            },
            // Front face (Z = +1.0) - Charcoal
            Vertex {
                position: [-1.0, -1.0, 1.0],
                color: [0.16, 0.16, 0.16],
            },
            Vertex {
                position: [1.0, -1.0, 1.0],
                color: [0.16, 0.16, 0.16],
            },
            Vertex {
                position: [1.0, 1.0, 1.0],
                color: [0.16, 0.16, 0.16],
            },
            Vertex {
                position: [-1.0, 1.0, 1.0],
                color: [0.16, 0.16, 0.16],
            },
            // Left face (X = -1.0) - Dark charcoal
            Vertex {
                position: [-1.0, -1.0, -1.0],
                color: [0.10, 0.10, 0.10],
            },
            Vertex {
                position: [-1.0, 1.0, -1.0],
                color: [0.10, 0.10, 0.10],
            },
            Vertex {
                position: [-1.0, 1.0, 1.0],
                color: [0.10, 0.10, 0.10],
            },
            Vertex {
                position: [-1.0, -1.0, 1.0],
                color: [0.10, 0.10, 0.10],
            },
            // Right face (X = +1.0) - Medium charcoal
            Vertex {
                position: [1.0, -1.0, -1.0],
                color: [0.12, 0.12, 0.12],
            },
            Vertex {
                position: [1.0, -1.0, 1.0],
                color: [0.12, 0.12, 0.12],
            },
            Vertex {
                position: [1.0, 1.0, 1.0],
                color: [0.12, 0.12, 0.12],
            },
            Vertex {
                position: [1.0, 1.0, -1.0],
                color: [0.12, 0.12, 0.12],
            },
            // Bottom face (Y = -1.0) - Nearly black
            Vertex {
                position: [-1.0, -1.0, -1.0],
                color: [0.06, 0.06, 0.06],
            },
            Vertex {
                position: [-1.0, -1.0, 1.0],
                color: [0.06, 0.06, 0.06],
            },
            Vertex {
                position: [1.0, -1.0, 1.0],
                color: [0.06, 0.06, 0.06],
            },
            Vertex {
                position: [1.0, -1.0, -1.0],
                color: [0.06, 0.06, 0.06],
            },
            // Top face (Y = +1.0) - Lighter charcoal
            Vertex {
                position: [-1.0, 1.0, -1.0],
                color: [0.22, 0.22, 0.22],
            },
            Vertex {
                position: [1.0, 1.0, -1.0],
                color: [0.22, 0.22, 0.22],
            },
            Vertex {
                position: [1.0, 1.0, 1.0],
                color: [0.22, 0.22, 0.22],
            },
            Vertex {
                position: [-1.0, 1.0, 1.0],
                color: [0.22, 0.22, 0.22],
            },
        ];

        let indices: [u16; 36] = [
            0, 1, 2, 0, 2, 3, // Back face
            4, 5, 6, 4, 6, 7, // Front face
            8, 9, 10, 8, 10, 11, // Left face
            12, 13, 14, 12, 14, 15, // Right face
            16, 17, 18, 16, 18, 19, // Bottom face
            20, 21, 22, 20, 22, 23, // Top face
        ];
        let index_count = indices.len() as u32;

        let rotation = Transform::from_euler_degrees(45.0, 50.0, 90.0)?;

        let position = Vec3::new(0.0, 0.0, 0.0);
        // let scale = Vec3::splat(2.0);
        let transform = Transform::from_position_rotation(position, rotation);
        // let transform = Transform::new(position, rotation, scale);

        let model_data = ModelUniform::from_transfrom(&transform);

        // test

        println!(" this is model test from gfx {:?}", model_data);

        // vertex buffer
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Triangleh Vertex Buffer"),
            contents: bytemuck::cast_slice(&vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        // index buffer
        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Triangle Index Buffer"),
            contents: bytemuck::cast_slice(&indices),
            usage: wgpu::BufferUsages::INDEX,
        });
        // Camera buffer
        let camera_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Camera3D Uniform Buffer"),
            contents: bytemuck::bytes_of(&camera_uniform),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let camera_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Camera3D Bind Group Layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        let camera_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Camera Bind Group"),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            }],
            layout: &camera_bind_group_layout,
        });

        let model_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Model Buffer"),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            contents: bytemuck::cast_slice(&model_data.model),
        });

        let model_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Model Bind Group Layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: (wgpu::BufferBindingType::Uniform),
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },

                    count: None,
                }],
            });

        let model_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Model Bind Group"),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: model_buffer.as_entire_binding(),
            }],
            layout: &model_bind_group_layout,
        });
        // Depth Texture
        let depth_texture = DepthTexture::new(&device, config.width, config.height);

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Triangle Pipeline Layout"),
            bind_group_layouts: &[
                Some(&camera_bind_group_layout),
                Some(&model_bind_group_layout),
            ],
            immediate_size: 0,
        });

        let pipeline_render = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Triangle Render Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(Vertex::desc())],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),

            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                bias: wgpu::DepthBiasState::default(),
                stencil: wgpu::StencilState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        Ok(Self {
            surface,
            device,
            queue,
            config,
            pipeline_render,
            vertex_buffer,
            index_buffer,
            index_count,

            depth_texture,
            //camera buffer
            camera_3d,
            camera_buffer,
            camera_bind_group,

            //model bind group
            transform,
            model_buffer,
            model_bind_group,
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.config.width = width.max(1);
        self.config.height = height.max(1);
        self.depth_texture = DepthTexture::new(&self.device, self.config.width, self.config.height);

        let aspect_ratio = self.config.width as f32 / self.config.height as f32;

        self.camera_3d.recalculate_projection(aspect_ratio);

        let camera_uniform = CameraUniform {
            view: self.camera_3d.view_matrix.to_cols_array_2d(),
            projection: self.camera_3d.projection_matrix.to_cols_array_2d(),
        };

        let model_uniform = ModelUniform::from_transfrom(&self.transform);

        self.queue
            .write_buffer(&self.camera_buffer, 0, bytemuck::bytes_of(&camera_uniform));

        self.queue
            .write_buffer(&self.model_buffer, 0, bytemuck::bytes_of(&model_uniform));

        self.surface.configure(&self.device, &self.config);
    }

    pub fn render(&mut self) {
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) => f,
            wgpu::CurrentSurfaceTexture::Suboptimal(f) => {
                self.surface.configure(&self.device, &self.config);
                f
            }
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.config);
                return;
            }

            wgpu::CurrentSurfaceTexture::Lost => panic!("surface lost"),
            _ => return,
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("clear pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_texture.view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            render_pass.set_pipeline(&self.pipeline_render);
            render_pass.set_bind_group(0, &self.camera_bind_group, &[]);
            render_pass.set_bind_group(1, &self.model_bind_group, &[]);
            render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);

            render_pass.draw_indexed(0..self.index_count, 0, 0..1);
        }
        self.queue.submit([encoder.finish()]);
        self.queue.present(frame);
    }
}
