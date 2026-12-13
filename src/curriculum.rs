use crate::math3d::Vec3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FallacyCategory {
    InformalRelevance,
    InformalAppeals,
    InformalPresumption,
    InformalGeneralization,
    InformalCausal,
    InformalAmbiguity,
    InformalStatistical,
    InformalRhetorical,
    FormalPropositional,
    FormalQuantification,
    FormalSyllogistic,
}

impl FallacyCategory {
    pub fn label(self) -> &'static str {
        match self {
            FallacyCategory::InformalRelevance => "Informal • Relevance",
            FallacyCategory::InformalAppeals => "Informal • Appeals",
            FallacyCategory::InformalPresumption => "Informal • Presumption",
            FallacyCategory::InformalGeneralization => "Informal • Generalization",
            FallacyCategory::InformalCausal => "Informal • Questionable Cause",
            FallacyCategory::InformalAmbiguity => "Informal • Wordplay & Ambiguity",
            FallacyCategory::InformalStatistical => "Informal • Probability & Data",
            FallacyCategory::InformalRhetorical => "Informal • Debate & Philosophy",
            FallacyCategory::FormalPropositional => "Formal • Propositional Logic",
            FallacyCategory::FormalQuantification => "Formal • Quantification",
            FallacyCategory::FormalSyllogistic => "Formal • Syllogistic Logic",
        }
    }

    pub fn color_rgb(self) -> [u8; 3] {
        match self {
            FallacyCategory::InformalRelevance => [239, 68, 68],
            FallacyCategory::InformalAppeals => [245, 158, 11],
            FallacyCategory::InformalPresumption => [168, 85, 247],
            FallacyCategory::InformalGeneralization => [34, 197, 94],
            FallacyCategory::InformalCausal => [20, 184, 166],
            FallacyCategory::InformalAmbiguity => [59, 130, 246],
            FallacyCategory::InformalStatistical => [99, 102, 241],
            FallacyCategory::InformalRhetorical => [236, 72, 153],
            FallacyCategory::FormalPropositional => [14, 165, 233],
            FallacyCategory::FormalQuantification => [139, 92, 246],
            FallacyCategory::FormalSyllogistic => [217, 119, 6],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HairStyle {
    Pigtails,
    Spiky,
    CurlyPuff,
    SidePart,
    LongBraid,
    BuzzCut,
    BobWithBow,
    WavyMessy,
    TopBun,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accessory {
    None,
    Glasses,
    Cap,
    Headband,
    BowTie,
    Beret,
}

#[derive(Debug, Clone, Copy)]
pub struct KidAppearance {
    pub skin_rgb: [u8; 3],
    pub hair_rgb: [u8; 3],
    pub shirt_rgb: [u8; 3],
    pub hair_style: HairStyle,
    pub accessory: Accessory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeacherHat {
    Mortarboard,
    WizardBeret,
    RoundGlassesOnly,
    SunHat,
    ProfessorBow,
}

#[derive(Debug, Clone, Copy)]
pub struct TeacherProfile {
    pub name: &'static str,
    pub title: &'static str,
    pub greeting: &'static str,
    pub skin_rgb: [u8; 3],
    pub hair_rgb: [u8; 3],
    pub outfit_rgb: [u8; 3],
    pub accent_rgb: [u8; 3],
    pub hat: TeacherHat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomPropStyle {
    SunnyGarden,
    StoryLibrary,
    ScienceLab,
    ArtStudio,
    Observatory,
    DebateHall,
    ClassicalColumns,
}

#[derive(Debug, Clone, Copy)]
pub struct ClassroomTheme {
    pub wall_rgb: [u8; 3],
    pub wainscot_rgb: [u8; 3],
    pub floor_rgb: [u8; 3],
    pub rug_rgb: [u8; 3],
    pub board_rgb: [u8; 3],
    pub desk_rgb: [u8; 3],
    pub accent_rgb: [u8; 3],
    pub prop_style: RoomPropStyle,
}

/// One complete logical fallacy lesson + the 3D student who demonstrates it in class!
#[derive(Debug, Clone, Copy)]
pub struct FallacyEntry {
    /// Unique stable slug ID (used for save persistence across updates).
    pub id: &'static str,
    pub name: &'static str,
    pub nickname: &'static str,
    pub category: FallacyCategory,
    /// Teacher's kid-friendly explanation during the pre-practice lesson.
    pub teacher_explanation: &'static str,
    /// Quick detective clue to help children spot it.
    pub detective_clue: &'static str,
    /// Teacher's mini example of the fallacy.
    pub teacher_bad_example: &'static str,
    /// Teacher's mini example of fair logic instead.
    pub teacher_good_example: &'static str,
    /// Name of the cute 3D student sitting at a desk in this classroom.
    pub student_name: &'static str,
    /// Topic of the student's classroom argument.
    pub topic: &'static str,
    /// The student's spoken argument committing this exact fallacy.
    pub student_argument: &'static str,
    /// Gentle teacher hint when practicing on this student.
    pub hint: &'static str,
    /// Explanation shown right after the player spots the fallacy.
    pub spot_explanation: &'static str,
    /// How the student can rewrite their argument fairly.
    pub fair_rewrite: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct GradeSpec {
    /// 1..=12
    pub grade_num: usize,
    pub room_name: &'static str,
    pub difficulty_label: &'static str,
    pub summary: &'static str,
    pub teacher: TeacherProfile,
    pub theme: ClassroomTheme,
    pub fallacies: &'static [FallacyEntry],
}

/// Computes cute 3D desk positions for 8 or 9 kids cleanly arranged in a 3D classroom.
pub fn desk_position_3d(slot: usize, count: usize) -> Vec3 {
    if count <= 8 {
        // 2 rows x 4 columns
        let row = slot / 4;
        let col = slot % 4;
        let x = (col as f32 - 1.5) * 2.15;
        let z = -0.7 + (row as f32) * 2.55;
        Vec3::new(x, 0.0, z)
    } else {
        // 9 kids: 3 rows x 3 columns (cozy amphitheater spacing!)
        let row = slot / 3;
        let col = slot % 3;
        let x = (col as f32 - 1.0) * 2.65;
        let z = -1.15 + (row as f32) * 2.05;
        Vec3::new(x, 0.0, z)
    }
}

/// Deterministic, diverse, adorable 3D kid appearance generator per grade & seat slot!
pub fn student_appearance(grade_num: usize, slot: usize) -> KidAppearance {
    const SKINS: [[u8; 3]; 6] = [
        [248, 214, 186],
        [232, 185, 145],
        [214, 158, 114],
        [184, 126, 86],
        [148, 96, 66],
        [124, 78, 52],
    ];
    const HAIRS: [[u8; 3]; 7] = [
        [38, 28, 24],
        [94, 62, 38],
        [196, 98, 38],
        [220, 174, 72],
        [24, 22, 28],
        [136, 78, 42],
        [62, 44, 34],
    ];
    const SHIRTS: [[u8; 3]; 9] = [
        [59, 130, 246],
        [239, 68, 68],
        [245, 158, 11],
        [168, 85, 247],
        [20, 184, 166],
        [249, 115, 22],
        [34, 197, 94],
        [236, 72, 153],
        [99, 102, 241],
    ];
    const STYLES: [HairStyle; 9] = [
        HairStyle::Pigtails,
        HairStyle::Spiky,
        HairStyle::CurlyPuff,
        HairStyle::SidePart,
        HairStyle::LongBraid,
        HairStyle::BuzzCut,
        HairStyle::BobWithBow,
        HairStyle::WavyMessy,
        HairStyle::TopBun,
    ];
    const ACCESSORIES: [Accessory; 6] = [
        Accessory::Headband,
        Accessory::None,
        Accessory::Glasses,
        Accessory::BowTie,
        Accessory::Cap,
        Accessory::Beret,
    ];

    let seed = grade_num * 13 + slot * 7;
    KidAppearance {
        skin_rgb: SKINS[(seed + slot) % SKINS.len()],
        hair_rgb: HAIRS[(seed * 3 + grade_num) % HAIRS.len()],
        shirt_rgb: SHIRTS[(slot + grade_num * 2) % SHIRTS.len()],
        hair_style: STYLES[(slot + grade_num) % STYLES.len()],
        accessory: ACCESSORIES[(seed + slot * 2) % ACCESSORIES.len()],
    }
}
