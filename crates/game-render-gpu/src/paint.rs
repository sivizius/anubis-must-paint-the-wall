//! The game's paints (colours and gradients) as vello brushes.

use game_render::canvas::{ColourStop, GradientShape};
use game_render::{Gradient, Paint, Rgba};
use vello::peniko::{self, Brush, Color, ColorStop, InterpolationAlphaSpace};

/// The brush for `paint`, with every colour's opacity multiplied by `global_alpha`;
/// `None` if it draws nothing (a gradient without stops, say).
pub fn brush(paint: &Paint, global_alpha: f32) -> Option<Brush> {
    match paint {
        Paint::Colour(colour) => Some(Brush::Solid(colour_of(*colour, global_alpha))),
        Paint::Gradient(gradient) => gradient_brush(gradient, global_alpha),
    }
}

/// A colour in vello's terms, made more transparent by `global_alpha`.
pub fn colour_of(colour: Rgba, global_alpha: f32) -> Color {
    let rgb = colour.rgb;
    let alpha = (colour.alpha.clamp(0.0, 1.0) as f32) * global_alpha;
    Color::from_rgb8(rgb.r, rgb.g, rgb.b).with_alpha(alpha)
}

/// Gradients are given in the coordinates current when they are used; the
/// drawing transforms them along with the path.
fn gradient_brush(gradient: &Gradient, global_alpha: f32) -> Option<Brush> {
    let stops: Vec<ColorStop> = gradient
        .stops
        .iter()
        .map(|&ColourStop { offset, colour }| {
            ColorStop::from((
                offset.clamp(0.0, 1.0) as f32,
                colour_of(colour, global_alpha),
            ))
        })
        .collect();
    match stops.as_slice() {
        [] => return None,
        // One stop paints in its colour, like the browser and tiny-skia.
        [only] => return Some(Brush::Solid(only.color.to_alpha_color())),
        _ => {}
    }
    let kind = match gradient.shape {
        GradientShape::Linear { x0, y0, x1, y1 } => {
            if x0 == x1 && y0 == y1 {
                return None; // the browser paints nothing
            }
            peniko::Gradient::new_linear((x0, y0), (x1, y1))
        }
        GradientShape::Radial {
            x0,
            y0,
            r0,
            x1,
            y1,
            r1,
        } => peniko::Gradient::new_two_point_radial((x0, y0), r0 as f32, (x1, y1), r1 as f32),
    };
    let gradient = peniko::Gradient {
        // As the browser's canvas does it.
        interpolation_alpha_space: InterpolationAlphaSpace::Unpremultiplied,
        ..kind
    };
    Some(Brush::Gradient(gradient.with_stops(stops.as_slice())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use game_core::Rgb;

    const RED: Rgb = Rgb { r: 255, g: 0, b: 0 };

    #[test]
    fn colours_take_the_global_alpha() {
        let colour = colour_of(Rgba::new(RED, 0.5), 0.5);
        assert_eq!(colour.to_rgba8().to_u8_array(), [255, 0, 0, 64]);
        assert_eq!(colour_of(Rgba::new(RED, 7.0), 1.0).components[3], 1.0);
    }

    #[test]
    fn gradients_need_stops_and_a_direction() {
        let empty = Gradient::linear(0.0, 0.0, 10.0, 0.0);
        assert!(brush(&empty.clone().into(), 1.0).is_none());
        let single = empty.clone().stop(0.5, RED);
        assert!(matches!(brush(&single.into(), 1.0), Some(Brush::Solid(_))));
        let flat = Gradient::linear(1.0, 1.0, 1.0, 1.0)
            .stop(0.0, RED)
            .stop(1.0, RED);
        assert!(brush(&flat.into(), 1.0).is_none());
    }

    #[test]
    fn radial_gradients_keep_both_circles() {
        let glow = Gradient::radial(5.0, 5.0, 10.0)
            .stop(0.0, Rgba::new(RED, 1.0))
            .stop(1.0, Rgba::new(RED, 0.0));
        let Some(Brush::Gradient(gradient)) = brush(&glow.into(), 0.5) else {
            panic!("a gradient");
        };
        assert_eq!(gradient.stops.len(), 2);
        assert_eq!(gradient.stops[0].color.components[3], 0.5);
        assert!(matches!(gradient.kind, peniko::GradientKind::Radial(_)));
    }
}
