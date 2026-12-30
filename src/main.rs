mod desk;
use qtbar_term::{Config, Terminal};

const COLS: usize = 106;
const ROWS: usize = 46;

// A character cell is taller than it is wide. Sample at its centre.
fn frame() -> String {
    (0..ROWS)
        .map(|row| {
            let line: String = (0..COLS)
                .map(|col| {
                    let x = (col as f64 + 0.5 - COLS as f64 / 2.) * 0.077;
                    let y = (ROWS as f64 / 2. - row as f64 - 0.5) * 0.143;
                    desk::sample(x, y)
                })
                .collect();
            line.trim_end().to_owned()
        })
        .collect::<Vec<_>>()
        .join("\r\n")
}

// Replay the screen, exactly as if we had closed and reopened the window.
fn reattach(image: &str) -> Vec<String> {
    let size = Config {
        cols: COLS as u16,
        rows: ROWS as u16,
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
    let lines = reattach(&frame());
    match std::env::args().nth(1).as_deref() {
        None => println!("{}", lines.join("\n")),
        Some("--svg") => svg(&lines),
        _ => {
            eprintln!("Usage: phosphor [--svg]");
            std::process::exit(2);
        }
    }
}

// One colour per run of characters. No scripts, embedded fonts or external art.
fn svg(lines: &[String]) {
    // One byte per cell. Reject XML markup before emitting the text runs.
    assert!(
        lines
            .iter()
            .all(|line| line.is_ascii() && !line.contains(['<', '>', '&']))
    );
    println!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="374" viewBox="0 0 1200 374" role="img" aria-labelledby="name">
<title id="name">Vladimir Trufanov, full-stack engineer. An ASCII terminal rendered in Rust.</title>
<rect width="1200" height="374" fill="#101416"/>
<g fill="#f0f0ea" font-family="Menlo, Consolas, monospace" font-size="63" font-weight="700" letter-spacing="-2.5">
<text x="58" y="181">Vladimir Trufanov<tspan fill="#69ffc8">_</tspan></text>
</g>
<text x="60" y="241" font-family="Menlo, Consolas, monospace" font-size="30" fill="#c4d0cc">Full-stack engineer</text>
<g transform="translate(727 24)" font-family="Menlo, Consolas, monospace" font-size="7.35" font-weight="bold" style="font-variant-ligatures:none" xml:space="preserve">"##
    );
    for (row, line) in lines.iter().enumerate() {
        if line.is_empty() {
            continue;
        }
        let mut start = 0;
        print!("<text y=\"{}\">", 7 * row + 6);
        while start < line.len() {
            let color = ink(line.as_bytes()[start]);
            let count = line.as_bytes()[start..]
                .iter()
                .take_while(|&&b| ink(b) == color)
                .count();
            if let Some(color) = color {
                let text = &line[start..start + count];
                let x = start * 4;
                let length = count * 4;
                print!(
                    r#"<tspan fill="{color}" x="{x}" textLength="{length}" lengthAdjust="spacingAndGlyphs">{text}</tspan>"#
                );
            }
            start += count;
        }
        println!("</text>");
    }
    println!("</g>\n</svg>");
}

fn ink(byte: u8) -> Option<&'static str> {
    Some(match byte {
        b' ' => return None,
        b'@' => "#69ffc8",
        b'%' | b'#' | b'M' => "#f7f5e7",
        b'o' | b'x' | b'X' => "#c5c8c2",
        b'=' | b'-' | b'+' | b'*' => "#b6beb5",
        _ => "#819091",
    })
}
