//! Geometry that a component can place in a drawing surface.

use alloc::{collections::BTreeSet, string::String, vec::Vec};
use core::{fmt::Write as _, str::SplitAsciiWhitespace};

/// How the drawing occupies its available bounds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DrawingFit {
    /// Scale each axis to the corresponding surface dimension.
    Stretch,
    /// Center the drawing in a square within the surface.
    Contain,
}

/// A path command in the normalized drawing coordinate space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DrawingCommand {
    /// Begin a contour at this point.
    Move([f32; 2]),
    /// Continue the contour with a line to this point.
    Line([f32; 2]),
    /// Continue the contour with two control points and an endpoint.
    Cubic([f32; 2], [f32; 2], [f32; 2]),
    /// Close the current contour.
    Close,
}

/// A named mark in a drawing. A zero stroke width fills the contours.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawingMark {
    /// Stable identity within the surface.
    pub name: String,
    /// Red, green, blue and alpha in high to low bytes.
    pub color: u32,
    /// Stroke width as a fraction of the shorter drawing dimension.
    pub stroke_width: f32,
    /// Ordered commands for the contours.
    pub commands: Vec<DrawingCommand>,
}

/// The marks and size policy for one drawing surface.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawing {
    /// Size policy for these marks.
    pub fit: DrawingFit,
    /// Marks in paint order.
    pub marks: Vec<DrawingMark>,
}

impl Drawing {
    /// Check names, finite coordinates and contour order.
    pub fn is_valid(&self) -> bool {
        let mut names = BTreeSet::new();
        self.marks.iter().all(|mark| {
            let mut name = mark.name.bytes();
            name.next()
                .is_some_and(|ch| ch.is_ascii_alphabetic() || ch == b'_')
                && name.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, b'-' | b'_'))
                && names.insert(mark.name.as_str())
                && (0.0..=1.0).contains(&mark.stroke_width)
                && valid_contours(&mark.commands)
        })
    }

    /// Serialize the drawing as a template attribute. The wire writer uses a typed vector.
    ///
    /// # Panics
    /// Panics if a mark or drawing command fails to write to the output string.
    pub fn to_attribute(&self) -> String {
        let mut text = String::new();
        text.push_str(match self.fit {
            DrawingFit::Stretch => "stretch",
            DrawingFit::Contain => "contain",
        });
        for mark in &self.marks {
            write!(
                &mut text,
                "\n{} {:08x} {}",
                mark.name, mark.color, mark.stroke_width
            )
            .expect("Write to a string");
            for command in &mark.commands {
                match command {
                    DrawingCommand::Move([x, y]) => write!(&mut text, " M {x} {y}"),
                    DrawingCommand::Line([x, y]) => write!(&mut text, " L {x} {y}"),
                    DrawingCommand::Cubic([x1, y1], [x2, y2], [x, y]) => {
                        write!(&mut text, " C {x1} {y1} {x2} {y2} {x} {y}")
                    }
                    DrawingCommand::Close => write!(&mut text, " Z"),
                }
                .expect("Write to a string");
            }
        }
        text
    }

    /// Read a drawing attribute. Reject malformed marks and coordinates.
    pub fn from_attribute(value: &str) -> Option<Self> {
        let mut lines = value.lines();
        let fit = match lines.next()? {
            "stretch" => DrawingFit::Stretch,
            "contain" => DrawingFit::Contain,
            _ => return None,
        };
        let marks = lines.map(parse_mark).collect::<Option<Vec<_>>>()?;
        let drawing = Self { fit, marks };
        drawing.is_valid().then_some(drawing)
    }
}

fn valid_contours(commands: &[DrawingCommand]) -> bool {
    let mut open = false;
    let mut segment = false;
    let valid_point = |point: &[f32; 2]| point.iter().all(|n| (0.0..=1.0).contains(n));
    for command in commands {
        match command {
            DrawingCommand::Move(point) if valid_point(point) => open = true,
            DrawingCommand::Line(point) if open && valid_point(point) => segment = true,
            DrawingCommand::Cubic(first, second, end)
                if open && valid_point(first) && valid_point(second) && valid_point(end) =>
            {
                segment = true;
            }
            DrawingCommand::Close if open => open = false,
            _ => return false,
        }
    }
    segment
}

fn parse_mark(line: &str) -> Option<DrawingMark> {
    let mut words = line.split_ascii_whitespace();
    let name = String::from(words.next()?);
    let color = u32::from_str_radix(words.next()?, 16).ok()?;
    let stroke_width = words.next()?.parse().ok()?;
    let mut commands = Vec::new();
    while let Some(command) = words.next() {
        commands.push(match command {
            "M" => DrawingCommand::Move(parse_point(&mut words)?),
            "L" => DrawingCommand::Line(parse_point(&mut words)?),
            "C" => DrawingCommand::Cubic(
                parse_point(&mut words)?,
                parse_point(&mut words)?,
                parse_point(&mut words)?,
            ),
            "Z" => DrawingCommand::Close,
            _ => return None,
        });
    }
    Some(DrawingMark {
        name,
        color,
        stroke_width,
        commands,
    })
}

fn parse_point(words: &mut SplitAsciiWhitespace<'_>) -> Option<[f32; 2]> {
    Some([words.next()?.parse().ok()?, words.next()?.parse().ok()?])
}
