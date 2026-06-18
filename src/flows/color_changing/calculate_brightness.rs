// Berechnet die Beleuchtungsstaerke einer Facette ueber das Skalarprodukt von
// Oberflaechen-Normale und Lichtrichtung.Exakt das Prinzip aus donut.c, nur
// hier pro Facette statt pro Punkt, da wir mit echten Flaechen statt Punktwolken arbeiten.
//

use crate::models::geometry::Vector;

pub fn run(surface_normal: Vector, light_direction: Vector) -> f64 {
    let normalized_light_direction = local_normalize(light_direction);

    let raw_brightness = surface_normal.x_coordinate * normalized_light_direction.x_coordinate
        + surface_normal.y_coordinate * normalized_light_direction.y_coordinate
        + surface_normal.z_coordinate * normalized_light_direction.z_coordinate;

    raw_brightness.clamp(0.0, 1.0)
}

fn local_normalize(vector: Vector) -> Vector {
    let squared_length = vector.x_coordinate * vector.x_coordinate
        + vector.y_coordinate * vector.y_coordinate
        + vector.z_coordinate * vector.z_coordinate;
    let length = squared_length.sqrt();

    if length <= f64::EPSILON {
        return vector;
    }

    Vector::new(
        vector.x_coordinate / length,
        vector.y_coordinate / length,
        vector.z_coordinate / length,
    )
}
