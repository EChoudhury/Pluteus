//! A small, unobtrusive mountain-climber progress animation.
//!
//! The climber appears in the bottom-right corner of the writer screen and
//! slowly climbs a little mountain as the session goal (time or word count)
//! is approached. When the goal is reached, the climber plants a flag at the
//! peak. Everything is drawn with the current theme's palette so it stays
//! legible in Dark, Light and Sepia mode.
//!
//! The scene is deliberately small and sits fully inside the window's right
//! margin so it never covers the document or the status readouts.

use iced::mouse;
use iced::theme::Palette;
use iced::widget::canvas::{
    self, path, Fill, Frame, LineCap, Path, Program, Stroke,
};
use iced::{Color, Point, Rectangle, Size, Vector};

use crate::types::{blend, Message};

/// Width of the climber canvas in logical pixels.
pub const WIDTH: f32 = 140.0;
/// Height of the climber canvas in logical pixels.
pub const HEIGHT: f32 = 110.0;
/// Extra vertical gap reserved above the climber (so the toast never covers it).
pub const TOAST_OFFSET: f32 = HEIGHT + 32.0;

/// The climber's jacket colour — a warm red-orange that reads on every theme.
const CLIMBER: Color = Color::from_rgb(224.0 / 255.0, 107.0 / 255.0, 71.0 / 255.0);
/// A light skin tone for the head.
const SKIN: Color = Color::from_rgb(242.0 / 255.0, 201.0 / 255.0, 156.0 / 255.0);
/// The snowcap accent, kept light so it works on dark backgrounds too.
const SNOW: Color = Color::from_rgb(234.0 / 255.0, 241.0 / 255.0, 248.0 / 255.0);
/// A muted green for the climber's little backpack.
const BACKPACK: Color = Color::from_rgb(102.0 / 255.0, 133.0 / 255.0, 102.0 / 255.0);

/// How fast the climber's legs swing while walking (radians per second).
const WALK_SPEED: f32 = 7.0;

/// How far up the left slope the climber may go. The flag flies at the very
/// peak, so the climber parks a little way down the slope — clearly visible
/// just to the left of the flag.
const PARK_T: f32 = 0.90;

/// The state the climber needs to draw itself. Implements `Copy` because the
/// program owns no mutable state — every frame is fully described by these
/// values, which live in [`crate::types::WriterState`].
#[derive(Debug, Clone, Copy)]
pub struct Climber {
    /// How far up the mountain the climber is: `0.0` at the base, `1.0` at
    /// the peak. Smoothed over time so the motion reads as a steady climb.
    pub progress: f32,
    /// Accumulated animation time in seconds, used to drive the walking and
    /// celebration motion.
    pub time: f32,
    /// Whether the climber is currently advancing up the slope (walking)
    /// rather than standing still.
    pub moving: bool,
    /// Whether the session goal has been reached (flag planted).
    pub complete: bool,
    /// The palette of the active theme.
    pub palette: Palette,
}

impl Climber {
    /// Builds the widget for the writer screen.
    pub fn into_element<'a>(self) -> iced::Element<'a, Message> {
        canvas::Canvas::new(self)
            .width(WIDTH)
            .height(HEIGHT)
            .into()
    }
}

impl Program<Message> for Climber {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        draw_scene(&mut frame, bounds.size(), *self);
        vec![frame.into_geometry()]
    }
}

/// Renders the whole scene: mountain, trail, climber and (optionally) flag.
fn draw_scene(frame: &mut Frame, size: Size, c: Climber) {
    let w = size.width;
    let h = size.height;
    let bg = c.palette.background;
    let text = c.palette.text;

    // --- Theme-aware colour decisions -------------------------------------
    // The dark theme wants a receding, slate-blue rock; the light and sepia
    // themes need stronger, tinted colours so the scene does not look drab
    // against a white or cream page.
    let dark = bg.r + bg.g + bg.b < 1.5;
    let warm = c.palette.primary.r > c.palette.primary.b; // e.g. sepia's brown

    let (rock_top, rock_base) = if dark {
        // Dark: a receding slate-blue rock.
        (
            blend(blend(bg, c.palette.primary, 0.25), text, 0.10),
            blend(bg, c.palette.primary, 0.06),
        )
    } else if warm {
        // Sepia: warm earthy stone.
        (Color::from_rgb8(0xA8, 0x90, 0x6B), Color::from_rgb8(0xD8, 0xC9, 0xA8))
    } else {
        // Light: cool slate, dark enough that the white snow pops.
        (Color::from_rgb8(0x8B, 0x9B, 0xB0), Color::from_rgb8(0xD3, 0xDA, 0xE3))
    };
    let snow = if dark {
        SNOW
    } else if warm {
        Color::from_rgb(0.99, 0.97, 0.92) // warm white for sepia
    } else {
        Color::WHITE
    };

    // --- Mountain: a clean triangle ----------------------------------------
    let ground_y = h * 0.92;
    let left_base = Point::new(w * 0.06, ground_y);
    let peak = Point::new(w * 0.54, h * 0.20);
    let right_base = Point::new(w * 0.94, ground_y);

    // Paint the whole canvas with the theme background first, so the region
    // behind the mountain is always the page's own background colour — never
    // a stray black box — and the corner blends seamlessly into the page.
    frame.fill_rectangle(Point::new(0.0, 0.0), size, Fill::from(bg));

    // The body is a vertical gradient: lighter at the top (lit from above)
    // and settling back into the page colour at the base, so the triangle
    // reads clearly as a mountain on every theme.
    let shade = canvas::Gradient::Linear(
        canvas::gradient::Linear::new(
            Point::new(w * 0.5, h * 0.06),
            Point::new(w * 0.5, ground_y),
        )
        .add_stop(0.0, rock_top)
        .add_stop(1.0, rock_base),
    );

    let mut mountain = path::Builder::new();
    mountain.move_to(left_base);
    mountain.line_to(peak);
    mountain.line_to(right_base);
    mountain.close();
    let mountain = mountain.build();
    // No stroke: the gradient body alone defines the mountain, so no light
    // border line fights with the snowcap colour at the peak.
    frame.fill(&mountain, Fill::from(shade));

    // --- Ground line -------------------------------------------------------
    let mut ground = path::Builder::new();
    ground.move_to(Point::new(w * 0.01, ground_y));
    ground.line_to(Point::new(w * 0.99, ground_y));
    let ground = ground.build();
    frame.stroke(
        &ground,
        Stroke::default()
            .with_color(blend(bg, text, if dark { 0.16 } else { 0.30 }))
            .with_width(if dark { 1.0 } else { 1.2 }),
    );

    // --- Snowcap: a smaller triangle sharing the peak, 30% down both edges --
    let cap_depth = 0.30;
    let left_cap = lerp(peak, left_base, cap_depth);
    let right_cap = lerp(peak, right_base, cap_depth);

    let mut cap = path::Builder::new();
    cap.move_to(left_cap);
    cap.line_to(peak);
    cap.line_to(right_cap);
    cap.close();
    let cap = cap.build();
    // Filled snowcap only — an outline around the snow is what made the
    // border colour clash with the snow itself.
    frame.fill(&cap, Fill::from(snow));

    // --- Climbed trail (the part of the slope already conquered) -----------
    let t = c.progress.clamp(0.0, PARK_T);
    if c.progress > 0.03 {
        let pos = lerp(left_base, peak, t);
        let mut trail = path::Builder::new();
        trail.move_to(left_base);
        trail.line_to(pos);
        let trail = trail.build();
        frame.stroke(
            &trail,
            Stroke::default()
                .with_color(blend(
                    bg,
                    c.palette.primary,
                    if dark { 0.45 } else { 0.65 },
                ))
                .with_width(if dark { 1.6 } else { 1.8 })
                .with_line_cap(LineCap::Round),
        );
    }

    // --- Goal marker at the peak (replaced by the flag on completion) ------
    if !c.complete {
        let marker = circle_path(Point::new(peak.x, peak.y - 3.0), 2.6);
        frame.fill(
            &marker,
            Fill::from(blend(
                bg,
                c.palette.primary,
                if dark { 0.55 } else { 0.75 },
            )),
        );
    }

    // --- The climber itself ------------------------------------------------
    let pos = lerp(left_base, peak, t);

    // Lean into the slope gradually: upright at the base, tilted mid-climb,
    // and straight again once parked below the peak (and when finished).
    let slope = (peak.y - left_base.y).atan2(peak.x - left_base.x);
    let top_ease = ((0.86 - t) / 0.14).clamp(0.0, 1.0);
    let lean = if c.complete { 0.0 } else { -slope * 0.45 * t * top_ease };

    draw_climber(frame, pos, lean, c.time, c.moving, c.complete, dark);

    // --- Flag, planted once the goal is reached ---------------------------
    if c.complete {
        draw_flag(frame, peak, c.time, text, dark);
    }
}

/// A filled circle path helper.
fn circle_path(center: Point, radius: f32) -> Path {
    let mut builder = path::Builder::new();
    builder.circle(center, radius);
    builder.build()
}

/// Linear interpolation between two points.
fn lerp(from: Point, to: Point, amount: f32) -> Point {
    Point::new(
        from.x + (to.x - from.x) * amount,
        from.y + (to.y - from.y) * amount,
    )
}

/// Draws the little walker at `pos`, rotated by `lean` radians.
///
/// The figure is drawn in a local frame where the feet sit at the origin and
/// the head points along the negative `y` axis, so a small rotation leans the
/// climber back into the slope. Local coordinates use `y` *up*.
fn draw_climber(
    frame: &mut Frame,
    pos: Point,
    lean: f32,
    time: f32,
    moving: bool,
    complete: bool,
    dark: bool,
) {
    // Slightly thicker limbs on light themes keep the tiny figure crisp
    // against a pale background.
    let (arm_w, leg_w, torso_w, head_w, pack_w) = if dark {
        (1.3, 1.7, 2.0, 1.0, 0.8)
    } else {
        (1.5, 1.9, 2.2, 1.1, 1.0)
    };

    frame.with_save(|f| {
        f.translate(Vector::new(pos.x, pos.y));
        f.rotate(lean);

        // Bobbing: none while standing still, walking bounce mid-climb, happy
        // bouncing at the peak.
        let bob = if complete {
            time.sin().abs()
        } else if moving {
            (time * WALK_SPEED).sin().abs() * 0.7
        } else {
            0.0
        };
        f.translate(Vector::new(0.0, -bob));

        // Backpack (behind the torso, on the climber's back / local -x side).
        let mut pack = path::Builder::new();
        pack.rounded_rectangle(
            Point::new(-3.6, -10.6),
            Size::new(3.4, 5.6),
            iced::border::Radius::from(1.6),
        );
        let pack = pack.build();
        f.fill(&pack, Fill::from(BACKPACK));
        f.stroke(
            &pack,
            Stroke::default()
                .with_color(blend(BACKPACK, Color::BLACK, 0.25))
                .with_width(pack_w),
        );

        // Head.
        let head = circle_path(Point::new(0.0, -12.4), 2.7);
        f.fill(&head, Fill::from(SKIN));
        f.stroke(
            &head,
            Stroke::default().with_color(CLIMBER).with_width(head_w),
        );

        // Torso.
        f.stroke(
            &segment(Point::new(0.0, -9.6), Point::new(0.0, -4.0)),
            Stroke::default().with_color(CLIMBER).with_width(torso_w),
        );

        // Arms: swing opposite to the legs while walking, relaxed at the
        // sides when standing, raised in celebration at the peak.
        let swing = if complete || !moving {
            0.0
        } else {
            (time * WALK_SPEED).sin()
        };

        if complete {
            f.stroke(
                &segment(Point::new(0.0, -9.0), Point::new(-3.9, -15.0)),
                Stroke::default().with_color(CLIMBER).with_width(arm_w),
            );
            f.stroke(
                &segment(Point::new(0.0, -9.0), Point::new(3.9, -15.0)),
                Stroke::default().with_color(CLIMBER).with_width(arm_w),
            );
        } else if moving {
            f.stroke(
                &segment(Point::new(0.0, -9.0), Point::new(-2.2 - swing * 1.1, -5.9)),
                Stroke::default().with_color(CLIMBER).with_width(arm_w),
            );
            f.stroke(
                &segment(Point::new(0.0, -9.0), Point::new(2.2 + swing * 1.1, -5.9)),
                Stroke::default().with_color(CLIMBER).with_width(arm_w),
            );
        } else {
            f.stroke(
                &segment(Point::new(0.0, -9.0), Point::new(-2.3, -6.6)),
                Stroke::default().with_color(CLIMBER).with_width(arm_w),
            );
            f.stroke(
                &segment(Point::new(0.0, -9.0), Point::new(2.3, -6.6)),
                Stroke::default().with_color(CLIMBER).with_width(arm_w),
            );
        }

        // Legs: striding while walking, planted stance when standing.
        let (lx, ly) = if complete {
            (-1.3, -0.4)
        } else if moving {
            (-2.2 - swing * 1.5, -0.5 - swing.abs() * 0.8)
        } else {
            (-1.1, -0.4)
        };
        let (rx, ry) = if complete {
            (1.3, -0.4)
        } else if moving {
            (2.2 + swing * 1.5, -0.5 - swing.abs() * 0.8)
        } else {
            (1.1, -0.4)
        };
        f.stroke(
            &segment(Point::new(0.0, -4.0), Point::new(lx, ly)),
            Stroke::default().with_color(CLIMBER).with_width(leg_w),
        );
        f.stroke(
            &segment(Point::new(0.0, -4.0), Point::new(rx, ry)),
            Stroke::default().with_color(CLIMBER).with_width(leg_w),
        );
    });
}

/// Draws the flag at the mountain peak.
fn draw_flag(frame: &mut Frame, peak: Point, time: f32, pole_color: Color, dark: bool) {
    let base = Point::new(peak.x + 1.0, peak.y + 0.5);
    let top = Point::new(peak.x + 1.0, peak.y - 13.0);

    // Pole.
    frame.stroke(
        &segment(base, top),
        Stroke::default()
            .with_color(pole_color)
            .with_width(if dark { 1.5 } else { 1.7 }),
    );

    // A tiny pennant that flutters in the wind.
    let flutter = (time * 4.0).sin() * 0.7;
    let mut pennant = path::Builder::new();
    pennant.move_to(top);
    pennant.line_to(Point::new(top.x + 9.0 + flutter, top.y + 2.4));
    pennant.line_to(Point::new(top.x, top.y + 4.8));
    pennant.close();
    let pennant = pennant.build();
    frame.fill(&pennant, Fill::from(CLIMBER));
}

/// A simple line segment path.
fn segment(from: Point, to: Point) -> Path {
    let mut builder = path::Builder::new();
    builder.move_to(from);
    builder.line_to(to);
    builder.build()
}