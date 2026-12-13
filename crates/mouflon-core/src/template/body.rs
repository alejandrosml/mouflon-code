//! Le corps nu d'un animal debout, de profil : la peau posée sur le
//! squelette, sans laine ni poil.
//!
//! Chaque morceau du corps est un contour fermé, donné par les points où
//! passe une courbe lisse ([`smooth`]). Les morceaux se recouvrent : c'est
//! leur réunion qui fait la silhouette. Ce qui est mesuré vient du squelette
//! ([`Stance`]) et des mesures de l'animal ([`Measures`]) : la ligne du
//! dessus, le dessous de la poitrine, les articulations. La tête est celle
//! du crâne de l'espèce ([`Skull`]). Ce qui habille les os vient de la race
//! ([`Flesh`]).
//!
//! Les écarts qui ne dépendent pas de la race (la peau sur une pointe d'os,
//! le poitrail en avant de la pointe de l'épaule) sont écrits ici en
//! centimètres d'un animal de 37 cm de profondeur de poitrine, posés à l'œil
//! sur un bélier, et suivent la taille de l'animal.

use super::{Measures, Stance};
use crate::Vec2;

/// La profondeur de poitrine, en centimètres, de l'animal sur lequel les
/// écarts fixes de ce module ont été posés.
pub(super) const REFERENCE_DEPTH: f32 = 37.0;

/// La laine la plus épaisse que porte une patte, en centimètres d'un animal
/// de taille de référence : même en longue laine, la patte reste une
/// colonne (le Nez noir du Valais : des colonnes de 8 à 15 cm, laine
/// comprise, sur les photos).
const LEG_WOOL: f32 = 4.5;
/// Les mèches commencent à pendre sous le ventre à cette longueur, et y
/// pendent toutes à la même hauteur à celle-ci, en centimètres d'un animal
/// de taille de référence.
const HANGING: (f32, f32) = (5.0, 11.0);

/// La tête d'une espèce, de profil, bouche fermée. Tout est en parts de la
/// longueur de la tête : le long de la ligne qui va de la nuque au bout du
/// nez, puis en travers, vers la ganache (le front, de l'autre côté de cette
/// ligne, est en négatif).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Skull {
    /// Le contour de la tête, peau comprise : de la nuque au bout du nez par
    /// le front, puis retour par le menton et la ganache.
    pub outline: &'static [(f32, f32)],
    /// La hauteur de ce contour là où la tête est la plus haute, du front à
    /// la ganache.
    pub height: f32,
    /// Sa hauteur au bout du museau, du nez au menton.
    pub muzzle: f32,
    /// Le milieu de l'œil.
    pub eye: (f32, f32),
    /// L'ouverture de l'œil entre les paupières : sa longueur, puis sa
    /// hauteur.
    pub eye_opening: (f32, f32),
    /// La charnière de la mâchoire du bas.
    pub jaw_hinge: (f32, f32),
    /// La racine de l'oreille.
    pub ear: (f32, f32),
    /// Le naseau.
    pub nostril: (f32, f32),
    /// La bouche fermée : son devant, puis son coin.
    pub mouth: [(f32, f32); 2],
    /// Le contour de la mâchoire du bas, joue comprise, bouche fermée : de
    /// sa charnière au menton par l'angle de la ganache, puis retour par la
    /// bouche et la rangée des dents.
    pub mandible: &'static [(f32, f32)],
    /// De combien la mâchoire du bas peut tourner autour de sa charnière
    /// pour ouvrir la bouche, en degrés.
    pub gape: f32,
    /// Le contour du haut de la tête sans la mâchoire du bas : le crâne et
    /// la mâchoire du haut, jusqu'à la bouche.
    pub upper: &'static [(f32, f32)],
    /// Les incisives du bas, au bout de la mâchoire : elles tournent avec
    /// elle.
    pub incisors: &'static [(f32, f32)],
    /// Ce qui leur fait face en haut (chez les ruminants, un bourrelet).
    pub pad: &'static [(f32, f32)],
    /// La langue, sur le plancher de la bouche : elle suit la mâchoire du
    /// bas.
    pub tongue: &'static [(f32, f32)],
    /// Le devant de la base de la corne, sur le crâne : la corne monte de
    /// là, et sa base s'étend vers la nuque.
    pub horn: (f32, f32),
    /// Le bout du nez, nu : la peau du mufle autour des naseaux.
    pub nose: &'static [(f32, f32)],
    /// Le devant de la lèvre du haut, qui se retrousse (le flehmen) : le
    /// devant de la bouche, un point de la bouche plus en arrière, puis son
    /// bord du haut, de l'arrière (elle tourne autour de ce point) à
    /// l'avant.
    pub lip: [(f32, f32); 4],
    /// La gorge, derrière l'angle de la ganache : le dessous de l'encolure
    /// part de là.
    pub throat: (f32, f32),
    /// Le dessus du crâne, en arrière du front : le dessus de l'encolure
    /// arrive là.
    pub crown: (f32, f32),
    /// Le tubercule facial, puis la crête faciale et le bord du bas de
    /// l'arcade zygomatique, d'avant en arrière jusqu'au-dessus de la
    /// charnière : la crête d'où part le masséter.
    pub crest: &'static [(f32, f32)],
    /// Le masséter, la joue : son bord de devant, du tubercule facial au
    /// bord du bas de la mandibule ; ce bord jusqu'à l'angle de la ganache ;
    /// le bord de derrière de la branche montante ; puis la crête, d'arrière
    /// en avant.
    pub masseter: &'static [(f32, f32)],
    /// Le rebord de l'orbite : son devant, son dessus, son derrière, son
    /// dessous.
    pub orbit: [(f32, f32); 4],
    /// La fosse devant l'orbite (la fosse larmière), où la peau se creuse.
    pub lacrimal: (f32, f32),
}

/// Une oreille, vue de profil.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ear {
    /// Sa longueur, en part de la longueur de la tête.
    pub length: f32,
    /// Sa plus grande largeur, en part de sa longueur.
    pub width: f32,
    /// Où elle pointe, en degrés au-dessus de l'horizontale : couchée vers
    /// l'arrière à 0, dressée à 90, pendante en dessous de 0.
    pub carriage: f32,
    /// Ce qu'on voit de sa longueur de profil : presque rien quand elle
    /// pointe vers nous, tout (1) quand elle est à plat contre la tête.
    pub turn: f32,
}

/// La mamelle, vue de profil, en parts de la profondeur de poitrine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Udder {
    /// Sa profondeur, du ventre à son plancher.
    pub depth: f32,
    /// Sa longueur, d'avant en arrière.
    pub length: f32,
    /// La longueur d'un trayon.
    pub teat: f32,
}

/// Une corne, vue de profil : elle part du crâne et s'enroule, sa base
/// vers le haut et l'arrière, sa pointe ramenée en dessous. Les longueurs
/// sont en parts de la longueur de la tête.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Horn {
    /// Sa longueur, le long de sa grande courbure.
    pub length: f32,
    /// Sa largeur à la base, vue de profil.
    pub base: f32,
    /// L'arc qu'elle parcourt de la base à la pointe, en degrés.
    pub sweep: f32,
    /// Ce que devient le rayon de sa spire de la base à la pointe : 1 quand
    /// elle tourne en cercle, moins quand la pointe rentre, plus quand elle
    /// s'écarte.
    pub coil: f32,
    /// Comment elle s'amincit : sa largeur suit la distance à la pointe à
    /// cette puissance.
    pub taper: f32,
    /// D'où elle part : l'angle entre la ligne qui va de la nuque au nez et
    /// la direction où monte sa base, en degrés.
    pub start: f32,
}

impl Horn {
    /// Le contour de la corne : sa grande courbure de la base à la pointe,
    /// puis sa petite courbure en revenant. `base` est le devant de sa base,
    /// `face` la direction du nez, `length` la longueur de la tête.
    #[must_use]
    pub fn outline(&self, base: Vec2, face: Vec2, length: f32) -> Vec<Vec2> {
        const STEPS: usize = 32;
        let long = self.length * length;
        let sweep = self.sweep.to_radians();
        if !(long > 0.0 && sweep > 0.0 && self.coil > 0.0) {
            return Vec::new();
        }
        // Le rayon de la spire va de `first` à `first * coil`, et la corne
        // tourne de `sweep` en tout.
        let shrink = self.coil.ln();
        let first = if shrink.abs() < 1e-4 {
            long / sweep
        } else {
            long * (1.0 - 1.0 / self.coil) / (sweep * shrink)
        };
        let step = long / STEPS as f32;
        let mut heading = face.y.atan2(face.x) - self.start.to_radians();
        let mut point = base;
        let mut outer = Vec::with_capacity(STEPS + 1);
        let mut inner = Vec::with_capacity(STEPS + 1);
        for index in 0..=STEPS {
            let done = index as f32 / STEPS as f32;
            // Vers le dedans de la spire.
            let inward = Vec2::new(heading.sin(), -heading.cos());
            let width = self.base * length * (1.0 - done).max(0.02).powf(self.taper);
            outer.push(point);
            inner.push(point + inward * width);
            let radius = first * self.coil.powf(done + 0.5 / STEPS as f32);
            let turn = step / radius;
            heading -= 0.5 * turn;
            point += Vec2::new(heading.cos(), heading.sin()) * step;
            heading -= 0.5 * turn;
        }
        outer.extend(inner.into_iter().rev());
        outer
    }
}

/// La toison : l'épaisseur de la laine sur le corps nu, en parts de la
/// profondeur de poitrine, et jusqu'où elle descend sur les pattes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fleece {
    /// Sur le dos, du garrot à la croupe.
    pub back: f32,
    /// Sous le ventre.
    pub belly: f32,
    /// Derrière, sur la culotte.
    pub breech: f32,
    /// Devant, sur le poitrail.
    pub chest: f32,
    /// Sur l'encolure : elle s'arrête derrière les oreilles.
    pub neck: f32,
    /// Sur la queue.
    pub tail: f32,
    /// Où elle s'arrête sur la patte de devant, puis sur celle de derrière :
    /// la hauteur au-dessus du sol, en part de la hauteur au garrot. Sous le
    /// carpe ou le jarret, elle descend sur le bas de la patte.
    pub legs: (f32, f32),
    /// La laine de la tête, si la race en porte (voir [`HeadWool`]).
    pub head: Option<HeadWool>,
    /// Le diamètre de ses fibres longues, en micromètres, quand on le
    /// connaît : la laine se tient alors d'après sa physique (voir
    /// `docs/animation-animale.md`) ; ses épaisseurs, plus haut, sont les
    /// longueurs de ses mèches.
    pub fibre: Option<f32>,
    /// Sa pousse et son poids, quand on les connaît : la longueur de ses
    /// mèches en sort (sur le dos ; ailleurs, dans les proportions des
    /// épaisseurs plus haut), et ce qu'elles pèsent.
    pub growth: Option<WoolGrowth>,
    /// Comment ses mèches et sa laine varient sur le flanc, quand on l'a
    /// mesuré (voir [`Regions`]) : l'épaisseur du tronc et la longueur de
    /// chaque mèche en suivent les proportions, autour de celle du dos.
    pub regions: Option<Regions>,
}

/// Comment une toison varie sur le flanc : la longueur de ses fibres longues
/// et le poids de sa laine par centimètre carré, mesurés en neuf endroits,
/// trois rangées (du haut, près de la ligne du dos, au bas, vers le ventre)
/// de trois colonnes (de l'arrière, vers la cuisse, à l'avant, vers
/// l'épaule). Seules comptent leurs proportions : chaque valeur se lit par
/// rapport à la moyenne des neuf.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Regions {
    /// La longueur des fibres longues (cm), rangée par rangée, du haut au
    /// bas, chacune de l'arrière à l'avant.
    pub length: [[f32; 3]; 3],
    /// Le poids de laine par centimètre carré (g), rangé de même.
    pub weight: [[f32; 3]; 3],
}

impl Regions {
    /// Le Blackface écossais, une laine longue et grossière à deux couches
    /// (Doney et Smith 1961, figure 1 : vingt-trois brebis ; l'animal y est
    /// tourné vers la droite) : les fibres les plus longues vers l'épaule
    /// (1,06 fois la moyenne), les plus courtes en bas vers la cuisse
    /// (0,91) ; le plus de laine en haut de l'épaule (1,37), le moins au
    /// milieu du flanc (0,83).
    pub const SCOTTISH_BLACKFACE: Self = Self {
        length: [
            [15.53, 15.58, 16.58],
            [15.21, 15.95, 16.51],
            [14.11, 15.52, 15.22],
        ],
        weight: [
            [0.294, 0.247, 0.351],
            [0.246, 0.213, 0.276],
            [0.224, 0.223, 0.231],
        ],
    };

    /// La longueur des mèches en ce point du dessin, par rapport à leur
    /// moyenne sur le flanc. `flank` est la boîte du tronc nu (son coin du
    /// haut et de l'arrière, puis celui du bas et de l'avant : l'animal
    /// regarde vers les x croissants) ; les neuf endroits sont au milieu de
    /// ses neuf cases. Entre eux, la valeur passe en ligne droite ; au-delà,
    /// elle reste celle du bord le plus proche.
    #[must_use]
    pub fn length_at(&self, flank: (Vec2, Vec2), point: Vec2) -> f32 {
        on_flank(&self.length, flank, point)
    }

    /// Le poids de laine par centimètre carré en ce point, par rapport à sa
    /// moyenne sur le flanc (voir [`Regions::length_at`]).
    #[must_use]
    pub fn weight_at(&self, flank: (Vec2, Vec2), point: Vec2) -> f32 {
        on_flank(&self.weight, flank, point)
    }

    /// Le plus petit et le plus grand des neuf, par rapport à leur moyenne :
    /// pour la longueur, puis pour le poids.
    #[must_use]
    pub fn spread(&self) -> ((f32, f32), (f32, f32)) {
        let range = |grid: &[[f32; 3]; 3]| {
            let mean = grid.iter().flatten().sum::<f32>() / 9.0;
            grid.iter()
                .flatten()
                .fold((f32::MAX, f32::MIN), |(low, high), &value| {
                    (low.min(value / mean), high.max(value / mean))
                })
        };
        (range(&self.length), range(&self.weight))
    }
}

/// Une grille de neuf mesures du flanc lue en un point, par rapport à sa
/// moyenne (voir [`Regions::length_at`]).
fn on_flank(grid: &[[f32; 3]; 3], (low, high): (Vec2, Vec2), point: Vec2) -> f32 {
    let mean = grid.iter().flatten().sum::<f32>() / 9.0;
    // La place dans la grille, en cases : les mesures sont aux milieux,
    // 0,5, 1,5 et 2,5 ; on compte à partir du premier milieu.
    let place = |at: f32, from: f32, to: f32| {
        if to > from {
            (3.0 * (at - from) / (to - from) - 0.5).clamp(0.0, 2.0)
        } else {
            1.0
        }
    };
    let column = place(point.x, low.x, high.x);
    let row = place(point.y, low.y, high.y);
    let (c, r) = (column.floor().min(1.0), row.floor().min(1.0));
    let (fc, fr) = (column - c, row - r);
    let (c, r) = (c as usize, r as usize);
    let top = grid[r][c] * (1.0 - fc) + grid[r][c + 1] * fc;
    let bottom = grid[r + 1][c] * (1.0 - fc) + grid[r + 1][c + 1] * fc;
    (top * (1.0 - fr) + bottom * fr) / mean
}

/// La boîte d'un contour : son coin du haut et de l'arrière, puis celui du
/// bas et de l'avant.
#[must_use]
pub fn bounds(outline: &[Vec2]) -> (Vec2, Vec2) {
    outline.iter().fold(
        (Vec2::new(f32::MAX, f32::MAX), Vec2::new(f32::MIN, f32::MIN)),
        |(low, high), point| {
            (
                Vec2::new(low.x.min(point.x), low.y.min(point.y)),
                Vec2::new(high.x.max(point.x), high.y.max(point.y)),
            )
        },
    )
}

impl Fleece {
    /// La longueur des mèches là où l'épaisseur vaut `part` (en parts de la
    /// profondeur de poitrine `depth`) : avec une pousse connue, celle de la
    /// pousse sur le dos, et ailleurs dans la proportion de `part` à
    /// l'épaisseur du dos.
    #[must_use]
    pub fn staple(&self, part: f32, depth: f32) -> f32 {
        match self.growth {
            Some(growth) if self.back > 0.0 => growth.staple() * part / self.back,
            _ => part * depth,
        }
    }
}

/// Ce que dit la biologie d'une laine : sa pousse, ce que pèse une toison
/// tondue, et la taille de l'animal qui la porte.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WoolGrowth {
    /// Ce qu'elle pousse par mois, en centimètres de mèche.
    pub rate: f32,
    /// Depuis combien de mois elle pousse : depuis la tonte.
    pub months: f32,
    /// Ce que pèse une toison tondue, en suint, en kilogrammes, et après
    /// combien de mois de pousse.
    pub shorn: (f32, f32),
    /// La part de laine lavée dans la laine en suint.
    pub clean: f32,
    /// Le poids vif de l'animal, en kilogrammes.
    pub weight: f32,
}

/// La masse volumique de la kératine (g/cm³).
const KERATIN: f32 = 1.32;

impl WoolGrowth {
    /// La longueur de ses mèches, en centimètres.
    #[must_use]
    pub fn staple(&self) -> f32 {
        self.rate * self.months
    }

    /// La surface de la peau, en mètres carrés : 0,09 W^0,67, mesurée sur
    /// des moutons de 24 à 38 kg (Berman 2003) et prise telle quelle au-delà.
    #[must_use]
    pub fn skin(&self) -> f32 {
        0.09 * self.weight.powf(0.67)
    }

    /// La laine lavée que porte un centimètre carré de peau, en grammes :
    /// celle de la toison tondue, ramenée à la pousse de l'animal.
    #[must_use]
    pub fn per_area(&self) -> f32 {
        let grown = self.months / self.shorn.1.max(1e-3);
        self.shorn.0 * 1000.0 * self.clean * grown / (self.skin() * 1e4)
    }

    /// Les fibres par millimètre carré de peau, pour des fibres de ce
    /// diamètre (µm) longues comme la mèche (une fibre ondulée est un peu
    /// plus longue : un peu moins de fibres).
    #[must_use]
    pub fn density(&self, fibre: f32) -> f32 {
        let d = fibre * 1e-4;
        let fibre_mass = std::f32::consts::FRAC_PI_4 * d * d * self.staple() * KERATIN;
        self.per_area() / fibre_mass.max(1e-12) / 100.0
    }

    /// Une mèche dont les bases larges de `width` (cm) se touchent : ses
    /// fibres (de ce diamètre, en µm) et ce qu'elle pèse en suint, en
    /// grammes.
    #[must_use]
    pub fn lock(&self, fibre: f32, width: f32) -> (f32, f32) {
        // La peau d'une base : un hexagone large de `width`.
        let cell = 0.75_f32.sqrt() * width * width;
        let fibres = self.density(fibre) * cell * 100.0;
        (fibres, self.per_area() / self.clean.max(1e-3) * cell)
    }
}

/// La laine de la tête d'une race qui en porte (le Nez noir du Valais) : un
/// toupet qui couvre le front et la nuque, et une capuche autour du masque,
/// du front à l'angle de la mâchoire, qui entoure la racine de l'oreille et
/// descend sur la gorge. En parts de la longueur de la tête.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeadWool {
    /// De combien le toupet monte au-dessus du crâne.
    pub topknot: f32,
    /// Où le bord du masque rejoint le front, de la nuque vers le nez.
    pub mask: f32,
    /// De combien le bord du masque passe derrière le coin de l'œil.
    pub behind_eye: f32,
    /// La taille des boucles du masque (0 : un poil lisse) : chez l'agneau
    /// du Nez noir, le noir du visage est une laine de petites boucles ;
    /// chez l'adulte, un poil plus ras, à peine ondulé.
    pub curls: f32,
}

/// Ce qui habille le squelette d'une race, de profil. Sauf mention, en parts
/// de la profondeur de poitrine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flesh {
    /// Le ventre sous le dessous de la poitrine, au milieu du tronc.
    pub belly: f32,
    /// Le flanc au-dessus du dessous de la poitrine, au pli du grasset.
    pub flank: f32,
    /// La hauteur de la tête, du front à la ganache, en part de sa longueur :
    /// la tête de l'espèce est étirée en travers pour l'avoir.
    pub jaw: f32,
    /// La hauteur du bout du museau, du nez au menton, en part de la
    /// longueur de la tête.
    pub muzzle: f32,
    /// La demi-épaisseur de l'avant-bras : au coude, à son milieu, à ses
    /// trois quarts.
    pub forearm: [f32; 3],
    /// La demi-épaisseur des canons.
    pub cannon: f32,
    /// La peau en avant du milieu de la jambe.
    pub gaskin: f32,
    /// La culotte : la peau en arrière de la ligne qui va de la pointe de la
    /// fesse à la pointe du jarret.
    pub breech: f32,
    /// La longueur de l'onglon au sol, de la pointe au talon.
    pub hoof: f32,
    /// L'angle du devant de l'onglon sur le sol, en degrés.
    pub hoof_angle: f32,
    /// Les bourses du mâle entier, sans leur col : d'avant en arrière, puis
    /// de haut en bas.
    pub scrotum: Option<(f32, f32)>,
    /// L'oreille.
    pub ear: Ear,
    /// Le fourreau du mâle, sous le ventre : sa distance en avant des
    /// bourses, puis de combien il dépasse sous le ventre.
    pub sheath: Option<(f32, f32)>,
    /// La mamelle de la femelle.
    pub udder: Option<Udder>,
    /// La corne, chez les animaux qui en portent.
    pub horn: Option<Horn>,
    /// La toison, chez les animaux à laine.
    pub fleece: Option<Fleece>,
}

/// Le corps nu, morceau par morceau.
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    /// Le tronc : du garrot à la fesse, du dessus au ventre.
    pub trunk: Vec<Vec2>,
    /// L'encolure, du garrot et du poitrail à la tête.
    pub neck: Vec<Vec2>,
    /// La tête.
    pub head: Vec<Vec2>,
    /// La cuisse et la jambe, de la hanche au jarret.
    pub thigh: Vec<Vec2>,
    /// L'avant-bras, le canon et le paturon de devant.
    pub fore_leg: Vec<Vec2>,
    /// La même patte en deux morceaux, qui se recouvrent au carpe :
    /// l'avant-bras, puis le canon et le paturon.
    pub forearm: Vec<Vec2>,
    pub fore_shank: Vec<Vec2>,
    /// La cuisse et la jambe en deux morceaux, qui se recouvrent sous le
    /// grasset : la cuisse, qui reste avec le tronc, et la jambe, du
    /// grasset au jarret.
    pub haunch: Vec<Vec2>,
    pub gaskin: Vec<Vec2>,
    /// Le jarret, le canon et le paturon de derrière.
    pub hind_leg: Vec<Vec2>,
    /// La queue.
    pub tail: Vec<Vec2>,
    /// Les bourses, s'il y en a.
    pub scrotum: Option<Vec<Vec2>>,
    /// Les onglons de derrière et de devant, aux arêtes droites : la pince,
    /// le talon au sol, le haut du talon, le haut de la paroi.
    pub hooves: [[Vec2; 4]; 2],
    /// Les ergots, derrière le boulet de derrière et celui de devant.
    pub dewclaws: [Vec2; 2],
    /// Le bout du nez, nu.
    pub nose: Vec<Vec2>,
    /// Le devant de la lèvre du haut, qui se retrousse autour de son
    /// troisième point (voir [`Skull::lip`]).
    pub lip: [Vec2; 4],
    /// Le milieu de l'œil.
    pub eye: Vec2,
    /// L'œil ouvert, entre ses paupières : une amande, couchée le long de la
    /// tête.
    pub eye_lids: Vec<Vec2>,
    /// La pupille : un ovale couché, qui reste à plat quand la tête est au
    /// repos.
    pub pupil: Vec<Vec2>,
    /// Le naseau : une fente, de son bas vers le haut et l'arrière.
    pub nostril_slit: [Vec2; 2],
    /// Le fourreau, s'il y en a un.
    pub sheath: Option<Vec<Vec2>>,
    /// La charnière de la mâchoire du bas.
    pub jaw_hinge: Vec2,
    /// La racine de l'oreille.
    pub ear: Vec2,
    /// Le naseau.
    pub nostril: Vec2,
    /// La bouche fermée : son devant, puis son coin.
    pub mouth: [Vec2; 2],
    /// La mâchoire du bas, joue comprise, bouche fermée : elle tourne autour
    /// de sa charnière ([`swing`]).
    pub jaw: Vec<Vec2>,
    /// Le haut de la tête sans la mâchoire du bas.
    pub upper_head: Vec<Vec2>,
    /// Les incisives du bas et la langue, qui tournent avec la mâchoire, et
    /// ce qui fait face aux incisives en haut.
    pub incisors: Vec<Vec2>,
    pub tongue: Vec<Vec2>,
    pub pad: Vec<Vec2>,
    /// L'oreille qu'on voit, de sa racine à sa pointe.
    pub ear_flap: Vec<Vec2>,
    /// La crête faciale, le masséter, le rebord de l'orbite et la fosse
    /// larmière (voir [`Skull`]) : ce qui fait le relief de la tête.
    pub crest: Vec<Vec2>,
    pub masseter: Vec<Vec2>,
    pub orbit: [Vec2; 4],
    pub lacrimal: Vec2,
    /// La ligne du milieu de chaque patte et sa demi-épaisseur en chaque
    /// point (ce que [`tube`] habille) : devant, du coude au pied, le carpe
    /// au cinquième point (l'avant-bras, puis le canon et les doigts) ;
    /// derrière, du jarret au pied.
    pub fore_middle: Vec<(Vec2, f32)>,
    pub hind_middle: Vec<(Vec2, f32)>,
    /// La mamelle, s'il y en a une, et le trayon qu'on voit.
    pub udder: Option<Vec<Vec2>>,
    pub teat: Option<Vec<Vec2>>,
    /// La corne qu'on voit, s'il y en a : sa grande courbure de la base à
    /// la pointe, puis sa petite courbure en revenant.
    pub horn: Option<Vec<Vec2>>,
    /// La toison, morceau par morceau (tronc, encolure, culotte, haut de la
    /// patte de devant, queue) : leur réunion fait la silhouette en laine.
    pub wool: Vec<Vec<Vec2>>,
    /// La laine de la tête, si la race en porte : le toupet et la capuche
    /// autour du masque (vide sinon).
    pub hood: Vec<Vec2>,
    /// La taille des boucles du masque, en unités du dessin (0 : lisse ;
    /// voir [`HeadWool::curls`]).
    pub face_curls: f32,
    /// La longueur des mèches de la toison (0 sans toison) : la plus grande
    /// épaisseur de laine, sur le dos ou sous le ventre.
    pub staple: f32,
    /// Le diamètre de ses fibres longues (µm), quand on le connaît.
    pub fibre: Option<f32>,
    /// Sa pousse et son poids, quand on les connaît.
    pub growth: Option<WoolGrowth>,
    /// Comment elle varie sur le flanc, quand on l'a mesuré : la longueur
    /// d'une mèche en un point est `staple` fois [`Regions::length_at`], sur
    /// la boîte du tronc nu ([`bounds`] de `trunk`).
    pub regions: Option<Regions>,
    /// La laine du bas des pattes, quand elle descend sous le carpe et le
    /// jarret, devant puis derrière (vide sinon) : elle tourne avec le bas
    /// de la patte.
    pub shank_wool: [Vec<Vec2>; 2],
    /// Le rayon de la laine autour du carpe et du jarret, devant puis
    /// derrière, quand elle y passe (0 sinon) : le disque sous lequel le bas
    /// de la patte tourne.
    pub joint_wool: [f32; 2],
}

/// La tête, la bouche ouverte.
#[derive(Clone, Debug, PartialEq)]
pub struct OpenMouth {
    /// La mâchoire du bas, tournée, avec ses incisives et la langue.
    pub jaw: Vec<Vec2>,
    pub incisors: Vec<Vec2>,
    pub tongue: Vec<Vec2>,
    /// Le fond de la bouche qu'on voit entre les lèvres : du coin de la
    /// bouche à la lèvre du haut, puis à celle du bas et à son coin, sur la
    /// mâchoire descendue.
    pub cavity: [Vec2; 4],
    /// La joue, tendue entre le bord du haut de la mâchoire du bas, là où
    /// il était bouche fermée, et là où il est descendu : elle ferme la
    /// bouche en arrière des lèvres.
    pub cheek: Vec<Vec2>,
}

impl Body {
    /// La bouche ouverte de `degrees` autour de la charnière de la mâchoire
    /// (au plus ce que l'espèce peut : voir [`Skull::gape`]).
    #[must_use]
    pub fn open_mouth(&self, degrees: f32) -> OpenMouth {
        let turn = |piece: &[Vec2]| swing(piece, self.jaw_hinge, degrees);
        let lips = turn(&self.mouth);
        // Le bord du haut de la mâchoire du bas, du coin de la bouche à sa
        // branche montante : les quatre derniers points de son contour.
        let edge = &self.jaw[self.jaw.len().saturating_sub(4)..];
        let mut cheek = vec![self.jaw_hinge];
        cheek.extend(edge.iter().rev());
        cheek.extend(turn(edge));
        OpenMouth {
            jaw: turn(&self.jaw),
            incisors: turn(&self.incisors),
            tongue: turn(&self.tongue),
            cavity: [self.mouth[1], self.mouth[0], lips[0], lips[1]],
            cheek,
        }
    }

    /// Le corps nu d'un animal debout.
    #[must_use]
    pub fn new(stance: &Stance, measures: &Measures, skull: &Skull, flesh: &Flesh) -> Self {
        let depth = measures.chest_depth;
        let unit = depth / REFERENCE_DEPTH;
        // Un écart depuis un repère du squelette : vers la tête, puis vers
        // le haut.
        let off = |point: Vec2, ahead: f32, above: f32| {
            Vec2::new(point.x + ahead * unit, point.y - above * unit)
        };
        let between = |a: Vec2, b: Vec2, t: f32| a + (b - a) * t;
        let (fore, hind) = (&stance.fore, &stance.hind);
        // Le dessous de la poitrine, et un point à cette hauteur ou un peu
        // au-dessus.
        let chest_floor = -(measures.withers - depth);
        let floor = |x: f32, above: f32| Vec2::new(x, chest_floor - above * depth);

        // La tête : celle de l'espèce, étirée en travers pour avoir la
        // hauteur de la race, à la ganache puis au museau.
        let face = stance.muzzle - stance.poll;
        let length = face.length().max(1e-6);
        let along = face * (1.0 / length);
        let under = Vec2::new(-along.y, along.x);
        let tall = flesh.jaw / skull.height;
        let blunt = flesh.muzzle / skull.muzzle;
        let at = |(part, below): (f32, f32)| {
            let stretch = tall + (blunt - tall) * ((part - 0.5) / 0.4).clamp(0.0, 1.0);
            stance.poll + along * (part * length) + under * (below * stretch * length)
        };
        let head: Vec<Vec2> = skull.outline.iter().map(|&knot| at(knot)).collect();
        let placed =
            |knots: &[(f32, f32)]| -> Vec<Vec2> { knots.iter().map(|&knot| at(knot)).collect() };
        let jaw = placed(skull.mandible);
        let (upper_head, incisors, tongue, pad) = (
            placed(skull.upper),
            placed(skull.incisors),
            placed(skull.tongue),
            placed(skull.pad),
        );
        // L'œil : une amande le long de la tête, son coin de devant un peu
        // plus bas ; la pupille, un ovale à plat ; le naseau, une fente qui
        // monte vers l'arrière.
        let eye = at(skull.eye);
        let (long, tall) = (
            0.5 * skull.eye_opening.0 * length,
            0.5 * skull.eye_opening.1 * length,
        );
        let eye_lids = vec![
            eye + along * long + under * (0.25 * tall),
            eye + along * (0.35 * long) - under * tall,
            eye - along * (0.45 * long) - under * (0.9 * tall),
            eye - along * long - under * (0.1 * tall),
            eye - along * (0.4 * long) + under * (0.85 * tall),
            eye + along * (0.4 * long) + under * tall,
        ];
        let pupil: Vec<Vec2> = (0..12)
            .map(|step| {
                let angle = step as f32 * std::f32::consts::TAU / 12.0;
                eye + Vec2::new(0.55 * long * angle.cos(), 0.5 * tall * angle.sin())
            })
            .collect();
        let nostril = at(skull.nostril);
        let nostril_slit = [
            nostril,
            nostril - along * (0.035 * length) - under * (0.03 * length),
        ];
        // L'oreille : une feuille, étroite à sa racine, la plus large aux
        // quatre dixièmes de sa longueur.
        let ear_flap = {
            let root = at(skull.ear);
            let (rise, run) = flesh.ear.carriage.to_radians().sin_cos();
            let toward = Vec2::new(-run, -rise);
            let aside = toward.perp();
            let long = flesh.ear.length * length;
            let seen = long * flesh.ear.turn.clamp(0.05, 1.0);
            let half = 0.5 * flesh.ear.width * long;
            vec![
                root - aside * (0.4 * half),
                root + toward * (0.4 * seen) - aside * half,
                root + toward * seen,
                root + toward * (0.4 * seen) + aside * half,
                root + aside * (0.4 * half),
            ]
        };
        // L'encolure : son dessus va tout droit du garrot au dessus du
        // crâne, son dessous de la gorge au poitrail.
        let throat = at(skull.throat);
        let crown = at(skull.crown);
        let neck = vec![
            off(stance.withers, 2.5, 0.3),
            between(stance.withers, crown, 0.5),
            crown,
            between(crown, throat, 0.5),
            throat,
            off(between(throat, stance.shoulder_point, 0.5), 0.5, 0.5),
            off(stance.shoulder_point, 1.5, -4.0),
            off(stance.neck_base, 0.0, -4.0),
        ];
        // (Le dessus du tronc s'arrondit vers l'épaule, sous le dessus de
        // l'encolure, qui le prolonge.)
        let trunk = vec![
            off(stance.withers, 0.0, 0.5),
            off(between(stance.withers, stance.croup, 0.15), 0.0, 0.3),
            between(stance.withers, stance.croup, 0.5),
            off(stance.croup, 0.0, 0.5),
            off(stance.tail[0], -0.5, 2.0),
            off(stance.buttock, -2.0, 0.0),
            off(hind.hip, 0.0, -14.0),
            floor(hind.stifle.x + 0.27 * depth, flesh.flank),
            floor(between(hind.stifle, fore.elbow, 0.45).x, -flesh.belly),
            floor(fore.elbow.x - 0.38 * depth, -0.5 * flesh.belly),
            floor(fore.elbow.x, -0.014),
            off(stance.shoulder_point, -1.0, -11.0),
            off(stance.shoulder_point, 2.5, -2.0),
            off(stance.neck_base, 4.0, 3.0),
            off(stance.withers, 5.0, -5.0),
        ];
        let rear = |t: f32, behind: f32| {
            let point = between(stance.hock_point, stance.buttock, t);
            Vec2::new(point.x - behind * depth, point.y)
        };
        let thigh = vec![
            off(stance.hip_point, 2.0, 0.0),
            off(between(stance.hip_point, hind.stifle, 0.55), 6.0, 0.0),
            off(hind.stifle, 3.2, 0.5),
            off(hind.stifle, 1.5, -5.0),
            between(hind.stifle, hind.hock, 0.5) + Vec2::new(flesh.gaskin * depth, 0.0),
            off(hind.hock, 3.0, 0.5),
            off(hind.hock, 0.0, -2.5),
            off(stance.hock_point, -1.0, 0.8),
            rear(0.24, -0.3 * flesh.breech),
            rear(0.48, 0.6 * flesh.breech),
            rear(0.72, flesh.breech),
            off(stance.buttock, -2.0, 0.0),
            off(stance.tail[0], -0.5, 1.0),
            off(stance.croup, 0.0, -3.0),
        ];
        let cannon = flesh.cannon * depth;
        let fore_knots = [
            (off(fore.elbow, -0.5, 2.5), flesh.forearm[0] * depth),
            // Les muscles gardent leur épaisseur sous le coude, puis
            // s'effilent en tendons.
            (
                off(between(fore.elbow, fore.carpus, 0.25), 0.3, 0.0),
                (0.6 * flesh.forearm[0] + 0.4 * flesh.forearm[1]) * depth,
            ),
            (
                between(fore.elbow, fore.carpus, 0.5),
                flesh.forearm[1] * depth,
            ),
            (
                between(fore.elbow, fore.carpus, 0.75),
                flesh.forearm[2] * depth,
            ),
            (fore.carpus, 1.5 * cannon),
            (off(fore.carpus, 0.0, -3.3), cannon),
            (off(fore.fetlock, 0.0, 2.4), cannon),
            (fore.fetlock, 1.35 * cannon),
            (fore.pastern, 1.15 * cannon),
            (fore.coffin, 1.2 * cannon),
        ];
        let fore_leg = tube(&fore_knots);
        let forearm = tube(&fore_knots[..=4]);
        let fore_shank = tube(&fore_knots[4..]);
        let thigh_curve = smooth(&thigh, 6);
        let (haunch, gaskin) = split_thigh(&thigh_curve, hind.stifle, unit);
        let hind_middle = vec![
            (off(hind.hock, -0.4, 0.8), 2.0 * cannon),
            (off(hind.hock, 0.0, -4.2), 1.1 * cannon),
            (off(hind.fetlock, 0.0, 2.5), 1.05 * cannon),
            (hind.fetlock, 1.4 * cannon),
            (hind.pastern, 1.15 * cannon),
            (hind.coffin, 1.2 * cannon),
        ];
        let hind_leg = tube(&hind_middle);
        let tail = tube(&[
            (stance.tail[0], 1.6 * unit),
            (between(stance.tail[0], stance.tail[1], 0.5), 1.3 * unit),
            (stance.tail[1], 0.8 * unit),
        ]);
        // Les bourses pendent devant la jambe, sous leur col.
        let scrotum = flesh.scrotum.map(|(width, height)| {
            let (half, tall) = (0.5 * width * depth, height * depth);
            let top = off(hind.stifle, 1.5, -3.0);
            let down = |part: f32| Vec2::new(top.x, top.y + part * tall);
            tube(&[
                (off(top, 0.0, 4.5), 0.5 * half),
                (top, 0.75 * half),
                (down(0.5), half),
                (down(0.95), 0.85 * half),
            ])
        });
        // La mamelle pend sous le ventre, devant la jambe, à cheval sur
        // l'aplomb du grasset ; le trayon part de l'avant de son plancher,
        // un peu vers l'avant.
        let hung = flesh.udder.map(|udder| {
            let (deep, half) = (udder.depth * depth, 0.5 * udder.length * depth);
            let top = Vec2::new(
                hind.stifle.x - 0.3 * half,
                chest_floor - flesh.flank * depth,
            );
            let down = |part: f32| Vec2::new(top.x, top.y + part * deep);
            let pouch = tube(&[
                (off(top, 0.0, 2.0), 0.8 * half),
                (down(0.35), half),
                (down(0.7), 0.95 * half),
                (down(0.96), 0.6 * half),
            ]);
            let root = Vec2::new(top.x + 0.45 * half, top.y + 0.9 * deep);
            let long = udder.teat * depth;
            let toward = Vec2::new(0.34, 0.94);
            let teat = tube(&[
                (root, 0.3 * long),
                (root + toward * (0.5 * long), 0.3 * long),
                (root + toward * long, 0.22 * long),
            ]);
            (pouch, teat)
        });
        let (udder, teat) = match hung {
            Some((pouch, teat)) => (Some(pouch), Some(teat)),
            None => (None, None),
        };
        let horn = flesh
            .horn
            .map(|horn| horn.outline(at(skull.horn), face, length));
        // Le fourreau : un petit repli sous le ventre, en avant des bourses,
        // tourné vers l'avant.
        let sheath = flesh.sheath.map(|(ahead, drop)| {
            let root = floor(hind.stifle.x + ahead * depth, -0.6 * flesh.belly);
            tube(&[
                (off(root, -3.0, 0.5), 1.4 * unit),
                (root, 1.5 * unit),
                (
                    Vec2::new(root.x + 2.0 * unit, root.y + drop * depth),
                    1.1 * unit,
                ),
            ])
        });
        // La toison : chaque morceau du corps nu gonflé de l'épaisseur de la
        // laine à cet endroit. Sur les pattes, elle s'arrête à sa hauteur :
        // l'épaisseur fond sur les quatre centimètres au-dessus.
        // La laine autour du carpe (0) ou du jarret (1), quand elle descend
        // plus bas : le disque sous lequel le bas de la patte tourne.
        let joint_half = |index: usize, leg: f32| [1.5, 2.0][index] * cannon + 0.6 * leg;
        let wool = flesh.fleece.map_or_else(Vec::new, |fleece| {
            // D'une laine dont on connaît la fibre, l'épaisseur est ce qui
            // tient debout : toute la mèche si elle est courte, son matelas de
            // sous-laine si ses fibres longues retombent.
            let standing = |staple: f32| {
                fleece
                    .fibre
                    .map_or(staple, |fibre| super::strands::standing(staple, fibre))
            };
            let long = |part: f32| fleece.staple(part, depth);
            let (back, under, rear, front, collar) = (
                standing(long(fleece.back)),
                standing(long(fleece.belly)),
                standing(long(fleece.breech)),
                standing(long(fleece.chest)),
                standing(long(fleece.neck)),
            );
            // La laine des pattes : celle du poitrail, sans dépasser ce
            // qu'une patte porte.
            let leg = front.min(LEG_WOOL * unit);
            let above = |point: Vec2, limit: f32| {
                ((-point.y - limit * measures.withers) / (4.0 * unit)).clamp(0.0, 1.0)
            };
            let hind_limit = |index: usize, deep: f32| deep * above(thigh[index], fleece.legs.1);
            // L'épaisseur du tronc, nœud par nœud : celle de sa région, dans
            // les proportions mesurées sur le flanc, quand on les connaît.
            let flank = bounds(&trunk);
            let at = |index: usize, part: f32| {
                let relative = fleece
                    .regions
                    .map_or(1.0, |regions| regions.length_at(flank, trunk[index]));
                standing(long(part) * relative)
            };
            let mut trunk_wool = inflate(
                &trunk,
                &[
                    at(0, fleece.back),
                    at(1, fleece.back),
                    at(2, fleece.back),
                    at(3, fleece.back),
                    0.8 * at(4, fleece.back),
                    at(5, fleece.breech),
                    0.0,
                    at(7, fleece.belly),
                    at(8, fleece.belly),
                    at(9, fleece.belly),
                    at(10, fleece.belly),
                    at(11, fleece.belly),
                    at(12, fleece.chest),
                    at(13, fleece.chest),
                    at(14, fleece.back),
                ],
            );
            // De longues mèches pendent : sous le ventre, elles tombent toutes
            // à la même hauteur, en une frange droite, au lieu de suivre le
            // ventre (une laine courte, elle, le suit).
            let hanging = {
                let t = ((under / unit - HANGING.0) / (HANGING.1 - HANGING.0)).clamp(0.0, 1.0);
                t * t * (3.0 - 2.0 * t)
            };
            if hanging > 0.0 && trunk_wool.len() > 11 {
                let level = trunk_wool[7..=11]
                    .iter()
                    .fold(f32::MIN, |low, knot| low.max(knot.y));
                for (index, share) in [(7, 0.5), (8, 1.0), (9, 1.0), (10, 1.0), (11, 0.6)] {
                    let knot = &mut trunk_wool[index];
                    knot.y += hanging * share * (level - knot.y).max(0.0);
                }
            }
            let neck_wool = inflate(
                &neck,
                &[
                    back,
                    back,
                    0.3 * back,
                    0.0,
                    0.3 * collar,
                    collar,
                    front,
                    0.0,
                ],
            );
            let thigh_wool = above_height(
                &inflate(
                    &thigh,
                    &[
                        0.0,
                        0.0,
                        hind_limit(2, 0.6 * under),
                        hind_limit(3, 0.5 * under.min(leg)),
                        hind_limit(4, 0.5 * under.min(leg)),
                        0.0,
                        0.0,
                        0.0,
                        hind_limit(8, rear.min(1.5 * leg)),
                        hind_limit(9, rear),
                        rear,
                        rear,
                        0.8 * back,
                        0.0,
                    ],
                ),
                fleece.legs.1 * measures.withers,
            );
            // Le haut de la patte de devant, du coude à la limite de la
            // laine ; si elle descend sous le carpe, jusqu'au carpe (le bas
            // de la patte porte le reste).
            let limit = fleece.legs.0 * measures.withers;
            let stop = Vec2::new(fore.elbow.x, -limit.min(-fore.elbow.y));
            let elbow = (
                off(fore.elbow, -0.5, 2.5),
                flesh.forearm[0] * depth + 0.6 * leg,
            );
            let sleeve = if limit < -fore.carpus.y {
                tube(&[
                    elbow,
                    (
                        between(fore.elbow, fore.carpus, 0.6),
                        flesh.forearm[1] * depth + 0.5 * leg,
                    ),
                    (fore.carpus, joint_half(0, leg)),
                ])
            } else {
                tube(&[
                    elbow,
                    (
                        between(fore.elbow, stop, 0.6),
                        flesh.forearm[1] * depth + 0.5 * leg,
                    ),
                    (stop, flesh.forearm[1] * depth + 0.25 * leg),
                ])
            };
            let tail_wool = inflate(&tail, &[standing(fleece.staple(fleece.tail, depth)); 6]);
            vec![tail_wool, thigh_wool, sleeve, trunk_wool, neck_wool]
        });
        // La laine du bas des pattes, quand elle descend sous le carpe ou le
        // jarret : du milieu de l'articulation, sous le disque de laine qui
        // l'entoure, jusqu'à sa limite sur le canon, un peu plus mince en
        // bas.
        let mut shank_wool = [Vec::new(), Vec::new()];
        let mut joint_wool = [0.0, 0.0];
        if let Some(fleece) = flesh.fleece {
            let leg = fleece.staple(fleece.chest, depth).min(LEG_WOOL * unit);
            let legs = [
                (fore.carpus, fore.fetlock, fleece.legs.0),
                (hind.hock, hind.fetlock, fleece.legs.1),
            ];
            for (index, (joint, fetlock, limit)) in legs.into_iter().enumerate() {
                let limit = limit * measures.withers;
                if limit >= -joint.y {
                    continue;
                }
                let drop = (fetlock.y - joint.y).max(1e-6);
                let boot = between(joint, fetlock, ((-joint.y - limit) / drop).clamp(0.0, 1.0));
                let half = joint_half(index, leg);
                joint_wool[index] = half;
                shank_wool[index] = tube(&[
                    (joint, 0.95 * half),
                    (between(joint, boot, 0.5), cannon + 0.55 * leg),
                    (boot, cannon + 0.45 * leg),
                ]);
            }
        }
        // La laine de la tête : le toupet, du milieu du front par-dessus la
        // nuque, puis la capuche derrière le masque, de la nuque à la gorge
        // et sous l'angle de la mâchoire ; son bord de devant remonte
        // derrière l'œil et passe au-dessus de lui, qui reste dans le noir.
        let hood = flesh
            .fleece
            .and_then(|fleece| fleece.head)
            .map_or_else(Vec::new, |wool| {
                let top = |part: f32| top_of(skull.outline, part);
                let tall = wool.topknot;
                let (eye, eye_below) = skull.eye;
                let corner = eye - 0.5 * skull.eye_opening.0 - wool.behind_eye;
                let edge = |part: f32, down: f32| (part, top(part) + down);
                // Le toupet est un dôme : il retombe en avant sur le front,
                // un peu sous son profil, et s'arrondit par-dessus la nuque.
                placed(&[
                    edge(wool.mask + 0.03, 0.03),
                    edge(wool.mask - 0.01, -0.3 * tall),
                    edge(wool.mask - 0.06, -0.62 * tall),
                    edge(wool.mask - 0.13, -0.86 * tall),
                    edge(0.2, -tall),
                    edge(0.1, -0.96 * tall),
                    edge(0.02, -0.82 * tall),
                    (-0.06, top(0.0) - 0.55 * tall),
                    (-0.11, 0.08),
                    (0.02, 0.33),
                    (skull.throat.0, skull.throat.1 + 0.07),
                    (0.25, 0.37),
                    (0.22, 0.22),
                    (corner, 0.05),
                    (corner, eye_below),
                    edge(eye - 0.05, 0.035),
                    edge(eye + 0.03, 0.03),
                ])
            });
        // Un onglon : la pointe au sol, le talon, puis le bourrelet, du
        // talon au haut de la paroi. La paroi fait les trois quarts de la
        // longueur de l'onglon, le talon monte aux quatre dixièmes.
        let hoof = |toe: Vec2| {
            let length = flesh.hoof * depth;
            let (rise, run) = flesh.hoof_angle.to_radians().sin_cos();
            let wall = 0.75 * length;
            [
                toe,
                Vec2::new(toe.x - length, toe.y),
                Vec2::new(toe.x - 0.95 * length, toe.y - 0.42 * length),
                Vec2::new(toe.x - wall * run, toe.y - wall * rise),
            ]
        };
        let dewclaw = |fetlock: Vec2| off(fetlock, -0.9 * cannon / unit, -0.9);
        Self {
            trunk,
            neck,
            head,
            thigh,
            fore_leg,
            forearm,
            fore_shank,
            haunch,
            gaskin,
            hind_leg,
            tail,
            scrotum,
            hooves: [hoof(hind.toe), hoof(fore.toe)],
            dewclaws: [dewclaw(hind.fetlock), dewclaw(fore.fetlock)],
            nose: placed(skull.nose),
            lip: skull.lip.map(at),
            crest: placed(skull.crest),
            masseter: placed(skull.masseter),
            orbit: skull.orbit.map(at),
            lacrimal: at(skull.lacrimal),
            fore_middle: fore_knots.to_vec(),
            hind_middle,
            eye,
            eye_lids,
            pupil,
            nostril_slit,
            sheath,
            jaw_hinge: at(skull.jaw_hinge),
            ear: at(skull.ear),
            nostril: at(skull.nostril),
            mouth: [at(skull.mouth[0]), at(skull.mouth[1])],
            jaw,
            upper_head,
            incisors,
            tongue,
            pad,
            ear_flap,
            udder,
            teat,
            horn,
            wool,
            hood,
            face_curls: flesh
                .fleece
                .and_then(|fleece| fleece.head)
                .map_or(0.0, |wool| wool.curls * measures.head_length),
            staple: flesh.fleece.map_or(0.0, |fleece| {
                fleece.staple(fleece.back.max(fleece.belly), depth)
            }),
            fibre: flesh.fleece.and_then(|fleece| fleece.fibre),
            growth: flesh.fleece.and_then(|fleece| fleece.growth),
            regions: flesh.fleece.and_then(|fleece| fleece.regions),
            shank_wool,
            joint_wool,
        }
    }

    /// Les morceaux de peau, du plus lointain au plus proche : leur réunion
    /// fait la silhouette, onglons à part.
    #[must_use]
    pub fn pieces(&self) -> Vec<&[Vec2]> {
        let mut pieces = vec![
            self.tail.as_slice(),
            self.hind_leg.as_slice(),
            self.fore_leg.as_slice(),
        ];
        for piece in [&self.scrotum, &self.sheath, &self.udder, &self.teat]
            .into_iter()
            .flatten()
        {
            pieces.push(piece);
        }
        pieces.extend([
            self.thigh.as_slice(),
            self.trunk.as_slice(),
            self.neck.as_slice(),
            self.head.as_slice(),
            self.ear_flap.as_slice(),
        ]);
        if let Some(horn) = &self.horn {
            pieces.push(horn);
        }
        pieces
    }

    /// Ce point est-il sous la peau ?
    #[must_use]
    pub fn covers(&self, point: Vec2) -> bool {
        self.pieces()
            .into_iter()
            .any(|piece| inside(&smooth(piece, 8), point))
    }
}

/// La courbe fermée et lisse qui passe par ces points, en `steps` points
/// d'un point au suivant.
#[must_use]
pub fn smooth(points: &[Vec2], steps: usize) -> Vec<Vec2> {
    let count = points.len();
    let steps = steps.max(1);
    let mut curve = Vec::with_capacity(count * steps);
    for index in 0..count {
        let before = points[(index + count - 1) % count];
        let from = points[index];
        let to = points[(index + 1) % count];
        let after = points[(index + 2) % count];
        let (first, second) = (
            from + (to - before) * (1.0 / 6.0),
            to - (after - from) * (1.0 / 6.0),
        );
        for step in 0..steps {
            let t = step as f32 / steps as f32;
            let s = 1.0 - t;
            curve.push(
                from * (s * s * s)
                    + first * (3.0 * s * s * t)
                    + second * (3.0 * s * t * t)
                    + to * (t * t * t),
            );
        }
    }
    curve
}

/// Le contour d'un membre : une ligne du milieu, et sa demi-épaisseur en
/// chaque point.
#[must_use]
pub fn tube(middle: &[(Vec2, f32)]) -> Vec<Vec2> {
    let Some(last) = middle.len().checked_sub(1) else {
        return Vec::new();
    };
    let aside = |index: usize| {
        let along = middle[(index + 1).min(last)].0 - middle[index.saturating_sub(1)].0;
        let length = along.length().max(1e-6);
        Vec2::new(-along.y / length, along.x / length) * middle[index].1
    };
    let mut outline: Vec<Vec2> = (0..=last)
        .map(|index| middle[index].0 + aside(index))
        .collect();
    outline.extend((0..=last).rev().map(|index| middle[index].0 - aside(index)));
    outline
}

/// Un contour fermé dont chaque point est poussé vers le dehors de sa
/// propre distance, le long de la bissectrice de ses deux côtés.
#[must_use]
pub fn inflate(outline: &[Vec2], by: &[f32]) -> Vec<Vec2> {
    let count = outline.len();
    // Le sens du contour dit de quel côté est le dehors.
    let turn: f32 = (0..count)
        .map(|index| outline[index].cross(outline[(index + 1) % count]))
        .sum();
    let side = if turn < 0.0 { -1.0 } else { 1.0 };
    (0..count)
        .map(|index| {
            let before = outline[(index + count - 1) % count];
            let after = outline[(index + 1) % count];
            let along = (after - before).normalize_or_zero();
            let outward = Vec2::new(along.y, -along.x) * side;
            outline[index] + outward * by.get(index).copied().unwrap_or(0.0)
        })
        .collect()
}

/// Ce qui reste d'un contour fermé au-dessus d'une hauteur.
fn above_height(outline: &[Vec2], height: f32) -> Vec<Vec2> {
    clip(outline, Vec2::new(0.0, -height), Vec2::new(0.0, 1.0))
}

/// La hauteur du dessus de la tête (le haut de son contour, de la nuque au
/// bout du nez) à `part` de sa longueur, dans le repère de la tête.
fn top_of(outline: &[(f32, f32)], part: f32) -> f32 {
    let nose =
        outline.iter().enumerate().fold(
            0,
            |far, (index, knot)| if knot.0 > outline[far].0 { index } else { far },
        );
    let top = &outline[..=nose];
    let Some(&first) = top.first() else {
        return 0.0;
    };
    if part <= first.0 {
        return first.1;
    }
    for pair in top.windows(2) {
        let ((a, below_a), (b, below_b)) = (pair[0], pair[1]);
        if part <= b {
            return below_a + (below_b - below_a) * (part - a) / (b - a).max(1e-6);
        }
    }
    top[top.len() - 1].1
}

/// Ce qui reste d'un contour fermé d'un côté de la droite qui passe par
/// `origin` : le côté d'où `outward` s'éloigne.
pub(super) fn clip(outline: &[Vec2], origin: Vec2, outward: Vec2) -> Vec<Vec2> {
    let beyond = |point: Vec2| (point - origin).dot(outward);
    let mut kept = Vec::with_capacity(outline.len() + 2);
    for index in 0..outline.len() {
        let (from, to) = (outline[index], outline[(index + 1) % outline.len()]);
        let (before, after) = (beyond(from), beyond(to));
        if (before <= 0.0) != (after <= 0.0) {
            kept.push(from + (to - from) * (before / (before - after)));
        }
        if after <= 0.0 {
            kept.push(to);
        }
    }
    kept
}

/// De combien le bas de la cuisse descend vers l'arrière, en degrés, sous
/// le grasset : ce que la jambe peut tourner vers l'avant sans rien ouvrir
/// sous la fesse.
const HAUNCH_SLOPE: f32 = 24.0;

/// Un contour de la cuisse entière (ou de sa laine) en deux morceaux qui se
/// recouvrent : la cuisse, qui reste avec le tronc, et la jambe, qui tourne
/// autour du grasset. La cuisse s'arrête un peu sous le grasset à l'avant,
/// et descend en biais vers l'arrière ; la jambe commence un peu au-dessus
/// du grasset, cachée sous la cuisse, le long du même biais : rien ne
/// s'ouvre quand la jambe tourne, et peu de chose dépasse sous la fesse.
pub(super) fn split_thigh(outline: &[Vec2], stifle: Vec2, unit: f32) -> (Vec<Vec2>, Vec<Vec2>) {
    let (rise, run) = HAUNCH_SLOPE.to_radians().sin_cos();
    let below = Vec2::new(rise, run);
    let haunch = clip(outline, Vec2::new(stifle.x, stifle.y + 4.0 * unit), below);
    // Le coin du bas de la cuisse, sous la fesse, est abattu : on le voit
    // quand la jambe part loin en arrière.
    let corner = haunch
        .iter()
        .copied()
        .fold(None, |lowest: Option<Vec2>, point| match lowest {
            Some(lowest) if lowest.y >= point.y => Some(lowest),
            _ => Some(point),
        });
    let haunch = match corner {
        Some(corner) => {
            let aside = (below + Vec2::new(-1.0, 0.0)).normalize_or_zero();
            let trimmed = clip(&haunch, corner - aside * (2.5 * unit), aside);
            let rounder = (below * 0.35 + aside).normalize_or_zero();
            let steeper = (Vec2::new(-1.0, 0.0) * 0.35 + aside).normalize_or_zero();
            let trimmed = clip(&trimmed, corner - rounder * (1.9 * unit), rounder);
            clip(&trimmed, corner - steeper * (1.9 * unit), steeper)
        }
        None => haunch,
    };
    let gaskin = clip(outline, Vec2::new(stifle.x, stifle.y - 4.0 * unit), -below);
    (haunch, gaskin)
}

/// Un morceau tourné autour d'une charnière, en degrés : dans le sens qui
/// ouvre la bouche d'un animal tourné vers la droite (son menton descend).
#[must_use]
pub fn swing(piece: &[Vec2], hinge: Vec2, degrees: f32) -> Vec<Vec2> {
    let turn = degrees.to_radians();
    piece
        .iter()
        .map(|&point| hinge + (point - hinge).rotated(turn))
        .collect()
}

/// Où une droite traverse un contour fermé : la première et la dernière
/// traversée, comptées depuis `origin` en longueurs de `direction`.
#[must_use]
pub fn cut(outline: &[Vec2], origin: Vec2, direction: Vec2) -> Option<(f32, f32)> {
    let square = direction.dot(direction);
    if square <= 0.0 {
        return None;
    }
    let aside = |point: Vec2| direction.cross(point - origin);
    let mut ends: Option<(f32, f32)> = None;
    for index in 0..outline.len() {
        let (a, b) = (outline[index], outline[(index + 1) % outline.len()]);
        let (left, right) = (aside(a), aside(b));
        if (left > 0.0) == (right > 0.0) {
            continue;
        }
        let crossing = a + (b - a) * (left / (left - right));
        let along = (crossing - origin).dot(direction) / square;
        ends = Some(ends.map_or((along, along), |(first, last)| {
            (first.min(along), last.max(along))
        }));
    }
    ends
}

/// Ce point est-il dans ce polygone ?
pub(super) fn inside(polygon: &[Vec2], point: Vec2) -> bool {
    let mut odd = false;
    for index in 0..polygon.len() {
        let (a, b) = (polygon[index], polygon[(index + 1) % polygon.len()]);
        if (a.y > point.y) != (b.y > point.y)
            && point.x < a.x + (b.x - a.x) * (point.y - a.y) / (b.y - a.y)
        {
            odd = !odd;
        }
    }
    odd
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::template::sheep::{BUILD, SKULL, SPINE};

    /// Le bélier Texel de 72 cm au garrot.
    pub(crate) const RAM: Measures = Measures {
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

    pub(crate) const FLESH: Flesh = Flesh {
        belly: 0.07,
        flank: 0.04,
        jaw: 0.66,
        muzzle: 0.25,
        forearm: [0.12, 0.069, 0.06],
        cannon: 0.046,
        gaskin: 0.097,
        breech: 0.076,
        hoof: 0.176,
        hoof_angle: 50.0,
        scrotum: Some((0.19, 0.27)),
        ear: Ear {
            length: 0.37,
            width: 0.42,
            carriage: 10.0,
            turn: 0.7,
        },
        sheath: Some((0.55, 0.06)),
        udder: None,
        horn: None,
        fleece: Some(Fleece {
            back: 0.135,
            belly: 0.11,
            breech: 0.11,
            chest: 0.11,
            neck: 0.11,
            tail: 0.03,
            legs: (0.375, 0.375),
            head: None,
            fibre: None,
            growth: None,
            regions: None,
        }),
    };

    fn ram() -> (Stance, Body) {
        let stance = Stance::new(&RAM, &BUILD, &SPINE).expect("un squelette");
        let body = Body::new(&stance, &RAM, &SKULL, &FLESH);
        (stance, body)
    }

    #[test]
    fn the_skin_covers_every_joint_of_the_skeleton() {
        let (s, body) = ram();
        let mut joints = s.spine.clone();
        joints.extend([
            s.neck_base,
            s.hip_point,
            s.fore.shoulder,
            s.fore.elbow,
            s.fore.carpus,
            s.fore.fetlock,
            s.hind.hip,
            s.hind.stifle,
            s.hind.hock,
            s.hind.fetlock,
            s.hock_point,
            (s.tail[0] + s.tail[1]) * 0.5,
        ]);
        for joint in joints {
            assert!(body.covers(joint), "{joint:?}");
        }
        // Ce qui est devant le nez, au-dessus du dos ou sous le ventre n'est
        // pas dans l'animal.
        assert!(!body.covers(s.muzzle + Vec2::new(3.0, 0.0)));
        assert!(!body.covers(Vec2::new(40.0, -80.0)));
        assert!(!body.covers(Vec2::new(40.0, -25.0)));
    }

    #[test]
    fn its_top_line_and_its_chest_floor_are_those_measured() {
        let (s, body) = ram();
        let trunk = smooth(&body.trunk, 8);
        let top = trunk.iter().map(|p| -p.y).fold(f32::MIN, f32::max);
        // Le dessus : la croupe, un demi-centimètre de peau en plus.
        assert!((top - (RAM.croup + 0.5)).abs() < 0.4, "{top}");
        // Sous le coude, le dessous de la poitrine est à la profondeur
        // mesurée sous le garrot.
        let under_the_elbow = trunk
            .iter()
            .filter(|p| (p.x - s.fore.elbow.x).abs() < 2.0 && -p.y < 50.0)
            .map(|p| -p.y)
            .fold(f32::MAX, f32::min);
        let floor = RAM.withers - RAM.chest_depth;
        assert!((under_the_elbow - floor).abs() < 1.2, "{under_the_elbow}");
        // Le ventre descend un peu plus bas, de ce que dit la race.
        let lowest = trunk.iter().map(|p| -p.y).fold(f32::MAX, f32::min);
        assert!(lowest < floor && lowest > floor - 1.6 * FLESH.belly * RAM.chest_depth);
    }

    #[test]
    fn nothing_goes_under_the_ground_and_the_hooves_stand_on_it() {
        let (s, body) = ram();
        for piece in body.pieces() {
            for point in smooth(piece, 8) {
                assert!(point.y < 0.5 && point.x.is_finite() && point.y.is_finite());
            }
        }
        let length = FLESH.hoof * RAM.chest_depth;
        for ((hoof, limb), dewclaw) in body
            .hooves
            .iter()
            .zip([
                (s.hind.toe, s.hind.coffin, s.hind.fetlock),
                (s.fore.toe, s.fore.coffin, s.fore.fetlock),
            ])
            .zip(body.dewclaws)
        {
            let (toe, coffin, fetlock) = limb;
            // La pointe est le bout du doigt ; l'onglon a la longueur de la
            // race, et sa paroi fait avec le sol l'angle de la race.
            assert_eq!(hoof[0], toe);
            assert_eq!(hoof[1].y, 0.0);
            assert!((hoof[0].x - hoof[1].x - length).abs() < 1e-4);
            let wall = hoof[3] - hoof[0];
            assert!(((-wall.y).atan2(-wall.x).to_degrees() - FLESH.hoof_angle).abs() < 1e-3);
            assert!((wall.length() - 0.75 * length).abs() < 1e-4);
            // L'articulation de la troisième phalange est dans l'onglon ; le
            // boulet tombe en arrière du talon, l'ergot derrière lui.
            assert!(inside(hoof, coffin), "{coffin:?}");
            assert!(fetlock.x < hoof[1].x + 0.5 && dewclaw.x < fetlock.x);
            assert!(body.covers(dewclaw));
        }
    }

    #[test]
    fn a_bigger_animal_has_the_same_body_only_bigger() {
        let (_, body) = ram();
        let scale = 1.25;
        let big = Measures {
            withers: RAM.withers * scale,
            croup: RAM.croup * scale,
            chest_depth: RAM.chest_depth * scale,
            body_length: RAM.body_length * scale,
            head_length: RAM.head_length * scale,
            poll: RAM.poll * scale,
            tail_length: RAM.tail_length * scale,
            carpus: RAM.carpus * scale,
            fore_fetlock: RAM.fore_fetlock * scale,
            hock: RAM.hock * scale,
            hind_fetlock: RAM.hind_fetlock * scale,
        };
        let stance = Stance::new(&big, &BUILD, &SPINE).expect("un squelette");
        let bigger = Body::new(&stance, &big, &SKULL, &FLESH);
        for (piece, same) in bigger.pieces().into_iter().zip(body.pieces()) {
            assert_eq!(piece.len(), same.len());
            for (point, small) in piece.iter().zip(same) {
                assert!((*point - *small * scale).length() < 0.05, "{point:?}");
            }
        }
        for (mark, small) in [
            (bigger.eye, body.eye),
            (bigger.jaw_hinge, body.jaw_hinge),
            (bigger.ear, body.ear),
            (bigger.nostril, body.nostril),
            (bigger.mouth[1], body.mouth[1]),
        ] {
            assert!((mark - small * scale).length() < 0.05, "{mark:?}");
        }
    }

    #[test]
    fn only_the_entire_male_carries_a_scrotum() {
        let (s, body) = ram();
        let scrotum = body.scrotum.as_ref().expect("un bélier");
        let outline = smooth(scrotum, 8);
        let (front, back) = outline
            .iter()
            .fold((f32::MIN, f32::MAX), |(a, b), p| (a.max(p.x), b.min(p.x)));
        // Sept centimètres d'avant en arrière, et il pend sous le grasset
        // sans descendre jusqu'au jarret.
        assert!((front - back - 0.19 * RAM.chest_depth).abs() < 0.8);
        let bottom = outline.iter().map(|p| -p.y).fold(f32::MAX, f32::min);
        assert!(bottom < -s.hind.stifle.y && bottom > -s.hind.hock.y);
        let ewe = Flesh {
            scrotum: None,
            sheath: None,
            ..FLESH
        };
        let without = Body::new(&s, &RAM, &SKULL, &ewe);
        assert_eq!(without.scrotum, None);
        assert_eq!(without.sheath, None);
        assert_eq!(without.pieces().len() + 2, body.pieces().len());
    }

    #[test]
    fn the_body_measures_what_its_flesh_says() {
        let (s, body) = ram();
        let depth = RAM.chest_depth;
        let across = Vec2::new(1.0, 0.0);
        let width = |outline: &[Vec2], at: Vec2| {
            let (back, front) = cut(&smooth(outline, 8), at, across).expect("traversé");
            front - back
        };
        // L'avant-bras à son milieu, le canon au milieu du sien.
        let forearm = width(&body.fore_leg, (s.fore.elbow + s.fore.carpus) * 0.5);
        assert!(
            (forearm - 2.0 * FLESH.forearm[1] * depth).abs() < 0.4,
            "{forearm}"
        );
        let cannon = width(&body.fore_leg, (s.fore.carpus + s.fore.fetlock) * 0.5);
        assert!(
            (cannon - 2.0 * FLESH.cannon * depth).abs() < 0.3,
            "{cannon}"
        );
        let hind = width(&body.hind_leg, (s.hind.hock + s.hind.fetlock) * 0.5);
        assert!((hind - 2.0 * FLESH.cannon * depth).abs() < 0.5, "{hind}");
        // La tête, du front à la ganache, là où elle est la plus haute.
        let face = s.muzzle - s.poll;
        let under = Vec2::new(-face.y, face.x);
        let head = smooth(&body.head, 8);
        let height = |part: f32| {
            cut(&head, s.poll + face * part, under).map_or(0.0, |(top, bottom)| bottom - top)
        };
        let tallest = (20..=50)
            .map(|part| height(part as f32 / 100.0))
            .fold(f32::MIN, f32::max);
        assert!((tallest - FLESH.jaw).abs() < 0.02, "{tallest}");
        // Le bout du museau.
        assert!(
            (height(0.96) - FLESH.muzzle).abs() < 0.02,
            "{}",
            height(0.96)
        );
        // Le ventre, au plus bas, sous le dessous de la poitrine.
        let lowest = smooth(&body.trunk, 8)
            .iter()
            .map(|p| -p.y)
            .fold(f32::MAX, f32::min);
        let floor = RAM.withers - depth;
        assert!(
            (floor - lowest - FLESH.belly * depth).abs() < 0.5,
            "{lowest}"
        );
    }

    #[test]
    fn the_head_carries_its_eye_its_ear_and_its_mouth_where_the_skull_has_them() {
        let (s, body) = ram();
        let face = s.muzzle - s.poll;
        let length = face.length();
        let along = |mark: Vec2| (mark - s.poll).dot(face) / (length * length);
        let below = |mark: Vec2| face.cross(mark - s.poll) / (length * length);
        // L'œil est au tiers de la tête, au-dessus de la ligne qui va de la
        // nuque au nez ; la charnière de la mâchoire derrière lui, sous
        // cette ligne mais au-dessus de la bouche ; l'oreille derrière la
        // charnière.
        assert!((along(body.eye) - SKULL.eye.0).abs() < 1e-4);
        assert!(below(body.eye) < 0.0);
        assert!(along(body.jaw_hinge) < along(body.eye));
        assert!(below(body.jaw_hinge) > 0.0 && below(body.jaw_hinge) < below(body.mouth[1]));
        assert!(along(body.ear) < along(body.jaw_hinge));
        assert!(along(body.mouth[0]) > along(body.mouth[1]));
        for mark in [
            body.eye,
            body.jaw_hinge,
            body.ear,
            body.nostril,
            body.mouth[1],
        ] {
            assert!(body.covers(mark), "{mark:?}");
        }
        // Le dessus de la tête reste à la hauteur de la nuque, à deux doigts
        // près : le front ne monte pas plus haut que le garrot.
        let top = smooth(&body.head, 8)
            .iter()
            .map(|p| -p.y)
            .fold(f32::MIN, f32::max);
        assert!(
            top > RAM.poll && top < RAM.poll + 0.15 * RAM.head_length,
            "{top}"
        );
        assert!(top < RAM.withers + 1.0);
    }

    #[test]
    fn the_lower_jaw_swings_open_around_its_hinge() {
        let (_, body) = ram();
        // Fermée, la mâchoire du bas est dans la tête, sa charnière au bord.
        let head = smooth(&body.head, 8);
        for point in &body.jaw {
            let inward = *point + (body.eye - *point) * 0.04;
            assert!(inside(&head, inward), "{point:?}");
        }
        // Ouverte en grand, ses incisives s'écartent de trois dixièmes de
        // leur distance à la charnière : 56,6 mm pour une mâchoire de
        // 185 mm, ce qui a été mesuré.
        let front = body.mouth[0];
        let reach = (front - body.jaw_hinge).length();
        let open = swing(&[front, body.jaw_hinge], body.jaw_hinge, SKULL.gape);
        assert!(((open[0] - front).length() / reach - 56.6 / 185.1).abs() < 0.002);
        assert_eq!(open[1], body.jaw_hinge);
        // Le menton descend, et rien ne change de taille.
        let jaw = swing(&body.jaw, body.jaw_hinge, SKULL.gape);
        let lowest = |piece: &[Vec2]| piece.iter().map(|p| p.y).fold(f32::MIN, f32::max);
        assert!(lowest(&jaw) > lowest(&body.jaw) + 1.0);
        for (turned, still) in jaw.iter().zip(&body.jaw) {
            let (a, b) = (*turned - body.jaw_hinge, *still - body.jaw_hinge);
            assert!((a.length() - b.length()).abs() < 1e-3);
        }
        assert_eq!(swing(&body.jaw, body.jaw_hinge, 0.0).len(), body.jaw.len());
    }

    #[test]
    fn an_open_mouth_shows_its_incisors_its_tongue_and_nothing_above_them() {
        let (_, body) = ram();
        // Fermée : les incisives du bas touchent le bourrelet d'en haut, à
        // l'entrée de la bouche ; la langue est dans la mâchoire du bas ; le
        // haut de la tête et la mâchoire font la tête entière.
        let centre = |piece: &[Vec2]| {
            piece.iter().fold(Vec2::ZERO, |sum, p| sum + *p) * (1.0 / piece.len() as f32)
        };
        // (la langue et le haut des incisives sont au-dessus du bord de la
        // mâchoire, cachés par le haut de la tête tant que la bouche est
        // fermée).
        let upper = smooth(&body.upper_head, 8);
        assert!(inside(&upper, centre(&body.tongue)) && inside(&upper, centre(&body.pad)));
        assert!(inside(&smooth(&body.head, 8), centre(&body.incisors)));
        let near = |a: &[Vec2], b: &[Vec2]| {
            a.iter()
                .flat_map(|p| b.iter().map(move |q| (*p - *q).length()))
                .fold(f32::MAX, f32::min)
        };
        assert!(near(&body.incisors, &body.pad) < 0.03 * RAM.head_length);
        assert!((centre(&body.incisors) - body.mouth[0]).length() < 0.08 * RAM.head_length);
        let head = smooth(&body.head, 8);
        for point in body.upper_head.iter().chain(&body.jaw) {
            let inward = *point + (body.eye - *point) * 0.05;
            assert!(inside(&head, inward), "{point:?}");
        }
        // Ouverte en grand : les incisives s'écartent du bourrelet de ce
        // qu'on a mesuré (trois dixièmes de leur distance à la charnière),
        // la langue descend avec la mâchoire, le coin de la bouche ne bouge
        // pas.
        let open = body.open_mouth(SKULL.gape);
        let gap = near(&open.incisors, &body.pad);
        let reach = (centre(&body.incisors) - body.jaw_hinge).length();
        assert!((gap / reach - 0.3).abs() < 0.06, "{}", gap / reach);
        assert!(centre(&open.tongue).y > centre(&body.tongue).y + 1.0);
        assert_eq!(open.cavity[0], body.mouth[1]);
        assert_eq!(open.cavity[1], body.mouth[0]);
        assert!(open.cavity[2].y > body.mouth[0].y + 3.0);
        assert!(open.cavity[3].y > open.cavity[0].y);
        // La joue va de la charnière au coin de la bouche, puis revient par
        // le bord de la mâchoire descendue.
        assert_eq!(open.cheek[0], body.jaw_hinge);
        assert_eq!(open.cheek[4], body.mouth[1]);
        assert!(open.cheek[5].y > open.cheek[4].y && open.cheek.len() == 9);
        assert_eq!(body.open_mouth(0.0).jaw.len(), body.jaw.len());
    }

    #[test]
    fn the_jaw_tucks_under_the_upper_head_along_the_cheek() {
        // Bouche fermée, le bord du haut de la mâchoire, du coin de la
        // bouche à la branche montante, est sous le haut de la tête : rien
        // ne s'ouvre entre les deux.
        let (_, body) = ram();
        let upper = smooth(&body.upper_head, 16);
        let edge = &body.jaw[body.jaw.len() - 4..];
        for pair in edge.windows(2) {
            for step in 1..8 {
                let point = pair[0].lerp(pair[1], step as f32 / 8.0);
                assert!(inside(&upper, point), "{point:?}");
            }
        }
    }

    #[test]
    fn the_cheek_lies_under_the_facial_crest_and_the_orbit_around_the_eye() {
        let (_, body) = ram();
        let head = smooth(&body.head, 8);
        // Le masséter et la crête sont dans la tête ; la crête court sous
        // l'œil, du tubercule facial, en avant de l'œil, vers la charnière.
        for point in body.masseter.iter().chain(&body.crest) {
            assert!(inside(&head, *point), "{point:?}");
        }
        let (tuber, back) = (body.crest[0], body.crest[body.crest.len() - 1]);
        assert!(tuber.x > body.eye.x && back.x < body.eye.x);
        assert!(body.crest.iter().all(|point| point.y > body.eye.y));
        // Le masséter passe du haut de la tête à la mâchoire : son haut sur
        // le haut de la tête, son bas sur la mâchoire.
        let (upper, jaw) = (smooth(&body.upper_head, 8), smooth(&body.jaw, 8));
        assert!(body.masseter.iter().any(|point| inside(&jaw, *point)));
        assert!(
            body.masseter
                .iter()
                .any(|point| inside(&upper, *point) && !inside(&jaw, *point))
        );
        // L'orbite entoure l'œil ; la fosse larmière est devant elle, à sa
        // hauteur.
        let [front, top, back, bottom] = body.orbit;
        assert!(front.x > body.eye.x - 1.0 && back.x < body.eye.x);
        assert!(top.y < body.eye.y && bottom.y > body.eye.y);
        assert!(body.lacrimal.x > front.x && (body.lacrimal.y - body.eye.y).abs() < 2.0);
    }

    /// Un bélier en longue laine, la tête et les pattes laineuses (comme le
    /// Nez noir du Valais).
    fn woolly() -> (Stance, Body) {
        let s = Stance::new(&RAM, &BUILD, &SPINE).expect("un squelette");
        let fleece = FLESH.fleece.map(|fleece| Fleece {
            legs: (0.14, 0.14),
            head: Some(HeadWool {
                topknot: 0.3,
                mask: 0.42,
                behind_eye: 0.11,
                curls: 0.02,
            }),
            ..fleece
        });
        let body = Body::new(&s, &RAM, &SKULL, &Flesh { fleece, ..FLESH });
        (s, body)
    }

    #[test]
    fn a_fleece_grows_its_staple_and_weighs_what_the_shorn_fleece_weighs() {
        // Le standard du Nez noir : 10 cm en six mois, 2,75 kg en suint pour
        // six mois, une brebis de 80 kg ; le rendement d'une laine longue.
        let growth = WoolGrowth {
            rate: 10.0 / 6.0,
            months: 6.0,
            shorn: (2.75, 6.0),
            clean: 0.78,
            weight: 80.0,
        };
        assert!((growth.staple() - 10.0).abs() < 1e-4);
        assert!((growth.skin() - 1.695).abs() < 0.01, "{}", growth.skin());
        // Toute la toison lavée, répartie sur la peau.
        let total = growth.per_area() * growth.skin() * 1e4;
        assert!((total - 2750.0 * 0.78).abs() < 1.0, "{total}");
        // Une laine grossière : de cinq à vingt fibres par millimètre carré ;
        // une mèche de 1,5 cm à la base en porte un à deux milliers, et pèse
        // quelques dixièmes de gramme.
        let density = growth.density(36.0);
        assert!((5.0..20.0).contains(&density), "{density}");
        let (fibres, grams) = growth.lock(36.0, 1.5);
        assert!((1000.0..3000.0).contains(&fibres), "{fibres}");
        assert!((0.2..0.6).contains(&grams), "{grams}");
        // Un mois de plus : des fibres plus longues, autant de fibres (les
        // follicules ne changent pas).
        let longer = WoolGrowth {
            months: 7.0,
            ..growth
        };
        assert!((longer.density(36.0) - density).abs() < 1e-3 * density);
        assert!(longer.per_area() > growth.per_area());
        // La pousse donne la longueur du dos ; ailleurs, dans les
        // proportions des épaisseurs.
        let fleece = Fleece {
            back: 0.32,
            neck: 0.28,
            growth: Some(growth),
            ..FLESH.fleece.expect("une toison")
        };
        assert!((fleece.staple(fleece.back, 37.0) - 10.0).abs() < 1e-4);
        assert!((fleece.staple(fleece.neck, 37.0) - 8.75).abs() < 1e-4);
        let bare = Fleece {
            growth: None,
            ..fleece
        };
        assert!((bare.staple(0.28, 37.0) - 0.28 * 37.0).abs() < 1e-4);
    }

    #[test]
    fn a_blackface_fleece_is_longest_towards_the_shoulder_and_shortest_low_towards_the_thigh() {
        let regions = Regions::SCOTTISH_BLACKFACE;
        // Un flanc de 90 sur 30, du haut et de l'arrière au bas et à l'avant.
        let flank = (Vec2::new(0.0, -90.0), Vec2::new(90.0, -60.0));
        let site = |column: f32, row: f32| {
            Vec2::new(
                90.0 * (column + 0.5) / 3.0,
                -90.0 + 30.0 * (row + 0.5) / 3.0,
            )
        };
        // Aux neuf endroits, les mesures, par rapport à leur moyenne
        // (15,58 cm, 0,256 g/cm²).
        let near = |a: f32, b: f32| (a - b).abs() < 2e-3;
        assert!(near(
            regions.length_at(flank, site(2.0, 0.0)),
            16.58 / 15.58
        ));
        assert!(near(
            regions.length_at(flank, site(0.0, 2.0)),
            14.11 / 15.58
        ));
        assert!(near(
            regions.length_at(flank, site(1.0, 1.0)),
            15.95 / 15.58
        ));
        assert!(near(
            regions.weight_at(flank, site(2.0, 0.0)),
            0.351 / 0.256
        ));
        assert!(near(
            regions.weight_at(flank, site(1.0, 1.0)),
            0.213 / 0.256
        ));
        let ((short, long), (light, heavy)) = regions.spread();
        assert!(near(short, 14.11 / 15.58) && near(long, 16.58 / 15.58));
        assert!((light - 0.83).abs() < 0.01 && (heavy - 1.37).abs() < 0.01);
        // Entre deux endroits, à mi-chemin ; au-delà du flanc, le bord.
        let between = regions.length_at(flank, (site(1.0, 0.0) + site(2.0, 0.0)) * 0.5);
        assert!(near(between, 0.5 * (15.58 + 16.58) / 15.58));
        assert!(near(
            regions.length_at(flank, Vec2::new(200.0, -200.0)),
            16.58 / 15.58
        ));
        // Une toison de même longueur partout n'a pas de régions.
        let mean = (0..3)
            .flat_map(|row| (0..3).map(move |column| (column, row)))
            .map(|(column, row)| regions.length_at(flank, site(column as f32, row as f32)))
            .sum::<f32>()
            / 9.0;
        assert!(near(mean, 1.0));
    }

    #[test]
    fn a_fleece_measured_by_region_stands_taller_at_the_withers_than_at_the_croup() {
        let s = Stance::new(&RAM, &BUILD, &SPINE).expect("un squelette");
        let long = |regions: Option<Regions>| {
            let fleece = FLESH.fleece.map(|fleece| Fleece {
                back: 0.32,
                belly: 0.32,
                breech: 0.32,
                chest: 0.32,
                fibre: Some(36.0),
                regions,
                ..fleece
            });
            Body::new(&s, &RAM, &SKULL, &Flesh { fleece, ..FLESH })
        };
        let (even, measured) = (long(None), long(Some(Regions::SCOTTISH_BLACKFACE)));
        let flank = bounds(&even.trunk);
        let thick = |body: &Body, index: usize| (body.wool[3][index] - body.trunk[index]).length();
        // Le garrot (0) et la croupe (3) : l'épaisseur de chacun suit la
        // longueur des mèches à cet endroit du flanc.
        for index in [0, 3] {
            let expected = Regions::SCOTTISH_BLACKFACE.length_at(flank, even.trunk[index]);
            let ratio = thick(&measured, index) / thick(&even, index);
            assert!(
                (ratio - expected).abs() < 0.01,
                "{index} {ratio} {expected}"
            );
        }
        assert!(thick(&measured, 0) > 1.02 * thick(&measured, 3));
        assert_eq!(measured.regions, Some(Regions::SCOTTISH_BLACKFACE));
    }

    #[test]
    fn a_woolly_head_wears_a_hood_around_a_mask_that_keeps_the_eye_in_the_black() {
        let (s, body) = woolly();
        let hood = smooth(&body.hood, 8);
        assert!(hood.len() > 20);
        // L'œil et son tour restent dans le masque ; la racine de l'oreille
        // est dans la laine.
        assert!(!inside(&hood, body.eye));
        let length = (s.muzzle - s.poll).length();
        for step in 0..12 {
            let angle = step as f32 * std::f32::consts::TAU / 12.0;
            let around = body.eye + Vec2::new(angle.cos(), angle.sin()) * (0.05 * length);
            assert!(!inside(&hood, around), "{around:?}");
        }
        assert!(inside(&hood, body.ear));
        // Le toupet monte au-dessus du crâne, de près d'un tiers de tête.
        let top = |points: &[Vec2]| {
            points
                .iter()
                .fold(f32::MAX, |high, point| high.min(point.y))
        };
        let rise = top(&smooth(&body.head, 8)) - top(&hood);
        assert!((0.2 * length..0.4 * length).contains(&rise), "{rise}");
        // Il couvre le front jusqu'au-dessus de l'œil, pas le chanfrein.
        assert!(inside(&hood, body.eye + Vec2::new(0.0, -0.17 * length)));
        assert!(!inside(&hood, s.poll.lerp(s.muzzle, 0.7)));
        // Sans laine sur la tête, pas de capuche.
        assert!(ram().1.hood.is_empty());
    }

    #[test]
    fn long_locks_hang_to_one_level_under_the_belly_and_the_legs_stay_columns() {
        let s = Stance::new(&RAM, &BUILD, &SPINE).expect("un squelette");
        let long = FLESH.fleece.map(|fleece| Fleece {
            back: 0.32,
            belly: 0.32,
            breech: 0.32,
            chest: 0.32,
            neck: 0.28,
            ..fleece
        });
        let body = Body::new(
            &s,
            &RAM,
            &SKULL,
            &Flesh {
                fleece: long,
                ..FLESH
            },
        );
        // Sous le ventre, la frange tombe droit : les points du milieu à la
        // même hauteur. Une laine courte suit le ventre, plus bas au milieu.
        let trunk = &body.wool[3];
        assert!((trunk[8].y - trunk[9].y).abs() < 0.01 && (trunk[10].y - trunk[9].y).abs() < 0.01);
        let short = &ram().1.wool[3];
        assert!(short[9].y > short[8].y + 0.1 || short[9].y > short[10].y + 0.1);
        // Douze centimètres de laine sur le corps ne font pas des pattes en
        // tonneaux : la manche reste à l'épaisseur que porte une patte.
        let unit = RAM.chest_depth / REFERENCE_DEPTH;
        let widest = FLESH.forearm[0] * RAM.chest_depth + 0.6 * LEG_WOOL * unit;
        let sleeve = smooth(&body.wool[2], 8);
        let (left, right) = sleeve
            .iter()
            .fold((f32::MAX, f32::MIN), |(left, right), point| {
                (left.min(point.x), right.max(point.x))
            });
        assert!(right - left < 2.0 * widest + 2.0, "{}", right - left);
        assert!((body.staple - 0.32 * RAM.chest_depth).abs() < 1e-4);
    }

    #[test]
    fn leg_wool_below_the_knee_and_the_hock_goes_on_with_the_lower_leg() {
        let (s, body) = woolly();
        let boot = 0.14 * RAM.withers;
        for (index, joint) in [s.fore.carpus, s.hind.hock].into_iter().enumerate() {
            let wool = smooth(&body.shank_wool[index], 8);
            assert!(wool.len() > 8, "{index}");
            // Elle part du milieu de l'articulation, sous le disque de laine
            // qui l'entoure, et s'arrête au haut de la botte.
            assert!(inside(&wool, joint + Vec2::new(0.0, 0.5)));
            assert!(body.joint_wool[index] > 3.0, "{}", body.joint_wool[index]);
            let low = wool.iter().fold(f32::MIN, |low, point| low.max(point.y));
            assert!(
                (-low - boot).abs() < 3.5,
                "{index} : {} au lieu de {boot}",
                -low
            );
        }
        // La manche de la patte de devant s'arrête au carpe : le bas de la
        // patte porte le reste.
        let sleeve = smooth(&body.wool[2], 8);
        let low = sleeve.iter().fold(f32::MIN, |low, point| low.max(point.y));
        assert!(low < s.fore.carpus.y + body.joint_wool[0] + 0.5);
        // Une laine qui s'arrête au-dessus du genou : rien sur le bas des
        // pattes.
        let (_, short) = ram();
        assert!(short.shank_wool.iter().all(Vec::is_empty));
        assert_eq!(short.joint_wool, [0.0, 0.0]);
    }

    #[test]
    fn the_eye_is_an_almond_with_a_level_pupil_and_the_ram_has_a_sheath() {
        let (s, body) = ram();
        let face = s.muzzle - s.poll;
        let length = face.length();
        // L'ouverture de l'œil a la longueur du crâne, le long de la tête ;
        // l'œil est dedans, la pupille aussi, plus large que haute et à
        // plat.
        let lids = smooth(&body.eye_lids, 8);
        let (back, front) = cut(&lids, body.eye, face).expect("traversé");
        assert!(
            ((front - back) - SKULL.eye_opening.0).abs() < 0.01,
            "{}",
            front - back
        );
        assert!(inside(&lids, body.eye));
        for point in &body.pupil {
            assert!(inside(&lids, *point), "{point:?}");
        }
        let (left, right, top, bottom) = body.pupil.iter().fold(
            (f32::MAX, f32::MIN, f32::MAX, f32::MIN),
            |(l, r, t, b), p| (l.min(p.x), r.max(p.x), t.min(p.y), b.max(p.y)),
        );
        assert!(right - left > 1.3 * (bottom - top));
        assert!(((left + right) * 0.5 - body.eye.x).abs() < 1e-3);
        // Le naseau monte vers l'arrière.
        let slit = body.nostril_slit[1] - body.nostril_slit[0];
        assert_eq!(body.nostril_slit[0], body.nostril);
        assert!(slit.x < 0.0 && slit.y < 0.0 && slit.length() < 0.06 * length);
        // Le fourreau : sous le ventre, en avant des bourses, chez le mâle
        // seulement.
        let sheath = body.sheath.as_ref().expect("un bélier");
        let scrotum = body.scrotum.as_ref().expect("un bélier");
        let front_of = |piece: &[Vec2]| piece.iter().map(|p| p.x).fold(f32::MIN, f32::max);
        assert!(front_of(sheath) > front_of(scrotum) + 5.0);
        assert!(front_of(sheath) < s.fore.elbow.x);
        let lowest = sheath.iter().map(|p| -p.y).fold(f32::MAX, f32::min);
        let belly = smooth(&body.trunk, 8)
            .iter()
            .map(|p| -p.y)
            .fold(f32::MAX, f32::min);
        assert!(
            lowest < belly && lowest > belly - 0.12 * RAM.chest_depth,
            "{lowest} {belly}"
        );
        let ewe = Flesh {
            sheath: None,
            ..FLESH
        };
        assert_eq!(Body::new(&s, &RAM, &SKULL, &ewe).sheath, None);
    }

    #[test]
    fn each_leg_comes_in_two_pieces_that_overlap_at_its_joint() {
        let (s, body) = ram();
        let heights = |piece: &[Vec2]| {
            piece.iter().fold((f32::MAX, f32::MIN), |(low, high), p| {
                (low.min(-p.y), high.max(-p.y))
            })
        };
        // Devant : l'avant-bras descend jusqu'au carpe, le bas de la patte
        // en part ; les deux le contiennent.
        let (carpus, hock, stifle) = (-s.fore.carpus.y, -s.hind.hock.y, -s.hind.stifle.y);
        let (low, high) = heights(&body.forearm);
        assert!(low < carpus + 0.5 && low > carpus - 3.0 && high > -s.fore.elbow.y);
        let (low, high) = heights(&body.fore_shank);
        assert!(high > carpus - 0.5 && low < -s.fore.coffin.y + 1.0);
        assert!(inside(
            &smooth(&body.forearm, 8),
            s.fore.carpus + Vec2::new(0.0, -0.5)
        ));
        assert!(inside(
            &smooth(&body.fore_shank, 8),
            s.fore.carpus + Vec2::new(0.0, 0.5)
        ));
        // Derrière : la cuisse s'arrête sous le grasset (plus bas vers
        // l'arrière, sans atteindre le jarret), la jambe commence au-dessus
        // et descend jusqu'au jarret ; ensemble elles refont la cuisse
        // entière.
        let (low, _) = heights(&body.haunch);
        assert!(low < stifle - 3.0 && low > hock + 1.0, "{low}");
        let front = body
            .haunch
            .iter()
            .filter(|p| p.x > s.hind.stifle.x)
            .map(|p| -p.y)
            .fold(f32::MAX, f32::min);
        assert!(front > stifle - 6.0, "{front}");
        let (low, high) = heights(&body.gaskin);
        assert!(high > stifle + 3.0 && low < hock, "{low} {high}");
        let whole = smooth(&body.thigh, 6);
        for point in &whole {
            assert!(
                body.haunch
                    .iter()
                    .chain(&body.gaskin)
                    .any(|p| (*p - *point).length() < 1e-3),
                "{point:?}"
            );
        }
    }

    #[test]
    fn the_ear_is_a_leaf_of_the_length_its_breed_says() {
        let (_, body) = ram();
        let long = FLESH.ear.length * RAM.head_length;
        let flap = &body.ear_flap;
        let root = (flap[0] + flap[4]) * 0.5;
        assert!((root - body.ear).length() < 1e-3);
        // De profil, on en voit sept dixièmes ; elle pointe vers l'arrière,
        // un peu relevée ; sa largeur est celle de la race.
        let seen = flap[2] - root;
        assert!((seen.length() - FLESH.ear.turn * long).abs() < 1e-3);
        assert!(seen.x < 0.0 && seen.y < 0.0);
        assert!(((-seen.y).atan2(-seen.x).to_degrees() - FLESH.ear.carriage).abs() < 1e-2);
        assert!(((flap[1] - flap[3]).length() - FLESH.ear.width * long).abs() < 1e-3);
        // Pendante, elle descend ; pointée vers nous, on n'en voit presque
        // rien.
        let (s, _) = ram();
        let lop = Flesh {
            ear: Ear {
                carriage: -70.0,
                turn: 1.0,
                ..FLESH.ear
            },
            ..FLESH
        };
        let hanging = Body::new(&s, &RAM, &SKULL, &lop);
        assert!(hanging.ear_flap[2].y > hanging.ear.y + 0.8 * long);
        let end_on = Flesh {
            ear: Ear {
                turn: 0.0,
                ..FLESH.ear
            },
            ..FLESH
        };
        let short = Body::new(&s, &RAM, &SKULL, &end_on);
        assert!((short.ear_flap[2] - short.ear).length() < 0.06 * long);
    }

    #[test]
    fn a_ewe_carries_an_udder_between_her_belly_and_her_hocks() {
        let (s, ram) = ram();
        assert_eq!((ram.udder.is_some(), ram.teat.is_some()), (false, false));
        let dairy = Udder {
            depth: 0.35,
            length: 0.33,
            teat: 0.09,
        };
        let ewe = Flesh {
            scrotum: None,
            udder: Some(dairy),
            ..FLESH
        };
        let body = Body::new(&s, &RAM, &SKULL, &ewe);
        let (udder, teat) = (
            body.udder.as_ref().expect("une mamelle"),
            body.teat.as_ref().expect("un trayon"),
        );
        let pouch = smooth(udder, 8);
        let heights = |piece: &[Vec2]| {
            piece.iter().fold((f32::MAX, f32::MIN), |(low, high), p| {
                (low.min(-p.y), high.max(-p.y))
            })
        };
        let (floor, top) = heights(&pouch);
        let depth = RAM.chest_depth;
        // Elle part du ventre, descend de ce que dit la race, et reste
        // au-dessus des jarrets ; elle est longue de ce que dit la race.
        let belly = RAM.withers - depth + FLESH.flank * depth;
        assert!(
            top > belly && (belly - floor - dairy.depth * depth).abs() < 1.0,
            "{floor} {top}"
        );
        assert!(floor > -s.hind.hock.y);
        let (back, front) = pouch
            .iter()
            .fold((f32::MAX, f32::MIN), |(b, f), p| (b.min(p.x), f.max(p.x)));
        assert!(
            (front - back - dairy.length * depth).abs() < 1.2,
            "{}",
            front - back
        );
        // Le trayon dépasse sous son plancher, vers l'avant.
        let (tip, _) = heights(&smooth(teat, 8));
        assert!(tip < floor && floor - tip < dairy.teat * depth);
        assert!(teat[2].x > teat[0].x.min(teat[5].x));
        assert_eq!(body.pieces().len(), ram.pieces().len() + 1);
    }

    #[test]
    fn a_horn_coils_from_the_skull_with_its_length_its_sweep_and_its_taper() {
        let horn = Horn {
            length: 2.6,
            base: 0.25,
            sweep: 290.0,
            coil: 0.8,
            taper: 0.25,
            start: 145.0,
        };
        let (s, _) = ram();
        let horned = Flesh {
            horn: Some(horn),
            ..FLESH
        };
        let body = Body::new(&s, &RAM, &SKULL, &horned);
        let outline = body.horn.as_ref().expect("une corne");
        let count = outline.len() / 2;
        let (outer, inner) = outline.split_at(count);
        let long = horn.length * RAM.head_length;
        // La grande courbure a la longueur de la corne.
        let run: f32 = outer
            .windows(2)
            .map(|pair| (pair[1] - pair[0]).length())
            .sum();
        assert!((run - long).abs() < 0.02 * long, "{run}");
        // À la base, elle a sa largeur ; aux deux tiers, encore les trois
        // quarts ; à la pointe, presque rien.
        let width = |index: usize| (outer[index] - inner[count - 1 - index]).length();
        let base = horn.base * RAM.head_length;
        assert!((width(0) - base).abs() < 1e-3);
        let late = width(2 * (count - 1) / 3) / base;
        assert!((late - (1.0_f32 / 3.0).powf(0.25)).abs() < 0.03, "{late}");
        assert!(width(count - 1) < 0.4 * base);
        // Elle tourne de son arc : la direction de sa pointe a tourné
        // d'autant depuis sa base.
        let heading = |a: Vec2, b: Vec2| (b - a).y.atan2((b - a).x).to_degrees();
        let first = heading(outer[0], outer[1]);
        let last = heading(outer[count - 2], outer[count - 1]);
        let turned = (first - last).rem_euclid(360.0);
        assert!((turned - horn.sweep).abs() < 12.0, "{turned}");
        // Elle part du crâne vers le haut et l'arrière, passe au-dessus de
        // la tête, descend derrière elle et ramène sa pointe en dessous de
        // sa base.
        assert!(outer[1].y < outer[0].y && outer[1].x < outer[0].x);
        let top = outer.iter().map(|p| -p.y).fold(f32::MIN, f32::max);
        assert!(top > -body.eye.y + 0.4 * RAM.head_length);
        let rear = outer.iter().map(|p| p.x).fold(f32::MAX, f32::min);
        assert!(rear < s.poll.x - 0.3 * RAM.head_length);
        assert!(outer[count - 1].y > outer[0].y);
        // Une pointe qui rentre finit plus près du centre que la base.
        let centre = outer.iter().fold(Vec2::ZERO, |sum, p| sum + *p) * (1.0 / count as f32);
        assert!((outer[count - 1] - centre).length() < (outer[0] - centre).length());
        // Sans longueur ou sans arc, pas de corne.
        assert!(
            Horn {
                length: 0.0,
                ..horn
            }
            .outline(s.poll, s.muzzle - s.poll, 27.0)
            .is_empty()
        );
        assert!(
            Horn { sweep: 0.0, ..horn }
                .outline(s.poll, s.muzzle - s.poll, 27.0)
                .is_empty()
        );
        assert_eq!(body.pieces().len(), ram().1.pieces().len() + 1);
    }

    #[test]
    fn the_fleece_wraps_the_body_and_leaves_the_head_and_the_legs_bare() {
        let (s, body) = ram();
        let fleece = FLESH.fleece.expect("une toison");
        let depth = RAM.chest_depth;
        let wool: Vec<Vec<Vec2>> = body.wool.iter().map(|piece| smooth(piece, 8)).collect();
        let woolly = |point: Vec2| wool.iter().any(|piece| inside(piece, point));
        // Le tronc est dessous, tout entier ; le dessus de la toison est à
        // l'épaisseur de la laine au-dessus de la croupe, son dessous à
        // l'épaisseur de la laine sous le ventre.
        for point in smooth(&body.trunk, 4) {
            assert!(woolly(point), "{point:?}");
        }
        let all = || wool.iter().flatten();
        let top = all().map(|p| -p.y).fold(f32::MIN, f32::max);
        assert!(
            (top - (RAM.croup + 0.5 + fleece.back * depth)).abs() < 0.8,
            "{top}"
        );
        let bare_belly = smooth(&body.trunk, 8)
            .iter()
            .map(|p| -p.y)
            .fold(f32::MAX, f32::min);
        let low = smooth(&body.wool[3], 8)
            .iter()
            .map(|p| -p.y)
            .fold(f32::MAX, f32::min);
        assert!(
            (bare_belly - low - fleece.belly * depth).abs() < 0.8,
            "{low}"
        );
        // En laine, l'animal est plus long que nu, de la laine du poitrail
        // et de celle de la culotte.
        let (back, front) = all().fold((f32::MAX, f32::MIN), |(b, f), p| (b.min(p.x), f.max(p.x)));
        assert!(front - back > 92.9 + 0.8 * (fleece.chest + fleece.breech) * depth);
        assert!(front < body.eye.x);
        // La tête est nue, et le bas des pattes : sous la limite de la
        // laine, plus rien.
        for bare in [
            body.eye,
            s.muzzle,
            body.jaw_hinge,
            s.fore.carpus,
            s.hind.hock,
            s.fore.fetlock,
        ] {
            assert!(!woolly(bare), "{bare:?}");
        }
        let limit = fleece.legs.0 * RAM.withers;
        let sleeve = smooth(&body.wool[2], 8);
        let end = sleeve.iter().map(|p| -p.y).fold(f32::MAX, f32::min);
        assert!((end - limit).abs() < 1.5, "{end}");
        // Sans toison, pas de laine.
        let hairy = Flesh {
            fleece: None,
            ..FLESH
        };
        assert!(Body::new(&s, &RAM, &SKULL, &hairy).wool.is_empty());
    }

    #[test]
    fn inflating_an_outline_pushes_each_point_outward_by_its_own_distance() {
        let square = [
            Vec2::new(0.0, 0.0),
            Vec2::new(4.0, 0.0),
            Vec2::new(4.0, 4.0),
            Vec2::new(0.0, 4.0),
        ];
        let grown = inflate(&square, &[1.0, 0.0, 2.0]);
        // Chaque coin part le long de sa diagonale ; un coin sans distance
        // ne bouge pas ; le sens du contour ne change rien.
        assert!((grown[0] - Vec2::new(-0.70710677, -0.70710677)).length() < 1e-5);
        assert_eq!(grown[1], square[1]);
        assert!((grown[2] - Vec2::new(5.414214, 5.414214)).length() < 1e-4);
        assert_eq!(grown[3], square[3]);
        let mut turned = square;
        turned.reverse();
        let other = inflate(&turned, &[0.0, 2.0, 0.0, 1.0]);
        assert!((other[1] - grown[2]).length() < 1e-4 && (other[3] - grown[0]).length() < 1e-4);
    }

    #[test]
    fn a_line_cuts_an_outline_where_it_enters_and_where_it_leaves() {
        let square = [
            Vec2::new(1.0, 1.0),
            Vec2::new(5.0, 1.0),
            Vec2::new(5.0, 4.0),
            Vec2::new(1.0, 4.0),
        ];
        let (back, front) = cut(&square, Vec2::new(2.0, 2.0), Vec2::new(1.0, 0.0)).expect("dedans");
        assert!((back + 1.0).abs() < 1e-6 && (front - 3.0).abs() < 1e-6);
        // En longueurs de la direction donnée.
        let (up, down) = cut(&square, Vec2::new(2.0, 2.0), Vec2::new(0.0, 2.0)).expect("dedans");
        assert!((up + 0.5).abs() < 1e-6 && (down - 1.0).abs() < 1e-6);
        assert_eq!(cut(&square, Vec2::new(9.0, 9.0), Vec2::new(1.0, 0.0)), None);
        assert_eq!(cut(&square, Vec2::new(2.0, 2.0), Vec2::ZERO), None);
    }

    #[test]
    fn a_smooth_curve_goes_through_its_points_and_a_tube_has_its_thickness() {
        let square = [
            Vec2::new(0.0, 0.0),
            Vec2::new(4.0, 0.0),
            Vec2::new(4.0, 4.0),
            Vec2::new(0.0, 4.0),
        ];
        let curve = smooth(&square, 5);
        assert_eq!(curve.len(), 20);
        for (index, corner) in square.iter().enumerate() {
            assert!((curve[5 * index] - *corner).length() < 1e-5);
        }
        assert!(inside(&curve, Vec2::new(2.0, 2.0)));
        assert!(!inside(&curve, Vec2::new(6.0, 2.0)));
        let limb = tube(&[(Vec2::new(0.0, 0.0), 1.0), (Vec2::new(0.0, 10.0), 2.0)]);
        assert_eq!(limb.len(), 4);
        assert!(((limb[0] - limb[3]).length() - 2.0).abs() < 1e-5);
        assert!(((limb[1] - limb[2]).length() - 4.0).abs() < 1e-5);
        assert!(tube(&[]).is_empty());
    }
}
