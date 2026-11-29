//! Pluteus Maximus — the companion drawn from the labelled vector artwork
//! (`demo/PluteusMaximusInk.svg`), ported from the web demo into an iced canvas.
//!
//! Behaviour (identical to the demo):
//!   - writes   — while the user types the arm + quill scribble at the nib and
//!                ink strokes build up on the table;
//!   - rests/sleeps — when idle the arm stays still and his eyes slowly
//!                close; the first keystroke wakes him back up;
//!   - cheers   — once the goal is met the quill lays flat (parallel to the
//!                table), the arm rotates 45° counter-clockwise and a thumb is
//!                attached to the end of the arm; if the user keeps typing the
//!                quill picks back up and writing resumes.
//!
//! The background stays fully transparent and all anchors are derived from the
//! SVG parts themselves (first/last points of `left_arm`, first point of
//! `quill`, bottom-centre of `Head`, long axis of `table_writing_surface`).

use iced::mouse;
use iced::widget::canvas::{
    self, path::Builder, Fill, Frame, LineCap, Path, Program, Stroke,
};
use iced::{Color, Point, Rectangle, Size, Vector};

use crate::pluteus_parts::{self, Part};
use crate::types::Message;

/// Logical width of the companion canvas.
pub const WIDTH: f32 = 150.0;
/// Logical height of the companion canvas.
pub const HEIGHT: f32 = 232.0;
/// Extra vertical gap reserved above the canvas (so the toast never covers it).
pub const TOAST_OFFSET: f32 = HEIGHT + 32.0;

/* ------------------------------------------------------------------ */
/* Geometry derived from the SVG parts (artwork coordinates 415x623). */
/* ------------------------------------------------------------------ */

/// First point of `left_arm` — the arm+quill pivot (the shoulder).
const LEFT_SHOULDER: Point = Point::new(112.37409, 273.81292);
/// Last point of `left_arm` — the hand that holds the quill.
const HAND: Point = Point::new(126.61869, 435.77932);
/// First point of `quill` — the nib where the ink lands.
const QUIL_NIB: Point = Point::new(131.16831, 447.95215);
/// Bottom-centre of `Head` — the head-tilt pivot (the neck).
const NECK: Point = Point::new(232.03952, 241.36587);
/// Centres of `lefteye` / `righteye` — used to close them vertically when asleep.
const EYE_L: Point = Point::new(181.75, 115.80);
const EYE_R: Point = Point::new(257.78, 118.32);

/// Long axis of the `quill` (radians, canvas orientation).
const QUILL_AXIS: f32 = 1.2648;
/// Long axis of `table_writing_surface` (average of its two long edges).
const TABLE_AXIS: f32 = 0.2995;
/// Cheer arm rotation: 35° counter-clockwise.
const CHEER_ARM: f32 = -std::f32::consts::PI * 35.0 / 180.0;
/// Extra quill rotation so it lies flat & parallel to the table when cheering.
const QUIL_LAY: f32 = TABLE_AXIS - QUILL_AXIS - CHEER_ARM + std::f32::consts::PI;

/// Ink colour used for the fresh strokes and the thumbs-up.
fn ink() -> Color {
    Color::from_rgb8(0x1a, 0x1a, 0x1a)
}

/* ------------------------------------------------------------------ */
/* Part grouping (matched by the SVG part names).                      */
/* ------------------------------------------------------------------ */

const PARTS: [Part; 26] = [
    Part::LeftLeg, Part::RightLeg, Part::Head, Part::Lefteye, Part::Righteye,
    Part::Mouth, Part::ForeheadWrinkle, Part::UpperForeheadWrinkle,
    Part::LaurelCrownCenterRight, Part::LaurelCrownBottomRight, Part::LaurelCrownTopRight,
    Part::LaurelCrownCenterLeft, Part::LaurelCrownBottomLeft, Part::LaurelCrownTopLeft,
    Part::Body, Part::Chesthair4, Part::Chesthair3, Part::Chesthair2, Part::Chesthair1,
    Part::Toga, Part::TableWritingSurface, Part::TableSide, Part::TableFront,
    Part::RightArm, Part::LeftArm, Part::Quill,
];

const PART_ARM: &[Part] = &[Part::LeftArm, Part::Quill];
const PART_HEAD: &[Part] = &[
    Part::Head, Part::Lefteye, Part::Righteye, Part::Mouth, Part::ForeheadWrinkle,
    Part::UpperForeheadWrinkle, Part::LaurelCrownCenterRight, Part::LaurelCrownBottomRight,
    Part::LaurelCrownTopRight, Part::LaurelCrownCenterLeft, Part::LaurelCrownBottomLeft,
    Part::LaurelCrownTopLeft,
];
const PART_EYES: &[Part] = &[Part::Lefteye, Part::Righteye];

/* ------------------------------------------------------------------ */
/* Pose state machine (matches the web demo).                          */
/* ------------------------------------------------------------------ */

/// Per-pose animation targets in artwork units. `eye_close` is 0 = eyes open,
/// 1 = eyes closed (asleep).
#[derive(Debug, Clone, Copy)]
pub struct Pose {
    pub is_write: bool,
    pub arm: f32,
    pub lay: f32,
    pub tilt: f32,
    pub eye_close: f32,
}

/// Computes the target pose from the anim clock, the last-edit time and the
/// session state. `idle = time - last_edit`.
pub fn pose_for(time: f32, last_edit: f32, complete: bool) -> Pose {
    let idle = time - last_edit;
    // The goal is met: cheers, unless the user typed again — keeps writing,
    // returning to the thumbs-up only after a pause.
    let mut is_cheer = false;
    let mut is_write = false;
    if complete {
        is_write = idle < 1.8;
        is_cheer = !is_write;
    } else if idle < 0.9 {
        is_write = true;
    }

    if is_write {
        Pose {
            is_write: true,
            arm: (time * 12.0).sin() * 0.05, // gentle scribble at the nib
            lay: 0.0,
            tilt: 0.0,
            eye_close: 0.0,
        }
    } else if is_cheer {
        Pose {
            is_write: false,
            arm: CHEER_ARM,      // 35° counter-clockwise
            lay: QUIL_LAY,       // quill flat, parallel to the table
            tilt: 0.035,
            eye_close: 0.0,
        }
    } else {
        // Idle: the arm stays still and the eyes slowly close (he falls asleep)
        // once a brief rest has passed; typing wakes him back up.
        let close = ((idle - 2.5) / 3.5).clamp(0.0, 1.0);
        Pose { is_write: false, arm: 0.0, lay: 0.0, tilt: 0.0, eye_close: close }
    }
}

/// Advances the eased animation state stored on the writer screen.
pub fn advance(state: &mut crate::types::WriterState, dt: f32) {
    state.pluteus_time += dt;
    let pose = pose_for(state.pluteus_time, state.pluteus_last_edit, state.session_complete);
    // Time-based smoothing so the motion looks the same whatever the tick rate.
    let ease = 1.0 - 0.5f32.powf(dt / 0.12);
    state.pluteus_arm_rot += (pose.arm - state.pluteus_arm_rot) * ease;
    state.pluteus_quill_lay += (pose.lay - state.pluteus_quill_lay) * ease;
    state.pluteus_head_tilt += (pose.tilt - state.pluteus_head_tilt) * ease;
    state.pluteus_eye_close += (pose.eye_close - state.pluteus_eye_close) * ease;
    if pose.is_write {
        state.pluteus_ink = (state.pluteus_ink + dt * 0.30).min(1.0);
    }
}

/* ------------------------------------------------------------------ */
/* The canvas widget.                                                  */
/* ------------------------------------------------------------------ */

/// Everything the companion needs to draw a frame. Fields live in
/// [`crate::types::WriterState`] and are eased by [`advance`].
#[derive(Debug, Clone, Copy)]
pub struct Pluteus {
    pub ink: f32,
    pub arm_rot: f32,
    pub quill_lay: f32,
    pub head_tilt: f32,
    pub eye_close: f32,
    pub complete: bool,
}

impl Pluteus {
    /// Builds the widget for the writer screen.
    pub fn into_element<'a>(self) -> iced::Element<'a, Message> {
        canvas::Canvas::new(self)
            .width(WIDTH)
            .height(HEIGHT)
            .into()
    }
}

impl Program<Message> for Pluteus {
    type State = ProgramState;

    fn draw(
        &self,
        state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        // Everything except the moving arm + quill is static, so it is built
        // once into a cache and reused every frame. The cache only has to be
        // rebuilt when the head group actually moves (tilt or the eyes closing)
        // — that never happens while the user is typing, so typing stays cheap.
        let head_moved = (self.head_tilt - state.last_tilt.get()).abs() > 0.0001
            || (self.eye_close - state.last_close.get()).abs() > 0.005;
        if head_moved {
            state.cache.clear();
        }

        let size = bounds.size();
        let mut layers = Vec::with_capacity(2);

        // Cached static layer: all parts except left_arm + quill.
        layers.push(state.cache.draw(renderer, size, |frame| {
            draw_static(frame, size, self.head_tilt, self.eye_close);
        }));

        // Small per-frame overlay: the moving arm + quill, plus ink and thumb.
        let mut overlay = Frame::new(renderer, size);
        draw_overlay(&mut overlay, size, *self);
        layers.push(overlay.into_geometry());

        state.last_tilt.set(self.head_tilt);
        state.last_close.set(self.eye_close);

        layers
    }
}

/// Persistent draw state. The [`Cache`] holds the static portion of the scene
/// so redraws only tessellate the small moving parts; the cells track when the
/// cached head layer is stale.
#[derive(Debug, Default)]
pub struct ProgramState {
    cache: canvas::Cache,
    last_tilt: std::cell::Cell<f32>,
    last_close: std::cell::Cell<f32>,
}

/// Sets up the frame transform to draw in artwork coordinates (415x623).
fn art_frame<F>(frame: &mut Frame, size: Size, draw: F)
where
    F: FnOnce(&mut Frame),
{
    let w = size.width;
    let h = size.height;
    let art_w = 415.0;
    let art_h = 623.0;
    let scale = w / art_w;
    let off_y = (h - art_h * scale) / 2.0;
    frame.with_save(|g| {
        g.translate(Vector::new((w - art_w * scale) / 2.0, off_y));
        g.scale(scale);
        draw(g);
    });
}

/// Draws the static artwork (everything except the moving arm + quill) with
/// the head group's current tilt and eye-close baked in.
fn draw_static(frame: &mut Frame, size: Size, head_tilt: f32, eye_close: f32) {
    art_frame(frame, size, |f| {
        for part in PARTS {
            if PART_ARM.contains(&part) {
                continue;
            }
            f.with_save(|inner| {
                if PART_HEAD.contains(&part) {
                    rotate_around(inner, NECK, head_tilt);
                }
                if PART_EYES.contains(&part) {
                    let open = (1.0 - eye_close).max(0.02);
                    let center = if part == Part::Lefteye { EYE_L } else { EYE_R };
                    inner.translate(Vector::new(center.x, center.y));
                    inner.scale_nonuniform(Vector::new(1.0, open));
                    inner.translate(Vector::new(-center.x, -center.y));
                }
                pluteus_parts::draw_part(inner, part);
            });
        }
    });
}

/// Draws the moving arm + quill (per frame) and the ink + thumbs-up overlays.
fn draw_overlay(frame: &mut Frame, size: Size, c: Pluteus) {
    art_frame(frame, size, |f| {
        for part in PARTS {
            if !PART_ARM.contains(&part) {
                continue;
            }
            f.with_save(|inner| {
                rotate_around(inner, LEFT_SHOULDER, c.arm_rot);
                if part == Part::Quill {
                    rotate_around(inner, QUIL_NIB, c.quill_lay); // flat on the table
                }
                pluteus_parts::draw_part(inner, part);
            });
        }

        // Fresh ink accumulating near the nib while writing.
        if c.ink > 0.0 {
            let n = (c.ink * 4.0).floor() as usize;
            for i in 0..n {
                let a = i as f32 * 2.1 + 0.5;
                let p0 = Point::new(
                    QUIL_NIB.x + 10.0 + a.cos() * 6.0,
                    QUIL_NIB.y + 4.0 + a.sin() * 5.0,
                );
                let p1 = Point::new(
                    QUIL_NIB.x + 16.0 + (a + 0.7).cos() * 7.0,
                    QUIL_NIB.y + 8.0 + (a + 0.7).sin() * 6.0,
                );
                f.stroke(
                    &segment(p0, p1),
                    Stroke::default()
                        .with_color(Color::from_rgb8(0x3a, 0x32, 0x26))
                        .with_width(6.0)
                        .with_line_cap(LineCap::Round),
                );
            }
        }

        // Thumbs-up once the goal is met.
        if c.complete {
            draw_thumbs_up(f, c.arm_rot);
        }
    });
}

/// Rotates around `pivot` by `angle` (canvas-clockwise positive).
fn rotate_around(f: &mut Frame, pivot: Point, angle: f32) {
    f.translate(Vector::new(pivot.x, pivot.y));
    f.rotate(angle);
    f.translate(Vector::new(-pivot.x, -pivot.y));
}

/// The thumbs-up: a fist at the arm's hand end (after the arm's rotation),
/// drawn in the arm's own rotated frame so it follows the arm angle.
fn draw_thumbs_up(frame: &mut Frame, arm_rot: f32) {
    let (s, c) = arm_rot.sin_cos();
    let dx = HAND.x - LEFT_SHOULDER.x;
    let dy = HAND.y - LEFT_SHOULDER.y;
    let x = LEFT_SHOULDER.x + dx * c - dy * s;
    let y = LEFT_SHOULDER.y + dx * s + dy * c;

    frame.with_save(|f| {
        f.translate(Vector::new(x, y));
        f.rotate(arm_rot);

        // fist
        let fist = circle_path(Point::new(0.0, 4.0), 9.0);
        f.fill(&fist, Fill::from(ink()));

        // thumb
        f.stroke(
            &segment(Point::new(3.0, 2.0), Point::new(20.0, -18.0)),
            Stroke::default()
                .with_color(ink())
                .with_width(8.0)
                .with_line_cap(LineCap::Round),
        );

        // celebration rays
        f.stroke(
            &rays(Point::new(0.0, -4.0)),
            Stroke::default().with_color(ink()).with_width(3.0),
        );
    });
}

/// A filled circle path helper.
fn circle_path(center: Point, radius: f32) -> Path {
    let mut b = Builder::new();
    b.circle(center, radius);
    b.build()
}

/// A line segment path.
fn segment(from: Point, to: Point) -> Path {
    let mut b = Builder::new();
    b.move_to(from);
    b.line_to(to);
    b.build()
}

/// Three short rays around `center`.
fn rays(center: Point) -> Path {
    let mut b = Builder::new();
    for i in 0..3 {
        let a = -0.65 + i as f32 * 0.65;
        b.move_to(Point::new(
            center.x + a.cos() * 30.0,
            center.y + a.sin() * 30.0,
        ));
        b.line_to(Point::new(
            center.x + a.cos() * 46.0,
            center.y + a.sin() * 46.0,
        ));
    }
    b.build()
}
