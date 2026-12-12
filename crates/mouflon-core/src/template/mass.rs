//! Ce que pèse chaque partie du corps, et où est son centre de gravité.
//!
//! Chaque partie se repère par une ligne entre deux points du squelette (ses
//! deux articulations, le plus souvent). Son centre de gravité se donne le
//! long de cette ligne et à l'écart d'elle, en fractions de sa longueur :
//! les proportions suivent ainsi l'animal, quelle que soit sa taille.

use super::Origin;
use crate::math::Vec2;

/// Une partie du corps pesée à part, avec sa ligne de repère.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Segment {
    /// Le tronc, de la base de la queue à la base de l'encolure.
    Trunk,
    /// La queue, de sa base vers son bout.
    Tail,
    /// La tête, de l'aile de l'atlas (derrière l'oreille) à la crête de la
    /// joue, en avant de l'œil.
    Head,
    /// L'encolure, de sa base à l'aile de l'atlas.
    Neck,
    /// L'épaule, de l'épine de l'omoplate à l'articulation de l'épaule.
    Scapula,
    /// Le bras, de l'articulation de l'épaule au coude.
    Brachium,
    /// L'avant-bras, du coude au carpe.
    Antebrachium,
    /// Le canon de devant, du carpe au boulet.
    Metacarpus,
    /// Le doigt de devant : paturon et sabot, depuis le boulet.
    ForeDigit,
    /// La cuisse, de la hanche au grasset.
    Thigh,
    /// La jambe, du grasset au jarret.
    Crus,
    /// Le canon de derrière, du jarret au boulet.
    Metatarsus,
    /// Le doigt de derrière : paturon et sabot, depuis le boulet.
    HindDigit,
}

impl Segment {
    /// Vrai pour un morceau de patte : l'animal en a deux, un de chaque
    /// côté.
    #[must_use]
    pub const fn paired(self) -> bool {
        !matches!(self, Self::Trunk | Self::Tail | Self::Head | Self::Neck)
    }
}

/// Ce que pèse une partie du corps, et où est son centre de gravité.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SegmentMass {
    pub segment: Segment,
    /// Sa masse, en kilogrammes, chez les animaux pesés. Pour un morceau de
    /// patte : celle d'un seul côté.
    pub mass: f32,
    /// Son centre de gravité le long de sa ligne de repère, depuis son
    /// premier point, en fraction de la longueur de la ligne.
    pub along: f32,
    /// Et à l'écart de cette ligne, dans la même unité : positif vers le dos
    /// pour le tronc, l'encolure, la tête et la queue ; positif vers l'avant
    /// pour un morceau de patte.
    pub across: f32,
    pub origin: Origin,
}

impl SegmentMass {
    /// Le centre de gravité de cette partie quand sa ligne de repère va de
    /// `from` à `to`, l'animal de profil, la tête vers les x croissants (y
    /// descend).
    #[must_use]
    pub fn center(&self, from: Vec2, to: Vec2) -> Vec2 {
        let line = to - from;
        // Un quart de tour vers le dos pour une ligne qui va vers la tête,
        // vers l'avant pour une ligne qui descend.
        let aside = Vec2::new(line.y, -line.x);
        from + line * self.along + aside * self.across
    }
}

/// La masse du corps entier : la somme des parties, les morceaux de pattes
/// comptés des deux côtés.
#[must_use]
pub fn total_mass(masses: &[SegmentMass]) -> f32 {
    masses
        .iter()
        .map(|part| {
            if part.segment.paired() {
                2.0 * part.mass
            } else {
                part.mass
            }
        })
        .sum()
}

/// Le centre de gravité de masses posées chacune en un point. Rien quand
/// elles ne pèsent rien en tout.
#[must_use]
pub fn center_of_mass(parts: impl IntoIterator<Item = (f32, Vec2)>) -> Option<Vec2> {
    let mut mass = 0.0;
    let mut moment = Vec2::ZERO;
    for (weight, at) in parts {
        mass += weight;
        moment += at * weight;
    }
    (mass.is_finite() && mass > 0.0).then(|| moment / mass)
}

const fn horse(segment: Segment, mass: f32, along: f32, across: f32) -> SegmentMass {
    SegmentMass {
        segment,
        mass,
        along,
        across,
        origin: Origin::Borrowed,
    }
}

/// La masse moyenne, en kilogrammes, des six chevaux de [`WARMBLOOD`].
pub const WARMBLOOD_BODY: f32 = 538.0;

/// Les parties du corps du cheval : six demi-sang hollandais, pesés morceau
/// par morceau (Buchner, Savelberg, Schamhardt et Barneveld 1997, « Inertial
/// properties of Dutch Warmblood horses », *Journal of Biomechanics* 30,
/// p. 653-658, tableau 1 : masse moyenne, puis centre de gravité en
/// pourcentage de la longueur de repère, le long de la ligne et à l'écart).
///
/// Personne n'a pesé ainsi un mouton : ces proportions servent en attendant
/// à toute espèce qui n'a pas les siennes.
pub const WARMBLOOD: [SegmentMass; 13] = [
    horse(Segment::Trunk, 352.0, 0.469, -0.103),
    horse(Segment::Tail, 1.49, 0.73, 0.03),
    horse(Segment::Head, 23.1, 0.73, -0.09),
    horse(Segment::Neck, 26.8, 0.46, 0.11),
    horse(Segment::Scapula, 11.5, 0.27, -0.12),
    horse(Segment::Brachium, 8.6, 0.51, -0.05),
    horse(Segment::Antebrachium, 6.7, 0.35, -0.021),
    horse(Segment::Metacarpus, 1.59, 0.44, -0.01),
    horse(Segment::ForeDigit, 1.83, 0.92, -0.18),
    horse(Segment::Thigh, 18.6, 0.59, -0.12),
    horse(Segment::Crus, 8.3, 0.379, -0.084),
    horse(Segment::Metatarsus, 2.84, 0.32, -0.067),
    horse(Segment::HindDigit, 1.87, 0.92, -0.18),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn mass_of(segment: Segment) -> f32 {
        WARMBLOOD
            .iter()
            .find(|part| part.segment == segment)
            .map_or(0.0, |part| part.mass)
    }

    #[test]
    fn the_horse_table_names_every_segment_once() {
        for (index, part) in WARMBLOOD.iter().enumerate() {
            assert!(part.mass > 0.0);
            assert!((0.0..=1.0).contains(&part.along));
            assert!(
                WARMBLOOD[..index]
                    .iter()
                    .all(|other| other.segment != part.segment)
            );
        }
    }

    #[test]
    fn the_horse_segments_add_up_to_the_weighed_horses() {
        // L'article donne l'épaule entière (20,1 kg) et ses deux morceaux.
        let shoulder = mass_of(Segment::Scapula) + mass_of(Segment::Brachium);
        assert!((shoulder - 20.1).abs() < 0.01);
        // Une patte de devant et une patte de derrière.
        let fore = shoulder
            + mass_of(Segment::Antebrachium)
            + mass_of(Segment::Metacarpus)
            + mass_of(Segment::ForeDigit);
        let hind = mass_of(Segment::Thigh)
            + mass_of(Segment::Crus)
            + mass_of(Segment::Metatarsus)
            + mass_of(Segment::HindDigit);
        assert!((fore - 30.22).abs() < 0.01);
        assert!((hind - 31.61).abs() < 0.01);
        // Les morceaux font 98 % du cheval entier (le reste s'est perdu à
        // la découpe), et le tronc à lui seul 65 %.
        let whole = total_mass(&WARMBLOOD);
        assert!((whole - 527.05).abs() < 0.05);
        assert!((whole / WARMBLOOD_BODY - 0.98).abs() < 0.001);
        assert!((mass_of(Segment::Trunk) / WARMBLOOD_BODY - 0.654).abs() < 0.001);
    }

    #[test]
    fn the_centre_of_a_trunk_lies_under_its_line_and_a_legs_behind() {
        let trunk = WARMBLOOD[0];
        // Un tronc de 1,56 m, de la base de la queue vers l'encolure.
        let centre = trunk.center(Vec2::new(0.0, -1.5), Vec2::new(1.56, -1.5));
        assert!((centre.x - 0.469 * 1.56).abs() < 1e-4);
        // Plus bas que la ligne : y descend.
        assert!((centre.y - (-1.5 + 0.103 * 1.56)).abs() < 1e-4);
        // Un canon qui descend tout droit : son centre est un peu en arrière.
        let cannon = WARMBLOOD
            .iter()
            .find(|part| part.segment == Segment::Metacarpus)
            .unwrap();
        let centre = cannon.center(Vec2::new(2.0, -0.6), Vec2::new(2.0, -0.3));
        assert!(centre.x < 2.0);
        assert!((centre.y - (-0.6 + 0.44 * 0.3)).abs() < 1e-4);
    }

    #[test]
    fn the_centre_of_gravity_leans_towards_the_heavier_part() {
        let centre = center_of_mass([(3.0, Vec2::new(0.0, 0.0)), (1.0, Vec2::new(4.0, 8.0))]);
        assert_eq!(centre, Some(Vec2::new(1.0, 2.0)));
    }

    #[test]
    fn nothing_has_no_centre_of_gravity() {
        assert_eq!(center_of_mass([]), None);
        assert_eq!(center_of_mass([(0.0, Vec2::new(1.0, 1.0))]), None);
        assert_eq!(center_of_mass([(f32::NAN, Vec2::ZERO)]), None);
    }
}
