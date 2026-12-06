//! The game's paints (colours and gradients) as tiny-skia shaders.

use game_render::canvas::{ColourStop, GradientShape};
use game_render::{Gradient, Paint, Rgba};
use tiny_skia::{
    Color, GradientStop, LinearGradient, Point, RadialGradient, Shader, SpreadMode, Transform,
};

/// The shader for `paint`, with every colour's opacity multiplied by `global_alpha`;
/// `None` if it draws nothing (a gradient without stops, say).
pub fn shader(paint: &Paint, global_alpha: f32) -> Option<Shader<'static>> {
    match paint {
        Paint::Colour(colour) => Some(Shader::SolidColor(colour_of(*colour, global_alpha))),
        Paint::Gradient(gradient) => gradient_shader(gradient, global_alpha),
    }
}

/// A colour in tiny-skia's terms, made more transparent by `global_alpha`.
pub fn colour_of(colour: Rgba, global_alpha: f32) -> Color {
    let rgb = colour.rgb;
    let alpha = (colour.alpha.clamp(0.0, 1.0) as f32) * global_alpha;
    let mut colour = Color::from_rgba8(rgb.r, rgb.g, rgb.b, u8::MAX);
    colour.set_alpha(alpha);
    colour
}

/// Gradients are given in the coordinates current when they are used; the
/// drawing transforms them along with the path.
fn gradient_shader(gradient: &Gradient, global_alpha: f32) -> Option<Shader<'static>> {
    let stops: Vec<GradientStop> = gradient
        .stops
        .iter()
        .map(|&ColourStop { offset, colour }| {
            GradientStop::new(
                offset.clamp(0.0, 1.0) as f32,
                colour_of(colour, global_alpha),
            )
        })
        .collect();
    match gradient.shape {
        GradientShape::Linear { x0, y0, x1, y1 } => LinearGradient::new(
            point(x0, y0),
            point(x1, y1),
            stops,
            SpreadMode::Pad,
            Transform::identity(),
        ),
        GradientShape::Radial {
            x0,
            y0,
            r0,
            x1,
            y1,
            r1,
        } => RadialGradient::new(
            point(x0, y0),
            r0 as f32,
            point(x1, y1),
            r1 as f32,
            stops,
            SpreadMode::Pad,
            Transform::identity(),
        ),
    }
}

fn point(x: f64, y: f64) -> Point {
    Point::from_xy(x as f32, y as f32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use game_core::Rgb;

    #[test]
    fn global_alpha_makes_colours_transparent() {
        let colour = colour_of(Rgba::new(Rgb::hex("#ff8000"), 0.5), 0.5);
        assert_eq!(colour.alpha(), 0.25);
        assert_eq!(colour.red(), 1.0);
        assert!((colour.green() - 128.0 / 255.0).abs() < 1e-6);
    }

    #[test]
    fn gradients_without_stops_draw_nothing() {
        assert!(shader(&Gradient::linear(0.0, 0.0, 10.0, 0.0).into(), 1.0).is_none());
        let one_stop = Gradient::radial(0.0, 0.0, 5.0).stop(0.0, Rgb::hex("#123456"));
        assert!(matches!(
            shader(&one_stop.into(), 1.0),
            Some(Shader::SolidColor(_))
        ));
    }

    #[test]
    fn gradients_become_shaders() {
        let gradient = Gradient::radial(0.0, 0.0, 5.0)
            .stop(0.0, Rgb::hex("#000000"))
            .stop(1.0, Rgb::hex("#ffffff"));
        assert!(matches!(
            shader(&gradient.into(), 1.0),
            Some(Shader::RadialGradient(_))
        ));
    }
}
