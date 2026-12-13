use crate::curriculum::{desk_position_3d, FallacyEntry, GradeSpec};
use crate::game::{
    all_grades, grade_spec, total_fallacy_count, ClassroomMode, GameState, Screen,
};
use crate::math3d::{Camera3D, CameraRig, Vec3};
use crate::scene3d::{
    darken, draw_confetti, lighten, pick_classroom_3d, render_classroom_3d, rgb, SceneHit,
    StudentVisualState,
};
use egui::{
    Align, Color32, Context, CursorIcon, Frame, Layout, Margin, RichText, Rounding, ScrollArea,
    Sense, Stroke, Vec2,
};

pub struct FallacyApp {
    game: GameState,
    camera_rig: CameraRig,
    elapsed: f32,
    hovered_hit: Option<SceneHit>,
}

impl FallacyApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_visuals(&cc.egui_ctx);
        Self {
            game: GameState::new(true),
            camera_rig: CameraRig::default(),
            elapsed: 0.0,
            hovered_hit: None,
        }
    }

    fn sync_camera_goal(&mut self) {
        let g = self.game.current_grade_spec();
        match self.game.mode {
            ClassroomMode::TeacherLesson { .. } => self.camera_rig.focus_teacher(),
            ClassroomMode::Explore3D | ClassroomMode::GradePromoted => {
                self.camera_rig.set_classroom_overview();
            }
            ClassroomMode::PracticeStudent { slot } => {
                let dp = desk_position_3d(slot, g.fallacies.len());
                self.camera_rig.focus_student(dp);
            }
        }
    }
}

fn configure_visuals(ctx: &Context) {
    let mut visuals = egui::Visuals::light();
    visuals.window_fill = Color32::from_rgb(252, 247, 237);
    visuals.panel_fill = Color32::from_rgb(252, 247, 237);
    visuals.widgets.noninteractive.bg_fill = Color32::from_rgb(255, 253, 248);
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(241, 245, 249);
    visuals.widgets.inactive.rounding = Rounding::same(10.0);
    visuals.widgets.hovered.rounding = Rounding::same(10.0);
    visuals.widgets.active.rounding = Rounding::same(10.0);
    visuals.selection.bg_fill = Color32::from_rgb(59, 130, 246);
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(10.0, 10.0);
    style.spacing.button_padding = Vec2::new(14.0, 9.0);
    ctx.set_style(style);
}

impl eframe::App for FallacyApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        let dt = ctx.input(|i| i.stable_dt).min(0.05);
        self.elapsed += dt;

        // Smooth 3D camera animation & celebration confetti timer
        self.sync_camera_goal();
        self.camera_rig.tick(dt);

        let mut animating = matches!(self.game.screen, Screen::Welcome | Screen::Classroom);
        if let Some(p) = self.game.practice.as_mut() {
            if p.celebration_timer > 0.0 {
                p.celebration_timer = (p.celebration_timer - dt).max(0.0);
                animating = true;
            }
        }
        if animating {
            ctx.request_repaint_after(std::time::Duration::from_millis(28));
        }

        if self.game.screen != Screen::Welcome {
            self.render_top_bar(ctx);
        }

        egui::CentralPanel::default()
            .frame(
                Frame::none()
                    .fill(Color32::from_rgb(252, 246, 232))
                    .inner_margin(Margin::symmetric(16.0, 12.0)),
            )
            .show(ctx, |ui| match self.game.screen {
                Screen::Welcome => self.render_welcome(ui),
                Screen::AcademyMap => self.render_academy_map(ui),
                Screen::Classroom => self.render_classroom_screen(ui),
                Screen::Encyclopedia => self.render_encyclopedia(ui),
                Screen::Diploma => self.render_diploma(ui),
            });
    }
}

impl FallacyApp {
    fn render_top_bar(&mut self, ctx: &Context) {
        let cur_grade = self.game.current_grade_spec();
        egui::TopBottomPanel::top("top_hud_bar")
            .frame(
                Frame::none()
                    .fill(Color32::from_rgb(32, 54, 84))
                    .inner_margin(Margin::symmetric(16.0, 9.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Fallacy Academy 3D")
                                    .size(18.0)
                                    .strong()
                                    .color(Color32::from_rgb(253, 224, 71)),
                            )
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE),
                        )
                        .clicked()
                    {
                        self.game.screen = Screen::Welcome;
                    }

                    ui.add_space(6.0);

                    if nav_pill(
                        ui,
                        &format!("Grade {} Room", cur_grade.grade_num),
                        self.game.screen == Screen::Classroom,
                    ) {
                        self.game.screen = Screen::Classroom;
                    }

                    if nav_pill(
                        ui,
                        &format!("12 Grades ({}/12)", self.game.mastered_grade_count()),
                        self.game.screen == Screen::AcademyMap,
                    ) {
                        self.game.screen = Screen::AcademyMap;
                    }

                    if nav_pill(
                        ui,
                        &format!(
                            "All {} Fallacies",
                            total_fallacy_count()
                        ),
                        self.game.screen == Screen::Encyclopedia,
                    ) {
                        self.game.screen = Screen::Encyclopedia;
                    }

                    if nav_pill(ui, "Diploma", self.game.screen == Screen::Diploma) {
                        self.game.screen = Screen::Diploma;
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let rank = self.game.rank();
                        Frame::none()
                            .fill(rgb(rank.color_rgb))
                            .rounding(Rounding::same(12.0))
                            .inner_margin(Margin::symmetric(10.0, 4.0))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(rank.title)
                                        .size(12.5)
                                        .strong()
                                        .color(Color32::WHITE),
                                );
                            });

                        Frame::none()
                            .fill(Color32::from_rgb(20, 38, 62))
                            .rounding(Rounding::same(12.0))
                            .inner_margin(Margin::symmetric(10.0, 4.0))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "Stars: {}/{}  •  Spotted: {}/{}",
                                        self.game.total_stars(),
                                        self.game.max_total_stars(),
                                        self.game.total_solved_count(),
                                        total_fallacy_count()
                                    ))
                                    .size(12.5)
                                    .strong()
                                    .color(Color32::from_rgb(253, 224, 71)),
                                );
                            });
                    });
                });
            });
    }

    fn render_welcome(&mut self, ui: &mut egui::Ui) {
        ScrollArea::vertical().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(4.0);
                ui.label(
                    RichText::new("FALLACY ACADEMY 3D")
                        .size(32.0)
                        .strong()
                        .color(Color32::from_rgb(30, 58, 95)),
                );
                ui.label(
                    RichText::new(format!(
                        "12 Progressive Grades  •  All {} Wikipedia Logical Fallacies  •  Cute 3D Classrooms & Teachers!",
                        total_fallacy_count()
                    ))
                    .size(15.0)
                    .strong()
                    .color(Color32::from_rgb(71, 85, 105)),
                );

                ui.add_space(10.0);

                // Live gently orbiting 3D preview of the active Grade's Classroom!
                let preview_w = ui.available_width().min(980.0);
                let (preview_rect, _) =
                    ui.allocate_exact_size(Vec2::new(preview_w, 295.0), Sense::hover());

                let preview_grade = self.game.current_grade_spec();
                let orbit_angle = (self.elapsed * 0.35).sin() * 0.42;
                let preview_eye = Vec3::new(
                    orbit_angle.sin() * 9.2,
                    4.4,
                    -0.3 + orbit_angle.cos() * 9.2,
                );
                let preview_cam = Camera3D::look_at(preview_eye, Vec3::new(0.0, 1.05, -0.5), 42.0);
                let vis_students = self.build_student_visuals(preview_grade, None);
                render_classroom_3d(
                    ui.painter(),
                    preview_rect,
                    &preview_cam,
                    preview_grade,
                    &vis_students,
                    false,
                    true,
                    self.elapsed,
                );

                ui.add_space(14.0);

                // 3-step How-to-Play cards
                ui.allocate_ui(Vec2::new(preview_w, 114.0), |ui| {
                    ui.columns(3, |cols| {
                        step_card(
                            &mut cols[0],
                            "1. Learn from Your 3D Teacher",
                            "In every grade, your 3D teacher walks you through each logical fallacy at the chalkboard before you practice!",
                            Color32::from_rgb(59, 130, 246),
                        );
                        step_card(
                            &mut cols[1],
                            "2. Practice on Cute 3D Classmates",
                            "Orbit your 3D classroom, click any kid raising their hand, and spot which fallacy is hiding in their argument!",
                            Color32::from_rgb(245, 158, 11),
                        );
                        step_card(
                            &mut cols[2],
                            "3. Graduate Grade to Grade",
                            "Master Grade 1's everyday tricks to unlock Grade 2, climbing all the way to Grade 12 Formal Syllogisms!",
                            Color32::from_rgb(34, 197, 94),
                        );
                    });
                });

                ui.add_space(12.0);

                // Detective Name & Start Controls
                Frame::none()
                    .fill(Color32::WHITE)
                    .rounding(Rounding::same(16.0))
                    .stroke(Stroke::new(1.5_f32, Color32::from_rgb(220, 206, 182)))
                    .inner_margin(Margin::symmetric(24.0, 16.0))
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Your Student / Detective Name:")
                                        .size(15.5)
                                        .strong()
                                        .color(Color32::from_rgb(48, 58, 74)),
                                );
                                let resp = ui.add(
                                    egui::TextEdit::singleline(&mut self.game.progress.player_name)
                                        .desired_width(210.0)
                                        .font(egui::FontId::proportional(15.5)),
                                );
                                if resp.changed() {
                                    self.game.save_progress();
                                }
                            });

                            ui.add_space(12.0);

                            let cur_num = self.game.active_grade + 1;
                            ui.horizontal(|ui| {
                                if big_button(
                                    ui,
                                    &format!("Enter Grade {} Classroom!", cur_num),
                                    Color32::from_rgb(34, 197, 94),
                                ) {
                                    let idx = self.game.active_grade;
                                    self.game.enter_grade(idx);
                                }
                                ui.add_space(10.0);
                                if big_button(
                                    ui,
                                    "Choose Grade (1–12 Map)",
                                    Color32::from_rgb(59, 130, 246),
                                ) {
                                    self.game.screen = Screen::AcademyMap;
                                }
                                ui.add_space(10.0);
                                if big_button(
                                    ui,
                                    "104-Fallacy Encyclopedia",
                                    Color32::from_rgb(168, 85, 247),
                                ) {
                                    self.game.screen = Screen::Encyclopedia;
                                }
                            });
                        });
                    });
            });
        });
    }

    fn render_academy_map(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Logic Academy Campus — Grades 1 through 12")
                        .size(23.0)
                        .strong()
                        .color(Color32::from_rgb(30, 41, 59)),
                );
                ui.label(
                    RichText::new(
                        "Master simpler fallacies in earlier grades to unlock new 3D classrooms, teachers, and advanced logic!",
                    )
                    .size(14.0)
                    .color(Color32::from_rgb(100, 116, 139)),
                );
            });

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let mut free = self.game.progress.free_explore_all_grades;
                if ui
                    .checkbox(&mut free, "Unlock All Grades (Teacher / Free Explore)")
                    .changed()
                {
                    self.game.progress.free_explore_all_grades = free;
                    self.game.save_progress();
                }
            });
        });

        ui.add_space(10.0);

        let mut enter_idx: Option<usize> = None;

        ScrollArea::vertical().show(ui, |ui| {
            let grades = all_grades();
            for row in 0..4 {
                ui.columns(3, |cols| {
                    for col in 0..3 {
                        let idx = row * 3 + col;
                        let g = grades[idx];
                        let unlocked = self.game.is_grade_unlocked(idx);
                        let mastered = self.game.is_grade_mastered(idx);
                        let solved = self.game.grade_solved_count(idx);
                        let total = g.fallacies.len();
                        let stars = self.game.grade_stars(idx);
                        let max_stars = self.game.grade_max_stars(idx);

                        let accent = rgb(g.theme.accent_rgb);
                        let bg = if !unlocked {
                            Color32::from_rgb(241, 245, 249)
                        } else if mastered {
                            Color32::from_rgb(240, 253, 244)
                        } else {
                            Color32::WHITE
                        };
                        let border = if mastered {
                            Color32::from_rgb(34, 197, 94)
                        } else if unlocked {
                            accent
                        } else {
                            Color32::from_rgb(203, 213, 225)
                        };

                        Frame::none()
                            .fill(bg)
                            .rounding(Rounding::same(16.0))
                            .stroke(Stroke::new(2.0_f32, border))
                            .inner_margin(Margin::same(14.0))
                            .show(&mut cols[col], |ui| {
                                ui.horizontal(|ui| {
                                    Frame::none()
                                        .fill(if unlocked {
                                            accent
                                        } else {
                                            Color32::from_rgb(148, 163, 184)
                                        })
                                        .rounding(Rounding::same(8.0))
                                        .inner_margin(Margin::symmetric(8.0, 3.0))
                                        .show(ui, |ui| {
                                            ui.label(
                                                RichText::new(format!("Grade {}", g.grade_num))
                                                    .size(13.0)
                                                    .strong()
                                                    .color(Color32::WHITE),
                                            );
                                        });

                                    ui.label(
                                        RichText::new(g.room_name)
                                            .size(15.0)
                                            .strong()
                                            .color(Color32::from_rgb(30, 41, 59)),
                                    );
                                });

                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(format!(
                                        "Teacher: {}  •  {} fallacies",
                                        g.teacher.name, total
                                    ))
                                    .size(12.5)
                                    .strong()
                                    .color(Color32::from_rgb(71, 85, 105)),
                                );
                                ui.label(
                                    RichText::new(g.summary)
                                        .size(12.5)
                                        .color(Color32::from_rgb(100, 116, 139)),
                                );

                                ui.add_space(6.0);
                                // Progress bar
                                let frac = solved as f32 / (total as f32).max(1.0);
                                ui.add(
                                    egui::ProgressBar::new(frac)
                                        .text(format!(
                                            "{}/{} spotted  •  {}/{} stars",
                                            solved, total, stars, max_stars
                                        ))
                                        .fill(if mastered {
                                            Color32::from_rgb(34, 197, 94)
                                        } else {
                                            accent
                                        }),
                                );

                                ui.add_space(8.0);
                                if unlocked {
                                    let btn_text = if mastered {
                                        "Revisit 3D Classroom"
                                    } else if solved > 0 {
                                        "Continue Grade ->"
                                    } else {
                                        "Enter Classroom & Meet Teacher ->"
                                    };
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new(btn_text)
                                                    .size(13.0)
                                                    .strong()
                                                    .color(Color32::WHITE),
                                            )
                                            .fill(if mastered {
                                                Color32::from_rgb(22, 163, 74)
                                            } else {
                                                accent
                                            })
                                            .min_size(Vec2::new(ui.available_width(), 32.0)),
                                        )
                                        .clicked()
                                    {
                                        enter_idx = Some(idx);
                                    }
                                } else {
                                    ui.label(
                                        RichText::new(format!(
                                            "Locked — Master Grade {} to unlock!",
                                            g.grade_num - 1
                                        ))
                                        .size(12.5)
                                        .italics()
                                        .color(Color32::from_rgb(100, 116, 139)),
                                    );
                                }
                            });
                    }
                });
                ui.add_space(12.0);
            }
        });

        if let Some(idx) = enter_idx {
            self.game.enter_grade(idx);
        }
    }

    fn render_classroom_screen(&mut self, ui: &mut egui::Ui) {
        let grade = self.game.current_grade_spec();
        let mode = self.game.mode.clone();
        let full_rect = ui.available_rect_before_wrap();

        match mode {
            ClassroomMode::Explore3D => {
                // Full-width live interactive 3D Classroom!
                let avail = ui.available_size();
                let view_h = (avail.y - 68.0).max(430.0);
                self.render_interactive_3d_viewport(ui, Vec2::new(avail.x, view_h), grade, true);

                ui.add_space(8.0);
                self.render_explore_footer(ui, grade);
            }
            ClassroomMode::TeacherLesson { lesson_idx } => {
                let avail = ui.available_size();
                let left_w = (avail.x * 0.48).clamp(380.0, 560.0);
                let right_w = (avail.x - left_w - 14.0).max(360.0);

                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        self.render_interactive_3d_viewport(
                            ui,
                            Vec2::new(left_w, (avail.y - 44.0).max(400.0)),
                            grade,
                            false,
                        );
                        ui.label(
                            RichText::new(format!(
                                "{} is teaching Grade {}'s fallacies at the 3D chalkboard!",
                                grade.teacher.name, grade.grade_num
                            ))
                            .size(13.0)
                            .color(Color32::from_rgb(71, 85, 105)),
                        );
                    });

                    ui.add_space(12.0);

                    ui.allocate_ui(Vec2::new(right_w, avail.y), |ui| {
                        self.render_teacher_lesson_panel(ui, grade, lesson_idx);
                    });
                });
            }
            ClassroomMode::PracticeStudent { slot } => {
                let avail = ui.available_size();
                let left_w = (avail.x * 0.44).clamp(350.0, 520.0);
                let right_w = (avail.x - left_w - 14.0).max(380.0);

                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        self.render_interactive_3d_viewport(
                            ui,
                            Vec2::new(left_w, (avail.y - 44.0).max(400.0)),
                            grade,
                            false,
                        );
                        ui.label(
                            RichText::new(format!(
                                "Talking with {} in Grade {} • Click another 3D kid or return to room anytime!",
                                grade.fallacies[slot].student_name, grade.grade_num
                            ))
                            .size(12.5)
                            .color(Color32::from_rgb(71, 85, 105)),
                        );
                    });

                    ui.add_space(12.0);

                    ui.allocate_ui(Vec2::new(right_w, avail.y), |ui| {
                        self.render_practice_student_panel(ui, grade, slot);
                    });
                });
            }
            ClassroomMode::GradePromoted => {
                let avail = ui.available_size();
                let left_w = (avail.x * 0.48).clamp(360.0, 540.0);
                let right_w = (avail.x - left_w - 14.0).max(360.0);

                ui.horizontal_top(|ui| {
                    self.render_interactive_3d_viewport(
                        ui,
                        Vec2::new(left_w, avail.y.max(420.0)),
                        grade,
                        true,
                    );
                    ui.add_space(12.0);
                    ui.allocate_ui(Vec2::new(right_w, avail.y), |ui| {
                        self.render_grade_promoted_panel(ui, grade);
                    });
                });
            }
        }

        // Confetti burst overlay when a student's fallacy is spotted!
        if let Some(p) = self.game.practice.as_ref() {
            if p.celebration_timer > 0.0 {
                draw_confetti(
                    ui.painter(),
                    full_rect,
                    p.celebration_timer,
                    self.game.confetti_seed,
                );
            }
        }
    }

    fn render_interactive_3d_viewport(
        &mut self,
        ui: &mut egui::Ui,
        size: Vec2,
        grade: &GradeSpec,
        allow_orbit: bool,
    ) {
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click_and_drag());

        // Handle 3D camera orbit & scroll zoom when exploring!
        if allow_orbit {
            if resp.dragged() {
                let delta = resp.drag_delta();
                self.camera_rig.drag_orbit(delta.x, delta.y);
            }
            if resp.hovered() {
                let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                if scroll.abs() > 0.1 {
                    self.camera_rig.adjust_zoom(scroll);
                }
            }
        }

        let cam = self.camera_rig.camera();

        // 3D Ray-Sphere Picking on hover/click
        self.hovered_hit = resp
            .hover_pos()
            .and_then(|pos| pick_classroom_3d(&cam, rect, pos, grade.fallacies.len()));

        if self.hovered_hit.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }

        let selected_slot = match self.game.mode {
            ClassroomMode::PracticeStudent { slot } => Some(slot),
            _ => None,
        };
        let vis_students = self.build_student_visuals(grade, selected_slot);
        let teacher_hovered = self.hovered_hit == Some(SceneHit::Teacher);
        let teacher_teaching = matches!(self.game.mode, ClassroomMode::TeacherLesson { .. });

        render_classroom_3d(
            ui.painter(),
            rect,
            &cam,
            grade,
            &vis_students,
            teacher_hovered,
            teacher_teaching,
            self.elapsed,
        );

        // Handle clicks on 3D Teacher or 3D Students!
        if resp.clicked() {
            if let Some(pos) = resp.interact_pointer_pos() {
                if let Some(hit) = pick_classroom_3d(&cam, rect, pos, grade.fallacies.len()) {
                    match hit {
                        SceneHit::Teacher => self.game.start_teacher_lesson(0),
                        SceneHit::Student(slot) => self.game.open_student(slot),
                    }
                }
            }
        }
    }

    fn build_student_visuals(
        &self,
        grade: &GradeSpec,
        selected_slot: Option<usize>,
    ) -> Vec<StudentVisualState> {
        grade
            .fallacies
            .iter()
            .enumerate()
            .map(|(slot, f)| StudentVisualState {
                slot,
                name: f.student_name,
                solved_stars: self.game.solved_record(f.id).map(|r| r.stars),
                selected: selected_slot == Some(slot),
                hovered: self.hovered_hit == Some(SceneHit::Student(slot)),
            })
            .collect()
    }

    fn render_explore_footer(&mut self, ui: &mut egui::Ui, grade: &GradeSpec) {
        let solved = self.game.grade_solved_count(self.game.active_grade);
        let total = grade.fallacies.len();
        let mastered = self.game.is_grade_mastered(self.game.active_grade);

        Frame::none()
            .fill(Color32::WHITE)
            .rounding(Rounding::same(14.0))
            .stroke(Stroke::new(1.5_f32, Color32::from_rgb(220, 206, 182)))
            .inner_margin(Margin::symmetric(14.0, 9.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "Drag to orbit 3D room • Scroll to zoom • Click {} for Lesson or any 3D kid! ({}/{})",
                            grade.teacher.name, solved, total
                        ))
                        .size(13.5)
                        .color(Color32::from_rgb(71, 85, 105)),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if mastered {
                            if self.game.active_grade + 1 < 12 {
                                let next_g = grade_spec(self.game.active_grade + 1);
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(format!(
                                                "Graduate to Grade {} ({}) ->",
                                                next_g.grade_num, next_g.room_name
                                            ))
                                            .size(13.5)
                                            .strong()
                                            .color(Color32::WHITE),
                                        )
                                        .fill(Color32::from_rgb(234, 179, 8)),
                                    )
                                    .clicked()
                                {
                                    let next_idx = self.game.active_grade + 1;
                                    self.game.enter_grade(next_idx);
                                }
                            } else if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("View Grandmaster Diploma!")
                                            .size(13.5)
                                            .strong()
                                            .color(Color32::WHITE),
                                    )
                                    .fill(Color32::from_rgb(234, 179, 8)),
                                )
                                .clicked()
                            {
                                self.game.screen = Screen::Diploma;
                            }
                        } else if let Some(slot) = self.game.next_unsolved_slot() {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(format!(
                                            "Practice with {} ->",
                                            grade.fallacies[slot].student_name
                                        ))
                                        .size(13.5)
                                        .strong()
                                        .color(Color32::WHITE),
                                    )
                                    .fill(Color32::from_rgb(34, 197, 94)),
                                )
                                .clicked()
                            {
                                self.game.open_student(slot);
                            }
                        }

                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(format!("{}'s Lesson", grade.teacher.name))
                                        .size(13.0)
                                        .strong()
                                        .color(Color32::WHITE),
                                )
                                .fill(Color32::from_rgb(59, 130, 246)),
                            )
                            .clicked()
                        {
                            self.game.start_teacher_lesson(0);
                        }
                    });
                });
            });
    }

    fn render_teacher_lesson_panel(
        &mut self,
        ui: &mut egui::Ui,
        grade: &GradeSpec,
        lesson_idx: usize,
    ) {
        let fallacy = &grade.fallacies[lesson_idx];
        let total = grade.fallacies.len();
        let cat_col = rgb(fallacy.category.color_rgb());

        ScrollArea::vertical().id_salt("teacher_lesson_scroll").show(ui, |ui| {
            Frame::none()
                .fill(Color32::WHITE)
                .rounding(Rounding::same(18.0))
                .stroke(Stroke::new(2.2_f32, rgb(grade.theme.accent_rgb)))
                .inner_margin(Margin::same(18.0))
                .show(ui, |ui| {
                    // Teacher header + greeting
                    ui.horizontal(|ui| {
                        Frame::none()
                            .fill(rgb(grade.teacher.outfit_rgb))
                            .rounding(Rounding::same(10.0))
                            .inner_margin(Margin::symmetric(10.0, 4.0))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "{} • {}",
                                        grade.teacher.name, grade.teacher.title
                                    ))
                                    .size(13.0)
                                    .strong()
                                    .color(Color32::WHITE),
                                );
                            });

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("Fallacy {} of {}", lesson_idx + 1, total))
                                    .size(13.5)
                                    .strong()
                                    .color(Color32::from_rgb(71, 85, 105)),
                            );
                        });
                    });

                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(format!("\"{}\"", grade.teacher.greeting))
                            .size(13.0)
                            .italics()
                            .color(Color32::from_rgb(100, 116, 139)),
                    );

                    // Clickable fallacy step pills so kids can jump to any fallacy in the grade
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        for i in 0..total {
                            let active = i == lesson_idx;
                            let taught = self
                                .game
                                .progress
                                .taught_fallacies
                                .contains(grade.fallacies[i].id);
                            let fill = if active {
                                rgb(grade.theme.accent_rgb)
                            } else if taught {
                                Color32::from_rgb(220, 252, 231)
                            } else {
                                Color32::from_rgb(241, 245, 249)
                            };
                            let text_col = if active {
                                Color32::WHITE
                            } else {
                                Color32::from_rgb(30, 41, 59)
                            };
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(format!("{}", i + 1))
                                            .size(12.0)
                                            .strong()
                                            .color(text_col),
                                    )
                                    .fill(fill)
                                    .min_size(Vec2::new(28.0, 24.0)),
                                )
                                .clicked()
                            {
                                self.game.start_teacher_lesson(i);
                            }
                        }
                    });

                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(10.0);

                    // Fallacy Name + Category badge
                    Frame::none()
                        .fill(lighten(cat_col, 0.84))
                        .rounding(Rounding::same(8.0))
                        .inner_margin(Margin::symmetric(9.0, 3.0))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(fallacy.category.label())
                                    .size(12.0)
                                    .strong()
                                    .color(darken(cat_col, 0.72)),
                            );
                        });

                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(fallacy.name)
                            .size(22.0)
                            .strong()
                            .color(Color32::from_rgb(24, 34, 48)),
                    );
                    ui.label(
                        RichText::new(format!("Kid Nickname: \"{}\"", fallacy.nickname))
                            .size(14.5)
                            .strong()
                            .color(darken(cat_col, 0.76)),
                    );

                    ui.add_space(10.0);
                    ui.label(
                        RichText::new(fallacy.teacher_explanation)
                            .size(15.5)
                            .color(Color32::from_rgb(30, 41, 59)),
                    );

                    ui.add_space(10.0);
                    // Detective Clue box
                    Frame::none()
                        .fill(Color32::from_rgb(254, 249, 235))
                        .rounding(Rounding::same(12.0))
                        .stroke(Stroke::new(1.5_f32, Color32::from_rgb(245, 198, 92)))
                        .inner_margin(Margin::same(12.0))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new("Teacher's Secret Detective Clue:")
                                    .size(13.5)
                                    .strong()
                                    .color(Color32::from_rgb(146, 64, 14)),
                            );
                            ui.label(
                                RichText::new(fallacy.detective_clue)
                                    .size(14.0)
                                    .color(Color32::from_rgb(56, 40, 20)),
                            );
                        });

                    ui.add_space(10.0);
                    // Bad vs Good example cards
                    Frame::none()
                        .fill(Color32::from_rgb(254, 242, 242))
                        .rounding(Rounding::same(11.0))
                        .stroke(Stroke::new(1.2_f32, Color32::from_rgb(248, 113, 113)))
                        .inner_margin(Margin::same(11.0))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new("Tricky Fallacy Example:")
                                    .size(13.0)
                                    .strong()
                                    .color(Color32::from_rgb(185, 28, 28)),
                            );
                            ui.label(
                                RichText::new(format!("\"{}\"", fallacy.teacher_bad_example))
                                    .size(13.5)
                                    .color(Color32::from_rgb(51, 65, 85)),
                            );
                        });

                    ui.add_space(6.0);
                    Frame::none()
                        .fill(Color32::from_rgb(240, 253, 244))
                        .rounding(Rounding::same(11.0))
                        .stroke(Stroke::new(1.2_f32, Color32::from_rgb(74, 222, 128)))
                        .inner_margin(Margin::same(11.0))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new("Fair & Logical Example:")
                                    .size(13.0)
                                    .strong()
                                    .color(Color32::from_rgb(21, 128, 61)),
                            );
                            ui.label(
                                RichText::new(format!("\"{}\"", fallacy.teacher_good_example))
                                    .size(13.5)
                                    .color(Color32::from_rgb(51, 65, 85)),
                            );
                        });

                    ui.add_space(14.0);
                    // Lesson Navigation buttons
                    ui.horizontal(|ui| {
                        if lesson_idx > 0
                            && ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("<- Previous")
                                            .size(14.0)
                                            .strong()
                                            .color(Color32::from_rgb(51, 65, 85)),
                                    )
                                    .fill(Color32::from_rgb(226, 232, 240)),
                                )
                                .clicked()
                        {
                            self.game.prev_teacher_lesson();
                        }

                        if lesson_idx + 1 < total {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Got it! Next Fallacy ->")
                                            .size(14.5)
                                            .strong()
                                            .color(Color32::WHITE),
                                    )
                                    .fill(Color32::from_rgb(59, 130, 246)),
                                )
                                .clicked()
                            {
                                self.game.advance_teacher_lesson();
                            }
                        } else if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("Lesson Complete! Practice on Classmates ->")
                                        .size(14.5)
                                        .strong()
                                        .color(Color32::WHITE),
                                )
                                .fill(Color32::from_rgb(34, 197, 94)),
                            )
                            .clicked()
                        {
                            self.game.finish_teacher_lesson();
                        }

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if lesson_idx + 1 < total
                                && ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new("Skip to Practice")
                                                .size(12.5)
                                                .color(Color32::from_rgb(100, 116, 139)),
                                        )
                                        .fill(Color32::from_rgb(241, 245, 249)),
                                    )
                                    .clicked()
                            {
                                self.game.finish_teacher_lesson();
                            }
                        });
                    });
                });
        });
    }

    fn render_practice_student_panel(
        &mut self,
        ui: &mut egui::Ui,
        grade: &GradeSpec,
        slot: usize,
    ) {
        let scenario = &grade.fallacies[slot];
        let (solved, hint_shown, wrong_id) = if let Some(p) = self.game.practice.as_ref() {
            (p.solved_just_now, p.hint_shown, p.wrong_guess_id)
        } else {
            (
                self.game.solved_record(scenario.id).is_some(),
                false,
                None,
            )
        };
        let existing_stars = self.game.solved_record(scenario.id).map(|r| r.stars);

        let mut guess_clicked: Option<&'static str> = None;
        let mut ask_hint = false;
        let mut open_lesson = false;
        let mut back_to_room = false;
        let mut next_student: Option<usize> = None;
        let mut show_promoted = false;

        ScrollArea::vertical().id_salt("student_practice_scroll").show(ui, |ui| {
            // Top bar with Back / Hint / Review Lesson
            ui.horizontal(|ui| {
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("<- 3D Classroom")
                                .size(13.0)
                                .strong()
                                .color(Color32::from_rgb(51, 65, 85)),
                        )
                        .fill(Color32::from_rgb(226, 232, 240)),
                    )
                    .clicked()
                {
                    back_to_room = true;
                }

                if !solved
                    && ui
                        .add_enabled(
                            !hint_shown,
                            egui::Button::new(
                                RichText::new(if hint_shown {
                                    "Hint Shown"
                                } else {
                                    "Teacher Hint"
                                })
                                .size(13.0)
                                .strong()
                                .color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(245, 158, 11)),
                        )
                        .clicked()
                {
                    ask_hint = true;
                }

                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("Review Teacher Lesson")
                                .size(13.0)
                                .strong()
                                .color(Color32::WHITE),
                        )
                        .fill(Color32::from_rgb(59, 130, 246)),
                    )
                    .clicked()
                {
                    open_lesson = true;
                }
            });

            ui.add_space(8.0);

            // Student's Speech Bubble
            Frame::none()
                .fill(Color32::WHITE)
                .rounding(Rounding::same(18.0))
                .stroke(Stroke::new(2.4_f32, rgb(grade.theme.accent_rgb)))
                .inner_margin(Margin::same(16.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("{} says:", scenario.student_name))
                                .size(16.0)
                                .strong()
                                .color(Color32::from_rgb(30, 41, 59)),
                        );
                        Frame::none()
                            .fill(lighten(rgb(grade.theme.accent_rgb), 0.84))
                            .rounding(Rounding::same(8.0))
                            .inner_margin(Margin::symmetric(8.0, 3.0))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(scenario.topic)
                                        .size(12.0)
                                        .strong()
                                        .color(darken(rgb(grade.theme.accent_rgb), 0.72)),
                                );
                            });
                    });
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(format!("\"{}\"", scenario.student_argument))
                            .size(17.5)
                            .color(Color32::from_rgb(24, 34, 48)),
                    );
                });

            if hint_shown && !solved {
                ui.add_space(6.0);
                Frame::none()
                    .fill(Color32::from_rgb(254, 243, 199))
                    .rounding(Rounding::same(12.0))
                    .stroke(Stroke::new(1.4_f32, Color32::from_rgb(245, 158, 11)))
                    .inner_margin(Margin::same(11.0))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} whispers: {}",
                                grade.teacher.name, scenario.hint
                            ))
                            .size(13.5)
                            .strong()
                            .color(Color32::from_rgb(120, 53, 15)),
                        );
                    });
            }

            if let Some(wid) = wrong_id {
                if !solved {
                    ui.add_space(6.0);
                    Frame::none()
                        .fill(Color32::from_rgb(254, 226, 226))
                        .rounding(Rounding::same(12.0))
                        .stroke(Stroke::new(1.4_f32, Color32::from_rgb(239, 68, 68)))
                        .inner_margin(Margin::same(11.0))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(self.game.wrong_guess_feedback(wid))
                                    .size(13.0)
                                    .color(Color32::from_rgb(153, 27, 27)),
                            );
                        });
                }
            }

            ui.add_space(10.0);

            if !solved {
                ui.label(
                    RichText::new(format!(
                        "Which Grade {} logical fallacy did {} use?",
                        grade.grade_num, scenario.student_name
                    ))
                    .size(15.5)
                    .strong()
                    .color(Color32::from_rgb(30, 41, 59)),
                );
                ui.add_space(4.0);

                // Clean 2-column grid of this grade's 8 or 9 fallacies!
                ui.columns(2, |cols| {
                    for (i, f) in grade.fallacies.iter().enumerate() {
                        let col = i % 2;
                        if fallacy_choice_button(&mut cols[col], f, wrong_id == Some(f.id)) {
                            guess_clicked = Some(f.id);
                        }
                        cols[col].add_space(6.0);
                    }
                });
            } else {
                // Celebration & Fair Rewrite Card!
                Frame::none()
                    .fill(Color32::from_rgb(240, 253, 244))
                    .rounding(Rounding::same(16.0))
                    .stroke(Stroke::new(2.2_f32, Color32::from_rgb(34, 197, 94)))
                    .inner_margin(Margin::same(16.0))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!(
                                "Fallacy Spotted: {} — \"{}\"",
                                scenario.name, scenario.nickname
                            ))
                            .size(17.5)
                            .strong()
                            .color(Color32::from_rgb(21, 128, 61)),
                        );
                        if let Some(stars) = existing_stars {
                            ui.label(
                                RichText::new(format!(
                                    "Earned {} / 3 Gold Stars!  {}",
                                    stars,
                                    "*".repeat(stars as usize)
                                ))
                                .size(14.0)
                                .strong()
                                .color(Color32::from_rgb(180, 83, 9)),
                            );
                        }

                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(scenario.spot_explanation)
                                .size(14.5)
                                .color(Color32::from_rgb(30, 41, 59)),
                        );

                        ui.add_space(10.0);
                        Frame::none()
                            .fill(Color32::WHITE)
                            .rounding(Rounding::same(11.0))
                            .stroke(Stroke::new(1.3_f32, Color32::from_rgb(134, 239, 172)))
                            .inner_margin(Margin::same(12.0))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "How {} can make a FAIR argument instead:",
                                        scenario.student_name
                                    ))
                                    .size(13.0)
                                    .strong()
                                    .color(Color32::from_rgb(22, 101, 52)),
                                );
                                ui.label(
                                    RichText::new(format!("\"{}\"", scenario.fair_rewrite))
                                        .size(14.0)
                                        .italics()
                                        .color(Color32::from_rgb(30, 41, 59)),
                                );
                            });

                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            if self.game.is_grade_mastered(self.game.active_grade) {
                                if big_button(
                                    ui,
                                    &format!("Grade {} Mastered! Next Grade ->", grade.grade_num),
                                    Color32::from_rgb(234, 179, 8),
                                ) {
                                    show_promoted = true;
                                }
                            } else if let Some(ns) = self.game.next_unsolved_slot() {
                                if big_button(
                                    ui,
                                    &format!("Next Classmate: {} ->", grade.fallacies[ns].student_name),
                                    Color32::from_rgb(34, 197, 94),
                                ) {
                                    next_student = Some(ns);
                                }
                            }
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Back to 3D Room")
                                            .size(14.0)
                                            .strong()
                                            .color(Color32::from_rgb(51, 65, 85)),
                                    )
                                    .fill(Color32::from_rgb(226, 232, 240))
                                    .min_size(Vec2::new(136.0, 40.0)),
                                )
                                .clicked()
                            {
                                back_to_room = true;
                            }
                        });
                    });
            }
        });

        if let Some(gid) = guess_clicked {
            self.game.submit_guess(gid);
        }
        if ask_hint {
            self.game.reveal_hint();
        }
        if open_lesson {
            self.game.start_teacher_lesson(0);
        }
        if back_to_room {
            self.game.mode = ClassroomMode::Explore3D;
        }
        if let Some(ns) = next_student {
            self.game.open_student(ns);
        }
        if show_promoted {
            self.game.mode = ClassroomMode::GradePromoted;
        }
    }

    fn render_grade_promoted_panel(&mut self, ui: &mut egui::Ui, grade: &GradeSpec) {
        let stars = self.game.grade_stars(self.game.active_grade);
        let max_stars = self.game.grade_max_stars(self.game.active_grade);

        Frame::none()
            .fill(Color32::from_rgb(255, 253, 244))
            .rounding(Rounding::same(20.0))
            .stroke(Stroke::new(3.5_f32, Color32::from_rgb(234, 179, 8)))
            .inner_margin(Margin::same(24.0))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(format!("GRADE {} MASTERED!", grade.grade_num))
                            .size(28.0)
                            .strong()
                            .color(Color32::from_rgb(180, 83, 9)),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(format!(
                            "Awesome job, {}! {} is super proud of you!",
                            self.game.progress.player_name, grade.teacher.name
                        ))
                        .size(16.0)
                        .strong()
                        .color(Color32::from_rgb(30, 41, 59)),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(format!(
                            "You spotted all {} logical fallacies in {} and earned {} / {} gold stars!",
                            grade.fallacies.len(),
                            grade.room_name,
                            stars,
                            max_stars
                        ))
                        .size(14.5)
                        .color(Color32::from_rgb(71, 85, 105)),
                    );

                    ui.add_space(18.0);
                    if self.game.active_grade + 1 < 12 {
                        let next_g = grade_spec(self.game.active_grade + 1);
                        Frame::none()
                            .fill(Color32::from_rgb(239, 246, 255))
                            .rounding(Rounding::same(14.0))
                            .stroke(Stroke::new(1.5_f32, rgb(next_g.theme.accent_rgb)))
                            .inner_margin(Margin::same(14.0))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "UNLOCKED: Grade {} — {}",
                                        next_g.grade_num, next_g.room_name
                                    ))
                                    .size(16.0)
                                    .strong()
                                    .color(Color32::from_rgb(30, 64, 175)),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "New Teacher: {} • {}",
                                        next_g.teacher.name, next_g.difficulty_label
                                    ))
                                    .size(13.5)
                                    .color(Color32::from_rgb(51, 65, 85)),
                                );
                            });

                        ui.add_space(16.0);
                        if big_button(
                            ui,
                            &format!("Move Up to Grade {} ->", next_g.grade_num),
                            Color32::from_rgb(34, 197, 94),
                        ) {
                            let next_idx = self.game.active_grade + 1;
                            self.game.enter_grade(next_idx);
                        }
                    } else {
                        ui.label(
                            RichText::new(
                                "YOU CONQUERED ALL 12 GRADES & ALL 104 LOGICAL FALLACIES!",
                            )
                            .size(17.0)
                            .strong()
                            .color(Color32::from_rgb(21, 128, 61)),
                        );
                        ui.add_space(14.0);
                        if big_button(
                            ui,
                            "Claim Your Grandmaster Diploma!",
                            Color32::from_rgb(234, 179, 8),
                        ) {
                            self.game.screen = Screen::Diploma;
                        }
                    }

                    ui.add_space(10.0);
                    if ui
                        .add(
                            egui::Button::new("Stay in Current 3D Classroom")
                                .fill(Color32::from_rgb(226, 232, 240)),
                        )
                        .clicked()
                    {
                        self.game.mode = ClassroomMode::Explore3D;
                    }
                });
            });
    }

    fn render_encyclopedia(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "Complete Wikipedia Fallacy Encyclopedia ({} Fallacies)",
                    total_fallacy_count()
                ))
                .size(21.0)
                .strong()
                .color(Color32::from_rgb(30, 41, 59)),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.game.encyclopedia_search)
                        .hint_text("Search fallacy name, clue, or category...")
                        .desired_width(280.0),
                );
            });
        });

        ui.add_space(6.0);
        // Grade filter bar
        ui.horizontal_wrapped(|ui| {
            if filter_chip(ui, "All 12 Grades", self.game.encyclopedia_grade_filter.is_none()) {
                self.game.encyclopedia_grade_filter = None;
            }
            for gi in 0..12 {
                if filter_chip(
                    ui,
                    &format!("G{}", gi + 1),
                    self.game.encyclopedia_grade_filter == Some(gi),
                ) {
                    self.game.encyclopedia_grade_filter = Some(gi);
                }
            }
        });

        ui.add_space(8.0);
        let q = self.game.encyclopedia_search.to_lowercase();

        ScrollArea::vertical().id_salt("encyclopedia_scroll").show(ui, |ui| {
            for (gi, g) in all_grades().iter().enumerate() {
                if let Some(filter_gi) = self.game.encyclopedia_grade_filter {
                    if filter_gi != gi {
                        continue;
                    }
                }

                let matching: Vec<&FallacyEntry> = g
                    .fallacies
                    .iter()
                    .filter(|f| {
                        if q.is_empty() {
                            return true;
                        }
                        f.name.to_lowercase().contains(&q)
                            || f.nickname.to_lowercase().contains(&q)
                            || f.teacher_explanation.to_lowercase().contains(&q)
                            || f.category.label().to_lowercase().contains(&q)
                    })
                    .collect();

                if matching.is_empty() {
                    continue;
                }

                ui.label(
                    RichText::new(format!(
                        "Grade {} — {} ({} • {})",
                        g.grade_num, g.room_name, g.teacher.name, g.difficulty_label
                    ))
                    .size(16.5)
                    .strong()
                    .color(darken(rgb(g.theme.accent_rgb), 0.78)),
                );
                ui.add_space(4.0);

                for f in matching {
                    let solved = self.game.solved_record(f.id);
                    let cat_col = rgb(f.category.color_rgb());
                    Frame::none()
                        .fill(if solved.is_some() {
                            Color32::from_rgb(240, 253, 244)
                        } else {
                            Color32::WHITE
                        })
                        .rounding(Rounding::same(12.0))
                        .stroke(Stroke::new(1.3_f32, Color32::from_rgb(218, 224, 232)))
                        .inner_margin(Margin::same(12.0))
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    RichText::new(f.name)
                                        .size(15.5)
                                        .strong()
                                        .color(Color32::from_rgb(24, 34, 48)),
                                );
                                ui.label(
                                    RichText::new(format!("\"{}\"", f.nickname))
                                        .size(13.5)
                                        .strong()
                                        .color(darken(cat_col, 0.75)),
                                );
                                Frame::none()
                                    .fill(lighten(cat_col, 0.85))
                                    .rounding(Rounding::same(7.0))
                                    .inner_margin(Margin::symmetric(7.0, 2.0))
                                    .show(ui, |ui| {
                                        ui.label(
                                            RichText::new(f.category.label())
                                                .size(11.0)
                                                .strong()
                                                .color(darken(cat_col, 0.72)),
                                        );
                                    });
                                if let Some(rec) = solved {
                                    ui.label(
                                        RichText::new(format!("  Spotted ({}/3 stars)", rec.stars))
                                            .size(12.0)
                                            .strong()
                                            .color(Color32::from_rgb(21, 128, 61)),
                                    );
                                }
                            });
                            ui.label(
                                RichText::new(f.teacher_explanation)
                                    .size(13.5)
                                    .color(Color32::from_rgb(51, 65, 85)),
                            );
                            ui.label(
                                RichText::new(format!("Clue: {}", f.detective_clue))
                                    .size(12.5)
                                    .italics()
                                    .color(Color32::from_rgb(120, 53, 15)),
                            );
                        });
                    ui.add_space(6.0);
                }
                ui.add_space(10.0);
            }
        });
    }

    fn render_diploma(&mut self, ui: &mut egui::Ui) {
        let rank = self.game.rank();
        ScrollArea::vertical().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(8.0);
                let w = ui.available_width().min(860.0);
                Frame::none()
                    .fill(Color32::from_rgb(255, 253, 245))
                    .rounding(Rounding::same(22.0))
                    .stroke(Stroke::new(5.0_f32, Color32::from_rgb(234, 179, 8)))
                    .inner_margin(Margin::same(28.0))
                    .show(ui, |ui| {
                        ui.set_max_width(w);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new("LOGIC ACADEMY DIPLOMA")
                                    .size(28.0)
                                    .strong()
                                    .color(Color32::from_rgb(32, 54, 84)),
                            );
                            ui.label(
                                RichText::new("Presented for excellence in Critical Thinking & Logical Fallacy Detection to:")
                                    .size(14.0)
                                    .color(Color32::from_rgb(100, 116, 139)),
                            );
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(&self.game.progress.player_name)
                                    .size(32.0)
                                    .strong()
                                    .color(Color32::from_rgb(180, 83, 9)),
                            );
                            ui.add_space(6.0);
                            Frame::none()
                                .fill(rgb(rank.color_rgb))
                                .rounding(Rounding::same(14.0))
                                .inner_margin(Margin::symmetric(16.0, 6.0))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(format!("{} — {}", rank.title, rank.motto))
                                            .size(14.5)
                                            .strong()
                                            .color(Color32::WHITE),
                                    );
                                });

                            ui.add_space(16.0);
                            ui.columns(3, |cols| {
                                stat_box(
                                    &mut cols[0],
                                    "Grades Mastered",
                                    &format!("{} / 12", self.game.mastered_grade_count()),
                                );
                                stat_box(
                                    &mut cols[1],
                                    "Fallacies Spotted",
                                    &format!(
                                        "{} / {}",
                                        self.game.total_solved_count(),
                                        total_fallacy_count()
                                    ),
                                );
                                stat_box(
                                    &mut cols[2],
                                    "Total Gold Stars",
                                    &format!(
                                        "{} / {}",
                                        self.game.total_stars(),
                                        self.game.max_total_stars()
                                    ),
                                );
                            });

                            ui.add_space(16.0);
                            ui.label(
                                RichText::new("Grade-by-Grade Mastery Ribbons:")
                                    .size(14.5)
                                    .strong()
                                    .color(Color32::from_rgb(51, 65, 85)),
                            );
                            ui.add_space(6.0);
                            ui.horizontal_wrapped(|ui| {
                                for (gi, g) in all_grades().iter().enumerate() {
                                    let mastered = self.game.is_grade_mastered(gi);
                                    let fill = if mastered {
                                        rgb(g.theme.accent_rgb)
                                    } else {
                                        Color32::from_rgb(226, 232, 240)
                                    };
                                    let fg = if mastered {
                                        Color32::WHITE
                                    } else {
                                        Color32::from_rgb(100, 116, 139)
                                    };
                                    Frame::none()
                                        .fill(fill)
                                        .rounding(Rounding::same(10.0))
                                        .inner_margin(Margin::symmetric(10.0, 5.0))
                                        .show(ui, |ui| {
                                            ui.label(
                                                RichText::new(format!(
                                                    "G{}: {}/{}",
                                                    g.grade_num,
                                                    self.game.grade_solved_count(gi),
                                                    g.fallacies.len()
                                                ))
                                                .size(12.5)
                                                .strong()
                                                .color(fg),
                                            );
                                        });
                                }
                            });

                            ui.add_space(18.0);
                            ui.horizontal(|ui| {
                                if big_button(
                                    ui,
                                    "Open 12-Grade Map",
                                    Color32::from_rgb(59, 130, 246),
                                ) {
                                    self.game.screen = Screen::AcademyMap;
                                }
                                ui.add_space(8.0);
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(format!(
                                                "Replay Grade {}",
                                                self.game.active_grade + 1
                                            ))
                                            .size(13.5)
                                            .color(Color32::from_rgb(185, 28, 28)),
                                        )
                                        .fill(Color32::from_rgb(254, 226, 226))
                                        .min_size(Vec2::new(140.0, 42.0)),
                                    )
                                    .clicked()
                                {
                                    self.game.reset_current_grade();
                                    self.game.screen = Screen::Classroom;
                                }
                            });
                        });
                    });
            });
        });
    }
}

fn nav_pill(ui: &mut egui::Ui, label: &str, active: bool) -> bool {
    let fill = if active {
        Color32::from_rgb(59, 130, 246)
    } else {
        Color32::from_rgb(50, 78, 112)
    };
    ui.add(
        egui::Button::new(
            RichText::new(label)
                .size(13.5)
                .strong()
                .color(Color32::WHITE),
        )
        .fill(fill)
        .rounding(Rounding::same(10.0)),
    )
    .clicked()
}

fn big_button(ui: &mut egui::Ui, label: &str, fill: Color32) -> bool {
    ui.add(
        egui::Button::new(
            RichText::new(label)
                .size(15.0)
                .strong()
                .color(Color32::WHITE),
        )
        .fill(fill)
        .rounding(Rounding::same(12.0))
        .min_size(Vec2::new(180.0, 42.0)),
    )
    .clicked()
}

fn filter_chip(ui: &mut egui::Ui, label: &str, active: bool) -> bool {
    let fill = if active {
        Color32::from_rgb(59, 130, 246)
    } else {
        Color32::from_rgb(226, 232, 240)
    };
    let fg = if active {
        Color32::WHITE
    } else {
        Color32::from_rgb(51, 65, 85)
    };
    ui.add(
        egui::Button::new(RichText::new(label).size(12.0).strong().color(fg))
            .fill(fill)
            .rounding(Rounding::same(8.0)),
    )
    .clicked()
}

fn step_card(ui: &mut egui::Ui, title: &str, body: &str, accent: Color32) {
    Frame::none()
        .fill(Color32::WHITE)
        .rounding(Rounding::same(14.0))
        .stroke(Stroke::new(2.0_f32, accent))
        .inner_margin(Margin::same(13.0))
        .show(ui, |ui| {
            ui.label(
                RichText::new(title)
                    .size(15.0)
                    .strong()
                    .color(darken(accent, 0.78)),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(body)
                    .size(13.0)
                    .color(Color32::from_rgb(71, 85, 105)),
            );
        });
}

fn stat_box(ui: &mut egui::Ui, label: &str, value: &str) {
    Frame::none()
        .fill(Color32::from_rgb(241, 245, 249))
        .rounding(Rounding::same(12.0))
        .inner_margin(Margin::symmetric(12.0, 10.0))
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new(label)
                        .size(12.5)
                        .strong()
                        .color(Color32::from_rgb(100, 116, 139)),
                );
                ui.label(
                    RichText::new(value)
                        .size(17.0)
                        .strong()
                        .color(Color32::from_rgb(30, 41, 59)),
                );
            });
        });
}

fn fallacy_choice_button(ui: &mut egui::Ui, f: &FallacyEntry, was_wrong: bool) -> bool {
    let accent = rgb(f.category.color_rgb());
    let bg = if was_wrong {
        Color32::from_rgb(254, 242, 242)
    } else {
        Color32::WHITE
    };
    let border = if was_wrong {
        Color32::from_rgb(248, 113, 113)
    } else {
        Color32::from_rgb(214, 222, 232)
    };

    let resp = Frame::none()
        .fill(bg)
        .rounding(Rounding::same(12.0))
        .stroke(Stroke::new(1.6_f32, border))
        .inner_margin(Margin::symmetric(11.0, 9.0))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(f.name)
                        .size(13.5)
                        .strong()
                        .color(Color32::from_rgb(24, 34, 48)),
                );
                ui.label(
                    RichText::new(f.nickname)
                        .size(11.5)
                        .color(darken(accent, 0.78)),
                );
            });
        })
        .response
        .interact(Sense::click());

    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        ui.painter().rect_stroke(
            resp.rect,
            Rounding::same(12.0),
            Stroke::new(2.4_f32, accent),
        );
    }
    resp.clicked()
}
