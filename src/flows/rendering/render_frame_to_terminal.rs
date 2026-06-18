// Gibt den Framebuffer als ANSI-eingefaerbten Text im Terminal aus.
// Nutzt ANSI-Escape-Sequenzen fuer Cursor-Positionierung (statt Screen-Clear pro Frame,
// das wuerde flackern) und 24-Bit-True-Color-Codes (\x1b[38;2;R;G;Bm), in die wir die
// bereits auf 15-Bit (SNES-Stil) heruntergerechneten Farben einspeisen.
//
// Hinweis (Flow Design): Der Lesezugriff auf Zeichen/Farbindex erfolgt hier direkt
// ueber die oeffentlichen Felder des Framebuffer-Models (statt ueber Methoden, die
// das Model nicht mehr hat, oder ueber einen Aufruf der Flows
// framebuffer_operations::get_character_at / get_color_index_at, da Flows keine
// anderen Flows nutzen duerfen).

use crate::models::framebuffer::Framebuffer;
use crate::models::geometry::RgbColor;
use std::io::Write;

pub fn run(framebuffer: &Framebuffer, palette: &[RgbColor], output: &mut impl Write) {
    const MOVE_CURSOR_TO_HOME: &str = "\x1b[H";
    const RESET_COLOR: &str = "\x1b[0m";
    let mut frame_text = String::with_capacity(framebuffer.width * framebuffer.height * 12);
    frame_text.push_str(MOVE_CURSOR_TO_HOME);

    for y_coordinate in 0..framebuffer.height {
        for x_coordinate in 0..framebuffer.width {
            let index = y_coordinate * framebuffer.width + x_coordinate;
            let character = framebuffer.character_buffer[index];
            if character == ' ' {
                frame_text.push(' ');
                continue;
            }

            let color = palette[framebuffer.color_index_buffer[index]];
            push_colored_character(&mut frame_text, color, character);
        }
        frame_text.push('\n');
    }

    frame_text.push_str(RESET_COLOR);
    let _ = output.write_all(frame_text.as_bytes());
    let _ = output.flush();
}

fn push_colored_character(frame_text: &mut String, color: RgbColor, character: char) {
    frame_text.push_str(&format!(
        "\x1b[38;2;{};{};{}m",
        color.red, color.green, color.blue
    ));
    frame_text.push(character);
}
