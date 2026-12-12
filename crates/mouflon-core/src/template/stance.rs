//! Le squelette debout : où est chaque articulation d'un animal qui se tient
//! d'aplomb, d'après les mesures de sa race.
//!
//! La race donne ce qui se mesure sur l'animal ([`Measures`]) ; l'espèce
//! donne les proportions de ses os et la façon dont elle se tient
//! ([`Build`]). De là, tout se pose de proche en proche. Les canons montent
//! du sol : le boulet, le carpe et le jarret sont mesurés. Le haut de
//! l'omoplate est sous le garrot, le bassin sous la croupe. Entre les deux,
//! le haut de chaque patte (l'omoplate, le bras et l'avant-bras ; le bassin,
//! la cuisse et la jambe) garde les proportions de l'espèce et prend la
//! taille qui le fait tenir là : un animal court sur pattes a les canons
//! courts que dit sa race, pas un corps rapetissé. Puis la colonne, d'un bout
//! à l'autre, vertèbre par vertèbre, chacune de sa longueur. L'encolure part
//! du dos avec la forme qu'on lui a mesurée au repos, et plie de ce qu'il
//! faut, chaque articulation pour sa part, pour porter la nuque à sa hauteur.
//!
//! Le repère est celui des dessins : l'animal de profil, la tête vers les x
//! croissants, y vers le bas, le sol à y = 0. L'origine est sous la pointe de
//! la fesse. Les longueurs sont dans l'unité des mesures (le centimètre).

use super::{Bend, Digits, LongBones, Region, Segment, SegmentMass, Spine, center_of_mass};
use crate::math::Vec2;

/// Ce qui se mesure sur un animal debout, à l'os (sans la laine), toutes les
/// longueurs dans la même unité.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measures {
    /// Hauteur au garrot.
    pub withers: f32,
    /// Hauteur à la croupe.
    pub croup: f32,
    /// Profondeur de poitrine, du garrot au sternum.
    pub chest_depth: f32,
    /// Longueur du corps, de la pointe de l'épaule à la pointe de la fesse.
    pub body_length: f32,
    /// Longueur de la tête, de la nuque au bout du nez.
    pub head_length: f32,
    /// Hauteur de la nuque, la tête portée comme au repos.
    pub poll: f32,
    /// Longueur de la queue.
    pub tail_length: f32,
    /// Hauteur du carpe (le « genou » de devant), en son milieu.
    pub carpus: f32,
    /// Hauteur du boulet de devant.
    pub fore_fetlock: f32,
    /// Hauteur de la pointe du jarret.
    pub hock: f32,
    /// Hauteur du boulet de derrière.
    pub hind_fetlock: f32,
}

impl Measures {
    fn all(&self) -> [f32; 11] {
        [
            self.withers,
            self.croup,
            self.chest_depth,
            self.body_length,
            self.head_length,
            self.poll,
            self.tail_length,
            self.carpus,
            self.fore_fetlock,
            self.hock,
            self.hind_fetlock,
        ]
    }

    /// Vrai quand ces mesures peuvent être celles d'un animal : des nombres,
    /// tous positifs, le boulet sous le carpe et sous le jarret, la poitrine
    /// moins profonde que l'animal n'est haut.
    #[must_use]
    pub fn plausible(&self) -> bool {
        self.all().iter().all(|m| m.is_finite() && *m > 0.0)
            && self.fore_fetlock < self.carpus
            && self.hind_fetlock < self.hock
            && self.chest_depth < self.withers
            && self.carpus < self.withers - self.chest_depth
    }
}

/// Comment une espèce est bâtie et se tient debout : ce que les mesures
/// d'une race ne disent pas.
///
/// Les angles sont ceux que font deux os, en degrés (180 : dans le
/// prolongement l'un de l'autre). Les autres chiffres sont des parts d'une
/// longueur nommée.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Build {
    /// Les proportions des pattes, de l'omoplate et du bassin.
    pub bones: LongBones,
    /// Les vertèbres du cou, de la première (l'atlas) à la dernière : la
    /// longueur de chacune avec le disque qui la suit. Seuls comptent leurs
    /// rapports, entre elles et avec celles du dos et des reins.
    pub cervical: &'static [f32],
    /// Les vertèbres du dos, de la même façon.
    pub thoracic: &'static [f32],
    /// Les vertèbres des reins, de la même façon.
    pub lumbar: &'static [f32],
    /// La forme du cou au repos : l'angle que font deux vertèbres voisines à
    /// chacune de ses articulations, du crâne à la première vertèbre du dos,
    /// en degrés (positif : le cou se creuse du côté du dos et se relève
    /// vers la tête).
    pub neck_rest: &'static [f32],
    /// L'angle du coude, entre le bras et l'avant-bras.
    pub elbow: f32,
    /// L'angle du jarret, entre la jambe et le canon. Celui du grasset,
    /// entre la cuisse et la jambe, s'ensuit.
    pub hock: f32,
    /// Les os des doigts. L'angle du paturon sur le sol s'ensuit : les deux
    /// premières phalanges tiennent entre le boulet et l'onglon.
    pub digits: Digits,
    /// L'angle de l'omoplate sur la verticale.
    pub scapula: f32,
    /// L'angle de la face sous l'horizontale, la tête au repos.
    pub face: f32,
    /// L'angle du sacrum sous l'horizontale.
    pub sacrum: f32,
    /// L'angle du bassin sous l'horizontale, de la pointe de la hanche à la
    /// pointe de la fesse.
    pub pelvis: f32,
    /// La longueur du calcanéum, en part de ce qui sépare le jarret du
    /// boulet.
    pub heel: f32,
    /// La pointe de l'épaule en avant de son articulation, en part du bras.
    pub shoulder_point: f32,
    /// Le haut de l'omoplate sous le garrot, puis en avant de lui, en parts
    /// de la profondeur de poitrine.
    pub scapula_top: (f32, f32),
    /// Le milieu des vertèbres sous le dessus du garrot, en part de la
    /// profondeur de poitrine.
    pub column_at_withers: f32,
    /// Le milieu des vertèbres sous le dessus de la croupe, même unité.
    pub column_at_croup: f32,
    /// Le devant de la première vertèbre du dos, en avant du garrot puis
    /// sous lui, en parts de la profondeur de poitrine.
    pub first_thoracic: (f32, f32),
    /// La pointe de la hanche sous le dessus de la croupe, en part de la
    /// profondeur de poitrine.
    pub hip_point: f32,
    /// Le dessus de la croupe, où finit la dernière vertèbre des reins, en
    /// arrière de la pointe de la hanche : en part de ce qui sépare celle-ci
    /// de la pointe de la fesse, d'avant en arrière.
    pub croup: f32,
    /// La hanche le long du bassin, depuis la pointe de la hanche, puis sous
    /// la ligne qui va de cette pointe à celle de la fesse, en parts de la
    /// longueur du bassin.
    pub hip: (f32, f32),
    /// L'articulation du crâne sous le dessus de la nuque, en part de la
    /// longueur de la tête.
    pub nape: f32,
}

/// Une patte de devant, de haut en bas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ForeLimb {
    /// Le haut de l'omoplate.
    pub scapula: Vec2,
    pub shoulder: Vec2,
    pub elbow: Vec2,
    pub carpus: Vec2,
    pub fetlock: Vec2,
    /// Le paturon : l'articulation des deux premières phalanges.
    pub pastern: Vec2,
    /// L'articulation de la troisième phalange, dans l'onglon.
    pub coffin: Vec2,
    /// Le bout de l'onglon, au sol.
    pub toe: Vec2,
}

/// Une patte de derrière, de haut en bas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HindLimb {
    pub hip: Vec2,
    pub stifle: Vec2,
    /// L'articulation du jarret (sa pointe est plus haut, en arrière).
    pub hock: Vec2,
    pub fetlock: Vec2,
    /// Le paturon : l'articulation des deux premières phalanges.
    pub pastern: Vec2,
    /// L'articulation de la troisième phalange, dans l'onglon.
    pub coffin: Vec2,
    /// Le bout de l'onglon, au sol.
    pub toe: Vec2,
}

/// Le squelette d'un animal debout, de profil.
#[derive(Clone, Debug, PartialEq)]
pub struct Stance {
    /// Les articulations de la colonne, du crâne au sacrum, dans l'ordre de
    /// [`Spine::joints`].
    pub spine: Vec<Vec2>,
    /// Le bout du nez.
    pub muzzle: Vec2,
    /// Le dessus de la nuque.
    pub poll: Vec2,
    /// La base de l'encolure : l'articulation de la dernière vertèbre du cou
    /// avec la première du dos.
    pub neck_base: Vec2,
    /// Le dessus du garrot.
    pub withers: Vec2,
    /// Le dessus de la croupe.
    pub croup: Vec2,
    /// La pointe de l'épaule.
    pub shoulder_point: Vec2,
    /// La pointe de la hanche, le bout du bassin vers l'avant.
    pub hip_point: Vec2,
    /// La pointe de la fesse, son bout vers l'arrière.
    pub buttock: Vec2,
    /// La pointe du jarret.
    pub hock_point: Vec2,
    /// La queue, de son attache (le bout du sacrum) à son bout.
    pub tail: [Vec2; 2],
    /// Ce que l'encolure plie, en plus de sa forme de repos, pour porter la
    /// nuque à sa hauteur, en degrés (positif : vers le dos). Arrêtée à ce
    /// que ses articulations permettent : la nuque est alors moins haute, ou
    /// moins basse, que la mesure.
    pub neck_bend: f32,
    pub fore: ForeLimb,
    pub hind: HindLimb,
}

/// La pointe du jarret au-dessus de son articulation, puis en arrière d'elle,
/// en parts de la longueur du calcanéum (à l'œil : le calcanéum monte en
/// arrière de la jambe, penché).
const HEEL_ABOVE: f32 = 0.6;
const HEEL_BEHIND: f32 = 0.5;

/// L'attache de la queue en avant de la pointe de la fesse, en part de ce
/// qui sépare la croupe de la fesse (à l'œil).
const TAIL_ROOT: f32 = 0.1;

/// Un point à `x` de la pointe de la fesse et à `height` au-dessus du sol,
/// dans un repère où y monte (retourné à la fin).
const fn up(x: f32, height: f32) -> Vec2 {
    Vec2::new(x, height)
}

/// La direction qui fait `degrees` avec la verticale montante, penchée vers
/// la tête si l'angle est positif (repère où y monte).
fn lean(degrees: f32) -> Vec2 {
    let (sin, cos) = degrees.to_radians().sin_cos();
    Vec2::new(sin, cos)
}

fn bezier(curve: &[Vec2; 4], t: f32) -> Vec2 {
    let u = 1.0 - t;
    curve[0] * (u * u * u)
        + curve[1] * (3.0 * u * u * t)
        + curve[2] * (3.0 * u * t * t)
        + curve[3] * (t * t * t)
}

const STEPS: usize = 256;

/// La longueur d'une courbe depuis son début, à chacun de ses pas.
fn lengths(curve: &[Vec2; 4]) -> [f32; STEPS + 1] {
    let mut lengths = [0.0_f32; STEPS + 1];
    let mut previous = curve[0];
    for step in 1..=STEPS {
        let point = bezier(curve, step as f32 / STEPS as f32);
        lengths[step] = lengths[step - 1] + (point - previous).length();
        previous = point;
    }
    lengths
}

fn length(curve: &[Vec2; 4]) -> f32 {
    lengths(curve)[STEPS]
}

/// Les parts d'une longueur où finit chacun de ces morceaux, mis bout à
/// bout.
fn ends(pieces: &[f32]) -> impl Iterator<Item = f32> + '_ {
    let total: f32 = pieces.iter().sum();
    let mut done = 0.0;
    pieces.iter().map(move |piece| {
        done += piece;
        done / total
    })
}

/// Les points d'une courbe aux parts `marks` de sa longueur (croissantes, de
/// 0 à 1).
fn along(curve: &[Vec2; 4], marks: &[f32]) -> Vec<Vec2> {
    let lengths = lengths(curve);
    let total = lengths[STEPS];
    let mut step = 1;
    marks
        .iter()
        .map(|mark| {
            let wanted = mark.clamp(0.0, 1.0) * total;
            while step < STEPS && lengths[step] < wanted {
                step += 1;
            }
            let span = lengths[step] - lengths[step - 1];
            let part = if span > 0.0 {
                (wanted - lengths[step - 1]) / span
            } else {
                0.0
            };
            bezier(curve, (step as f32 - 1.0 + part) / STEPS as f32)
        })
        .collect()
}

impl Stance {
    /// Pose le squelette d'un animal de ces mesures. Rien si les mesures ne
    /// peuvent pas être celles d'un animal, ou si la colonne et le bâti ne
    /// parlent pas du même nombre de vertèbres.
    #[must_use]
    pub fn new(measures: &Measures, build: &Build, spine: &Spine) -> Option<Self> {
        let (cervical, thoracic, lumbar) = (
            build.cervical.len(),
            build.thoracic.len(),
            build.lumbar.len(),
        );
        let lengths = [build.cervical, build.thoracic, build.lumbar];
        let sound = lengths.iter().all(|region| {
            region
                .iter()
                .all(|length| length.is_finite() && *length > 0.0)
        });
        let count = |region| {
            spine
                .joints()
                .iter()
                .filter(|joint| joint.region == region)
                .count()
        };
        let agree = build.neck_rest.len() == cervical + 1
            && count(Region::Poll) == 2
            && count(Region::Neck) + 1 == cervical
            && count(Region::Back) + 1 == thoracic
            && count(Region::Loins) == lumbar
            && count(Region::Pelvis) == 1;
        if !measures.plausible() || !agree || !sound || cervical < 3 || lumbar == 0 {
            return None;
        }
        let m = measures;
        let bones = &build.bones;

        // La patte de derrière. La pointe du jarret est le bout du
        // calcanéum, au-dessus et en arrière de l'articulation : on en retire
        // le levier pour trouver l'articulation et le canon. D'aplomb, la
        // pointe du jarret est sous la pointe de la fesse et le canon est
        // vertical ; la jambe en part, penchée de l'angle du jarret.
        let up_heel = HEEL_ABOVE * build.heel;
        let hock_height = (m.hock + up_heel * m.hind_fetlock) / (1.0 + up_heel);
        let metatarsal = hock_height - m.hind_fetlock;
        let hock = up(HEEL_BEHIND * build.heel * metatarsal, hock_height);
        let hind_fetlock = up(hock.x, m.hind_fetlock);
        let shank = lean(180.0 - build.hock);

        // Le bassin pend sous la croupe : la pointe de la hanche à sa
        // hauteur, la pointe de la fesse plus bas, à l'origine, et la hanche
        // entre les deux. Le bassin, la cuisse et la jambe grandissent
        // ensemble, dans les rapports de l'espèce : on cherche la taille où
        // la cuisse tient juste entre la hanche et le grasset. Trop petits,
        // il reste un vide ; à la taille où le grasset monterait jusqu'à la
        // pointe de la hanche, ils se croisent.
        let hip_point_height = m.croup - build.hip_point * m.chest_depth;
        let (slope_sin, slope_cos) = build.pelvis.to_radians().sin_cos();
        let pelvis = |size: f32| {
            let length = size * bones.pelvis;
            let hip_point = up(length * slope_cos, hip_point_height);
            let buttock = up(0.0, hip_point_height - length * slope_sin);
            let hip = hip_point
                + (buttock - hip_point) * build.hip.0
                + up(slope_sin, -slope_cos) * (build.hip.1 * length);
            (hip_point, buttock, hip)
        };
        let gap = |size: f32| {
            let stifle = hock + shank * (size * bones.tibia);
            (stifle - pelvis(size).2).length() - size * bones.femur
        };
        let (mut small, mut large) = (
            0.0,
            (hip_point_height - hock_height) / (bones.tibia * shank.y),
        );
        if !(large.is_finite() && large > 0.0 && gap(large) < 0.0) {
            return None;
        }
        for _ in 0..40 {
            let size = 0.5 * (small + large);
            if gap(size) > 0.0 {
                small = size;
            } else {
                large = size;
            }
        }
        let size = 0.5 * (small + large);
        let (hip_point, buttock, hip) = pelvis(size);
        let stifle = hock + shank * (size * bones.tibia);

        // La patte de devant : le canon et l'avant-bras à la verticale, le
        // bras penché vers l'avant jusqu'à l'épaule, dont la pointe est au
        // bout du corps, l'omoplate couchée vers l'arrière jusque sous le
        // garrot. L'avant-bras, le bras et l'omoplate, dans les rapports de
        // l'espèce, prennent la taille qui porte le haut de l'omoplate à sa
        // hauteur.
        let scapula_height = m.withers - build.scapula_top.0 * m.chest_depth;
        let arm = lean(180.0 - build.elbow);
        let blade = lean(-build.scapula);
        let size = (scapula_height - m.carpus)
            / (bones.radius + bones.humerus * arm.y + bones.scapula * blade.y);
        if !(size.is_finite() && size > 0.0) {
            return None;
        }
        let (radius, humerus) = (size * bones.radius, size * bones.humerus);
        let shoulder_x = m.body_length - build.shoulder_point * humerus;
        let elbow = up(shoulder_x - arm.x * humerus, m.carpus + radius);
        let shoulder = elbow + arm * humerus;
        let scapula = shoulder + blade * (size * bones.scapula);
        let fore_fetlock = up(elbow.x, m.fore_fetlock);

        // Les doigts : les deux premières phalanges, bout à bout, descendent
        // du boulet à l'articulation de la troisième, qui est à sa hauteur
        // dans l'onglon ; le paturon prend la pente qu'il faut pour cela.
        let first = size * bones.metacarpal * build.digits.first;
        let digit = |fetlock: Vec2| {
            let reach = first * (1.0 + build.digits.second);
            let sine = ((fetlock.y - first * build.digits.third.0) / reach).clamp(0.0, 1.0);
            let down = up((1.0 - sine * sine).sqrt(), -sine);
            let coffin = fetlock + down * reach;
            (
                fetlock + down * first,
                coffin,
                up(coffin.x + first * build.digits.third.1, 0.0),
            )
        };
        let (pastern, coffin, toe) = digit(fore_fetlock);
        let fore = ForeLimb {
            scapula,
            shoulder,
            elbow,
            carpus: up(elbow.x, m.carpus),
            fetlock: fore_fetlock,
            pastern,
            coffin,
            toe,
        };
        let (pastern, coffin, toe) = digit(hind_fetlock);
        let hind = HindLimb {
            hip,
            stifle,
            hock,
            fetlock: hind_fetlock,
            pastern,
            coffin,
            toe,
        };

        // Le garrot est au-dessus du haut de l'omoplate, un peu en arrière ;
        // la croupe, un peu en arrière de la pointe de la hanche.
        let withers = up(scapula.x - build.scapula_top.1 * m.chest_depth, m.withers);
        let croup = up(
            hip_point.x + (buttock.x - hip_point.x) * build.croup,
            m.croup,
        );
        let column_at_withers = withers - up(0.0, build.column_at_withers * m.chest_depth);
        let last_lumbar = croup - up(0.0, build.column_at_croup * m.chest_depth);
        let first_thoracic = withers
            + up(
                build.first_thoracic.0 * m.chest_depth,
                -build.first_thoracic.1 * m.chest_depth,
            );

        // Le dos et les reins : de la première vertèbre du dos au sacrum, une
        // courbe qui monte vers le garrot puis file sous la ligne du dos.
        let reach = (first_thoracic - last_lumbar).length();
        let rising = (column_at_withers - first_thoracic).normalize_or_zero();
        let level = (column_at_withers - last_lumbar).normalize_or_zero();
        let trunk = [
            first_thoracic,
            first_thoracic + rising * (0.3 * reach),
            last_lumbar + level * (0.45 * reach),
            last_lumbar,
        ];
        let trunk_vertebrae = [build.thoracic, build.lumbar].concat();
        let trunk_marks: Vec<f32> = ends(&trunk_vertebrae).collect();

        // L'encolure : ses vertèbres ont leur longueur, dans le rapport de
        // l'espèce avec celles du dos et des reins. Elles partent de la
        // première vertèbre du dos, dans son prolongement, avec la forme
        // mesurée au repos ; puis l'encolure plie, chaque articulation pour
        // sa part, jusqu'à porter la nuque à sa hauteur (on cherche de
        // combien, entre ses deux butées).
        let neck_chain = length(&trunk) * build.cervical.iter().sum::<f32>()
            / trunk_vertebrae.iter().sum::<f32>();
        let scale = neck_chain / build.cervical.iter().sum::<f32>();
        let level = (-rising.y).atan2(-rising.x);
        let neck = |bend: f32| -> Vec<Vec2> {
            let asked = Bend {
                neck: bend,
                ..Bend::default()
            };
            let shares: Vec<f32> = spine.angles(&asked).take(cervical + 1).collect();
            let (mut heading, mut joint) = (level, first_thoracic);
            let mut joints = vec![joint];
            for vertebra in (0..cervical).rev() {
                heading += (build.neck_rest[vertebra + 1] + shares[vertebra + 1]).to_radians();
                let (sin, cos) = heading.sin_cos();
                joint += Vec2::new(cos, sin) * (build.cervical[vertebra] * scale);
                joints.push(joint);
            }
            joints.reverse();
            joints
        };
        let skull_height = m.poll - build.nape * m.head_length;
        let range = spine.range(Region::Neck);
        let (mut low, mut high) = (-range.flexion, range.extension);
        for _ in 0..32 {
            let bend = 0.5 * (low + high);
            if neck(bend)[0].y < skull_height {
                low = bend;
            } else {
                high = bend;
            }
        }
        let neck_bend = 0.5 * (low + high);
        let mut column = neck(neck_bend);
        let skull = column[0];
        let poll = skull + up(0.0, build.nape * m.head_length);
        let face = lean(90.0 + build.face);
        let muzzle = poll + face * m.head_length;

        column.extend(along(&trunk, &trunk_marks));

        // Le sacrum et les premières vertèbres de la queue descendent
        // jusqu'au-dessus de la pointe de la fesse : la queue s'y détache, et
        // pend.
        let run = (1.0 - TAIL_ROOT) * croup.x / build.sacrum.to_radians().cos();
        let tail_root = last_lumbar + lean(-90.0 - build.sacrum) * run;
        let tail_tip = tail_root + lean(-170.0) * m.tail_length;

        let flip = |point: Vec2| Vec2::new(point.x, -point.y);
        Some(Self {
            spine: column.into_iter().map(flip).collect(),
            muzzle: flip(muzzle),
            poll: flip(poll),
            neck_base: flip(first_thoracic),
            withers: flip(withers),
            croup: flip(croup),
            shoulder_point: flip(up(m.body_length, shoulder.y)),
            hip_point: flip(hip_point),
            buttock: flip(buttock),
            hock_point: flip(up(0.0, m.hock)),
            tail: [flip(tail_root), flip(tail_tip)],
            neck_bend,
            fore: ForeLimb {
                scapula: flip(fore.scapula),
                shoulder: flip(fore.shoulder),
                elbow: flip(fore.elbow),
                carpus: flip(fore.carpus),
                fetlock: flip(fore.fetlock),
                pastern: flip(fore.pastern),
                coffin: flip(fore.coffin),
                toe: flip(fore.toe),
            },
            hind: HindLimb {
                hip: flip(hind.hip),
                stifle: flip(hind.stifle),
                hock: flip(hind.hock),
                fetlock: flip(hind.fetlock),
                pastern: flip(hind.pastern),
                coffin: flip(hind.coffin),
                toe: flip(hind.toe),
            },
        })
    }
}

impl Stance {
    /// La ligne de repère d'une partie du corps pesée à part, sur ce
    /// squelette : celle le long de laquelle son centre de gravité est donné
    /// ([`SegmentMass`]). Un morceau de patte va d'une articulation à la
    /// suivante. L'aile de l'atlas est prise au milieu de l'atlas, et le
    /// repère de la joue au milieu de la tête, entre le crâne et le bout du
    /// nez : le squelette de profil ne les a pas.
    #[must_use]
    pub fn line(&self, segment: Segment) -> (Vec2, Vec2) {
        let atlas = (self.spine[0] + self.spine[1]) * 0.5;
        match segment {
            Segment::Trunk => (self.tail[0], self.neck_base),
            Segment::Tail => (self.tail[0], self.tail[1]),
            Segment::Head => (atlas, (self.spine[0] + self.muzzle) * 0.5),
            Segment::Neck => (self.neck_base, atlas),
            Segment::Scapula => (self.fore.scapula, self.fore.shoulder),
            Segment::Brachium => (self.fore.shoulder, self.fore.elbow),
            Segment::Antebrachium => (self.fore.elbow, self.fore.carpus),
            Segment::Metacarpus => (self.fore.carpus, self.fore.fetlock),
            Segment::ForeDigit => (self.fore.fetlock, self.fore.toe),
            Segment::Thigh => (self.hind.hip, self.hind.stifle),
            Segment::Crus => (self.hind.stifle, self.hind.hock),
            Segment::Metatarsus => (self.hind.hock, self.hind.fetlock),
            Segment::HindDigit => (self.hind.fetlock, self.hind.toe),
        }
    }

    /// Le centre de gravité de l'animal debout, d'après ce que pèse chacune
    /// de ses parties, les morceaux de pattes comptés des deux côtés. Rien
    /// si ces parties ne pèsent rien.
    #[must_use]
    pub fn center_of_mass(&self, masses: &[SegmentMass]) -> Option<Vec2> {
        center_of_mass(masses.iter().map(|part| {
            let (from, to) = self.line(part.segment);
            let sides = if part.segment.paired() { 2.0 } else { 1.0 };
            (sides * part.mass, part.center(from, to))
        }))
    }

    /// La part du poids que portent les pattes de devant, l'animal immobile :
    /// là où tombe son centre de gravité entre ses appuis de derrière et de
    /// devant. Chaque pied est pris pour porter sous l'articulation de sa
    /// troisième phalange, dans l'onglon.
    #[must_use]
    pub fn fore_load(&self, masses: &[SegmentMass]) -> Option<f32> {
        let (fore, hind) = (self.fore.coffin.x, self.hind.coffin.x);
        let centre = self.center_of_mass(masses)?;
        (fore > hind).then(|| (centre.x - hind) / (fore - hind))
    }

    /// L'angle des paturons sur le sol, devant puis derrière, en degrés.
    #[must_use]
    pub fn pasterns(&self) -> (f32, f32) {
        let slope = |fetlock: Vec2, coffin: Vec2| {
            let along = coffin - fetlock;
            along.y.atan2(along.x).to_degrees()
        };
        (
            slope(self.fore.fetlock, self.fore.coffin),
            slope(self.hind.fetlock, self.hind.coffin),
        )
    }
}

/// L'angle que font en `joint` les os qui vont vers `a` et vers `b`, en
/// degrés.
#[must_use]
pub fn angle_at(joint: Vec2, a: Vec2, b: Vec2) -> f32 {
    let (to_a, to_b) = (a - joint, b - joint);
    to_a.cross(to_b).atan2(to_a.dot(to_b)).abs().to_degrees()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::template::sheep::{
        BUILD, CERVICAL_LENGTHS, ELBOW, HIP, HOCK, LONG_BONES, LUMBAR_LENGTHS, NECK_REST, SHOULDER,
        SPINE, STIFLE, THORACIC_LENGTHS,
    };
    use crate::template::{Joint, Origin};

    /// Un bélier de 72 cm au garrot, près de terre et long de corps.
    const RAM: Measures = Measures {
        withers: 72.0,
        croup: 73.0,
        chest_depth: 37.0,
        body_length: 87.5,
        head_length: 27.0,
        poll: 68.5,
        tail_length: 21.0,
        carpus: 20.8,
        fore_fetlock: 6.5,
        hock: 23.9,
        hind_fetlock: 6.5,
    };

    fn ram() -> Stance {
        Stance::new(&RAM, &BUILD, &SPINE).expect("un bélier ordinaire")
    }

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3 * (1.0 + a.abs().max(b.abs()))
    }

    fn bone(a: Vec2, b: Vec2) -> f32 {
        (a - b).length()
    }

    #[test]
    fn a_standing_ram_carries_a_little_more_than_half_its_weight_in_front() {
        use crate::template::WARMBLOOD;
        use crate::template::sheep::MASSES;
        let s = ram();
        // Mesuré au pas : 59 % devant (Kim et Breur 2008), 57 % (Jayes et
        // Alexander 1978). Le squelette debout, pesé partie par partie et
        // porté par ses onglons, en donne un peu plus de la moitié : il lui
        // manque cinq à sept points, sans qu'on l'ait réglé pour s'en
        // approcher (le tronc et l'encolure sont pesés d'après le cheval).
        let load = s.fore_load(&MASSES).expect("des masses");
        assert!((0.50..0.60).contains(&load), "{load}");
        // Le centre de gravité est entre les appuis, plus près de ceux de
        // devant, sous le dos et au-dessus du ventre.
        let centre = s.center_of_mass(&MASSES).expect("des masses");
        assert!(centre.x > 0.5 * (s.hind.coffin.x + s.fore.coffin.x));
        assert!(centre.x < s.fore.fetlock.x);
        assert!(-centre.y < 72.0 - 0.24 * 37.0 && -centre.y > 72.0 - 37.0);
        // Les masses du cheval donnent presque la même chose : la patte de
        // derrière du mouton, plus lourde, tire à peine le centre en arrière.
        let horse = s.fore_load(&WARMBLOOD).expect("des masses");
        assert!((load - horse).abs() < 0.01 && load < horse);
        // Sans masse, pas de centre.
        assert_eq!(s.center_of_mass(&[]), None);
        assert_eq!(s.fore_load(&[]), None);
    }

    #[test]
    fn its_head_carried_high_takes_weight_off_the_fore_legs() {
        use crate::template::sheep::MASSES;
        let level = ram().fore_load(&MASSES).expect("des masses");
        let high = Stance::new(&Measures { poll: 86.0, ..RAM }, &BUILD, &SPINE)
            .and_then(|s| s.fore_load(&MASSES))
            .expect("la tête haute");
        assert!(high < level && level - high < 0.03, "{high} {level}");
    }

    #[test]
    fn every_weighed_part_has_its_line_on_the_skeleton() {
        use crate::template::sheep::MASSES;
        let s = ram();
        for part in &MASSES {
            let (from, to) = s.line(part.segment);
            assert!(bone(from, to) > 1.0, "{:?}", part.segment);
        }
        // Le tronc va de l'attache de la queue à la base de l'encolure, qui
        // est une articulation de la colonne ; les morceaux de pattes se
        // suivent.
        assert_eq!(s.line(Segment::Trunk), (s.tail[0], s.neck_base));
        assert!(s.spine.contains(&s.neck_base));
        assert_eq!(s.line(Segment::Thigh).1, s.line(Segment::Crus).0);
        assert_eq!(s.line(Segment::Brachium).1, s.line(Segment::Antebrachium).0);
    }

    #[test]
    fn its_digits_hold_between_the_fetlock_and_the_ground() {
        let s = ram();
        for (fetlock, pastern, coffin, toe) in [
            (s.fore.fetlock, s.fore.pastern, s.fore.coffin, s.fore.toe),
            (s.hind.fetlock, s.hind.pastern, s.hind.coffin, s.hind.toe),
        ] {
            // Les deux premières phalanges se suivent, la deuxième vaut 0,63
            // fois la première ; la troisième est dans l'onglon, au-dessus
            // du sol, en arrière de la pointe.
            let (first, second) = (bone(fetlock, pastern), bone(pastern, coffin));
            assert!(near(second, 0.63 * first), "{first} {second}");
            assert!(near(bone(fetlock, coffin), first + second));
            assert!(near(-coffin.y, 0.45 * first) && near(toe.x - coffin.x, 0.9 * first));
            assert!(pastern.x > fetlock.x && coffin.x > pastern.x && toe.x > coffin.x);
            // La première phalange : 0,29 fois le canon des tableaux, quatre
            // centimètres chez ce bélier.
            assert!((3.9..4.4).contains(&first), "{first}");
        }
        // Le paturon fait avec le sol l'angle du devant d'un onglon : entre
        // 37 et 54° dans les mesures.
        let (fore, hind) = s.pasterns();
        assert!(
            (37.0..54.0).contains(&fore) && near(fore, hind),
            "{fore} {hind}"
        );
        // Un boulet plus haut redresse le paturon, jusqu'à la verticale ;
        // plus bas, il le couche.
        let tall = Stance::new(
            &Measures {
                fore_fetlock: 7.5,
                ..RAM
            },
            &BUILD,
            &SPINE,
        )
        .expect("debout");
        assert!(tall.pasterns().0 > fore + 8.0);
        let tiptoe = Stance::new(
            &Measures {
                fore_fetlock: 12.0,
                ..RAM
            },
            &BUILD,
            &SPINE,
        )
        .expect("debout");
        assert!(near(tiptoe.pasterns().0, 90.0));
    }

    #[test]
    fn a_standing_sheep_touches_the_ground_and_keeps_its_measures() {
        let s = ram();
        assert_eq!(s.fore.toe.y, 0.0);
        assert_eq!(s.hind.toe.y, 0.0);
        assert!(near(s.withers.y, -72.0) && near(s.croup.y, -73.0));
        assert!(near(s.fore.carpus.y, -20.8) && near(s.fore.fetlock.y, -6.5));
        assert!(near(s.hind.fetlock.y, -6.5) && near(s.hock_point.y, -23.9));
        assert!(near(s.poll.y, -68.5));
        assert!(near(bone(s.muzzle, s.poll), 27.0));
        assert!(near(bone(s.tail[0], s.tail[1]), 21.0));
        // Le corps va de la pointe de la fesse à la pointe de l'épaule, et la
        // pointe du jarret est à l'aplomb de la fesse.
        assert_eq!(s.buttock.x, 0.0);
        assert_eq!(s.hock_point.x, 0.0);
        assert!(near(s.shoulder_point.x, 87.5));
        // La tête est devant, la queue derrière, le dos entre les pattes.
        assert!(s.muzzle.x > s.poll.x && s.poll.x > s.withers.x);
        assert!(s.withers.x > s.croup.x && s.croup.x > s.tail[0].x);
        assert!(s.fore.elbow.x > s.hind.stifle.x);
        // Le haut de l'omoplate est sous le garrot ; le bassin descend de la
        // pointe de la hanche, sous la croupe, à la pointe de la fesse, la
        // hanche entre les deux, sous la ligne qui les joint.
        assert!(s.fore.scapula.y > s.withers.y && s.fore.scapula.y < s.fore.shoulder.y);
        assert!(s.croup.x < s.hip_point.x && s.hip_point.y > s.croup.y);
        assert!(s.buttock.y > s.hip_point.y);
        assert!(s.hind.hip.x > 0.0 && s.hind.hip.x < s.croup.x);
        // La pointe de la fesse est à peu près à la hauteur de la hanche.
        let pelvis = bone(s.hip_point, s.buttock);
        assert!((s.buttock.y - s.hind.hip.y).abs() < 0.1 * pelvis);
        let along = (s.hind.hip.x - s.buttock.x) / (s.hip_point.x - s.buttock.x);
        assert!(s.hind.hip.y > s.buttock.y + along * (s.hip_point.y - s.buttock.y));
    }

    #[test]
    fn the_top_of_each_leg_keeps_the_proportions_of_the_species() {
        let s = ram();
        let b = LONG_BONES;
        let humerus = bone(s.fore.shoulder, s.fore.elbow);
        assert!(near(
            bone(s.fore.scapula, s.fore.shoulder) / humerus,
            b.scapula / b.humerus
        ));
        assert!(near(
            bone(s.fore.elbow, s.fore.carpus) / humerus,
            b.radius / b.humerus
        ));
        let femur = bone(s.hind.hip, s.hind.stifle);
        assert!(near(
            bone(s.hip_point, s.buttock) / femur,
            b.pelvis / b.femur
        ));
        assert!(near(
            bone(s.hind.stifle, s.hind.hock) / femur,
            b.tibia / b.femur
        ));
    }

    #[test]
    fn its_cannons_are_those_of_the_animal_not_of_the_species() {
        // Ce bélier a les canons que sa race lui donne, pas ceux que
        // voudraient les os du haut : devant, un peu plus longs (de moins
        // d'un dixième) ; derrière, plus courts d'un sixième au moins.
        let s = ram();
        let b = LONG_BONES;
        let fore = bone(s.fore.carpus, s.fore.fetlock) / bone(s.fore.elbow, s.fore.carpus);
        let hind = bone(s.hind.hock, s.hind.fetlock) / bone(s.hind.stifle, s.hind.hock);
        assert!(near(bone(s.fore.carpus, s.fore.fetlock), 20.8 - 6.5));
        assert!(
            (fore / (b.metacarpal / b.radius) - 1.0).abs() < 0.1,
            "{fore}"
        );
        assert!(hind < 0.85 * b.metatarsal / b.tibia, "{hind}");
        // Une croupe plus haute allonge la cuisse et la jambe, pas le canon.
        let taller = Stance::new(&Measures { croup: 80.0, ..RAM }, &BUILD, &SPINE).unwrap();
        assert!(bone(taller.hind.hip, taller.hind.stifle) > bone(s.hind.hip, s.hind.stifle));
        assert!(near(
            bone(taller.hind.hock, taller.hind.fetlock),
            bone(s.hind.hock, s.hind.fetlock)
        ));
    }

    #[test]
    fn its_joints_stand_at_the_angles_of_the_species_within_their_limits() {
        let s = ram();
        let shoulder = angle_at(s.fore.shoulder, s.fore.scapula, s.fore.elbow);
        let elbow = angle_at(s.fore.elbow, s.fore.shoulder, s.fore.carpus);
        let hip = angle_at(s.hind.hip, s.hip_point, s.hind.stifle);
        let stifle = angle_at(s.hind.stifle, s.hind.hip, s.hind.hock);
        let hock = angle_at(s.hind.hock, s.hind.stifle, s.hind.fetlock);
        assert!((elbow - BUILD.elbow).abs() < 0.01);
        assert!((hock - BUILD.hock).abs() < 0.01);
        assert!((shoulder - (BUILD.elbow - BUILD.scapula)).abs() < 0.01);
        // Le grasset n'est pas donné : il prend l'angle qui fait tenir la
        // cuisse et la jambe, dans le haut de ce qu'il fait à l'appui quand
        // le mouton marche (de 106 à 140°).
        assert!((125.0..=140.0).contains(&stifle), "{stifle}");
        for (angle, hinge) in [
            (shoulder, SHOULDER),
            (elbow, ELBOW),
            (stifle, STIFLE),
            (hock, HOCK),
        ] {
            assert_eq!(hinge.clamp(angle), angle);
        }
        // La hanche, entre le bassin et la cuisse, est près de son
        // ouverture complète.
        assert!(hip > HIP.flexed, "{hip}");
    }

    #[test]
    fn a_higher_or_lower_croup_and_hock_keep_the_stifle_inside_its_limits() {
        for croup in [55.0, 62.0, 73.0, 85.0, 100.0] {
            for hock in [16.0, 23.9, 32.0] {
                let measures = Measures { croup, hock, ..RAM };
                let s = Stance::new(&measures, &BUILD, &SPINE).expect("un animal possible");
                let stifle = angle_at(s.hind.stifle, s.hind.hip, s.hind.hock);
                assert!((115.0..=142.0).contains(&stifle), "{croup} {hock} {stifle}");
                assert_eq!(STIFLE.clamp(stifle), stifle);
                // La hanche reste entre le jarret et la croupe.
                assert!(s.hind.hip.y < s.hind.stifle.y && s.hind.hip.y > s.croup.y);
            }
        }
    }

    #[test]
    fn its_column_has_one_point_for_each_joint_from_skull_to_sacrum() {
        let s = ram();
        assert_eq!(s.spine.len(), SPINE.joints().len());
        let first = |name: &str| {
            let index = SPINE.joints().iter().position(|joint| joint.name == name);
            s.spine[index.unwrap()]
        };
        // Le crâne s'articule sous la nuque ; le dos file vers l'arrière.
        assert!(first("crâne–C1").y > s.poll.y);
        let trunk = &s.spine[7..];
        assert!(trunk.windows(2).all(|pair| pair[1].x < pair[0].x));
        // Chaque vertèbre du dos et des reins a la longueur que lui donne
        // l'espèce, à l'échelle de l'animal (la corde d'un arc est un peu
        // plus courte que lui).
        let steps: Vec<f32> = trunk
            .windows(2)
            .map(|pair| bone(pair[0], pair[1]))
            .collect();
        let measured = [THORACIC_LENGTHS.as_slice(), LUMBAR_LENGTHS.as_slice()].concat();
        assert_eq!(steps.len(), measured.len());
        let scale = steps.iter().sum::<f32>() / measured.iter().sum::<f32>();
        for (step, length) in steps.iter().zip(&measured) {
            assert!(
                (step / (scale * length) - 1.0).abs() < 0.02,
                "{step} {length}"
            );
        }
    }

    #[test]
    fn its_neck_keeps_the_length_of_each_vertebra_and_its_shape_at_rest() {
        let s = ram();
        let neck = &s.spine[..8];
        let steps: Vec<f32> = neck.windows(2).map(|pair| bone(pair[0], pair[1])).collect();
        // Le cou a sa part de la longueur du dos et des reins, et chaque
        // vertèbre la sienne : l'atlas court, l'axis la plus longue.
        let sum = |lengths: &[f32]| lengths.iter().sum::<f32>();
        let scale = sum(&steps) / sum(&CERVICAL_LENGTHS);
        for (step, length) in steps.iter().zip(&CERVICAL_LENGTHS) {
            assert!(
                (step / (scale * length) - 1.0).abs() < 1e-3,
                "{step} {length}"
            );
        }
        let longest = steps.iter().copied().fold(0.0, f32::max);
        assert_eq!(steps[1], longest);
        // Ce bélier porte la nuque là où la forme de repos la met, à
        // quelques degrés près (moins de huit, quand le cou peut en plier
        // quarante) : d'une vertèbre à la suivante, le cou tourne de l'angle
        // mesuré, plus sa part de ces quelques degrés.
        assert!(s.neck_bend.abs() < 8.0, "{}", s.neck_bend);
        let asked = Bend {
            neck: s.neck_bend,
            ..Bend::default()
        };
        let shares: Vec<f32> = SPINE.angles(&asked).collect();
        let heading = |from: Vec2, to: Vec2| (from.y - to.y).atan2(to.x - from.x).to_degrees();
        for joint in 1..7 {
            let turn =
                heading(neck[joint], neck[joint - 1]) - heading(neck[joint + 1], neck[joint]);
            let wanted = NECK_REST[joint] + shares[joint];
            assert!((turn - wanted).abs() < 0.01, "{joint} : {turn} {wanted}");
        }
        // Le cou se relève vers la tête, surtout à sa base.
        assert!(neck[0].y < neck[7].y);
        assert!(heading(neck[6], neck[5]) > heading(neck[7], neck[6]) + 15.0);
    }

    #[test]
    fn a_poll_carried_higher_bends_the_neck_up_as_far_as_its_joints_allow() {
        let carried = |poll: f32| Stance::new(&Measures { poll, ..RAM }, &BUILD, &SPINE).unwrap();
        let (low, rest, high) = (carried(60.0), ram(), carried(76.0));
        assert!(low.neck_bend < rest.neck_bend && rest.neck_bend < high.neck_bend);
        assert!(near(low.poll.y, -60.0) && near(high.poll.y, -76.0));
        // Plus haut que le cou ne peut : il s'arrête à sa butée, et la nuque
        // reste en dessous de la mesure.
        let range = SPINE.range(Region::Neck);
        let beyond = carried(110.0);
        assert!(near(beyond.neck_bend, range.extension));
        assert!(beyond.poll.y > -110.0 && beyond.poll.y < high.poll.y);
        let under = carried(20.0);
        assert!(near(under.neck_bend, -range.flexion));
        assert!(under.poll.y < -20.0);
    }

    #[test]
    fn a_sheep_twice_as_large_is_the_same_sheep_twice_as_large() {
        let mut large = RAM;
        for (twice, once) in [
            (&mut large.withers, RAM.withers),
            (&mut large.croup, RAM.croup),
            (&mut large.chest_depth, RAM.chest_depth),
            (&mut large.body_length, RAM.body_length),
            (&mut large.head_length, RAM.head_length),
            (&mut large.poll, RAM.poll),
            (&mut large.tail_length, RAM.tail_length),
            (&mut large.carpus, RAM.carpus),
            (&mut large.fore_fetlock, RAM.fore_fetlock),
            (&mut large.hock, RAM.hock),
            (&mut large.hind_fetlock, RAM.hind_fetlock),
        ] {
            *twice = 2.0 * once;
        }
        let (small, large) = (ram(), Stance::new(&large, &BUILD, &SPINE).unwrap());
        for (a, b) in small.spine.iter().zip(&large.spine) {
            assert!(near(2.0 * a.x, b.x) && near(2.0 * a.y, b.y));
        }
        assert!(near(2.0 * small.fore.shoulder.y, large.fore.shoulder.y));
        assert!(near(2.0 * small.hind.hip.x, large.hind.hip.x));
    }

    #[test]
    fn measures_that_cannot_be_an_animal_give_no_skeleton() {
        for wrong in [
            Measures {
                withers: f32::NAN,
                ..RAM
            },
            Measures {
                tail_length: 0.0,
                ..RAM
            },
            Measures {
                croup: -73.0,
                ..RAM
            },
            Measures {
                fore_fetlock: 25.0,
                ..RAM
            },
            Measures { hock: 5.0, ..RAM },
            // Une croupe plus basse que le jarret : pas de place pour la
            // cuisse.
            Measures { croup: 24.0, ..RAM },
            Measures {
                chest_depth: 80.0,
                ..RAM
            },
            Measures {
                body_length: f32::INFINITY,
                ..RAM
            },
        ] {
            assert_eq!(Stance::new(&wrong, &BUILD, &SPINE), None);
        }
    }

    #[test]
    fn a_column_of_another_species_gives_no_skeleton() {
        const SHORT: Spine = Spine::new(&[Joint {
            name: "a–b",
            region: Region::Back,
            flexion: 1.0,
            extension: 1.0,
            slack_flexion: 0.0,
            slack_extension: 0.0,
            origin: Origin::Measured,
        }]);
        assert_eq!(Stance::new(&RAM, &BUILD, &SHORT), None);
    }
}
