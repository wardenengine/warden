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
#[derive(Debug, Clone)]
pub struct Transform {
    position: Vec3,
    rotation: Quat,
    scale: Vec3,
}

impl Transform {
    pub fn new() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }
    }

    /// create model matrix```Model Matrix``` from position rotation and scale
    pub fn model_matrix(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.position)
    }

    pub fn translate(&mut self, new_position: Vec3) {
        self.position += new_position;
    }
    pub fn rotate(&mut self, new_rotation: Vec3) {
        let rotation_factor = Quat::from_euler(
            EulerRot::YXZ,
            new_rotation.y.to_radians(),
            new_rotation.x.to_radians(),
            new_rotation.z.to_radians(),
        );
        self.rotation = (self.rotation * rotation_factor).normalize();
    }

    pub fn from_position(&self, position: Vec3) -> Self {
        Self {
            position,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }
    }
    pub fn from_position_rotation(&self, position: Vec3, rotation: Vec3) -> Self {
        Self {
            position,
            rotation: Quat::from_euler(EulerRot::YXZ, rotation.y, rotation.x, rotation.z),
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
