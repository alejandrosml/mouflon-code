//! Les mèches pleines d'une laine longue, d'après la physique de la fibre.
//!
//! Une mèche est un faisceau de fibres libres : ni collées ni tressées, elles
//! plient chacune pour soi. Sa raideur et son poids croissent ensemble avec
//! le nombre de ses fibres ; la longueur sur laquelle la pesanteur la plie
//! est donc celle d'une seule fibre, ℓ = (E d² / 16 ρ g)^(1/3) (Goldstein,
//! Warren et Ball 2012, pour une queue de cheval) : moins de deux
//! centimètres pour une laine de 36 µm. Une tige pesante plus longue que
//! 1,986 ℓ ne tient pas debout sous son propre poids (Greenhill 1881) : une
//! longue mèche retombe et pend.
//!
//! La toison est faite de ces mèches, serrées sur la peau : leurs bases se
//! touchent. Près de la peau, la sous-laine (des fibres fines, presque deux
//! fois plus courtes que les longues) tient les bases ensemble, droites, en
//! un matelas ; au-delà, seules les fibres longues continuent, en mèches plus
//! fines qui retombent et pendent. Entre deux mèches qui pendent, on voit le
//! matelas, dans leur ombre.
//!
//! De côté, une mèche du flanc part vers nous : sa base ne se voit que par
//! son bout, et sa mèche pend droit. Une mèche du dos part vers le haut,
//! monte de la hauteur du matelas, puis retombe de côté. Une mèche de la
//! croupe ou du poitrail part dans le plan du dessin : elle se couche sur la
//! toison d'en dessous, puis pend où celle-ci devient verticale.
//!
//! La peau ne se tourne vers nous que près du bord de la vue : en travers,
//! un tronc de mouton est à peu près un stade, plat sur le flanc, arrondi au
//! dos, au ventre, au poitrail et à la croupe sur sa demi-largeur. Au-delà
//! de cette demi-largeur (et du matelas) en dedans du bord, elle nous fait
//! face : la mèche y pend sous sa racine.
//!
//! Tout est posé une fois, sur l'animal debout au repos ; le même animal a
//! toujours les mêmes mèches.

use std::f32::consts::PI;

use super::body::inside;
use super::mat::Field;
use crate::Vec2;
use crate::math::Rng;

/// Une mèche : son contour, ses deux bords (de son haut visible à la pointe,
/// où passe l'ombre entre elle et ses voisines), sa crête (sa ligne du
/// milieu) et les tours de son tire-bouchon : chacun, vu de côté, une boucle
/// en travers de la mèche, d'un bord à l'autre en passant par le point du
/// milieu tiré vers la pointe (un arc : son début, son point de contrôle, sa
/// fin).
///
/// Les mèches voisines ont la même clarté par colonnes (`clump`, de -1 à 1) :
/// de loin, la toison a ses bandes verticales de lumière et d'ombre.
///
/// Sa base, de la racine au haut du matelas, ne se voit de côté que près du
/// bord de la vue : une colonne de sous-laine large de la mèche, frisée en
/// travers (son contour, ses deux bords, ses frisures ; rien quand on la
/// voit par son bout, sous sa mèche).
#[derive(Clone)]
pub(super) struct Strand {
    pub outline: Vec<Vec2>,
    pub edges: [Vec<Vec2>; 2],
    pub crest: Vec<Vec2>,
    pub turns: Vec<[Vec2; 3]>,
    pub clump: f32,
    pub base: Vec<Vec2>,
    pub base_edges: [Vec<Vec2>; 2],
    pub base_turns: Vec<[Vec2; 3]>,
}

/// La kératine sèche : sa masse volumique (kg/m³ : 1,32 g/cm³) ; son module
/// de Young une fois la fibre reposée sous une charge qui dure (Pa : il ne
/// dépend plus de l'humidité ; Feughelman 1982) ; l'eau que prend la laine
/// dehors (part de son poids sec : 15 % à 65 % d'humidité, 23 % à 87 %, pour
/// une laine longue de Lincoln) ; la graisse, le suint et la poussière (part
/// du poids : la laine du Nez noir est pauvre en lanoline).
const KERATIN: f32 = 1320.0;
const MODULUS: f32 = 1.4e9;
const REGAIN: f32 = 0.2;
const GREASE: f32 = 0.15;
const GRAVITY: f32 = 9.81;

/// Une toison à deux couches, mesurée (Blackface écossais, six mois de
/// pousse ; Doney et Smith 1961) : 4,5 fibres fines pour une longue ; une
/// fibre longue pèse en moyenne 454 µg pour 15,58 cm, une fine 90 µg pour
/// 8,41 cm.
const FINE_PER_COARSE: f32 = 4.5;
const COARSE_FIBRE: (f32, f32) = (454.0, 15.58);
const FINE_FIBRE: (f32, f32) = (90.0, 8.41);

/// La largeur d'une mèche à sa base, en unités du dessin (de 1 à 2 cm, dit
/// le standard du Nez noir du Valais).
const BASE_WIDTH: f32 = 1.5;

/// La longueur sur laquelle la pesanteur plie une fibre de laine de ce
/// diamètre (µm), en centimètres.
pub(super) fn bending_length(fibre: f32) -> f32 {
    let d = fibre * 1e-6;
    let weight = KERATIN * (1.0 + REGAIN) * (1.0 + GREASE) * GRAVITY;
    (MODULUS * d * d / (16.0 * weight)).cbrt() * 100.0
}

/// La hauteur de la sous-laine, en part de la longueur de la mèche : la
/// longueur des fibres fines sur celle des longues.
pub(super) fn undercoat() -> f32 {
    FINE_FIBRE.1 / COARSE_FIBRE.1
}

/// La part de la largeur d'une mèche que gardent ses fibres longues seules,
/// au-delà de la sous-laine : la racine de leur part de la section (une
/// fibre a la section de sa masse par centimètre).
pub(super) fn outer_share() -> f32 {
    let coarse = COARSE_FIBRE.0 / COARSE_FIBRE.1;
    let fine = FINE_FIBRE.0 / FINE_FIBRE.1;
    (coarse / (coarse + FINE_PER_COARSE * fine)).sqrt()
}

/// La hauteur à laquelle une laine se tient debout, en centimètres, pour des
/// mèches de cette longueur et des fibres de ce diamètre (µm) : toute la
/// mèche si elle ne dépasse pas la plus grande hauteur qu'une tige pesante
/// tient dressée (1,986 longueur de pliage, Greenhill) ; sinon ce qui la
/// tient (le matelas de sous-laine, ou cette plus grande hauteur).
pub(super) fn standing(staple: f32, fibre: f32) -> f32 {
    let upright = GREENHILL * bending_length(fibre);
    if staple <= upright {
        staple
    } else {
        (undercoat() * staple).max(upright)
    }
}

/// La plus grande hauteur qu'une tige pesante tient dressée, encastrée à sa
/// base, en longueurs de pliage : (7,837)^(1/3) (Greenhill 1881).
const GREENHILL: f32 = 1.986;

/// La forme d'une mèche, en unités du dessin.
#[derive(Clone, Copy, Debug)]
pub(super) struct Lock {
    /// Sa longueur : celle de ses fibres longues.
    pub length: f32,
    /// Sa largeur à la base.
    pub width: f32,
    /// La longueur d'une de ses vagues.
    pub wave: f32,
    /// L'ampleur de ses vagues, de chaque côté.
    pub sway: f32,
    /// Le rayon de la boucle du bout.
    pub curl: f32,
    /// La longueur sur laquelle la pesanteur la plie.
    pub bend: f32,
    /// La hauteur du matelas de sous-laine d'où partent ses fibres longues.
    pub base: f32,
}

impl Lock {
    /// Une mèche de cette longueur, de fibres de ce diamètre (µm). D'après le
    /// standard du Nez noir du Valais et des photos : des mèches larges de 1 à
    /// 2 cm à la base, ondulées de deux à quatre vagues douces par dix
    /// centimètres, finies en boucles lâches ; de près, chaque mèche est une
    /// colonne de petites boucles empilées, comme un ressort.
    pub(super) fn of(length: f32, fibre: f32, unit: f32) -> Self {
        Self {
            length,
            width: BASE_WIDTH * unit,
            wave: 4.0 * unit,
            sway: 0.45 * unit,
            curl: 0.8 * unit,
            bend: bending_length(fibre),
            base: undercoat() * length,
        }
    }
}

/// Le pas des tours d'une mèche, en part de sa largeur ; d'où ils
/// commencent, en part de sa longueur, sur une mèche dont le haut est caché
/// sous les autres ; de combien chaque boucle descend vers la pointe, en
/// part du pas ; un sur huit manque.
const PITCH: f32 = 0.5;
const TURNS_FROM: f32 = 0.35;
const LOOP: f32 = 0.7;
const SKIPPED: f32 = 0.12;

/// La largeur d'une colonne de même clarté, en largeurs de mèche.
const CLUMP: f32 = 3.5;

/// Le pas de la ligne du milieu d'une mèche, en part de sa largeur.
const STEP: f32 = 0.8;
/// Les pas de la boucle du bout.
const CURL_STEPS: usize = 6;

/// Le penché d'une mèche au hasard (les follicules ne sont pas tous dans le
/// même sens), en radians de chaque côté.
const LEAN: f32 = 0.05;

/// Les racines : des candidates sur une grille dérangée au pas de
/// `GRID` largeur, tirées dans un ordre au hasard, gardées à `SPACING`
/// largeur au moins de celles déjà gardées (un tirage séquentiel au
/// hasard). À ce pas et à cette distance, il en reste autant qu'en tient une
/// peau couverte de bases larges d'une largeur qui se touchent (2/√3 par
/// largeur au carré ; mesuré sur un grand plan, et vérifié par un essai) :
/// les mèches se serrent comme sur l'animal, sans place vide entre elles.
const GRID: f32 = 0.35;
const SPACING: f32 = 0.70;

/// Près du bord de la vue, la peau fuit : sa part vue de face y tombe à
/// rien, et les racines s'y serrent ; jusqu'où (la plus petite part gardée).
const EDGE_SQUEEZE: f32 = 0.35;

/// Au-delà de cette part dans le plan du dessin, une mèche retombe dans ce
/// plan (sa montée se voit) ; en deçà, elle retombe vers nous ou loin de
/// nous.
const IN_PLANE: f32 = 0.5;

/// Les départs de la table des formes, de 0 (vers le bas) à π (vers le
/// haut), et les segments de chaque forme.
const HANG_STEPS: usize = 24;
const HANG_POINTS: usize = 32;

/// La peau du corps, vue de côté : ses morceaux (en contours lisses) et le
/// bord de leur réunion, le bord de la peau dans la vue (chaque côté avec sa
/// normale vers le dehors). Les morceaux ne sont qu'une façon de la
/// dessiner : la peau est d'un seul tenant, et c'est son bord à elle qui dit
/// où elle se tourne.
pub(super) struct Skin {
    pieces: Vec<Vec<Vec2>>,
    edges: Vec<[Vec2; 3]>,
    bounds: (Vec2, Vec2),
}

impl Skin {
    pub(super) fn new(pieces: Vec<Vec<Vec2>>) -> Self {
        let pieces: Vec<Vec<Vec2>> = pieces.into_iter().filter(|piece| piece.len() > 2).collect();
        let mut edges = Vec::new();
        for (index, piece) in pieces.iter().enumerate() {
            for k in 0..piece.len() {
                let (a, b) = (piece[k], piece[(k + 1) % piece.len()]);
                let middle = (a + b) * 0.5;
                let mut outward = Vec2::new(b.y - a.y, a.x - b.x).normalize_or_zero();
                if outward == Vec2::ZERO {
                    continue;
                }
                if inside(piece, middle + outward * 1e-3) {
                    outward = -outward;
                }
                // Un côté recouvert par un autre morceau est dedans.
                let covered = pieces
                    .iter()
                    .enumerate()
                    .any(|(other, shape)| other != index && inside(shape, middle));
                if !covered {
                    edges.push([a, b, outward]);
                }
            }
        }
        let mut bounds = (Vec2::new(f32::MAX, f32::MAX), Vec2::new(f32::MIN, f32::MIN));
        for point in pieces.iter().flatten() {
            bounds.0 = Vec2::new(bounds.0.x.min(point.x), bounds.0.y.min(point.y));
            bounds.1 = Vec2::new(bounds.1.x.max(point.x), bounds.1.y.max(point.y));
        }
        Self {
            pieces,
            edges,
            bounds,
        }
    }

    /// Ce point est-il sur la peau ?
    pub(super) fn covers(&self, point: Vec2) -> bool {
        self.pieces.iter().any(|piece| inside(piece, point))
    }

    /// La distance de ce point au bord de la peau en allant dans ce sens.
    fn ray(&self, from: Vec2, direction: Vec2) -> f32 {
        let mut far = f32::MAX;
        for &[a, b, _] in &self.edges {
            let edge = b - a;
            let det = direction.x * edge.y - direction.y * edge.x;
            if det.abs() < 1e-9 {
                continue;
            }
            let gap = a - from;
            let t = (gap.x * edge.y - gap.y * edge.x) / det;
            let u = (gap.x * direction.y - gap.y * direction.x) / det;
            if t > 0.0 && (0.0..=1.0).contains(&u) {
                far = far.min(t);
            }
        }
        if far == f32::MAX { 0.0 } else { far }
    }

    /// L'épaisseur de la peau à travers ce point, dans ce sens.
    fn chord(&self, point: Vec2, direction: Vec2) -> f32 {
        self.ray(point, direction) + self.ray(point, -direction)
    }

    /// Le matelas de cette hauteur sur cette peau.
    #[cfg(test)]
    fn mat(&self, height: f32) -> Field {
        Field::new(&self.pieces, height, self.bounds, 1.0)
    }

    /// Le matelas d'une hauteur qui change d'un endroit à l'autre (au plus
    /// `highest`).
    fn mat_varying(&self, height: &dyn Fn(Vec2) -> f32, highest: f32) -> Field {
        Field::varying(&self.pieces, height, highest, self.bounds, 1.0)
    }
}

/// Où pousse un morceau de laine : la peau du corps, ce que l'appelant garde
/// (`keep`), la demi-largeur du corps sous ce morceau, vu de face
/// (`across`, en unités du dessin : la distance sur laquelle la peau se
/// tourne vers nous depuis le bord de la vue ; l'infini pour un morceau à
/// peu près rond, dont on prend alors la demi-épaisseur dans le plan du
/// dessin), et la longueur de la toison selon l'endroit (`length`, par
/// rapport à celle de la mèche ; `longest` au plus).
pub(super) struct Ground<'a> {
    pub skin: &'a Skin,
    pub keep: &'a dyn Fn(Vec2) -> bool,
    pub across: f32,
    pub length: &'a dyn Fn(Vec2) -> f32,
    pub longest: f32,
}

/// Une toison de même longueur partout.
fn uniform(_: Vec2) -> f32 {
    1.0
}

impl<'a> Ground<'a> {
    /// Un morceau à peu près rond, d'une toison de même longueur partout.
    pub(super) fn round(skin: &'a Skin, keep: &'a dyn Fn(Vec2) -> bool) -> Self {
        Self {
            skin,
            keep,
            across: f32::INFINITY,
            length: &uniform,
            longest: 1.0,
        }
    }

    /// Le même, d'une toison dont la longueur change selon l'endroit.
    pub(super) fn growing(self, length: &'a dyn Fn(Vec2) -> f32, longest: f32) -> Self {
        Self {
            length,
            longest,
            ..self
        }
    }
}

/// Une racine : sa place, la normale de la peau dans le plan du dessin (de
/// longueur sa part dans ce plan : 1 au bord de la vue, 0 face à nous), et à
/// quelle profondeur sous le dehors du matelas, vue de côté, passe la toison
/// sur laquelle sa mèche se couche dans le plan où elle tombe : celle du haut
/// de sa base (rien au bord même de la vue ; plus, à mesure que la peau se
/// tourne vers nous).
#[derive(Clone, Copy, Debug)]
struct Root {
    at: Vec2,
    normal: Vec2,
    depth: f32,
}

/// La forme d'une tige pesante encastrée, partant à l'angle `start` de la
/// verticale descendante, longue de `ra` longueurs de pliage : ses points
/// (écart dans son plan, descente), en longueurs de pliage. L'équilibre
/// d'une tige pesante : φ'' = (ra − s) sin φ, φ(0) = `start`, φ'(ra) = 0
/// (le moment est nul au bout libre), résolu par la méthode de Newton sur
/// les angles de ses segments, en partant d'une tige déjà retombée (la
/// tige droite dressée est un équilibre instable dès que `ra` passe 1,986).
fn elastica(start: f32, ra: f32) -> Vec<(f32, f32)> {
    let n = HANG_POINTS;
    let ra = f64::from(ra.max(1e-3));
    let start = f64::from(start);
    let ds = ra / n as f64;
    let s: Vec<f64> = (0..n).map(|i| (i as f64 + 0.5) * ds).collect();
    // Dressée tout droit, une tige ne choisit pas de côté : un rien la penche.
    let lean = if start > std::f64::consts::PI - 0.02 {
        start - 0.05
    } else {
        start
    };
    let mut phi: Vec<f64> = s.iter().map(|&si| lean * (-si / 1.2).exp()).collect();
    for _ in 0..80 {
        let (mut a, mut b, mut c, mut r) = (vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n]);
        for j in 0..n {
            let (left, weight_left) = if j == 0 {
                (start, 2.0)
            } else {
                (phi[j - 1], 1.0)
            };
            let (right, weight_right) = if j == n - 1 {
                (phi[j], 0.0)
            } else {
                (phi[j + 1], 1.0)
            };
            let load = ra - s[j];
            r[j] = (weight_left * (phi[j] - left) + weight_right * (phi[j] - right)) / ds
                + load * phi[j].sin() * ds;
            b[j] = (weight_left + weight_right) / ds + load * phi[j].cos() * ds;
            if j > 0 {
                a[j] = -1.0 / ds;
            }
            if j < n - 1 {
                c[j] = -weight_right / ds;
            }
        }
        // La résolution d'un système à trois diagonales.
        let (mut cp, mut dp) = (vec![0.0; n], vec![0.0; n]);
        for j in 0..n {
            let mut m = b[j] - if j > 0 { a[j] * cp[j - 1] } else { 0.0 };
            if m.abs() < 1e-9 {
                m = 1e-9;
            }
            cp[j] = c[j] / m;
            dp[j] = (-r[j] - if j > 0 { a[j] * dp[j - 1] } else { 0.0 }) / m;
        }
        let mut step = vec![0.0; n];
        for j in (0..n).rev() {
            step[j] = dp[j] - if j < n - 1 { cp[j] * step[j + 1] } else { 0.0 };
        }
        let largest = step.iter().fold(0.0_f64, |m, d| m.max(d.abs()));
        let damp = if largest > 0.3 { 0.3 / largest } else { 1.0 };
        for (p, d) in phi.iter_mut().zip(&step) {
            *p += damp * d;
        }
        if largest < 1e-7 {
            break;
        }
    }
    let mut points = vec![(0.0, 0.0)];
    let (mut x, mut y) = (0.0_f64, 0.0_f64);
    for p in &phi {
        x += p.sin() * ds;
        y += p.cos() * ds;
        points.push((x as f32, y as f32));
    }
    points
}

/// Les formes d'une mèche qui pend, pour tous les départs de la table.
struct Hang {
    shapes: Vec<Vec<(f32, f32)>>,
}

impl Hang {
    fn new(ra: f32) -> Self {
        Self {
            shapes: (0..=HANG_STEPS)
                .map(|k| elastica(PI * k as f32 / HANG_STEPS as f32, ra))
                .collect(),
        }
    }

    /// La forme d'un départ quelconque, entre deux de la table.
    fn at(&self, start: f32) -> Vec<(f32, f32)> {
        let place = (start.clamp(0.0, PI) / PI) * HANG_STEPS as f32;
        let low = (place.floor() as usize).min(HANG_STEPS - 1);
        let k = place - low as f32;
        self.shapes[low]
            .iter()
            .zip(&self.shapes[low + 1])
            .map(|(&(u0, v0), &(u1, v1))| (u0 + (u1 - u0) * k, v0 + (v1 - v0) * k))
            .collect()
    }
}

/// Les racines des mèches d'un morceau de laine : partout où il y a de la
/// peau sous son matelas (la laine pousse sur tout le corps, et le matelas
/// d'un morceau couvre aussi le raccord des morceaux voisins), serrées au pas
/// de leur largeur, comme des follicules au hasard. Vues de côté, elles se
/// serrent en travers du bord, où la peau fuit : la part vue de face d'un
/// cylindre, √(1 − c²), où c est la part de la normale dans le plan du
/// dessin. Près du bord de la peau, elle tourne sur un cylindre du rayon de
/// la demi-largeur du corps (ou de sa demi-épaisseur dans le plan, si elle
/// est moindre) : c vaut 1 au bord et tombe à 0 à ce rayon plus en dedans ;
/// la normale va vers le dehors du matelas le plus proche (le matelas comble
/// les creux étroits de la peau, voir `template::mat`).
fn roots(
    wool: &[Vec2],
    mat: &Field,
    (height, width): (&dyn Fn(Vec2) -> f32, f32),
    ground: &Ground,
    rng: &mut Rng,
) -> Vec<Root> {
    let (mut low, mut high) = (wool[0], wool[0]);
    for point in wool {
        low = Vec2::new(low.x.min(point.x), low.y.min(point.y));
        high = Vec2::new(high.x.max(point.x), high.y.max(point.y));
    }
    // Des candidates sur une grille fine dérangée, tirées dans un ordre au
    // hasard, gardées si aucune racine gardée n'est trop près.
    let grid = GRID * width;
    let mut candidates = Vec::new();
    let mut y = low.y + 0.5 * grid;
    while y < high.y {
        let mut x = low.x + 0.5 * grid;
        while x < high.x {
            let at = Vec2::new(
                x + rng.range(-0.4, 0.4) * grid,
                y + rng.range(-0.4, 0.4) * grid,
            );
            if inside(wool, at) && ground.skin.covers(at) && (ground.keep)(at) {
                candidates.push(at);
            }
            x += grid;
        }
        y += grid;
    }
    for index in (1..candidates.len()).rev() {
        let other = (rng.next_u32() as usize) % (index + 1);
        candidates.swap(index, other);
    }
    let cell = SPACING * width;
    let columns = ((high.x - low.x) / cell).ceil() as usize + 1;
    let rows = ((high.y - low.y) / cell).ceil() as usize + 1;
    let mut buckets: Vec<Vec<usize>> = vec![Vec::new(); columns * rows];
    let mut kept: Vec<Root> = Vec::new();
    for at in candidates {
        // Le sens du dehors du matelas, et la distance au bord de la peau
        // (sous le matelas, haut ici de `base`) dans ce sens.
        let base = height(at);
        let outward = mat.outward(at);
        let distance = (mat.depth(at) - base).max(0.0);
        let half = (0.5 * ground.skin.chord(at, outward)).min(ground.across);
        let share = if half > 1e-6 && outward != Vec2::ZERO {
            (1.0 - distance / half).clamp(0.0, 1.0)
        } else {
            0.0
        };
        // Le pas, dans le sens de la normale : la peau fuit.
        let facing = (1.0 - share * share).sqrt().max(EDGE_SQUEEZE);
        let tangent = Vec2::new(-outward.y, outward.x);
        let column = ((at.x - low.x) / cell) as usize;
        let row = ((at.y - low.y) / cell) as usize;
        let mut free = true;
        'near: for r in row.saturating_sub(1)..(row + 2).min(rows) {
            for c in column.saturating_sub(1)..(column + 2).min(columns) {
                for &index in &buckets[r * columns + c] {
                    let delta = kept[index].at - at;
                    let along = delta.dot(outward) / facing;
                    let across = delta.dot(tangent);
                    if along * along + across * across < cell * cell {
                        free = false;
                        break 'near;
                    }
                }
            }
        }
        if free {
            let depth = mat.depth(at + outward * (base * share));
            buckets[row * columns + column].push(kept.len());
            kept.push(Root {
                at,
                normal: outward * share,
                depth,
            });
        }
    }
    kept
}

/// Les mèches d'un morceau de laine (`wool`, le contour lisse de son
/// matelas : les mèches qui retombent dans le plan du dessin s'y couchent) :
/// leurs racines partout où il y a de la peau dessous et que l'appelant garde
/// (`ground`), rangées par la hauteur de leur haut visible, celles du bas
/// d'abord (celles d'en haut pendent par-dessus).
pub(super) fn strands(wool: &[Vec2], lock: Lock, ground: &Ground, seed: u64) -> Vec<Vec<Strand>> {
    if wool.len() < 3 || lock.length <= 0.0 || lock.width <= 0.0 {
        return Vec::new();
    }
    // Chaque mèche a la longueur de la toison là où est sa racine (au
    // deux-centième près) : ses fibres longues comme sa sous-laine, et donc
    // le matelas qu'elle fait, plus ou moins haut. La longueur de pliage,
    // elle, est celle de la fibre : une mèche plus longue pend davantage.
    let relative = |point: Vec2| ((ground.length)(point) * 200.0).round() / 200.0;
    let height = |point: Vec2| lock.base * relative(point);
    let mat = ground
        .skin
        .mat_varying(&height, lock.base * ground.longest.max(1.0));
    let mut rng = Rng::new(seed);
    let roots = roots(wool, &mat, (&height, lock.width), ground, &mut rng);
    let left = wool.iter().fold(f32::MAX, |low, point| low.min(point.x));
    let mut hangs: Vec<(f32, Hang)> = Vec::new();
    let mut all: Vec<Strand> = Vec::with_capacity(roots.len());
    for root in &roots {
        let here = relative(root.at);
        let lock = Lock {
            length: lock.length * here,
            base: lock.base * here,
            ..lock
        };
        let index = match hangs.iter().position(|(key, _)| *key == here) {
            Some(index) => index,
            None => {
                let hanging = (lock.length - lock.base).max(0.1 * lock.length);
                hangs.push((here, Hang::new(hanging / lock.bend.max(1e-3))));
                hangs.len() - 1
            }
        };
        let column = ((root.at.x - left) / (CLUMP * lock.width)).floor() as i64;
        let mut strand = strand(root, lock, &hangs[index].1, &mat, &mut rng);
        strand.clump = clump_of(column, seed);
        all.push(strand);
    }
    // Les rangées, par le haut visible de chaque mèche : les plus basses
    // d'abord.
    all.sort_by(|a, b| b.crest[0].y.total_cmp(&a.crest[0].y));
    let band = 0.6 * lock.width;
    let mut rows: Vec<Vec<Strand>> = Vec::new();
    let mut level = f32::MAX;
    for strand in all {
        if rows.is_empty() || level - strand.crest[0].y > band {
            level = strand.crest[0].y;
            rows.push(Vec::new());
        }
        if let Some(row) = rows.last_mut() {
            row.push(strand);
        }
    }
    rows
}

/// La clarté d'une colonne, de -1 à 1, tirée de son numéro.
fn clump_of(column: i64, seed: u64) -> f32 {
    let mut rng = Rng::new(seed ^ (column as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15));
    rng.range(-1.0, 1.0)
}

/// La mèche d'une racine : son matelas de sous-laine debout le long de la
/// normale de la peau, puis ses fibres longues, une tige pesante qui part de
/// là dans le même sens, plie sous son poids et pend.
fn strand(root: &Root, lock: Lock, hang: &Hang, mat: &Field, rng: &mut Rng) -> Strand {
    let length = rng.range(0.85, 1.15);
    let width = lock.width * rng.range(0.9, 1.1);
    let lean = rng.range(-LEAN, LEAN);
    let phase = rng.range(0.0, std::f32::consts::TAU);
    let turn = if rng.range(0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
    let curl = lock.curl * rng.range(0.8, 1.25);
    let curly = rng.range(0.0, 1.0) < 0.55;
    let share = root.normal.length();
    let start = root.at + root.normal * lock.base;
    // Le départ des fibres longues : le sens de la normale de la peau (son
    // angle à la verticale descendante), et la part de son plan de chute qui
    // est celle du dessin.
    let rise = (root.normal.y).clamp(-1.0, 1.0).acos() + lean;
    let facing = (1.0 - share * share).max(0.0).sqrt();
    let across = (root.normal.x * root.normal.x + facing * facing).sqrt();
    let flat = if across > 1e-4 {
        root.normal.x / across
    } else {
        0.0
    };
    let scale = lock.bend * length;
    let mut path: Vec<Vec2> = hang
        .at(rise)
        .iter()
        .map(|&(u, v)| start + Vec2::new(flat * u, v) * scale)
        .collect();
    // Couchée sur la toison d'en dessous quand elle retombe dans le plan du
    // dessin : elle ne la traverse pas, elle glisse le long jusqu'où celle-ci
    // devient verticale. Dans le plan où elle tombe, cette toison passe, vue
    // de côté, à la profondeur du haut de sa base sous le dehors du matelas.
    let in_plane = flat.abs() >= IN_PLANE;
    if in_plane {
        for index in 1..path.len() {
            let deep = mat.depth(path[index]);
            if deep > root.depth {
                let push = mat.outward(path[index]) * (deep - root.depth);
                for point in &mut path[index..] {
                    *point += push;
                }
            }
        }
    }
    // Retombée vers nous ou loin de nous, sa montée se cache sous sa descente :
    // on la voit à partir de son point le plus haut, arrondie par son pli.
    let mut capped = false;
    if !in_plane {
        let top = path
            .iter()
            .enumerate()
            .fold((0, f32::MAX), |best, (index, point)| {
                if point.y < best.1 {
                    (index, point.y)
                } else {
                    best
                }
            })
            .0;
        if top > 0 {
            path.drain(..top);
            capped = true;
        }
    }
    let visible = path
        .windows(2)
        .map(|pair| (pair[1] - pair[0]).length())
        .sum::<f32>()
        .max(1e-3);
    // Le long de la mèche à pas réguliers, puis la boucle du bout.
    let step = STEP * lock.width;
    let count = ((visible / step).ceil() as usize).max(2);
    let mut middle = Vec::with_capacity(count + CURL_STEPS + 1);
    let mut walked = 0.0;
    let mut next = 0;
    for k in 0..=count {
        let s = visible * k as f32 / count as f32;
        while next + 1 < path.len() && walked + (path[next + 1] - path[next]).length() < s {
            walked += (path[next + 1] - path[next]).length();
            next += 1;
        }
        let point = if next + 1 < path.len() {
            let span = (path[next + 1] - path[next]).length().max(1e-6);
            path[next] + (path[next + 1] - path[next]) * ((s - walked) / span)
        } else {
            path[path.len() - 1]
        };
        middle.push((point, s));
    }
    if curly {
        let last = middle[middle.len() - 1].0;
        let before = middle[middle.len() - 2].0;
        let mut heading = (last - before).normalize_or_zero();
        let mut at = last;
        let coil = curl * PI * rng.range(0.5, 0.9);
        for k in 1..=CURL_STEPS {
            let angle = turn * coil / curl / CURL_STEPS as f32;
            heading = Vec2::new(
                heading.x * angle.cos() - heading.y * angle.sin(),
                heading.x * angle.sin() + heading.y * angle.cos(),
            );
            at += heading * (coil / CURL_STEPS as f32);
            middle.push((at, visible + coil * k as f32 / CURL_STEPS as f32));
        }
    }
    let total = middle[middle.len() - 1].1.max(1e-3);
    // La vague, en travers : elle naît sous le matelas et s'éteint dans la
    // boucle.
    let waved: Vec<(Vec2, f32)> = middle
        .iter()
        .enumerate()
        .map(|(index, &(point, s))| {
            let (before, after) = (
                middle[index.saturating_sub(1)].0,
                middle[(index + 1).min(middle.len() - 1)].0,
            );
            let along = (after - before).normalize_or_zero();
            let side = Vec2::new(-along.y, along.x);
            let calm =
                ((visible - s) / lock.wave).clamp(0.0, 1.0) * (s / (0.5 * lock.wave)).min(1.0);
            let wave = lock.sway * calm * (std::f32::consts::TAU * s / lock.wave + phase).sin();
            (point + side * wave, s / total)
        })
        .collect();
    // Les fibres longues seules, plus fines que la base ; les plus courtes
    // s'arrêtent avant le bout : la mèche s'effile sur son dernier
    // cinquième.
    let half = |part: f32| {
        let tip = ((part - 0.8) / 0.2).clamp(0.0, 1.0);
        0.5 * width * outer_share() * (1.0 - 0.7 * tip * tip)
    };
    let mut left = Vec::with_capacity(waved.len());
    let mut right = Vec::with_capacity(waved.len());
    for index in 0..waved.len() {
        let (point, part) = waved[index];
        let (before, after) = (
            waved[index.saturating_sub(1)].0,
            waved[(index + 1).min(waved.len() - 1)].0,
        );
        let along = (after - before).normalize_or_zero();
        let side = Vec2::new(-along.y, along.x);
        left.push(point + side * half(part));
        right.push(point - side * half(part));
    }
    let tip = waved[waved.len() - 1].0;
    let mut outline = left.clone();
    outline.push(tip);
    outline.extend(right.iter().rev());
    if capped {
        // Le pli, vu de côté : un demi-disque au-dessus du haut visible.
        let (top, below) = (waved[0].0, waved[1].0);
        let up = (top - below).normalize_or_zero();
        let side = (right[0] - top).normalize_or_zero();
        let radius = (right[0] - top).length();
        for k in 1..4 {
            let angle = k as f32 * std::f32::consts::FRAC_PI_4;
            outline.push(top + side * (radius * angle.cos()) + up * (radius * angle.sin()));
        }
    }
    // Les tours du ressort, à pas réguliers, de là où la mèche sort de dessous
    // les autres (de tout en haut pour une mèche dont on voit le pli) jusqu'à
    // sa boucle.
    let pitch = PITCH * width * outer_share() * rng.range(0.85, 1.15);
    let mut turns = Vec::new();
    let from = if capped { 0.0 } else { TURNS_FROM * visible };
    let mut s = from + rng.range(0.0, pitch);
    while s < visible {
        let index = waved
            .partition_point(|&(_, part)| part * total <= s)
            .clamp(1, waved.len() - 1);
        let (a, b) = (waved[index - 1].0, waved[index].0);
        let (sa, sb) = (waved[index - 1].1 * total, waved[index].1 * total);
        let k = if sb > sa { (s - sa) / (sb - sa) } else { 0.0 };
        let point = a + (b - a) * k;
        let along = (b - a).normalize_or_zero();
        let side = Vec2::new(-along.y, along.x) * half(s / total);
        // Des boucles inégales : plus ou moins creuses, un peu penchées, et
        // de loin en loin une qui manque.
        let deep = LOOP * pitch * rng.range(0.7, 1.3);
        let tilt = side * rng.range(-0.3, 0.3);
        if rng.range(0.0, 1.0) > SKIPPED {
            turns.push([point + side, point + along * deep + tilt, point - side]);
        }
        s += pitch * rng.range(0.8, 1.2);
    }
    let crest = waved.iter().map(|&(point, _)| point).collect();
    let (base, base_edges, base_turns) = side_of_base(root.at, start, width, pitch, rng);
    Strand {
        outline,
        edges: [left, right],
        crest,
        turns,
        clump: 0.0,
        base,
        base_edges,
        base_turns,
    }
}

/// La base d'une mèche vue de côté, de sa racine au haut du matelas : son
/// contour, ses deux bords et ses frisures en travers, au pas des tours de
/// sa mèche. Rien si elle est plus courte que
/// sa demi-largeur : on la voit alors par son bout, sous sa mèche.
type Base = (Vec<Vec2>, [Vec<Vec2>; 2], Vec<[Vec2; 3]>);

fn side_of_base(root: Vec2, top: Vec2, width: f32, pitch: f32, rng: &mut Rng) -> Base {
    let column = top - root;
    let seen = column.length();
    if seen < 0.5 * width {
        return (Vec::new(), [Vec::new(), Vec::new()], Vec::new());
    }
    let along = column / seen;
    let side = Vec2::new(-along.y, along.x);
    // La sous-laine monte jusqu'au haut du matelas : la colonne garde la
    // largeur de la mèche jusque-là, arrondie aux deux bouts.
    let half = 0.5 * width;
    let mut outline = Vec::new();
    for k in 0..=6 {
        let angle = PI * k as f32 / 6.0;
        outline.push(root + side * (half * angle.cos()) - along * (half * angle.sin()));
    }
    for k in 0..=6 {
        let angle = PI * k as f32 / 6.0;
        outline.push(top - side * (half * angle.cos()) + along * (half * angle.sin()));
    }
    let edges = [
        vec![root + side * half, top + side * half],
        vec![root - side * half, top - side * half],
    ];
    let mut turns = Vec::new();
    let mut s = rng.range(0.3, 0.8) * pitch;
    while s < seen {
        let point = root + along * s;
        let across = side * half;
        let deep = LOOP * pitch * rng.range(0.7, 1.3);
        turns.push([point + across, point + along * deep, point - across]);
        s += pitch * rng.range(0.8, 1.2);
    }
    (outline, edges, turns)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une peau en ellipse couchée (un tronc de 60 sur 30, son centre à
    /// (30, 15)).
    fn barrel() -> Vec<Vec2> {
        (0..96)
            .map(|k| {
                let a = std::f32::consts::TAU * k as f32 / 96.0;
                Vec2::new(30.0 + 30.0 * a.cos(), 15.0 + 15.0 * a.sin())
            })
            .collect()
    }

    /// La peau du tronc d'essai.
    fn barrel_skin() -> Skin {
        Skin::new(vec![barrel()])
    }

    /// Le point du contour le plus proche, et la normale du contour vers le
    /// dehors.
    fn nearest_edge(outline: &[Vec2], point: Vec2) -> (Vec2, Vec2) {
        let mut best = (point, f32::MAX, Vec2::ZERO);
        for index in 0..outline.len() {
            let (a, b) = (outline[index], outline[(index + 1) % outline.len()]);
            let along = b - a;
            let k = ((point - a).dot(along) / along.dot(along)).clamp(0.0, 1.0);
            let foot = a + along * k;
            let distance = (foot - point).length();
            if distance < best.1 {
                best = (
                    foot,
                    distance,
                    Vec2::new(along.y, -along.x).normalize_or_zero(),
                );
            }
        }
        let (foot, _, mut normal) = best;
        if inside(outline, foot + normal * 1e-3) {
            normal = -normal;
        }
        (foot, normal)
    }

    /// La même, grossie (le matelas).
    fn mat(grow: f32) -> Vec<Vec2> {
        (0..96)
            .map(|k| {
                let a = std::f32::consts::TAU * k as f32 / 96.0;
                Vec2::new(
                    30.0 + (30.0 + grow) * a.cos(),
                    15.0 + (15.0 + grow) * a.sin(),
                )
            })
            .collect()
    }

    #[test]
    fn gravity_bends_a_wool_fibre_within_two_centimetres_whatever_the_number_of_fibres() {
        // Une laine de 36 µm : moins de deux centimètres ; la longueur va
        // comme le diamètre à la puissance deux tiers.
        let adult = bending_length(36.0);
        assert!((1.6..2.1).contains(&adult), "{adult}");
        let lamb = bending_length(28.0);
        assert!((lamb / adult - (28.0_f32 / 36.0).powf(2.0 / 3.0)).abs() < 1e-3);
        // Les deux couches mesurées : une sous-laine à un peu plus de la moitié
        // de la longueur ; au-delà, les fibres longues font les six dixièmes de
        // la largeur.
        assert!((undercoat() - 0.54).abs() < 0.01);
        assert!((outer_share() - 0.614).abs() < 0.01, "{}", outer_share());
    }

    #[test]
    fn a_heavy_rod_longer_than_twice_its_bending_length_cannot_stand_up() {
        // Dressée, une tige de 1,9 longueur de pliage tient debout ; de 2,1,
        // elle penche ; de 6, elle retombe tout de suite (Greenhill).
        let up = PI - 0.001;
        let short = elastica(up, 1.9);
        assert!(short.last().unwrap().1 < -1.8, "{:?}", short.last());
        let past = elastica(up, 2.1);
        assert!(past.last().unwrap().0.abs() > 0.5, "{:?}", past.last());
        let long = elastica(up, 6.0);
        let highest = long.iter().fold(0.0_f32, |m, p| m.min(p.1));
        assert!(highest > -0.4, "{highest}");
        assert!(long.last().unwrap().1 > 4.0, "{:?}", long.last());
        // Partie à l'horizontale, une longue tige pend à la verticale après
        // quelques longueurs de pliage.
        let level = elastica(PI / 2.0, 6.5);
        let n = level.len();
        let tail = (level[n - 1].0 - level[n - 4].0).abs();
        assert!(tail < 0.02, "{tail}");
        assert!(level[n - 1].0 < 1.0, "{:?}", level[n - 1]);
    }

    #[test]
    fn the_roots_tile_the_skin_at_the_width_of_a_lock() {
        let lock = Lock::of(12.0, 36.0, 1.0);
        let mut rng = Rng::new(3);
        let skin = barrel_skin();
        let ground = Ground::round(&skin, &|_| true);
        let roots = roots(
            &mat(lock.base),
            &skin.mat(lock.base),
            (&|_| lock.base, lock.width),
            &ground,
            &mut rng,
        );
        // Au milieu de la vue (là où la peau nous fait face), autant de
        // racines que la peau tient de bases larges d'une mèche qui se
        // touchent ; aucune plus près que les sept dixièmes d'une largeur.
        let middle: Vec<Vec2> = roots
            .iter()
            .map(|root| root.at)
            .filter(|at| (*at - Vec2::new(30.0, 15.0)).length() < 5.0)
            .collect();
        let cell = 0.866 * lock.width * lock.width;
        let expected = PI * 25.0 / cell;
        let count = middle.len() as f32;
        assert!(
            count > 0.8 * expected && count < 1.25 * expected,
            "{count} pour {expected}"
        );
        for (i, a) in middle.iter().enumerate() {
            for b in &middle[i + 1..] {
                assert!((*a - *b).length() > 0.69 * lock.width);
            }
        }
        // Près du bord, la peau fuit : les racines s'y serrent.
        let tightest = roots
            .iter()
            .filter(|root| root.normal.length() > 0.8)
            .map(|root| {
                roots
                    .iter()
                    .filter(|other| other.at != root.at)
                    .map(|other| (other.at - root.at).length())
                    .fold(f32::MAX, f32::min)
            })
            .fold(f32::MAX, f32::min);
        assert!(tightest < 0.6 * lock.width, "{tightest}");
    }

    #[test]
    fn the_skin_turns_towards_us_only_within_the_half_width_of_the_body() {
        // Un tronc long de 100, profond de 37, large de 22 (de face) : au
        // milieu du flanc, la peau nous fait face ; elle se tourne vers le
        // bord de la vue sur sa demi-largeur, 11, au poitrail comme au dos.
        let trunk = vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(100.0, 0.0),
            Vec2::new(100.0, 37.0),
            Vec2::new(0.0, 37.0),
        ];
        let skin = Skin::new(vec![trunk.clone()]);
        let lock = Lock::of(12.0, 36.0, 1.0);
        let wool: Vec<Vec2> = (0..64)
            .map(|k| {
                let a = std::f32::consts::TAU * k as f32 / 64.0;
                Vec2::new(50.0 + 58.0 * a.cos(), 18.5 + 27.0 * a.sin())
            })
            .collect();
        let ground = Ground {
            across: 11.0,
            ..Ground::round(&skin, &|_| true)
        };
        let mut rng = Rng::new(9);
        let roots = roots(
            &wool,
            &skin.mat(lock.base),
            (&|_| lock.base, lock.width),
            &ground,
            &mut rng,
        );
        let share = |root: &Root| root.normal.length();
        for root in &roots {
            let inward = root
                .at
                .x
                .min(100.0 - root.at.x)
                .min(root.at.y)
                .min(37.0 - root.at.y);
            if inward > 11.5 {
                assert!(share(root) < 0.05, "{:?} {}", root.at, share(root));
            }
            if inward < 1.0 && root.at.x > 15.0 && root.at.x < 85.0 {
                assert!(share(root) > 0.85, "{:?} {}", root.at, share(root));
            }
        }
        // Au poitrail, à mi-hauteur, la normale va vers l'avant, et la base
        // part vers lui.
        let front = roots
            .iter()
            .filter(|root| root.at.x > 99.0 && (root.at.y - 18.5).abs() < 5.0)
            .collect::<Vec<_>>();
        assert!(!front.is_empty());
        for root in front {
            assert!(root.normal.x > 0.9, "{:?}", root.normal);
        }
    }

    #[test]
    fn a_lock_seen_from_the_side_shows_its_base_and_one_seen_from_the_front_does_not() {
        let lock = Lock::of(12.0, 36.0, 1.0);
        let skin = barrel_skin();
        let rows = strands(&mat(lock.base), lock, &Ground::round(&skin, &|_| true), 7);
        let all: Vec<&Strand> = rows.iter().flatten().collect();
        // Au bord de la vue, une colonne de sous-laine de la largeur de la
        // mèche, de la peau au haut du matelas ; au milieu du flanc, rien.
        let sides: Vec<&&Strand> = all
            .iter()
            .filter(|strand| !strand.base.is_empty())
            .collect();
        assert!(!sides.is_empty());
        for strand in &sides {
            let [one, two] = &strand.base_edges;
            let width = (one[0] - two[0]).length();
            assert!((width - lock.width).abs() < 0.2 * lock.width, "{width}");
            let long = (one[1] - one[0]).length();
            // (Chaque mèche a sa largeur, à un dixième près de celle de la
            // laine ; plus courte que sa demi-largeur, sa base ne se voit
            // pas de côté.)
            assert!(
                long > 0.45 * lock.width && long < lock.base + 1e-3,
                "{long}"
            );
        }
        let middle = all
            .iter()
            .filter(|strand| (strand.crest[0] - Vec2::new(30.0, 15.0)).length() < 1.0)
            .collect::<Vec<_>>();
        assert!(!middle.is_empty());
        assert!(middle.iter().all(|strand| strand.base.is_empty()));
    }

    #[test]
    fn a_lock_grows_as_long_as_the_fleece_where_its_root_is_and_its_undercoat_with_it() {
        let lock = Lock::of(12.0, 36.0, 1.0);
        let skin = barrel_skin();
        // Une toison plus courte à gauche du milieu (30), plus longue à droite.
        let length = |point: Vec2| if point.x < 30.0 { 0.75 } else { 1.25 };
        let ground = Ground::round(&skin, &|_| true).growing(&length, 1.25);
        let rows = strands(&mat(1.25 * lock.base), lock, &ground, 7);
        let all: Vec<&Strand> = rows.iter().flatten().collect();
        // Sur le flanc, à mi-hauteur : ce qui pend de chaque mèche est aussi
        // long que ses fibres longues moins son matelas (0,75 et 1,25 fois
        // celui de la mèche : 1,67 fois plus d'un côté que de l'autre). Plus
        // courte, elle se tient plus loin de la verticale : elle descend
        // moins encore.
        let hanging = |from: f32, to: f32| {
            let kept: Vec<(f32, f32)> = all
                .iter()
                .filter(|strand| {
                    let top = strand.crest[0];
                    top.x > from && top.x < to && (top.y - 15.0).abs() < 4.0
                })
                .map(|strand| {
                    let arc = strand
                        .crest
                        .windows(2)
                        .map(|pair| (pair[1] - pair[0]).length())
                        .sum::<f32>();
                    (
                        arc,
                        strand.crest[strand.crest.len() - 1].y - strand.crest[0].y,
                    )
                })
                .collect();
            assert!(kept.len() > 3, "{from} {to} {}", kept.len());
            let count = kept.len() as f32;
            (
                kept.iter().map(|k| k.0).sum::<f32>() / count,
                kept.iter().map(|k| k.1).sum::<f32>() / count,
            )
        };
        let ((short, short_drop), (long, long_drop)) = (hanging(8.0, 24.0), hanging(36.0, 52.0));
        assert!(long > 1.45 * short && long < 1.9 * short, "{short} {long}");
        assert!(
            long_drop / short_drop > long / short,
            "{short_drop} {long_drop}"
        );
        // Sur le dos, la sous-laine monte moins haut là où la toison est
        // plus courte.
        let highest = |from: f32, to: f32| {
            all.iter()
                .filter(|strand| strand.crest[0].x > from && strand.crest[0].x < to)
                .flat_map(|strand| strand.outline.iter())
                .fold(f32::MAX, |top, point| top.min(point.y))
        };
        assert!(highest(36.0, 52.0) < highest(8.0, 24.0) - 0.2 * lock.base);
    }

    #[test]
    fn a_lock_hangs_from_the_flank_stands_its_undercoat_on_the_back_and_hangs_below_the_belly() {
        let lock = Lock::of(12.0, 36.0, 1.0);
        let skin = barrel_skin();
        let rows = strands(&mat(lock.base), lock, &Ground::round(&skin, &|_| true), 7);
        let all: Vec<&Strand> = rows.iter().flatten().collect();
        assert!(all.len() > 300, "{}", all.len());
        // Le flanc : un haut visible au milieu de la vue, une mèche qui pend
        // droit, de la longueur de ses fibres longues moins le matelas.
        let flank = all
            .iter()
            .filter(|strand| (strand.crest[0] - Vec2::new(30.0, 15.0)).length() < 3.0)
            .collect::<Vec<_>>();
        assert!(!flank.is_empty());
        for strand in &flank {
            let (top, bottom) = (strand.crest[0], strand.crest[strand.crest.len() - 1]);
            assert!(
                (bottom.x - top.x).abs() < 0.5 * lock.length,
                "{top:?} {bottom:?}"
            );
            let drop = bottom.y - top.y;
            assert!(drop > 0.3 * lock.length && drop < lock.length, "{drop}");
        }
        // Le dos : le haut des mèches monte au-dessus de la peau (0) de la
        // hauteur du matelas ; au-delà, elles retombent : jamais plus haut que
        // ce qu'une tige pesante tient dressé (Greenhill) et leur largeur.
        let highest = all
            .iter()
            .flat_map(|strand| strand.outline.iter())
            .fold(f32::MAX, |top, point| top.min(point.y));
        assert!(highest < -0.8 * lock.base, "{highest}");
        assert!(
            highest > -(lock.base + GREENHILL * lock.bend + lock.width),
            "{highest}"
        );
        // Le ventre (30) : les mèches pendent dessous de presque toute leur
        // longueur.
        let lowest = all
            .iter()
            .flat_map(|strand| strand.crest.iter())
            .fold(f32::MIN, |bottom, point| bottom.max(point.y));
        assert!(lowest > 30.0 + 0.8 * lock.length, "{lowest}");
        assert!(lowest < 30.0 + 1.3 * lock.length, "{lowest}");
    }

    #[test]
    fn a_lock_from_the_rump_lies_on_the_wool_below_it_then_hangs_where_it_turns_vertical() {
        let lock = Lock::of(12.0, 36.0, 1.0);
        let skin = barrel_skin();
        let hang = Hang::new((lock.length - lock.base) / lock.bend);
        let mut rng = Rng::new(5);
        // Une racine au haut de la croupe, au bord même de la vue : la peau y
        // regarde vers l'arrière et vers le haut.
        let angle = 1.12 * PI;
        let edge = Vec2::new(30.0 + 30.0 * angle.cos(), 15.0 + 15.0 * angle.sin());
        let (_, outward) = nearest_edge(&barrel(), edge);
        let root = Root {
            at: edge - outward * 0.05,
            normal: outward,
            depth: 0.0,
        };
        let strand = strand(&root, lock, &hang, &skin.mat(lock.base), &mut rng);
        // Elle ne traverse pas la toison d'en dessous (à l'ampleur de ses
        // vagues près), elle s'y couche vers l'arrière, et son bout pend.
        let inner = mat(lock.base - lock.sway - 0.1);
        for point in &strand.crest {
            assert!(!inside(&inner, *point), "{point:?}");
        }
        let (first, last) = (strand.crest[0], strand.crest[strand.crest.len() - 1]);
        assert!(last.x < first.x, "{first:?} {last:?}");
        assert!(last.y > first.y + 0.2 * lock.length, "{first:?} {last:?}");
    }

    #[test]
    fn locks_come_in_rows_drawn_from_the_bottom_up_the_same_every_time() {
        let lock = Lock::of(12.0, 36.0, 1.0);
        let skin = barrel_skin();
        let rows = strands(&mat(lock.base), lock, &Ground::round(&skin, &|_| true), 7);
        let height = |row: &Vec<Strand>| {
            row.iter().map(|strand| strand.crest[0].y).sum::<f32>() / row.len() as f32
        };
        for pair in rows.windows(2) {
            assert!(height(&pair[0]) > height(&pair[1]));
        }
        let again = strands(&mat(lock.base), lock, &Ground::round(&skin, &|_| true), 7);
        assert_eq!(again[2][0].outline, rows[2][0].outline);
        let left_half = strands(
            &mat(lock.base),
            lock,
            &Ground::round(&skin, &|at| at.x < 30.0),
            7,
        );
        assert!(left_half.iter().flatten().count() < rows.iter().flatten().count());
    }

    #[test]
    fn a_long_lock_shows_the_turns_of_its_corkscrew() {
        let lock = Lock::of(12.0, 36.0, 1.0);
        let skin = barrel_skin();
        let rows = strands(&mat(lock.base), lock, &Ground::round(&skin, &|_| true), 7);
        let all: Vec<&Strand> = rows.iter().flatten().collect();
        let turns: usize = all.iter().map(|strand| strand.turns.len()).sum();
        assert!(
            turns > 5 * all.len(),
            "{turns} tours pour {} mèches",
            all.len()
        );
        for strand in &all {
            let along = strand.crest[strand.crest.len() - 1] - strand.crest[0];
            let hangs = along.y > 0.9 * along.length();
            for [from, control, to] in &strand.turns {
                // D'un bord à l'autre ; sur une mèche qui pend, la boucle tirée
                // vers le bas.
                let middle = (*from + *to) * 0.5;
                if hangs {
                    assert!(control.y > middle.y - 0.05, "{from:?} {control:?} {to:?}");
                }
                assert!((*to - *from).length() < 1.3 * lock.width);
            }
        }
        // Des colonnes claires et des sombres.
        assert!(all.iter().any(|strand| strand.clump > 0.4));
        assert!(all.iter().any(|strand| strand.clump < -0.4));
    }
}
