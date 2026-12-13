use crate::curriculum::{
    desk_position_3d, student_appearance, Accessory, GradeSpec, HairStyle, KidAppearance,
    RoomPropStyle, TeacherHat, TeacherProfile,
};
use crate::math3d::{ray_sphere_hit, Camera3D, Vec3};
use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Rounding, Shape, Stroke, Vec2};
use std::f32::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SceneHit {
    Teacher,
    Student(usize),
}

pub struct StudentVisualState {
    pub slot: usize,
    pub name: &'static str,
    pub solved_stars: Option<u8>,
    pub selected: bool,
    pub hovered: bool,
}

struct Tri3D {
    p: [Pos2; 3],
    c: [Color32; 3],
    depth: f32,
}

/// Immediate-mode low-poly 3D mesh collector with directional cel/Gouraud shading and painter's sort.
struct Renderer3D<'a> {
    cam: &'a Camera3D,
    viewport: Rect,
    tris: Vec<Tri3D>,
    light_dir: Vec3,
}

impl<'a> Renderer3D<'a> {
    fn new(cam: &'a Camera3D, viewport: Rect) -> Self {
        Self {
            cam,
            viewport,
            tris: Vec::with_capacity(3200),
            light_dir: Vec3::new(0.45, 0.82, 0.52).normalize(),
        }
    }

    fn shade(&self, base: Color32, normal: Vec3, extra_glow: f32) -> Color32 {
        let ndl = normal.dot(self.light_dir).max(0.0);
        // Hemisphere sky/floor bounce for bright, cute toy-like 3D look
        let hemi = (normal.y * 0.5 + 0.5).clamp(0.0, 1.0);
        let intensity = (0.50 + 0.16 * hemi + 0.42 * ndl + extra_glow).clamp(0.32, 1.18);
        Color32::from_rgba_unmultiplied(
            ((base.r() as f32) * intensity).clamp(0.0, 255.0) as u8,
            ((base.g() as f32) * intensity).clamp(0.0, 255.0) as u8,
            ((base.b() as f32) * intensity).clamp(0.0, 255.0) as u8,
            base.a(),
        )
    }

    fn push_tri(&mut self, a: Vec3, b: Vec3, c: Vec3, color: Color32, double_sided: bool, glow: f32) {
        let ab = b.sub(a);
        let ac = c.sub(a);
        let normal = ab.cross(ac).normalize();

        // Backface cull in world space against camera view vector
        let centroid = a.add(b).add(c).scale(1.0 / 3.0);
        let to_eye = self.cam.eye.sub(centroid);
        if !double_sided && normal.dot(to_eye) <= 0.0 {
            return;
        }

        let (pa, da) = match self.cam.project(a, self.viewport) {
            Some(v) => v,
            None => return,
        };
        let (pb, db) = match self.cam.project(b, self.viewport) {
            Some(v) => v,
            None => return,
        };
        let (pc, dc) = match self.cam.project(c, self.viewport) {
            Some(v) => v,
            None => return,
        };

        let shaded = self.shade(color, if normal.dot(to_eye) < 0.0 { normal.scale(-1.0) } else { normal }, glow);
        self.tris.push(Tri3D {
            p: [pa, pb, pc],
            c: [shaded, shaded, shaded],
            depth: (da + db + dc) / 3.0,
        });
    }

    fn push_quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, color: Color32, double_sided: bool, glow: f32) {
        self.push_tri(a, b, c, color, double_sided, glow);
        self.push_tri(a, c, d, color, double_sided, glow);
    }

    /// Axis-aligned 3D box centered at `center` with full dimensions `size`.
    fn push_box(&mut self, center: Vec3, size: Vec3, color: Color32) {
        let hx = size.x * 0.5;
        let hy = size.y * 0.5;
        let hz = size.z * 0.5;
        let v = [
            Vec3::new(center.x - hx, center.y - hy, center.z - hz), // 0: L B Back
            Vec3::new(center.x + hx, center.y - hy, center.z - hz), // 1: R B Back
            Vec3::new(center.x + hx, center.y + hy, center.z - hz), // 2: R T Back
            Vec3::new(center.x - hx, center.y + hy, center.z - hz), // 3: L T Back
            Vec3::new(center.x - hx, center.y - hy, center.z + hz), // 4: L B Front
            Vec3::new(center.x + hx, center.y - hy, center.z + hz), // 5: R B Front
            Vec3::new(center.x + hx, center.y + hy, center.z + hz), // 6: R T Front
            Vec3::new(center.x - hx, center.y + hy, center.z + hz), // 7: L T Front
        ];
        // Front (+Z), Back (-Z), Top (+Y), Bottom (-Y), Right (+X), Left (-X)
        self.push_quad(v[4], v[5], v[6], v[7], color, false, 0.0);
        self.push_quad(v[1], v[0], v[3], v[2], color, false, 0.0);
        self.push_quad(v[7], v[6], v[2], v[3], color, false, 0.0);
        self.push_quad(v[0], v[1], v[5], v[4], color, false, 0.0);
        self.push_quad(v[5], v[1], v[2], v[6], color, false, 0.0);
        self.push_quad(v[0], v[4], v[7], v[3], color, false, 0.0);
    }

    /// Smooth low-poly 3D ellipsoid (great for cute chibi heads, hair puffs, eyes, bulbs!).
    fn push_ellipsoid(
        &mut self,
        center: Vec3,
        radii: Vec3,
        color: Color32,
        lat_segs: usize,
        lon_segs: usize,
        glow: f32,
    ) {
        let mut rings: Vec<Vec<Vec3>> = Vec::with_capacity(lat_segs + 1);
        for i in 0..=lat_segs {
            let v = i as f32 / lat_segs as f32;
            let phi = -PI * 0.5 + v * PI;
            let (sp, cp) = phi.sin_cos();
            let mut ring = Vec::with_capacity(lon_segs + 1);
            for j in 0..=lon_segs {
                let u = j as f32 / lon_segs as f32;
                let theta = u * 2.0 * PI;
                let (st, ct) = theta.sin_cos();
                ring.push(Vec3::new(
                    center.x + radii.x * cp * ct,
                    center.y + radii.y * sp,
                    center.z + radii.z * cp * st,
                ));
            }
            rings.push(ring);
        }

        for i in 0..lat_segs {
            for j in 0..lon_segs {
                let p00 = rings[i][j];
                let p10 = rings[i + 1][j];
                let p11 = rings[i + 1][j + 1];
                let p01 = rings[i][j + 1];
                if i > 0 {
                    self.push_tri(p00, p01, p11, color, false, glow);
                }
                if i + 1 < lat_segs {
                    self.push_tri(p00, p11, p10, color, false, glow);
                }
            }
        }
    }

    /// Vertical 3D cylinder / tapered cone (for cute torsos, hats, legs, flasks, pillars).
    fn push_tapered_cylinder(
        &mut self,
        base_center: Vec3,
        r_bottom: f32,
        r_top: f32,
        height: f32,
        segs: usize,
        color: Color32,
    ) {
        let top_c = Vec3::new(base_center.x, base_center.y + height, base_center.z);
        for i in 0..segs {
            let a0 = (i as f32 / segs as f32) * 2.0 * PI;
            let a1 = ((i + 1) as f32 / segs as f32) * 2.0 * PI;
            let b0 = Vec3::new(base_center.x + a0.cos() * r_bottom, base_center.y, base_center.z + a0.sin() * r_bottom);
            let b1 = Vec3::new(base_center.x + a1.cos() * r_bottom, base_center.y, base_center.z + a1.sin() * r_bottom);
            let t0 = Vec3::new(top_c.x + a0.cos() * r_top, top_c.y, top_c.z + a0.sin() * r_top);
            let t1 = Vec3::new(top_c.x + a1.cos() * r_top, top_c.y, top_c.z + a1.sin() * r_top);

            if r_top > 0.002 {
                self.push_quad(b0, b1, t1, t0, color, false, 0.0);
                self.push_tri(top_c, t0, t1, color, false, 0.0);
            } else {
                self.push_tri(b0, b1, top_c, color, false, 0.0);
            }
        }
    }

    /// Soft horizontal disc on the 3D floor (used for drop shadows & hover selection rings).
    fn push_floor_disc(&mut self, center: Vec3, radius: f32, segs: usize, color: Color32) {
        for i in 0..segs {
            let a0 = (i as f32 / segs as f32) * 2.0 * PI;
            let a1 = ((i + 1) as f32 / segs as f32) * 2.0 * PI;
            let p0 = Vec3::new(center.x + a0.cos() * radius, center.y, center.z + a0.sin() * radius);
            let p1 = Vec3::new(center.x + a1.cos() * radius, center.y, center.z + a1.sin() * radius);
            self.push_tri(center, p1, p0, color, true, 0.2);
        }
    }

    /// Draws an oriented 3D limb/stick between two 3D points.
    fn push_segment_prism(&mut self, p0: Vec3, p1: Vec3, radius: f32, color: Color32) {
        let dir = p1.sub(p0).normalize();
        let ref_v = if dir.y.abs() < 0.9 { Vec3::UP } else { Vec3::new(1.0, 0.0, 0.0) };
        let u = dir.cross(ref_v).normalize().scale(radius);
        let v = dir.cross(u).normalize().scale(radius);
        let offsets = [
            u.add(v),
            u.scale(-1.0).add(v),
            u.scale(-1.0).add(v.scale(-1.0)),
            u.add(v.scale(-1.0)),
        ];
        for i in 0..4 {
            let next = (i + 1) % 4;
            let a0 = p0.add(offsets[i]);
            let a1 = p0.add(offsets[next]);
            let b0 = p1.add(offsets[i]);
            let b1 = p1.add(offsets[next]);
            self.push_quad(a0, a1, b1, b0, color, true, 0.0);
        }
    }

    fn flush(mut self, painter: &Painter) {
        // Back-to-front painter's sort
        self.tris
            .sort_by(|a, b| b.depth.partial_cmp(&a.depth).unwrap_or(std::cmp::Ordering::Equal));

        let mut mesh = Mesh::default();
        mesh.vertices.reserve(self.tris.len() * 3);
        mesh.indices.reserve(self.tris.len() * 3);

        for tri in &self.tris {
            let base = mesh.vertices.len() as u32;
            for k in 0..3 {
                mesh.vertices.push(Vertex {
                    pos: tri.p[k],
                    uv: WHITE_UV,
                    color: tri.c[k],
                });
            }
            mesh.indices.extend_from_slice(&[base, base + 1, base + 2]);
        }

        painter.add(Shape::mesh(mesh));
    }
}

pub fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

pub fn darken(c: Color32, f: f32) -> Color32 {
    Color32::from_rgb(
        (c.r() as f32 * f).clamp(0.0, 255.0) as u8,
        (c.g() as f32 * f).clamp(0.0, 255.0) as u8,
        (c.b() as f32 * f).clamp(0.0, 255.0) as u8,
    )
}

pub fn lighten(c: Color32, a: f32) -> Color32 {
    Color32::from_rgb(
        (c.r() as f32 + (255.0 - c.r() as f32) * a).clamp(0.0, 255.0) as u8,
        (c.g() as f32 + (255.0 - c.g() as f32) * a).clamp(0.0, 255.0) as u8,
        (c.b() as f32 + (255.0 - c.b() as f32) * a).clamp(0.0, 255.0) as u8,
    )
}

pub const TEACHER_POS_3D: Vec3 = Vec3::new(-1.55, 0.0, -3.75);

/// Perform 3D ray-sphere picking for the Teacher and every 3D Student in the classroom.
pub fn pick_classroom_3d(
    cam: &Camera3D,
    viewport: Rect,
    pointer: Pos2,
    student_count: usize,
) -> Option<SceneHit> {
    let (ro, rd) = cam.screen_ray(pointer, viewport);
    let mut best: Option<(f32, SceneHit)> = None;

    // Test Teacher bounding sphere (centered around teacher torso/head)
    let teacher_center = Vec3::new(TEACHER_POS_3D.x, 1.35, TEACHER_POS_3D.z);
    if let Some(t) = ray_sphere_hit(ro, rd, teacher_center, 0.92) {
        best = Some((t, SceneHit::Teacher));
    }

    // Test every Student + Desk bounding sphere
    for slot in 0..student_count {
        let dp = desk_position_3d(slot, student_count);
        let center = Vec3::new(dp.x, 1.05, dp.z + 0.15);
        if let Some(t) = ray_sphere_hit(ro, rd, center, 0.85) {
            if best.map(|(bt, _)| t < bt).unwrap_or(true) {
                best = Some((t, SceneHit::Student(slot)));
            }
        }
    }

    best.map(|(_, hit)| hit)
}

/// Renders the entire interactive cute 3D classroom scene: room walls, themed 3D props,
/// chalkboard, cute 3D teacher, and all 8–9 cute 3D students at their wooden desks!
pub fn render_classroom_3d(
    painter: &Painter,
    viewport: Rect,
    cam: &Camera3D,
    grade: &GradeSpec,
    students: &[StudentVisualState],
    teacher_hovered: bool,
    teacher_teaching: bool,
    time: f32,
) {
    // Cozy sunlit sky/backdrop gradient behind the 3D room
    painter.rect_filled(viewport, Rounding::same(16.0), Color32::from_rgb(225, 240, 255));

    let clipped = painter.with_clip_rect(viewport);
    let mut r = Renderer3D::new(cam, viewport);

    // 1. 3D Classroom Room Shell & Themed Props
    build_room_3d(&mut r, grade, time);

    // 2. Cute 3D Teacher beside the Chalkboard!
    build_teacher_3d(
        &mut r,
        TEACHER_POS_3D,
        &grade.teacher,
        teacher_hovered,
        teacher_teaching,
        time,
    );

    // 3. All 8–9 Cute 3D Students sitting at their 3D Desks!
    let count = students.len();
    for st in students {
        let desk_pos = desk_position_3d(st.slot, count);
        let app = student_appearance(grade.grade_num, st.slot);
        build_student_desk_3d(
            &mut r,
            desk_pos,
            app,
            rgb(grade.theme.desk_rgb),
            st.solved_stars,
            st.hovered || st.selected,
            time + st.slot as f32 * 0.73,
        );
    }

    r.flush(&clipped);

    // 4. Projected crisp 2D floating badges (Chalkboard title, Teacher label, Student nameplates & stars)
    draw_3d_overlays(&clipped, viewport, cam, grade, students, teacher_hovered);

    // Clean frame outline
    painter.rect_stroke(
        viewport,
        Rounding::same(16.0),
        Stroke::new(2.0_f32, Color32::from_rgb(198, 178, 152)),
    );
}

fn build_room_3d(r: &mut Renderer3D<'_>, grade: &GradeSpec, time: f32) {
    let t = &grade.theme;
    let floor_col = rgb(t.floor_rgb);
    let wall_col = rgb(t.wall_rgb);
    let wainscot_col = rgb(t.wainscot_rgb);
    let rug_col = rgb(t.rug_rgb);
    let board_col = rgb(t.board_rgb);
    let accent_col = rgb(t.accent_rgb);

    // Floor slab
    r.push_box(Vec3::new(0.0, -0.15, 0.2), Vec3::new(11.6, 0.30, 10.6), floor_col);

    // Cozy 3D floor rug in the center of the desks
    r.push_box(Vec3::new(0.0, 0.015, 0.7), Vec3::new(6.6, 0.03, 5.2), rug_col);
    r.push_box(
        Vec3::new(0.0, 0.022, 0.7),
        Vec3::new(6.1, 0.02, 4.7),
        lighten(rug_col, 0.25),
    );

    // Back wall (behind chalkboard)
    r.push_box(Vec3::new(0.0, 2.45, -5.0), Vec3::new(11.6, 4.9, 0.24), wall_col);
    r.push_box(Vec3::new(0.0, 0.65, -4.85), Vec3::new(11.4, 1.3, 0.08), wainscot_col);

    // Left wall (with sunny 3D window)
    r.push_box(Vec3::new(-5.7, 2.45, 0.2), Vec3::new(0.24, 4.9, 10.6), darken(wall_col, 0.96));
    r.push_box(Vec3::new(-5.55, 0.65, 0.2), Vec3::new(0.08, 1.3, 10.4), wainscot_col);

    // Sunny 3D Window on the left wall
    let win_z = -1.2;
    let frame_col = Color32::from_rgb(156, 104, 62);
    r.push_box(Vec3::new(-5.52, 2.55, win_z), Vec3::new(0.14, 2.0, 2.7), frame_col);
    r.push_box(
        Vec3::new(-5.48, 2.55, win_z),
        Vec3::new(0.12, 1.72, 2.42),
        Color32::from_rgb(147, 213, 250),
    );
    // Window crossbars & sun
    r.push_box(Vec3::new(-5.43, 2.55, win_z), Vec3::new(0.08, 1.78, 0.12), frame_col);
    r.push_box(Vec3::new(-5.43, 2.55, win_z), Vec3::new(0.08, 0.12, 2.48), frame_col);
    // Cute drifting 3D cloud seen outside window
    let cloud_z = win_z + (time * 0.45).sin() * 0.45;
    r.push_ellipsoid(
        Vec3::new(-5.40, 2.85, cloud_z),
        Vec3::new(0.08, 0.22, 0.40),
        Color32::WHITE,
        5,
        8,
        0.2,
    );

    // Right wall
    r.push_box(Vec3::new(5.7, 2.45, 0.2), Vec3::new(0.24, 4.9, 10.6), darken(wall_col, 0.94));
    r.push_box(Vec3::new(5.55, 0.65, 0.2), Vec3::new(0.08, 1.3, 10.4), wainscot_col);

    // Giant 3D Chalkboard on back wall
    r.push_box(
        Vec3::new(0.45, 2.55, -4.82),
        Vec3::new(5.6, 2.25, 0.16),
        Color32::from_rgb(148, 96, 52),
    );
    r.push_box(Vec3::new(0.45, 2.55, -4.74), Vec3::new(5.26, 1.94, 0.08), board_col);
    // Chalk tray & chalk sticks
    r.push_box(
        Vec3::new(0.45, 1.44, -4.64),
        Vec3::new(5.3, 0.12, 0.24),
        Color32::from_rgb(120, 74, 38),
    );
    r.push_box(Vec3::new(-0.8, 1.52, -4.62), Vec3::new(0.32, 0.07, 0.08), Color32::WHITE);
    r.push_box(
        Vec3::new(-0.35, 1.52, -4.62),
        Vec3::new(0.28, 0.07, 0.08),
        Color32::from_rgb(253, 224, 71),
    );

    // Teacher's 3D wooden podium (in front of teacher on the left-front)
    let px = TEACHER_POS_3D.x + 0.85;
    let pz = TEACHER_POS_3D.z + 0.55;
    r.push_floor_disc(Vec3::new(px, 0.02, pz), 0.55, 12, Color32::from_rgba_unmultiplied(40, 30, 20, 48));
    r.push_box(Vec3::new(px, 0.56, pz), Vec3::new(0.75, 1.12, 0.58), Color32::from_rgb(168, 114, 64));
    r.push_box(Vec3::new(px, 1.15, pz), Vec3::new(0.92, 0.10, 0.72), Color32::from_rgb(196, 140, 82));
    // Open textbook on podium
    r.push_box(Vec3::new(px, 1.23, pz), Vec3::new(0.50, 0.06, 0.36), accent_col);
    r.push_box(Vec3::new(px, 1.26, pz), Vec3::new(0.44, 0.04, 0.30), Color32::from_rgb(255, 252, 240));

    // Grade-specific 3D Classroom Props!
    build_themed_props_3d(r, t.prop_style, accent_col, time);
}

fn build_themed_props_3d(r: &mut Renderer3D<'_>, style: RoomPropStyle, accent: Color32, time: f32) {
    // Cute potted plant in back-left corner for warmth
    build_potted_plant_3d(r, Vec3::new(-4.55, 0.0, -3.95), Color32::from_rgb(34, 197, 94));

    match style {
        RoomPropStyle::SunnyGarden => {
            build_potted_plant_3d(r, Vec3::new(4.55, 0.0, -3.95), Color32::from_rgb(74, 222, 128));
            build_potted_plant_3d(r, Vec3::new(4.85, 0.0, 0.4), Color32::from_rgb(16, 185, 129));
            // Colorful toy/book cubby on right wall
            r.push_box(Vec3::new(5.1, 0.75, -1.6), Vec3::new(0.75, 1.5, 2.2), Color32::from_rgb(214, 162, 102));
            for (i, col) in [[239, 68, 68], [59, 130, 246], [250, 204, 21]].iter().enumerate() {
                r.push_box(Vec3::new(4.95, 1.10, -2.2 + i as f32 * 0.6), Vec3::new(0.55, 0.42, 0.46), rgb(*col));
            }
        }
        RoomPropStyle::StoryLibrary => {
            // Tall 3D Bookshelf on right wall filled with colorful 3D books
            r.push_box(Vec3::new(5.1, 1.55, -1.6), Vec3::new(0.72, 3.1, 2.5), Color32::from_rgb(138, 88, 46));
            let book_cols = [[239, 68, 68], [59, 130, 246], [245, 158, 11], [34, 197, 94], [168, 85, 247]];
            for shelf in 0..3 {
                let sy = 0.72 + shelf as f32 * 0.88;
                for b in 0..5 {
                    r.push_box(
                        Vec3::new(4.88, sy, -2.45 + b as f32 * 0.42),
                        Vec3::new(0.45, 0.56, 0.24),
                        rgb(book_cols[(b + shelf) % book_cols.len()]),
                    );
                }
            }
        }
        RoomPropStyle::ScienceLab => {
            // 3D Science Lab Bench with colorful glowing conical flasks!
            r.push_box(Vec3::new(4.85, 0.60, -1.6), Vec3::new(1.0, 1.2, 2.5), Color32::from_rgb(226, 232, 240));
            r.push_box(Vec3::new(4.85, 1.24, -1.6), Vec3::new(1.1, 0.10, 2.6), Color32::from_rgb(71, 85, 105));
            let flask_cols = [[34, 211, 238], [163, 230, 53], [244, 114, 182]];
            for (i, fc) in flask_cols.iter().enumerate() {
                let fz = -2.25 + i as f32 * 0.65;
                r.push_tapered_cylinder(Vec3::new(4.8, 1.30, fz), 0.22, 0.07, 0.46, 8, rgb(*fc));
                // Floating bubble above flask!
                let by = 1.88 + ((time * 1.8 + i as f32).sin() * 0.10);
                r.push_ellipsoid(Vec3::new(4.8, by, fz), Vec3::new(0.08, 0.08, 0.08), lighten(rgb(*fc), 0.4), 4, 6, 0.25);
            }
        }
        RoomPropStyle::ArtStudio => {
            // 3D Wooden Art Easel + colorful painted canvas!
            r.push_segment_prism(Vec3::new(4.5, 0.0, -2.4), Vec3::new(4.8, 2.4, -1.9), 0.06, Color32::from_rgb(168, 116, 68));
            r.push_segment_prism(Vec3::new(4.5, 0.0, -1.4), Vec3::new(4.8, 2.4, -1.9), 0.06, Color32::from_rgb(168, 116, 68));
            r.push_box(Vec3::new(4.72, 1.65, -1.9), Vec3::new(0.12, 1.15, 1.05), Color32::WHITE);
            r.push_ellipsoid(Vec3::new(4.64, 1.80, -1.9), Vec3::new(0.06, 0.28, 0.28), Color32::from_rgb(250, 204, 21), 5, 8, 0.15);
            r.push_box(Vec3::new(4.64, 1.32, -1.9), Vec3::new(0.06, 0.34, 0.85), Color32::from_rgb(59, 130, 246));
        }
        RoomPropStyle::Observatory => {
            // Giant cute rotating 3D Globe on a stand!
            let gx = 4.65;
            let gz = -2.2;
            r.push_tapered_cylinder(Vec3::new(gx, 0.0, gz), 0.42, 0.12, 0.95, 8, Color32::from_rgb(148, 96, 52));
            r.push_ellipsoid(Vec3::new(gx, 1.55, gz), Vec3::new(0.56, 0.56, 0.56), Color32::from_rgb(56, 189, 248), 7, 10, 0.08);
            // Orbiting mini golden planet/ring accent
            let ox = gx + (time * 1.2).cos() * 0.78;
            let oz = gz + (time * 1.2).sin() * 0.78;
            r.push_ellipsoid(Vec3::new(ox, 1.70, oz), Vec3::new(0.14, 0.14, 0.14), Color32::from_rgb(250, 204, 21), 5, 7, 0.25);
        }
        RoomPropStyle::DebateHall => {
            // Two bold debate banners on back/right walls + golden trophy on pedestal
            r.push_box(Vec3::new(4.45, 2.6, -4.74), Vec3::new(0.95, 2.0, 0.08), accent);
            r.push_box(Vec3::new(4.85, 0.65, -1.7), Vec3::new(0.8, 1.3, 0.8), Color32::from_rgb(120, 74, 44));
            r.push_tapered_cylinder(Vec3::new(4.85, 1.32, -1.7), 0.14, 0.30, 0.52, 8, Color32::from_rgb(250, 204, 21));
        }
        RoomPropStyle::ClassicalColumns => {
            // Marble academy columns flanking the chalkboard!
            let marble = Color32::from_rgb(241, 245, 249);
            for cx in [-4.5, 4.5] {
                r.push_box(Vec3::new(cx, 0.20, -4.3), Vec3::new(0.75, 0.40, 0.75), darken(marble, 0.92));
                r.push_tapered_cylinder(Vec3::new(cx, 0.40, -4.3), 0.28, 0.26, 3.5, 10, marble);
                r.push_box(Vec3::new(cx, 4.02, -4.3), Vec3::new(0.78, 0.26, 0.78), darken(marble, 0.92));
            }
            // Golden wisdom sphere floating gently on right pedestal
            r.push_box(Vec3::new(4.85, 0.55, -1.4), Vec3::new(0.75, 1.1, 0.75), marble);
            let hover_y = 1.50 + (time * 2.2).sin() * 0.08;
            r.push_ellipsoid(Vec3::new(4.85, hover_y, -1.4), Vec3::new(0.28, 0.28, 0.28), Color32::from_rgb(250, 204, 21), 6, 8, 0.25);
        }
    }
}

fn build_potted_plant_3d(r: &mut Renderer3D<'_>, pos: Vec3, leaf_col: Color32) {
    r.push_tapered_cylinder(pos, 0.24, 0.34, 0.56, 8, Color32::from_rgb(194, 98, 56));
    r.push_ellipsoid(Vec3::new(pos.x, pos.y + 0.85, pos.z), Vec3::new(0.42, 0.42, 0.42), leaf_col, 6, 8, 0.04);
    r.push_ellipsoid(
        Vec3::new(pos.x + 0.18, pos.y + 1.15, pos.z + 0.10),
        Vec3::new(0.26, 0.26, 0.26),
        lighten(leaf_col, 0.22),
        5,
        7,
        0.06,
    );
}

fn build_teacher_3d(
    r: &mut Renderer3D<'_>,
    pos: Vec3,
    teacher: &TeacherProfile,
    hovered: bool,
    teaching: bool,
    time: f32,
) {
    let bob = (time * 2.4).sin() * 0.035;
    let skin = rgb(teacher.skin_rgb);
    let hair = rgb(teacher.hair_rgb);
    let outfit = rgb(teacher.outfit_rgb);
    let accent = rgb(teacher.accent_rgb);

    // Shadow & optional golden hover/teaching ring
    r.push_floor_disc(
        Vec3::new(pos.x, 0.025, pos.z),
        0.65,
        14,
        Color32::from_rgba_unmultiplied(35, 25, 18, 58),
    );
    if hovered || teaching {
        r.push_floor_disc(
            Vec3::new(pos.x, 0.035, pos.z),
            0.84,
            16,
            Color32::from_rgba_unmultiplied(250, 204, 21, 145),
        );
    }

    // Little shoes
    r.push_ellipsoid(Vec3::new(pos.x - 0.16, 0.12, pos.z + 0.05), Vec3::new(0.12, 0.10, 0.18), darken(outfit, 0.5), 4, 6, 0.0);
    r.push_ellipsoid(Vec3::new(pos.x + 0.16, 0.12, pos.z + 0.05), Vec3::new(0.12, 0.10, 0.18), darken(outfit, 0.5), 4, 6, 0.0);

    // Cute rounded teacher robe / cardigan torso
    r.push_tapered_cylinder(Vec3::new(pos.x, 0.18 + bob * 0.5, pos.z), 0.42, 0.30, 0.96, 10, outfit);
    // Shirt collar & bow tie / scarf accent
    r.push_ellipsoid(Vec3::new(pos.x, 1.12 + bob, pos.z + 0.22), Vec3::new(0.18, 0.09, 0.09), accent, 4, 6, 0.05);

    // Left arm resting gently
    let l_shoulder = Vec3::new(pos.x - 0.34, 1.02 + bob, pos.z);
    let l_hand = Vec3::new(pos.x - 0.48, 0.68 + bob, pos.z + 0.18);
    r.push_segment_prism(l_shoulder, l_hand, 0.09, outfit);
    r.push_ellipsoid(l_hand, Vec3::new(0.10, 0.10, 0.10), skin, 4, 6, 0.0);

    // Right arm waving/pointing enthusiastically toward chalkboard!
    let wave = (time * 3.8).sin() * 0.14;
    let r_shoulder = Vec3::new(pos.x + 0.34, 1.02 + bob, pos.z);
    let r_hand = Vec3::new(pos.x + 0.62, 1.24 + bob + wave, pos.z + 0.24);
    r.push_segment_prism(r_shoulder, r_hand, 0.09, outfit);
    r.push_ellipsoid(r_hand, Vec3::new(0.10, 0.10, 0.10), skin, 4, 6, 0.0);
    // Little wooden chalkboard pointer in teacher's hand!
    r.push_segment_prism(
        r_hand,
        Vec3::new(r_hand.x + 0.45, r_hand.y + 0.32, r_hand.z - 0.18),
        0.025,
        Color32::from_rgb(234, 179, 8),
    );

    // Big cute chibi 3D head
    let hc = Vec3::new(pos.x, 1.54 + bob, pos.z + 0.02);
    r.push_ellipsoid(hc, Vec3::new(0.42, 0.40, 0.40), skin, 7, 10, 0.03);
    // Hair back cap
    r.push_ellipsoid(Vec3::new(hc.x, hc.y + 0.09, hc.z - 0.08), Vec3::new(0.43, 0.36, 0.38), hair, 6, 9, 0.0);

    // Glossy 3D eyes + catchlights + rosy cheeks + friendly teacher glasses
    for dir in [-1.0_f32, 1.0_f32] {
        let ex = hc.x + dir * 0.15;
        let ey = hc.y + 0.03;
        let ez = hc.z + 0.36;
        // Glasses rim
        r.push_ellipsoid(Vec3::new(ex, ey, ez - 0.01), Vec3::new(0.11, 0.10, 0.04), Color32::from_rgb(55, 65, 81), 5, 7, 0.0);
        r.push_ellipsoid(Vec3::new(ex, ey, ez + 0.01), Vec3::new(0.085, 0.075, 0.035), Color32::from_rgb(245, 250, 255), 5, 7, 0.2);
        // Pupil
        r.push_ellipsoid(Vec3::new(ex, ey, ez + 0.035), Vec3::new(0.048, 0.052, 0.028), Color32::from_rgb(28, 28, 34), 4, 6, 0.0);
        // Blush cheek
        r.push_ellipsoid(Vec3::new(hc.x + dir * 0.24, hc.y - 0.09, hc.z + 0.31), Vec3::new(0.075, 0.045, 0.04), Color32::from_rgb(244, 134, 152), 4, 6, 0.1);
    }
    // Smile
    r.push_ellipsoid(Vec3::new(hc.x, hc.y - 0.13, hc.z + 0.37), Vec3::new(0.10, 0.045, 0.04), Color32::from_rgb(185, 68, 78), 4, 6, 0.0);

    // Distinct Teacher 3D Hat!
    match teacher.hat {
        TeacherHat::Mortarboard => {
            r.push_box(Vec3::new(hc.x, hc.y + 0.42, hc.z), Vec3::new(0.76, 0.06, 0.76), Color32::from_rgb(30, 41, 68));
            r.push_tapered_cylinder(Vec3::new(hc.x, hc.y + 0.30, hc.z), 0.30, 0.32, 0.14, 8, Color32::from_rgb(38, 52, 84));
            r.push_ellipsoid(Vec3::new(hc.x + 0.36, hc.y + 0.30, hc.z + 0.22), Vec3::new(0.07, 0.12, 0.07), Color32::from_rgb(250, 204, 21), 4, 6, 0.2);
        }
        TeacherHat::WizardBeret => {
            r.push_ellipsoid(Vec3::new(hc.x + 0.06, hc.y + 0.39, hc.z - 0.02), Vec3::new(0.46, 0.16, 0.44), accent, 5, 8, 0.05);
            r.push_ellipsoid(Vec3::new(hc.x + 0.08, hc.y + 0.54, hc.z - 0.02), Vec3::new(0.08, 0.08, 0.08), Color32::from_rgb(250, 204, 21), 4, 6, 0.2);
        }
        TeacherHat::SunHat => {
            r.push_tapered_cylinder(Vec3::new(hc.x, hc.y + 0.32, hc.z), 0.58, 0.56, 0.06, 10, Color32::from_rgb(245, 208, 120));
            r.push_tapered_cylinder(Vec3::new(hc.x, hc.y + 0.36, hc.z), 0.34, 0.28, 0.22, 8, Color32::from_rgb(234, 179, 8));
        }
        TeacherHat::ProfessorBow => {
            r.push_ellipsoid(Vec3::new(hc.x - 0.14, hc.y + 0.40, hc.z + 0.06), Vec3::new(0.14, 0.10, 0.08), accent, 4, 6, 0.08);
            r.push_ellipsoid(Vec3::new(hc.x + 0.14, hc.y + 0.40, hc.z + 0.06), Vec3::new(0.14, 0.10, 0.08), accent, 4, 6, 0.08);
        }
        TeacherHat::RoundGlassesOnly => {
            // Fluffy top bun for cozy professor look
            r.push_ellipsoid(Vec3::new(hc.x, hc.y + 0.44, hc.z - 0.06), Vec3::new(0.20, 0.18, 0.20), hair, 5, 7, 0.0);
        }
    }
}

fn build_student_desk_3d(
    r: &mut Renderer3D<'_>,
    desk_pos: Vec3,
    app: KidAppearance,
    desk_col: Color32,
    solved_stars: Option<u8>,
    highlighted: bool,
    time: f32,
) {
    let is_solved = solved_stars.is_some();
    let leg_col = darken(desk_col, 0.72);

    // Ground shadow + hover/selection glow ring
    r.push_floor_disc(
        Vec3::new(desk_pos.x, 0.025, desk_pos.z + 0.12),
        0.78,
        12,
        Color32::from_rgba_unmultiplied(45, 32, 20, 48),
    );
    if highlighted {
        r.push_floor_disc(
            Vec3::new(desk_pos.x, 0.036, desk_pos.z + 0.12),
            0.94,
            14,
            Color32::from_rgba_unmultiplied(59, 130, 246, 140),
        );
    } else if is_solved {
        r.push_floor_disc(
            Vec3::new(desk_pos.x, 0.034, desk_pos.z + 0.12),
            0.88,
            14,
            Color32::from_rgba_unmultiplied(34, 197, 94, 95),
        );
    }

    // --- 3D Wooden Student Desk (positioned slightly toward front -Z, kid sits behind it facing toward camera/teacher) ---
    let d_z = desk_pos.z - 0.26;
    // 4 Desk legs
    for (lx, lz) in [(-0.52, -0.22), (0.52, -0.22), (-0.52, 0.22), (0.52, 0.22)] {
        r.push_box(Vec3::new(desk_pos.x + lx, 0.36, d_z + lz), Vec3::new(0.08, 0.72, 0.08), leg_col);
    }
    // Desk storage cubby & smooth tabletop
    r.push_box(Vec3::new(desk_pos.x, 0.66, d_z), Vec3::new(1.16, 0.14, 0.56), darken(desk_col, 0.88));
    r.push_box(Vec3::new(desk_pos.x, 0.76, d_z), Vec3::new(1.26, 0.08, 0.64), desk_col);
    // Cute colored notebook on desk!
    r.push_box(Vec3::new(desk_pos.x - 0.24, 0.82, d_z), Vec3::new(0.32, 0.04, 0.24), lighten(rgb(app.shirt_rgb), 0.35));

    // --- 3D Wooden Chair behind the kid ---
    let k_z = desk_pos.z + 0.22;
    r.push_box(Vec3::new(desk_pos.x, 0.44, k_z + 0.06), Vec3::new(0.62, 0.08, 0.56), desk_col);
    r.push_box(Vec3::new(desk_pos.x, 0.82, k_z + 0.34), Vec3::new(0.60, 0.68, 0.08), darken(desk_col, 0.92));

    // --- Cute Chibi 3D Kid sitting at the desk! ---
    let bounce = if is_solved {
        (time * 4.2).sin().abs() * 0.09
    } else {
        (time * 2.2).sin() * 0.025
    };
    let skin = rgb(app.skin_rgb);
    let hair = rgb(app.hair_rgb);
    let shirt = rgb(app.shirt_rgb);

    // Cute rounded torso
    r.push_tapered_cylinder(Vec3::new(desk_pos.x, 0.48 + bounce, k_z), 0.30, 0.25, 0.52, 8, shirt);

    // Arms: raise one cute 3D hand in the air when waiting to be spotted!
    let l_sh = Vec3::new(desk_pos.x - 0.26, 0.90 + bounce, k_z);
    let l_hand = Vec3::new(desk_pos.x - 0.30, 0.82 + bounce, d_z + 0.14);
    r.push_segment_prism(l_sh, l_hand, 0.075, shirt);
    r.push_ellipsoid(l_hand, Vec3::new(0.085, 0.085, 0.085), skin, 4, 6, 0.0);

    let r_sh = Vec3::new(desk_pos.x + 0.26, 0.90 + bounce, k_z);
    if !is_solved {
        let wave = (time * 4.8).sin() * 0.10;
        let r_hand = Vec3::new(desk_pos.x + 0.44 + wave, 1.56 + bounce, k_z - 0.04);
        r.push_segment_prism(r_sh, r_hand, 0.075, shirt);
        r.push_ellipsoid(r_hand, Vec3::new(0.09, 0.09, 0.09), skin, 4, 6, 0.03);
    } else {
        let r_hand = Vec3::new(desk_pos.x + 0.36, 1.18 + bounce, k_z - 0.06);
        r.push_segment_prism(r_sh, r_hand, 0.075, shirt);
        r.push_ellipsoid(r_hand, Vec3::new(0.085, 0.085, 0.085), skin, 4, 6, 0.0);
    }

    // Big adorable chibi 3D head
    let hc = Vec3::new(desk_pos.x, 1.32 + bounce, k_z - 0.02);
    r.push_ellipsoid(hc, Vec3::new(0.36, 0.34, 0.35), skin, 6, 9, 0.04);

    // 3D Hair Styles!
    match app.hair_style {
        HairStyle::Pigtails => {
            r.push_ellipsoid(Vec3::new(hc.x, hc.y + 0.10, hc.z - 0.06), Vec3::new(0.37, 0.28, 0.34), hair, 5, 8, 0.0);
            r.push_ellipsoid(Vec3::new(hc.x - 0.40, hc.y + 0.04, hc.z - 0.04), Vec3::new(0.16, 0.17, 0.16), hair, 5, 6, 0.0);
            r.push_ellipsoid(Vec3::new(hc.x + 0.40, hc.y + 0.04, hc.z - 0.04), Vec3::new(0.16, 0.17, 0.16), hair, 5, 6, 0.0);
        }
        HairStyle::Spiky => {
            r.push_ellipsoid(Vec3::new(hc.x, hc.y + 0.12, hc.z - 0.04), Vec3::new(0.35, 0.24, 0.33), hair, 5, 7, 0.0);
            for dx in [-0.18, 0.0, 0.18] {
                r.push_tapered_cylinder(Vec3::new(hc.x + dx, hc.y + 0.28, hc.z), 0.11, 0.0, 0.24, 5, hair);
            }
        }
        HairStyle::CurlyPuff => {
            for (dx, dy, dz) in [(-0.22, 0.22, 0.0), (0.22, 0.22, 0.0), (0.0, 0.30, -0.05), (-0.28, 0.08, -0.10), (0.28, 0.08, -0.10)] {
                r.push_ellipsoid(Vec3::new(hc.x + dx, hc.y + dy, hc.z + dz), Vec3::new(0.19, 0.19, 0.19), hair, 4, 6, 0.0);
            }
        }
        HairStyle::TopBun => {
            r.push_ellipsoid(Vec3::new(hc.x, hc.y + 0.10, hc.z - 0.06), Vec3::new(0.37, 0.27, 0.34), hair, 5, 7, 0.0);
            r.push_ellipsoid(Vec3::new(hc.x, hc.y + 0.42, hc.z - 0.05), Vec3::new(0.16, 0.15, 0.16), hair, 5, 6, 0.0);
        }
        HairStyle::BobWithBow => {
            r.push_ellipsoid(Vec3::new(hc.x, hc.y + 0.05, hc.z - 0.07), Vec3::new(0.40, 0.35, 0.34), hair, 5, 8, 0.0);
            r.push_ellipsoid(Vec3::new(hc.x + 0.20, hc.y + 0.33, hc.z + 0.10), Vec3::new(0.11, 0.07, 0.06), Color32::from_rgb(244, 63, 94), 4, 6, 0.1);
        }
        HairStyle::LongBraid => {
            r.push_ellipsoid(Vec3::new(hc.x, hc.y + 0.08, hc.z - 0.07), Vec3::new(0.38, 0.31, 0.35), hair, 5, 8, 0.0);
            for step in 0..3 {
                r.push_ellipsoid(
                    Vec3::new(hc.x + 0.32, hc.y - 0.14 - step as f32 * 0.14, hc.z + 0.02),
                    Vec3::new(0.09, 0.09, 0.09),
                    hair,
                    4,
                    5,
                    0.0,
                );
            }
        }
        HairStyle::SidePart | HairStyle::WavyMessy | HairStyle::BuzzCut => {
            r.push_ellipsoid(Vec3::new(hc.x, hc.y + 0.12, hc.z - 0.05), Vec3::new(0.37, 0.27, 0.34), hair, 5, 8, 0.0);
            if app.hair_style == HairStyle::WavyMessy {
                r.push_ellipsoid(Vec3::new(hc.x - 0.10, hc.y + 0.31, hc.z + 0.06), Vec3::new(0.18, 0.11, 0.14), hair, 4, 6, 0.0);
            }
        }
    }

    // 3D Kid Accessories
    match app.accessory {
        Accessory::Cap => {
            let cap_col = Color32::from_rgb(37, 99, 235);
            r.push_ellipsoid(Vec3::new(hc.x, hc.y + 0.20, hc.z), Vec3::new(0.37, 0.20, 0.37), cap_col, 5, 7, 0.0);
            r.push_box(Vec3::new(hc.x, hc.y + 0.14, hc.z + 0.28), Vec3::new(0.46, 0.05, 0.26), darken(cap_col, 0.8));
        }
        Accessory::Beret => {
            r.push_ellipsoid(Vec3::new(hc.x + 0.05, hc.y + 0.33, hc.z), Vec3::new(0.38, 0.12, 0.36), Color32::from_rgb(236, 72, 153), 5, 7, 0.05);
        }
        Accessory::Headband => {
            r.push_box(Vec3::new(hc.x, hc.y + 0.24, hc.z + 0.05), Vec3::new(0.72, 0.06, 0.14), Color32::from_rgb(250, 204, 21));
        }
        Accessory::BowTie => {
            r.push_box(Vec3::new(desk_pos.x, 0.96 + bounce, k_z + 0.24), Vec3::new(0.22, 0.09, 0.06), Color32::from_rgb(244, 63, 94));
        }
        _ => {}
    }

    // Cute 3D Face facing front (+Z toward camera!)
    for dir in [-1.0_f32, 1.0_f32] {
        let ex = hc.x + dir * 0.13;
        let ey = hc.y + 0.02;
        let ez = hc.z + 0.32;
        if app.accessory == Accessory::Glasses {
            r.push_ellipsoid(Vec3::new(ex, ey, ez), Vec3::new(0.09, 0.08, 0.03), Color32::from_rgb(51, 65, 85), 4, 6, 0.0);
        }
        r.push_ellipsoid(Vec3::new(ex, ey, ez + 0.015), Vec3::new(0.052, 0.058, 0.03), Color32::from_rgb(28, 26, 32), 4, 6, 0.0);
        // Rosy blush
        r.push_ellipsoid(Vec3::new(hc.x + dir * 0.21, hc.y - 0.08, hc.z + 0.27), Vec3::new(0.065, 0.04, 0.035), Color32::from_rgb(244, 134, 152), 4, 5, 0.1);
    }

    // Floating 3D status orb above the kid's head!
    let float_y = hc.y + 0.64 + (time * 3.4).sin() * 0.07;
    if is_solved {
        // Glowing golden 3D lightbulb!
        r.push_ellipsoid(
            Vec3::new(hc.x, float_y, hc.z),
            Vec3::new(0.16, 0.18, 0.16),
            Color32::from_rgb(250, 204, 21),
            5,
            8,
            0.35,
        );
        r.push_tapered_cylinder(
            Vec3::new(hc.x, float_y - 0.22, hc.z),
            0.07,
            0.08,
            0.09,
            6,
            Color32::from_rgb(148, 163, 184),
        );
    } else {
        // Bouncing bright amber-orange question/exclamation 3D marker!
        r.push_ellipsoid(
            Vec3::new(hc.x, float_y, hc.z),
            Vec3::new(0.14, 0.14, 0.14),
            Color32::from_rgb(245, 158, 11),
            5,
            7,
            0.25,
        );
    }
}

fn draw_3d_overlays(
    painter: &Painter,
    viewport: Rect,
    cam: &Camera3D,
    grade: &GradeSpec,
    students: &[StudentVisualState],
    teacher_hovered: bool,
) {
    // Chalkboard Header Text projected onto the 3D Chalkboard!
    if let Some((bp, depth)) = cam.project(Vec3::new(0.45, 2.72, -4.66), viewport) {
        if depth > 1.0 && depth < 18.0 {
            let scale = (9.5 / depth).clamp(0.65, 1.35);
            painter.text(
                bp,
                Align2::CENTER_CENTER,
                format!("GRADE {} • {}", grade.grade_num, grade.room_name.to_uppercase()),
                FontId::proportional(15.5 * scale),
                Color32::from_rgb(253, 246, 210),
            );
            painter.text(
                Pos2::new(bp.x, bp.y + 20.0 * scale),
                Align2::CENTER_CENTER,
                grade.difficulty_label,
                FontId::proportional(12.5 * scale),
                Color32::from_rgb(209, 250, 229),
            );
        }
    }

    // Teacher floating nameplate pill
    if let Some((tp, depth)) = cam.project(Vec3::new(TEACHER_POS_3D.x, 2.38, TEACHER_POS_3D.z), viewport) {
        if depth > 0.6 {
            let label = format!("{} (Lesson)", grade.teacher.name);
            let bg = if teacher_hovered {
                Color32::from_rgb(234, 179, 8)
            } else {
                Color32::from_rgba_unmultiplied(30, 58, 95, 220)
            };
            let pill = Rect::from_center_size(tp, Vec2::new(146.0, 24.0));
            painter.rect_filled(pill, Rounding::same(10.0), bg);
            painter.rect_stroke(pill, Rounding::same(10.0), Stroke::new(1.5_f32, Color32::WHITE));
            painter.text(
                tp,
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(12.5),
                Color32::WHITE,
            );
        }
    }

    // Floating Name + Stars pill for each 3D Student!
    let count = students.len();
    for st in students {
        let dp = desk_position_3d(st.slot, count);
        if let Some((sp, depth)) = cam.project(Vec3::new(dp.x, 0.56, dp.z - 0.45), viewport) {
            if depth > 0.6 {
                let bg = if st.selected || st.hovered {
                    Color32::from_rgb(37, 99, 235)
                } else if st.solved_stars.is_some() {
                    Color32::from_rgba_unmultiplied(21, 128, 61, 225)
                } else {
                    Color32::from_rgba_unmultiplied(56, 36, 20, 215)
                };
                let label = if let Some(stars) = st.solved_stars {
                    format!("{} {}", st.name, "*".repeat(stars as usize))
                } else {
                    st.name.to_string()
                };
                let pill_w = (label.len() as f32 * 7.8 + 22.0).max(74.0);
                let pill = Rect::from_center_size(sp, Vec2::new(pill_w, 22.0));
                painter.rect_filled(pill, Rounding::same(9.0), bg);
                painter.rect_stroke(
                    pill,
                    Rounding::same(9.0),
                    Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 190)),
                );
                painter.text(
                    sp,
                    Align2::CENTER_CENTER,
                    label,
                    FontId::proportional(12.0),
                    Color32::WHITE,
                );
            }
        }
    }
}

/// Draws celebratory confetti falling across `rect` when `timer > 0.0`.
pub fn draw_confetti(painter: &Painter, rect: Rect, timer: f32, seed: u32) {
    if timer <= 0.0 {
        return;
    }
    let progress = (2.6 - timer).clamp(0.0, 2.6) / 2.6;
    let alpha = ((1.0 - progress).clamp(0.0, 1.0) * 235.0) as u8;
    let palette = [
        [239, 68, 68],
        [245, 158, 11],
        [34, 197, 94],
        [59, 130, 246],
        [168, 85, 247],
        [236, 72, 153],
    ];

    for i in 0..48_u32 {
        let h1 = (i.wrapping_mul(2654435761) ^ seed.wrapping_mul(374761393)) % 1000;
        let h2 = (i.wrapping_mul(1597334677) ^ seed.wrapping_mul(668265263)) % 1000;
        let x_frac = h1 as f32 / 1000.0;
        let speed = 0.55 + (h2 as f32 / 1000.0) * 0.75;
        let sway = (progress * 10.0 + i as f32).sin() * 18.0;
        let x = rect.left() + x_frac * rect.width() + sway;
        let y = rect.top() - 12.0 + progress * speed * (rect.height() + 80.0);
        if y >= rect.top() && y <= rect.bottom() {
            let col = palette[(i as usize) % palette.len()];
            let c = Color32::from_rgba_unmultiplied(col[0], col[1], col[2], alpha);
            if i % 2 == 0 {
                painter.circle_filled(Pos2::new(x, y), 5.0, c);
            } else {
                painter.rect_filled(
                    Rect::from_center_size(Pos2::new(x, y), Vec2::new(9.0, 6.0)),
                    Rounding::same(1.5),
                    c,
                );
            }
        }
    }
}
