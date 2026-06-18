// Erzeugt einen neuen, leeren Framebuffer in gegebener Breite und Hoehe.

use crate::models::framebuffer::Framebuffer;

pub fn run(width: usize, height: usize) -> Framebuffer {
    const NO_DEPTH: f64 = f64::MIN;
    const BACKGROUND_CHARACTER: char = ' ';
    let pixel_count = width * height;
    Framebuffer {
        width,
        height,
        depth_buffer: vec![NO_DEPTH; pixel_count],
        character_buffer: vec![BACKGROUND_CHARACTER; pixel_count],
        color_index_buffer: vec![0; pixel_count],
    }
}
