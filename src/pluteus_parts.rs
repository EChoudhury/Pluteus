//! Generated from demo/PluteusMaximusInk.svg — the labelled Pluteus Maximus
//! parts, each drawn in artwork coordinates (415x623).
//! Do not edit by hand; regenerate with the generator script.

use iced::widget::canvas::path::Path;
use iced::widget::canvas::{Fill, Stroke};
use iced::{Color, Point};

/// The individual artwork parts, in paint order (Toga drawn in front of Body,
/// behind the table), matching the web demo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {

    LeftLeg,
    RightLeg,
    Head,
    Lefteye,
    Righteye,
    Mouth,
    ForeheadWrinkle,
    UpperForeheadWrinkle,
    LaurelCrownCenterRight,
    LaurelCrownBottomRight,
    LaurelCrownTopRight,
    LaurelCrownCenterLeft,
    LaurelCrownBottomLeft,
    LaurelCrownTopLeft,
    Body,
    Chesthair4,
    Chesthair3,
    Chesthair2,
    Chesthair1,
    Toga,
    TableWritingSurface,
    TableSide,
    TableFront,
    RightArm,
    LeftArm,
    Quill,
}

/// Draws `part` into the frame at artwork coordinates (415x623 space; the
/// caller applies any transform already).
pub fn draw_part(f: &mut iced::widget::canvas::Frame, part: Part) {
    match part {

        Part::LeftLeg => {
    let path = Path::new(|b| {
        b.move_to(Point::new(300.31, 512.2));
b.line_to(Point::new(389.1, 553.99));
b.line_to(Point::new(170.49, 587.56));
b.line_to(Point::new(207.79, 612.55));
    });
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x00, 0x00, 0x00, 1.000)).with_width(7.2));
        }
        Part::RightLeg => {
    let path = Path::new(|b| {
        b.move_to(Point::new(168.62, 509.96));
b.line_to(Point::new(63.42, 548.39));
b.line_to(Point::new(240.99, 587.56));
b.line_to(Point::new(227.56, 607.33));
    });
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x00, 0x00, 0x00, 1.000)).with_width(7.2));
        }
        Part::Head => {
    let path = Path::new(|b| {
        b.move_to(Point::new(308.89, 26.86));
b.line_to(Point::new(242.49, 29.84));
b.line_to(Point::new(205.55, 30.59));
b.line_to(Point::new(176.08, 30.96));
b.line_to(Point::new(157.8, 39.17));
b.line_to(Point::new(134.3, 57.45));
b.line_to(Point::new(130.94, 100.72));
b.line_to(Point::new(127.21, 149.97));
b.line_to(Point::new(131.69, 187.27));
b.line_to(Point::new(137.28, 212.64));
b.line_to(Point::new(144.37, 226.44));
b.line_to(Point::new(152.95, 236.14));
b.line_to(Point::new(167.87, 240.25));
b.line_to(Point::new(202.94, 241.37));
b.line_to(Point::new(254.8, 240.99));
b.line_to(Point::new(296.2, 238.01));
b.line_to(Point::new(318.59, 233.9));
b.line_to(Point::new(327.91, 226.82));
b.line_to(Point::new(333.51, 204.43));
b.line_to(Point::new(336.12, 167.5));
b.line_to(Point::new(336.87, 132.06));
b.line_to(Point::new(336.12, 106.32));
b.line_to(Point::new(331.27, 62.3));
b.bezier_curve_to(Point::new(331.27, 62.3), Point::new(327.17, 47.38), Point::new(323.44, 38.42));
b.bezier_curve_to(Point::new(319.71, 29.47), Point::new(308.89, 26.86), Point::new(308.89, 26.86));
b.close();
    });
    f.fill(&path, Fill::from(Color::from_rgba8(0xb0, 0x7a, 0x38, 1.0)));
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x00, 0x00, 0x00, 1.000)).with_width(7.2));
        }
        Part::Lefteye => {
    let path = Path::new(|b| {
        b.move_to(Point::new(196.26, 115.8));
b.line_to(Point::new(196.08, 120.55));
b.line_to(Point::new(195.55, 125.18));
b.line_to(Point::new(194.68, 129.58));
b.line_to(Point::new(193.49, 133.63));
b.line_to(Point::new(192.01, 137.25));
b.line_to(Point::new(190.28, 140.35));
b.line_to(Point::new(188.34, 142.83));
b.line_to(Point::new(186.23, 144.65));
b.line_to(Point::new(184.02, 145.77));
b.line_to(Point::new(181.75, 146.14));
b.line_to(Point::new(179.48, 145.77));
b.line_to(Point::new(177.27, 144.65));
b.line_to(Point::new(175.16, 142.83));
b.line_to(Point::new(173.22, 140.35));
b.line_to(Point::new(171.49, 137.25));
b.line_to(Point::new(170.01, 133.63));
b.line_to(Point::new(168.82, 129.58));
b.line_to(Point::new(167.95, 125.18));
b.line_to(Point::new(167.42, 120.55));
b.line_to(Point::new(167.24, 115.8));
b.line_to(Point::new(167.42, 111.06));
b.line_to(Point::new(167.95, 106.43));
b.line_to(Point::new(168.82, 102.03));
b.line_to(Point::new(170.01, 97.97));
b.line_to(Point::new(171.49, 94.35));
b.line_to(Point::new(173.22, 91.26));
b.line_to(Point::new(175.16, 88.77));
b.line_to(Point::new(177.27, 86.95));
b.line_to(Point::new(179.48, 85.84));
b.line_to(Point::new(181.75, 85.47));
b.line_to(Point::new(184.02, 85.84));
b.line_to(Point::new(186.23, 86.95));
b.line_to(Point::new(188.34, 88.77));
b.line_to(Point::new(190.28, 91.26));
b.line_to(Point::new(192.01, 94.35));
b.line_to(Point::new(193.49, 97.97));
b.line_to(Point::new(194.68, 102.03));
b.line_to(Point::new(195.55, 106.43));
b.line_to(Point::new(196.08, 111.06));
b.close();
    });
    f.fill(&path, Fill::from(Color::from_rgba8(0x00, 0x00, 0x00, 1.0)));
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x00, 0x00, 0x00, 1.000)).with_width(7.2));
        }
        Part::Righteye => {
    let path = Path::new(|b| {
        b.move_to(Point::new(273.56, 118.32));
b.line_to(Point::new(273.37, 123.47));
b.line_to(Point::new(272.79, 128.49));
b.line_to(Point::new(271.84, 133.27));
b.line_to(Point::new(270.55, 137.67));
b.line_to(Point::new(268.94, 141.6));
b.line_to(Point::new(267.05, 144.95));
b.line_to(Point::new(264.94, 147.65));
b.line_to(Point::new(262.66, 149.63));
b.line_to(Point::new(260.25, 150.84));
b.line_to(Point::new(257.78, 151.24));
b.line_to(Point::new(255.31, 150.84));
b.line_to(Point::new(252.9, 149.63));
b.line_to(Point::new(250.62, 147.65));
b.line_to(Point::new(248.5, 144.95));
b.line_to(Point::new(246.62, 141.6));
b.line_to(Point::new(245.01, 137.67));
b.line_to(Point::new(243.72, 133.27));
b.line_to(Point::new(242.77, 128.49));
b.line_to(Point::new(242.19, 123.47));
b.line_to(Point::new(242.0, 118.32));
b.line_to(Point::new(242.19, 113.17));
b.line_to(Point::new(242.77, 108.14));
b.line_to(Point::new(243.72, 103.37));
b.line_to(Point::new(245.01, 98.96));
b.line_to(Point::new(246.62, 95.03));
b.line_to(Point::new(248.5, 91.68));
b.line_to(Point::new(250.62, 88.98));
b.line_to(Point::new(252.9, 87.0));
b.line_to(Point::new(255.31, 85.8));
b.line_to(Point::new(257.78, 85.39));
b.line_to(Point::new(260.25, 85.8));
b.line_to(Point::new(262.66, 87.0));
b.line_to(Point::new(264.94, 88.98));
b.line_to(Point::new(267.05, 91.68));
b.line_to(Point::new(268.94, 95.03));
b.line_to(Point::new(270.55, 98.96));
b.line_to(Point::new(271.84, 103.37));
b.line_to(Point::new(272.79, 108.14));
b.line_to(Point::new(273.37, 113.17));
b.close();
    });
    f.fill(&path, Fill::from(Color::from_rgba8(0x00, 0x00, 0x00, 1.0)));
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x00, 0x00, 0x00, 1.000)).with_width(7.82));
        }
        Part::Mouth => {
    let path = Path::new(|b| {
        b.move_to(Point::new(229.5, 187.82));
b.bezier_curve_to(Point::new(229.5, 187.82), Point::new(251.65, 192.57), Point::new(268.01, 170.94));
    });
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x00, 0x00, 0x00, 1.000)).with_width(7.2));
        }
        Part::ForeheadWrinkle => {
    let path = Path::new(|b| {
        b.move_to(Point::new(186.23, 55.92));
b.bezier_curve_to(Point::new(186.23, 55.92), Point::new(208.39, 59.62), Point::new(216.31, 58.56));
b.bezier_curve_to(Point::new(224.22, 57.51), Point::new(247.96, 50.65), Point::new(247.96, 50.65));
    });
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x00, 0x00, 0x00, 1.000)).with_width(7.2));
        }
        Part::UpperForeheadWrinkle => {
    let path = Path::new(|b| {
        b.move_to(Point::new(208.39, 44.84));
b.bezier_curve_to(Point::new(224.22, 43.26), Point::new(224.22, 43.26), Point::new(224.22, 43.26));
    });
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x00, 0x00, 0x00, 1.000)).with_width(7.2));
        }
        Part::LaurelCrownCenterRight => {
    let path = Path::new(|b| {
        b.move_to(Point::new(84.31, 83.19));
b.bezier_curve_to(Point::new(84.31, 83.19), Point::new(169.74, 42.9), Point::new(179.44, 21.64));
    });
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x28, 0x7d, 0x36, 1.000)).with_width(7.2));
        }
        Part::LaurelCrownBottomRight => {
    let path = Path::new(|b| {
        b.move_to(Point::new(85.43, 66.4));
b.line_to(Point::new(111.54, 86.18));
b.line_to(Point::new(121.99, 48.5));
b.line_to(Point::new(153.7, 63.05));
b.line_to(Point::new(161.91, 20.52));
b.line_to(Point::new(189.51, 38.05));
    });
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x28, 0x7d, 0x36, 1.000)).with_width(7.2));
        }
        Part::LaurelCrownTopRight => {
    let path = Path::new(|b| {
        b.move_to(Point::new(174.96, 11.94));
b.line_to(Point::new(171.6, 54.09));
b.line_to(Point::new(139.9, 32.46));
b.line_to(Point::new(131.31, 74.61));
b.line_to(Point::new(101.84, 54.47));
b.line_to(Point::new(91.77, 98.49));
    });
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x28, 0x7d, 0x36, 1.000)).with_width(7.2));
        }
        Part::LaurelCrownCenterLeft => {
    let path = Path::new(|b| {
        b.move_to(Point::new(273.7, 38.92));
b.bezier_curve_to(Point::new(273.7, 38.92), Point::new(312.87, 73.45), Point::new(366.46, 85.94));
    });
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x28, 0x7d, 0x36, 1.000)).with_width(6.55));
        }
        Part::LaurelCrownBottomLeft => {
    let path = Path::new(|b| {
        b.move_to(Point::new(269.15, 53.06));
b.line_to(Point::new(297.83, 45.9));
b.line_to(Point::new(295.33, 70.88));
b.line_to(Point::new(322.16, 55.12));
b.line_to(Point::new(329.1, 86.19));
b.line_to(Point::new(349.11, 68.17));
b.line_to(Point::new(355.26, 97.23));
b.line_to(Point::new(370.85, 72.72));
    });
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x28, 0x7d, 0x36, 1.000)).with_width(6.55));
        }
        Part::LaurelCrownTopLeft => {
    let path = Path::new(|b| {
        b.move_to(Point::new(284.05, 32.31));
b.line_to(Point::new(277.47, 65.0));
b.line_to(Point::new(307.23, 53.25));
b.line_to(Point::new(304.73, 78.96));
b.line_to(Point::new(335.44, 65.55));
b.line_to(Point::new(338.35, 93.38));
b.line_to(Point::new(363.33, 71.25));
b.line_to(Point::new(370.85, 103.21));
    });
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x28, 0x7d, 0x36, 1.000)).with_width(6.55));
        }
        Part::Body => {
    let path = Path::new(|b| {
        b.move_to(Point::new(231.29, 239.5));
b.line_to(Point::new(150.71, 240.25));
b.bezier_curve_to(Point::new(150.71, 240.25), Point::new(114.15, 248.45), Point::new(113.41, 281.28));
b.bezier_curve_to(Point::new(112.66, 314.11), Point::new(141.76, 485.72), Point::new(141.76, 485.72));
b.bezier_curve_to(Point::new(141.76, 485.72), Point::new(144.0, 507.35), Point::new(169.37, 509.59));
b.bezier_curve_to(Point::new(194.73, 511.83), Point::new(343.96, 512.58), Point::new(343.96, 512.58));
b.bezier_curve_to(Point::new(343.96, 512.58), Point::new(378.28, 493.92), Point::new(373.05, 464.08));
b.bezier_curve_to(Point::new(367.83, 434.23), Point::new(346.94, 306.65), Point::new(359.62, 266.36));
b.bezier_curve_to(Point::new(372.31, 226.07), Point::new(231.29, 239.5), Point::new(231.29, 239.5));
b.close();
    });
    f.fill(&path, Fill::from(Color::from_rgba8(0xb0, 0x7a, 0x38, 1.0)));
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x00, 0x00, 0x00, 1.000)).with_width(7.2));
        }
        Part::Chesthair4 => {
    let path = Path::new(|b| {
        b.move_to(Point::new(216.37, 301.05));
b.line_to(Point::new(226.44, 283.15));
    });
    f.fill(&path, Fill::from(Color::from_rgba8(0x80, 0x59, 0x28, 1.0)));
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x00, 0x00, 0x00, 1.000)).with_width(7.2));
        }
        Part::Chesthair3 => {
    let path = Path::new(|b| {
        b.move_to(Point::new(224.95, 307.02));
b.line_to(Point::new(235.77, 288.74));
    });
    f.fill(&path, Fill::from(Color::from_rgba8(0x80, 0x59, 0x28, 1.0)));
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x00, 0x00, 0x00, 1.000)).with_width(7.2));
        }
        Part::Chesthair2 => {
    let path = Path::new(|b| {
        b.move_to(Point::new(234.28, 315.6));
b.line_to(Point::new(245.84, 295.09));
    });
    f.fill(&path, Fill::from(Color::from_rgba8(0x80, 0x59, 0x28, 1.0)));
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x00, 0x00, 0x00, 1.000)).with_width(7.2));
        }
        Part::Chesthair1 => {
    let path = Path::new(|b| {
        b.move_to(Point::new(243.98, 320.83));
b.line_to(Point::new(254.8, 301.43));
    });
    f.fill(&path, Fill::from(Color::from_rgba8(0x80, 0x59, 0x28, 1.0)));
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x00, 0x00, 0x00, 1.000)).with_width(7.2));
        }
        Part::Toga => {
    let path = Path::new(|b| {
        b.move_to(Point::new(155.11, 239.52));
b.line_to(Point::new(197.84, 291.75));
b.line_to(Point::new(251.13, 329.21));
b.line_to(Point::new(326.57, 357.7));
b.line_to(Point::new(358.75, 357.17));
b.line_to(Point::new(373.53, 460.58));
b.bezier_curve_to(Point::new(373.53, 460.58), Point::new(383.55, 514.39), Point::new(321.29, 512.28));
b.bezier_curve_to(Point::new(259.04, 510.17), Point::new(173.57, 509.11), Point::new(173.57, 509.11));
b.bezier_curve_to(Point::new(173.57, 509.11), Point::new(137.17, 512.28), Point::new(138.23, 462.16));
b.bezier_curve_to(Point::new(139.28, 412.04), Point::new(111.85, 303.88), Point::new(111.85, 303.88));
b.bezier_curve_to(Point::new(111.85, 303.88), Point::new(96.55, 245.85), Point::new(155.11, 239.52));
b.close();
    });
    f.fill(&path, Fill::from(Color::from_rgba8(0x5b, 0x8c, 0xe0, 1.0)));
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x00, 0x00, 0x00, 1.000)).with_width(7.2));
        }
        Part::TableWritingSurface => {
    let path = Path::new(|b| {
        b.move_to(Point::new(15.67, 438.71));
b.line_to(Point::new(123.48, 418.57));
b.line_to(Point::new(345.82, 486.09));
b.line_to(Point::new(262.26, 515.93));
b.close();
    });
    f.fill(&path, Fill::from(Color::from_rgba8(0x90, 0x56, 0x36, 1.0)));
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x00, 0x00, 0x00, 1.000)).with_width(7.2));
        }
        Part::TableSide => {
    let path = Path::new(|b| {
        b.move_to(Point::new(260.76, 557.72));
b.line_to(Point::new(331.64, 521.9));
b.bezier_curve_to(Point::new(331.64, 521.9), Point::new(305.28, 525.79), Point::new(319.83, 504.53));
b.bezier_curve_to(Point::new(334.38, 483.27), Point::new(265.61, 516.68), Point::new(265.61, 516.68));
b.line_to(Point::new(288.35, 531.95));
b.close();
    });
    f.fill(&path, Fill::from(Color::from_rgba8(0x90, 0x56, 0x36, 1.0)));
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x00, 0x00, 0x00, 1.000)).with_width(7.2));
        }
        Part::TableFront => {
    let path = Path::new(|b| {
        b.move_to(Point::new(53.35, 451.77));
b.line_to(Point::new(19.77, 506.98));
b.line_to(Point::new(260.76, 555.1));
b.bezier_curve_to(Point::new(260.76, 555.1), Point::new(315.61, 533.48), Point::new(267.11, 518.92));
b.bezier_curve_to(Point::new(146.26, 482.64), Point::new(53.35, 451.77), Point::new(53.35, 451.77));
b.close();
    });
    f.fill(&path, Fill::from(Color::from_rgba8(0x90, 0x56, 0x36, 1.0)));
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x00, 0x00, 0x00, 1.000)).with_width(7.2));
        }
        Part::RightArm => {
    let path = Path::new(|b| {
        b.move_to(Point::new(359.28, 268.54));
b.line_to(Point::new(408.35, 388.3));
b.line_to(Point::new(310.74, 516.5));
    });
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x00, 0x00, 0x00, 1.000)).with_width(7.2));
        }
        Part::LeftArm => {
    let path = Path::new(|b| {
        b.move_to(Point::new(112.37, 273.81));
b.line_to(Point::new(40.1, 348.2));
b.line_to(Point::new(126.62, 435.78));
    });
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x00, 0x00, 0x00, 1.000)).with_width(7.2));
        }
        Part::Quill => {
    let path = Path::new(|b| {
        b.move_to(Point::new(131.17, 447.95));
b.line_to(Point::new(96.52, 294.86));
b.bezier_curve_to(Point::new(96.52, 294.86), Point::new(126.57, 286.02), Point::new(141.07, 321.38));
b.bezier_curve_to(Point::new(155.56, 356.74), Point::new(88.39, 359.21), Point::new(128.69, 358.5));
b.bezier_curve_to(Point::new(169.0, 357.8), Point::new(122.33, 361.69), Point::new(117.38, 365.22));
b.bezier_curve_to(Point::new(112.43, 368.76), Point::new(140.71, 360.62), Point::new(143.19, 364.87));
b.bezier_curve_to(Point::new(145.66, 369.11), Point::new(130.81, 383.25), Point::new(129.4, 389.97));
b.bezier_curve_to(Point::new(127.99, 396.69), Point::new(136.47, 377.24), Point::new(139.65, 384.67));
b.bezier_curve_to(Point::new(142.84, 392.09), Point::new(127.99, 419.67), Point::new(127.99, 419.67));
b.line_to(Point::new(131.17, 436.64));
b.close();
    });
    f.fill(&path, Fill::from(Color::from_rgba8(0xff, 0xff, 0xff, 1.0)));
    f.stroke(&path, Stroke::default().with_color(Color::from_rgba8(0x00, 0x00, 0x00, 1.000)).with_width(1.6));
        }
    }
}
