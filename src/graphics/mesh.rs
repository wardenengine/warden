use std::{f32::consts::TAU, path::Path};

use glam::Vec3;
use gltf::{import, mesh::Mode};
use wgpu::{PrimitiveTopology::TriangleList, util::DeviceExt};

use crate::{
    graphics::{gfx::ModelUniform, vertex::Vertex},
    math::transform::Transform,
};
pub struct MeshData {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
}
impl MeshData {
    pub fn new(vertices: Vec<Vertex>, indices: Vec<u32>) -> Self {
        Self {
            vertices: vertices,
            indices: indices,
        }
    }
}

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
    Circle { radius: f32, segment: u32 },
    // Sphere,
    // Cone,
    // Cylinder,
}

impl Primitive {
    pub fn generate(self) -> MeshData {
        match self {
            Primitive::Cube => Self::draw_cube(),
            Primitive::Triangle => Self::draw_triangle(),
            Primitive::Quad { width, height } => Self::draw_quad(width, height),
            Primitive::Circle { radius, segment } => Self::draw_circle(radius, segment),
        }
    }

    fn draw_quad(width: f32, height: f32) -> MeshData {
        let t = Vec3::new(width, height, 0.0);

        let mut vertices = vec![
            Vertex {
                position: [-0.5, -0.5, 0.0],
                color: [0.5, 0.5, 0.0],
                normal: [0.0, 0.0, 1.0],
                uv: [0.0, 0.0],
            },
            Vertex {
                position: [0.5, -0.5, 0.0],
                color: [0.5, 0.5, 0.0],
                normal: [0.0, 0.0, 1.0],
                uv: [0.0, 0.0],
            },
            Vertex {
                position: [0.5, 0.5, 0.0],
                color: [0.5, 0.5, 0.0],
                normal: [0.0, 0.0, 1.0],
                uv: [0.0, 0.0],
            },
            Vertex {
                position: [-0.5, 0.5, 0.0],
                color: [0.5, 0.5, 0.0],
                normal: [0.0, 0.0, 1.0],
                uv: [0.0, 0.0],
            },
        ];
        for vertex in &mut vertices {
            vertex.position = (Vec3::from_array(vertex.position) * t).to_array();
        }
        let indices = vec![0, 1, 2, 0, 2, 3];
        MeshData::new(vertices, indices)
    }

    fn draw_circle(radius: f32, segments: u32) -> MeshData {
        // At least 3 segments are needed to form a closed 2D shape
        let segments = segments.max(3);

        let mut vertices = Vec::with_capacity((segments + 1) as usize);
        let mut indices = Vec::with_capacity((segments * 3) as usize);

        // 1. Center vertex (index 0)
        vertices.push(Vertex {
            position: [0.0, 0.0, 0.0],
            color: [0.5, 0.5, 0.5],
            normal: [0.0, 0.0, 1.0],
            uv: [0.0, 0.0],
        });

        // 2. Perimeter vertices (indices 1..=segments)
        for i in 0..segments {
            let angle = (i as f32 / segments as f32) * TAU;
            let x = radius * angle.cos();
            let y = radius * angle.sin();

            vertices.push(Vertex {
                position: [x, y, 0.0],
                color: [0.5, 0.5, 0.5],
                normal: [0.0, 0.0, 1.0],
                uv: [0.0, 0.0],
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
        MeshData::new(vertices, indices)
    }

    fn draw_triangle() -> MeshData {
        let vertices = vec![
            Vertex {
                position: [0.0, 0.5, 0.0],
                color: [1.0, 0.0, 0.0],
                normal: [1.0, 0.0, 1.0],
                uv: [0.0, 0.0],
            },
            Vertex {
                position: [-0.5, -0.5, 0.0],
                color: [0.0, 1.0, 0.0],
                normal: [1.0, 0.0, 1.0],
                uv: [0.0, 0.0],
            },
            Vertex {
                position: [0.5, -0.5, 0.0],
                color: [0.0, 0.0, 1.0],
                normal: [1.0, 0.0, 1.0],
                uv: [0.0, 0.0],
            },
        ];
        let indices = vec![0, 1, 2];
        MeshData::new(vertices, indices)
    }
    fn draw_cube() -> MeshData {
        let vertices = vec![
            // Forward face (Z = -1.0) - Dark
            Vertex {
                position: [-1.0, -1.0, -1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, 0.0, -1.0],
                uv: [0.0, 0.0],
            },
            Vertex {
                position: [1.0, -1.0, -1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, 0.0, -1.0],
                uv: [0.0, 0.0],
            },
            Vertex {
                position: [1.0, 1.0, -1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, 0.0, -1.0],
                uv: [0.0, 0.0],
            },
            Vertex {
                position: [-1.0, 1.0, -1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, 0.0, -1.0],
                uv: [0.0, 0.0],
            },
            // Backward face (Z = +1.0) - Charcoal
            Vertex {
                position: [-1.0, -1.0, 1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, 0.0, 1.0],
                uv: [0.0, 0.0],
            },
            Vertex {
                position: [1.0, -1.0, 1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, 0.0, 1.0],
                uv: [0.0, 0.0],
            },
            Vertex {
                position: [1.0, 1.0, 1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, 0.0, 1.0],
                uv: [0.0, 0.0],
            },
            Vertex {
                position: [-1.0, 1.0, 1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, 0.0, 1.0],
                uv: [0.0, 0.0],
            },
            // Left face (X = -1.0) - Dark charcoal
            Vertex {
                position: [-1.0, -1.0, -1.0],
                color: [0.3, 0.3, 0.3],
                normal: [-1.0, 0.0, 0.0],
                uv: [0.0, 0.0],
            },
            Vertex {
                position: [-1.0, 1.0, -1.0],
                color: [0.3, 0.3, 0.3],
                normal: [-1.0, 0.0, 0.0],
                uv: [0.0, 0.0],
            },
            Vertex {
                position: [-1.0, 1.0, 1.0],
                color: [0.3, 0.3, 0.3],
                normal: [-1.0, 0.0, 0.0],
                uv: [0.0, 0.0],
            },
            Vertex {
                position: [-1.0, -1.0, 1.0],
                color: [0.3, 0.3, 0.3],
                normal: [-1.0, 0.0, 0.0],
                uv: [0.0, 0.0],
            },
            // Right face (X = +1.0) - Medium charcoal
            Vertex {
                position: [1.0, -1.0, -1.0],
                color: [0.3, 0.3, 0.3],
                normal: [1.0, 0.0, 0.0],
                uv: [0.0, 0.0],
            },
            Vertex {
                position: [1.0, -1.0, 1.0],
                color: [0.3, 0.3, 0.3],
                normal: [1.0, 0.0, 0.0],
                uv: [0.0, 0.0],
            },
            Vertex {
                position: [1.0, 1.0, 1.0],
                color: [0.3, 0.3, 0.3],
                normal: [1.0, 0.0, 0.0],
                uv: [0.0, 0.0],
            },
            Vertex {
                position: [1.0, 1.0, -1.0],
                color: [0.3, 0.3, 0.3],
                normal: [1.0, 0.0, 0.0],
                uv: [0.0, 0.0],
            },
            // Bottom face (Y = -1.0) - Nearly black
            Vertex {
                position: [-1.0, -1.0, -1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, -1.0, 0.0],
                uv: [0.0, 0.0],
            },
            Vertex {
                position: [-1.0, -1.0, 1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, -1.0, 0.0],
                uv: [0.0, 0.0],
            },
            Vertex {
                position: [1.0, -1.0, 1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, -1.0, 0.0],
                uv: [0.0, 0.0],
            },
            Vertex {
                position: [1.0, -1.0, -1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, -1.0, 0.0],
                uv: [0.0, 0.0],
            },
            // Top face (Y = +1.0) - Lighter charcoal
            Vertex {
                position: [-1.0, 1.0, -1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, 1.0, 0.0],
                uv: [0.0, 0.0],
            },
            Vertex {
                position: [1.0, 1.0, -1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, 1.0, 0.0],
                uv: [0.0, 0.0],
            },
            Vertex {
                position: [1.0, 1.0, 1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, 1.0, 0.0],
                uv: [0.0, 0.0],
            },
            Vertex {
                position: [-1.0, 1.0, 1.0],
                color: [0.3, 0.3, 0.3],
                normal: [0.0, 1.0, 0.0],
                uv: [0.0, 0.0],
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

        MeshData::new(vertices, indices)
    }
}

///cusom mesh loader

#[derive(Debug, Clone)]
pub struct Mesh {
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    index_count: u32,
}

impl Mesh {
    pub fn new(device: &wgpu::Device, meshdata: &MeshData) -> Self {
        let index_count = meshdata.indices.len() as u32;

        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Mesh Vertex Buffer"),
            contents: bytemuck::cast_slice(&meshdata.vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        // index buffer
        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Mesh Index Buffer"),
            contents: bytemuck::cast_slice(&meshdata.indices),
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

pub struct AssetLoader {
    pub meshes: Vec<MeshData>,
}

impl AssetLoader {
    pub fn new<P: AsRef<Path>>(asset_path: P) -> Result<Self, Box<dyn std::error::Error>> {
        let path: &Path = asset_path.as_ref();

        println!("{:?}", path);

        let (gltf, buffers, images) = import(path)?;

        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        for meshs in gltf.meshes() {
            for primitive in meshs.primitives() {
                println!("- Primitive #{}", primitive.index());
                let reader = primitive.reader(|buffer| Some(&buffers[buffer.index()]));

                let material = primitive.material();

                println!("Material index: {:?}", material.index());

                let pbr = material.pbr_metallic_roughness();

                println!("Base color: {:?}", pbr.base_color_factor());
                println!("Metallic: {}", pbr.metallic_factor());
                println!("Roughness: {}", pbr.roughness_factor());

                for (i, image) in images.iter().enumerate() {
                    println!(
                        "Image {i}: {}x{} {:?}",
                        image.width, image.height, image.format
                    );
                }

                println!(
                    "Base color texture: {:?}",
                    pbr.base_color_texture().is_some()
                );
                if let Some(info) = pbr.base_color_texture() {
                    println!("Texture index: {}", info.texture().index());
                    println!("UV set: {}", info.tex_coord());

                    let texture = info.texture();

                    println!("Texture index: {}", texture.index());
                    println!("Image source index: {}", texture.source().index());
                    println!("Sampler index: {:?}", texture.sampler().index());
                }

                let position: Vec<[f32; 3]> = match reader.read_positions() {
                    Some(iter) => iter.collect(),
                    None => continue,
                };
                let color: Vec<[f32; 3]> = reader
                    .read_colors(0)
                    .map(|iter| iter.into_rgb_f32().collect())
                    .unwrap_or_else(|| vec![[1.0, 1.0, 1.0]; position.len()]);
                let normal: Vec<[f32; 3]> = reader
                    .read_normals()
                    .map(|iter| iter.collect())
                    .unwrap_or_else(|| vec![[0.0, 1.0, 0.0]; position.len()]);
                let uv: Vec<[f32; 2]> = reader
                    .read_tex_coords(0)
                    .map(|iter| iter.into_f32().collect())
                    .unwrap_or_else(|| vec![[0.0, 0.0]; position.len()]);

                let vertex_offset = vertices.len() as u32;

                for i in 0..position.len() {
                    vertices.push(Vertex {
                        position: position[i],
                        color: color[i],
                        normal: normal[i],
                        uv: uv[i],
                    });
                }

                if let Some(indice_v) = reader.read_indices() {
                    indices.extend(indice_v.into_u32().map(|idx| idx + vertex_offset));
                } else {
                    indices.extend(0..position.len() as u32);
                }
            }
        }
        let mut meshes = Vec::new();
        meshes.push(MeshData::new(vertices, indices));
        Ok(Self { meshes })
    }
}
