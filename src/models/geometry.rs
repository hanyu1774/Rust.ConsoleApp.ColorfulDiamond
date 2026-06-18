#[derive(Clone, Copy, Debug)]
pub struct Vector {
    pub x_coordinate: f64,
    pub y_coordinate: f64,
    pub z_coordinate: f64,
}

impl Vector {
    pub const fn new(x_coordinate: f64, y_coordinate: f64, z_coordinate: f64) -> Self {
        Self {
            x_coordinate,
            y_coordinate,
            z_coordinate,
        }
    }
}

// Eine Facette des Diamanten: drei Eckpunkte, die eine ebene Flaeche aufspannen.
// Ein echter Brillantschliff besteht aus vielen solchen Facetten (Krone, Pavillon).
#[derive(Clone, Copy, Debug)]
pub struct Facet {
    pub vertex_a: Vector,
    pub vertex_b: Vector,
    pub vertex_c: Vector,
}

impl Facet {
    // Reine Feldzuweisung, keine Berechnung -> als Model-Initialisierer zulaessig.
    pub const fn new(vertex_a: Vector, vertex_b: Vector, vertex_c: Vector) -> Self {
        Self {
            vertex_a,
            vertex_b,
            vertex_c,
        }
    }
}

// Ein bereits auf den Bildschirm projizierter Punkt samt interpolierbarer Tiefe.
#[derive(Clone, Copy, Debug)]
pub struct ScreenPoint {
    pub x_coordinate: f64,
    pub y_coordinate: f64,
    pub depth: f64,
}

// Ein projiziertes Dreieck (drei Bildschirmpunkte), das gemeinsam gerastert wird.
// Buendelt die drei ScreenPoint-Argumente zu einem Model, statt sie einzeln durch
// die Flow-Funktion zu reichen.
#[derive(Clone, Copy, Debug)]
pub struct ScreenTriangle {
    pub point_a: ScreenPoint,
    pub point_b: ScreenPoint,
    pub point_c: ScreenPoint,
}

impl ScreenTriangle {
    pub const fn new(point_a: ScreenPoint, point_b: ScreenPoint, point_c: ScreenPoint) -> Self {
        Self {
            point_a,
            point_b,
            point_c,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RgbColor {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl RgbColor {
    pub const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }
}
