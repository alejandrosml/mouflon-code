//! La colonne : une articulation par articulation réelle.
//!
//! Les mesures publiées donnent, pour chaque articulation, deux angles dans
//! chaque sens : l'**amplitude** (jusqu'où elle plie sous un effort donné) et
//! la **zone neutre** (la part de cette amplitude qu'elle donne presque sans
//! résister). Une région pliée d'un bout à l'autre par un même effort se
//! partage donc ainsi : tant que la courbure demandée tient dans les zones
//! neutres, chaque articulation donne de la sienne, à proportion ; au-delà,
//! chacune donne ce qui lui reste, à proportion aussi. Un petit mouvement va
//! là où la colonne est lâche (le bas de l'encolure, les reins), un grand
//! mouvement gagne toute la région, et aucune articulation ne dépasse ce
//! qu'on a mesuré.

use super::Origin;

/// Une région de la colonne. Le moteur en demande la courbure d'un seul
/// geste, et chaque articulation de la région en prend sa part.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Region {
    /// La nuque : le crâne sur l'atlas, l'atlas sur l'axis.
    Poll,
    /// L'encolure, de l'axis à la première vertèbre thoracique.
    Neck,
    /// Le dos : les vertèbres thoraciques, du garrot aux dernières côtes.
    Back,
    /// Les reins : de la dernière thoracique à la dernière lombaire.
    Loins,
    /// Le bassin : la dernière lombaire sur le sacrum.
    Pelvis,
}

impl Region {
    /// Les régions, de la tête vers la queue.
    pub const ALL: [Self; 5] = [
        Self::Poll,
        Self::Neck,
        Self::Back,
        Self::Loins,
        Self::Pelvis,
    ];

    const fn index(self) -> usize {
        self as usize
    }
}

/// Une articulation de la colonne, vue de profil. Les angles sont en degrés.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Joint {
    /// Les deux os qu'elle relie, de la tête vers la queue : « C5–C6 ».
    pub name: &'static str,
    pub region: Region,
    /// Jusqu'où elle plie vers le ventre : le dos s'arrondit, la tête
    /// descend.
    pub flexion: f32,
    /// Jusqu'où elle plie vers le dos : le dos se creuse, la tête se lève.
    pub extension: f32,
    /// La zone neutre de la flexion : ce qu'elle donne presque sans
    /// résister. Zéro quand personne ne l'a mesurée.
    pub slack_flexion: f32,
    /// La zone neutre de l'extension.
    pub slack_extension: f32,
    pub origin: Origin,
}

/// Ce que le moteur demande à la colonne : une courbure par région, en
/// degrés. Positif, la région plie vers le dos (extension) ; négatif, vers
/// le ventre (flexion). Ce qui dépasse ce que la région peut donner est
/// laissé de côté.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bend {
    pub poll: f32,
    pub neck: f32,
    pub back: f32,
    pub loins: f32,
    pub pelvis: f32,
}

impl Bend {
    /// Ce qui est demandé à une région.
    #[must_use]
    pub const fn of(&self, region: Region) -> f32 {
        match region {
            Region::Poll => self.poll,
            Region::Neck => self.neck,
            Region::Back => self.back,
            Region::Loins => self.loins,
            Region::Pelvis => self.pelvis,
        }
    }
}

/// Ce qu'une région peut donner : la somme de ses articulations, en degrés.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Range {
    pub flexion: f32,
    pub extension: f32,
    pub slack_flexion: f32,
    pub slack_extension: f32,
}

impl Range {
    const NONE: Self = Self {
        flexion: 0.0,
        extension: 0.0,
        slack_flexion: 0.0,
        slack_extension: 0.0,
    };
}

/// La colonne d'une espèce, de la nuque au sacrum : ses articulations dans
/// l'ordre, de la tête vers la queue.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spine {
    joints: &'static [Joint],
    /// Ce que chaque région peut donner : compté une fois, à la
    /// construction (dès la compilation pour la colonne d'une espèce).
    ranges: [Range; Region::ALL.len()],
}

impl Spine {
    #[must_use]
    pub const fn new(joints: &'static [Joint]) -> Self {
        let mut ranges = [Range::NONE; Region::ALL.len()];
        let mut index = 0;
        while index < joints.len() {
            let joint = &joints[index];
            let range = &mut ranges[joint.region.index()];
            range.flexion += joint.flexion;
            range.extension += joint.extension;
            range.slack_flexion += joint.slack_flexion;
            range.slack_extension += joint.slack_extension;
            index += 1;
        }
        Self { joints, ranges }
    }

    /// Les articulations, de la tête vers la queue.
    #[must_use]
    pub const fn joints(&self) -> &'static [Joint] {
        self.joints
    }

    /// Ce qu'une région peut donner en tout.
    #[must_use]
    pub const fn range(&self, region: Region) -> Range {
        self.ranges[region.index()]
    }

    /// L'angle de chaque articulation, en degrés, pour ce que le moteur
    /// demande : dans l'ordre de [`Spine::joints`], positif vers le dos,
    /// négatif vers le ventre. Leur somme, dans une région, est la courbure
    /// demandée (ramenée à ce que la région peut donner).
    pub fn angles(&self, bend: &Bend) -> impl Iterator<Item = f32> + '_ {
        let ranges = self.ranges;
        let bend = *bend;
        self.joints.iter().map(move |joint| {
            let asked = bend.of(joint.region);
            let range = ranges[joint.region.index()];
            if asked >= 0.0 {
                share(
                    asked,
                    joint.extension,
                    joint.slack_extension,
                    range.extension,
                    range.slack_extension,
                )
            } else {
                -share(
                    -asked,
                    joint.flexion,
                    joint.slack_flexion,
                    range.flexion,
                    range.slack_flexion,
                )
            }
        })
    }
}

/// La part d'une articulation dans la courbure demandée à sa région, dans un
/// sens : `limit` et `slack` sont son amplitude et sa zone neutre, `total` et
/// `total_slack` celles de la région.
fn share(asked: f32, limit: f32, slack: f32, total: f32, total_slack: f32) -> f32 {
    // Une demande illisible (pas un nombre) ne plie rien.
    if asked.is_nan() || asked <= 0.0 || total <= 0.0 {
        return 0.0;
    }
    let asked = asked.min(total);
    if asked <= total_slack {
        slack * (asked / total_slack)
    } else {
        let beyond = (asked - total_slack) / (total - total_slack);
        slack + (limit - slack) * beyond
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn joint(name: &'static str, region: Region, limit: f32, slack: f32) -> Joint {
        Joint {
            name,
            region,
            flexion: limit,
            extension: limit * 2.0,
            slack_flexion: slack,
            slack_extension: slack,
            origin: Origin::Measured,
        }
    }

    /// Une petite colonne : un dos de trois articulations, dont une lâche et
    /// une sans zone neutre mesurée, et un bassin d'une seule.
    const SMALL: Spine = Spine::new(&[
        joint("a", Region::Back, 4.0, 1.0),
        joint("b", Region::Back, 6.0, 3.0),
        joint("c", Region::Back, 2.0, 0.0),
        joint("d", Region::Pelvis, 5.0, 0.0),
    ]);

    fn back(degrees: f32) -> Vec<f32> {
        SMALL
            .angles(&Bend {
                back: degrees,
                ..Bend::default()
            })
            .collect()
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn a_region_can_give_the_sum_of_its_joints() {
        let range = SMALL.range(Region::Back);
        assert!(close(range.flexion, 12.0));
        assert!(close(range.extension, 24.0));
        assert!(close(range.slack_flexion, 4.0));
        assert_eq!(SMALL.range(Region::Neck), Range::default());
    }

    #[test]
    fn a_straight_column_has_no_angle() {
        assert!(SMALL.angles(&Bend::default()).all(|angle| angle == 0.0));
    }

    #[test]
    fn a_full_bend_takes_every_joint_to_its_limit() {
        assert_eq!(back(-12.0), [-4.0, -6.0, -2.0, 0.0]);
        assert_eq!(back(24.0), [8.0, 12.0, 4.0, 0.0]);
    }

    #[test]
    fn asking_for_more_than_the_region_has_stops_at_the_limits() {
        assert_eq!(back(-500.0), back(-12.0));
        assert_eq!(back(f32::INFINITY), back(24.0));
        assert_eq!(back(f32::NEG_INFINITY), back(-12.0));
    }

    #[test]
    fn a_small_bend_goes_where_the_column_is_slack() {
        // Deux degrés tiennent dans les zones neutres (quatre en tout) :
        // l'articulation sans zone neutre ne bouge pas encore.
        let angles = back(-2.0);
        assert!(close(angles[0], -0.5));
        assert!(close(angles[1], -1.5));
        assert!(close(angles[2], 0.0));
        // Au bout des zones neutres, chacune a donné la sienne.
        assert_eq!(back(-4.0), [-1.0, -3.0, 0.0, 0.0]);
    }

    #[test]
    fn the_joints_together_give_exactly_what_was_asked() {
        for step in -24..=48 {
            let asked = step as f32 * 0.5;
            let given: f32 = back(asked).iter().sum();
            assert!(close(given, asked), "{asked} demandés, {given} donnés");
        }
    }

    #[test]
    fn asking_for_more_never_bends_a_joint_less() {
        let mut before = back(0.0);
        for step in 1..=240 {
            let now = back(step as f32 * 0.1);
            for (previous, angle) in before.iter().zip(&now) {
                assert!(angle >= previous);
            }
            before = now;
        }
    }

    #[test]
    fn a_region_only_bends_its_own_joints() {
        let angles: Vec<f32> = SMALL
            .angles(&Bend {
                pelvis: 3.0,
                ..Bend::default()
            })
            .collect();
        assert_eq!(angles[..3], [0.0; 3]);
        assert!(close(angles[3], 3.0));
    }

    #[test]
    fn an_unreadable_bend_leaves_the_column_straight() {
        assert_eq!(back(f32::NAN), [0.0; 4]);
    }
}
