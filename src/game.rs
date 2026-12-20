use glam::{Quat, Vec3};

use crate::{
    graphics::{gfx::Gfx, mesh::Primitive},
    math::transform::Transform,
};
pub struct Game {
    pub transform: Transform,
    pub velocity: Vec3,
}

impl Game {
    pub fn new() -> Self {
        Self {
            transform: Transform::new(Vec3::ZERO, Quat::IDENTITY, Vec3::ONE),
            velocity: Vec3::new(1.0, 0.0, 0.0),
        }
    }
    pub fn init(&mut self, gfx: &mut Gfx) {
        let cube = gfx.create_mesh(Primitive::Cube);
        self.transform = Transform::new(Vec3::ZERO, Quat::IDENTITY, Vec3::ONE);

        self.velocity = Vec3::new(0.5, 1.0, 0.5);

        gfx.submit(cube);
    }
    pub fn update(&mut self, delta_time: f32) {
        self.transform.rotate(self.velocity * delta_time);
    }
}
