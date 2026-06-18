use crate::models::geometry::Facet;

pub struct DiamondShape {
    pub facets: Vec<Facet>,
}

// Konfiguration der Diamant-Proportionen. Eigene Struct, damit die "Magic Numbers"
// nicht verstreut im Code stehen, sondern an einer Stelle benannt sind.
pub struct DiamondProportion {
    pub facet_count_per_ring: usize,
    pub table_radius: f64,
    pub girdle_radius: f64,
    pub crown_height: f64,
    pub pavilion_depth: f64,
}

impl DiamondProportion {
    // Reine Feldzuweisung mit festen Werten, keine Berechnung -> als
    // Model-Initialisierer zulaessig (siehe Flow-Design-Dokument, Kapitel "Models").
    pub const fn standard_brilliant() -> Self {
        Self {
            facet_count_per_ring: 16,
            table_radius: 0.5,
            girdle_radius: 1.0,
            crown_height: 0.5,
            pavilion_depth: 1.05,
        }
    }
}
