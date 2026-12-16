use glam::{Mat4, Quat, Vec3, Vec3A};
pub struct Transform {
    position: Vec3,
    rotation: Quat,
    scale: Vec3,
}

impl Transform {
    pub fn model_matrix(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.position)
    }
}

pub fn test() {
    use glam::{Quat, Vec3};

    let rotation = Quat::from_rotation_y(90.0_f32.to_radians());
    let position = Vec3::new(5.0, 0.0, 0.0);
    let scale = Vec3::splat(2.0);
    let transform = Transform {
        position,
        rotation,
        scale,
    };

    let model = transform.model_matrix();
    let vertex = Vec3::new(1.0, 0.0, 0.0);

    let world_position = model.transform_vector3(vertex);

    println!("{}", model);
    println!("{}", vertex);
    println!("{}", world_position);
}
