// Rotation eines Punktes um die X- und Y-Achse.
// Analog zu den Winkeln A und B im klassischen donut.c: zwei unabhaengige Rotationen
// erzeugen den "taumelnden" Effekt, statt nur stumpf um eine Achse zu drehen.

use crate::models::geometry::Vector;
use crate::models::rotation_angle::RotationAngle;

pub fn run(point: Vector, angles: RotationAngle) -> Vector {
    let rotated_around_x = rotate_around_x_axis(point, angles.around_x_axis);
    rotate_around_y_axis(rotated_around_x, angles.around_y_axis)
}

fn rotate_around_x_axis(point: Vector, angle: f64) -> Vector {
    let cos_angle = angle.cos();
    let sin_angle = angle.sin();
    Vector::new(
        point.x_coordinate,
        point.y_coordinate * cos_angle - point.z_coordinate * sin_angle,
        point.y_coordinate * sin_angle + point.z_coordinate * cos_angle,
    )
}

fn rotate_around_y_axis(point: Vector, angle: f64) -> Vector {
    let cos_angle = angle.cos();
    let sin_angle = angle.sin();
    Vector::new(
        point.x_coordinate * cos_angle + point.z_coordinate * sin_angle,
        point.y_coordinate,
        -point.x_coordinate * sin_angle + point.z_coordinate * cos_angle,
    )
}
