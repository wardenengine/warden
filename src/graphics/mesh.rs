use std::f32::consts::TAU;

use glam::Vec3;
use wgpu::util::DeviceExt;

use crate::graphics::vertex::Vertex;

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
            },
            Vertex {
                position: [0.5, -0.5, 0.0],
                color: [0.5, 0.5, 0.0],
            },
            Vertex {
                position: [0.5, 0.5, 0.0],
                color: [0.5, 0.5, 0.0],
            },
            Vertex {
                position: [-0.5, 0.5, 0.0],
                color: [0.5, 0.5, 0.0],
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
        });

        // 2. Perimeter vertices (indices 1..=segments)
        for i in 0..segments {
            let angle = (i as f32 / segments as f32) * TAU;
            let x = radius * angle.cos();
            let y = radius * angle.sin();

            vertices.push(Vertex {
                position: [x, y, 0.0],
                color: [0.5, 0.5, 0.5],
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
            },
            Vertex {
                position: [-0.5, -0.5, 0.0],
                color: [0.0, 1.0, 0.0],
            },
            Vertex {
                position: [0.5, -0.5, 0.0],
                color: [0.0, 0.0, 1.0],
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
            // Backward face (Z = +1.0) - Charcoal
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

        let indices = vec![
            // Z = -1.0 face (Camera-facing) - CCW
            0, 1, 2, 0, 2, 3, // Z = +1.0 face (Away from camera) - Fixed to CCW
            5, 4, 7, 5, 7, 6, // Left face (X = -1.0) - Fixed to CCW
            11, 8, 9, 11, 9, 10, // Right face (X = +1.0) - CCW
            12, 13, 14, 12, 14, 15, // Bottom face (Y = -1.0) - Fixed to CCW
            17, 18, 19, 17, 19, 16, // Top face (Y = +1.0) - CCW
            20, 21, 22, 20, 22, 23,
        ];

        (vertices, indices)
    }
}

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
