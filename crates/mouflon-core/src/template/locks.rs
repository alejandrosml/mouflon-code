//! Le relief fin d'une toison : ses mèches.
//!
//! Vue de côté, une toison n'est pas lisse. Ses mèches se touchent par
//! leurs pointes et laissent entre elles des fentes, qui courent en travers
//! du corps : du dos vers le ventre sur le tronc, en travers de l'encolure
//! sur le cou, en éventail autour de l'épaule entre les deux. Sur le dos, on
//! ne voit presque rien : de petites fentes courtes, à peine marquées. Plus
//! bas sur le flanc, où la laine pend et s'ouvre, elles s'allongent et se
//! creusent. Elles ondulent comme la mèche frise. Entre des colonnes de
//! mèches, un creux large et doux. Au bord de la silhouette, les pointes des
//! mèches dépassent un peu : le contour est légèrement bosselé.
//!
//! Tout est posé une fois, sur l'animal debout au repos, dans un repère qui
//! suit le corps de la queue à la nuque ; chaque morceau de la toison en
//! garde ce qui tombe sur lui, et l'emporte quand il bouge.

use super::Body;
use super::body::inside;
use crate::Vec2;
use crate::math::Rng;

/// L'écart entre deux fentes voisines, en centimètres d'un animal de
/// taille de référence (à l'œil, sur des moutons filmés et photographiés de
/// près : deux centimètres environ).
const SPACING: f32 = 2.0;
/// La hauteur des bosses du contour, même unité.
const TUFT: f32 = 0.45;
/// Le pas des lignes, même unité.
const STEP: f32 = 0.8;

/// Une ligne du relief, et ce qu'on en voit (de 0 à 1).
pub(super) type Line = (Vec<Vec2>, f32);

/// Les mèches d'une toison, au repos.
pub(super) struct Locks {
    /// Les fentes entre les mèches.
    pub partings: Vec<Line>,
    /// Les creux entre les colonnes de mèches.
    pub valleys: Vec<Line>,
}

/// Le repère de la toison : sa ligne du dessus et sa ligne du dessous, de la
/// queue à la nuque, par des points qui se répondent (la croupe et le
/// flanc, le garrot et le dessous de la poitrine, la nuque et la gorge…).
struct Frame {
    top: Vec<Vec2>,
    bottom: Vec<Vec2>,
}

/// Une courbe lisse par ces points, prolongée tout droit à ses deux bouts.
fn along(points: &[Vec2], s: f32) -> Vec2 {
    let last = points.len() - 1;
    if s <= 0.0 {
        return points[0] + (points[0] - points[1]) * -s;
    }
    if s >= last as f32 {
        return points[last] + (points[last] - points[last - 1]) * (s - last as f32);
    }
    let index = (s.floor() as usize).min(last - 1);
    let u = s - index as f32;
    let (before, from, to, after) = (
        points[index.saturating_sub(1)],
        points[index],
        points[index + 1],
        points[(index + 2).min(last)],
    );
    (from * 2.0
        + (to - before) * u
        + (before * 2.0 - from * 5.0 + to * 4.0 - after) * (u * u)
        + (from * 3.0 - before - to * 3.0 + after) * (u * u * u))
        * 0.5
}

impl Frame {
    /// Le point à `s` le long du corps (0 : la queue ; un de plus à chaque
    /// repère) et à `t` du dessus (0) au dessous (1).
    fn at(&self, s: f32, t: f32) -> Vec2 {
        along(&self.top, s).lerp(along(&self.bottom, s), t)
    }
}

/// De 0 à 1 quand `x` va de `from` à `to`, en douceur.
fn ease(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Locks {
    /// Les mèches de la toison de ce corps (`None` sans toison). `unit` :
    /// la taille de l'animal, en part de celle de référence.
    pub(super) fn new(body: &Body, unit: f32) -> Option<Self> {
        let (trunk, neck) = (body.wool.get(3)?, body.wool.get(4)?);
        if trunk.len() < 12 || neck.len() < 7 || unit <= 0.0 {
            return None;
        }
        // Le bas de la laine sur les pattes.
        let low = body
            .wool
            .get(1)
            .into_iter()
            .flatten()
            .map(|point| point.y)
            .fold(trunk[8].y, f32::max);
        let frame = Frame {
            top: vec![
                trunk[4],
                trunk[3],
                trunk[2],
                trunk[0],
                neck[0].lerp(neck[1], 0.2),
                neck[1],
                neck[2],
            ],
            bottom: vec![
                Vec2::new(trunk[5].x, low),
                trunk[7],
                trunk[8],
                trunk[10],
                neck[6],
                neck[5],
                neck[4],
            ],
        };
        let (first, last) = (-0.7, frame.top.len() as f32 - 0.75);
        let (above, below) = (-0.08, 1.3);
        let spacing = SPACING * unit;
        // De la laine courte (0) à la longue (1) : de longues mèches pendent,
        // ondulent largement et finissent en boucles.
        let long = longness(body.staple, unit);
        let staple = body.staple.max(unit);

        // Les fentes, à écart égal le long du milieu du corps : chacune à
        // son `s`, et entre deux d'entre elles une de plus, qu'on ne voit
        // que là où elles s'écartent (autour de l'épaule).
        let mut marks = Vec::new();
        let (mut travelled, mut next, mut s) = (0.0, 0.0, first);
        let mut rng = Rng::new(0x6d6f_7574_6f6e);
        while s < last {
            let step = 0.01;
            travelled += (frame.at(s + step, 0.5) - frame.at(s, 0.5)).length();
            s += step;
            if travelled >= next {
                marks.push(s);
                next += 0.5 * spacing * rng.range(0.85, 1.15);
            }
        }

        let mut partings = Vec::new();
        let mut valleys = Vec::new();
        for (index, &s) in marks.iter().enumerate() {
            let Some(&beyond) = marks.get(index + 2) else {
                break;
            };
            let extra = index % 2 == 1;
            // L'écart avec la fente voisine, à cette hauteur.
            let gap = |t: f32| {
                let from = if extra { marks[index - 1] } else { s };
                let to = if extra { marks[index + 1] } else { beyond };
                (frame.at(to, t) - frame.at(from, t)).length()
            };
            let shown = |t: f32| {
                let gap = gap(t);
                if extra {
                    gap > 1.5 * spacing
                } else {
                    let rank = index / 2;
                    gap > 0.55 * spacing || (gap > 0.28 * spacing && rank % 2 == 0) || rank % 4 == 0
                }
            };
            let span = (frame.at(s, 1.0) - frame.at(s, 0.0)).length().max(1.0);
            // Un point de la fente : elle ondule en travers.
            let turn = std::f32::consts::TAU;
            let (wave, drift) = (rng.range(0.0, turn), rng.range(0.0, turn));
            let across = (frame.at(s + 0.02, 0.5) - frame.at(s - 0.02, 0.5)).normalize_or_zero();
            // Une longue mèche ondule en grandes vagues douces (deux à quatre
            // par dix centimètres), sans la frisure serrée d'une laine courte.
            let (tall, slow) = (1.0 + 1.6 * long, 1.0 / (1.0 + 0.6 * long));
            let point = |t: f32| {
                let run = t * span / unit;
                let sway = (1.0 - long) * 0.26 * (5.2 * run + wave).sin()
                    + tall * 0.2 * (2.3 * slow * run + drift).sin();
                frame.at(s, t) + across * (sway * unit)
            };
            let line = |from: f32, to: f32| -> Vec<Vec2> {
                let step = STEP * unit * (1.0 - 0.6 * long);
                let count = (((to - from) * span / step).ceil() as usize).max(1);
                (0..=count)
                    .map(|step| point(from + (to - from) * step as f32 / count as f32))
                    .collect()
            };

            // La fente, par morceaux : courts et à peine marqués sur le dos,
            // longs et creusés sur le flanc.
            let mut t = above + rng.range(0.0, 0.08);
            while t < below {
                let down = ease(0.12, 0.8, t);
                let short = (rng.range(2.0, 4.0) + down * rng.range(4.0, 9.5)) * unit;
                let gap = rng.range(2.5, 5.0) - down * rng.range(1.7, 2.8);
                // (Une laine courte tire les mêmes nombres qu'avant la laine
                // longue : son relief ne change pas.)
                let (length, gap) = if long > 0.0 {
                    let length = rng.range(0.7, 1.1) * staple;
                    (
                        short + long * (length - short),
                        gap + long * (rng.range(0.3, 1.0) - gap),
                    )
                } else {
                    (short, gap)
                };
                let rest = gap * unit;
                let (length, rest) = (length / span, rest / span);
                if shown(t + 0.5 * length) {
                    let depth =
                        (0.3 + 0.2 * long + (0.7 - 0.2 * long) * down) * rng.range(0.75, 1.0);
                    partings.push((line(t, (t + length).min(below)), depth));
                }
                t += length + rest;
            }
            if extra {
                continue;
            }
            // Les petites fentes en travers, d'une fente à sa voisine : le
            // bout des mèches.
            let reach = beyond - s;
            let mut t = above + rng.range(0.0, 0.1);
            while t < below {
                let gap = gap(t);
                if gap > 0.5 * spacing && gap < 2.2 * spacing {
                    let lean = rng.range(-0.6, 0.6) * unit / span;
                    let (from, to) = (rng.range(0.1, 0.3), rng.range(0.7, 0.95));
                    // Une laine longue finit en boucles : le bout de la
                    // mèche descend en crochet.
                    let level = rng.range(-0.25, 0.25);
                    let hook = if long > 0.0 {
                        rng.range(0.5, 1.1)
                    } else {
                        level
                    };
                    let bend = (level + long * (hook - level)) * unit;
                    let ends = [
                        frame.at(s + from * reach, t),
                        frame.at(s + 0.5 * (from + to) * reach, t + 0.5 * lean)
                            + Vec2::new(0.0, bend),
                        frame.at(s + to * reach, t + lean),
                    ];
                    let depth = 0.55 * (0.3 + 0.7 * ease(0.12, 0.8, t)) * rng.range(0.7, 1.0);
                    partings.push((ends.to_vec(), depth));
                }
                let every = rng.range(2.6, 6.0) * unit;
                let later = if long > 0.0 {
                    rng.range(0.6, 1.0) * staple
                } else {
                    every
                };
                t += (every + long * (later - every)) / span;
            }
            // Un creux large entre deux colonnes de mèches, une fente sur
            // trois : plus marqué sur l'encolure et l'épaule.
            if (index / 2) % 3 == 0 {
                let fore = 0.55 + 0.45 * ease(2.6, 3.6, s);
                let (from, to) = (rng.range(0.22, 0.4), rng.range(0.95, 1.15));
                let middle = 0.5 * (from + to);
                valleys.push((line(from, middle), 0.6 * fore));
                valleys.push((line(middle, to), fore));
            }
        }
        Some(Self { partings, valleys })
    }
}

/// Ce qu'une forme garde de ces lignes : leurs morceaux qui tombent dedans,
/// à `margin` au moins de son bord (la demi-largeur du trait, pour qu'il
/// ne dépasse pas), rangés par ce qu'on en voit (peu, moyennement,
/// beaucoup). `weight` dit ce que la forme en laisse voir en chaque point
/// (de 0 à 1).
pub(super) fn within(
    lines: &[Line],
    shape: &[Vec2],
    margin: f32,
    weight: impl Fn(Vec2) -> f32,
) -> [Vec<Vec<Vec2>>; 3] {
    let mut kept: [Vec<Vec<Vec2>>; 3] = Default::default();
    if shape.len() < 3 {
        return kept;
    }
    let (mut low, mut high) = (shape[0], shape[0]);
    for point in shape {
        low = Vec2::new(low.x.min(point.x), low.y.min(point.y));
        high = Vec2::new(high.x.max(point.x), high.y.max(point.y));
    }
    let near = |point: Vec2| {
        point.x >= low.x && point.x <= high.x && point.y >= low.y && point.y <= high.y
    };
    let well_inside = |point: Vec2| {
        inside(shape, point)
            && (margin <= 0.0
                || [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)]
                    .into_iter()
                    .all(|(x, y)| inside(shape, point + Vec2::new(x, y) * margin)))
    };
    for (line, depth) in lines {
        if !line.iter().any(|&point| near(point)) {
            continue;
        }
        let mut run: Vec<Vec2> = Vec::new();
        let mut rank = None;
        for &point in line {
            let here = (near(point) && well_inside(point))
                .then(|| depth * weight(point))
                .filter(|&seen| seen >= 0.1)
                .map(|seen| {
                    if seen < 0.38 {
                        0
                    } else if seen < 0.7 {
                        1
                    } else {
                        2
                    }
                });
            if here != rank {
                if let Some(rank) = rank {
                    // Le morceau va jusqu'au point où il change.
                    if here.is_some() {
                        run.push(point);
                    }
                    if run.len() > 1 {
                        kept[rank].push(std::mem::take(&mut run));
                    }
                }
                run.clear();
                rank = here;
            }
            if here.is_some() {
                run.push(point);
            }
        }
        if let Some(rank) = rank
            && run.len() > 1
        {
            kept[rank].push(run);
        }
    }
    kept
}

/// De la laine courte (0, jusqu'à 5 cm sur un animal de taille de
/// référence) à la laine longue (1, à partir de 13 cm), d'après la longueur
/// des mèches.
pub(super) fn longness(staple: f32, unit: f32) -> f32 {
    let t = ((staple / unit.max(1e-6) - 5.0) / 8.0).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// De combien la pointe d'une mèche dépasse à cet endroit, de 0 à 1 : le
/// même en un même point, quel que soit le contour qui y passe.
fn tuft(point: Vec2, unit: f32) -> f32 {
    let (x, y) = (point.x * 2.7 / unit, point.y * 3.1 / unit);
    let wave = (x + 1.3 * (0.9 * y + 0.4).sin()).sin() * (y + 1.1 * (0.7 * x + 1.7).sin()).sin();
    let high = 0.5 + 0.5 * wave;
    high * high
}

/// Un contour de laine avec les pointes de ses mèches : repris à pas
/// serrés, chaque point poussé vers le dehors de ce que la mèche dépasse à
/// cet endroit. Il contient le contour lisse. Sur une laine longue (`long`,
/// de 0 à 1, voir [`longness`]), les pointes dépassent plus de deux fois
/// plus, et plus pointues.
pub(super) fn tipped(outline: &[Vec2], unit: f32, long: f32) -> Vec<Vec2> {
    let count = outline.len();
    if count < 3 || unit <= 0.0 {
        return outline.to_vec();
    }
    let turn: f32 = (0..count)
        .map(|index| outline[index].cross(outline[(index + 1) % count]))
        .sum();
    let side = if turn < 0.0 { -1.0 } else { 1.0 };
    let step = STEP * unit;
    let mut bumpy = Vec::with_capacity(count * 2);
    for index in 0..count {
        let (from, to) = (outline[index], outline[(index + 1) % count]);
        let length = (to - from).length();
        if length < 1e-6 {
            continue;
        }
        let along = (to - from) * (1.0 / length);
        let outward = Vec2::new(along.y, -along.x) * side;
        let pieces = ((length / step).ceil() as usize).max(1);
        for piece in 0..pieces {
            let point = from + (to - from) * (piece as f32 / pieces as f32);
            let high = tuft(point, unit).powf(1.0 + 0.5 * long);
            bumpy.push(point + outward * (TUFT * unit * (1.0 + 1.6 * long) * high));
        }
    }
    bumpy
}

#[cfg(test)]
mod tests {
    use super::super::body::tests::{FLESH, RAM};
    use super::super::sheep::{BUILD, SKULL, SPINE};
    use super::super::{Flesh, Stance, smooth};
    use super::*;

    fn ram(flesh: &Flesh) -> Body {
        let stance = Stance::new(&RAM, &BUILD, &SPINE).expect("un squelette");
        Body::new(&stance, &RAM, &SKULL, flesh)
    }

    #[test]
    fn a_bare_animal_has_no_locks_and_a_woolly_one_always_the_same() {
        let bare = Flesh {
            fleece: None,
            ..FLESH
        };
        assert!(Locks::new(&ram(&bare), 1.0).is_none());
        let (first, second) = (
            Locks::new(&ram(&FLESH), 1.0).expect("des mèches"),
            Locks::new(&ram(&FLESH), 1.0).expect("des mèches"),
        );
        assert!(first.partings.len() > 300, "{}", first.partings.len());
        assert_eq!(first.partings, second.partings);
        assert_eq!(first.valleys, second.valleys);
    }

    #[test]
    fn the_partings_run_across_the_body_and_deepen_down_the_flank() {
        let body = ram(&FLESH);
        let locks = Locks::new(&body, 1.0).expect("des mèches");
        let trunk = smooth(&body.wool[3], 8);
        let neck = smooth(&body.wool[4], 8);
        // Le milieu du tronc, loin de l'épaule et de la cuisse.
        let (from, to) = (body.wool[3][2].x - 8.0, body.wool[3][2].x + 14.0);
        let (top, bottom) = (body.wool[3][2].y, body.wool[3][8].y);
        let (mut upright, mut lying) = (0, 0);
        let (mut high, mut deep) = (Vec::new(), Vec::new());
        for (line, depth) in &locks.partings {
            let (first, last) = (line[0], line[line.len() - 1]);
            let middle = (first + last) * 0.5;
            if middle.x < from || middle.x > to || !inside(&trunk, middle) {
                continue;
            }
            // Les longues vont du dos vers le ventre ; les petites, en
            // travers, d'une fente à sa voisine.
            if line.len() > 3 {
                let slope = (last - first).normalize_or_zero();
                assert!(slope.y.abs() > 0.9, "{slope:?}");
                upright += 1;
                let height = (middle.y - top) / (bottom - top);
                if height < 0.25 {
                    high.push((*depth, (last - first).length()));
                } else if height > 0.7 {
                    deep.push((*depth, (last - first).length()));
                }
            } else {
                lying += 1;
            }
        }
        assert!(upright > 20 && lying > 10, "{upright} et {lying}");
        let mean = |values: &[(f32, f32)]| {
            let count = values.len().max(1) as f32;
            values.iter().fold((0.0, 0.0), |sum, value| {
                (sum.0 + value.0 / count, sum.1 + value.1 / count)
            })
        };
        let ((faint, short), (marked, long)) = (mean(&high), mean(&deep));
        assert!(!high.is_empty() && !deep.is_empty());
        assert!(marked > 1.6 * faint, "{faint} puis {marked}");
        assert!(long > 1.5 * short, "{short} puis {long}");
        // Sur l'encolure, elles sont en travers d'elle : plus près de la
        // perpendiculaire à son dessus que de sa longueur.
        let crest = (body.wool[4][2] - body.wool[4][0]).normalize_or_zero();
        let mut across = 0;
        for (line, _) in &locks.partings {
            let (first, last) = (line[0], line[line.len() - 1]);
            let middle = (first + last) * 0.5;
            if line.len() > 3 && middle.x > body.wool[4][1].x - 3.0 && inside(&neck, middle) {
                let slope = (last - first).normalize_or_zero();
                assert!(
                    slope.dot(crest).abs() < 0.75,
                    "{slope:?} le long de {crest:?}"
                );
                across += 1;
            }
        }
        assert!(across > 5, "{across}");
    }

    #[test]
    fn a_shape_keeps_only_what_falls_inside_it() {
        let body = ram(&FLESH);
        let locks = Locks::new(&body, 1.0).expect("des mèches");
        let neck = smooth(&body.wool[4], 8);
        let kept = within(&locks.partings, &neck, 0.0, |_| 1.0);
        let count: usize = kept.iter().map(Vec::len).sum();
        assert!(count > 30, "{count}");
        for line in kept.iter().flatten() {
            assert!(line.len() > 1);
            for point in line {
                assert!(inside(&neck, *point), "{point:?}");
            }
        }
        // Une forme qui n'en laisse rien voir n'en garde rien ; à moitié,
        // rien de ce qu'on voit le plus.
        let none = within(&locks.partings, &neck, 0.0, |_| 0.0);
        assert!(none.iter().all(Vec::is_empty));
        let half = within(&locks.partings, &neck, 0.0, |_| 0.5);
        // Un trait large reste à sa demi-largeur du bord.
        let wide = within(&locks.valleys, &neck, 0.9, |_| 1.0);
        assert!(wide.iter().any(|lines| !lines.is_empty()));
        for point in wide.iter().flatten().flatten() {
            assert!(inside(&neck, *point + Vec2::new(0.0, 0.9)), "{point:?}");
            assert!(inside(&neck, *point + Vec2::new(-0.9, 0.0)), "{point:?}");
        }
        assert!(half[2].is_empty() && !half[0].is_empty());
    }

    #[test]
    fn the_tips_of_the_locks_stand_out_of_the_smooth_outline_by_a_few_millimetres() {
        let body = ram(&FLESH);
        let smooth_outline = smooth(&body.wool[3], 8);
        let bumpy = tipped(&smooth_outline, 1.0, 0.0);
        assert!(bumpy.len() > 2 * smooth_outline.len());
        let mut highest: f32 = 0.0;
        for point in &bumpy {
            let away = (0..smooth_outline.len())
                .map(|index| {
                    let (a, b) = (
                        smooth_outline[index],
                        smooth_outline[(index + 1) % smooth_outline.len()],
                    );
                    let along =
                        ((*point - a).dot(b - a) / (b - a).dot(b - a).max(1e-9)).clamp(0.0, 1.0);
                    (*point - (a + (b - a) * along)).length()
                })
                .fold(f32::MAX, f32::min);
            assert!(away <= TUFT + 1e-3, "{away}");
            highest = highest.max(away);
        }
        assert!(highest > 0.6 * TUFT, "{highest}");
        // Le même contour donne les mêmes bosses, et un point garde la
        // sienne d'un contour à l'autre.
        assert_eq!(bumpy, tipped(&smooth_outline, 1.0, 0.0));
        assert!(
            (tuft(Vec2::new(31.0, -52.0), 1.0) - tuft(Vec2::new(31.0, -52.0), 1.0)).abs() < 1e-9
        );
    }

    /// La chair du bélier, en laine longue (douze centimètres de mèches).
    fn long_wool() -> Flesh {
        let fleece = FLESH.fleece.map(|fleece| super::super::Fleece {
            back: 0.32,
            belly: 0.32,
            breech: 0.32,
            chest: 0.32,
            neck: 0.28,
            ..fleece
        });
        Flesh { fleece, ..FLESH }
    }

    #[test]
    fn long_locks_part_in_long_waving_lines_that_end_in_hooks() {
        let length = |line: &[Vec2]| {
            line.windows(2)
                .map(|pair| (pair[1] - pair[0]).length())
                .sum::<f32>()
        };
        // La longueur moyenne des fentes (sans les petites fentes de trois
        // points, les bouts des mèches) : sur une laine courte, elles ne
        // s'allongent qu'en bas du flanc ; sur une longue, elles courent du
        // dos au ventre.
        let mean = |locks: &Locks| {
            let lines: Vec<f32> = locks
                .partings
                .iter()
                .filter(|(line, _)| line.len() > 3)
                .map(|(line, _)| length(line))
                .collect();
            lines.iter().sum::<f32>() / lines.len().max(1) as f32
        };
        let short = Locks::new(&ram(&FLESH), 1.0).expect("des mèches");
        let long = Locks::new(&ram(&long_wool()), 1.0).expect("des mèches");
        assert!(
            mean(&long) > 1.4 * mean(&short),
            "{} {}",
            mean(&long),
            mean(&short)
        );
        // Les bouts de mèches (les petites fentes de trois points)
        // descendent en crochet : leur milieu est plus bas que leurs bouts.
        let hooks: Vec<&Vec<Vec2>> = long
            .partings
            .iter()
            .map(|(line, _)| line)
            .filter(|line| line.len() == 3)
            .collect();
        assert!(!hooks.is_empty());
        let down = hooks
            .iter()
            .filter(|line| line[1].y > 0.5 * (line[0].y + line[2].y))
            .count();
        assert!(down * 10 > hooks.len() * 7, "{down} sur {}", hooks.len());
    }

    #[test]
    fn long_locks_end_in_tips_more_than_twice_as_long() {
        // De 5 cm de mèche à 13 : de la laine courte à la longue.
        assert!(longness(5.0, 1.0).abs() < 1e-6 && (longness(13.0, 1.0) - 1.0).abs() < 1e-6);
        assert!(longness(9.0, 1.0) > 0.3 && longness(9.0, 1.0) < 0.7);
        let body = ram(&FLESH);
        let smooth_outline = smooth(&body.wool[3], 8);
        // Jusqu'où les pointes sortent du contour lisse.
        let reach = |long: f32| {
            let count = smooth_outline.len();
            tipped(&smooth_outline, 1.0, long)
                .iter()
                .map(|point| {
                    (0..count)
                        .map(|index| {
                            let (a, b) =
                                (smooth_outline[index], smooth_outline[(index + 1) % count]);
                            let along = ((*point - a).dot(b - a) / (b - a).dot(b - a).max(1e-9))
                                .clamp(0.0, 1.0);
                            (*point - (a + (b - a) * along)).length()
                        })
                        .fold(f32::MAX, f32::min)
                })
                .fold(0.0, f32::max)
        };
        let (short, long) = (reach(0.0), reach(1.0));
        assert!(
            long > 2.0 * short && long < 2.7 * TUFT + 0.5,
            "{short} {long}"
        );
    }
}
