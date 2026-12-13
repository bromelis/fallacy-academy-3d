# Fallacy Academy 3D (`fallacy-classroom`)

A cute interactive **3D children's educational game** written in **Rust** (`eframe`/`egui` + custom lit 3D classroom renderer) and packaged as a **Flatpak** (`io.github.fallacyclassroom.FallacyClassroom`).

Students progress from **Grade 1 through Grade 12** across **12 themed 3D classrooms**, learning **all 104 logical fallacies from Wikipedia's [List of fallacies](https://en.wikipedia.org/wiki/List_of_fallacies)** ordered by complexity!

In every grade:
1. **3D Teacher Lesson First:** The 3D camera glides up to your grade's cute 3D Teacher standing beside the chalkboard, who introduces each fallacy with kid-friendly explanations, secret detective clues, and tricky vs. fair examples.
2. **Practice on Cute 3D Classmates:** Orbit and zoom around the 3D classroom, click any 3D student raising their hand at their wooden desk, hear their argument, and spot the fallacy to earn 1–3 gold stars, see a fair rewrite, and watch them celebrate with a glowing 3D lightbulb & confetti!
3. **Grade-to-Grade Promotion:** Mastering a grade unlocks the next grade's 3D classroom, teacher, and more advanced fallacies (with an optional *Unlock All Grades* checkbox in the 12-Grade Campus Map for teachers/parents).

## 12-Grade Curriculum (All 104 Wikipedia Logical Fallacies)

| Grade | 3D Classroom Theme | Teacher | Complexity & Topics | Fallacies |
|---|---|---|---|---|
| **Grade 1** | Sunny Sprouts Room | Ms. Maple | Everyday Playground Tricks (Bandwagon, Ad Hominem, Red Herring, Fear/Pity/Flattery, Wishful Thinking…) | 9 |
| **Grade 2** | Cozy Cubs Library | Mr. Cedar | Exaggerations & Tricky Choices (Slippery Slope, Straw Man, False Dilemma, Hasty Gen, False Authority…) | 9 |
| **Grade 3** | Curious Foxes Studio | Ms. Willow | Old vs. New & Shiny Appeals (Tradition, Novelty, Nature, Wealth/Poverty, Tu Quoque, Whataboutism…) | 9 |
| **Grade 4** | Bright Owls Classroom | Dr. Acorn | Sneaky Traps & Dodges (Guilt by Association, Poisoning the Well, Genetic, Loaded Question, Circular…) | 9 |
| **Grade 5** | Science Explorers Lab | Prof. Fern | Cause, Coincidence & Evidence (Post Hoc, Cum Hoc, Reverse Causality, Cherry Picking, Sunk Cost…) | 9 |
| **Grade 6** | Wordsmith Studio | Ms. Quill | Wordplay & Shifting Rules (Equivocation, Amphiboly, Accent, Contextomy, No True Scotsman, Goalposts…) | 9 |
| **Grade 7** | Detective Guild Room | Mr. Flint | Parts, Wholes & Hidden Biases (Composition, Division, Accident, Tone Policing, Incredulity…) | 9 |
| **Grade 8** | Statistics Observatory | Dr. Prism | Numbers, Luck & Data Traps (Gambler's, Hot-Hand, Texas Sharpshooter, Survivorship, Base Rate, McNamara…) | 9 |
| **Grade 9** | Debate Society Hall | Prof. Sterling | Debate Tactics & Sneaky Moves (Motte-and-Bailey, Gish Gallop, Kettle Logic, Kafka Trap, Bulverism…) | 8 |
| **Grade 10** | Philosophy Seminar | Dr. Athena | Deep Assumptions & Philosophy (Is–Ought, Continuum/Sorites, Reification, Historian's, Fallacy Fallacy…) | 8 |
| **Grade 11** | Formal Logic Lab | Prof. Euclid | Formal Propositional & Quantifier Logic (Affirming Consequent, Denying Antecedent, Modal, Masked-Man…) | 8 |
| **Grade 12** | Grandmaster Academy | Dean Aristotle | Classical Syllogisms & Mastery (Undistributed Middle, Illicit Major/Minor, Exclusive Premises, Ludic…) | 8 |

**Total:** 104 unique logical fallacies, 12 3D teachers, 12 3D classrooms, and 104 cute 3D student scenarios.

## Running Locally (macOS / Linux / Windows)

```bash
cargo test
cargo run
```

## Building & Installing as a Flatpak (Linux)

```bash
./flatpak/build-flatpak.sh          # Build & install to --user
./flatpak/build-flatpak.sh --bundle # Also create fallacy-classroom.flatpak
flatpak run io.github.fallacyclassroom.FallacyClassroom
```

See `flatpak/io.github.fallacyclassroom.FallacyClassroom.yml` for the Flathub-style `cargo-sources.json` manifest as well. The Flatpak grants **no network access** and stores save progress locally in `$XDG_DATA_HOME/fallacy-classroom/progress_v2.json`.
