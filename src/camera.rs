//! Simple orbit / pan / zoom camera.

use glam::{Mat4, Vec3};

pub struct OrbitCamera {
    pub eye: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    pub aspect: f32,
    pub fovy: f32,
    pub znear: f32,
    pub zfar: f32,
    distance: f32,
    yaw: f32,
    pitch: f32,
}

impl OrbitCamera {
    pub fn new(eye: Vec3, target: Vec3, aspect: f32) -> Self {
        let dir = eye - target;
        let distance = dir.length().max(0.1);
        let yaw = dir.z.atan2(dir.x);
        let pitch = (dir.y / distance).asin();

        Self {
            eye,
            target,
            up: Vec3::Y,
            aspect,
            fovy: 45.0_f32.to_radians(),
            znear: 0.1,
            zfar: 200.0,
            distance,
            yaw,
            pitch,
        }
    }

    pub fn set_aspect(&mut self, aspect: f32) {
        self.aspect = aspect.max(0.01);
    }

    pub fn view_proj(&self) -> Mat4 {
        let view = Mat4::look_at_rh(self.eye, self.target, self.up);
        let proj = Mat4::perspective_rh(self.fovy, self.aspect, self.znear, self.zfar);
        proj * view
    }

    pub fn orbit(&mut self, dx: f32, dy: f32) {
        const SENS: f32 = 0.005;
        self.yaw -= dx * SENS;
        self.pitch = (self.pitch + dy * SENS).clamp(-1.4, 1.4);
        self.update_eye();
    }

    pub fn pan(&mut self, dx: f32, dy: f32) {
        let right = (self.eye - self.target).cross(self.up).normalize_or_zero();
        let up = self.up;
        let scale = self.distance * 0.002;
        let delta = right * (-dx * scale) + up * (dy * scale);
        self.target += delta;
        self.eye += delta;
    }

    pub fn zoom(&mut self, delta: f32) {
        self.distance = (self.distance * (1.0 + delta * 0.001)).clamp(0.5, 80.0);
        self.update_eye();
    }

    fn update_eye(&mut self) {
        let x = self.distance * self.pitch.cos() * self.yaw.cos();
        let y = self.distance * self.pitch.sin();
        let z = self.distance * self.pitch.cos() * self.yaw.sin();
        self.eye = self.target + Vec3::new(x, y, z);
    }
}