//! The README's screenshot: the screen drawn on this repository, written to a PNG.
//!
//! A tool of its own, not a shipped command: `mask screenshot` runs it when the screen has
//! changed enough to be shown again. The screen is drawn into ratatui's test backend at 200 by
//! 50 cells, and the cells are painted into an image with `JetBrains Mono` — the two faces under
//! `assets/fonts`, with their licence beside them — plus the two shapes the font has no glyph
//! for, the done tick `✔` and the header's `✅` box.
//!
//! ```sh
//! cargo run --release -p lazytodo-screenshot [output.png]
//! ```
//!
//! The folder the screen opens on is the repository itself, and the output defaults to its
//! `docs/assets/screenshot.png`.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::many_single_char_names,
    clippy::similar_names,
    clippy::too_many_lines
)]

use std::error::Error;
use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};
use std::time::Duration;

use ab_glyph::{point, Font, FontRef, Glyph, PxScale, ScaleFont};
use lazytodo_lib::host::NativeHost;
use lazytodo_lib::App;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::style::{Color, Modifier};
use ratatui::Terminal;
use unicode_width::UnicodeWidthStr;

const REGULAR: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf");
const BOLD: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Bold.ttf");

/// The screen a wide monitor holds: 200 cells across so the files panel has the room to name its
/// six tabs, and 50 rows of the repository's own `TODOs.md`. Each cell is 12 by 26 pixels, the
/// size a terminal gives one glyph of `JetBrains Mono` at a 20 pixel em.
const COLS: u16 = 200;
const ROWS: u16 = 50;
const CELL_WIDTH: u32 = 12;
const CELL_HEIGHT: u32 = 26;
// `ab_glyph` scales by the font's ascent plus descent, 1020 + 300 = 1320 of its 1000-unit em,
// so a 20 px em is 26.4; `JetBrains Mono` is 600/1000 wide, so 20 px of em advances 12 px — one
// cell — and 26 px of row is 1.3 em, the face's own line height.
const FONT_HEIGHT: f32 = 26.4;

/// A dark terminal: the background and the colours the screen asks for by name. The screen's own
/// RGB values — the four priorities, the five message kinds, the selection — are used as written.
const BACKGROUND: [u8; 3] = [30, 30, 30];
const FOREGROUND: [u8; 3] = [210, 210, 210];
const BLACK: [u8; 3] = [30, 30, 30];
const RED: [u8; 3] = [224, 108, 117];
const GREEN: [u8; 3] = [79, 175, 50];
const YELLOW: [u8; 3] = [229, 192, 123];
const BLUE: [u8; 3] = [97, 175, 239];
const MAGENTA: [u8; 3] = [198, 120, 221];
const CYAN: [u8; 3] = [73, 163, 176];
const GRAY: [u8; 3] = [140, 140, 140];
const WHITE: [u8; 3] = [210, 210, 210];

fn main() -> Result<(), Box<dyn Error>> {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .ok_or("the crate is not inside the repository")?;
    let out: PathBuf = std::env::args()
        .nth(1)
        .map_or_else(|| repo.join("docs/assets/screenshot.png"), PathBuf::from);

    let mut app = App::open(Box::new(NativeHost), repo)?;
    while app.reading() {
        app.take_reports();
        std::thread::sleep(Duration::from_millis(5));
    }
    app.take_reports();

    let mut terminal = Terminal::new(TestBackend::new(COLS, ROWS))?;
    terminal.draw(|frame| lazytodo_lib::draw(frame, &app))?;
    let buffer = terminal.backend().buffer().clone();

    let faces = Faces {
        regular: FontRef::try_from_slice(REGULAR)?,
        bold: FontRef::try_from_slice(BOLD)?,
    };
    let image = render(&buffer, &faces);

    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent)?;
    }
    write_png(&out, &image)?;
    println!("{}: {COLS} x {ROWS} cells", out.display());
    Ok(())
}

/// A canvas of RGB pixels, one row after another.
struct Image {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl Image {
    fn new(width: u32, height: u32) -> Self {
        let mut pixels = Vec::with_capacity((width * height * 3) as usize);
        for _ in 0..width * height {
            pixels.extend_from_slice(&BACKGROUND);
        }
        Self {
            width,
            height,
            pixels,
        }
    }

    fn pixel(&mut self, x: i32, y: i32) -> Option<&mut [u8]> {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return None;
        }
        let at = ((y as u32 * self.width + x as u32) * 3) as usize;
        Some(&mut self.pixels[at..at + 3])
    }

    fn fill(&mut self, x: u32, y: u32, width: u32, height: u32, colour: [u8; 3]) {
        for py in y..y + height {
            for px in x..x + width {
                if let Some(pixel) = self.pixel(px as i32, py as i32) {
                    pixel.copy_from_slice(&colour);
                }
            }
        }
    }

    fn blend(&mut self, x: i32, y: i32, colour: [u8; 3], alpha: f32) {
        let a = alpha.clamp(0.0, 1.0);
        if let Some(pixel) = self.pixel(x, y) {
            for (channel, over) in pixel.iter_mut().zip(colour) {
                let under = f32::from(*channel);
                *channel = (under * (1.0 - a) + f32::from(over) * a).round() as u8;
            }
        }
    }
}

/// The two faces of the font: regular for a cell that is not bold, bold for one that is.
struct Faces {
    regular: FontRef<'static>,
    bold: FontRef<'static>,
}

fn render(buffer: &Buffer, faces: &Faces) -> Image {
    let mut image = Image::new(u32::from(COLS) * CELL_WIDTH, u32::from(ROWS) * CELL_HEIGHT);
    for y in 0..ROWS {
        let mut x = 0;
        while x < COLS {
            let cell = &buffer[(x, y)];
            let symbol = cell.symbol();
            // a wide glyph, the ✅ box, owns its neighbour's cell too
            let cells: u16 = if UnicodeWidthStr::width(symbol) > 1 {
                2
            } else {
                1
            };
            let left = resolve(cell.fg, FOREGROUND);
            let right = resolve(cell.bg, BACKGROUND);
            let (fg, bg) = if cell.modifier.contains(Modifier::REVERSED) {
                (right, left)
            } else {
                (left, right)
            };
            let fg = if cell.modifier.contains(Modifier::DIM) {
                mix(bg, fg, 0.5)
            } else {
                fg
            };
            let px = u32::from(x) * CELL_WIDTH;
            let py = u32::from(y) * CELL_HEIGHT;
            image.fill(px, py, CELL_WIDTH * u32::from(cells), CELL_HEIGHT, bg);
            if let Some(ch) = symbol.chars().next().filter(|ch| !ch.is_whitespace()) {
                match ch {
                    '✅' => boxed_tick(&mut image, px, py),
                    '✔' => tick(&mut image, px, py, fg),
                    '─' | '│' | '╭' | '╮' | '╰' | '╯' | '╷' | '▐' => {
                        rule(&mut image, ch, px, py, fg);
                    }
                    _ => glyph(
                        &mut image,
                        faces,
                        cell.modifier.contains(Modifier::BOLD),
                        ch,
                        (px, py),
                        fg,
                    ),
                }
            }
            x += cells;
        }
    }
    image
}

/// One glyph of the face, in its cell: the em box centred in the row, the advance the cell's
/// width. A character the face has no shape for is said on stderr and left blank.
fn glyph(
    image: &mut Image,
    faces: &Faces,
    is_bold: bool,
    ch: char,
    (px, py): (u32, u32),
    fg: [u8; 3],
) {
    let face = if is_bold { &faces.bold } else { &faces.regular };
    let scale = PxScale::from(FONT_HEIGHT);
    let scaled = face.as_scaled(scale);
    let ascent = scaled.ascent();
    let line = ascent - scaled.descent();
    let baseline = py as f32 + (CELL_HEIGHT as f32 - line) / 2.0 + ascent;
    let id = face.glyph_id(ch);
    if id.0 == 0 {
        eprintln!(
            "screenshot: the face has no glyph for {ch:?} (U+{:04X})",
            u32::from(ch)
        );
        return;
    }
    let glyph = Glyph {
        id,
        scale,
        position: point(px as f32, baseline),
    };
    let Some(outlined) = face.outline_glyph(glyph) else {
        return;
    };
    let bounds = outlined.px_bounds();
    outlined.draw(|gx, gy, coverage| {
        image.blend(
            bounds.min.x as i32 + gx as i32,
            bounds.min.y as i32 + gy as i32,
            fg,
            coverage,
        );
    });
}

// ---- the border's own strokes, drawn to the cell's edges ---------------------------------

/// A box-drawing or block glyph drawn by hand: the face's glyphs leave a gap between one row and
/// the next, and a border that is not continuous is a border a person takes for a dotted line.
/// Each stroke runs from edge to edge of the cell, so neighbours meet with nothing between them.
fn rule(image: &mut Image, ch: char, px: u32, py: u32, fg: [u8; 3]) {
    let (x, y) = (px as f32, py as f32);
    let (w, h) = (CELL_WIDTH as f32, CELL_HEIGHT as f32);
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    let radius = 0.9;
    match ch {
        '─' => stroke_segment(image, (x, cy), (x + w, cy), radius, fg),
        '│' => stroke_segment(image, (cx, y), (cx, y + h), radius, fg),
        '╷' => stroke_segment(image, (cx, cy), (cx, y + h), radius, fg),
        '▐' => image.fill(px + CELL_WIDTH / 2, py, CELL_WIDTH / 2, CELL_HEIGHT, fg),
        corner => {
            let r = 4.0;
            let (sx, sy, horizontal, vertical) = match corner {
                '╭' => (1.0, 1.0, (cx + r, x + w), (cx, cy + r, y + h)),
                '╮' => (-1.0, 1.0, (x, cx - r), (cx, cy + r, y + h)),
                '╰' => (1.0, -1.0, (cx + r, x + w), (cx, y, cy - r)),
                _ => (-1.0, -1.0, (x, cx - r), (cx, y, cy - r)),
            };
            // the straight part runs to the far edge, the arc quarter joins it to the upright
            stroke_segment(image, (horizontal.0, cy), (horizontal.1, cy), radius, fg);
            stroke_segment(image, (cx, vertical.0), (cx, vertical.1), radius, fg);
            let centre = (cx + sx * r, cy + sy * r);
            let steps = 6;
            let mut from = (cx, cy + sy * r);
            for step in 1..=steps {
                let t = std::f32::consts::FRAC_PI_2 * step as f32 / steps as f32;
                let (sin, cos) = t.sin_cos();
                let to = (centre.0 - sx * r * cos, centre.1 - sy * r * sin);
                stroke_segment(image, from, to, radius, fg);
                from = to;
            }
        }
    }
}

// ---- the two shapes the face has no glyph for -------------------------------------------

/// The `✔` of a done box and of the strip: a check in the cell's own colour.
fn tick(image: &mut Image, px: u32, py: u32, fg: [u8; 3]) {
    let (x, y) = (px as f32, py as f32);
    let (w, h) = (CELL_WIDTH as f32, CELL_HEIGHT as f32);
    let radius = w * 0.115;
    stroke_segment(
        image,
        (x + w * 0.17, y + h * 0.52),
        (x + w * 0.42, y + h * 0.75),
        radius,
        fg,
    );
    stroke_segment(
        image,
        (x + w * 0.42, y + h * 0.75),
        (x + w * 0.85, y + h * 0.25),
        radius,
        fg,
    );
}

/// The `✅` the header opens with: a green box holding a white tick, across its two cells.
fn boxed_tick(image: &mut Image, px: u32, py: u32) {
    let centre = (CELL_WIDTH as f32, CELL_HEIGHT as f32 / 2.0);
    let half = 11.0;
    let corner = 5.0;
    for iy in 0..CELL_HEIGHT {
        for ix in 0..CELL_WIDTH * 2 {
            let dx = ((ix as f32 + 0.5) - centre.0).abs() - (half - corner);
            let dy = ((iy as f32 + 0.5) - centre.1).abs() - (half - corner);
            let outside = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt();
            let inside = dx.max(dy).min(0.0);
            let alpha = 0.5 - (outside + inside - corner);
            if alpha > 0.0 {
                image.blend(px as i32 + ix as i32, py as i32 + iy as i32, GREEN, alpha);
            }
        }
    }
    let (cx, cy) = (px as f32 + centre.0, py as f32 + centre.1);
    let radius = 1.7;
    stroke_segment(
        image,
        (cx - 5.0, cy + 0.6),
        (cx - 1.2, cy + 4.2),
        radius,
        WHITE,
    );
    stroke_segment(
        image,
        (cx - 1.2, cy + 4.2),
        (cx + 5.8, cy - 4.4),
        radius,
        WHITE,
    );
}

/// A line of the given half-thickness, antialiased: the two shapes above are strokes.
fn stroke_segment(image: &mut Image, a: (f32, f32), b: (f32, f32), radius: f32, colour: [u8; 3]) {
    let left = (a.0.min(b.0) - radius - 1.0).floor() as i32;
    let right = (a.0.max(b.0) + radius + 1.0).ceil() as i32;
    let top = (a.1.min(b.1) - radius - 1.0).floor() as i32;
    let bottom = (a.1.max(b.1) + radius + 1.0).ceil() as i32;
    for y in top..=bottom {
        for x in left..=right {
            let distance = distance_to_segment(x as f32 + 0.5, y as f32 + 0.5, a, b);
            let alpha = radius + 0.5 - distance;
            if alpha > 0.0 {
                image.blend(x, y, colour, alpha);
            }
        }
    }
}

fn distance_to_segment(x: f32, y: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length = dx * dx + dy * dy;
    let t = if length == 0.0 {
        0.0
    } else {
        (((x - a.0) * dx + (y - a.1) * dy) / length).clamp(0.0, 1.0)
    };
    let (cx, cy) = (a.0 + t * dx, a.1 + t * dy);
    ((x - cx).powi(2) + (y - cy).powi(2)).sqrt()
}

// ---- colour and the file ----------------------------------------------------------------

fn mix(under: [u8; 3], over: [u8; 3], amount: f32) -> [u8; 3] {
    let blend = |a: u8, b: u8| -> u8 {
        (f32::from(a) * (1.0 - amount) + f32::from(b) * amount).round() as u8
    };
    [
        blend(under[0], over[0]),
        blend(under[1], over[1]),
        blend(under[2], over[2]),
    ]
}

/// The screen's colour as RGB: the theme's for a named colour, the screen's own for an RGB one.
/// `default` is what `Reset` means where it is asked — the foreground or the background.
fn resolve(colour: Color, default: [u8; 3]) -> [u8; 3] {
    match colour {
        Color::Reset => default,
        Color::Black => BLACK,
        Color::Red => RED,
        Color::Green => GREEN,
        Color::Yellow => YELLOW,
        Color::Blue => BLUE,
        Color::Magenta => MAGENTA,
        Color::Cyan => CYAN,
        Color::Gray => GRAY,
        Color::DarkGray => mix(BACKGROUND, FOREGROUND, 0.35),
        Color::LightRed => mix(RED, WHITE, 0.35),
        Color::LightGreen => mix(GREEN, WHITE, 0.35),
        Color::LightYellow => mix(YELLOW, WHITE, 0.35),
        Color::LightBlue => mix(BLUE, WHITE, 0.35),
        Color::LightMagenta => mix(MAGENTA, WHITE, 0.35),
        Color::LightCyan => mix(CYAN, WHITE, 0.35),
        Color::White => WHITE,
        Color::Rgb(r, g, b) => [r, g, b],
        Color::Indexed(n) => indexed(n),
    }
}

/// The 256-colour table: the theme's eight colours and their brighter eight, the 6 x 6 x 6 cube,
/// and the greys at the end.
fn indexed(n: u8) -> [u8; 3] {
    match n {
        0 => BLACK,
        1 => RED,
        2 => GREEN,
        3 => YELLOW,
        4 => BLUE,
        5 => MAGENTA,
        6 => CYAN,
        7 => GRAY,
        8 => mix(BACKGROUND, FOREGROUND, 0.35),
        9 => mix(RED, WHITE, 0.35),
        10 => mix(GREEN, WHITE, 0.35),
        11 => mix(YELLOW, WHITE, 0.35),
        12 => mix(BLUE, WHITE, 0.35),
        13 => mix(MAGENTA, WHITE, 0.35),
        14 => mix(CYAN, WHITE, 0.35),
        15 => WHITE,
        16..=231 => {
            let n = u32::from(n) - 16;
            let channel = |step: u32| -> u8 { (step * 51) as u8 };
            [channel(n / 36), channel((n / 6) % 6), channel(n % 6)]
        }
        n => {
            let level = (u32::from(n) - 232) * 10 + 8;
            [level as u8, level as u8, level as u8]
        }
    }
}
fn write_png(path: &Path, image: &Image) -> Result<(), Box<dyn Error>> {
    let file = BufWriter::new(File::create(path)?);
    let mut encoder = png::Encoder::new(file, image.width, image.height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Best);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&image.pixels)?;
    Ok(())
}
