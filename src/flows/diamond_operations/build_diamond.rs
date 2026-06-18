// Baut die Geometrie eines facettierten Diamanten (Annaeherung an den "Brillantschliff").
//
// Ein echter Brillant hat u.a.: Tafel (oben, flach), Kronenfacetten (Ring rund um die Tafel),
// eine Ruendiste (Aequator, breitester Punkt) und Pavillonfacetten (unten, spitz zulaufend).
// Es wird mit zwei Ringen von Dreiecks-Facetten abgebildet: einen Krone-Ring (oben, zur Tafel hin)
// und einen Pavillon-Ring (unten, zur Spitze hin), plus die Tafel selbst als kleinen Facetten-Faecher.

use crate::models::diamond::{DiamondProportion, DiamondShape};
use crate::models::geometry::{Facet, Vector};

pub fn run(proportions: &DiamondProportion) -> DiamondShape {
    let mut facets = Vec::new();

    let table_top = Vector::new(0.0, proportions.crown_height, 0.0);
    let pavilion_tip = Vector::new(0.0, -proportions.pavilion_depth, 0.0);

    let ring_count = proportions.facet_count_per_ring;
    let table_ring = build_ring(
        proportions.table_radius,
        proportions.crown_height,
        ring_count,
    );
    let girdle_ring = build_ring(proportions.girdle_radius, 0.0, ring_count);

    append_crown_facets(&mut facets, table_top, &table_ring, &girdle_ring);
    append_pavilion_facets(&mut facets, pavilion_tip, &girdle_ring);

    DiamondShape { facets }
}

// Erzeugt einen horizontalen Ring von Punkten auf gegebener Hoehe und Radius.
fn build_ring(radius: f64, height: f64, point_count: usize) -> Vec<Vector> {
    let mut points = Vec::with_capacity(point_count);
    for index in 0..point_count {
        let angle = (index as f64 / point_count as f64) * 2.0 * std::f64::consts::PI;
        points.push(Vector::new(
            radius * angle.cos(),
            height,
            radius * angle.sin(),
        ));
    }
    points
}

// Krone: verbindet die Tafel-Kante mit der Ruendiste (Aequator) ueber Trapez-Facetten,
// die wir je in zwei Dreiecke aufteilen, da unser Renderer nur Dreiecks-Facetten kennt.
fn append_crown_facets(
    facets: &mut Vec<Facet>,
    table_top: Vector,
    table_ring: &[Vector],
    girdle_ring: &[Vector],
) {
    let ring_count = table_ring.len();
    for index in 0..ring_count {
        let next_index = (index + 1) % ring_count;

        // Tafel-Facette: kleiner Faecher aus der Tafelmitte heraus.
        facets.push(Facet::new(
            table_top,
            table_ring[index],
            table_ring[next_index],
        ));

        // Kronen-Facette zwischen Tafel-Ring und Ruendiste, als zwei Dreiecke.
        facets.push(Facet::new(
            table_ring[index],
            girdle_ring[index],
            girdle_ring[next_index],
        ));
        facets.push(Facet::new(
            table_ring[index],
            girdle_ring[next_index],
            table_ring[next_index],
        ));
    }
}

// Pavillon: verbindet die Ruendiste mit der Spitze unten, klassischer Facetten-Faecher.
fn append_pavilion_facets(facets: &mut Vec<Facet>, pavilion_tip: Vector, girdle_ring: &[Vector]) {
    let ring_count = girdle_ring.len();
    for index in 0..ring_count {
        let next_index = (index + 1) % ring_count;
        facets.push(Facet::new(
            pavilion_tip,
            girdle_ring[next_index],
            girdle_ring[index],
        ));
    }
}
