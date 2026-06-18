// Helligkeitsskala von dunkel zu hell, in Anlehnung an die klassische Skala
// ".,-~:;=!*#$@" aus donut.c, aber mit Block-Zeichen ergaenzt fuer kraeftigere
// Facetten-Flaechen (statt nur duenner Punktwolken-Zeichen).

pub struct BrightnessScale {
    pub characters: &'static [char],
}

impl BrightnessScale {
    pub const fn standard() -> Self {
        Self {
            characters: &['.', ':', '-', '=', '+', '*', '#', '%', '@'],
        }
    }
}
