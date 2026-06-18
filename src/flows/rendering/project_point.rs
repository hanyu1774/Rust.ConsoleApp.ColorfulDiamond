// Perspektivische Projektion: bildet einen 3D-Punkt auf 2D-Bildschirmkoordinaten ab.
// Das Prinzip ist identisch zu donut.c: je weiter ein Punkt vom Betrachter entfernt ist
// (groesseres z_coordinate), desto kleiner und mehr zur Mitte hin wird er dargestellt.
//
// Hinweis (Flow Design): ProjectionSettings war vorher direkt in dieser Datei als
// pub struct definiert. Eine reine Datenstruktur gehoert aber in die Models-Schicht
// (models::render_settings), nicht in eine Flow-Datei.

use crate::models::geometry::{ScreenPoint, Vector};
use crate::models::render_settings::ProjectionSettings;

pub fn run(point: Vector, settings: &ProjectionSettings) -> ScreenPoint {
    let inverse_depth = 1.0 / (point.z_coordinate + settings.viewer_distance);

    let screen_x = settings.screen_width / 2.0
        + settings.horizontal_scale * inverse_depth * point.x_coordinate;
    let screen_y =
        settings.screen_height / 2.0 - settings.vertical_scale * inverse_depth * point.y_coordinate;

    ScreenPoint {
        x_coordinate: screen_x,
        y_coordinate: screen_y,
        depth: inverse_depth,
    }
}
