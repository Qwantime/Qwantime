//! Run `cargo run --locked` in a 106 × 46 terminal. Add `-- --svg` for the profile.
mod orbit;
use qtbar_term::{Config, Terminal};

// The same scene in a terminal and on two sizes of screen.
struct Grid {
    cols: u16,
    rows: u16,
    width: f64,
    height: f64,
}

const TERMINAL: Grid = Grid {
    cols: 106,
    rows: 46,
    width: 552.,
    height: 472.,
};
const PROFILE: Grid = Grid {
    cols: 240,
    rows: 108,
    width: 640.,
    height: 490.,
};

const COMPACT: Grid = Grid {
    cols: 156,
    rows: 70,
    ..PROFILE
};

impl Grid {
    fn advance(&self) -> f64 {
        self.width / f64::from(self.cols)
    }
    fn line_height(&self) -> f64 {
        self.height / f64::from(self.rows)
    }

    fn draw(&self) -> Vec<String> {
        let mut lines = Vec::with_capacity(usize::from(self.rows));
        for row in 0..self.rows {
            let y = self.height / 2. - (f64::from(row) + 0.5) * self.line_height();
            let line: String = (0..self.cols)
                .map(|col| {
                    let x = (f64::from(col) + 0.5) * self.advance() - self.width / 2.;
                    orbit::sample(x, y)
                })
                .collect();
            lines.push(line.trim_end().to_owned());
        }
        reattach(&lines.join("\r\n"), self)
    }
}

// Replay the screen, exactly as if we had closed and reopened the window.
fn reattach(image: &str, grid: &Grid) -> Vec<String> {
    let size = Config {
        cols: grid.cols,
        rows: grid.rows,
        ..Config::default()
    };
    let mut host = Terminal::new(size.clone());
    host.feed(image.as_bytes());
    let mut window = Terminal::new(size);
    window.feed(&host.snapshot_vt());
    let lines = window.screen_lines();
    assert_eq!(lines, host.screen_lines());
    assert_eq!(lines.join("\r\n"), image);
    lines
}

fn main() {
    let mut args = std::env::args().skip(1);
    match (args.next().as_deref(), args.next()) {
        (None, None) => println!("{}", TERMINAL.draw().join("\n")),
        (Some("--svg"), None) => svg(),
        _ => {
            eprintln!("Usage: phosphor [--svg]");
            std::process::exit(2);
        }
    }
}

fn svg() {
    println!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="490" viewBox="0 0 1200 490" role="img" aria-labelledby="title">
<title id="title">Vladimir Trufanov, full-stack engineer. An ASCII Q drawn in Rust.</title>
<defs>
<radialGradient id="light">
<stop stop-color="#231941"/><stop offset="1" stop-color="#08080c"/>
</radialGradient>
<linearGradient id="metal" x1="110" y1="60" x2="532" y2="360" gradientUnits="userSpaceOnUse">
<stop stop-color="#9d8eff"/><stop offset=".35" stop-color="#c3aaff"/><stop offset=".58" stop-color="#fbddf8"/><stop offset="1" stop-color="#ffb988"/>
</linearGradient>
<linearGradient id="silver" x1="0" y1="0" x2="1" y2="0">
<stop stop-color="#b19dd7"/><stop offset=".24" stop-color="#fff"/><stop offset=".56" stop-color="#d8c4f7"/><stop offset=".92" stop-color="#ffcead"/><stop offset="1" stop-color="#fff5ec"/>
</linearGradient>
<mask id="far" maskUnits="userSpaceOnUse" x="-260" y="-80" width="520" height="160">
<rect x="-260" y="-80" width="520" height="160" fill="white"/>
<circle r="163" fill="none" stroke="black" stroke-width="78"/>
</mask>
</defs>
<rect width="1200" height="490" fill="#08080c"/>
<ellipse cx="882" cy="238" rx="478" ry="338" fill="url(#light)"/>
<g transform="translate(4 17) scale(.935)">{}</g>
<g transform="translate(885 232) rotate(15)">
<path d="M-255 0A255 54 0 0 1 255 0" fill="none" mask="url(#far)" stroke="url(#silver)" stroke-width="2.1"/>
</g>
<style>
#compact {{display:none}}
@media (max-width: 525px) {{
    #compact {{display:inline}}
    #full {{display:none}}
}}
</style>"##,
        include_str!("../art/lettering.svg")
    );
    cells("full", &PROFILE);
    cells("compact", &COMPACT);
    // Both rails stop at the same diagonal gap as the ASCII ring.
    let rails = "M50.9 131.5A141 141 0 1 1 131.5 50.9 M85.6 166.2A187 187 0 1 1 166.2 85.6";
    println!(
        r##"<defs>
<radialGradient id="moon" cx="0.3" cy="0.2" r=".8">
<stop stop-color="#fff"/><stop offset=".32" stop-color="#e7dcff"/><stop offset=".65" stop-color="#937ab3"/><stop offset="1" stop-color="#3c325d"/>
</radialGradient>
</defs>
<g transform="translate(885 232)" fill="none" stroke-linecap="round">
<path d="{rails}" stroke="#100e1d" stroke-width="3.7" opacity=".86"/>
<path d="{rails}" stroke="url(#silver)" stroke-width="1.8" opacity=".84"/>
</g>
<g transform="translate(885 232) rotate(15)">
<path d="M-255 0A255 54 0 0 0 255 0" fill="none" stroke="url(#silver)" stroke-width="2.7"/>
<style>
@media (prefers-reduced-motion: no-preference) {{
  .satellite {{ animation: arrive 3.2s cubic-bezier(.25,.46,.25,1) both }}
}}
@keyframes arrive {{
  0% {{ transform: translate(30.22px,-30.67px) }}
  20% {{ transform: translate(17.41px,-24.92px) }}
  40% {{ transform: translate(7.87px,-18.90px) }}
  60% {{ transform: translate(1.74px,-12.68px) }}
  80% {{ transform: translate(-0.89px,-6.35px) }}
  100% {{ transform: translate(0,0) }}
}}
</style>
<circle class="satellite" cx="-254" cy="4.78" r="16" fill="url(#moon)" stroke="#cfc7f2"/>
</g>
</svg>"##
    );
}

// At phone widths the full grid would shrink each glyph below a pixel.
// Draw a second, coarser grid centred on the same point.
fn cells(id: &str, grid: &Grid) {
    let lines = grid.draw();
    let advance = grid.advance();
    let height = grid.line_height();
    let x = 885. - grid.width / 2.;
    let y = 232. - grid.height / 2.;
    println!(
        r#"<g id="{id}" transform="translate({x} {y})" font-family="Menlo, Consolas, monospace" font-size="{size:.3}" font-weight="bold" style="font-variant-ligatures:none" xml:space="preserve">"#,
        size = height * 1.22
    );
    for (row, line) in lines.iter().enumerate() {
        assert!(line.is_ascii() && !line.contains(['<', '>', '&']));
        if line.is_empty() {
            continue;
        }
        // Keep both sides of the Q on one baseline. Nonbreaking spaces
        // preserve the open counter even in viewers that collapse whitespace.
        let text = line.trim_start();
        let x = (line.len() - text.len()) as f64 * advance;
        let y = (row as f64 + 0.84) * height;
        let length = text.len() as f64 * advance;
        let text = text.replace(' ', "\u{a0}");
        println!(
            r#"<text fill="url(#metal)" x="{x:.2}" y="{y:.2}" textLength="{length:.2}" lengthAdjust="spacingAndGlyphs">{text}</text>"#
        );
    }
    println!("</g>");
}
