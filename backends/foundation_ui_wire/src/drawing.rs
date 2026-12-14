//! Convert a drawing to and from its generated wire data.

use alloc::vec::Vec;

pub use foundation_ui_traits::drawing::{Drawing, DrawingCommand, DrawingFit, DrawingMark};

use crate::{DrawingCommandT, DrawingMarkT, DrawingValueT, DrawingVerb};

/// Pack application geometry in the drawing property type.
#[must_use]
pub fn pack_drawing(drawing: Drawing) -> DrawingValueT {
    DrawingValueT {
        fit: match drawing.fit {
            DrawingFit::Stretch => crate::DrawingFit::Stretch,
            DrawingFit::Contain => crate::DrawingFit::Contain,
        },
        marks: Some(
            drawing
                .marks
                .into_iter()
                .map(|mark| DrawingMarkT {
                    name: Some(mark.name),
                    color: mark.color,
                    stroke_width: mark.stroke_width,
                    commands: Some(mark.commands.into_iter().map(pack_command).collect()),
                })
                .collect(),
        ),
    }
}

/// Validate drawing geometry before use by a renderer.
#[must_use]
pub fn unpack_drawing(value: &DrawingValueT) -> Option<Drawing> {
    let fit = match value.fit {
        crate::DrawingFit::Stretch => DrawingFit::Stretch,
        crate::DrawingFit::Contain => DrawingFit::Contain,
        _ => return None,
    };
    let marks = value
        .marks
        .as_deref()
        .unwrap_or_default()
        .iter()
        .map(|mark| {
            Some(DrawingMark {
                name: mark.name.clone()?,
                color: mark.color,
                stroke_width: mark.stroke_width,
                commands: mark
                    .commands
                    .as_ref()?
                    .iter()
                    .map(unpack_command)
                    .collect::<Option<Vec<_>>>()?,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let drawing = Drawing { fit, marks };
    drawing.is_valid().then_some(drawing)
}

fn pack_command(command: DrawingCommand) -> DrawingCommandT {
    let zero = [0.0; 2];
    let (verb, [x, y], [control_x, control_y], [next_control_x, next_control_y]) = match command {
        DrawingCommand::Move(to) => (DrawingVerb::Move, to, zero, zero),
        DrawingCommand::Line(to) => (DrawingVerb::Line, to, zero, zero),
        DrawingCommand::Cubic(first, second, to) => (DrawingVerb::Cubic, to, first, second),
        DrawingCommand::Close => (DrawingVerb::Close, zero, zero, zero),
    };
    DrawingCommandT {
        verb,
        x,
        y,
        control_x,
        control_y,
        next_control_x,
        next_control_y,
    }
}

fn unpack_command(command: &DrawingCommandT) -> Option<DrawingCommand> {
    let to = [command.x, command.y];
    Some(match command.verb {
        DrawingVerb::Move => DrawingCommand::Move(to),
        DrawingVerb::Line => DrawingCommand::Line(to),
        DrawingVerb::Cubic => DrawingCommand::Cubic(
            [command.control_x, command.control_y],
            [command.next_control_x, command.next_control_y],
            to,
        ),
        DrawingVerb::Close => DrawingCommand::Close,
        _ => return None,
    })
}
