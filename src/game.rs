use crate::curriculum::{FallacyEntry, GradeSpec};
use crate::grades_1_to_4::GRADES_1_TO_4;
use crate::grades_5_to_8::GRADES_5_TO_8;
use crate::grades_9_to_12::GRADES_9_TO_12;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;

/// Returns all 12 progressive grades from Grade 1 (Beginner) to Grade 12 (Grandmaster).
pub fn all_grades() -> [&'static GradeSpec; 12] {
    [
        &GRADES_1_TO_4[0],
        &GRADES_1_TO_4[1],
        &GRADES_1_TO_4[2],
        &GRADES_1_TO_4[3],
        &GRADES_5_TO_8[0],
        &GRADES_5_TO_8[1],
        &GRADES_5_TO_8[2],
        &GRADES_5_TO_8[3],
        &GRADES_9_TO_12[0],
        &GRADES_9_TO_12[1],
        &GRADES_9_TO_12[2],
        &GRADES_9_TO_12[3],
    ]
}

/// Returns the `GradeSpec` for `grade_idx` (0..12).
pub fn grade_spec(grade_idx: usize) -> &'static GradeSpec {
    all_grades()[grade_idx.min(11)]
}

/// Total number of logical fallacies in the entire 12-grade curriculum (104).
pub fn total_fallacy_count() -> usize {
    all_grades().iter().map(|g| g.fallacies.len()).sum()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SolvedRecord {
    pub stars: u8, // 1..=3
    pub attempts: u32,
    pub used_hint: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SavedProgress {
    pub player_name: String,
    /// Fallacy IDs explained by the teacher and reviewed by the player.
    pub taught_fallacies: HashSet<String>,
    /// Grade indices (0..12) whose Teacher Lesson the player has completed.
    pub completed_lessons: HashSet<usize>,
    /// Fallacy IDs spotted on classmates in 3D classrooms.
    pub solved_fallacies: HashMap<String, SolvedRecord>,
    /// Highest unlocked grade index (0 = Grade 1 unlocked by default, up to 11 = Grade 12).
    pub highest_unlocked_grade: usize,
    /// Optional educator/parent override allowing free access to all 12 grades.
    pub free_explore_all_grades: bool,
    pub best_streak: u32,
}

/// Top-level application view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Screen {
    Welcome,
    AcademyMap,
    Classroom,
    Encyclopedia,
    Diploma,
}

/// Interactive mode inside the active 3D classroom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClassroomMode {
    /// Teacher stands at the 3D chalkboard and teaches each fallacy in the grade one by one.
    TeacherLesson { lesson_idx: usize },
    /// Player orbits the 3D classroom and clicks any 3D student raising their hand!
    Explore3D,
    /// Camera zooms to a 3D student's desk while the player spots their fallacy.
    PracticeStudent { slot: usize },
    /// Celebratory promotion card when all students in the grade are mastered!
    GradePromoted,
}

#[derive(Debug, Clone)]
pub struct PracticeState {
    pub slot: usize,
    pub attempts: u32,
    pub hint_shown: bool,
    pub wrong_guess_id: Option<&'static str>,
    pub solved_just_now: bool,
    pub celebration_timer: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct DetectiveRank {
    pub title: &'static str,
    pub motto: &'static str,
    pub color_rgb: [u8; 3],
}

pub struct GameState {
    pub screen: Screen,
    pub active_grade: usize, // 0..12
    pub mode: ClassroomMode,
    pub progress: SavedProgress,
    pub practice: Option<PracticeState>,
    pub current_streak: u32,
    pub confetti_seed: u32,
    pub encyclopedia_search: String,
    pub encyclopedia_grade_filter: Option<usize>,
}

impl GameState {
    pub fn new(load_disk: bool) -> Self {
        let mut progress = if load_disk {
            Self::load_progress().unwrap_or_default()
        } else {
            SavedProgress::default()
        };
        if progress.player_name.trim().is_empty() {
            progress.player_name = "Detective".to_string();
        }
        Self {
            screen: Screen::Welcome,
            active_grade: progress.highest_unlocked_grade.min(11),
            mode: ClassroomMode::TeacherLesson { lesson_idx: 0 },
            progress,
            practice: None,
            current_streak: 0,
            confetti_seed: 7,
            encyclopedia_search: String::new(),
            encyclopedia_grade_filter: None,
        }
    }

    pub fn progress_file_path() -> Option<PathBuf> {
        ProjectDirs::from("io.github", "fallacyclassroom", "fallacy-classroom")
            .map(|dirs| dirs.data_dir().join("progress_v2.json"))
    }

    pub fn load_progress() -> Option<SavedProgress> {
        let path = Self::progress_file_path()?;
        let data = fs::read_to_string(path).ok()?;
        serde_json::from_str(&data).ok()
    }

    pub fn save_progress(&self) {
        if let Some(path) = Self::progress_file_path() {
            if let Some(parent) = path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if let Ok(json) = serde_json::to_string_pretty(&self.progress) {
                let _ = fs::write(path, json);
            }
        }
    }

    pub fn current_grade_spec(&self) -> &'static GradeSpec {
        grade_spec(self.active_grade)
    }

    pub fn is_grade_unlocked(&self, grade_idx: usize) -> bool {
        self.progress.free_explore_all_grades || grade_idx <= self.progress.highest_unlocked_grade
    }

    pub fn grade_solved_count(&self, grade_idx: usize) -> usize {
        grade_spec(grade_idx)
            .fallacies
            .iter()
            .filter(|f| self.progress.solved_fallacies.contains_key(f.id))
            .count()
    }

    pub fn is_grade_mastered(&self, grade_idx: usize) -> bool {
        let g = grade_spec(grade_idx);
        self.grade_solved_count(grade_idx) >= g.fallacies.len()
    }

    pub fn grade_stars(&self, grade_idx: usize) -> u32 {
        grade_spec(grade_idx)
            .fallacies
            .iter()
            .filter_map(|f| self.progress.solved_fallacies.get(f.id))
            .map(|r| r.stars as u32)
            .sum()
    }

    pub fn grade_max_stars(&self, grade_idx: usize) -> u32 {
        (grade_spec(grade_idx).fallacies.len() as u32) * 3
    }

    pub fn total_solved_count(&self) -> usize {
        self.progress.solved_fallacies.len()
    }

    pub fn total_stars(&self) -> u32 {
        self.progress
            .solved_fallacies
            .values()
            .map(|r| r.stars as u32)
            .sum()
    }

    pub fn max_total_stars(&self) -> u32 {
        (total_fallacy_count() as u32) * 3
    }

    pub fn mastered_grade_count(&self) -> usize {
        (0..12).filter(|&i| self.is_grade_mastered(i)).count()
    }

    pub fn solved_record(&self, fallacy_id: &str) -> Option<&SolvedRecord> {
        self.progress.solved_fallacies.get(fallacy_id)
    }

    pub fn enter_grade(&mut self, grade_idx: usize) {
        if !self.is_grade_unlocked(grade_idx) {
            return;
        }
        self.active_grade = grade_idx.min(11);
        self.practice = None;
        self.screen = Screen::Classroom;

        // Always start with the Teacher's Lesson the first time a student enters a grade!
        if self.progress.completed_lessons.contains(&self.active_grade) {
            self.mode = ClassroomMode::Explore3D;
        } else {
            self.start_teacher_lesson(0);
        }
    }

    pub fn start_teacher_lesson(&mut self, lesson_idx: usize) {
        let g = self.current_grade_spec();
        let idx = lesson_idx.min(g.fallacies.len().saturating_sub(1));
        self.progress
            .taught_fallacies
            .insert(g.fallacies[idx].id.to_string());
        self.practice = None;
        self.mode = ClassroomMode::TeacherLesson { lesson_idx: idx };
        self.save_progress();
    }

    pub fn advance_teacher_lesson(&mut self) {
        let g = self.current_grade_spec();
        if let ClassroomMode::TeacherLesson { lesson_idx } = self.mode {
            if lesson_idx + 1 < g.fallacies.len() {
                self.start_teacher_lesson(lesson_idx + 1);
            } else {
                self.finish_teacher_lesson();
            }
        }
    }

    pub fn prev_teacher_lesson(&mut self) {
        if let ClassroomMode::TeacherLesson { lesson_idx } = self.mode {
            if lesson_idx > 0 {
                self.start_teacher_lesson(lesson_idx - 1);
            }
        }
    }

    pub fn finish_teacher_lesson(&mut self) {
        let g = self.current_grade_spec();
        for f in g.fallacies {
            self.progress.taught_fallacies.insert(f.id.to_string());
        }
        self.progress.completed_lessons.insert(self.active_grade);
        self.mode = ClassroomMode::Explore3D;
        self.save_progress();
    }

    pub fn open_student(&mut self, slot: usize) {
        let g = self.current_grade_spec();
        if slot >= g.fallacies.len() {
            return;
        }
        let f = &g.fallacies[slot];
        let already = self.progress.solved_fallacies.contains_key(f.id);
        self.practice = Some(PracticeState {
            slot,
            attempts: 0,
            hint_shown: false,
            wrong_guess_id: None,
            solved_just_now: already,
            celebration_timer: 0.0,
        });
        self.mode = ClassroomMode::PracticeStudent { slot };
    }

    pub fn reveal_hint(&mut self) {
        if let Some(p) = self.practice.as_mut() {
            p.hint_shown = true;
        }
    }

    /// Submit a fallacy guess while practicing on the currently focused 3D student.
    pub fn submit_guess(&mut self, guessed_id: &'static str) -> Option<bool> {
        let slot = self.practice.as_ref()?.slot;
        let g = self.current_grade_spec();
        let target = &g.fallacies[slot];

        let p = self.practice.as_mut()?;
        if p.solved_just_now {
            return Some(true);
        }

        p.attempts += 1;

        if guessed_id == target.id {
            let stars = compute_stars(p.attempts, p.hint_shown);
            p.wrong_guess_id = None;
            p.solved_just_now = true;
            p.celebration_timer = 2.6;
            self.confetti_seed = self.confetti_seed.wrapping_add(23);

            self.current_streak += 1;
            if self.current_streak > self.progress.best_streak {
                self.progress.best_streak = self.current_streak;
            }

            let attempts = p.attempts;
            let used_hint = p.hint_shown;
            let entry = self
                .progress
                .solved_fallacies
                .entry(target.id.to_string())
                .or_insert(SolvedRecord {
                    stars,
                    attempts,
                    used_hint,
                });
            if stars > entry.stars {
                entry.stars = stars;
                entry.attempts = attempts;
                entry.used_hint = used_hint;
            }
            self.progress.taught_fallacies.insert(target.id.to_string());

            // Check if mastering this grade unlocks the next grade!
            if self.is_grade_mastered(self.active_grade) && self.active_grade + 1 < 12 {
                if self.progress.highest_unlocked_grade < self.active_grade + 1 {
                    self.progress.highest_unlocked_grade = self.active_grade + 1;
                }
            }

            self.save_progress();
            Some(true)
        } else {
            p.wrong_guess_id = Some(guessed_id);
            self.current_streak = 0;
            Some(false)
        }
    }

    pub fn wrong_guess_feedback(&self, guessed_id: &str) -> String {
        if let Some(f) = self
            .current_grade_spec()
            .fallacies
            .iter()
            .find(|f| f.id == guessed_id)
        {
            format!(
                "Not quite! {} ({}) is when: \"{}\" Read the student's argument again and try another!",
                f.name, f.nickname, f.teacher_explanation
            )
        } else {
            "Not quite—check the detective clues and try another fallacy!".to_string()
        }
    }

    pub fn next_unsolved_slot(&self) -> Option<usize> {
        let g = self.current_grade_spec();
        (0..g.fallacies.len()).find(|&slot| {
            !self
                .progress
                .solved_fallacies
                .contains_key(g.fallacies[slot].id)
        })
    }

    pub fn rank(&self) -> DetectiveRank {
        let mastered = self.mastered_grade_count();
        if mastered >= 12 {
            DetectiveRank {
                title: "Academy Grandmaster",
                motto: "You mastered all 104 logical fallacies across all 12 Grades!",
                color_rgb: [234, 179, 8],
            }
        } else if mastered >= 9 {
            DetectiveRank {
                title: "Formal Logic Scholar",
                motto: "Deductive rules and debate tricks can't fool you!",
                color_rgb: [14, 165, 233],
            }
        } else if mastered >= 6 {
            DetectiveRank {
                title: "Master Investigator",
                motto: "Data traps, wordplay, and hidden biases stand no chance!",
                color_rgb: [168, 85, 247],
            }
        } else if mastered >= 3 {
            DetectiveRank {
                title: "Sharp-Eyed Detective",
                motto: "You spot tricky appeals and cause-and-effect mix-ups fast!",
                color_rgb: [59, 130, 246],
            }
        } else if mastered >= 1 {
            DetectiveRank {
                title: "Junior Sleuth",
                motto: "Off to an awesome start in Logic Academy!",
                color_rgb: [20, 184, 166],
            }
        } else {
            DetectiveRank {
                title: "Curious Freshman",
                motto: "Listen to your 3D teacher and spot your first fallacies!",
                color_rgb: [34, 197, 94],
            }
        }
    }

    #[allow(dead_code)]
    pub fn find_fallacy(&self, id: &str) -> Option<(usize, &'static FallacyEntry)> {
        for (gi, g) in all_grades().iter().enumerate() {
            for f in g.fallacies {
                if f.id == id {
                    return Some((gi, f));
                }
            }
        }
        None
    }

    pub fn reset_current_grade(&mut self) {
        let g = self.current_grade_spec();
        for f in g.fallacies {
            self.progress.solved_fallacies.remove(f.id);
        }
        self.progress.completed_lessons.remove(&self.active_grade);
        self.current_streak = 0;
        self.start_teacher_lesson(0);
    }
}

pub fn compute_stars(attempts: u32, used_hint: bool) -> u8 {
    if attempts == 1 && !used_hint {
        3
    } else if attempts <= 2 {
        2
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn curriculum_has_12_grades_and_104_unique_fallacies() {
        let grades = all_grades();
        assert_eq!(grades.len(), 12);

        let mut seen_ids = HashSet::new();
        let mut seen_names = HashSet::new();

        for (idx, g) in grades.iter().enumerate() {
            assert_eq!(g.grade_num, idx + 1);
            assert!(g.fallacies.len() >= 8);
            for f in g.fallacies {
                assert!(seen_ids.insert(f.id), "Duplicate fallacy id: {}", f.id);
                assert!(seen_names.insert(f.name), "Duplicate fallacy name: {}", f.name);
                assert!(!f.teacher_explanation.is_empty());
                assert!(!f.student_argument.is_empty());
                assert!(!f.fair_rewrite.is_empty());
            }
        }

        assert_eq!(total_fallacy_count(), 104);
    }

    #[test]
    fn teacher_lesson_and_grade_promotion_unlocks_next_grade() {
        let mut game = GameState::new(false);
        assert!(game.is_grade_unlocked(0));
        assert!(!game.is_grade_unlocked(1));

        // Entering Grade 1 starts with Teacher Lesson
        game.enter_grade(0);
        assert_eq!(game.mode, ClassroomMode::TeacherLesson { lesson_idx: 0 });

        // Step through every fallacy in Grade 1's Teacher Lesson
        let count = grade_spec(0).fallacies.len();
        for _ in 0..count {
            game.advance_teacher_lesson();
        }
        assert_eq!(game.mode, ClassroomMode::Explore3D);
        assert!(game.progress.completed_lessons.contains(&0));

        // Practice on every student in Grade 1
        for slot in 0..count {
            game.open_student(slot);
            let answer_id = grade_spec(0).fallacies[slot].id;
            assert_eq!(game.submit_guess(answer_id), Some(true));
        }

        assert!(game.is_grade_mastered(0));
        assert!(game.is_grade_unlocked(1), "Mastering Grade 1 must unlock Grade 2!");
        assert_eq!(game.grade_stars(0), (count as u32) * 3);
    }

    #[test]
    fn wrong_guess_resets_streak_and_gives_2_stars_on_second_try() {
        let mut game = GameState::new(false);
        game.enter_grade(0);
        game.finish_teacher_lesson();
        game.open_student(0);

        let wrong_id = grade_spec(0).fallacies[1].id;
        let right_id = grade_spec(0).fallacies[0].id;

        assert_eq!(game.submit_guess(wrong_id), Some(false));
        assert_eq!(game.current_streak, 0);
        assert_eq!(game.submit_guess(right_id), Some(true));
        assert_eq!(game.solved_record(right_id).unwrap().stars, 2);
    }
}
