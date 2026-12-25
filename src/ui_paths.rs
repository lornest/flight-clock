//! SVG path data for shapes that have to be rotated at runtime.
//!
//! The software renderer can't rotate elements, so rotated outlines are
//! produced here as path strings for Slint `Path { commands: ... }`.

use crate::flight::types::AircraftKind;

/// An outline as path commands with their points.
type Outline = &'static [(char, &'static [(f64, f64)])];

/// Plane outline from the brand design, nose up, centred on (0, 0),
/// about 26 units across.
const PLANE: Outline = &[
    ('M', &[(0.0, -13.0)]),
    ('C', &[(1.6, -13.0), (2.2, -10.0), (2.2, -7.0)]),
    ('L', &[(2.2, -2.0)]),
    ('L', &[(13.0, 4.0)]),
    ('L', &[(13.0, 7.0)]),
    ('L', &[(2.2, 3.5)]),
    ('L', &[(2.2, 9.0)]),
    ('L', &[(5.5, 11.5)]),
    ('L', &[(5.5, 13.5)]),
    ('L', &[(0.0, 12.0)]),
    ('L', &[(-5.5, 13.5)]),
    ('L', &[(-5.5, 11.5)]),
    ('L', &[(-2.2, 9.0)]),
    ('L', &[(-2.2, 3.5)]),
    ('L', &[(-13.0, 7.0)]),
    ('L', &[(-13.0, 4.0)]),
    ('L', &[(-2.2, -2.0)]),
    ('L', &[(-2.2, -7.0)]),
    ('C', &[(-2.2, -10.0), (-1.6, -13.0), (0.0, -13.0)]),
    ('Z', &[]),
];

/// The plane centred at (cx, cy), nose pointing `heading_deg` clockwise
/// from up, in display coordinates.
pub fn plane(cx: f64, cy: f64, heading_deg: f64) -> String {
    plane_scaled(cx, cy, heading_deg, 1.0)
}

/// As `plane`, scaled (1.0 = 26 units across).
pub fn plane_scaled(cx: f64, cy: f64, heading_deg: f64, scale: f64) -> String {
    outline(PLANE, cx, cy, heading_deg, scale)
}

// Radar and alert icons, one per `AircraftKind`. All nose up, centred on
// (0, 0). Sizes step up with the aircraft: drawn at `ICON_SCALE`, about 20
// display pixels across for a light aircraft to 36 for a wide-body.

/// How much larger than their outlines below the icons are drawn. One number
/// to make every icon bigger or smaller together.
pub const ICON_SCALE: f64 = 1.25;

/// Light aircraft: straight high wing, short nose.
const LIGHT: Outline = &[
    ('M', &[(0.0, -7.0)]),
    ('L', &[(1.2, -5.5)]),
    ('L', &[(1.2, -3.0)]),
    ('L', &[(8.0, -3.0)]),
    ('L', &[(8.0, -0.6)]),
    ('L', &[(1.2, -0.6)]),
    ('L', &[(0.9, 5.0)]),
    ('L', &[(3.2, 5.0)]),
    ('L', &[(3.2, 6.6)]),
    ('L', &[(0.0, 6.2)]),
    ('L', &[(-3.2, 6.6)]),
    ('L', &[(-3.2, 5.0)]),
    ('L', &[(-0.9, 5.0)]),
    ('L', &[(-1.2, -0.6)]),
    ('L', &[(-8.0, -0.6)]),
    ('L', &[(-8.0, -3.0)]),
    ('L', &[(-1.2, -3.0)]),
    ('L', &[(-1.2, -5.5)]),
    ('Z', &[]),
];

/// Business jet or turboprop: slim, wings swept and set back.
const SMALL: Outline = &[
    ('M', &[(0.0, -9.0)]),
    ('C', &[(1.0, -9.0), (1.5, -7.0), (1.5, -5.0)]),
    ('L', &[(1.5, -1.0)]),
    ('L', &[(8.5, 3.5)]),
    ('L', &[(8.5, 5.2)]),
    ('L', &[(1.5, 2.5)]),
    ('L', &[(1.5, 6.5)]),
    ('L', &[(4.0, 8.3)]),
    ('L', &[(4.0, 9.6)]),
    ('L', &[(0.0, 8.6)]),
    ('L', &[(-4.0, 9.6)]),
    ('L', &[(-4.0, 8.3)]),
    ('L', &[(-1.5, 6.5)]),
    ('L', &[(-1.5, 2.5)]),
    ('L', &[(-8.5, 5.2)]),
    ('L', &[(-8.5, 3.5)]),
    ('L', &[(-1.5, -1.0)]),
    ('L', &[(-1.5, -5.0)]),
    ('C', &[(-1.5, -7.0), (-1.0, -9.0), (0.0, -9.0)]),
    ('Z', &[]),
];

/// Single-aisle airliner: the brand plane, at this scale.
const LARGE_SCALE: f64 = 0.8;

/// Wide-body: longer, with a fatter fuselage and a broader wing.
const HEAVY: Outline = &[
    ('M', &[(0.0, -14.5)]),
    ('C', &[(2.2, -14.5), (3.0, -11.0), (3.0, -8.0)]),
    ('L', &[(3.0, -3.0)]),
    ('L', &[(14.5, 4.0)]),
    ('L', &[(14.5, 7.5)]),
    ('L', &[(3.0, 3.5)]),
    ('L', &[(3.0, 9.5)]),
    ('L', &[(6.5, 12.5)]),
    ('L', &[(6.5, 14.8)]),
    ('L', &[(0.0, 13.0)]),
    ('L', &[(-6.5, 14.8)]),
    ('L', &[(-6.5, 12.5)]),
    ('L', &[(-3.0, 9.5)]),
    ('L', &[(-3.0, 3.5)]),
    ('L', &[(-14.5, 7.5)]),
    ('L', &[(-14.5, 4.0)]),
    ('L', &[(-3.0, -3.0)]),
    ('L', &[(-3.0, -8.0)]),
    ('C', &[(-3.0, -11.0), (-2.2, -14.5), (0.0, -14.5)]),
    ('Z', &[]),
];

/// Helicopter: round cabin, tail boom with a tail rotor, and two crossed
/// rotor blades.
const ROTOR: Outline = &[
    // Cabin
    ('M', &[(0.0, -5.0)]),
    ('L', &[(2.8, -3.8)]),
    ('L', &[(4.0, -1.0)]),
    ('L', &[(2.8, 1.8)]),
    ('L', &[(0.0, 3.0)]),
    ('L', &[(-2.8, 1.8)]),
    ('L', &[(-4.0, -1.0)]),
    ('L', &[(-2.8, -3.8)]),
    ('Z', &[]),
    // Tail boom and tail rotor
    ('M', &[(-0.9, 2.0)]),
    ('L', &[(0.9, 2.0)]),
    ('L', &[(0.9, 9.4)]),
    ('L', &[(3.0, 9.4)]),
    ('L', &[(3.0, 11.0)]),
    ('L', &[(-3.0, 11.0)]),
    ('L', &[(-3.0, 9.4)]),
    ('L', &[(-0.9, 9.4)]),
    ('Z', &[]),
    // Rotor blades
    ('M', &[(-8.5, -8.5)]),
    ('L', &[(-7.5, -9.5)]),
    ('L', &[(8.5, 6.5)]),
    ('L', &[(7.5, 7.5)]),
    ('Z', &[]),
    ('M', &[(8.5, -8.5)]),
    ('L', &[(7.5, -9.5)]),
    ('L', &[(-8.5, 6.5)]),
    ('L', &[(-7.5, 7.5)]),
    ('Z', &[]),
];

/// The icon for this kind of aircraft centred at (cx, cy), nose pointing
/// `heading_deg` clockwise from up. Empty for `Unknown`, which is drawn as
/// the plain marker instead.
pub fn aircraft(kind: AircraftKind, cx: f64, cy: f64, heading_deg: f64) -> String {
    aircraft_sized(kind, cx, cy, heading_deg, 1.0)
}

/// As `aircraft`, `times` as large as on the radar (the details screen).
pub fn aircraft_sized(kind: AircraftKind, cx: f64, cy: f64, heading_deg: f64, times: f64) -> String {
    let scale = ICON_SCALE * times;
    match kind {
        AircraftKind::Light => outline(LIGHT, cx, cy, heading_deg, scale),
        AircraftKind::Small => outline(SMALL, cx, cy, heading_deg, scale),
        AircraftKind::Large => outline(PLANE, cx, cy, heading_deg, LARGE_SCALE * scale),
        AircraftKind::Heavy => outline(HEAVY, cx, cy, heading_deg, scale),
        AircraftKind::Rotor => outline(ROTOR, cx, cy, heading_deg, scale),
        AircraftKind::Unknown => String::new(),
    }
}

/// An outline rotated, scaled and moved to (cx, cy), as path commands.
fn outline(shape: Outline, cx: f64, cy: f64, heading_deg: f64, scale: f64) -> String {
    let (s, c) = heading_deg.to_radians().sin_cos();
    let mut out = String::with_capacity(400);
    for (cmd, points) in shape {
        out.push(*cmd);
        for (i, (x, y)) in points.iter().enumerate() {
            if i > 0 {
                out.push(' ');
            }
            let (x, y) = (x * scale, y * scale);
            let px = cx + x * c - y * s;
            let py = cy + x * s + y * c;
            out.push_str(&format!("{:.1} {:.1}", px, py));
        }
    }
    out
}

/// The plane riding the tip of the second hand: at `radius` from the
/// centre at `angle_deg`, flying clockwise (90 degrees ahead of the hand).
pub fn second_hand_plane(angle_deg: f64, radius: f64) -> String {
    let (s, c) = angle_deg.to_radians().sin_cos();
    plane(240.0 + radius * s, 240.0 - radius * c, angle_deg + 90.0)
}

/// Digital face: plane size relative to the base outline (design: 30 across).
const ORBIT_PLANE_SCALE: f64 = 15.0 / 13.0;

/// Digital face progress ring: an arc of radius `radius` from 12 o'clock
/// clockwise through `fraction` of a turn, as a polyline (Path has no
/// dash patterns, and a polyline avoids relying on SVG arc support).
pub fn progress_arc(radius: f64, fraction: f64) -> String {
    let fraction = fraction.clamp(0.0, 1.0);
    if fraction <= 0.0 {
        return String::new();
    }
    // One point per 3 degrees is smooth at this size.
    let steps = ((fraction * 120.0).ceil() as usize).max(1);
    let mut out = String::with_capacity(steps * 14 + 16);
    for i in 0..=steps {
        let a = (fraction * i as f64 / steps as f64 * 360.0).to_radians();
        let (s, c) = a.sin_cos();
        out.push(if i == 0 { 'M' } else { 'L' });
        out.push_str(&format!("{:.1} {:.1}", 240.0 + radius * s, 240.0 - radius * c));
    }
    out
}

/// Digital face: the plane at the end of the progress arc, flying clockwise.
pub fn orbit_plane(radius: f64, fraction: f64) -> String {
    let deg = fraction * 360.0;
    let (s, c) = deg.to_radians().sin_cos();
    plane_scaled(240.0 + radius * s, 240.0 - radius * c, deg + 90.0, ORBIT_PLANE_SCALE)
}

// --- Festive Christmas second hand: Santa's sleigh and three reindeer ---
//
// Side-profile silhouettes in local coordinates: +x forward (flying clockwise
// around the dial), -y radially outward (up at 12 o'clock), +y radially inward.
// Drawn in separate colour layers so the crimson sleigh, gold runners/reins,
// white trim, buckskin reindeer and Rudolph's glowing red nose each read cleanly.

const SLEIGH_RED: Outline = &[
    // Curved sleigh body (high back, scooped seat, curved front prow)
    ('M', &[(-14.5, -5.5)]),
    ('C', &[(-12.5, -5.5), (-11.0, -1.5), (-7.0, -0.8)]),
    ('L', &[(6.0, -0.8)]),
    ('C', &[(9.5, -0.8), (11.5, -3.5), (13.8, -5.5)]),
    ('C', &[(14.8, -4.2), (13.2, 1.5), (10.5, 4.2)]),
    ('L', &[(-11.0, 4.2)]),
    ('C', &[(-13.8, 3.2), (-15.5, -1.8), (-14.5, -5.5)]),
    ('Z', &[]),
    // Santa torso and shoulders (connected up to the hat brim)
    ('M', &[(-1.8, -0.6)]),
    ('C', &[(-2.2, -5.2), (-0.6, -8.2), (2.0, -8.2)]),
    ('C', &[(4.6, -8.2), (5.8, -5.0), (5.4, -0.6)]),
    ('Z', &[]),
    // Santa's red hat drooping back
    ('M', &[(-0.4, -8.6)]),
    ('C', &[(0.8, -12.0), (-2.2, -13.2), (-5.4, -11.4)]),
    ('C', &[(-3.2, -10.8), (-1.8, -9.6), (-1.4, -8.4)]),
    ('Z', &[]),
];

const SLEIGH_GOLD: Outline = &[
    // Curved sleigh runner with curled front tip
    ('M', &[(-15.2, 7.6)]),
    ('L', &[(11.5, 7.6)]),
    ('C', &[(14.8, 7.6), (17.2, 5.2), (17.0, 2.4)]),
    ('C', &[(16.8, 0.8), (15.0, 0.2), (13.8, 1.2)]),
    ('C', &[(13.1, 1.8), (13.4, 2.9), (14.4, 2.7)]),
    ('C', &[(15.2, 2.5), (15.3, 3.4), (14.8, 4.4)]),
    ('C', &[(14.0, 5.6), (12.8, 6.2), (11.2, 6.2)]),
    ('L', &[(-15.2, 6.2)]),
    ('Z', &[]),
    // Runner struts
    ('M', &[(-9.0, 4.0)]),
    ('L', &[(-7.4, 4.0)]),
    ('L', &[(-7.4, 6.5)]),
    ('L', &[(-9.0, 6.5)]),
    ('Z', &[]),
    ('M', &[(5.2, 4.0)]),
    ('L', &[(6.8, 4.0)]),
    ('L', &[(6.8, 6.5)]),
    ('L', &[(5.2, 6.5)]),
    ('Z', &[]),
    // Overflowing toy sack nestled behind Santa
    ('M', &[(-11.2, -0.6)]),
    ('C', &[(-12.2, -4.5), (-10.5, -8.2), (-7.0, -8.6)]),
    ('C', &[(-4.2, -8.8), (-2.6, -5.8), (-3.0, -0.6)]),
    ('Z', &[]),
];

const SLEIGH_WHITE: Outline = &[
    // Fluffy white hat brim
    ('M', &[(-1.4, -8.4)]),
    ('C', &[(-0.2, -9.4), (3.4, -9.4), (4.4, -8.2)]),
    ('C', &[(4.0, -7.2), (-0.8, -7.2), (-1.4, -8.4)]),
    ('Z', &[]),
    // Santa's white beard
    ('M', &[(2.0, -7.5)]),
    ('C', &[(4.4, -7.5), (5.5, -6.2), (4.8, -4.4)]),
    ('C', &[(3.5, -4.0), (2.0, -5.2), (2.0, -7.5)]),
    ('Z', &[]),
    // Hat pom-pom
    ('M', &[(-5.5, -12.3)]),
    ('C', &[(-4.5, -12.3), (-4.0, -11.4), (-4.5, -10.5)]),
    ('C', &[(-5.2, -9.8), (-6.4, -10.2), (-6.5, -11.2)]),
    ('C', &[(-6.6, -12.0), (-6.0, -12.3), (-5.5, -12.3)]),
    ('Z', &[]),
];

/// Leaping reindeer facing right (+x), antlers up (-y), snout tip at (+11.6, -4.9).
const REINDEER: Outline = &[
    // Head, neck, leaping legs, body and tail
    ('M', &[(11.6, -5.6)]),
    ('L', &[(11.6, -4.2)]),
    ('L', &[(8.2, -3.5)]),
    ('L', &[(6.4, -0.8)]),
    // Front prancing leg
    ('L', &[(10.4, 3.6)]),
    ('L', &[(9.3, 4.7)]),
    ('L', &[(5.2, 1.5)]),
    // Tucked front leg
    ('L', &[(7.4, 6.2)]),
    ('L', &[(6.0, 6.6)]),
    ('L', &[(3.4, 2.0)]),
    // Belly
    ('C', &[(0.8, 2.5), (-2.2, 2.4), (-4.4, 1.8)]),
    // Hind leg 1
    ('L', &[(-8.0, 6.8)]),
    ('L', &[(-9.3, 6.2)]),
    ('L', &[(-6.2, 1.5)]),
    // Kicking hind leg 2
    ('L', &[(-11.8, 5.2)]),
    ('L', &[(-12.5, 3.9)]),
    ('L', &[(-7.4, 0.2)]),
    // Stubby upturned tail
    ('L', &[(-9.2, -1.8)]),
    ('L', &[(-8.2, -2.8)]),
    ('L', &[(-6.2, -1.4)]),
    // Back, neck and ear
    ('C', &[(-3.0, -2.0), (1.0, -2.0), (3.8, -2.4)]),
    ('L', &[(5.6, -6.2)]),
    ('L', &[(4.4, -7.4)]),
    ('L', &[(5.8, -7.4)]),
    ('L', &[(7.6, -7.0)]),
    ('Z', &[]),
    // Branched antlers
    ('M', &[(6.8, -6.9)]),
    ('L', &[(4.0, -12.6)]),
    ('L', &[(5.2, -12.9)]),
    ('L', &[(6.6, -10.1)]),
    ('L', &[(8.6, -11.6)]),
    ('L', &[(9.3, -10.8)]),
    ('L', &[(7.1, -9.0)]),
    ('L', &[(7.9, -6.9)]),
    ('Z', &[]),
    ('M', &[(5.4, -10.5)]),
    ('L', &[(2.5, -11.4)]),
    ('L', &[(2.8, -10.3)]),
    ('L', &[(5.7, -9.5)]),
    ('Z', &[]),
];

/// Rotated path layers for Santa's sleigh, three reindeer and Rudolph's nose.
#[derive(Debug, Clone, PartialEq)]
pub struct SleighPaths {
    pub reins: String,
    pub gold: String,
    pub red: String,
    pub white: String,
    pub reindeer: String,
    pub dust_bright: String,
    pub dust_dim: String,
    pub nose_x: f64,
    pub nose_y: f64,
}

/// Point on a circle of `radius` around the display centre, `deg` clockwise from 12.
fn circle_point(radius: f64, deg: f64) -> (f64, f64) {
    let (s, c) = deg.to_radians().sin_cos();
    (240.0 + radius * s, 240.0 - radius * c)
}

/// Local point `(lx, ly)` transformed onto the circle at `(radius, deg)`.
fn local_on_circle(radius: f64, deg: f64, lx: f64, ly: f64, scale: f64) -> (f64, f64) {
    let (cx, cy) = circle_point(radius, deg);
    let (s, c) = deg.to_radians().sin_cos();
    let (x, y) = (lx * scale, ly * scale);
    (cx + x * c - y * s, cy + x * s + y * c)
}

/// Four-point star sparkle centred at `(cx, cy)` with arm length `r`.
fn sparkle(cx: f64, cy: f64, r: f64) -> String {
    let i = r * 0.34;
    format!(
        "M{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}Z",
        cx,
        cy - r,
        cx + i,
        cy - i,
        cx + r,
        cy,
        cx + i,
        cy + i,
        cx,
        cy + r,
        cx - i,
        cy + i,
        cx - r,
        cy,
        cx - i,
        cy - i
    )
}

/// Santa's sleigh pulled by three reindeer flying clockwise around `radius`,
/// with Rudolph's red nose right at `angle_deg` (clockwise from 12 o'clock).
fn sleigh_team(angle_deg: f64, radius: f64, scale: f64, with_dust: bool) -> SleighPaths {
    // Angular span scales inversely with radius so spacing stays consistent in px
    let px_to_deg = 180.0 / (std::f64::consts::PI * radius);
    let rudolph_deg = angle_deg - 12.3 * scale * px_to_deg;
    let deer_step = 28.0 * scale * px_to_deg;
    let r2_deg = rudolph_deg - deer_step;
    let r1_deg = rudolph_deg - 2.0 * deer_step;
    let sleigh_deg = rudolph_deg - 3.35 * deer_step;

    // Gold reins linking the sleigh's front prow to each reindeer's harness
    let reins_pts = [
        local_on_circle(radius, sleigh_deg, 11.0, -2.2, scale),
        local_on_circle(radius, r1_deg, 5.2, -1.8, scale),
        local_on_circle(radius, r2_deg, 5.2, -1.8, scale),
        local_on_circle(radius, rudolph_deg, 5.2, -1.8, scale),
    ];
    let mut reins = String::with_capacity(80);
    for (i, (x, y)) in reins_pts.iter().enumerate() {
        reins.push(if i == 0 { 'M' } else { 'L' });
        reins.push_str(&format!("{:.1} {:.1}", x, y));
    }

    let (sx, sy) = circle_point(radius, sleigh_deg);
    let gold = outline(SLEIGH_GOLD, sx, sy, sleigh_deg, scale);
    let red = outline(SLEIGH_RED, sx, sy, sleigh_deg, scale);
    let white = outline(SLEIGH_WHITE, sx, sy, sleigh_deg, scale);

    // Three leaping reindeer, with a subtle vertical wave between them
    let mut reindeer = String::with_capacity(1400);
    for (i, d_deg) in [r1_deg, r2_deg, rudolph_deg].iter().enumerate() {
        let bob = if i == 1 { -1.2 * scale } else { 0.8 * scale };
        let (dx, dy) = circle_point(radius + bob, *d_deg);
        if i > 0 {
            reindeer.push(' ');
        }
        reindeer.push_str(&outline(REINDEER, dx, dy, *d_deg, scale));
    }

    // Rudolph's glowing red nose at the tip of the lead reindeer's snout
    let (nose_x, nose_y) = local_on_circle(radius + 0.8 * scale, rudolph_deg, 12.3, -5.0, scale);

    // Subtle golden stardust sparkles trailing behind the sleigh
    let mut dust_bright = String::new();
    let mut dust_dim = String::new();
    if with_dust {
        for i in 1..=6 {
            let d_deg = sleigh_deg - (16.5 + i as f64 * 9.5) * scale * px_to_deg;
            let dr = radius + if i % 2 == 0 { 2.6 * scale } else { -2.2 * scale };
            let (dx, dy) = circle_point(dr, d_deg);
            let r = (3.4 - i as f64 * 0.35).max(1.3) * scale;
            let target = if i <= 3 { &mut dust_bright } else { &mut dust_dim };
            target.push_str(&sparkle(dx, dy, r));
        }
    }

    SleighPaths {
        reins,
        gold,
        red,
        white,
        reindeer,
        dust_bright,
        dust_dim,
        nose_x,
        nose_y,
    }
}

/// Analog face Christmas second hand: Santa's sleigh, reindeer and stardust.
pub fn second_hand_sleigh(angle_deg: f64, radius: f64) -> SleighPaths {
    sleigh_team(angle_deg, radius, 0.95, true)
}

/// Digital face: how far behind Rudolph's nose the back of the sleigh sits,
/// as a fraction of a full circle, so the progress arc ends cleanly behind it.
pub const ORBIT_SLEIGH_TAIL_FRACTION: f64 = 0.085;

/// Digital face Christmas second indicator: slightly smaller sleigh riding the ring.
pub fn orbit_sleigh(radius: f64, fraction: f64) -> SleighPaths {
    sleigh_team(fraction * 360.0, radius, 0.78, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every number in a path string.
    fn numbers(path: &str) -> Vec<f64> {
        path.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
            .filter(|t| !t.is_empty())
            .map(|t| t.parse().unwrap())
            .collect()
    }

    /// Width and height of a path's bounding box.
    fn size(path: &str) -> (f64, f64) {
        let n = numbers(path);
        let (xs, ys): (Vec<f64>, Vec<f64>) = n.chunks(2).map(|p| (p[0], p[1])).unzip();
        let span = |v: &[f64]| v.iter().cloned().fold(f64::MIN, f64::max) - v.iter().cloned().fold(f64::MAX, f64::min);
        (span(&xs), span(&ys))
    }

    #[test]
    fn every_kind_but_unknown_has_an_icon() {
        use AircraftKind::*;
        for kind in [Light, Small, Large, Heavy, Rotor] {
            let path = aircraft(kind, 240.0, 240.0, 0.0);
            assert!(path.starts_with('M') && path.ends_with('Z'), "{:?}: {}", kind, path);
            // Coordinate pairs throughout
            assert_eq!(numbers(&path).len() % 2, 0, "{:?}", kind);
        }
        assert_eq!(aircraft(Unknown, 240.0, 240.0, 0.0), "");
    }

    #[test]
    fn icons_get_bigger_with_the_aircraft() {
        use AircraftKind::*;
        let width = |kind| size(&aircraft(kind, 0.0, 0.0, 0.0)).0;
        assert!(width(Light) < width(Small));
        assert!(width(Small) < width(Large));
        assert!(width(Large) < width(Heavy));
        // Readable but not sprawling on a 480 px radar
        for kind in [Light, Small, Large, Heavy, Rotor] {
            let (w, h) = size(&aircraft(kind, 0.0, 0.0, 0.0));
            assert!((18.0..=38.0).contains(&w) && (16.0..=38.0).contains(&h), "{:?}: {}x{}", kind, w, h);
        }
    }

    #[test]
    fn icons_are_symmetrical_and_turn_with_the_heading() {
        use AircraftKind::*;
        for kind in [Light, Small, Large, Heavy] {
            // Nose up: as far left of centre as right
            let n = numbers(&aircraft(kind, 0.0, 0.0, 0.0));
            let xs: Vec<f64> = n.chunks(2).map(|p| p[0]).collect();
            let (min, max) = (xs.iter().cloned().fold(f64::MAX, f64::min), xs.iter().cloned().fold(f64::MIN, f64::max));
            assert!((min + max).abs() < 0.11, "{:?}", kind);
            // The nose is the first point: straight up, then to the right when heading east
            assert!(n[0].abs() < 0.01 && n[1] < 0.0, "{:?}", kind);
            let east = numbers(&aircraft(kind, 0.0, 0.0, 90.0));
            assert!(east[0] > 0.0 && east[1].abs() < 0.11, "{:?}", kind);
            // Turning swaps width and height
            let (w, h) = size(&aircraft(kind, 0.0, 0.0, 0.0));
            let (we, he) = size(&aircraft(kind, 0.0, 0.0, 90.0));
            assert!((w - he).abs() < 0.3 && (h - we).abs() < 0.3, "{:?}", kind);
        }
    }

    #[test]
    fn icons_are_placed_where_asked() {
        let n = numbers(&aircraft(AircraftKind::Light, 100.0, 300.0, 0.0));
        // The light aircraft's nose is 7 units ahead of its centre
        assert_eq!(n[0], 100.0);
        assert!((n[1] - (300.0 - 7.0 * ICON_SCALE)).abs() < 0.06, "{}", n[1]);
    }

    #[test]
    fn plane_unrotated_matches_design() {
        assert!(plane(0.0, 0.0, 0.0).starts_with("M0.0 -13.0C1.6 -13.0 2.2 -10.0 2.2 -7.0L2.2 -2.0"));
    }

    #[test]
    fn progress_arc_quarter_ends_at_three_oclock() {
        let p = progress_arc(220.0, 0.25);
        assert!(p.starts_with("M240.0 20.0"), "{}", p);
        assert!(p.ends_with("L460.0 240.0"), "{}", p);
        assert_eq!(progress_arc(220.0, 0.0), "");
    }

    #[test]
    fn second_hand_plane_at_twelve_points_right() {
        // At 12 o'clock the nose (0,-13) rotated 90 degrees points to +x.
        let p = second_hand_plane(0.0, 186.0);
        assert!(p.starts_with("M253.0 54.0"), "{}", p);
    }

    #[test]
    fn christmas_sleigh_leads_with_rudolph_and_stays_inside_the_display() {
        // At 12 o'clock Rudolph's nose sits near the 12 o'clock line (x ≈ 240, y ≈ 44)
        let top = second_hand_sleigh(0.0, 192.0);
        for part in [&top.reins, &top.gold, &top.red, &top.white, &top.reindeer, &top.dust_bright, &top.dust_dim] {
            assert!(part.starts_with('M'), "empty or invalid path: {}", part);
            assert_eq!(numbers(part).len() % 2, 0);
        }
        assert!((top.nose_x - 240.0).abs() < 1.5, "nose_x={}", top.nose_x);
        assert!((top.nose_y - 43.0).abs() < 4.0, "nose_y={}", top.nose_y);

        // At 3 o'clock Rudolph's nose advances to the 3 o'clock line (x ≈ 437, y ≈ 240)
        let east = second_hand_sleigh(90.0, 192.0);
        assert!((east.nose_x - 437.0).abs() < 4.0, "nose_x={}", east.nose_x);
        assert!((east.nose_y - 240.0).abs() < 1.5, "nose_y={}", east.nose_y);

        // Every point stays inside the 480x480 circle across all 60 seconds
        for sec in 0..60 {
            let deg = sec as f64 * 6.0;
            for team in [second_hand_sleigh(deg, 192.0), orbit_sleigh(216.0, sec as f64 / 60.0)] {
                let nose_r = (team.nose_x - 240.0).hypot(team.nose_y - 240.0);
                assert!(nose_r < 236.0, "sec {}: nose outside ring ({})", sec, nose_r);
                for path in [&team.reins, &team.gold, &team.red, &team.white, &team.reindeer] {
                    for pair in numbers(path).chunks(2) {
                        let r = (pair[0] - 240.0).hypot(pair[1] - 240.0);
                        assert!(r < 238.0, "sec {}: point ({}, {}) outside display (r={})", sec, pair[0], pair[1], r);
                    }
                }
            }
        }
    }
}
