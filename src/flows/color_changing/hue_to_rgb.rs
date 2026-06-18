// Wandelt einen Farbton (Hue, 0.0 bis 360.0 Grad) bei voller Saettigung und Helligkeit
// in RGB um. Wird benutzt, um den Regenbogen-Effekt ueber die Zeit wandern zu lassen:
// pro Frame wird der Hue-Wert leicht erhoeht, und alle Facetten verschieben sich
// gemeinsam durch das Farbspektrum.

use crate::models::geometry::RgbColor;

pub fn run(hue_degrees: f64) -> RgbColor {
    let normalized_hue = hue_degrees.rem_euclid(360.0);
    let sector = normalized_hue / 60.0;
    let sector_index = sector.floor() as u8;
    let fractional_part = sector - sector.floor();

    let ascending = fractional_part;
    let descending = 1.0 - fractional_part;

    let (red, green, blue) = match sector_index {
        0 => (1.0, ascending, 0.0),
        1 => (descending, 1.0, 0.0),
        2 => (0.0, 1.0, ascending),
        3 => (0.0, descending, 1.0),
        4 => (ascending, 0.0, 1.0),
        _ => (1.0, 0.0, descending),
    };

    RgbColor::new(to_byte(red), to_byte(green), to_byte(blue))
}

fn to_byte(channel_value: f64) -> u8 {
    (channel_value.clamp(0.0, 1.0) * 255.0).round() as u8
}
