use glam::{Mat4, Vec3, Vec4};
use std::sync::Arc;
use wgpu::util::DeviceExt;
use winit::window::Window;

use crate::{
    graphics::{
        mesh::{Mesh, MeshData, Primitive, RenderObject},
        texture::DepthTexture,
        vertex::Vertex,
    },
    math::transform::{self, Transform, TransformError},
    scene::{
        camera::Camera3D,
        light::{DirectionalLight, LightUniform},
    },
};

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Zeroable, bytemuck::Pod)]
struct CameraUniform {
    view: [[f32; 4]; 4],
    projection: [[f32; 4]; 4],
    position: [f32; 4],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ModelUniform {
    model: [[f32; 4]; 4],
}
impl ModelUniform {
    pub fn from_transfrom(model: &Mat4) -> Self {
        Self {
            model: model.to_cols_array_2d(),
        }
    }
}

pub struct Gfx {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline_render: wgpu::RenderPipeline,

    depth_texture: DepthTexture,

    camera_3d: Camera3D,
    camera_buffer: wgpu::Buffer,
    camera_bind_group: wgpu::BindGroup,
    model_bind_group_layout: wgpu::BindGroupLayout,
    render_objects: Vec<RenderObject>,
    //light
    light_buffer: wgpu::Buffer,
    light_bind_group: wgpu::BindGroup,
    light: DirectionalLight,
}

impl Gfx {
    pub fn create_primitive(&self, primitive: Primitive) -> Mesh {
        let meshdata = primitive.generate();

        Mesh::new(&self.device, &meshdata)
    }
    pub fn create_mesh(&self, meshdata: &MeshData) -> Mesh {
        Mesh::new(&self.device, meshdata)
    }

    pub fn create_render_object(&self, mesh: &Mesh, transform: Transform) -> RenderObject {
        RenderObject::new(&self.device, mesh, transform, &self.model_bind_group_layout)
    }
    pub fn add_render_object(&mut self, object: RenderObject) {
        self.render_objects.push(object);
    }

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

        let info = pollster::block_on(shader.get_compilation_info());
        for message in info.messages {
            println!("WGSL Error: {:?}", message);
        }

        let config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .expect("surface not supported by adapter");
        surface.configure(&device, &config);

        let aspect_ratio = config.width as f32 / config.height as f32;

        let mut camera_3d = Camera3D::new();

        camera_3d.recalculate_projection(aspect_ratio);

        let camera_uniform = CameraUniform {
            view: camera_3d.view_matrix.to_cols_array_2d(),
            projection: camera_3d.projection_matrix.to_cols_array_2d(),
            position: [
                camera_3d.position.x,
                camera_3d.position.y,
                camera_3d.position.z,
                0.0,
            ],
        };

        let light = DirectionalLight::new(Vec3::new(1.0, -1.0, -1.0), Vec3::ONE, 1.0, 0.15);

        let light_uniform = LightUniform::from(&light);

        let light_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("light_buffer"),
            contents: bytemuck::cast_slice(&[light_uniform]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let light_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Light Bind Group Layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });
        let light_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("light Bind Group"),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: light_buffer.as_entire_binding(),
            }],
            layout: &light_bind_group_layout,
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
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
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

        // Depth Texture
        let depth_texture = DepthTexture::new(&device, config.width, config.height);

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

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Mesh Pipeline Layout"),
            bind_group_layouts: &[
                Some(&camera_bind_group_layout),
                Some(&model_bind_group_layout),
                Some(&light_bind_group_layout),
            ],
            immediate_size: 0,
        });

        let pipeline_render = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Mesh Render Pipeline"),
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

            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
                unclipped_depth: false,
            },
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

            depth_texture,
            //camera buffer
            camera_3d,
            camera_buffer,
            camera_bind_group,
            model_bind_group_layout,
            render_objects: Vec::new(),

            light_buffer,
            light_bind_group,
            light,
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
            position: [
                self.camera_3d.position.x,
                self.camera_3d.position.y,
                self.camera_3d.position.z,
                0.0,
            ],
        };

        self.queue
            .write_buffer(&self.camera_buffer, 0, bytemuck::bytes_of(&camera_uniform));

        self.surface.configure(&self.device, &self.config);
    }

    pub fn render(&mut self, transform: &Transform) {
        for object in &self.render_objects {
            let model_data = ModelUniform::from_transfrom(&object.transform.model_matrix());
            self.queue
                .write_buffer(&object.model_buffer, 0, bytemuck::bytes_of(&model_data));
        }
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
            render_pass.set_bind_group(2, &self.light_bind_group, &[]);

            for object in &self.render_objects {
                render_pass.set_bind_group(1, &object.model_bind_group, &[]);

                render_pass.set_vertex_buffer(0, object.mesh.get_vertex_buffer().slice(..));

                render_pass.set_index_buffer(
                    object.mesh.get_index_buffer().slice(..),
                    wgpu::IndexFormat::Uint32,
                );

                render_pass.draw_indexed(0..object.mesh.get_index_count(), 0, 0..1);
            }
        }
        self.queue.submit([encoder.finish()]);
        self.queue.present(frame);
    }
}
