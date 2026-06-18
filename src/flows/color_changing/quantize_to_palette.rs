// Quantisiert eine RGB-Farbe auf 15-Bit-Farbtiefe (5 Bit pro Kanal, also 32 Stufen
// je Rot/Gruen/Blau), angelehnt an die Farbdarstellung des SNES (BGR555-Format).
// Das 16. Bit war beim SNES oft ein ungenutztes Vorzeichen-/Prioritaets-Bit, daher
// spricht man umgangssprachlich von "15-Bit-Farbe", obwohl 16 Bit gespeichert wurden.
//
// Vorgehen: Wert von 8 Bit (0-255) auf 5 Bit (0-31) herunterrechnen, und fuer die
// Terminal-Ausgabe wieder auf 8 Bit hochrechnen, damit der "Retro-Banding"-Effekt
// sichtbar wird, aber die ANSI-True-Color-Ausgabe (24-Bit) weiterhin nutzbar bleibt.

use crate::models::geometry::RgbColor;

pub fn run(color: RgbColor) -> RgbColor {
    RgbColor::new(
        quantize_channel(color.red),
        quantize_channel(color.green),
        quantize_channel(color.blue),
    )
}

fn quantize_channel(channel_value: u8) -> u8 {
    const SOURCE_BIT_DEPTH: u32 = 8;
    const TARGET_BIT_DEPTH: u32 = 5;
    let max_source_value = (1u32 << SOURCE_BIT_DEPTH) - 1;
    let max_target_value = (1u32 << TARGET_BIT_DEPTH) - 1;

    let downscaled = (channel_value as u32 * max_target_value) / max_source_value;
    let upscaled = (downscaled * max_source_value) / max_target_value;

    upscaled as u8
}
