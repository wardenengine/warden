use glam::Vec3;
use gltf::Gltf;

use crate::{
    graphics::{
        gfx::Gfx,
        mesh::{AssetLoader, Mesh, Primitive},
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
        let cube_position = Vec3::new(0.0, 0.0, 0.0);
        let cube_rotation = Vec3::new(0.0, 0.0, 0.0);

        let position = Vec3::new(0.0, 0.0, 0.0);

        let rotation = Vec3::new(0.0, 0.0, 0.0);

        self.angular_velocity = Vec3::new(5.0, 0.0, 0.0);

        // let mesh2 = gfx.create_mesh(Primitive::Quad {
        //     width: 3.0,
        //     height: 3.0,
        // });
        let meshdata =
            AssetLoader::new("asset/DamagedHelmet.gltf").expect("faild to load the mesh");
        let helmet = gfx.create_mesh(&meshdata.meshes[0]);

        let object = gfx.create_render_object(
            &helmet,
            Transform::from_position_rotation(&self.transform, cube_position, cube_rotation),
        );

        // test

        //test

        // let object_1 = gfx.create_render_object(
        //     &mesh2,
        //     Transform::from_position_rotation(&self.transform, position, rotation),
        // );

        // gfx.add_render_object(object_1);
        gfx.add_render_object(object);
    }
    pub fn update(&mut self, delta_time: f32) {
        // If from_position_rotation expects radians:
        self.transform.rotate(self.angular_velocity * delta_time);
    }
}
