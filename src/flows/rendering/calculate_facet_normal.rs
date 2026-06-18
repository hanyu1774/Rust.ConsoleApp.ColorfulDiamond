// Berechnet die Flaechennormale einer Facette (zeigt nach aussen, falls die drei
// Eckpunkte im Gegenuhrzeigersinn definiert sind). Wird fuer Backface-Culling und
// die Beleuchtungsberechnung benoetigt.
//
// Hinweis (Flow Design): Diese Logik lag vorher als Methode Facet::normal() im
// Model. Modelle duerfen keine Berechnungslogik enthalten, daher wurde sie als
// eigenstaendiger Flow hierher verschoben. Die Kreuzprodukt- und Differenzbildung
// wird lokal durchgefuehrt statt fremde Flows (calculate_cross_product,
// calculate_difference, normalize_vector) aufzurufen, da Flows keine anderen
// Flows nutzen duerfen.

use crate::models::geometry::{Facet, Vector};

pub fn run(facet: Facet) -> Vector {
    let edge_one = local_difference(facet.vertex_b, facet.vertex_a);
    let edge_two = local_difference(facet.vertex_c, facet.vertex_a);
    let cross_product = local_cross_product(edge_one, edge_two);
    local_normalize(cross_product)
}

fn local_difference(minuend: Vector, subtrahend: Vector) -> Vector {
    Vector::new(
        minuend.x_coordinate - subtrahend.x_coordinate,
        minuend.y_coordinate - subtrahend.y_coordinate,
        minuend.z_coordinate - subtrahend.z_coordinate,
    )
}

fn local_cross_product(first_vector: Vector, second_vector: Vector) -> Vector {
    Vector::new(
        first_vector.y_coordinate * second_vector.z_coordinate
            - first_vector.z_coordinate * second_vector.y_coordinate,
        first_vector.z_coordinate * second_vector.x_coordinate
            - first_vector.x_coordinate * second_vector.z_coordinate,
        first_vector.x_coordinate * second_vector.y_coordinate
            - first_vector.y_coordinate * second_vector.x_coordinate,
    )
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
