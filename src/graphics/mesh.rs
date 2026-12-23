use std::f32::consts::TAU;

use glam::Vec3;
use wgpu::util::DeviceExt;

use crate::{
    graphics::{gfx::ModelUniform, vertex::Vertex},
    math::transform::Transform,
};

/// each render object holds its own transform
#[derive(Debug)]
pub struct RenderObject {
    pub mesh: Mesh,
    pub transform: Transform,

    //model bind group
    pub model_buffer: wgpu::Buffer,
    pub model_bind_group: wgpu::BindGroup,
}

impl RenderObject {
    pub fn new(
        device: &wgpu::Device,
        mesh: &Mesh,
        transform: Transform,
        model_bind_group_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        let model_matrix = transform.model_matrix();

        let model_data = ModelUniform::from_transfrom(&model_matrix);

        let model_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Model Buffer"),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            contents: bytemuck::cast_slice(&[model_data]),
        });

        let model_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Model Bind Group"),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: model_buffer.as_entire_binding(),
            }],
            layout: &model_bind_group_layout,
        });

        Self {
            mesh: mesh.clone(),
            transform,
            model_buffer,
            model_bind_group,
        }
    }
}
///ShapeType holds tolds the shape type
///and matches with the apropriate mesh data

pub enum Primitive {
    Triangle,
    Quad { width: f32, height: f32 },
    Cube,
    Circle { radius: f32, segment: u16 },
    // Sphere,
    // Cone,
    // Cylinder,
}

impl Primitive {
    pub fn generate(self) -> (Vec<Vertex>, Vec<u16>) {
        match self {
            Primitive::Cube => Self::draw_cube(),
            Primitive::Triangle => Self::draw_triangle(),
            Primitive::Quad { width, height } => Self::draw_quad(width, height),
            Primitive::Circle { radius, segment } => Self::draw_circle(radius, segment),
        }
    }

    fn draw_quad(width: f32, height: f32) -> (Vec<Vertex>, Vec<u16>) {
        let t = Vec3::new(width, height, 0.0);

        let mut vertices = vec![
            Vertex {
                position: [-0.5, -0.5, 0.0],
                color: [0.5, 0.5, 0.0],
                normal: [1.0, 0.0, 0.0],
            },
            Vertex {
                position: [0.5, -0.5, 0.0],
                color: [0.5, 0.5, 0.0],
                normal: [1.0, 0.0, 0.0],
            },
            Vertex {
                position: [0.5, 0.5, 0.0],
                color: [0.5, 0.5, 0.0],
                normal: [1.0, 0.0, 0.0],
            },
            Vertex {
                position: [-0.5, 0.5, 0.0],
                color: [0.5, 0.5, 0.0],
                normal: [1.0, 0.0, 0.0],
            },
        ];
        for vertex in &mut vertices {
            vertex.position = (Vec3::from_array(vertex.position) * t).to_array();
        }
        let indices = vec![0, 1, 2, 0, 2, 3];
        (vertices, indices)
    }

    fn draw_circle(radius: f32, segments: u16) -> (Vec<Vertex>, Vec<u16>) {
        // At least 3 segments are needed to form a closed 2D shape
        let segments = segments.max(3);

        let mut vertices = Vec::with_capacity((segments + 1) as usize);
        let mut indices = Vec::with_capacity((segments * 3) as usize);

        // 1. Center vertex (index 0)
        vertices.push(Vertex {
            position: [0.0, 0.0, 0.0],
            color: [0.5, 0.5, 0.5],
            normal: [1.0, 0.0, 0.0],
        });

        // 2. Perimeter vertices (indices 1..=segments)
        for i in 0..segments {
            let angle = (i as f32 / segments as f32) * TAU;
            let x = radius * angle.cos();
            let y = radius * angle.sin();

            vertices.push(Vertex {
                position: [x, y, 0.0],
                color: [0.5, 0.5, 0.5],
                normal: [1.0, 0.0, 0.0],
            });
        }

        // 3. Triangle fan indices (counter-clockwise winding)
        for i in 0..segments {
            let current = i + 1;
            let next = if i + 1 == segments { 1 } else { i + 2 };

            indices.push(0); // Center
            indices.push(current); // Current edge vertex
            indices.push(next); // Next edge vertex
        }

        (vertices, indices)
    }

    fn draw_triangle() -> (Vec<Vertex>, Vec<u16>) {
        let vertices = vec![
            Vertex {
                position: [0.0, 0.5, 0.0],
                color: [1.0, 0.0, 0.0],
                normal: [1.0, 0.0, 0.0],
            },
            Vertex {
                position: [-0.5, -0.5, 0.0],
                color: [0.0, 1.0, 0.0],
                normal: [1.0, 0.0, 0.0],
            },
            Vertex {
                position: [0.5, -0.5, 0.0],
                color: [0.0, 0.0, 1.0],
                normal: [1.0, 0.0, 0.0],
            },
        ];
        let indices = vec![0, 1, 2];
        (vertices, indices)
    }
    fn draw_cube() -> (Vec<Vertex>, Vec<u16>) {
        let vertices = vec![
            // Forward face (Z = -1.0) - Dark
            Vertex {
                position: [-1.0, -1.0, -1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, 0.0, -1.0],
            },
            Vertex {
                position: [1.0, -1.0, -1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, 0.0, -1.0],
            },
            Vertex {
                position: [1.0, 1.0, -1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, 0.0, -1.0],
            },
            Vertex {
                position: [-1.0, 1.0, -1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, 0.0, -1.0],
            },
            // Backward face (Z = +1.0) - Charcoal
            Vertex {
                position: [-1.0, -1.0, 1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, 0.0, 1.0],
            },
            Vertex {
                position: [1.0, -1.0, 1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, 0.0, 1.0],
            },
            Vertex {
                position: [1.0, 1.0, 1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, 0.0, 1.0],
            },
            Vertex {
                position: [-1.0, 1.0, 1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, 0.0, 1.0],
            },
            // Left face (X = -1.0) - Dark charcoal
            Vertex {
                position: [-1.0, -1.0, -1.0],
                color: [0.3, 0.3, 0.3],
                normal: [-1.0, 0.0, 0.0],
            },
            Vertex {
                position: [-1.0, 1.0, -1.0],
                color: [0.3, 0.3, 0.3],
                normal: [-1.0, 0.0, 0.0],
            },
            Vertex {
                position: [-1.0, 1.0, 1.0],
                color: [0.3, 0.3, 0.3],
                normal: [-1.0, 0.0, 0.0],
            },
            Vertex {
                position: [-1.0, -1.0, 1.0],
                color: [0.3, 0.3, 0.3],
                normal: [-1.0, 0.0, 0.0],
            },
            // Right face (X = +1.0) - Medium charcoal
            Vertex {
                position: [1.0, -1.0, -1.0],
                color: [0.3, 0.3, 0.3],
                normal: [1.0, 0.0, 0.0],
            },
            Vertex {
                position: [1.0, -1.0, 1.0],
                color: [0.3, 0.3, 0.3],
                normal: [1.0, 0.0, 0.0],
            },
            Vertex {
                position: [1.0, 1.0, 1.0],
                color: [0.3, 0.3, 0.3],
                normal: [1.0, 0.0, 0.0],
            },
            Vertex {
                position: [1.0, 1.0, -1.0],
                color: [0.3, 0.3, 0.3],
                normal: [1.0, 0.0, 0.0],
            },
            // Bottom face (Y = -1.0) - Nearly black
            Vertex {
                position: [-1.0, -1.0, -1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, -1.0, 0.0],
            },
            Vertex {
                position: [-1.0, -1.0, 1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, -1.0, 0.0],
            },
            Vertex {
                position: [1.0, -1.0, 1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, -1.0, 0.0],
            },
            Vertex {
                position: [1.0, -1.0, -1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, -1.0, 0.0],
            },
            // Top face (Y = +1.0) - Lighter charcoal
            Vertex {
                position: [-1.0, 1.0, -1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, 1.0, 0.0],
            },
            Vertex {
                position: [1.0, 1.0, -1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, 1.0, 0.0],
            },
            Vertex {
                position: [1.0, 1.0, 1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, 1.0, 0.0],
            },
            Vertex {
                position: [-1.0, 1.0, 1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, 1.0, 0.0],
            },
        ];

        let indices = vec![
            0, 2, 1, 0, 3, 2, // Forward face (Z = -1)
            5, 7, 4, 5, 6, 7, // Backward face (Z = +1)
            11, 9, 8, 11, 10, 9, // Left face (X = -1)
            12, 14, 13, 12, 15, 14, // Right face (X = +1)
            17, 19, 18, 17, 16, 19, // Bottom face (Y = -1)
            20, 22, 21, 20, 23, 22, // Top face (Y = +1)
        ];

        (vertices, indices)
    }
}
#[derive(Debug, Clone)]
pub struct Mesh {
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    index_count: u32,
}

impl Mesh {
    pub fn new(device: &wgpu::Device, vertices: &Vec<Vertex>, indices: &Vec<u16>) -> Self {
        let index_count = indices.len() as u32;

        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Mesh Vertex Buffer"),
            contents: bytemuck::cast_slice(&vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        // index buffer
        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Mesh Index Buffer"),
            contents: bytemuck::cast_slice(&indices),
            usage: wgpu::BufferUsages::INDEX,
        });
        Self {
            vertex_buffer,
            index_buffer,
            index_count,
        }
    }

    pub(crate) fn get_vertex_buffer(&self) -> &wgpu::Buffer {
        &self.vertex_buffer
    }
    pub(crate) fn get_index_buffer(&self) -> &wgpu::Buffer {
        &self.index_buffer
    }
    pub fn get_index_count(&self) -> u32 {
        self.index_count
    }
}
