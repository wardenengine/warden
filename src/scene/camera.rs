use glam::{
    EulerRot, Mat4, Quat, Vec2, Vec3,
    camera::rh::{
        proj::directx::{orthographic, perspective},
        view::look_at_mat4,
    },
};

pub struct Camera {
    camera_3d: Camera3D,
    camera_buffer: wgpu::Buffer,
    camera_bind_group: wgpu::BindGroup,
}

pub struct Camera2D {
    pub projection_matrix: Mat4,
    pub view_matrix: Mat4,
    pub zoom: f32,
    pub position: Vec2,
    pub rotation: f32,
    pub near: f32,
    pub far: f32,
}
impl Camera2D {
    pub fn new() -> Self {
        let mut camera_instance = Self {
            projection_matrix: Mat4::IDENTITY,
            view_matrix: Mat4::IDENTITY,
            position: Vec2::new(0.0, 0.0),
            rotation: 0.0,
            zoom: 1.0,
            near: -0.1,
            far: 0.1,
        };

        camera_instance.recalculate_view();
        camera_instance.recalculate_projection(1280.0, 720.0);

        camera_instance
    }

    pub fn recalculate_view(&mut self) {}
    pub fn recalculate_projection(&mut self, screen_width: f32, screen_height: f32) {
        if screen_width <= 0.0 || screen_height <= 0.0 {
            return;
        }
        if !screen_width.is_finite() || !screen_height.is_finite() {
            return;
        }
        let zoom = self.zoom.max(0.001);
        let (half_width, half_height) = ((screen_width * 0.5) / zoom, (screen_height * 0.5) / zoom);

        self.projection_matrix = orthographic(
            -half_width,
            half_width,
            -half_height,
            half_height,
            self.near,
            self.far,
        );
    }
    pub fn set_zoom(&mut self, val: f32) {
        if val.is_finite() && (0.1..=10.0).contains(&val) {
            self.zoom = val;
        }
    }
    pub fn set_far(&mut self, val: f32) {
        if val.is_finite() && val > self.near {
            self.far = val;
        }
    }
    pub fn set_near(&mut self, val: f32) {
        if val.is_finite() && val > 0.0 && val < self.far {
            self.near = val;
        }
    }
}

pub struct Camera3D {
    pub projection_matrix: Mat4,
    pub view_matrix: Mat4,

    pub position: Vec3,
    pub rotation: Quat,

    pub fov: f32,
    pub near: f32,
    pub far: f32,
}

impl Camera3D {
    pub fn new() -> Self {
        let mut camera_instance = Self {
            projection_matrix: Mat4::IDENTITY,
            view_matrix: Mat4::IDENTITY,
            position: Vec3::new(0.0, 0.0, 5.0),
            rotation: Quat::IDENTITY,
            fov: 75.0_f32.to_radians(),
            near: 0.1,
            far: 1000.0,
        };

        camera_instance.recalculate_view();
        camera_instance.recalculate_projection(16.0 / 9.0);

        camera_instance
    }

    pub fn recalculate_view(&mut self) {
        let forward = self.rotation * Vec3::NEG_Z;
        let up = self.rotation * Vec3::Y;
        let view = look_at_mat4(self.position, forward + self.position, up);
        self.view_matrix = view;
    }
    pub fn recalculate_projection(&mut self, aspect_ratio: f32) {
        let proj = perspective(self.fov, aspect_ratio, self.near, self.far);

        self.projection_matrix = proj;
    }
    pub fn set_fov(&mut self, val: f32) {
        if val.is_finite() && val < 120.0 && val > 1.0 {
            self.fov = val.to_radians();
        }
    }
    pub fn set_far(&mut self, val: f32) {
        if val.is_finite() && val > self.near {
            self.far = val;
        }
    }
    pub fn set_near(&mut self, val: f32) {
        if val.is_finite() && 0.0 < val && val < self.far {
            self.near = val;
        }
    }
}
