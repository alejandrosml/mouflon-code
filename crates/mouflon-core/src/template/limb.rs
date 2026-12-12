//! Les pattes : leurs os longs, et jusqu'où plie chaque articulation.

use super::Origin;

/// Une articulation de patte qui plie dans le plan du profil. Son angle est
/// celui que font ses deux os, en degrés : 180 quand ils sont dans le
/// prolongement l'un de l'autre, moins à mesure qu'elle se ferme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hinge {
    /// L'angle le plus fermé : la flexion complète.
    pub flexed: f32,
    /// L'angle le plus ouvert : l'extension complète.
    pub extended: f32,
    pub origin: Origin,
}

impl Hinge {
    /// Ce qu'elle parcourt d'un bout à l'autre, en degrés.
    #[must_use]
    pub fn range(&self) -> f32 {
        self.extended - self.flexed
    }

    /// L'angle demandé, ramené à ce que l'articulation peut faire. Un angle
    /// illisible (pas un nombre) la laisse ouverte.
    #[must_use]
    pub fn clamp(&self, angle: f32) -> f32 {
        if angle.is_nan() {
            self.extended
        } else {
            angle.clamp(self.flexed, self.extended)
        }
    }
}

/// Les longueurs des pattes, d'une articulation à la suivante, avec
/// l'omoplate et le bassin qui les portent.
///
/// Seuls comptent les rapports à l'intérieur d'une même patte : devant et
/// derrière peuvent venir de deux études, chacune dans son unité, et chaque
/// patte prend sa taille de l'animal (de son garrot, de sa croupe). Les
/// canons, eux, se mesurent sur l'animal ; ceux d'ici disent ce qu'ils
/// seraient chez un animal bâti comme ceux des études.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LongBones {
    /// L'omoplate, de son bord du haut à l'épaule (l'os, sans le cartilage
    /// qui le prolonge vers le garrot).
    pub scapula: f32,
    /// Le bras, de l'épaule au coude.
    pub humerus: f32,
    /// L'avant-bras, du coude au carpe (le « genou » de devant).
    pub radius: f32,
    /// Le canon de devant, du carpe au boulet.
    pub metacarpal: f32,
    /// Le bassin, de la pointe de la hanche à la pointe de la fesse.
    pub pelvis: f32,
    /// La cuisse, de la hanche au grasset.
    pub femur: f32,
    /// La jambe, du grasset au jarret.
    pub tibia: f32,
    /// Le canon de derrière, du jarret au boulet.
    pub metatarsal: f32,
    pub origin: Origin,
}

/// Les os des doigts d'une espèce, en parts les uns des autres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Digits {
    /// La première phalange, en part de l'os du canon de devant.
    pub first: f32,
    /// La deuxième phalange, en part de la première.
    pub second: f32,
    /// L'articulation de la troisième phalange, dans l'onglon, en parts de
    /// la première : sa hauteur au-dessus du sol, puis sa distance en
    /// arrière du bout de l'onglon.
    pub third: (f32, f32),
    pub origin: Origin,
}

#[cfg(test)]
mod tests {
    use super::*;

    const KNEE: Hinge = Hinge {
        flexed: 20.0,
        extended: 170.0,
        origin: Origin::Measured,
    };

    #[test]
    fn a_hinge_stops_at_its_two_ends() {
        assert_eq!(KNEE.range(), 150.0);
        assert_eq!(KNEE.clamp(90.0), 90.0);
        assert_eq!(KNEE.clamp(5.0), 20.0);
        assert_eq!(KNEE.clamp(180.0), 170.0);
        assert_eq!(KNEE.clamp(f32::NEG_INFINITY), 20.0);
    }

    #[test]
    fn an_unreadable_angle_leaves_a_hinge_open() {
        assert_eq!(KNEE.clamp(f32::NAN), 170.0);
    }
}
