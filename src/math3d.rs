use egui::{Pos2, Rect};

/// Simple 3D vector for camera math, mesh construction, lighting, and ray picking.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    #[allow(dead_code)]
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub const UP: Self = Self { x: 0.0, y: 1.0, z: 0.0 };

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    pub fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }

    pub fn scale(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    pub fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    pub fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    pub fn length_sq(self) -> f32 {
        self.dot(self)
    }

    pub fn length(self) -> f32 {
        self.length_sq().sqrt()
    }

    pub fn normalize(self) -> Self {
        let len = self.length();
        if len > 1e-6 {
            self.scale(1.0 / len)
        } else {
            Self::new(0.0, 1.0, 0.0)
        }
    }

    pub fn lerp(self, target: Self, t: f32) -> Self {
        let k = t.clamp(0.0, 1.0);
        Self::new(
            self.x + (target.x - self.x) * k,
            self.y + (target.y - self.y) * k,
            self.z + (target.z - self.z) * k,
        )
    }

    #[allow(dead_code)]
    pub fn rotate_y(self, angle: f32) -> Self {
        let (s, c) = angle.sin_cos();
        Self::new(self.x * c + self.z * s, self.y, -self.x * s + self.z * c)
    }
}

/// Perspective 3D camera using a right-handed basis (Y up, -Z forward into the chalkboard).
#[derive(Debug, Clone, Copy)]
pub struct Camera3D {
    pub eye: Vec3,
    #[allow(dead_code)]
    pub target: Vec3,
    pub fov_y_rad: f32,
    forward: Vec3,
    right: Vec3,
    up: Vec3,
}

impl Camera3D {
    pub fn look_at(eye: Vec3, target: Vec3, fov_y_deg: f32) -> Self {
        let forward = target.sub(eye).normalize();
        let right = forward.cross(Vec3::UP).normalize();
        let up = right.cross(forward).normalize();
        Self {
            eye,
            target,
            fov_y_rad: fov_y_deg.to_radians(),
            forward,
            right,
            up,
        }
    }

    /// Transform a world point into camera space (x right, y up, z forward distance).
    pub fn world_to_camera(&self, p: Vec3) -> Vec3 {
        let rel = p.sub(self.eye);
        Vec3::new(rel.dot(self.right), rel.dot(self.up), rel.dot(self.forward))
    }

    /// Project a world-space point onto the 2D viewport. Returns `(screen_pos, depth)`.
    pub fn project(&self, p: Vec3, viewport: Rect) -> Option<(Pos2, f32)> {
        let cam = self.world_to_camera(p);
        if cam.z <= 0.15 {
            return None;
        }
        let half_h = viewport.height() * 0.5;
        let focal = half_h / (self.fov_y_rad * 0.5).tan();
        let sx = viewport.center().x + (cam.x / cam.z) * focal;
        let sy = viewport.center().y - (cam.y / cam.z) * focal;
        Some((Pos2::new(sx, sy), cam.z))
    }

    /// Generate a normalized world-space picking ray from a 2D pointer position inside `viewport`.
    pub fn screen_ray(&self, screen: Pos2, viewport: Rect) -> (Vec3, Vec3) {
        let half_h = viewport.height() * 0.5;
        let focal = half_h / (self.fov_y_rad * 0.5).tan();
        let nx = (screen.x - viewport.center().x) / focal;
        let ny = (viewport.center().y - screen.y) / focal;
        let dir = self
            .forward
            .add(self.right.scale(nx))
            .add(self.up.scale(ny))
            .normalize();
        (self.eye, dir)
    }
}

/// Ray-sphere intersection test; returns hit distance `t >= 0` if intersecting.
pub fn ray_sphere_hit(origin: Vec3, dir: Vec3, center: Vec3, radius: f32) -> Option<f32> {
    let oc = origin.sub(center);
    let b = oc.dot(dir);
    let c = oc.dot(oc) - radius * radius;
    let disc = b * b - c;
    if disc < 0.0 {
        return None;
    }
    let t = -b - disc.sqrt();
    if t > 0.05 {
        Some(t)
    } else {
        let t2 = -b + disc.sqrt();
        if t2 > 0.05 { Some(t2) } else { None }
    }
}

/// Smoothly animated orbit / focus camera rig for exploring the 3D classroom.
#[derive(Debug, Clone)]
pub struct CameraRig {
    pub current_eye: Vec3,
    pub current_target: Vec3,
    pub goal_eye: Vec3,
    pub goal_target: Vec3,
    pub orbit_yaw: f32,
    pub orbit_pitch: f32,
    pub zoom_dist: f32,
}

impl Default for CameraRig {
    fn default() -> Self {
        let mut rig = Self {
            current_eye: Vec3::new(0.0, 5.4, 8.6),
            current_target: Vec3::new(0.0, 1.0, -0.4),
            goal_eye: Vec3::new(0.0, 5.4, 8.6),
            goal_target: Vec3::new(0.0, 1.0, -0.4),
            orbit_yaw: 0.0,
            orbit_pitch: 0.42,
            zoom_dist: 9.8,
        };
        rig.set_classroom_overview();
        rig.current_eye = rig.goal_eye;
        rig.current_target = rig.goal_target;
        rig
    }
}

impl CameraRig {
    pub fn set_classroom_overview(&mut self) {
        let target = Vec3::new(0.0, 1.0, -0.35);
        let horiz = self.zoom_dist * self.orbit_pitch.cos();
        let eye = Vec3::new(
            target.x + self.orbit_yaw.sin() * horiz,
            target.y + self.orbit_pitch.sin() * self.zoom_dist,
            target.z + self.orbit_yaw.cos() * horiz,
        );
        self.goal_eye = eye;
        self.goal_target = target;
    }

    pub fn focus_teacher(&mut self) {
        self.goal_eye = Vec3::new(0.35, 2.35, -0.55);
        self.goal_target = Vec3::new(0.0, 1.45, -4.1);
    }

    pub fn focus_student(&mut self, desk_pos: Vec3) {
        self.goal_eye = Vec3::new(desk_pos.x * 0.85, desk_pos.y + 2.15, desk_pos.z + 3.05);
        self.goal_target = Vec3::new(desk_pos.x, desk_pos.y + 1.05, desk_pos.z);
    }

    pub fn drag_orbit(&mut self, dx: f32, dy: f32) {
        self.orbit_yaw = (self.orbit_yaw - dx * 0.008).clamp(-0.85, 0.85);
        self.orbit_pitch = (self.orbit_pitch + dy * 0.006).clamp(0.18, 0.82);
        self.set_classroom_overview();
    }

    pub fn adjust_zoom(&mut self, delta: f32) {
        self.zoom_dist = (self.zoom_dist - delta * 0.015).clamp(6.8, 12.6);
        self.set_classroom_overview();
    }

    pub fn tick(&mut self, dt: f32) {
        let rate = (dt * 7.5).clamp(0.02, 0.35);
        self.current_eye = self.current_eye.lerp(self.goal_eye, rate);
        self.current_target = self.current_target.lerp(self.goal_target, rate);
    }

    pub fn camera(&self) -> Camera3D {
        Camera3D::look_at(self.current_eye, self.current_target, 44.0)
    }
}
