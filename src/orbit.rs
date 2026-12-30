//! One sample per terminal cell. Coordinates are centred on the ring, Y up.
use std::f64::consts::TAU;

use crate::desk;

fn shade(brightness: f64) -> char {
    let ramp = b"   .:-=*oO8M#";
    let index = (brightness.clamp(0., 1.) * (ramp.len() - 1) as f64).round() as usize;
    ramp[index] as char
}

// The tube is cut into ribs. Tilt the grooves a little along the curve.
fn enamel(distance: f64, phase: f64) -> char {
    let normal = distance.clamp(-1., 1.);
    let ridge = (phase + normal.asin() * 0.95).cos();
    let reflection = ((1. - normal * normal).sqrt() + 0.33 * normal).max(0.);
    let light = (0.65 + 0.62 * ridge) * reflection
        + (1. - ridge.abs()) * 0.14
        + normal.abs().powi(17) * 0.85;
    shade(0.05 + light * 0.90)
}

fn monogram(x: f64, y: f64) -> char {
    let r = x.hypot(y);
    // Rotate into the diagonal of the Q to cut the gap and place the tail.
    let along = (x - y) / 2f64.sqrt();
    let across = (x + y) / 2f64.sqrt();
    let bearing = y.atan2(x);
    if along > 156. && along < 280. && across.abs() < 28. {
        return enamel(across / 28., along * TAU / 18.);
    }
    if (r - 182.).abs() < 29. && !(along > 0. && across.abs() < 63.) {
        return enamel((r - 182.) / 29., bearing * 40.);
    }
    ' '
}

pub fn sample(x: f64, y: f64) -> (char, &'static str) {
    // Let the computer occlude the monogram, with a green phosphor prompt.
    let case = desk::sample((x + 4.) / 38., (y + 2.) / 38.);
    if case != ' ' {
        return (
            case,
            match case {
                '@' => "#8ce4c8",
                'M' | '#' | '%' => "#fffcfc",
                'X' | 'o' | 'x' => "#e8e4fa",
                '=' | '-' | '+' | '*' => "#d4c7ed",
                ';' | ',' | ':' => "#9690b4",
                _ => "#676686",
            },
        );
    }
    (monogram(x, y), "url(#metal)")
}
