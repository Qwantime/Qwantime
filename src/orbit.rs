//! One sample per terminal cell. Coordinates are centred on the ring, Y up.
use std::f64::consts::TAU;

fn shade(brightness: f64) -> char {
    let ramp = b"   .:-=*oO8M#";
    let index = (brightness.clamp(0., 1.) * (ramp.len() - 1) as f64).round() as usize;
    ramp[index] as char
}

// The tube is cut into ribs. Tilt the grooves a little along the curve.
fn enamel(distance: f64, phase: f64) -> char {
    let normal = distance.clamp(-1., 1.);
    let ridge = (phase + normal.asin() * 0.72).cos();
    let reflection = ((1. - normal * normal).sqrt() + 0.12 * normal).max(0.);
    let light = (0.69 + 0.53 * ridge) * reflection
        + (1. - ridge.abs()) * 0.14
        + normal.abs().powi(17) * 0.85;
    shade(0.07 + light * 0.94)
}

pub fn sample(x: f64, y: f64) -> char {
    let r = x.hypot(y);
    // Rotate into the diagonal of the Q to cut the gap and place the tail.
    let along = (x - y) / 2f64.sqrt();
    let across = (x + y) / 2f64.sqrt();
    let bearing = y.atan2(x);
    if along > 34. && along < 270. && across.abs() < 37. {
        return enamel(across / 37., along * TAU / 15.);
    }
    if (r - 163.).abs() < 39. && !(along > 0. && across.abs() < 57.) {
        return enamel((r - 163.) / 39., bearing * 62.);
    }
    ' '
}
