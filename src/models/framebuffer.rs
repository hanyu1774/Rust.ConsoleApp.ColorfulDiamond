// Framebuffer mit Z-Buffer: speichert pro Pixel das sichtbarste (naechstgelegene)
// Zeichen samt Farbindex. Analog zu den Arrays z_coordinate[1760] und b[1760] in donut.c,
// nur als benannte Struktur statt loser Arrays, und mit zusaetzlichem Farbindex.

pub struct Framebuffer {
    pub width: usize,
    pub height: usize,
    pub depth_buffer: Vec<f64>,
    pub character_buffer: Vec<char>,
    pub color_index_buffer: Vec<usize>,
}
