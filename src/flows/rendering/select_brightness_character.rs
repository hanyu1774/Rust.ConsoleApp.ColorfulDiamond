// Waehlt anhand eines Helligkeitswerts (0.0 bis 1.0) das passende Zeichen aus der
// Helligkeitsskala aus.
//
// Hinweis (Flow Design): Diese Logik lag vorher als Methode
// BrightnessScale::character_for_brightness() im Model. Eine echte Berechnung
// (Mapping Helligkeitswert -> Index -> Zeichen) gehoert nicht in ein Model, daher
// wurde sie als eigenstaendiger Flow hierher verschoben.

use crate::models::brightness_scale::BrightnessScale;

pub fn run(scale: &BrightnessScale, brightness: f64) -> char {
    let last_index = scale.characters.len() - 1;
    let scaled_index = (brightness.clamp(0.0, 1.0) * last_index as f64).round() as usize;
    scale.characters[scaled_index.min(last_index)]
}
