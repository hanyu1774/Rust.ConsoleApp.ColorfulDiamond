// Berechnet, welche Pixel innerhalb eines projizierten Dreiecks liegen, samt
// interpolierter Tiefe an jedem dieser Pixel. Im Gegensatz zu donut.c (das eine
// Punktwolke auf der Oberflaeche abtastet) haben wir hier echte Facetten mit nur
// drei Eckpunkten. Deshalb rastern wir die Dreiecksflaeche direkt: fuer jedes Pixel
// innerhalb der Bounding Box wird per Barycentric Coordinates geprueft, ob es
// innerhalb des Dreiecks liegt.
//
// Hinweis (Flow Design): Diese Funktion schreibt absichtlich NICHT mehr direkt in
// den Framebuffer (vorher: framebuffer.plot_if_closer(...) als Methode). Stattdessen
// liefert sie nur die berechneten Pixel-Kandidaten (Position + Tiefe) zurueck. Das
// tatsaechliche Schreiben in den Framebuffer ist Aufgabe des Flows
// framebuffer_operations::plot_if_closer und wird von der Workflow-Ebene
// orchestriert. Wuerde rasterize_triangle stattdessen plot_if_closer direkt
// aufrufen, waere das "Flow nutzt Flow" -- genau das, was Flow Design verbietet.

use crate::models::geometry::ScreenTriangle;

pub struct RasterizedPixel {
    pub x_coordinate: usize,
    pub y_coordinate: usize,
    pub depth: f64,
}

pub fn run(
    framebuffer_width: usize,
    framebuffer_height: usize,
    triangle: ScreenTriangle,
) -> Vec<RasterizedPixel> {
    let point_a = triangle.point_a;
    let point_b = triangle.point_b;
    let point_c = triangle.point_c;

    let min_x = point_a
        .x_coordinate
        .min(point_b.x_coordinate)
        .min(point_c.x_coordinate)
        .floor()
        .max(0.0) as usize;
    let max_x = point_a
        .x_coordinate
        .max(point_b.x_coordinate)
        .max(point_c.x_coordinate)
        .ceil() as usize;
    let min_y = point_a
        .y_coordinate
        .min(point_b.y_coordinate)
        .min(point_c.y_coordinate)
        .floor()
        .max(0.0) as usize;
    let max_y = point_a
        .y_coordinate
        .max(point_b.y_coordinate)
        .max(point_c.y_coordinate)
        .ceil() as usize;

    let max_x = max_x.min(framebuffer_width.saturating_sub(1));
    let max_y = max_y.min(framebuffer_height.saturating_sub(1));

    let mut rasterized_pixels = Vec::new();

    for pixel_y in min_y..=max_y {
        for pixel_x in min_x..=max_x {
            let sample_x = pixel_x as f64 + 0.5;
            let sample_y = pixel_y as f64 + 0.5;

            if let Some(depth) = barycentric_depth(sample_x, sample_y, triangle) {
                rasterized_pixels.push(RasterizedPixel {
                    x_coordinate: pixel_x,
                    y_coordinate: pixel_y,
                    depth,
                });
            }
        }
    }

    rasterized_pixels
}

/// Liefert die interpolierte Tiefe am Punkt (x_coordinate, y_coordinate), wenn dieser innerhalb des Dreiecks liegt.
/// Gibt None zurueck, wenn der Punkt ausserhalb liegt.
fn barycentric_depth(
    x_coordinate: f64,
    y_coordinate: f64,
    triangle: ScreenTriangle,
) -> Option<f64> {
    let point_a = triangle.point_a;
    let point_b = triangle.point_b;
    let point_c = triangle.point_c;

    let denominator = (point_b.x_coordinate - point_a.x_coordinate)
        * (point_c.y_coordinate - point_a.y_coordinate)
        - (point_c.x_coordinate - point_a.x_coordinate)
            * (point_b.y_coordinate - point_a.y_coordinate);

    if denominator.abs() <= f64::EPSILON {
        return None;
    }

    let weight_b = ((x_coordinate - point_a.x_coordinate)
        * (point_c.y_coordinate - point_a.y_coordinate)
        - (point_c.x_coordinate - point_a.x_coordinate) * (y_coordinate - point_a.y_coordinate))
        / denominator;
    let weight_c = ((point_b.x_coordinate - point_a.x_coordinate)
        * (y_coordinate - point_a.y_coordinate)
        - (x_coordinate - point_a.x_coordinate) * (point_b.y_coordinate - point_a.y_coordinate))
        / denominator;
    let weight_a = 1.0 - weight_b - weight_c;

    let inside_triangle = weight_a >= 0.0 && weight_b >= 0.0 && weight_c >= 0.0;
    if !inside_triangle {
        return None;
    }

    Some(weight_a * point_a.depth + weight_b * point_b.depth + weight_c * point_c.depth)
}
