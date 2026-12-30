//! Run `cargo run --locked` in a 106 × 46 terminal. Add `-- --svg` for the profile.
mod desk;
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

    // Keep the inks separate. Only ASCII goes into the terminal snapshot.
    fn draw(&self) -> Picture {
        let mut ink = Vec::new();
        let mut lines = Vec::new();
        for row in 0..self.rows {
            let y = self.height / 2. - (f64::from(row) + 0.5) * self.line_height();
            let (line, colors): (String, Vec<_>) = (0..self.cols)
                .map(|col| {
                    let x = (f64::from(col) + 0.5) * self.advance() - self.width / 2.;
                    orbit::sample(x, y)
                })
                .unzip();
            lines.push(line.trim_end().to_owned());
            ink.push(colors);
        }
        let lines = reattach(&lines.join("\r\n"), self);
        Picture { lines, ink }
    }
}

struct Picture {
    lines: Vec<String>,
    ink: Vec<Vec<&'static str>>,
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
        (None, None) => println!("{}", TERMINAL.draw().lines.join("\n")),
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
<title id="title">Vladimir Trufanov, full-stack engineer. A tiny computer inside a Q, drawn in Rust.</title>
<defs>
<radialGradient id="light">
<stop stop-color="#231941"/><stop offset="1" stop-color="#08080c"/>
</radialGradient>
<linearGradient id="metal" x1="110" y1="60" x2="532" y2="360" gradientUnits="userSpaceOnUse">
<stop stop-color="#9d8eff"/><stop offset=".35" stop-color="#c3aaff"/><stop offset=".58" stop-color="#fbddf8"/><stop offset="1" stop-color="#ffb988"/>
</linearGradient>
</defs>
<rect width="1200" height="490" fill="#08080c"/>
<ellipse cx="882" cy="238" rx="478" ry="338" fill="url(#light)"/>
<g transform="translate(4 17) scale(.935)">{}</g>
<g transform="translate(885 234) rotate(13)">
<path d="M-282 0A282 114 0 0 1 282 0" fill="none" stroke-dasharray="134 375 147" stroke="#c7afe2" stroke-width="2.1"/>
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
    println!(
        r##"<defs>
<radialGradient id="moon" cx="0.3" cy="0.2" r=".8">
<stop stop-color="#fff"/><stop offset=".32" stop-color="#e7dcff"/><stop offset=".65" stop-color="#937ab3"/><stop offset="1" stop-color="#3c325d"/>
</radialGradient>
</defs>
<g transform="translate(885 234) rotate(13)">
<path d="M-282 0A282 114 0 0 0 282 0" fill="none" stroke="#dbcaff" stroke-width="2.4"/>
<style>
@media (prefers-reduced-motion: no-preference) {{
  .satellite {{ animation: arrive 3.2s cubic-bezier(.25,.46,.25,1) both }}
}}
@keyframes arrive {{
  0% {{ transform: translate(55.4px,-78px) }}
  20% {{ transform: translate(32.9px,-63.8px) }}
  40% {{ transform: translate(15.9px,-48.5px) }}
  60% {{ transform: translate(4.7px,-32.3px) }}
  80% {{ transform: translate(-.5px,-15.6px) }}
  100% {{ transform: translate(0,0) }}
}}
</style>
<circle class="satellite" cx="-281" cy="9.6" r="15" fill="url(#moon)" stroke="#cfc7f2"/>
</g>
</svg>"##
    );
}

// At phone widths the full grid would shrink each glyph below a pixel.
// Draw a second, coarser grid centred on the same point.
fn cells(id: &str, grid: &Grid) {
    let Picture { lines, ink } = grid.draw();
    let advance = grid.advance();
    let height = grid.line_height();
    let x = 885. - grid.width / 2.;
    let y = 234. - grid.height / 2.;
    println!(
        r#"<g id="{id}" transform="translate({x} {y})" font-family="Menlo, Consolas, monospace" font-size="{size:.3}" font-weight="bold" style="font-variant-ligatures:none" xml:space="preserve">"#,
        size = height * 1.14
    );
    for (row, line) in lines.iter().enumerate() {
        assert!(line.is_ascii() && !line.contains(['<', '>', '&']));
        if line.is_empty() {
            continue;
        }
        let mut start = 0;
        let y = (row as f64 + 0.84) * height;
        print!(r#"<text y="{y:.2}">"#);
        while start < line.len() {
            if line.as_bytes()[start] == b' ' {
                start += 1;
                continue;
            }
            let fill = ink[row][start];
            let mut end = start + 1;
            while end < line.len() && ink[row][end] == fill {
                end += 1;
            }
            let text = line[start..end].trim_end();
            let x = start as f64 * advance;
            let length = text.len() as f64 * advance;
            // Some SVG renderers collapse spaces and close the gap in the Q.
            let text = text.replace(' ', "&#160;");
            print!(
                r#"<tspan fill="{fill}" x="{x:.2}" textLength="{length:.2}" lengthAdjust="spacingAndGlyphs">{text}</tspan>"#
            );
            start = end;
        }
        println!("</text>");
    }
    println!("</g>");
}
