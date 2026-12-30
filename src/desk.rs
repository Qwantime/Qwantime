//! An orthographic camera looking down at a small desktop computer.
//! X goes right, Y up, Z towards the typist. The screen faces +Z.
#[derive(Clone, Copy)]
struct Point(f64, f64, f64);

impl Point {
    fn offset(self, x: f64, y: f64, z: f64) -> Self {
        Self(self.0 - x, self.1 - y, self.2 - z)
    }

    // Distance to a rounded box, given its half extents.
    fn block(self, w: f64, h: f64, d: f64, r: f64) -> f64 {
        let x = self.0.abs() - w + r;
        let y = self.1.abs() - h + r;
        let z = self.2.abs() - d + r;
        let outside = x.max(0.).powi(2) + y.max(0.).powi(2) + z.max(0.).powi(2);
        outside.sqrt() + x.max(y).max(z).min(0.) - r
    }

    fn distance(self) -> f64 {
        let Self(x, y, z) = self;
        let case = self.offset(0., 2.36, 0.).block(1.85, 2.14, 1.51, 0.23);
        let base = self.offset(0., 0.22, 0.).block(1.69, 0.21, 1.30, 0.09);
        let bezel = self.offset(0., 2.89, 1.53).block(1.52, 1.26, 0.29, 0.27);
        let drive = self.offset(0.62, 0.99, 1.54).block(0.85, 0.085, 0.15, 0.06);
        let machine = case.max(-bezel).max(-drive).min(base);

        let keyboard = self.offset(-0.05, 0.14, 2.68).block(2.20, 0.14, 0.79, 0.08);
        let deck = self
            .offset(-0.05, 0.305, 2.68)
            .block(2.04, 0.19, 0.66, 0.025);
        let key = Self(
            (x + 0.15).rem_euclid(0.34) - 0.17,
            y - 0.33,
            (z - 1.93).rem_euclid(0.313) - 0.1565,
        );
        let keys = key.block(0.141, 0.115, 0.123, 0.032).max(deck);
        let space = self
            .offset(-0.10, 0.33, 3.26)
            .block(0.95, 0.106, 0.125, 0.025);
        let machine = machine.min(keyboard).min(keys).min(space);
        let mouse = self.offset(2.89, 0.20, 2.57).block(0.37, 0.19, 0.61, 0.16);
        // The mouse lead runs back and then turns behind the case.
        let lead = self.offset(2.89, 0.16, 1.48).block(0.073, 0.073, 0.5, 0.04);
        let turn = ((x - 2.05).hypot(z - 1.02) - 0.84).hypot(y - 0.16) - 0.073;
        let cable = turn.max(z - 1.02).max(1.57 - x).min(lead);
        machine.min(mouse).min(cable)
    }
}

fn screen(x: f64, y: f64) -> char {
    let arrow = (x + 0.40 + y.abs()).abs() < 0.155 && y.abs() < 0.51;
    let cursor = (x - 0.39).abs() < 0.41 && (y + 0.40).abs() < 0.118;
    if arrow || cursor { '@' } else { ' ' }
}

fn light(p: Point) -> char {
    let Point(x, y, z) = p;
    if (z - 1.24).abs() < 0.012 && y > 1.6 && x.abs() < 1.52 {
        return screen(x, y - 2.89);
    }
    if z > 1.50 && y > 0.59 && y < 0.91 && (x + 1.24).abs() < 0.15 {
        return '@';
    }
    if z >= 1.90 && x < 2.23 && y <= 0.29 {
        return if y > 0.25 { ' ' } else { ':' };
    }
    if z < 1.48 && z > 1.36 && (y - 0.99).abs() < 0.09 && (x - 0.62).abs() < 0.85 {
        return ' ';
    }
    if x > 2.55 && y > 0.30 && (z - 2.37).abs() < 0.07 {
        return ':';
    }
    if x > 1.83 && z < 0.86 && y > 3.17 && y < 4.07 && (z + 1.4).rem_euclid(0.23) < 0.10 {
        return ' ';
    }
    if x.abs() < 1.83 && z > 1.50 && y > 1.29 && y < 1.39 {
        return ':';
    }
    // Estimate the surface normal for a desk lamp above and to the left.
    let d = p.distance();
    let dx = p.offset(-0.002, 0., 0.).distance() - d;
    let dy = p.offset(0., -0.002, 0.).distance() - d;
    let dz = p.offset(0., 0., -0.002).distance() - d;
    let normal = (dx * dx + dy * dy + dz * dz).sqrt().max(1e-8);
    let value = ((-0.45 * dx + 0.80 * dy + 0.39 * dz) / normal).clamp(-1., 1.);
    let ramp = b" .,:;=-+*oxX%#M";
    let shade = (value + 1.) * 0.5 * (ramp.len() - 1) as f64;
    ramp[shade.round() as usize] as char
}

// March one ray per terminal cell. The camera sits above the right edge.
pub fn sample(u: f64, v: f64) -> char {
    let (sin_yaw, cos_yaw) = 0.46_f64.sin_cos();
    let (sin_pitch, cos_pitch) = 0.335_f64.sin_cos();
    let mut depth = 7.;
    for _ in 0..100 {
        let plane = cos_pitch * depth - sin_pitch * v;
        let p = Point(
            u * cos_yaw + sin_yaw * plane - 0.30,
            cos_pitch * v + sin_pitch * depth + 2.04,
            -sin_yaw * u + cos_yaw * plane + 0.77,
        );
        let step = p.distance();
        if step < 0.001 {
            return light(p);
        }
        depth -= step;
        if depth < -6. {
            break;
        }
    }
    ' '
}
