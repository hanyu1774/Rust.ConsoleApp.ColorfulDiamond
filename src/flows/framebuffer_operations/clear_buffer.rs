// Setzt den Framebuffer fuer den naechsten Frame zurueck: Tiefenwerte, Zeichen und
// Farbindizes werden auf ihre Ausgangswerte gesetzt.

use crate::models::framebuffer::Framebuffer;

pub fn run(framebuffer: &mut Framebuffer) {
    const NO_DEPTH: f64 = f64::MIN;
    const BACKGROUND_CHARACTER: char = ' ';
    framebuffer.depth_buffer.fill(NO_DEPTH);
    framebuffer.character_buffer.fill(BACKGROUND_CHARACTER);
    framebuffer.color_index_buffer.fill(0);
}
