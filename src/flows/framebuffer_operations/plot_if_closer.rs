// Setzt das Pixel nur, wenn die neue Tiefe naeher am Betrachter liegt
// als der bisherige Wert (klassischer Z-Buffer-Test).

use crate::models::framebuffer::Framebuffer;

pub fn run(
    framebuffer: &mut Framebuffer,
    x_coordinate: usize,
    y_coordinate: usize,
    depth: f64,
    character: char,
    color_index: usize,
) {
    if x_coordinate >= framebuffer.width || y_coordinate >= framebuffer.height {
        return;
    }

    let index = y_coordinate * framebuffer.width + x_coordinate;
    if depth > framebuffer.depth_buffer[index] {
        framebuffer.depth_buffer[index] = depth;
        framebuffer.character_buffer[index] = character;
        framebuffer.color_index_buffer[index] = color_index;
    }
}
