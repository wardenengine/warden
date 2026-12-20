use std::fmt;

use anyhow::Result;
use glam::{EulerRot, Mat4, Quat, Vec3};

#[derive(Debug)]
pub enum TransformError {
    NonFiniteEulerAngles,
}
impl fmt::Display for TransformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            self::TransformError::NonFiniteEulerAngles => {
                write!(f, "Euler angles must be finite (not NaN or infinity)")
            }
        }
    }
}
#[derive(Default)]
pub struct Transform {
    position: Vec3,
    rotation: Quat,
    scale: Vec3,
}

impl Transform {
    pub fn new(position: Vec3, rotation: Quat, scale: Vec3) -> Self {
        Self {
            position,
            rotation,
            scale,
        }
    }
    pub fn model_matrix(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.position)
    }

    pub fn translate(&mut self, new_position: Vec3) {
        self.position += new_position;
    }
    pub fn rotate(&mut self, new_rotation: Vec3) {
        let rotation_factor = Quat::from_euler(
            EulerRot::YXZ,
            new_rotation.y,
            new_rotation.x,
            new_rotation.z,
        );
        self.rotation = (self.rotation * rotation_factor);
    }

    pub fn from_position(position: Vec3) -> Self {
        Self {
            position,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }
    }
    pub fn from_position_rotation(position: Vec3, rotation: Quat) -> Self {
        Self {
            position,
            rotation,
            scale: Vec3::ONE,
        }
    }
    /// Creates a quaternion from Euler angles in degrees.
    ///
    /// Accepts angles for all three axes and combines them
    /// into a final quaternion rotation.
    ///
    /// Quaternion composition order: Y * X * Z.
    /// Rotation application order: Z → X → Y.
    ///
    ///
    /// Angles are provided in degrees.
    ///
    /// Example:
    /// ```rust,ignore
    /// let rotation = Transform::from_euler_degrees(45.0, 45.0, 0.0);
    /// ```
    pub fn from_euler_degrees(x_ang: f32, y_ang: f32, z_ang: f32) -> Result<Quat, TransformError> {
        if !x_ang.is_finite() || !y_ang.is_finite() || !z_ang.is_finite() {
            return Err(TransformError::NonFiniteEulerAngles);
        }
        Ok(Quat::from_euler(
            EulerRot::YXZ,
            y_ang.to_radians(),
            x_ang.to_radians(),
            z_ang.to_radians(),
        ))
    }
}

pub fn test() {
    use glam::{Quat, Vec3};

    let rotation = Quat::from_rotation_y(90.0_f32.to_radians());
    let position = Vec3::new(5.0, 0.0, 0.0);
    let scale = Vec3::splat(2.0);
    let tr = Transform::new(position, rotation, scale);

    let model = tr.model_matrix();
    let vertex = Vec3::new(1.0, 0.0, 0.0);

    let world_position = model.transform_vector3(vertex);

    let a = Vec3::new(1.0, 2.0, 3.0);
    let b = Vec3::new(4.0, 5.0, 6.0);
    let dot_3d: f32 = a.dot(b); //
    let mul = a * b;

    println!("{}", model);
    println!("{}", mul);
    println!("{}", dot_3d);
}
