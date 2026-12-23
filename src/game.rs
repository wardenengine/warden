use glam::{Quat, Vec3};
use winit::dpi::Position;

use crate::{
    graphics::{
        gfx::Gfx,
        mesh::{Mesh, Primitive, RenderObject},
    },
    math::transform::Transform,
};
pub struct Game {
    pub transform: Transform,
    pub angular_velocity: Vec3,
}

impl Game {
    pub fn new() -> Self {
        Self {
            transform: Transform::new(),
            angular_velocity: Vec3::new(1.0, 0.0, 0.0),
        }
    }
    pub fn init(&mut self, gfx: &mut Gfx) {
        let cube_position = Vec3::new(1.0, 2.0, 0.0);
        let cube_rotation = Vec3::new(0.5, 1.0, 0.5);

        let position = Vec3::new(-1.0, 0.0, -1.0);

        let rotation = Vec3::new(0.5, 1.0, 0.5);

        let mesh1 = gfx.create_mesh(Primitive::Cube);
        let mesh2 = gfx.create_mesh(Primitive::Cube);

        let object = gfx.create_render_object(
            &mesh1,
            self.transform.from_position_rotation(position, rotation),
        );

        let object_1 = gfx.create_render_object(
            &mesh2,
            object
                .transform
                .from_position_rotation(cube_position, cube_rotation),
        );

        gfx.add_render_object(object_1);
        gfx.add_render_object(object);
    }
    pub fn update(&mut self, delta_time: f32) {}
}
