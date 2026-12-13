//! Le dessin d'un animal du gabarit, en calques : son corps nu et sa
//! toison, rangés et nommés comme le moteur anime un dessin (le corps,
//! l'encolure, la tête et ce qu'elle porte, la queue, chaque patte en deux
//! morceaux), avec le repère de chaque articulation là où le squelette la
//! place.
//!
//! Le dessin est en centimètres, l'animal regarde vers la droite. Les pattes
//! du côté qu'on ne voit pas sont celles du côté qu'on voit, décalées vers
//! le milieu du corps et assombries.

use std::fmt::Write as _;

use super::body::{REFERENCE_DEPTH, bounds, clip, inside, split_thigh};
use super::inflate;
use super::locks::{Line, Locks, longness, tipped, within};
use super::shading::{along_leg, centroid, convex_clip, ellipse, open_curve};
use super::strands::{Ground, Lock, Skin, Strand, bending_length, strands};
use super::{Body, Measures, Stance, smooth, swing};
use crate::Vec2;

/// Les couleurs d'une race.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Coat {
    /// Le poil ras de la tête et des pattes (et du corps, sans laine).
    pub hair: [u8; 3],
    /// La laine.
    pub wool: [u8; 3],
    /// La peau nue : la mamelle, les trayons.
    pub skin: [u8; 3],
    /// Le bout du nez.
    pub nose: [u8; 3],
    /// La corne des onglons.
    pub hoof: [u8; 3],
    /// Les cornes.
    pub horn: [u8; 3],
    /// L'iris.
    pub iris: [u8; 3],
    /// Le dedans de l'oreille.
    pub ear: [u8; 3],
    /// Les taches du devant du genou et de l'arrière du jarret, si la race
    /// en porte (le Nez noir du Valais).
    pub spots: Option<[u8; 3]>,
}

/// De combien les pattes de l'autre côté sont décalées vers le milieu du
/// corps, en part de la profondeur de poitrine.
const FAR_SIDE: f32 = 0.11;
/// Ce qu'il reste de la lumière sur ce qui est de l'autre côté : un peu
/// moins de bleu que de rouge, l'ombre est chaude.
const FAR_SHADE: [f32; 3] = [0.83, 0.8, 0.75];
/// La marge autour du dessin, en centimètres.
const MARGIN: f32 = 3.0;
/// L'ouverture de la mâchoire que le moteur donne au plus, en degrés.
const WIDEST: f32 = 18.4;
/// L'ouverture que la mâchoire fermée cache encore derrière elle.
const HIDDEN: f32 = 5.0;
/// Ce que la mâchoire fermée cache de la joue qui s'étire quand elle
/// s'ouvre, en degrés d'ouverture : au-delà, c'est la mâchoire qui emporte
/// le reste de la joue, caché jusque-là derrière le haut de la tête.
const CHEEK: f32 = 9.0;

/// Les fentes entre les mèches : leur encre (ce qu'il reste de la couleur de
/// la laine), leur largeur en centimètres, et ce qu'elles cachent selon
/// qu'on les voit peu, moyennement ou beaucoup. Les creux entre les
/// colonnes de mèches, de même : larges et à peine marqués.
const PARTING_INK: f32 = 0.55;
const PARTING_WIDTH: f32 = 0.24;
const PARTING_HIDES: [f32; 3] = [0.13, 0.24, 0.36];
const VALLEY_INK: f32 = 0.5;
const VALLEY_WIDTH: f32 = 1.5;
const VALLEY_HIDES: [f32; 3] = [0.03, 0.05, 0.075];

/// Le dedans de la bouche, la langue et les dents.
const MOUTH: [u8; 3] = [74, 35, 38];
const TONGUE: [u8; 3] = [217, 138, 143];
const TEETH: [u8; 3] = [243, 234, 216];
const GUM: [u8; 3] = [226, 160, 158];
const PUPIL: [u8; 3] = [24, 20, 18];

#[derive(Clone, Copy)]
enum Paint {
    Flat([u8; 3]),
    /// La laine, plus claire sur le dos, plus sombre sous le ventre.
    Wool,
    /// L'un des dégradés du dessin (voir [`Sheet::gradients`]).
    Shade(usize),
}

/// Un dégradé de lumière ou d'ombre : où il s'étend, et à chacun de ses
/// arrêts (de 0 à 1), sa couleur et ce qu'elle cache de ce qui est dessous.
struct Gradient {
    spread: Spread,
    stops: Vec<(f32, [u8; 3], f32)>,
}

#[derive(Clone, Copy)]
enum Spread {
    /// D'un point à un autre.
    Along(Vec2, Vec2),
    /// D'un point jusqu'à une distance.
    Around(Vec2, f32),
}

/// La lumière et l'ombre du modelé.
const LIGHT: [u8; 3] = [255, 255, 255];
const DARK: [u8; 3] = [38, 30, 24];

enum Mark {
    Open(&'static str),
    Close,
    /// Une courbe lisse fermée, par les points où elle passe ; son trait,
    /// si elle en a un ; ce qu'elle cache de ce qui est dessous (1 : tout).
    Curve(Vec<Vec2>, Paint, Option<([u8; 3], f32)>, f32),
    /// Un polygone ; ce qu'il cache de ce qui est dessous (1 : tout).
    Shape(Vec<Vec2>, Paint, f32),
    /// Une mèche : une courbe lisse fermée par ces points, au millimètre.
    Lock(Vec<Vec2>),
    /// Des traits fins d'une même encre (comme `Hatch`), au millimètre et
    /// en coordonnées relatives : l'ombre et la lumière des mèches.
    Strokes(Vec<Vec<Vec2>>, [u8; 3], f32, f32),
    /// Des arcs d'une même encre (chacun : son début, son point de
    /// contrôle, sa fin), au millimètre et en coordonnées relatives : les
    /// tours des mèches en tire-bouchon.
    Arcs(Vec<[Vec2; 3]>, [u8; 3], f32, f32),
    /// Un trait.
    Line(Vec<Vec2>, [u8; 3], f32),
    /// Des traits fins d'une même encre, en un seul tracé : leur couleur,
    /// leur largeur, ce qu'ils cachent de ce qui est dessous.
    Hatch(Vec<Vec<Vec2>>, [u8; 3], f32, f32),
    Disc(Vec2, f32, Paint),
    Pivot(&'static str, Vec2),
}

#[derive(Default)]
struct Sheet {
    marks: Vec<Mark>,
    /// Le haut et le bas de la laine.
    wool: Option<(f32, f32)>,
    /// Les dégradés du modelé, dans l'ordre où ils sont demandés.
    gradients: Vec<Gradient>,
}

impl Sheet {
    fn open(&mut self, name: &'static str) {
        self.marks.push(Mark::Open(name));
    }

    fn close(&mut self) {
        self.marks.push(Mark::Close);
    }

    fn seen(&mut self, points: &[Vec2], paint: Paint) {
        if matches!(paint, Paint::Wool) {
            for point in points {
                let (top, bottom) = self.wool.unwrap_or((point.y, point.y));
                self.wool = Some((top.min(point.y), bottom.max(point.y)));
            }
        }
    }

    fn curve(&mut self, knots: &[Vec2], by: Vec2, paint: Paint) {
        self.outlined(knots, by, paint, None);
    }

    /// Un dégradé, à poser sur des formes.
    fn gradient(&mut self, spread: Spread, stops: &[(f32, [u8; 3], f32)]) -> Paint {
        self.gradients.push(Gradient {
            spread,
            stops: stops.to_vec(),
        });
        Paint::Shade(self.gradients.len() - 1)
    }

    /// Une courbe à demi transparente : un voile.
    fn veil(&mut self, knots: &[Vec2], by: Vec2, paint: Paint, opacity: f32) {
        self.outlined(knots, by, paint, None);
        if let Some(Mark::Curve(.., hides)) = self.marks.last_mut() {
            *hides = opacity;
        }
    }

    fn outlined(&mut self, knots: &[Vec2], by: Vec2, paint: Paint, edge: Option<([u8; 3], f32)>) {
        if knots.len() < 3 {
            return;
        }
        let knots = same_way(knots.iter().map(|&knot| knot + by).collect());
        self.seen(&knots, paint);
        self.marks.push(Mark::Curve(knots, paint, edge, 1.0));
    }

    fn shape(&mut self, points: &[Vec2], by: Vec2, paint: Paint) {
        if points.len() < 3 {
            return;
        }
        let points = same_way(points.iter().map(|&point| point + by).collect());
        self.seen(&points, paint);
        self.marks.push(Mark::Shape(points, paint, 1.0));
    }

    /// Un polygone à demi transparent : un voile.
    fn veiled(&mut self, points: &[Vec2], by: Vec2, paint: Paint, opacity: f32) {
        self.shape(points, by, paint);
        if let Some(Mark::Shape(.., hides)) = self.marks.last_mut() {
            *hides = opacity;
        }
    }

    fn line(&mut self, points: &[Vec2], color: [u8; 3], width: f32) {
        self.marks.push(Mark::Line(points.to_vec(), color, width));
    }

    fn hatch(&mut self, lines: Vec<Vec<Vec2>>, by: Vec2, color: [u8; 3], width: f32, hides: f32) {
        if lines.is_empty() {
            return;
        }
        let lines = lines
            .into_iter()
            .map(|line| line.into_iter().map(|point| point + by).collect())
            .collect();
        self.marks.push(Mark::Hatch(lines, color, width, hides));
    }

    fn strokes(&mut self, lines: Vec<Vec<Vec2>>, color: [u8; 3], width: f32, hides: f32) {
        let lines: Vec<Vec<Vec2>> = lines.into_iter().filter(|line| line.len() > 1).collect();
        if !lines.is_empty() {
            self.marks.push(Mark::Strokes(lines, color, width, hides));
        }
    }

    fn arcs(&mut self, arcs: Vec<[Vec2; 3]>, color: [u8; 3], width: f32, hides: f32) {
        if !arcs.is_empty() {
            self.marks.push(Mark::Arcs(arcs, color, width, hides));
        }
    }

    fn lock(&mut self, points: Vec<Vec2>) {
        self.seen(&points, Paint::Wool);
        self.marks.push(Mark::Lock(points));
    }

    fn hatching(&mut self, hatching: Hatching, by: Vec2) {
        let Hatching {
            lines,
            color,
            width,
            hides,
        } = hatching;
        self.hatch(lines, by, color, width, hides);
    }

    fn disc(&mut self, center: Vec2, radius: f32, paint: Paint) {
        self.marks.push(Mark::Disc(center, radius, paint));
    }

    fn pivot(&mut self, name: &'static str, at: Vec2) {
        self.marks.push(Mark::Pivot(name, at));
    }

    /// Le texte du dessin : tout est décalé pour tenir dans sa page, à une
    /// marge de ses bords. La laine, de la couleur `wool`, est plus claire
    /// sur le dos et plus sombre sous le ventre.
    fn finish(self, wool: [u8; 3]) -> String {
        let (mut low, mut high) = (Vec2::new(f32::MAX, f32::MAX), Vec2::new(f32::MIN, f32::MIN));
        let mut reach = |point: Vec2, around: f32| {
            low = Vec2::new(low.x.min(point.x - around), low.y.min(point.y - around));
            high = Vec2::new(high.x.max(point.x + around), high.y.max(point.y + around));
        };
        for mark in &self.marks {
            match mark {
                Mark::Curve(knots, ..) => smooth(knots, 6).into_iter().for_each(|p| reach(p, 0.0)),
                Mark::Shape(points, ..) | Mark::Lock(points) => {
                    points.iter().for_each(|&p| reach(p, 0.0))
                }
                Mark::Strokes(lines, _, width, _) => {
                    lines.iter().flatten().for_each(|&p| reach(p, 0.5 * width))
                }
                Mark::Arcs(arcs, _, width, _) => {
                    arcs.iter().flatten().for_each(|&p| reach(p, 0.5 * width))
                }
                Mark::Line(points, _, width) => points.iter().for_each(|&p| reach(p, 0.5 * width)),
                Mark::Hatch(lines, _, width, _) => {
                    lines.iter().flatten().for_each(|&p| reach(p, 0.5 * width))
                }
                Mark::Disc(center, radius, _) => reach(*center, *radius),
                Mark::Open(_) | Mark::Close | Mark::Pivot(..) => {}
            }
        }
        if low.x > high.x {
            (low, high) = (Vec2::ZERO, Vec2::ZERO);
        }
        let shift = Vec2::new(MARGIN - low.x, MARGIN - low.y);
        let size = high - low + Vec2::new(2.0 * MARGIN, 2.0 * MARGIN);
        let hex = |[red, green, blue]: [u8; 3]| format!("#{red:02x}{green:02x}{blue:02x}");
        let fill = |paint: Paint| match paint {
            Paint::Flat(color) => hex(color),
            Paint::Wool => "url(#laine)".to_owned(),
            Paint::Shade(index) => format!("url(#m{index})"),
        };
        let mut text = String::new();
        // (Écrire dans une chaîne ne peut pas échouer.)
        let _ = writeln!(
            text,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{0:.2}\" height=\"{1:.2}\" \
             viewBox=\"0 0 {0:.2} {1:.2}\">",
            size.x, size.y
        );
        if self.wool.is_some() || !self.gradients.is_empty() {
            text.push_str("<defs>\n");
        }
        for (index, gradient) in self.gradients.iter().enumerate() {
            match gradient.spread {
                Spread::Along(from, to) => {
                    let (from, to) = (from + shift, to + shift);
                    let _ = write!(
                        text,
                        "<linearGradient id=\"m{index}\" gradientUnits=\"userSpaceOnUse\" \
                         x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\">",
                        from.x, from.y, to.x, to.y
                    );
                }
                Spread::Around(center, radius) => {
                    let center = center + shift;
                    let _ = write!(
                        text,
                        "<radialGradient id=\"m{index}\" gradientUnits=\"userSpaceOnUse\" \
                         cx=\"{:.2}\" cy=\"{:.2}\" r=\"{:.2}\">",
                        center.x,
                        center.y,
                        radius.max(0.01)
                    );
                }
            }
            for &(offset, color, hides) in &gradient.stops {
                let _ = write!(
                    text,
                    "<stop offset=\"{offset:.3}\" stop-color=\"{}\" stop-opacity=\"{hides:.3}\"/>",
                    hex(color)
                );
            }
            text.push_str(match gradient.spread {
                Spread::Along(..) => "</linearGradient>\n",
                Spread::Around(..) => "</radialGradient>\n",
            });
        }
        if let Some((top, bottom)) = self.wool {
            let _ = writeln!(
                text,
                "<linearGradient id=\"laine\" gradientUnits=\"userSpaceOnUse\" \
                 x1=\"0\" y1=\"{:.2}\" x2=\"0\" y2=\"{:.2}\"><stop offset=\"0\" \
                 stop-color=\"{}\"/><stop offset=\"0.5\" stop-color=\"{}\"/><stop \
                 offset=\"1\" stop-color=\"{}\"/></linearGradient>",
                top + shift.y,
                bottom + shift.y,
                hex(shade(wool, 1.03)),
                hex(shade(wool, 0.97)),
                hex(shade(wool, 0.8))
            );
        }
        if self.wool.is_some() || !self.gradients.is_empty() {
            text.push_str("</defs>\n");
        }
        for mark in &self.marks {
            match mark {
                Mark::Open(name) => {
                    let _ = writeln!(text, "<g id=\"{name}\">");
                }
                Mark::Close => text.push_str("</g>\n"),
                Mark::Curve(knots, paint, edge, hides) => {
                    text.push_str("<path d=\"");
                    let count = knots.len();
                    for index in 0..count {
                        let before = knots[(index + count - 1) % count] + shift;
                        let from = knots[index] + shift;
                        let to = knots[(index + 1) % count] + shift;
                        let after = knots[(index + 2) % count] + shift;
                        let first = from + (to - before) * (1.0 / 6.0);
                        let second = to - (after - from) * (1.0 / 6.0);
                        if index == 0 {
                            let _ = write!(text, "M{:.2} {:.2}", from.x, from.y);
                        }
                        let _ = write!(
                            text,
                            "C{:.2} {:.2} {:.2} {:.2} {:.2} {:.2}",
                            first.x, first.y, second.x, second.y, to.x, to.y
                        );
                    }
                    let _ = write!(text, "Z\" fill=\"{}\"", fill(*paint));
                    if *hides < 1.0 {
                        let _ = write!(text, " fill-opacity=\"{hides:.2}\"");
                    }
                    if let Some((color, width)) = edge {
                        let _ = write!(
                            text,
                            " stroke=\"{}\" stroke-width=\"{width:.2}\" stroke-linejoin=\"round\"",
                            hex(*color)
                        );
                    }
                    text.push_str("/>\n");
                }
                Mark::Shape(points, paint, hides) => {
                    text.push_str("<path d=\"");
                    for (index, &point) in points.iter().enumerate() {
                        let point = point + shift;
                        let _ = write!(
                            text,
                            "{}{:.2} {:.2}",
                            if index == 0 { 'M' } else { 'L' },
                            point.x,
                            point.y
                        );
                    }
                    let _ = write!(text, "Z\" fill=\"{}\"", fill(*paint));
                    if *hides < 1.0 {
                        let _ = write!(text, " fill-opacity=\"{hides:.2}\"");
                    }
                    text.push_str("/>\n");
                }
                Mark::Lock(points) => {
                    // Une courbe lisse par ses points (comme `Curve`), écrite
                    // en coordonnées relatives au dixième : des nombres
                    // courts, comptés en dixièmes entiers (rien ne dérive).
                    let tenths = |point: Vec2| {
                        let point = point + shift;
                        (
                            (point.x * 10.0).round() as i64,
                            (point.y * 10.0).round() as i64,
                        )
                    };
                    let count = points.len();
                    let mut current = tenths(points[0]);
                    let mut numbers = vec![current.0, current.1];
                    text.push_str("<path d=\"M");
                    write_tenths(&mut text, &numbers);
                    for index in 0..count {
                        let before = points[(index + count - 1) % count];
                        let from = points[index];
                        let to = points[(index + 1) % count];
                        let after = points[(index + 2) % count];
                        let first = tenths(from + (to - before) * (1.0 / 6.0));
                        let second = tenths(to - (after - from) * (1.0 / 6.0));
                        let end = tenths(to);
                        numbers.clear();
                        for (x, y) in [first, second, end] {
                            numbers.push(x - current.0);
                            numbers.push(y - current.1);
                        }
                        text.push('c');
                        write_tenths(&mut text, &numbers);
                        current = end;
                    }
                    text.push_str("Z\" fill=\"url(#laine)\"/>\n");
                }
                Mark::Strokes(lines, color, width, hides) => {
                    let tenths = |point: Vec2| {
                        let point = point + shift;
                        (
                            (point.x * 10.0).round() as i64,
                            (point.y * 10.0).round() as i64,
                        )
                    };
                    text.push_str("<path d=\"");
                    let mut current = (0, 0);
                    let mut numbers = Vec::new();
                    for (index, line) in lines.iter().enumerate() {
                        for (step, &point) in line.iter().enumerate() {
                            let at = tenths(point);
                            numbers.clear();
                            if index == 0 && step == 0 {
                                text.push('M');
                                numbers.extend([at.0, at.1]);
                            } else {
                                text.push(if step == 0 { 'm' } else { 'l' });
                                numbers.extend([at.0 - current.0, at.1 - current.1]);
                            }
                            write_tenths(&mut text, &numbers);
                            current = at;
                        }
                    }
                    let _ = writeln!(
                        text,
                        "\" fill=\"none\" stroke=\"{}\" stroke-width=\"{width:.2}\" \
                         stroke-opacity=\"{hides:.2}\" stroke-linecap=\"round\" \
                         stroke-linejoin=\"round\"/>",
                        hex(*color)
                    );
                }
                Mark::Arcs(arcs, color, width, hides) => {
                    let tenths = |point: Vec2| {
                        let point = point + shift;
                        (
                            (point.x * 10.0).round() as i64,
                            (point.y * 10.0).round() as i64,
                        )
                    };
                    text.push_str("<path d=\"");
                    let mut current = (0, 0);
                    let mut numbers = Vec::new();
                    for (index, [from, control, to]) in arcs.iter().enumerate() {
                        let (from, control, to) = (tenths(*from), tenths(*control), tenths(*to));
                        numbers.clear();
                        if index == 0 {
                            text.push('M');
                            numbers.extend([from.0, from.1]);
                        } else {
                            text.push('m');
                            numbers.extend([from.0 - current.0, from.1 - current.1]);
                        }
                        write_tenths(&mut text, &numbers);
                        text.push('q');
                        numbers.clear();
                        numbers.extend([
                            control.0 - from.0,
                            control.1 - from.1,
                            to.0 - from.0,
                            to.1 - from.1,
                        ]);
                        write_tenths(&mut text, &numbers);
                        current = to;
                    }
                    let _ = writeln!(
                        text,
                        "\" fill=\"none\" stroke=\"{}\" stroke-width=\"{width:.2}\" \
                         stroke-opacity=\"{hides:.2}\" stroke-linecap=\"round\"/>",
                        hex(*color)
                    );
                }
                Mark::Line(points, color, width) => {
                    text.push_str("<path d=\"");
                    for (index, &point) in points.iter().enumerate() {
                        let point = point + shift;
                        let _ = write!(
                            text,
                            "{}{:.2} {:.2}",
                            if index == 0 { 'M' } else { 'L' },
                            point.x,
                            point.y
                        );
                    }
                    let _ = writeln!(
                        text,
                        "\" fill=\"none\" stroke=\"{}\" stroke-width=\"{width:.2}\" \
                         stroke-linecap=\"round\"/>",
                        hex(*color)
                    );
                }
                Mark::Hatch(lines, color, width, hides) => {
                    text.push_str("<path d=\"");
                    for line in lines {
                        for (index, &point) in line.iter().enumerate() {
                            let point = point + shift;
                            let _ = write!(
                                text,
                                "{}{:.1} {:.1}",
                                if index == 0 { 'M' } else { 'L' },
                                point.x,
                                point.y
                            );
                        }
                    }
                    let _ = writeln!(
                        text,
                        "\" fill=\"none\" stroke=\"{}\" stroke-width=\"{width:.2}\" \
                         stroke-opacity=\"{hides:.2}\" stroke-linecap=\"round\" \
                         stroke-linejoin=\"round\"/>",
                        hex(*color)
                    );
                }
                Mark::Disc(center, radius, paint) => {
                    let center = *center + shift;
                    let _ = writeln!(
                        text,
                        "<circle cx=\"{:.2}\" cy=\"{:.2}\" r=\"{radius:.2}\" fill=\"{}\"/>",
                        center.x,
                        center.y,
                        fill(*paint)
                    );
                }
                Mark::Pivot(name, at) => {
                    let at = *at + shift;
                    let _ = writeln!(
                        text,
                        "<circle id=\"pivot-{name}\" cx=\"{:.2}\" cy=\"{:.2}\" r=\"0.8\"/>",
                        at.x, at.y
                    );
                }
            }
        }
        text.push_str("</svg>\n");
        text
    }
}

/// Des nombres comptés en dixièmes, écrits au plus court (« .4 », « -1.2 »,
/// « 3 ») : séparés d'une espace, sauf devant un signe moins.
fn write_tenths(text: &mut String, numbers: &[i64]) {
    for (index, &number) in numbers.iter().enumerate() {
        if index > 0 && number >= 0 {
            text.push(' ');
        }
        if number < 0 {
            text.push('-');
        }
        let (whole, rest) = (number.abs() / 10, number.abs() % 10);
        let _ = match (whole, rest) {
            (0, 0) => write!(text, "0"),
            (0, rest) => write!(text, ".{rest}"),
            (whole, 0) => write!(text, "{whole}"),
            (whole, rest) => write!(text, "{whole}.{rest}"),
        };
    }
}

/// Un contour fermé, parcouru dans le même sens que tous les autres : des
/// morceaux qui se recouvrent font alors une seule surface, sans trou, pour
/// qui les réunit en un tracé.
fn same_way(mut outline: Vec<Vec2>) -> Vec<Vec2> {
    let count = outline.len();
    let turn: f32 = (0..count)
        .map(|index| outline[index].cross(outline[(index + 1) % count]))
        .sum();
    if turn < 0.0 {
        outline.reverse();
    }
    outline
}

/// Une couleur assombrie : ce qu'il en reste à `light` de lumière.
fn shade(color: [u8; 3], light: f32) -> [u8; 3] {
    color.map(|channel| (f32::from(channel) * light).round().clamp(0.0, 255.0) as u8)
}

/// Une couleur de l'autre côté de l'animal, dans son ombre.
fn far_side(color: [u8; 3]) -> [u8; 3] {
    std::array::from_fn(|channel| shade(color, FAR_SHADE[channel])[channel])
}

/// Le bas du nez nu, qui se retrousse avec la lèvre : ce qui en est sous le
/// bord du haut de la lèvre.
fn curling_nose(body: &Body) -> Vec<Vec2> {
    let [_, _, back, front] = body.lip;
    let mut above = (front - back).perp();
    if above.dot(body.eye - back) < 0.0 {
        above = -above;
    }
    clip(&smooth(&body.nose, 6), back, above)
}

/// Le dedans de la bouche que la mâchoire fermée cache derrière elle : de
/// la ligne des lèvres à ce qu'elle découvre en s'ouvrant un peu.
fn behind_the_jaw(body: &Body) -> [Vec2; 4] {
    let lips = body.mouth[0] - body.mouth[1];
    let lowered = swing(
        &[body.mouth[0] - lips * 0.2, body.mouth[1]],
        body.jaw_hinge,
        HIDDEN,
    );
    [
        body.mouth[1],
        body.mouth[0] - lips * 0.05,
        lowered[0],
        lowered[1],
    ]
}

/// Sur combien le devant du tronc s'estompe sur l'encolure, en part de la
/// profondeur de poitrine ; en combien de voiles, et ce que chacun cache.
const FADE: f32 = 0.24;
const FADE_STEPS: usize = 5;
const FADE_VEIL: f32 = 0.3;

/// Ce que le tronc laisse voir de son relief en ce point : rien à son bord
/// de devant (du poitrail au garrot : ses derniers points, à partir du
/// onzième de ses `knots` repères), tout à `fade` de là.
fn behind_the_front(trunk: &[Vec2], knots: usize, point: Vec2, fade: f32) -> f32 {
    let first = (trunk.len() * 11 / knots.max(1)).min(trunk.len().saturating_sub(1));
    let away = trunk[first..]
        .iter()
        .chain(trunk.first())
        .map(|&edge| (edge - point).length())
        .fold(f32::MAX, f32::min);
    (away / fade.max(1e-6)).clamp(0.0, 1.0)
}

/// Où deux contours fermés se croisent.
fn crossings(first: &[Vec2], second: &[Vec2]) -> Vec<Vec2> {
    let mut found = Vec::new();
    for index in 0..first.len() {
        let (from, along) = (
            first[index],
            first[(index + 1) % first.len()] - first[index],
        );
        for other in 0..second.len() {
            let (start, side) = (
                second[other],
                second[(other + 1) % second.len()] - second[other],
            );
            let turn = along.cross(side);
            if turn.abs() < 1e-9 {
                continue;
            }
            let (here, there) = (
                (start - from).cross(side) / turn,
                (start - from).cross(along) / turn,
            );
            if (0.0..1.0).contains(&here) && (0.0..1.0).contains(&there) {
                found.push(from + along * here);
            }
        }
    }
    found
}

/// La couture de l'encolure au tronc : où leurs contours se croisent,
/// devant le garrot puis au poitrail (ceux de la laine, s'il y en a). Le
/// moteur garde l'encolure cousue au tronc le long de cette ligne : quand la
/// tête descend, son dessus part du garrot et son dessous du poitrail, sans
/// que rien s'ouvre ni dépasse. L'encolure ne dessine rien en arrière du
/// haut de sa couture (elle pend de là), et va sous le tronc plus bas.
fn neck_seam(body: &Body) -> Option<[Vec2; 2]> {
    let (neck, trunk) = match (body.wool.get(4), body.wool.get(3)) {
        (Some(neck), Some(trunk)) => (neck, trunk),
        _ => (&body.neck, &body.trunk),
    };
    let found = crossings(&smooth(neck, 8), &smooth(trunk, 8));
    let highest = found
        .iter()
        .copied()
        .reduce(|a, b| if b.y < a.y { b } else { a })?;
    let lowest = found
        .iter()
        .copied()
        .reduce(|a, b| if b.y > a.y { b } else { a })?;
    ((lowest - highest).length() > 1.0).then_some([highest, lowest])
}

/// Le repère de la tête : la nuque, vers le bout du nez, vers la ganache, et
/// la longueur de la tête.
#[derive(Clone, Copy)]
struct HeadFrame {
    poll: Vec2,
    along: Vec2,
    under: Vec2,
    length: f32,
}

impl HeadFrame {
    fn new(stance: &Stance) -> Self {
        let face = stance.muzzle - stance.poll;
        let length = face.length().max(1e-6);
        let along = face * (1.0 / length);
        Self {
            poll: stance.poll,
            along,
            under: Vec2::new(-along.y, along.x),
            length,
        }
    }
}

/// Le dégradé du modelé de la tête, fait une fois pour ses morceaux (le
/// haut de la tête, la mâchoire, la lèvre) : au repos, ils se raccordent.
#[derive(Clone, Copy)]
struct HeadLight {
    /// La lumière d'en haut : le front et le chanfrein clairs, le dessous de
    /// la mâchoire dans l'ombre.
    base: Paint,
}

/// Ce que cachent la lumière et l'ombre du modelé (posé à l'œil sur les
/// photos et les vidéos de moutons de profil, faute de mesure).
const BASE_LIGHT: f32 = 0.08;
const BASE_SHADOW: f32 = 0.12;
const CHEEK_LIGHT: f32 = 0.10;
const RIDGE_LIGHT: f32 = 0.10;
const RIDGE_SHADOW: f32 = 0.08;
const HOLLOW: f32 = 0.10;

fn head_light(sheet: &mut Sheet, body: &Body, frame: HeadFrame) -> HeadLight {
    let depth = |point: Vec2| (point - frame.poll).dot(frame.under);
    let (top, bottom) = body
        .head
        .iter()
        .fold((f32::MAX, f32::MIN), |(low, high), &point| {
            (low.min(depth(point)), high.max(depth(point)))
        });
    let base = sheet.gradient(
        Spread::Along(
            frame.poll + frame.under * top,
            frame.poll + frame.under * bottom,
        ),
        &[
            (0.0, LIGHT, BASE_LIGHT),
            (0.25, LIGHT, 0.0),
            (0.25, DARK, 0.0),
            (0.62, DARK, 0.0),
            (0.84, DARK, 0.35 * BASE_SHADOW),
            (1.0, DARK, BASE_SHADOW),
        ],
    );
    HeadLight { base }
}

/// Combien de traits superposés font une bande douce.
const SOFT: usize = 4;

/// Une bande douce le long d'une ligne : des traits de plus en plus
/// étroits posés l'un sur l'autre, qui ne cachent presque rien à leurs
/// bords et ce qu'on demande en leur milieu. Chacun est gardé dans la forme,
/// à sa demi-largeur de son bord : près d'un bord, la bande s'amincit.
fn soft_line(
    sheet: &mut Sheet,
    line: &[Vec2],
    shape: &[Vec2],
    by: Vec2,
    (color, width, hides): ([u8; 3], f32, f32),
) {
    let each = 1.0 - (1.0 - hides.clamp(0.0, 0.99)).powf(1.0 / SOFT as f32);
    for step in 0..SOFT {
        let width = width * (1.0 - step as f32 / SOFT as f32);
        let kept = within(&[(line.to_vec(), 1.0)], shape, 0.5 * width, |_| 1.0);
        sheet.hatch(kept.into_iter().flatten().collect(), by, color, width, each);
    }
}

/// Une lueur (ou une ombre) ronde, qui s'éteint à son bord, gardée dans une
/// forme.
fn glow(
    sheet: &mut Sheet,
    shape: &[Vec2],
    by: Vec2,
    (center, radius): (Vec2, f32),
    (color, hides): ([u8; 3], f32),
) {
    let disc = ellipse(center, (radius, radius), Vec2::new(1.0, 0.0), 24);
    let kept = convex_clip(shape, &disc);
    if kept.len() < 3 || radius <= 0.0 {
        return;
    }
    let paint = sheet.gradient(
        Spread::Around(center + by, radius),
        &[(0.0, color, hides), (1.0, color, 0.0)],
    );
    sheet.shape(&kept, by, paint);
}

/// Des points poussés d'une même distance.
fn moved(points: &[Vec2], by: Vec2) -> Vec<Vec2> {
    points.iter().map(|&point| point + by).collect()
}

/// La frange ne se balance que si elle pend d'au moins ce qu'il faut sous
/// la peau (en unités du dessin).
const FRINGE_LEAST: f32 = 1.0;
/// De combien elle remonte, cachée, sous le reste de la toison : aucun jour
/// ne passe entre eux.
const FRINGE_OVERLAP: f32 = 0.5;

/// Près d'une patte, les mèches de la frange qu'elle pousse : celles dont le
/// bout pend à moins de cette part de la hauteur dont la frange pend là
/// (à l'œil : ce qu'une patte parcourt à cette hauteur en un pas, et un peu
/// plus, les mèches serrées se poussant l'une l'autre).
const FRINGE_REACH: f32 = 0.5;

/// Les morceaux de la frange d'une laine longue près des pattes qu'on voit,
/// de l'arrière vers l'avant : derrière puis devant le postérieur, derrière
/// puis devant l'antérieur ; et le repère de l'endroit où la patte touche
/// chacun.
const FRINGES: [[(&str, &str); 2]; 2] = [
    [
        ("fringe-1", "fringe-1-leg-back-near"),
        ("fringe-2", "fringe-2-leg-back-near"),
    ],
    [
        ("fringe-3", "fringe-3-leg-front-near"),
        ("fringe-4", "fringe-4-leg-front-near"),
    ],
];

/// Un morceau de la frange près d'une patte : ses mèches, rangée par rangée,
/// et l'endroit où la patte les touche, au bas de ce qui pend là.
struct FringePiece {
    name: &'static str,
    marker: &'static str,
    rows: Vec<Vec<Strand>>,
    at: Vec2,
}

/// Le bout d'une mèche : le point le plus bas de son contour.
fn tip_of(strand: &Strand) -> Option<Vec2> {
    let lowest = |points: &[Vec2]| points.iter().copied().max_by(|a, b| a.y.total_cmp(&b.y));
    lowest(&strand.outline).or_else(|| lowest(&strand.base))
}

/// La frange d'une laine longue, partagée entre ce qui pend librement et ses
/// morceaux près des pattes qu'on voit (`legs` : le postérieur puis
/// l'antérieur, du haut de la partie qui tourne à son articulation du bas).
/// Une patte pousse les mèches qui pendent contre elle : celles dont le bout,
/// sous la ligne `level`, est à moins de [`FRINGE_REACH`] de sa ligne ; devant
/// elle, un morceau, derrière elle, un autre. Entre deux pattes, une mèche
/// est à la plus proche. Rien si la frange ne pend pas assez (`least`) près
/// d'une patte.
fn fringe_pieces(
    rows: &[Vec<Strand>],
    level: f32,
    (near, least): (f32, f32),
    legs: [(Vec2, Vec2); 2],
) -> (Vec<Vec<Strand>>, Vec<FringePiece>) {
    // Où passe la ligne d'une patte à cette hauteur.
    let line = |(top, joint): (Vec2, Vec2), y: f32| {
        let span = joint.y - top.y;
        let along = if span > 1e-6 {
            ((y - top.y) / span).clamp(0.0, 1.0)
        } else {
            0.0
        };
        top.lerp(joint, along)
    };
    let tips: Vec<Vec<Option<Vec2>>> = rows
        .iter()
        .map(|row| {
            row.iter()
                .map(|strand| tip_of(strand).filter(|tip| tip.y > level))
                .collect()
        })
        .collect();
    // Ce qui pend près de chaque patte : jusqu'où, et l'endroit qu'elle
    // touche (pas plus bas que son articulation).
    let touched = legs.map(|leg| {
        let start = line(leg, level).x;
        let bottom = tips
            .iter()
            .flatten()
            .flatten()
            .filter(|tip| (tip.x - start).abs() <= near)
            .map(|tip| tip.y)
            .fold(f32::MIN, f32::max);
        let at = line(leg, bottom.min(leg.1.y));
        (at.y - level >= least).then_some(at)
    });
    // À quelle patte, et de quel côté d'elle, est une mèche (son écart à la
    // ligne de la patte, à la hauteur de son bout).
    let place = |tip: Vec2| {
        (0..2)
            .filter_map(|index| {
                let at = touched[index]?;
                let gap = tip.x - line(legs[index], tip.y.min(at.y)).x;
                (gap.abs() <= FRINGE_REACH * (at.y - level)).then_some((index, gap))
            })
            .min_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
            .map(|(index, gap)| (index, usize::from(gap >= 0.0)))
    };
    let mut free: Vec<Vec<Strand>> = vec![Vec::new(); rows.len()];
    let mut pushed: [[Vec<Vec<Strand>>; 2]; 2] =
        std::array::from_fn(|_| std::array::from_fn(|_| vec![Vec::new(); rows.len()]));
    for (index, row) in rows.iter().enumerate() {
        for (strand, tip) in row.iter().zip(&tips[index]) {
            match tip.and_then(place) {
                Some((leg, side)) => pushed[leg][side][index].push(strand.clone()),
                None => free[index].push(strand.clone()),
            }
        }
    }
    let mut pieces = Vec::new();
    for (leg, sides) in pushed.into_iter().enumerate() {
        for (side, rows) in sides.into_iter().enumerate() {
            if let (Some(at), true) = (touched[leg], rows.iter().any(|row| !row.is_empty())) {
                let (name, marker) = FRINGES[leg][side];
                pieces.push(FringePiece {
                    name,
                    marker,
                    rows,
                    at,
                });
            }
        }
    }
    (free, pieces)
}

/// Ce qu'un morceau garde des mèches pleines : tout, ce qui est au-dessus
/// d'une hauteur (le tronc, sur la frange), ou ce qui est dessous (la
/// frange).
#[derive(Clone, Copy)]
enum Keep {
    All,
    Above(f32),
    Below(f32),
}

/// Les trois bandes de la laine longue de l'encolure, le long de sa ligne
/// du dessus (0 au garrot, 1 à la nuque), et ce que chacune déborde sur sa
/// voisine (en unités).
const NAPPE_BANDS: [(f32, f32); 3] = [(f32::NEG_INFINITY, 0.4), (0.4, 0.7), (0.7, f32::INFINITY)];
const NAPPE_OVERLAP: f32 = 0.6;

/// Les nappes de mèches de l'encolure, le repère du bord du haut de chacune,
/// et celui de l'autre bout de sa ligne d'attache (vers la nuque) : leurs
/// racines suivent alors le cou qui descend, et leurs mèches pendent.
const NAPPES: [(&str, &str, &str); 3] = [
    ("neck-sway-1", "neck-sway-1-top", "neck-sway-1-end"),
    ("neck-sway-2", "neck-sway-2-top", "neck-sway-2-end"),
    ("neck-sway-3", "neck-sway-3-top", "neck-sway-3-end"),
];

/// L'ombre entre deux mèches pleines, et la lumière sur leur crête ; le
/// fond de la laine, sous elles, un peu plus sombre (les creux).
const STRAND_SHADOW: (f32, f32) = (0.58, 0.5);
const STRAND_LIGHT: f32 = 0.75;

/// Le volume d'une mèche : l'ombre de ses bords, large (en part de sa
/// largeur), et la lumière douce de sa crête (sa largeur, son opacité) ;
/// une mèche est ronde, claire au milieu, sombre sur les côtés.
const EDGE_WIDTH: f32 = 0.26;
const CREST: (f32, f32) = (0.3, 0.28);

/// Les tours des mèches en tire-bouchon : leur trait, en part de la largeur
/// d'une mèche ; l'encre et l'opacité de l'ombre sous chacun, et de combien
/// elle descend sous lui (en part de ce que descend sa boucle).
const TURN_WIDTH: f32 = 0.11;

/// Les touffes de mèches : où passe la limite entre sombre, moyenne et
/// claire ; ce que chacune garde de la lumière et de l'ombre de ses tours.
const CLUMP_SPLIT: f32 = 0.35;
const CLUMP_LIGHT: [f32; 3] = [0.55, 0.85, 1.0];
const CLUMP_SHADOW: [f32; 3] = [1.35, 1.0, 0.8];
const TURN_SHADOW: (f32, f32) = (0.62, 0.3);
const TURN_SHADOW_DROP: f32 = 0.45;
const STRAND_DEPTH: f32 = 0.4;

/// Le fond d'une laine en mèches pleines, plus sombre que les mèches (les
/// creux entre elles) : rien sur le dos, où les mèches partent, de plus en
/// plus sombre en descendant le flanc.
fn strand_depth(sheet: &mut Sheet, shape: &[Vec2]) -> Paint {
    let (top, bottom) = shape
        .iter()
        .fold((f32::MAX, f32::MIN), |(top, bottom), point| {
            (top.min(point.y), bottom.max(point.y))
        });
    depth_over(sheet, shape, (top, bottom))
}

/// La même ombre, sur la hauteur de toute une toison (`top` à `bottom`) dont
/// la forme n'est qu'une part : coupée en deux, elle ne fait pas de raie.
fn depth_over(sheet: &mut Sheet, shape: &[Vec2], (top, bottom): (f32, f32)) -> Paint {
    let x = shape.first().map_or(0.0, |point| point.x);
    sheet.gradient(
        Spread::Along(Vec2::new(x, top), Vec2::new(x, bottom)),
        &[
            (0.0, DARK, 0.0),
            (0.25, DARK, STRAND_DEPTH),
            (1.0, DARK, STRAND_DEPTH),
        ],
    )
}

/// Ce point est-il dans ce contour, ou à moins de `margin` de son bord ?
fn covers(outline: &[Vec2], point: Vec2, margin: f32) -> bool {
    if inside(outline, point) {
        return true;
    }
    (0..outline.len()).any(|index| {
        let (a, b) = (outline[index], outline[(index + 1) % outline.len()]);
        let along = b - a;
        let span = along.dot(along);
        let k = if span > 1e-12 {
            ((point - a).dot(along) / span).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (a + along * k - point).length() < margin
    })
}

/// Les morceaux d'un trait dont les points sont gardés.
fn runs_within(line: &[Vec2], keep: &dyn Fn(Vec2) -> bool) -> Vec<Vec<Vec2>> {
    let mut runs = Vec::new();
    let mut run = Vec::new();
    for &point in line {
        if keep(point) {
            run.push(point);
        } else if !run.is_empty() {
            runs.push(std::mem::take(&mut run));
        }
    }
    if !run.is_empty() {
        runs.push(run);
    }
    runs.retain(|run| run.len() > 1);
    runs
}

/// Un contour coupé à cette hauteur, avec des points serrés (au pas `step`)
/// le long de la coupe : la courbe lisse qui passe par ses points y reste
/// droite, au lieu de bomber au-delà de la coupe.
fn flat_cut(outline: Vec<Vec2>, level: f32, step: f32) -> Vec<Vec2> {
    let on = |point: Vec2| (point.y - level).abs() < 1e-3;
    let count = outline.len();
    let mut out = Vec::with_capacity(count);
    for index in 0..count {
        let (a, b) = (outline[index], outline[(index + 1) % count]);
        out.push(a);
        if on(a) && on(b) {
            let pieces = ((b - a).length() / step).floor() as usize;
            for k in 1..pieces {
                out.push(a.lerp(b, k as f32 / pieces as f32));
            }
        }
    }
    out
}

/// Le matelas de sous-laine d'une forme, sous les mèches qui pendent : une
/// laine courte et frisée, en touffes rondes (le bout des bases des mèches,
/// vues de face, serrées) ; puis l'ombre de la profondeur, sur la hauteur de
/// toute la toison dont la forme est une part (`whole`), s'il y a lieu.
fn draw_mat(
    sheet: &mut Sheet,
    (shape, whole): (&[Vec2], Option<&[Vec2]>),
    keep: Keep,
    (wool, lock): ([u8; 3], Lock),
) {
    tufts_of_curls(sheet, shape, lock.width, wool, &keep);
    if shape.len() > 2 {
        let depth = match whole {
            Some(whole) => {
                let span = whole
                    .iter()
                    .fold((f32::MAX, f32::MIN), |(top, bottom), point| {
                        (top.min(point.y), bottom.max(point.y))
                    });
                depth_over(sheet, shape, span)
            }
            None => strand_depth(sheet, shape),
        };
        sheet.veiled(shape, Vec2::ZERO, depth, 1.0);
    }
}

/// Les mèches pleines d'une laine longue : d'abord les bases vues de côté,
/// puis rangée par rangée, celles du bas d'abord, pour chaque rangée ses
/// mèches, puis l'ombre de leurs bords et la lumière de leurs crêtes (une
/// rangée plus haute les recouvre ensuite).
fn draw_strands(
    sheet: &mut Sheet,
    rows: &[Vec<Strand>],
    keep: Keep,
    (wool, lock, unit): ([u8; 3], Lock, f32),
    trim: &dyn Fn(Vec<Vec2>) -> Vec<Vec2>,
) {
    let cut = |lines: Vec<Vec<Vec2>>, width: f32| match keep {
        Keep::All => lines,
        Keep::Above(level) => cut_at(&lines, level, 0.5 * width).0,
        Keep::Below(level) => cut_at(&lines, level, 0.5 * width).1,
    };
    let (shadow_width, turn_width) = (EDGE_WIDTH * lock.width, TURN_WIDTH * lock.width);
    let crest_width = CREST.0 * lock.width;
    // Un arc est gardé si le point le plus bas de sa boucle l'est.
    let kept = |arc: &[Vec2; 3]| match keep {
        Keep::All => true,
        Keep::Above(level) => arc[1].y < level,
        Keep::Below(level) => arc[1].y >= level,
    };
    let flat = 0.1 * lock.width;
    let clipped = |outline: &[Vec2]| match keep {
        Keep::All => outline.to_vec(),
        Keep::Above(level) => flat_cut(
            clip(outline, Vec2::new(0.0, level), Vec2::new(0.0, 1.0)),
            level,
            flat,
        ),
        Keep::Below(level) => {
            let level = level - FRINGE_OVERLAP * unit;
            flat_cut(
                clip(outline, Vec2::new(0.0, level), Vec2::new(0.0, -1.0)),
                level,
                flat,
            )
        }
    };
    // Les bases vues de côté, sous toutes les mèches : leur laine, l'ombre de
    // leurs bords, leurs frisures.
    let (mut base_edges, mut base_turns) = (Vec::new(), Vec::new());
    for strand in rows.iter().flatten() {
        if strand.base.is_empty() {
            continue;
        }
        let fill = trim(clipped(&strand.base));
        if fill.len() > 2 {
            sheet.lock(fill);
            base_edges.extend(strand.base_edges.iter().cloned());
            base_turns.extend(strand.base_turns.iter().copied().filter(kept));
        }
    }
    sheet.strokes(
        cut(base_edges, shadow_width),
        shade(wool, STRAND_SHADOW.0),
        shadow_width,
        STRAND_SHADOW.1,
    );
    let base_shadows: Vec<[Vec2; 3]> = base_turns
        .iter()
        .map(|&[from, control, to]| {
            let down = (control - (from + to) * 0.5) * TURN_SHADOW_DROP;
            [from + down, control + down, to + down]
        })
        .collect();
    sheet.arcs(
        base_shadows,
        shade(wool, TURN_SHADOW.0),
        0.7 * turn_width,
        TURN_SHADOW.1,
    );
    sheet.arcs(base_turns, LIGHT, turn_width, STRAND_LIGHT);
    for row in rows {
        let mut edges = Vec::new();
        let mut crests = Vec::new();
        // Les tours, rangés par la clarté de leur touffe.
        let mut turns: [Vec<[Vec2; 3]>; 3] = Default::default();
        for strand in row {
            let whole = clipped(&strand.outline);
            let fill = trim(whole.clone());
            if fill.len() > 2 {
                let level = clump_level(strand.clump);
                if fill == whole {
                    edges.extend(strand.edges.iter().cloned());
                    crests.push(strand.crest.clone());
                    turns[level].extend(strand.turns.iter().copied().filter(kept));
                } else {
                    // Une mèche rognée : ses traits s'arrêtent avec elle.
                    let on = |point: Vec2| covers(&fill, point, 0.05 * lock.width);
                    for edge in &strand.edges {
                        edges.extend(runs_within(edge, &on));
                    }
                    crests.extend(runs_within(&strand.crest, &on));
                    turns[level].extend(
                        strand
                            .turns
                            .iter()
                            .copied()
                            .filter(kept)
                            .filter(|arc| arc.iter().all(|&point| on(point))),
                    );
                }
                sheet.lock(fill);
            }
        }
        let shade_ink = shade(wool, STRAND_SHADOW.0);
        sheet.strokes(
            cut(edges, shadow_width),
            shade_ink,
            shadow_width,
            STRAND_SHADOW.1,
        );
        sheet.strokes(cut(crests, crest_width), LIGHT, crest_width, CREST.1);
        // Chaque tour : son ombre, juste sous lui, puis sa lumière, plus ou
        // moins vives selon la touffe.
        let (low, high) = (shade(wool, TURN_SHADOW.0), LIGHT);
        for (level, turns) in turns.into_iter().enumerate() {
            let below: Vec<[Vec2; 3]> = turns
                .iter()
                .map(|&[from, control, to]| {
                    let down = (control - (from + to) * 0.5) * TURN_SHADOW_DROP;
                    [from + down, control + down, to + down]
                })
                .collect();
            sheet.arcs(
                below,
                low,
                0.7 * turn_width,
                TURN_SHADOW.1 * CLUMP_SHADOW[level],
            );
            sheet.arcs(turns, high, turn_width, STRAND_LIGHT * CLUMP_LIGHT[level]);
        }
    }
}

/// Une laine courte et frisée : des touffes rondes serrées (une par base de
/// mèche, au pas de leur largeur), chacune claire en haut, ombrée en bas, et
/// semée de petites boucles. Leur trait, en part de la largeur d'une mèche ;
/// l'opacité de la lumière du haut, de l'ombre du bas, et des boucles.
const TUFT: (f32, f32, f32, f32) = (0.12, 0.5, 0.4, 0.45);

fn tufts_of_curls(sheet: &mut Sheet, region: &[Vec2], width: f32, wool: [u8; 3], keep: &Keep) {
    if region.len() < 3 {
        return;
    }
    let (low, high) = region.iter().fold(
        (Vec2::new(f32::MAX, f32::MAX), Vec2::new(f32::MIN, f32::MIN)),
        |(low, high), point| {
            (
                Vec2::new(low.x.min(point.x), low.y.min(point.y)),
                Vec2::new(high.x.max(point.x), high.y.max(point.y)),
            )
        },
    );
    let kept = |point: Vec2| match keep {
        Keep::All => true,
        Keep::Above(level) => point.y < *level,
        Keep::Below(level) => point.y >= *level,
    };
    let mut rng = crate::math::Rng::new(0x746f_7566);
    let radius = 0.5 * width;
    let (mut lit, mut shadowed, mut curls) = (Vec::new(), Vec::new(), Vec::new());
    let step = 0.9 * width;
    let mut y = low.y + 0.5 * step;
    let mut row = 0;
    while y < high.y {
        let mut x = low.x + if row % 2 == 1 { 0.5 * step } else { 0.0 };
        while x < high.x {
            let at = Vec2::new(
                x + rng.range(-0.25, 0.25) * step,
                y + rng.range(-0.25, 0.25) * step,
            );
            if inside(region, at) && kept(at) {
                let r = radius * rng.range(0.8, 1.15);
                let tilt = rng.range(-0.4, 0.4);
                let (along, side) = (
                    Vec2::new(tilt.sin(), -tilt.cos()),
                    Vec2::new(tilt.cos(), tilt.sin()),
                );
                // La lumière du haut et l'ombre du bas, deux croissants.
                lit.push([at + side * r, at + along * (1.2 * r), at - side * r]);
                shadowed.push([at - side * r, at - along * (1.2 * r), at + side * r]);
                for _ in 0..3 {
                    let place = at + Vec2::new(rng.range(-0.5, 0.5), rng.range(-0.5, 0.5)) * r;
                    let angle = rng.range(0.0, std::f32::consts::TAU);
                    let turn = Vec2::new(angle.cos(), angle.sin());
                    let across = Vec2::new(-turn.y, turn.x) * (0.35 * r);
                    curls.push([place + across, place + turn * (0.5 * r), place - across]);
                }
            }
            x += step;
        }
        y += 0.87 * step;
        row += 1;
    }
    let line = TUFT.0 * width;
    sheet.arcs(shadowed, shade(wool, TURN_SHADOW.0), 1.4 * line, TUFT.2);
    sheet.arcs(lit, LIGHT, 1.4 * line, TUFT.1);
    sheet.arcs(curls, LIGHT, line, TUFT.3);
}

/// Les boucles d'un masque bouclé : de petits arcs plus clairs que le poil,
/// tournés au hasard, sur une grille un peu dérangée qui couvre `region`
/// (rien si `size` est nul).
fn face_curls(sheet: &mut Sheet, region: &[Vec2], size: f32, hair: [u8; 3], seed: u64) {
    if size <= 0.0 || region.len() < 3 {
        return;
    }
    let (low, high) = region.iter().fold(
        (Vec2::new(f32::MAX, f32::MAX), Vec2::new(f32::MIN, f32::MIN)),
        |(low, high), point| {
            (
                Vec2::new(low.x.min(point.x), low.y.min(point.y)),
                Vec2::new(high.x.max(point.x), high.y.max(point.y)),
            )
        },
    );
    let mut rng = crate::math::Rng::new(seed);
    let step = CURL_STEP * size;
    let radius = 0.5 * size;
    let mut arcs = Vec::new();
    let mut y = low.y + 0.5 * step;
    while y < high.y {
        let mut x = low.x + 0.5 * step;
        while x < high.x {
            let at = Vec2::new(
                x + rng.range(-0.35, 0.35) * step,
                y + rng.range(-0.35, 0.35) * step,
            );
            let angle = rng.range(0.0, std::f32::consts::TAU);
            if inside(region, at) {
                let along = Vec2::new(angle.cos(), angle.sin());
                let side = Vec2::new(-along.y, along.x) * radius;
                arcs.push([at + side, at + along * (1.3 * radius), at - side]);
            }
            x += step;
        }
        y += step;
    }
    let sheen = std::array::from_fn(|k| {
        (f32::from(hair[k]) + (255.0 - f32::from(hair[k])) * CURL_SHEEN.0).round() as u8
    });
    sheet.arcs(arcs, sheen, CURL_WIDTH * size, CURL_SHEEN.1);
}

/// Les boucles du masque : leur pas, en tailles de boucle ; la largeur de
/// leur trait ; leur reflet (la part de blanc mêlée au poil) et son opacité.
const CURL_STEP: f32 = 1.1;
const CURL_WIDTH: f32 = 0.16;
const CURL_SHEEN: (f32, f32) = (0.32, 0.5);

/// Le diamètre des fibres longues d'une laine longue dont on ne connaît pas
/// la fibre (µm) : celui du Nez noir du Valais adulte.
const LONG_WOOL_FIBRE: f32 = 36.0;

/// La largeur de poitrine, en part de sa profondeur : de 0,54 à 0,66, 0,60
/// en moyenne, sur quatorze races ou troupeaux mesurés en Turquie (FAO,
/// *Sheep and goats in Turkey*, chap. 5). En travers, le tronc est à peu
/// près un stade de cette largeur : chez le Karakul (29,7 cm sur 17,2), son
/// tour mesuré (82,8 cm) ne dépasse que de 5 % celui d'un tel stade.
const CHEST_WIDTH: f32 = 0.6;

/// La longueur des mèches du toupet, en part de la hauteur de la laine de
/// la tête.
const TOPKNOT_LOCK: f32 = 0.24;

/// Les mèches du toupet d'une laine longue, posées dans la laine de la tête
/// (`hood`, lissée) : plus fines et plus courtes que celles du corps ;
/// aucune ne pend devant l'œil, qui reste dans le noir.
fn topknot_strands(body: &Body, hood: &[Vec2], unit: f32) -> (Lock, Vec<Vec<Strand>>) {
    let (top, bottom) = hood
        .iter()
        .fold((f32::MAX, f32::MIN), |(top, bottom), point| {
            (top.min(point.y), bottom.max(point.y))
        });
    let topknot = Lock {
        length: TOPKNOT_LOCK * (bottom - top),
        width: 1.2 * unit,
        wave: 2.5 * unit,
        sway: 0.3 * unit,
        curl: 0.5 * unit,
        bend: bending_length(body.fibre.unwrap_or(LONG_WOOL_FIBRE)),
        base: 0.0,
    };
    let eye = centroid(&body.eye_lids);
    let reach = body
        .eye_lids
        .iter()
        .map(|point| (*point - eye).length())
        .fold(0.0, f32::max);
    let clear = |root: Vec2| {
        (root.x - eye.x).abs() > reach + topknot.width
            || root.y > eye.y
            || root.y < eye.y - reach - 1.2 * topknot.length
    };
    let skin = Skin::new(skin_pieces(body));
    (
        topknot,
        strands(hood, topknot, &Ground::round(&skin, &clear), 0x746f_7570),
    )
}

/// Toute la peau du corps, morceau par morceau, en contours lisses : la
/// laine y pousse partout.
fn skin_pieces(body: &Body) -> Vec<Vec<Vec2>> {
    let mut pieces: Vec<Vec<Vec2>> = body
        .pieces()
        .into_iter()
        .map(|piece| smooth(piece, 8))
        .collect();
    for piece in [&body.forearm, &body.gaskin] {
        if piece.len() > 2 {
            pieces.push(smooth(piece, 8));
        }
    }
    if body.haunch.len() > 2 {
        pieces.push(body.haunch.clone());
    }
    pieces
}

/// Des mèches déplacées de `by` (celles d'une patte dessinée de l'autre
/// côté, décalée).
fn moved_strands(rows: &[Vec<Strand>], by: Vec2) -> Vec<Vec<Strand>> {
    let shift = |points: &[Vec2]| {
        points
            .iter()
            .map(|&point| point + by)
            .collect::<Vec<Vec2>>()
    };
    rows.iter()
        .map(|row| {
            row.iter()
                .map(|strand| Strand {
                    outline: shift(&strand.outline),
                    edges: [shift(&strand.edges[0]), shift(&strand.edges[1])],
                    crest: shift(&strand.crest),
                    turns: strand
                        .turns
                        .iter()
                        .map(|turn| turn.map(|point| point + by))
                        .collect(),
                    clump: strand.clump,
                    base: shift(&strand.base),
                    base_edges: [shift(&strand.base_edges[0]), shift(&strand.base_edges[1])],
                    base_turns: strand
                        .base_turns
                        .iter()
                        .map(|turn| turn.map(|point| point + by))
                        .collect(),
                })
                .collect()
        })
        .collect()
}

/// La clarté d'une touffe de mèches (de -1, sombre, à 1, claire), en trois
/// niveaux : sombre, moyenne, claire.
fn clump_level(clump: f32) -> usize {
    if clump < -CLUMP_SPLIT {
        0
    } else if clump > CLUMP_SPLIT {
        2
    } else {
        1
    }
}

/// Des traits fins d'une même encre, d'une même force (voir
/// [`Mark::Hatch`]) : une part du relief d'un morceau de laine.
struct Hatching {
    lines: Vec<Vec<Vec2>>,
    color: [u8; 3],
    width: f32,
    hides: f32,
}

impl Hatching {
    /// Ce qui est au-dessus de la ligne horizontale de hauteur `level`,
    /// puis ce qui est dessous (voir [`cut_at`]). Le dessus s'arrête à une
    /// demi-largeur de la ligne : son bout arrondi la touche sans la passer,
    /// et ne double pas le trait de dessous, qui en part.
    fn cut(self, level: f32) -> (Self, Self) {
        let (above, below) = cut_at(&self.lines, level, 0.5 * self.width);
        let with = |lines| Self {
            lines,
            color: self.color,
            width: self.width,
            hides: self.hides,
        };
        (with(above), with(below))
    }
}

/// Des traits coupés par la ligne horizontale de hauteur `level` : leurs
/// morceaux du dessus, raccourcis de `trim` là où ils la touchent, puis ceux
/// du dessous, qui partent de la ligne même.
fn cut_at(lines: &[Vec<Vec2>], level: f32, trim: f32) -> (Vec<Vec<Vec2>>, Vec<Vec<Vec2>>) {
    let mut above = Vec::new();
    let mut below = Vec::new();
    let mut keep = |run: Vec<Vec2>, low: bool, (first, last): (bool, bool)| {
        let run = if low {
            run
        } else {
            let end = |cut: bool| if cut { trim } else { 0.0 };
            shortened(run, end(first), end(last))
        };
        if run.len() > 1 {
            if low { &mut below } else { &mut above }.push(run);
        }
    };
    for line in lines {
        let Some(&start) = line.first() else {
            continue;
        };
        let mut low = start.y > level;
        let mut run = vec![start];
        let mut from_cut = false;
        for pair in line.windows(2) {
            let (from, to) = (pair[0], pair[1]);
            if (to.y > level) != low {
                let crossing = from.lerp(to, (level - from.y) / (to.y - from.y));
                run.push(crossing);
                keep(
                    std::mem::replace(&mut run, vec![crossing]),
                    low,
                    (from_cut, true),
                );
                from_cut = true;
                low = !low;
            }
            run.push(to);
        }
        keep(run, low, (from_cut, false));
    }
    (above, below)
}

/// Un trait raccourci de `start` à son début et de `end` à sa fin (vide
/// s'il n'y suffit pas).
fn shortened(mut line: Vec<Vec2>, start: f32, end: f32) -> Vec<Vec2> {
    // Ce qui reste d'un trait sans sa longueur `length`, prise au début.
    let cut_off = |line: Vec<Vec2>, length: f32| -> Vec<Vec2> {
        let mut left = length;
        for index in 1..line.len() {
            let step = (line[index] - line[index - 1]).length();
            if step > 0.0 && step >= left {
                let mut rest = vec![line[index - 1].lerp(line[index], left / step)];
                rest.extend_from_slice(&line[index..]);
                return rest;
            }
            left -= step;
        }
        Vec::new()
    };
    if end > 0.0 {
        line.reverse();
        line = cut_off(line, end);
        line.reverse();
    }
    if start > 0.0 {
        line = cut_off(line, start);
    }
    line
}

/// Un trait doux du modelé de la tête : sa ligne, sa couleur, sa largeur et
/// ce qu'il cache en son milieu.
struct Touch {
    line: Vec<Vec2>,
    color: [u8; 3],
    width: f32,
    hides: f32,
}

/// Les traits du modelé de la tête : la crête faciale (sa lumière, l'ombre
/// juste dessous), le bord de devant du masséter, l'orbite (ses rebords en
/// lumière, l'ombre du creux entre eux et l'œil), le sillon du coin de l'œil
/// à la fosse larmière, le chanfrein qui prend la lumière, le pli au coin de
/// la bouche, le bord du bas de la mandibule.
fn head_touches(body: &Body, frame: HeadFrame) -> Vec<Touch> {
    let length = frame.length;
    let mut touches = Vec::new();
    let mut add = |line: Vec<Vec2>, color: [u8; 3], width: f32, hides: f32| {
        touches.push(Touch {
            line,
            color,
            width: width * length,
            hides,
        });
    };
    let crest = open_curve(&body.crest, 6);
    add(crest.clone(), LIGHT, 0.06, 0.8 * RIDGE_LIGHT);
    add(
        moved(&crest, frame.under * (0.045 * length)),
        DARK,
        0.075,
        0.7 * RIDGE_SHADOW,
    );
    if body.masseter.len() > 2 {
        let border = moved(&body.masseter[..3], frame.along * (0.02 * length));
        add(open_curve(&border, 6), DARK, 0.085, 0.6 * RIDGE_SHADOW);
    }
    let rim = smooth(&body.orbit, 6);
    let eye = body.eye;
    let arc = |from: usize, to: usize, toward_eye: f32| -> Vec<Vec2> {
        (from..=to)
            .map(|index| {
                let point = rim[index % rim.len()];
                point + (eye - point) * toward_eye
            })
            .collect()
    };
    add(arc(1, 11, -0.06), LIGHT, 0.04, RIDGE_LIGHT);
    add(arc(1, 10, 0.45), DARK, 0.035, 0.9 * HOLLOW);
    add(arc(13, 23, 0.0), LIGHT, 0.035, 0.7 * RIDGE_LIGHT);
    add(arc(13, 23, 0.4), DARK, 0.03, 0.6 * HOLLOW);
    if let Some(&corner) = body.eye_lids.first() {
        let bend = corner.lerp(body.lacrimal, 0.55) + frame.under * (0.006 * length);
        add(
            open_curve(&[corner, bend, body.lacrimal], 6),
            DARK,
            0.022,
            0.55 * HOLLOW,
        );
    }
    if body.upper_head.len() > 9 {
        let ridge = moved(&body.upper_head[5..=9], frame.under * (0.035 * length));
        add(open_curve(&ridge, 6), LIGHT, 0.05, 0.9 * BASE_LIGHT);
    }
    let corner = body.mouth[1];
    let fold = [
        corner + frame.along * (0.004 * length),
        corner - frame.along * (0.035 * length) + frame.under * (0.018 * length),
    ];
    add(open_curve(&fold, 1), DARK, 0.014, 0.18);
    if body.jaw.len() > 8 {
        let ventral = moved(&body.jaw[3..=8], -frame.under * (0.03 * length));
        add(open_curve(&ventral, 6), DARK, 0.06, 0.6 * RIDGE_SHADOW);
    }
    touches
}

/// Une ligne coupée en morceaux selon qu'ils tombent sur la mâchoire ou sur
/// le haut de la tête. Un morceau de la mâchoire va jusqu'au point d'après
/// son bord : ce qui dépasse est sous le haut de la tête, dessiné par-dessus.
/// Un morceau du haut de la tête s'arrête à `gap` du bord : son bout arrondi
/// y arrive tout juste. Les deux se raccordent sans se superposer.
fn split_by_jaw(points: &[Vec2], jaw: &[Vec2], gap: f32) -> (Vec<Vec<Vec2>>, Vec<Vec<Vec2>>) {
    let flags: Vec<bool> = points.iter().map(|&point| inside(jaw, point)).collect();
    let (mut on_jaw, mut on_upper) = (Vec::new(), Vec::new());
    let mut start = 0;
    while start < points.len() {
        let flag = flags[start];
        let mut end = start;
        while end + 1 < points.len() && flags[end + 1] == flag {
            end += 1;
        }
        if flag {
            let (from, to) = (start.saturating_sub(1), (end + 1).min(points.len() - 1));
            if to > from {
                on_jaw.push(points[from..=to].to_vec());
            }
        } else {
            let mut run: Vec<Vec2> = points[start..=end].to_vec();
            if start > 0 {
                let edge = points[start - 1].lerp(points[start], 0.5);
                run.retain(|&point| (point - edge).length() >= gap);
            }
            if end + 1 < points.len() {
                let edge = points[end].lerp(points[end + 1], 0.5);
                run.retain(|&point| (point - edge).length() >= gap);
            }
            if run.len() > 1 {
                on_upper.push(run);
            }
        }
        start = end + 1;
    }
    (on_jaw, on_upper)
}

/// Les traits du modelé de la tête qui tombent sur l'un de ses morceaux (la
/// mâchoire si `on_jaw`, sinon le haut de la tête), en bandes douces gardées
/// dans le contour de la tête entière.
fn draw_touches(sheet: &mut Sheet, touches: &[Touch], head: &[Vec2], jaw: &[Vec2], on_jaw: bool) {
    for touch in touches {
        let each = 1.0 - (1.0 - touch.hides.clamp(0.0, 0.99)).powf(1.0 / SOFT as f32);
        for step in 0..SOFT {
            let width = touch.width * (1.0 - step as f32 / SOFT as f32);
            let kept = within(&[(touch.line.clone(), 1.0)], head, 0.5 * width, |_| 1.0);
            let mut lines = Vec::new();
            for piece in kept.into_iter().flatten() {
                let (lower, upper) = split_by_jaw(&piece, jaw, 0.5 * width);
                lines.extend(if on_jaw { lower } else { upper });
            }
            sheet.hatch(lines, Vec2::ZERO, touch.color, width, each);
        }
    }
}

/// Le modelé d'un morceau de la tête : la lumière d'en haut, le bombé du
/// masséter, la fosse larmière (sur le haut de la tête), puis les traits
/// doux qui tombent sur lui.
fn head_piece_shading(
    sheet: &mut Sheet,
    body: &Body,
    (frame, light): (HeadFrame, HeadLight),
    touches: &[Touch],
    on_jaw: bool,
) {
    let none = Vec2::ZERO;
    let length = frame.length;
    let (head, jaw) = (smooth(&body.head, 8), smooth(&body.jaw, 8));
    let shape = if on_jaw {
        jaw.clone()
    } else {
        smooth(&body.upper_head, 8)
    };
    sheet.shape(&shape, none, light.base);
    glow(
        sheet,
        &shape,
        none,
        (
            centroid(&body.masseter) - frame.under * (0.04 * length),
            0.13 * length,
        ),
        (LIGHT, CHEEK_LIGHT),
    );
    if !on_jaw {
        glow(
            sheet,
            &shape,
            none,
            (body.lacrimal, 0.05 * length),
            (DARK, HOLLOW),
        );
    }
    draw_touches(sheet, touches, &head, &jaw, on_jaw);
}

/// Le reflet du nez nu, et l'aile du naseau au-dessus de sa fente.
fn nose_shading(sheet: &mut Sheet, body: &Body, frame: HeadFrame) {
    let none = Vec2::ZERO;
    let length = frame.length;
    let shape = smooth(&body.nose, 8);
    if body.nose.len() > 2 {
        let middle = centroid(&body.nose);
        let sheen: Vec<Vec2> = body.nose[..3]
            .iter()
            .map(|&point| point.lerp(middle, 0.3))
            .collect();
        soft_line(
            sheet,
            &open_curve(&sheen, 6),
            &shape,
            none,
            (LIGHT, 0.018 * length, 0.16),
        );
    }
    let wing = moved(&body.nostril_slit, -frame.under * (0.012 * length));
    soft_line(
        sheet,
        &open_curve(&wing, 4),
        &shape,
        none,
        (LIGHT, 0.012 * length, 0.12),
    );
}

/// Le modelé d'un morceau de patte : un dégradé en travers de son axe (de
/// `top` à `bottom`), sur toute sa forme. Le devant tourne un peu dans
/// l'ombre, puis vient le reflet ; le derrière s'assombrit jusqu'au bord.
/// Sur le canon (`groove`), un sillon entre l'os et les tendons.
fn leg_shading(
    sheet: &mut Sheet,
    shape: &[Vec2],
    (top, bottom, half): (Vec2, Vec2, f32),
    by: Vec2,
    (strength, groove): (f32, bool),
) {
    let down = (bottom - top).normalize_or_zero();
    let ahead = Vec2::new(down.y, -down.x);
    let middle = top.lerp(bottom, 0.5) + by;
    let mut stops = vec![
        (0.0, DARK, 0.07 * strength),
        (0.15, DARK, 0.0),
        (0.15, LIGHT, 0.0),
        (0.3, LIGHT, 0.1 * strength),
        (0.48, LIGHT, 0.0),
        (0.48, DARK, 0.0),
    ];
    if groove {
        stops.extend([
            (0.56, DARK, 0.0),
            (0.6, DARK, 0.07 * strength),
            (0.64, DARK, 0.0),
        ]);
    }
    stops.extend([
        (0.7, DARK, 0.0),
        (0.86, DARK, 0.08 * strength),
        (1.0, DARK, 0.14 * strength),
    ]);
    let paint = sheet.gradient(
        Spread::Along(middle + ahead * half, middle - ahead * half),
        &stops,
    );
    sheet.shape(shape, by, paint);
}

/// Le devant de la patte à ce point de sa ligne du milieu, en longueur de
/// sa demi-épaisseur.
fn front_at(middle: &[(Vec2, f32)], index: usize) -> Vec2 {
    along_leg(middle, 1.0)[index] - middle[index].0
}

/// Un onglon : le bourrelet où le poil rejoint la corne, un reflet sur la
/// paroi, l'ombre de la sole.
fn hoof_shading(sheet: &mut Sheet, hoof: &[Vec2; 4], by: Vec2, hair: [u8; 3], strength: f32) {
    let [tip, heel, heel_top, coronet] = *hoof;
    let size = (tip - heel).length();
    let middle = centroid(hoof);
    let inward = |point: Vec2, part: f32| point.lerp(middle, part);
    let shape = hoof.to_vec();
    let lines = [
        (
            vec![inward(heel_top, 0.12), inward(coronet, 0.12)],
            hair,
            0.09,
            0.4,
        ),
        (
            vec![
                inward(coronet.lerp(heel_top, 0.3), 0.22),
                inward(tip.lerp(heel, 0.25), 0.3),
            ],
            LIGHT,
            0.14,
            0.1,
        ),
        (vec![inward(tip, 0.1), inward(heel, 0.1)], DARK, 0.07, 0.22),
    ];
    for (line, color, width, hides) in lines {
        soft_line(
            sheet,
            &open_curve(&line, 6),
            &shape,
            by,
            (color, width * size, hides * strength),
        );
    }
}

/// Les noms des calques d'une patte et de son bas.
const LEGS: [(&str, &str); 4] = [
    ("leg-back-far", "leg-back-far-lower"),
    ("leg-front-far", "leg-front-far-lower"),
    ("leg-back-near", "leg-back-near-lower"),
    ("leg-front-near", "leg-front-near-lower"),
];

/// Le dessin en calques d'un animal debout, au format SVG.
#[must_use]
pub fn drawing(stance: &Stance, measures: &Measures, body: &Body, coat: &Coat) -> String {
    let unit = measures.chest_depth / REFERENCE_DEPTH;
    // Le bord de la laine, avec les pointes de ses mèches : plus grandes et
    // plus pointues sur une laine longue.
    let long = longness(body.staple, unit);
    let tufts = |outline: &[Vec2], unit: f32| tipped(outline, unit, long);
    let far = FAR_SIDE * measures.chest_depth;
    let (fore, hind) = (&stance.fore, &stance.hind);
    let hair = Paint::Flat(coat.hair);
    let none = Vec2::ZERO;
    let mut sheet = Sheet::default();

    // La laine de la cuisse suit la cuisse : ce qui reste avec le tronc, ce
    // qui tourne avec la jambe.
    // (coupée un peu plus bas que la peau, qui ne dépasse pas à leur bord).
    let thigh_wool = body.wool.get(1).map(|piece| {
        split_thigh(
            &tufts(&smooth(piece, 6), unit),
            Vec2::new(hind.stifle.x, hind.stifle.y + 1.5 * unit),
            unit,
        )
    });
    // Le relief fin de la toison : les fentes entre ses mèches et les creux
    // entre leurs colonnes, posés une fois sur l'animal au repos. Chaque
    // morceau de laine en garde ce qui tombe sur lui (`weight` : ce qu'il en
    // laisse voir en chaque point ; `light` : ce qu'il reste de sa lumière).
    let locks = Locks::new(body, unit);
    let relief_of = |shape: &[Vec2], light: f32, weight: &dyn Fn(Vec2) -> f32| {
        let mut relief = Vec::new();
        let Some(locks) = &locks else {
            return relief;
        };
        let inks: [(&[Line], f32, f32, [f32; 3]); 2] = [
            (&locks.valleys, VALLEY_INK, VALLEY_WIDTH, VALLEY_HIDES),
            (&locks.partings, PARTING_INK, PARTING_WIDTH, PARTING_HIDES),
        ];
        for (lines, ink, width, hides) in inks {
            let kept = within(lines, shape, 0.6 * width * unit, weight);
            for (lines, hides) in kept.into_iter().zip(hides) {
                relief.push(Hatching {
                    lines,
                    color: shade(coat.wool, ink * light),
                    width: width * unit,
                    hides,
                });
            }
        }
        relief
    };
    let relief =
        |sheet: &mut Sheet, shape: &[Vec2], by: Vec2, light: f32, weight: &dyn Fn(Vec2) -> f32| {
            for hatching in relief_of(shape, light, weight) {
                sheet.hatching(hatching, by);
            }
        };
    let whole = |_: Vec2| 1.0;
    // La frange : la laine du tronc qui pend sous la ligne la plus basse de
    // sa peau, sous le ventre et le poitrail. Elle se balance (`sway-2`) :
    // elle traîne quand il court, suit la secousse quand il s'ébroue,
    // penche dans le vent ; le moteur la cisaille autour de cette ligne, qui
    // ne bouge pas. Le reste du tronc, dessiné par-dessus, s'arrête là.
    let skin_low = smooth(&body.trunk, 8)
        .iter()
        .fold(f32::MIN, |low, point| low.max(point.y));
    let fringe = body
        .wool
        .get(3)
        .filter(|wool| {
            smooth(wool, 8)
                .iter()
                .any(|point| point.y > skin_low + FRINGE_LEAST * unit)
        })
        .map(|_| skin_low);
    // Le relief du tronc, coupé à la même ligne : ce qui pend avec la
    // frange, ce qui reste au tronc. Vers le devant du tronc il s'efface
    // comme lui (voir plus bas).
    let (trunk_relief, fringe_relief) = match body.wool.get(3) {
        Some(wool) => {
            let trunk = smooth(wool, 8);
            let fade = 1.4 * FADE * measures.chest_depth;
            let toward_front = |point: Vec2| behind_the_front(&trunk, wool.len(), point, fade);
            let relief = relief_of(&trunk, 1.0, &toward_front);
            match fringe {
                Some(level) => relief.into_iter().map(|part| part.cut(level)).unzip(),
                None => (relief, Vec::new()),
            }
        }
        None => (Vec::new(), Vec::new()),
    };
    // Une laine longue est faite de mèches pleines (voir
    // `template::strands`) : sur le tronc et l'encolure, elles prennent la
    // place des traits du relief. Le tronc en porte jusqu'à son bord de
    // devant : celles de l'épaule pendent par-dessus la naissance de
    // l'encolure, comme sur un vrai mouton (et non plus une estompe).
    let lock = Lock::of(body.staple, body.fibre.unwrap_or(LONG_WOOL_FIBRE), unit);
    let filled = long > 0.5;
    // La laine pousse sur tout le corps : les racines d'un morceau de laine
    // sont partout où il y a de la peau sous son matelas.
    let whole_skin = Skin::new(skin_pieces(body));
    // Sa longueur change sur le flanc, quand on l'a mesuré : chaque mèche a
    // celle de l'endroit de sa racine (au-delà du flanc, celle de son bord le
    // plus proche : l'épaule pour l'encolure, la cuisse pour la croupe).
    let flank = bounds(&body.trunk);
    let fleece_length = |point: Vec2| {
        body.regions
            .map_or(1.0, |regions| regions.length_at(flank, point))
    };
    let longest = body.regions.map_or(1.0, |regions| regions.spread().0.1);
    let trunk_strands = match (filled, body.wool.get(3)) {
        (true, Some(wool)) => {
            let ground = Ground {
                across: 0.5 * CHEST_WIDTH * measures.chest_depth,
                ..Ground::round(&whole_skin, &|_| true).growing(&fleece_length, longest)
            };
            strands(&smooth(wool, 8), lock, &ground, 0x6d65_6368)
        }
        _ => Vec::new(),
    };
    let strand_inks = (coat.wool, lock, unit);
    // Ce qui garde, d'une forme, le haut de la frange (tout, s'il n'y en a
    // pas).
    let above_fringe = |shape: Vec<Vec2>| match fringe {
        Some(level) => clip(&shape, Vec2::new(0.0, level), Vec2::new(0.0, 1.0)),
        None => shape,
    };
    // Le demi-disque de chaque articulation : la demi-largeur du bas de la
    // patte à cet endroit.
    let half =
        |piece: &[Vec2], first: usize, second: usize| match (piece.get(first), piece.get(second)) {
            (Some(&a), Some(&b)) => 0.5 * (a - b).length(),
            _ => 0.0,
        };
    let carpus = half(
        &body.forearm,
        body.forearm.len() / 2 - 1,
        body.forearm.len() / 2,
    );
    let hock = 0.72 * half(&body.hind_leg, 0, body.hind_leg.len().saturating_sub(1));

    for (index, (upper, lower)) in LEGS.into_iter().enumerate() {
        let (front, near) = (index % 2 == 1, index >= 2);
        let by = match (near, front) {
            (true, _) => none,
            (false, true) => Vec2::new(-far, 0.0),
            (false, false) => Vec2::new(far, 0.0),
        };
        let lit = |color: [u8; 3]| if near { color } else { far_side(color) };
        let light = if near { 1.0 } else { 0.8 };
        let skin = Paint::Flat(lit(coat.hair));
        let fleece = if near {
            Paint::Wool
        } else {
            Paint::Flat(far_side(shade(coat.wool, 0.9)))
        };
        let horn = Paint::Flat(lit(coat.hoof));
        // Entre les pattes de derrière : ce qui pend sous le ventre, attaché
        // au corps, et qui se balance.
        if index == 2 {
            sheet.open("tail");
            sheet.curve(&body.tail, none, hair);
            if let Some(wool) = body.wool.first() {
                sheet.shape(&tufts(&smooth(wool, 8), unit), none, Paint::Wool);
            }
            sheet.close();
            let hung = body.scrotum.as_ref().or(body.udder.as_ref());
            if let Some(hung) = hung {
                sheet.open("sway-1");
                if body.udder.is_some() {
                    sheet.curve(hung, none, Paint::Flat(coat.skin));
                    if let Some(teat) = &body.teat {
                        sheet.curve(teat, none, Paint::Flat(shade(coat.skin, 0.92)));
                    }
                } else {
                    sheet.curve(hung, none, Paint::Flat(shade(coat.hair, 0.94)));
                }
                sheet.close();
                if let (Some(&a), Some(&b)) = (hung.first(), hung.last()) {
                    sheet.pivot("sway-1", (a + b) * 0.5);
                }
            }
        }
        sheet.open(upper);
        sheet.open(lower);
        let (shank, hoof, dewclaw) = if front {
            (&body.fore_shank, body.hooves[1], body.dewclaws[1])
        } else {
            (&body.hind_leg, body.hooves[0], body.dewclaws[0])
        };
        sheet.curve(shank, by, skin);
        // Le modelé du canon et des doigts : le reflet du devant, l'ombre de
        // derrière, le sillon entre l'os et les tendons, le boulet bombé.
        let (middle, cannon) = if front {
            (&body.fore_middle[4..], &body.fore_middle[5..=6])
        } else {
            (&body.hind_middle[..], &body.hind_middle[1..=2])
        };
        let shank_shape = smooth(shank, 8);
        if let (Some(&(top, half)), Some(&(bottom, _))) = (cannon.first(), cannon.last()) {
            leg_shading(
                &mut sheet,
                &shank_shape,
                (top, bottom, 1.1 * half),
                by,
                (light, true),
            );
        }
        let fetlock = middle.len().saturating_sub(3);
        if let Some(&(joint, half)) = middle.get(fetlock) {
            let ahead = front_at(middle, fetlock);
            glow(
                &mut sheet,
                &shank_shape,
                by,
                (
                    joint + ahead * 0.35 + Vec2::new(0.0, -0.25 * half),
                    0.55 * half,
                ),
                (LIGHT, 0.10 * light),
            );
            glow(
                &mut sheet,
                &shank_shape,
                by,
                (
                    joint - ahead * 0.45 + Vec2::new(0.0, 0.5 * half),
                    0.6 * half,
                ),
                (DARK, 0.10 * light),
            );
        }
        sheet.shape(&hoof, by, horn);
        hoof_shading(&mut sheet, &hoof, by, lit(coat.hair), light);
        sheet.disc(dewclaw + by, 0.55 * unit, horn);
        // La laine du bas de la patte, quand elle descend jusque-là.
        let shank_wool = &body.shank_wool[usize::from(!front)];
        if shank_wool.len() > 2 {
            sheet.shape(&tufts(&smooth(shank_wool, 8), unit), by, fleece);
        }
        sheet.close();
        // Le disque de laine autour du carpe ou du jarret, sous lequel le bas
        // de la patte tourne ; la tache du devant du genou ou de l'arrière du
        // jarret.
        let joint_wool = |sheet: &mut Sheet, joint: Vec2, toward: Vec2| {
            let radius = body.joint_wool[usize::from(!front)];
            if radius <= 0.0 {
                return;
            }
            let disc = ellipse(joint, (radius, radius), Vec2::new(1.0, 0.0), 28);
            sheet.shape(&tufts(&disc, unit), by, fleece);
            if let Some(spot) = coat.spots {
                // Une tache ovale, haute comme l'articulation (de 6 à 10 cm
                // sur la brebis du Nez noir), sur le bord de la patte.
                let patch = ellipse(
                    joint + toward * (0.78 * radius),
                    (0.36 * radius, 0.6 * radius),
                    Vec2::new(0.0, 1.0),
                    24,
                );
                let kept = convex_clip(&tufts(&patch, unit), &disc);
                sheet.shape(&kept, by, Paint::Flat(lit(spot)));
            }
        };
        if front {
            sheet.curve(&body.forearm, by, skin);
            sheet.disc(fore.carpus + by, carpus, skin);
            // L'avant-bras sous la laine, et le devant du carpe, osseux.
            let (elbow, carpal) = (body.fore_middle[0], body.fore_middle[4]);
            leg_shading(
                &mut sheet,
                &smooth(&body.forearm, 8),
                (elbow.0, carpal.0, 0.5 * (body.fore_middle[2].1 + carpal.1)),
                by,
                (light, false),
            );
            let ahead = front_at(&body.fore_middle, 4).normalize_or_zero();
            let knee = ellipse(fore.carpus, (carpus, carpus), Vec2::new(1.0, 0.0), 24);
            glow(
                &mut sheet,
                &knee,
                by,
                (fore.carpus + ahead * (0.35 * carpus), 0.6 * carpus),
                (LIGHT, 0.12 * light),
            );
            if let Some(sleeve) = body.wool.get(2) {
                let sleeve = smooth(sleeve, 8);
                sheet.shape(&tufts(&sleeve, unit), by, fleece);
                relief(&mut sheet, &sleeve, by, light, &whole);
            }
            joint_wool(&mut sheet, fore.carpus, ahead);
        } else {
            sheet.shape(&body.gaskin, by, skin);
            sheet.disc(hind.hock + by, hock, skin);
            // La jambe, la corde du jarret qui monte de la pointe du jarret
            // vers elle, le creux devant la corde ; la pointe du jarret.
            let up = hind.stifle - hind.hock;
            let width = body.hind_middle.get(1).map_or(unit, |knot| knot.1);
            leg_shading(
                &mut sheet,
                &body.gaskin,
                (
                    hind.stifle,
                    hind.hock,
                    0.5 * (stance.hock_point - hind.hock).length() + width,
                ),
                by,
                (light, false),
            );
            let tendon = [
                stance.hock_point.lerp(hind.hock, 0.25),
                stance.hock_point + up * 0.42,
            ];
            soft_line(
                &mut sheet,
                &open_curve(&tendon, 8),
                &body.gaskin,
                by,
                (LIGHT, 0.8 * width, 0.1 * light),
            );
            let hollow = hind.hock.lerp(stance.hock_point, 0.45) + up * 0.1;
            soft_line(
                &mut sheet,
                &open_curve(&[hollow, hollow + up * 0.25], 8),
                &body.gaskin,
                by,
                (DARK, 0.7 * width, 0.1 * light),
            );
            glow(
                &mut sheet,
                &body.gaskin,
                by,
                (stance.hock_point.lerp(hind.hock, 0.35), 0.5 * hock),
                (LIGHT, 0.12 * light),
            );
            if let Some((_, wool)) = &thigh_wool {
                sheet.shape(wool, by, fleece);
                if filled {
                    // Une laine longue : des mèches pleines, comme sur le
                    // tronc, qui tournent avec la jambe.
                    let shifted = moved(wool, by);
                    let rows = moved_strands(
                        &strands(
                            wool,
                            lock,
                            &Ground::round(&whole_skin, &|_| true).growing(&fleece_length, longest),
                            0x6375_6973,
                        ),
                        by,
                    );
                    draw_mat(
                        &mut sheet,
                        (&shifted, None),
                        Keep::All,
                        (strand_inks.0, strand_inks.1),
                    );
                    draw_strands(&mut sheet, &rows, Keep::All, strand_inks, &|fill| fill);
                } else {
                    relief(&mut sheet, wool, by, light, &whole);
                }
            }
            let behind = (stance.hock_point - hind.hock).normalize_or_zero();
            joint_wool(&mut sheet, hind.hock, behind);
        }
        sheet.close();
        let (top, joint) = if front {
            (fore.elbow, fore.carpus)
        } else {
            (hind.stifle, hind.hock)
        };
        sheet.pivot(upper, top + by);
        sheet.pivot(lower, joint + by);
    }

    // L'encolure, sous le tronc, qui cache sa base. Elle est cousue au
    // tronc : rien d'elle ne dépasse en arrière du haut de sa couture, d'où
    // elle pend quand la tête descend.
    let seam = neck_seam(body);
    let cut = |outline: &[Vec2]| match seam {
        Some([top, _]) => clip(outline, top, Vec2::new(-1.0, 0.0)),
        None => outline.to_vec(),
    };
    let sewn = |outline: &[Vec2]| cut(&smooth(outline, 8));
    let sheath = body
        .sheath
        .as_ref()
        .map(|sheath| (sheath, Paint::Flat(shade(coat.hair, 0.94))));
    // Le dessous du corps : ce qui tient au tronc et ne bouge qu'avec lui,
    // mais se dessine sous l'encolure et sous la frange.
    let under = seam.is_some() || (fringe.is_some() && sheath.is_some());
    if under {
        sheet.open("body-under");
        // Le fourreau, sous le ventre : la frange pend devant lui.
        if let (Some((sheath, paint)), Some(_)) = (sheath, fringe) {
            sheet.curve(sheath, none, paint);
        }
        // Derrière l'encolure, le devant du tronc une seconde fois, plein :
        // là où l'encolure descendue ne passe plus sous le devant estompé du
        // tronc, c'est lui qu'on voit au travers, et l'épaule garde son
        // bord. Il s'arrête au haut de la frange, qui bouge devant lui.
        if let Some([top, _]) = seam {
            let cover = body.wool.get(3).unwrap_or(&body.trunk);
            let behind = Vec2::new(top.x - 2.0 * unit, top.y);
            let front = |shape: &[Vec2]| above_fringe(clip(shape, behind, Vec2::new(-1.0, 0.0)));
            let smooth_cover = smooth(cover, 8);
            if body.wool.len() > 3 {
                sheet.shape(&front(&tufts(&smooth_cover, unit)), none, Paint::Wool);
                relief(&mut sheet, &front(&smooth_cover), none, 1.0, &whole);
            } else {
                sheet.shape(&front(&smooth_cover), none, hair);
            }
        }
        sheet.close();
    }
    // La frange, sous le reste du tronc, qui la recouvre jusqu'à la ligne
    // d'où elle pend.
    if let (Some(level), Some(wool)) = (fringe, body.wool.get(3)) {
        let hanging = clip(
            &tufts(&smooth(wool, 8), unit),
            Vec2::new(0.0, level - FRINGE_OVERLAP * unit),
            Vec2::new(0.0, -1.0),
        );
        // Une laine longue : près des pattes qu'on voit, ses mèches sont des
        // morceaux à part (`fringe-N`), que la patte pousse en passant ; le
        // fond de la frange et le reste de ses mèches pendent librement.
        let (free, pieces) = fringe_pieces(
            &trunk_strands,
            level,
            (lock.length, FRINGE_LEAST * unit),
            [(hind.stifle, hind.hock), (fore.elbow, fore.carpus)],
        );
        sheet.open("sway-2");
        sheet.shape(&hanging, none, Paint::Wool);
        if trunk_strands.is_empty() {
            for hatching in fringe_relief {
                sheet.hatching(hatching, none);
            }
        } else {
            let whole = smooth(wool, 8);
            draw_mat(
                &mut sheet,
                (&hanging, Some(&whole)),
                Keep::Below(level),
                (strand_inks.0, strand_inks.1),
            );
            draw_strands(
                &mut sheet,
                &free,
                Keep::Below(level),
                strand_inks,
                &|fill| fill,
            );
        }
        sheet.close();
        let (left, right) = hanging
            .iter()
            .fold((f32::MAX, f32::MIN), |(left, right), point| {
                (left.min(point.x), right.max(point.x))
            });
        sheet.pivot("sway-2", Vec2::new(0.5 * (left + right), level));
        for piece in pieces {
            sheet.open(piece.name);
            draw_strands(
                &mut sheet,
                &piece.rows,
                Keep::Below(level),
                strand_inks,
                &|fill| fill,
            );
            sheet.close();
            sheet.pivot(piece.name, Vec2::new(piece.at.x, level));
            sheet.pivot(piece.marker, piece.at);
        }
    }
    sheet.open("neck");
    // Sous une laine longue, la peau de l'encolure ne se voit jamais ; elle
    // tournerait avec le cou et dépasserait sous le tronc quand il broute.
    if !filled || body.wool.get(4).is_none() {
        sheet.shape(&sewn(&body.neck), none, hair);
    }
    if let Some(wool) = body.wool.get(4) {
        let tufted = cut(&tufts(&smooth(wool, 8), unit));
        if filled {
            // La laine longue de l'encolure pend de sa ligne du dessus, du
            // garrot à la nuque, en trois nappes : quand le cou descend, leur
            // ligne d'attache le suit, leurs mèches et leur fond pendent sans
            // tourner avec lui (voir les nappes dans la documentation des
            // dessins).
            let region = sewn(wool);
            let from_top = seam.map_or(stance.neck_base, |[top, _]| top);
            let line = stance.poll - from_top;
            let length = line.length().max(1e-3);
            let along = |point: Vec2| (point - from_top).dot(line) / (length * length);
            // Une bande de l'encolure, entre deux droites en travers de sa
            // ligne, un peu élargie pour qu'aucune fente ne s'ouvre entre deux.
            let band = |outline: &[Vec2], from: f32, to: f32| {
                let across = line / length;
                let overlap = NAPPE_OVERLAP * unit;
                let mut kept = outline.to_vec();
                if to.is_finite() {
                    kept = clip(&kept, from_top + line * to + across * overlap, across);
                }
                if from.is_finite() && kept.len() >= 3 {
                    kept = clip(&kept, from_top + line * from - across * overlap, -across);
                }
                kept
            };
            // Ses mèches ne partent pas d'en arrière du haut de la couture.
            let ahead = |point: Vec2| seam.is_none_or(|[top, _]| point.x > top.x + lock.width);
            let rows = strands(
                &region,
                lock,
                &Ground::round(&whole_skin, &ahead).growing(&fleece_length, longest),
                0x636f_6c6c,
            );
            // Une nappe reprend les mèches de sa voisine de derrière qui
            // partent du bord qu'elle recouvre : son fond n'y cache rien.
            let reach = NAPPE_OVERLAP * unit / length;
            for (index, (from, to)) in NAPPE_BANDS.into_iter().enumerate() {
                let (piece, under) = (band(&tufted, from, to), band(&region, from, to));
                let nappe: Vec<Vec<Strand>> = rows
                    .iter()
                    .map(|row| {
                        row.iter()
                            .filter(|strand| (from - reach..to).contains(&along(strand.crest[0])))
                            .cloned()
                            .collect::<Vec<Strand>>()
                    })
                    .filter(|row| !row.is_empty())
                    .collect();
                if piece.len() < 3 {
                    continue;
                }
                let (name, top_name, end_name) = NAPPES[index];
                sheet.open(name);
                sheet.shape(&piece, none, Paint::Wool);
                draw_mat(
                    &mut sheet,
                    (&under, None),
                    Keep::All,
                    (strand_inks.0, strand_inks.1),
                );
                draw_strands(&mut sheet, &nappe, Keep::All, strand_inks, &|fill| {
                    cut(&fill)
                });
                sheet.close();
                // Son repère, sur la ligne du dessus, au milieu de la bande ;
                // l'autre bout de sa ligne, plus loin sur cette même ligne :
                // les trois suivent ensemble le dessus du cou, du garrot à la
                // nuque. Elle se balance depuis son bord du haut.
                let (low, high) = piece
                    .iter()
                    .fold((f32::MAX, f32::MIN), |(low, high), &point| {
                        (low.min(along(point)), high.max(along(point)))
                    });
                let middle = 0.5 * (from.max(low) + to.min(high));
                let pivot = from_top + line * middle;
                let top = piece.iter().map(|point| point.y).fold(f32::MAX, f32::min);
                sheet.pivot(name, pivot);
                sheet.pivot(top_name, Vec2::new(pivot.x, top.min(pivot.y)));
                sheet.pivot(end_name, pivot + line);
            }
        } else {
            sheet.shape(&tufted, none, Paint::Wool);
            relief(&mut sheet, &sewn(wool), none, 1.0, &whole);
        }
    }
    sheet.close();

    // Le corps. Devant, entre le garrot et le poitrail, ce qui recouvre
    // l'encolure (la laine, ou la peau d'un animal sans laine) s'estompe
    // vers son bord : l'épaule n'y fait pas d'arête, comme sur un vrai
    // mouton vu de côté, où elle se fond dans l'encolure. La laine s'arrête
    // au haut de la frange.
    let fading = |sheet: &mut Sheet, outline: &[Vec2], paint: Paint| {
        let woolly = matches!(paint, Paint::Wool);
        // Une laine longue n'a pas besoin de l'estompe : ses mèches pendent
        // par-dessus la naissance de l'encolure.
        if woolly && filled {
            let solid = above_fringe(tufts(&smooth(outline, 8), unit));
            sheet.shape(&solid, none, paint);
            return;
        }
        // Le morceau plein : la laine, avec les pointes de ses mèches.
        let solid = |sheet: &mut Sheet, outline: &[Vec2]| {
            if woolly {
                sheet.shape(&above_fringe(tufts(&smooth(outline, 8), unit)), none, paint);
            } else {
                sheet.curve(outline, none, paint);
            }
        };
        let Some([top, _]) = seam else {
            solid(sheet, outline);
            return;
        };
        // Les trois derniers points du contour du tronc sont son devant :
        // le poitrail, la base de l'encolure, le devant du garrot.
        let last = outline.len().saturating_sub(1);
        let room = outline
            .get(last.saturating_sub(1))
            .map_or(0.0, |knot| knot.x - top.x - unit);
        let depth = (FADE * measures.chest_depth).min(room).max(0.0);
        let drawn_back = |part: f32| -> Vec<Vec2> {
            let mut by = vec![0.0; outline.len()];
            for (knot, share) in [
                (last, 0.15),
                (last.saturating_sub(1), 1.0),
                (last.saturating_sub(2), 0.35),
            ] {
                by[knot] = -part * depth * share;
            }
            inflate(outline, &by)
        };
        if depth > 0.5 * unit {
            for step in 0..FADE_STEPS {
                let veil = drawn_back(step as f32 / FADE_STEPS as f32);
                if woolly && fringe.is_some() {
                    sheet.veiled(&above_fringe(smooth(&veil, 8)), none, paint, FADE_VEIL);
                } else {
                    sheet.veil(&veil, none, paint, FADE_VEIL);
                }
            }
        }
        solid(sheet, &drawn_back(1.0));
    };
    sheet.open("body");
    match (body.wool.get(3), seam) {
        // Sous la laine, la peau du tronc s'arrête en arrière de la
        // couture : on ne la verrait qu'à travers la laine estompée.
        (Some(_), Some([top, _])) => {
            sheet.shape(
                &clip(&smooth(&body.trunk, 8), top, Vec2::new(1.0, 0.0)),
                none,
                hair,
            );
        }
        (Some(_), None) => sheet.curve(&body.trunk, none, hair),
        (None, _) => fading(&mut sheet, &body.trunk, hair),
    }
    sheet.shape(&body.haunch, none, hair);
    if let (Some((sheath, paint)), None) = (sheath, fringe) {
        sheet.curve(sheath, none, paint);
    }
    if let Some((wool, _)) = &thigh_wool {
        sheet.shape(wool, none, Paint::Wool);
        if filled {
            let depth = strand_depth(&mut sheet, wool);
            sheet.veiled(wool, none, depth, 1.0);
        }
    }
    if let Some(wool) = body.wool.get(3) {
        fading(&mut sheet, wool, Paint::Wool);
        // Le relief du tronc et de la cuisse, d'un seul tenant ; vers le
        // devant du tronc il s'efface comme lui, et c'est celui de
        // l'encolure, dessous, qu'on voit.
        if trunk_strands.is_empty() {
            for hatching in trunk_relief {
                sheet.hatching(hatching, none);
            }
        } else {
            let keep = fringe.map_or(Keep::All, Keep::Above);
            let solid = above_fringe(tufts(&smooth(wool, 8), unit));
            let whole = smooth(wool, 8);
            draw_mat(
                &mut sheet,
                (&solid, Some(&whole)),
                keep,
                (strand_inks.0, strand_inks.1),
            );
            // La croupe en mèches pleines, celles dont la racine est hors du
            // tronc : plus bas que celles du tronc, elles pendent dessous.
            if let Some((haunch, _)) = &thigh_wool {
                let trunk = smooth(wool, 8);
                let outside = |point: Vec2| !inside(&trunk, point);
                let rows = strands(
                    haunch,
                    lock,
                    &Ground::round(&whole_skin, &outside).growing(&fleece_length, longest),
                    0x6372_6f75,
                );
                draw_strands(&mut sheet, &rows, Keep::All, strand_inks, &|fill| fill);
            }
            draw_strands(&mut sheet, &trunk_strands, keep, strand_inks, &|fill| fill);
        }
        if let Some((haunch, _)) = &thigh_wool
            && !filled
        {
            let trunk = smooth(wool, 8);
            let outside = |point: Vec2| if inside(&trunk, point) { 0.0 } else { 1.0 };
            relief(&mut sheet, haunch, none, 1.0, &outside);
        }
    }
    sheet.close();

    // La tête. La bouche : derrière la mâchoire, ce qu'on voit du dedans
    // dès qu'elle s'ouvre et la joue qui s'étire ; avec la mâchoire, le fond
    // de la bouche, la langue et les incisives, cachés derrière le haut de
    // la tête tant qu'elle est fermée.
    let head_length = (stance.muzzle - stance.poll).length();
    let behind = Vec2::new(-0.05 * head_length, -0.03 * head_length);
    let frame = HeadFrame::new(stance);
    let light = head_light(&mut sheet, body, frame);
    let touches = head_touches(body, frame);
    let edge = shade(coat.hair, 0.7);
    sheet.open("head");
    if let Some(horn) = &body.horn {
        sheet.shape(horn, behind, Paint::Flat(far_side(coat.horn)));
    }
    sheet.open("ear-far");
    sheet.curve(&body.ear_flap, behind, Paint::Flat(far_side(coat.hair)));
    sheet.close();
    sheet.shape(&body.open_mouth(CHEEK).cheek, none, hair);
    sheet.shape(&behind_the_jaw(body), none, Paint::Flat(MOUTH));
    sheet.open("jaw");
    let lips = body.mouth[0] - body.mouth[1];
    let mut above = lips.perp().normalize_or_zero();
    if above.dot(body.eye - body.mouth[1]) < 0.0 {
        above = -above;
    }
    let roof = above * (0.1 * head_length);
    sheet.shape(
        &[
            body.mouth[1],
            body.mouth[0] - lips * 0.04,
            body.mouth[0] - lips * 0.12 + roof,
            body.mouth[1] + roof,
        ],
        none,
        Paint::Flat(MOUTH),
    );
    // (La langue : ce qu'on en voit entre les lèvres, en avant du coin de
    // la bouche ; plus loin, la joue la cache.)
    sheet.shape(
        &clip(&smooth(&body.tongue, 6), body.mouth[1], -lips),
        none,
        Paint::Flat(TONGUE),
    );
    sheet.shape(&body.incisors, none, Paint::Flat(TEETH));
    sheet.shape(&body.open_mouth(CHEEK - WIDEST).cheek, none, hair);
    sheet.curve(&body.jaw, none, hair);
    head_piece_shading(&mut sheet, body, (frame, light), &touches, true);
    face_curls(
        &mut sheet,
        &smooth(&body.jaw, 8),
        body.face_curls,
        coat.hair,
        0x6a6f_7565,
    );
    sheet.close();
    sheet.curve(&body.upper_head, none, hair);
    head_piece_shading(&mut sheet, body, (frame, light), &touches, false);
    face_curls(
        &mut sheet,
        &smooth(&body.upper_head, 8),
        body.face_curls,
        coat.hair,
        0x6661_6365,
    );
    sheet.line(
        &[body.mouth[1], body.mouth[0]],
        shade(coat.hair, 0.5),
        0.22 * unit,
    );
    // La lèvre du haut se retrousse (le flehmen) : dessous, le bourrelet ;
    // avec elle, le bas du nez.
    sheet.shape(&body.pad, none, Paint::Flat(GUM));
    sheet.curve(&body.nose, none, Paint::Flat(coat.nose));
    sheet.line(&body.nostril_slit, shade(coat.nose, 0.4), 0.35 * unit);
    nose_shading(&mut sheet, body, frame);
    sheet.open("lip");
    sheet.shape(&body.lip, none, hair);
    sheet.shape(&body.lip, none, light.base);
    sheet.shape(&curling_nose(body), none, Paint::Flat(coat.nose));
    sheet.close();
    sheet.open("eyes");
    sheet.outlined(
        &body.eye_lids,
        none,
        Paint::Flat(coat.iris),
        Some((shade(coat.iris, 0.3), 0.3 * unit)),
    );
    sheet.open("pupils");
    sheet.curve(&body.pupil, none, Paint::Flat(PUPIL));
    sheet.close();
    sheet.close();
    // La laine de la tête, si la race en porte : le toupet et la capuche
    // autour du masque ; ses mèches retombent sur le bord du masque.
    if body.hood.len() > 2 {
        let hood = smooth(&body.hood, 8);
        sheet.shape(&tufts(&hood, unit), none, Paint::Wool);
        if filled {
            // Une laine longue : le toupet est fait de mèches bouclées, plus
            // fines et plus courtes que celles du corps, qui retombent sur le
            // front et le bord du masque.
            let (topknot, rows) = topknot_strands(body, &hood, unit);
            draw_mat(&mut sheet, (&hood, None), Keep::All, (coat.wool, topknot));
            draw_strands(
                &mut sheet,
                &rows,
                Keep::All,
                (coat.wool, topknot, unit),
                &|fill| fill,
            );
        }
    }
    // L'oreille qu'on voit, et ce qu'on voit de son dedans, nu.
    sheet.open("ear-near");
    sheet.outlined(
        &body.ear_flap,
        none,
        Paint::Flat(shade(coat.hair, 0.96)),
        Some((edge, 0.25 * unit)),
    );
    let count = body.ear_flap.len().max(1) as f32;
    let middle = body
        .ear_flap
        .iter()
        .fold(Vec2::ZERO, |sum, &point| sum + point)
        / count;
    let inner: Vec<Vec2> = body
        .ear_flap
        .iter()
        .map(|&point| middle + (point - middle) * 0.62)
        .collect();
    sheet.curve(&inner, none, Paint::Flat(coat.ear));
    // Le creux de la conque, à la racine de l'oreille.
    if let Some(&tip) = body.ear_flap.get(2) {
        glow(
            &mut sheet,
            &smooth(&body.ear_flap, 8),
            none,
            (body.ear, 0.45 * (tip - body.ear).length()),
            (DARK, 0.16),
        );
    }
    sheet.close();
    if let Some(horn) = &body.horn {
        sheet.shape(horn, none, Paint::Flat(coat.horn));
    }
    sheet.close();

    // Les repères : chaque partie tourne autour de son articulation.
    sheet.pivot("tail", stance.tail[0]);
    sheet.pivot("neck", stance.neck_base);
    if let Some([top, low]) = neck_seam(body) {
        sheet.pivot("neck-withers", top);
        sheet.pivot("neck-brisket", low);
    }
    sheet.pivot("head", stance.poll);
    sheet.pivot("jaw", body.jaw_hinge);
    sheet.pivot("lip", body.lip[2]);
    sheet.pivot("eyes", body.eye);
    sheet.pivot("pupils", body.eye);
    sheet.pivot("ear-near", body.ear);
    sheet.pivot("ear-far", body.ear + behind);
    sheet.pivot("muzzle", body.mouth[0]);
    let middle = Vec2::new(
        0.5 * (fore.elbow.x + hind.stifle.x),
        -(measures.withers - measures.chest_depth),
    );
    sheet.pivot("body", middle);
    if under {
        sheet.pivot("body-under", middle);
    }
    sheet.pivot(
        "ground",
        Vec2::new(0.5 * (fore.coffin.x + hind.coffin.x), 0.0),
    );

    sheet.finish(coat.wool)
}

#[cfg(test)]
mod tests {
    use super::super::body::inside;
    use super::super::body::tests::{FLESH, RAM};
    use super::*;
    use crate::template::sheep::{BUILD, SKULL, SPINE};
    use crate::template::{Fleece, Flesh};

    const COAT: Coat = Coat {
        hair: [244, 238, 228],
        wool: [236, 222, 194],
        skin: [226, 180, 170],
        nose: [30, 27, 26],
        hoof: [44, 42, 40],
        horn: [150, 135, 110],
        iris: [178, 134, 72],
        ear: [226, 180, 170],
        spots: None,
    };

    fn drawn(flesh: &Flesh) -> (Stance, Body, String) {
        let stance = Stance::new(&RAM, &BUILD, &SPINE).expect("un squelette");
        let body = Body::new(&stance, &RAM, &SKULL, flesh);
        let svg = drawing(&stance, &RAM, &body, &COAT);
        (stance, body, svg)
    }

    /// Un repère du dessin, tel qu'il est écrit.
    fn pivot(svg: &str, name: &str) -> Vec2 {
        let mark = format!("<circle id=\"pivot-{name}\" cx=\"");
        let rest = &svg[svg
            .find(&mark)
            .unwrap_or_else(|| panic!("pas de repère {name}"))
            + mark.len()..];
        let (x, rest) = rest.split_once("\" cy=\"").expect("cy");
        let (y, _) = rest.split_once('"').expect("la fin de cy");
        Vec2::new(x.parse().expect("cx"), y.parse().expect("cy"))
    }

    #[test]
    fn the_drawing_names_every_layer_the_engine_animates_and_its_joint() {
        let (_, _, svg) = drawn(&FLESH);
        for layer in [
            "body",
            "neck",
            "head",
            "ear-near",
            "ear-far",
            "eyes",
            "pupils",
            "jaw",
            "lip",
            "tail",
            "sway-1",
            "sway-2",
            "body-under",
            "leg-front-near",
            "leg-front-far",
            "leg-back-near",
            "leg-back-far",
            "leg-front-near-lower",
            "leg-front-far-lower",
            "leg-back-near-lower",
            "leg-back-far-lower",
        ] {
            assert_eq!(
                svg.matches(&format!("<g id=\"{layer}\">")).count(),
                1,
                "{layer}"
            );
            assert_eq!(
                svg.matches(&format!("id=\"pivot-{layer}\"")).count(),
                1,
                "{layer}"
            );
        }
        assert!(svg.contains("id=\"pivot-ground\"") && svg.contains("id=\"pivot-muzzle\""));
        // Autant de calques ouverts que fermés, et le bas d'une patte dans
        // sa patte, écrit avant le haut.
        assert_eq!(svg.matches("<g ").count(), svg.matches("</g>").count());
        assert!(svg.contains("<g id=\"leg-back-near\">\n<g id=\"leg-back-near-lower\">"));
        // Les quatre pattes et l'encolure viennent avant le corps, la tête
        // après ; le dessous du corps (le devant plein du tronc, derrière
        // l'encolure), puis la frange, entre les pattes et l'encolure.
        let at = |layer: &str| svg.find(&format!("<g id=\"{layer}\">")).expect("le calque");
        assert!(at("leg-front-near") < at("body-under") && at("body-under") < at("sway-2"));
        assert!(at("sway-2") < at("neck"));
        assert!(at("neck") < at("body") && at("body") < at("head"));
    }

    #[test]
    fn each_joint_of_the_drawing_is_where_the_skeleton_has_it() {
        let (s, body, svg) = drawn(&FLESH);
        let ground = pivot(&svg, "ground");
        // Le sol du dessin est le sol du squelette : de là, chaque repère
        // est à sa place, en centimètres.
        let placed = |name: &str, joint: Vec2| {
            let at = pivot(&svg, name) - ground;
            let from = joint - Vec2::new(0.5 * (s.fore.coffin.x + s.hind.coffin.x), 0.0);
            assert!(
                (at - from).length() < 0.02,
                "{name} : {at:?} au lieu de {from:?}"
            );
        };
        placed("neck", s.neck_base);
        placed("head", s.poll);
        placed("jaw", body.jaw_hinge);
        placed("eyes", body.eye);
        placed("tail", s.tail[0]);
        placed("leg-front-near", s.fore.elbow);
        placed("leg-front-near-lower", s.fore.carpus);
        placed("leg-back-near", s.hind.stifle);
        placed("leg-back-near-lower", s.hind.hock);
        // Les pattes de l'autre côté sont décalées vers le milieu du corps.
        let far = FAR_SIDE * RAM.chest_depth;
        placed("leg-front-far", s.fore.elbow - Vec2::new(far, 0.0));
        placed("leg-back-far", s.hind.stifle + Vec2::new(far, 0.0));
    }

    #[test]
    fn the_whole_drawing_fits_its_page() {
        let (_, _, svg) = drawn(&FLESH);
        let (_, rest) = svg.split_once("viewBox=\"0 0 ").expect("la page");
        let (size, _) = rest.split_once('"').expect("la fin de la page");
        let (width, height) = size.split_once(' ').expect("deux nombres");
        let (width, height): (f32, f32) = (width.parse().unwrap(), height.parse().unwrap());
        // Un bélier en laine de près d'un mètre quarante du bout de la
        // queue au bout du nez, et de moins de quatre-vingts centimètres de
        // haut, avec sa marge.
        assert!(
            (135.0..150.0).contains(&width) && (78.0..92.0).contains(&height),
            "{size}"
        );
        // Aucun nombre négatif dans les tracés, ni rien hors de la page.
        for path in svg.split(" d=\"").skip(1) {
            let (path, _) = path.split_once('"').expect("la fin du tracé");
            assert!(!path.contains('-'), "{path}");
            for number in path
                .split(|c: char| !(c.is_ascii_digit() || c == '.'))
                .filter(|number| !number.is_empty())
            {
                let number: f32 = number.parse().expect("un nombre");
                assert!(number <= width.max(height), "{number}");
            }
        }
        // Le sol est au bas de la page, à sa marge près.
        let ground = pivot(&svg, "ground");
        assert!(
            (height - ground.y - MARGIN).abs() < 0.05,
            "{ground:?} dans {size}"
        );
    }

    #[test]
    fn nothing_of_the_inside_of_the_mouth_shows_while_it_is_shut() {
        let (_, body, _) = drawn(&FLESH);
        // Fermée, la mâchoire et le haut de la tête, dessinés par-dessus,
        // couvrent toute la tête (leur bord commun compris).
        let upper = smooth(&body.upper_head, 8);
        let jaw = smooth(&body.jaw, 8);
        let head = smooth(&body.head, 8);
        let shut =
            |point: Vec2| inside(&upper, point) || inside(&jaw, point) || inside(&head, point);
        // Derrière la mâchoire : ce qui se découvre dès qu'elle s'ouvre.
        for point in behind_the_jaw(&body) {
            assert!(shut(point), "{point:?}");
        }
        // La joue qui s'étire : une part derrière la mâchoire, le reste
        // avec elle, et les deux se rejoignent quand elle s'ouvre en grand.
        for point in body
            .open_mouth(CHEEK)
            .cheek
            .iter()
            .chain(&body.open_mouth(CHEEK - WIDEST).cheek)
        {
            assert!(shut(*point), "{point:?}");
        }
        // Avec la mâchoire : le fond de la bouche, la langue entre les
        // lèvres, les incisives.
        let lips = body.mouth[0] - body.mouth[1];
        let tongue = clip(&smooth(&body.tongue, 6), body.mouth[1], -lips);
        assert!(tongue.len() > 6);
        for point in tongue.iter().chain(&body.incisors) {
            assert!(shut(*point), "{point:?}");
        }
    }

    #[test]
    fn the_upper_lip_covers_the_dental_pad_until_it_curls() {
        let (_, body, _) = drawn(&FLESH);
        // Le bourrelet est sous la lèvre ou sous le nez nu.
        let nose = smooth(&body.nose, 8);
        for point in &body.pad {
            assert!(
                inside(&body.lip, *point) || inside(&nose, *point),
                "{point:?}"
            );
        }
        // Le bas du nez tourne avec elle, son haut reste.
        let curling = curling_nose(&body);
        assert!(curling.len() > 6 && curling.len() < smooth(&body.nose, 6).len());
        for point in &curling {
            assert!(
                point.y >= body.lip[3].y.min(body.lip[2].y) - 0.5,
                "{point:?}"
            );
        }
    }

    #[test]
    fn the_neck_is_sewn_to_the_trunk_where_their_outlines_cross() {
        let (s, body, svg) = drawn(&FLESH);
        // En laine : la couture est sur le bord de la laine du tronc, son
        // haut devant le garrot et à sa hauteur, son bas au poitrail.
        let [top, low] = neck_seam(&body).expect("une couture");
        let wool = FLESH.fleece.expect("de la laine").back * RAM.chest_depth;
        assert!(top.x > s.withers.x && top.x < s.withers.x + 0.4 * RAM.chest_depth);
        assert!((-top.y - (RAM.withers + wool)).abs() < 2.0, "{top:?}");
        assert!(
            low.x > s.shoulder_point.x && -low.y < -s.shoulder_point.y,
            "{low:?}"
        );
        // Elle est écrite dans le dessin, là où elle est.
        let ground = pivot(&svg, "ground");
        let middle = Vec2::new(0.5 * (s.fore.coffin.x + s.hind.coffin.x), 0.0);
        for (name, point) in [("neck-withers", top), ("neck-brisket", low)] {
            let at = pivot(&svg, name) - ground;
            assert!((at - (point - middle)).length() < 0.02, "{name}");
        }
        // L'encolure ne dessine rien en arrière du haut de sa couture : elle
        // pend de là quand la tête descend.
        let d = svg.split("<g id=\"neck\">").nth(1).expect("l'encolure");
        let d = d.split("</g>").next().expect("sa fin");
        let leftmost = d
            .split(" d=\"")
            .skip(1)
            .flat_map(|path| {
                let path = path.split('"').next().unwrap_or("");
                path.split(['M', 'L', 'Z'])
                    .filter_map(|pair| pair.split(' ').next()?.parse::<f32>().ok())
                    .collect::<Vec<_>>()
            })
            .fold(f32::MAX, f32::min);
        assert!(
            (leftmost - pivot(&svg, "neck-withers").x).abs() < 0.02,
            "{leftmost}"
        );
        // Le devant du tronc s'estompe sur elle, en quelques voiles, et il
        // est une seconde fois derrière elle, plein.
        let veil = format!("fill-opacity=\"{FADE_VEIL:.2}\"");
        assert_eq!(svg.matches(&veil).count(), FADE_STEPS);
        let body_at = svg.find("<g id=\"body\">").expect("le corps");
        assert!(svg.find(&veil).expect("un voile") > body_at);
        // Sans laine, elle est sur la peau : plus bas au garrot.
        let bare = Flesh {
            fleece: None,
            ..FLESH
        };
        let (_, body, svg) = drawn(&bare);
        let [skin, _] = neck_seam(&body).expect("une couture sur la peau");
        assert!(skin.y > top.y + 0.5 * wool, "{skin:?} sous {top:?}");
        assert_eq!(svg.matches(&veil).count(), FADE_STEPS);
    }

    /// Les traits fins d'un calque du dessin : leurs points, par ce qu'ils
    /// cachent.
    fn hatches(svg: &str, layer: &str) -> Vec<(f32, Vec<Vec2>)> {
        let from = svg.find(&format!("<g id=\"{layer}\">")).expect("le calque");
        let mut found = Vec::new();
        let mut depth = 0;
        for line in svg[from..].lines() {
            depth += line.matches("<g ").count();
            if line.contains("stroke-opacity=\"") {
                let hides = line
                    .split("stroke-opacity=\"")
                    .nth(1)
                    .expect("ce qu'il cache");
                let hides: f32 = hides.split('"').next().unwrap().parse().unwrap();
                let path = line
                    .split(" d=\"")
                    .nth(1)
                    .unwrap()
                    .split('"')
                    .next()
                    .unwrap();
                let points = path
                    .split(['M', 'L'])
                    .filter(|pair| !pair.is_empty())
                    .map(|pair| {
                        let (x, y) = pair.split_once(' ').expect("deux nombres");
                        Vec2::new(x.parse().unwrap(), y.parse().unwrap())
                    })
                    .collect();
                found.push((hides, points));
            }
            depth -= line.matches("</g>").count();
            if depth == 0 {
                break;
            }
        }
        found
    }

    /// Le texte d'un calque du dessin, jusqu'à sa fin.
    fn layer_text<'a>(svg: &'a str, layer: &str) -> &'a str {
        let from = svg.find(&format!("<g id=\"{layer}\">")).expect("le calque");
        let mut depth = 0;
        let mut end = from;
        for line in svg[from..].split_inclusive('\n') {
            depth += line.matches("<g ").count();
            depth -= line.matches("</g>").count();
            end += line.len();
            if depth == 0 {
                break;
            }
        }
        &svg[from..end]
    }

    fn hex_of([red, green, blue]: [u8; 3]) -> String {
        format!("#{red:02x}{green:02x}{blue:02x}")
    }

    #[test]
    fn the_head_and_the_legs_carry_their_modelé_in_light_and_shadow() {
        let (_, _, svg) = drawn(&FLESH);
        let (light, dark) = (
            format!("stroke=\"{}\"", hex_of(LIGHT)),
            format!("stroke=\"{}\"", hex_of(DARK)),
        );
        // La tête : ses dégradés (la lumière d'en haut, le bombé de la joue,
        // la fosse larmière) et ses traits doux, de lumière et d'ombre ; la
        // mâchoire a les siens, qui tournent avec elle.
        let head = layer_text(&svg, "head");
        assert!(
            head.matches("fill=\"url(#m").count() >= 5,
            "{}",
            head.matches("url(#m").count()
        );
        assert!(head.contains(light.as_str()) && head.contains(dark.as_str()));
        let jaw = layer_text(&svg, "jaw");
        assert!(jaw.contains("fill=\"url(#m") && jaw.contains(dark.as_str()));
        // Chaque patte : un dégradé en travers de chacun de ses morceaux, et
        // ses onglons.
        for layer in [
            "leg-front-near",
            "leg-back-near",
            "leg-front-far",
            "leg-back-far",
        ] {
            let upper = layer_text(&svg, layer);
            let lower = layer_text(&svg, &format!("{layer}-lower"));
            assert!(lower.contains("fill=\"url(#m"), "{layer}");
            assert!(
                upper.matches("fill=\"url(#m").count() > lower.matches("fill=\"url(#m").count()
            );
            assert!(
                lower.contains(light.as_str()) && lower.contains(dark.as_str()),
                "{layer}"
            );
        }
        // Chaque dégradé est défini une fois, et chacun sert.
        for index in 0.. {
            let id = format!("id=\"m{index}\"");
            if !svg.contains(id.as_str()) {
                assert!(index > 10);
                break;
            }
            assert_eq!(svg.matches(id.as_str()).count(), 1);
            assert!(svg.contains(format!("url(#m{index})").as_str()), "m{index}");
        }
        // Le même modelé va sur une tête noire : il ne dépend pas de la
        // couleur du poil.
        let stance = Stance::new(&RAM, &BUILD, &SPINE).expect("un squelette");
        let body = Body::new(&stance, &RAM, &SKULL, &FLESH);
        let black = Coat {
            hair: [28, 24, 22],
            ..COAT
        };
        let dark_svg = drawing(&stance, &RAM, &body, &black);
        assert_eq!(
            layer_text(&dark_svg, "head").matches("url(#m").count(),
            head.matches("url(#m").count()
        );
    }

    #[test]
    fn every_piece_of_wool_carries_the_relief_of_its_locks() {
        let (_, _, svg) = drawn(&FLESH);
        // Le corps, l'encolure, le devant du tronc derrière elle, la frange,
        // les quatre pattes : des fentes fines, de trois forces, et des
        // creux larges, à peine marqués.
        for layer in [
            "body",
            "neck",
            "body-under",
            "sway-2",
            "leg-back-near",
            "leg-front-near",
            "leg-back-far",
            "leg-front-far",
        ] {
            let lines = hatches(&svg, layer);
            assert!(!lines.is_empty(), "{layer}");
            for (hides, points) in &lines {
                assert!(*hides <= PARTING_HIDES[2] && points.len() > 1, "{layer}");
            }
        }
        let body = hatches(&svg, "body");
        let fine: usize = body
            .iter()
            .filter(|(hides, _)| PARTING_HIDES.contains(hides))
            .map(|(_, points)| points.len())
            .sum();
        assert!(fine > 2000, "{fine}");
        assert!(body.iter().any(|(hides, _)| VALLEY_HIDES.contains(hides)));
        // La tête et la queue n'en ont pas (les traits de la tête sont son
        // modelé, de lumière et d'ombre) ; un animal sans laine, nulle part.
        let inks = [
            format!("stroke=\"{}\"", hex_of(shade(COAT.wool, PARTING_INK))),
            format!("stroke=\"{}\"", hex_of(shade(COAT.wool, VALLEY_INK))),
        ];
        let head = layer_text(&svg, "head");
        assert!(inks.iter().all(|ink| !head.contains(ink.as_str())));
        assert!(hatches(&svg, "tail").is_empty());
        let bare = Flesh {
            fleece: None,
            ..FLESH
        };
        let (_, _, svg) = drawn(&bare);
        assert!(inks.iter().all(|ink| !svg.contains(ink.as_str())));
    }

    #[test]
    fn the_relief_of_the_trunk_fades_toward_its_front_where_the_neck_shows_through() {
        let (s, body, svg) = drawn(&FLESH);
        let wool = &body.wool[3];
        let trunk = smooth(wool, 8);
        let fade = 1.4 * FADE * RAM.chest_depth;
        // Rien au bord de devant, tout loin derrière, de plus en plus en
        // reculant du poitrail.
        let brisket = wool[12];
        assert!(behind_the_front(&trunk, wool.len(), brisket, fade) < 0.05);
        let flank = wool[2] + Vec2::new(0.0, 15.0);
        assert!((behind_the_front(&trunk, wool.len(), flank, fade) - 1.0).abs() < 1e-6);
        let mut last = 0.0;
        for step in 0..12 {
            let point = brisket + Vec2::new(-(step as f32) * 1.5, 0.0);
            let seen = behind_the_front(&trunk, wool.len(), point, fade);
            assert!(seen >= last - 1e-6, "{seen} après {last}");
            last = seen;
        }
        assert!(last > 0.99);
        // Dans le dessin : les fentes les plus marquées du corps sont en
        // arrière, celles de l'encolure vont jusque sous l'épaule.
        let ground = pivot(&svg, "ground");
        let middle = Vec2::new(0.5 * (s.fore.coffin.x + s.hind.coffin.x), 0.0);
        let strongest = |layer: &str| -> Vec<Vec2> {
            hatches(&svg, layer)
                .into_iter()
                .filter(|(hides, _)| *hides == PARTING_HIDES[2])
                .flat_map(|(_, points)| points)
                .map(|point| point - ground + middle)
                .collect()
        };
        let body_lines = strongest("body");
        assert!(body_lines.len() > 200, "{}", body_lines.len());
        for point in &body_lines {
            if inside(&trunk, *point) {
                let seen = behind_the_front(&trunk, wool.len(), *point, fade);
                assert!(seen > 0.6, "{point:?} : {seen}");
            }
        }
        // (Sous le garrot, celles de l'encolure sont les fentes à peine
        // marquées du dessus.)
        let [top, _] = neck_seam(&body).expect("une couture");
        let neck_lines: Vec<Vec2> = hatches(&svg, "neck")
            .into_iter()
            .flat_map(|(_, points)| points)
            .map(|point| point - ground + middle)
            .collect();
        assert!(neck_lines.iter().any(|point| point.x < top.x + 0.5 * fade));
        assert!(neck_lines.iter().all(|point| point.x > top.x - 0.1));
        assert!(!strongest("neck").is_empty());
    }

    #[test]
    fn a_ewe_shows_her_udder_and_a_bare_animal_no_fleece() {
        let ewe = Flesh {
            scrotum: None,
            sheath: None,
            udder: Some(crate::template::Udder {
                depth: 0.2,
                length: 0.23,
                teat: 0.07,
            }),
            ..FLESH
        };
        let (_, _, svg) = drawn(&ewe);
        assert!(svg.contains("<g id=\"sway-1\">") && svg.contains("#e2b4aa"));
        assert!(svg.contains("url(#laine)") && svg.contains("<linearGradient id=\"laine\""));
        let bare = Flesh {
            scrotum: None,
            sheath: None,
            fleece: None,
            ..FLESH
        };
        let (_, _, svg) = drawn(&bare);
        assert!(!svg.contains("sway-") && !svg.contains("laine"));
        assert!(svg.contains("<g id=\"body-under\">"));
    }

    /// Les morceaux de laine d'un calque, sans ceux des calques qu'il porte.
    fn wool_shapes(svg: &str, layer: &str) -> Vec<Vec<Vec2>> {
        let mut depth = 0;
        let mut shapes = Vec::new();
        for line in layer_text(svg, layer).lines() {
            depth += line.matches("<g ").count();
            if depth == 1 && line.contains("fill=\"url(#laine)\"") {
                let path = line
                    .split(" d=\"")
                    .nth(1)
                    .unwrap()
                    .split('"')
                    .next()
                    .unwrap();
                shapes.push(
                    path.trim_end_matches('Z')
                        .split(['M', 'L'])
                        .filter(|pair| !pair.is_empty())
                        .map(|pair| {
                            let (x, y) = pair.split_once(' ').expect("deux nombres");
                            Vec2::new(x.parse().unwrap(), y.parse().unwrap())
                        })
                        .collect(),
                );
            }
            depth -= line.matches("</g>").count();
        }
        shapes
    }

    #[test]
    fn the_fringe_hangs_below_the_skin_and_the_trunk_stops_where_it_hangs_from() {
        let (_, body, svg) = drawn(&FLESH);
        let ground = pivot(&svg, "ground");
        let unit = RAM.chest_depth / REFERENCE_DEPTH;
        // Elle pend de la ligne la plus basse de la peau du tronc.
        let level = pivot(&svg, "sway-2").y;
        let skin_low = smooth(&body.trunk, 8)
            .iter()
            .fold(f32::MIN, |low, point| low.max(point.y));
        assert!((level - ground.y - skin_low).abs() < 0.02, "{level}");
        // Sa laine est dessous (elle remonte à peine, cachée sous le tronc),
        // et pend de quelques centimètres sous le ventre ; ses traits
        // partent de la ligne même.
        let fringe = wool_shapes(&svg, "sway-2");
        assert_eq!(fringe.len(), 1);
        let fringe = &fringe[0];
        assert!(
            fringe
                .iter()
                .all(|point| point.y >= level - FRINGE_OVERLAP * unit - 0.02)
        );
        let deepest = fringe
            .iter()
            .copied()
            .fold(Vec2::new(0.0, f32::MIN), |low, point| {
                if point.y > low.y { point } else { low }
            });
        assert!((3.0..6.0).contains(&(deepest.y - level)), "{deepest:?}");
        for (_, points) in hatches(&svg, "sway-2") {
            assert!(points.iter().all(|point| point.y >= level - 0.02));
        }
        // Au milieu de la frange, là où elle pend le plus : rien du tronc,
        // ni laine ni trait, qui ne bougerait pas avec elle.
        let probe = Vec2::new(deepest.x, 0.5 * (level + deepest.y));
        assert!(inside(fringe, probe));
        assert!(
            wool_shapes(&svg, "body")
                .iter()
                .all(|shape| !inside(shape, probe))
        );
        for (_, points) in hatches(&svg, "body") {
            assert!(
                points
                    .iter()
                    .all(|point| (point.x - probe.x).abs() > 10.0 || point.y <= level + 0.02),
                "un trait du tronc dans la frange"
            );
        }
        // Le fourreau est dessous, avec le devant plein du tronc : la frange
        // pend devant lui.
        let fur = hex_of(shade(COAT.hair, 0.94));
        assert!(layer_text(&svg, "body-under").contains(fur.as_str()));
        assert!(!layer_text(&svg, "body").contains(fur.as_str()));
        // Sans laine, pas de frange : le fourreau reste sur le ventre nu.
        let bare = Flesh {
            fleece: None,
            ..FLESH
        };
        let (_, _, svg) = drawn(&bare);
        assert!(layer_text(&svg, "body").contains(fur.as_str()));
    }

    #[test]
    fn a_breed_in_long_wool_wears_it_on_its_head_and_down_its_legs_with_its_spots() {
        let fleece = FLESH.fleece.map(|fleece| Fleece {
            legs: (0.14, 0.14),
            head: Some(crate::template::HeadWool {
                topknot: 0.3,
                mask: 0.42,
                behind_eye: 0.11,
                curls: 0.02,
            }),
            ..fleece
        });
        let (_, _, svg) = drawn(&Flesh { fleece, ..FLESH });
        let stance = Stance::new(&RAM, &BUILD, &SPINE).expect("un squelette");
        let body = Body::new(&stance, &RAM, &SKULL, &Flesh { fleece, ..FLESH });
        let spot = [22, 20, 20];
        let marked = Coat {
            hair: spot,
            ear: [42, 36, 34],
            spots: Some(spot),
            ..COAT
        };
        let marked_svg = drawing(&stance, &RAM, &body, &marked);
        // La laine descend sur le bas des quatre pattes ; la tache noire est
        // sur le haut de chacune (le devant du genou, l'arrière du jarret).
        for (upper, lower) in LEGS {
            let near = upper.contains("near");
            let wool = if near {
                "url(#laine)".to_owned()
            } else {
                hex_of(far_side(shade(COAT.wool, 0.9)))
            };
            assert!(
                layer_text(&marked_svg, lower).contains(wool.as_str()),
                "{lower}"
            );
            let ink = if near { spot } else { far_side(spot) };
            let upper_only =
                layer_text(&marked_svg, upper).replace(layer_text(&marked_svg, lower), "");
            assert!(upper_only.contains(hex_of(ink).as_str()), "{upper}");
        }
        // La tête porte sa laine ; le dedans de l'oreille a sa couleur.
        assert!(layer_text(&svg, "head").contains("url(#laine)"));
        assert!(layer_text(&marked_svg, "ear-near").contains(hex_of([42, 36, 34]).as_str()));
        // Sans taches ni laine sur la tête et le bas des pattes, rien de tout
        // cela.
        let (_, _, plain) = drawn(&FLESH);
        assert!(!layer_text(&plain, "head").contains("url(#laine)"));
        assert!(!layer_text(&plain, "leg-front-near-lower").contains("url(#laine)"));
    }

    #[test]
    fn a_long_fleece_is_made_of_filled_locks_and_a_short_one_keeps_its_strokes() {
        // Les mèches pleines : des courbes de laine écrites en coordonnées
        // relatives (« c »), dans le tronc, la frange et l'encolure.
        let locks = |svg: &str, layer: &str| {
            let mut depth = 0;
            layer_text(svg, layer)
                .lines()
                .filter(|line| {
                    depth += line.matches("<g ").count();
                    let own = depth == 1;
                    depth -= line.matches("</g>").count();
                    let data = line
                        .split(" d=\"")
                        .nth(1)
                        .and_then(|rest| rest.split('"').next());
                    own && line.contains("fill=\"url(#laine)\"")
                        && data.is_some_and(|data| data.contains('c'))
                })
                .count()
        };
        let fleece = FLESH.fleece.map(|fleece| Fleece {
            back: 0.32,
            belly: 0.32,
            breech: 0.32,
            chest: 0.32,
            neck: 0.28,
            ..fleece
        });
        let (_, _, long) = drawn(&Flesh { fleece, ..FLESH });
        // Celles de l'encolure pendent dans ses trois nappes.
        let neck: usize = NAPPES.iter().map(|(layer, ..)| locks(&long, layer)).sum();
        let (body, fringe) = (locks(&long, "body"), locks(&long, "sway-2"));
        assert!(
            body > 300 && fringe > 30 && neck > 10,
            "{body} {fringe} {neck}"
        );
        // Ils ont leur ombre et leur lumière ; les fentes du relief quittent
        // le tronc (la cuisse garde les siennes).
        let partings = |svg: &str| {
            let ink = format!("stroke=\"{}\"", hex_of(shade(COAT.wool, PARTING_INK)));
            layer_text(svg, "body").matches(ink.as_str()).count()
        };
        assert!(layer_text(&long, "body").contains(&hex_of(shade(COAT.wool, STRAND_SHADOW.0))));
        // Une laine courte garde ses traits, sans mèches pleines.
        let (_, _, short) = drawn(&FLESH);
        assert_eq!(locks(&short, "body") + locks(&short, "neck"), 0);
        assert!(
            partings(&long) < partings(&short),
            "{} {}",
            partings(&long),
            partings(&short)
        );
    }

    #[test]
    fn a_long_neck_hangs_its_wool_in_three_sheets_from_its_top_line() {
        let fleece = FLESH.fleece.map(|fleece| Fleece {
            back: 0.32,
            belly: 0.32,
            breech: 0.32,
            chest: 0.32,
            neck: 0.28,
            ..fleece
        });
        let (_, _, long) = drawn(&Flesh { fleece, ..FLESH });
        // Ce qu'un calque peint de laine lui-même : ses fonds (des polygones)
        // et ses mèches (des courbes relatives).
        let painted = |svg: &str, layer: &str, curves: bool| {
            let mut depth = 0;
            layer_text(svg, layer)
                .lines()
                .filter(|line| {
                    depth += line.matches("<g ").count();
                    let own = depth == 1;
                    depth -= line.matches("</g>").count();
                    let data = line
                        .split(" d=\"")
                        .nth(1)
                        .and_then(|rest| rest.split('"').next());
                    own && line.contains("fill=\"url(#laine)\"")
                        && data.is_some_and(|data| data.contains('c') == curves)
                })
                .count()
        };
        // L'encolure ne garde ni laine ni mèches à elle : tout pend dans ses
        // nappes, chacune avec son fond et ses mèches.
        assert_eq!(
            painted(&long, "neck", false) + painted(&long, "neck", true),
            0
        );
        let (top, poll) = (pivot(&long, "neck-withers"), pivot(&long, "head"));
        let line = poll - top;
        for (layer, top_name, end_name) in NAPPES {
            assert!(
                painted(&long, layer, false) > 0 && painted(&long, layer, true) > 0,
                "{layer}"
            );
            // Son repère et l'autre bout de sa ligne sont sur le dessus du
            // cou, du garrot à la nuque, et la ligne va vers la nuque.
            let (at, end) = (pivot(&long, layer), pivot(&long, end_name));
            for point in [at, end] {
                assert!(
                    (point - top).cross(line).abs() < 0.02 * line.dot(line),
                    "{layer}"
                );
            }
            assert!((end - at).dot(line) > 0.0, "{layer}");
            assert!(pivot(&long, top_name).y <= at.y + 1e-3, "{layer}");
        }
        // Une laine courte n'a pas de nappes : son encolure tourne d'une pièce.
        let (_, _, short) = drawn(&FLESH);
        assert!(!short.contains("neck-sway-1-end"));
        // La croupe (dans le corps) et la cuisse (dans la jambe) d'une laine
        // longue ont leurs mèches, et leurs tours ; pas celles d'une courte.
        for layer in ["body", "leg-back-near"] {
            assert!(painted(&long, layer, true) > 0, "{layer}");
            assert!(layer_text(&long, layer).contains("q"), "{layer}");
        }
        assert_eq!(painted(&short, "leg-back-near", true), 0);
        // Une mèche est ronde : la lumière douce de sa crête, un trait blanc
        // large d'un tiers de mèche, sur le tronc comme sur les nappes.
        let crest = "stroke=\"#ffffff\" stroke-width=\"";
        let soft = format!("stroke-opacity=\"{:.2}\"", CREST.1);
        for layer in ["body", "neck-sway-2"] {
            assert!(
                layer_text(&long, layer)
                    .lines()
                    .any(|line| line.contains(crest) && line.contains(&soft)),
                "{layer}"
            );
        }
    }

    #[test]
    fn a_neck_sheet_repeats_the_locks_rooted_on_the_edge_it_covers() {
        let fleece = FLESH.fleece.map(|fleece| Fleece {
            back: 0.32,
            belly: 0.32,
            breech: 0.32,
            chest: 0.32,
            neck: 0.28,
            ..fleece
        });
        let (_, _, long) = drawn(&Flesh { fleece, ..FLESH });
        // Les mèches d'une nappe : ses courbes relatives peintes de laine.
        let locks = |layer: &str| -> Vec<String> {
            layer_text(&long, layer)
                .lines()
                .filter(|line| line.contains("fill=\"url(#laine)\"") && line.contains('c'))
                .map(str::to_owned)
                .collect()
        };
        // Le fond d'une nappe déborde sur celle de derrière : elle reprend
        // les mèches de ce bord, les mêmes, pour ne rien y cacher.
        for (behind, ahead) in [
            ("neck-sway-1", "neck-sway-2"),
            ("neck-sway-2", "neck-sway-3"),
        ] {
            let (behind, ahead) = (locks(behind), locks(ahead));
            let shared = ahead.iter().filter(|lock| behind.contains(lock)).count();
            assert!(shared > 0, "aucune mèche reprise");
            assert!(shared < ahead.len() / 2, "{shared} sur {}", ahead.len());
        }
    }

    #[test]
    fn a_curly_faced_breed_has_curls_on_its_mask_and_curly_locks_on_its_topknot() {
        let fleece = FLESH.fleece.map(|fleece| Fleece {
            back: 0.32,
            belly: 0.32,
            breech: 0.32,
            chest: 0.32,
            neck: 0.28,
            legs: (0.14, 0.14),
            head: Some(crate::template::HeadWool {
                topknot: 0.3,
                mask: 0.42,
                behind_eye: 0.11,
                curls: 0.02,
            }),
            ..fleece
        });
        let (_, body, long) = drawn(&Flesh { fleece, ..FLESH });
        // Les boucles du masque : des arcs d'un gris tiré du poil, sur la
        // tête et sur la joue (qui suit la mâchoire).
        let sheen = |svg: &str, layer: &str| {
            layer_text(svg, layer)
                .lines()
                .filter(|line| line.contains("q") && line.contains("stroke-opacity=\"0.50\""))
                .count()
        };
        assert!(sheen(&long, "head") > 0 && sheen(&long, "jaw") > 0);
        // Le toupet : des mèches pleines dans la tête, aucune devant l'œil.
        let head_locks = layer_text(&long, "head")
            .lines()
            .filter(|line| line.contains("fill=\"url(#laine)\"") && line.contains('c'))
            .count();
        assert!(head_locks > 5, "{head_locks}");
        let eye = centroid(&body.eye_lids);
        let reach = body
            .eye_lids
            .iter()
            .map(|point| (*point - eye).length())
            .fold(0.0, f32::max);
        let (_, rows) = topknot_strands(&body, &smooth(&body.hood, 8), 1.0);
        assert!(rows.iter().flatten().count() > 5);
        for strand in rows.iter().flatten() {
            for point in &strand.outline {
                assert!((*point - eye).length() > 0.8 * reach, "{point:?} {eye:?}");
            }
        }
        // Un poil lisse n'a pas de boucles ; une laine courte, pas de mèches
        // au toupet.
        let (_, _, smooth_face) = drawn(&FLESH);
        assert_eq!(sheen(&smooth_face, "head") + sheen(&smooth_face, "jaw"), 0);
    }

    #[test]
    fn numbers_in_tenths_are_written_as_short_as_they_read() {
        let mut text = String::new();
        write_tenths(&mut text, &[0, 4, -12, 30, -5, 123]);
        assert_eq!(text, "0 .4-1.2 3-.5 12.3");
    }

    #[test]
    fn a_stroke_cut_by_the_line_of_the_fringe_meets_itself_there() {
        let point = |x: f32, y: f32| Vec2::new(x, y);
        // Un trait qui descend à travers la ligne : le morceau du dessous
        // part de la ligne même, celui du dessus s'arrête une demi-largeur
        // avant.
        let down = vec![
            point(1.0, 0.0),
            point(1.0, 4.0),
            point(1.0, 8.0),
            point(1.0, 10.0),
        ];
        let (above, below) = cut_at(&[down], 6.0, 0.5);
        assert_eq!((above.len(), below.len()), (1, 1));
        assert!((below[0][0] - point(1.0, 6.0)).length() < 1e-5);
        assert!((below[0][below[0].len() - 1] - point(1.0, 10.0)).length() < 1e-5);
        assert!((above[0][0] - point(1.0, 0.0)).length() < 1e-5);
        assert!((above[0][above[0].len() - 1] - point(1.0, 5.5)).length() < 1e-5);
        // Un trait qui plonge sous la ligne puis remonte : trois morceaux,
        // chacun de ceux du dessus raccourci du seul côté de la ligne.
        let dip = vec![point(0.0, 0.0), point(4.0, 8.0), point(8.0, 0.0)];
        let (above, below) = cut_at(&[dip], 4.0, 0.5);
        assert_eq!((above.len(), below.len()), (2, 1));
        assert!((below[0][0] - point(2.0, 4.0)).length() < 1e-5);
        assert!((below[0][below[0].len() - 1] - point(6.0, 4.0)).length() < 1e-5);
        assert!((above[0][0] - point(0.0, 0.0)).length() < 1e-5);
        let step = 0.5 / 5.0_f32.sqrt();
        assert!((above[0][1] - point(2.0 - step, 4.0 - 2.0 * step)).length() < 1e-5);
        assert!((above[1][0] - point(6.0 + step, 4.0 - 2.0 * step)).length() < 1e-5);
        assert!((above[1][1] - point(8.0, 0.0)).length() < 1e-5);
        // Tout au-dessus, ou tout dessous : le trait reste entier.
        let high = vec![point(0.0, 0.0), point(3.0, 1.0)];
        let low = vec![point(0.0, 7.0), point(3.0, 9.0)];
        let (above, below) = cut_at(&[high.clone(), low.clone()], 5.0, 0.5);
        assert_eq!((above, below), (vec![high], vec![low]));
    }

    #[test]
    fn a_lock_cut_at_the_fringe_keeps_a_straight_edge_and_its_strokes_stop_with_it() {
        let point = |x: f32, y: f32| Vec2::new(x, y);
        // Une mèche coupée à la hauteur 5 : des points serrés le long de la
        // coupe (la courbe lisse n'y bombe pas au-delà).
        let lock = vec![
            point(0.0, 0.0),
            point(1.0, 0.0),
            point(1.0, 10.0),
            point(0.0, 10.0),
        ];
        let cut = clip(&lock, point(0.0, 5.0), point(0.0, 1.0));
        let flat = flat_cut(cut, 5.0, 0.1);
        let along: Vec<&Vec2> = flat.iter().filter(|p| (p.y - 5.0).abs() < 1e-3).collect();
        assert!(along.len() >= 10, "{}", along.len());
        assert!(flat.iter().all(|p| p.y <= 5.0 + 1e-3));
        // Un trait qui sort d'une mèche rognée s'arrête à son bord.
        let line = vec![
            point(0.5, 1.0),
            point(0.5, 4.0),
            point(0.5, 7.0),
            point(0.5, 9.0),
        ];
        let runs = runs_within(&line, &|p| covers(&flat, p, 0.05));
        assert_eq!(runs, vec![vec![point(0.5, 1.0), point(0.5, 4.0)]]);
        assert!(covers(&flat, point(1.02, 2.0), 0.05));
        assert!(!covers(&flat, point(1.2, 2.0), 0.05));
    }

    /// Une mèche droite qui pend d'ici jusqu'à cette hauteur.
    fn hanging_lock(x: f32, from: f32, to: f32) -> Strand {
        Strand {
            outline: vec![
                Vec2::new(x - 0.5, from),
                Vec2::new(x + 0.5, from),
                Vec2::new(x, to),
            ],
            edges: [Vec::new(), Vec::new()],
            crest: Vec::new(),
            turns: Vec::new(),
            clump: 0.0,
            base: Vec::new(),
            base_edges: [Vec::new(), Vec::new()],
            base_turns: Vec::new(),
        }
    }

    #[test]
    fn a_leg_takes_the_locks_of_the_fringe_that_hang_within_its_reach() {
        // La ligne de la frange à 10 ; une patte de devant droite à 50, de 8
        // à 30 ; une patte de derrière loin de toute mèche. Les mèches
        // pendent jusqu'à 22 : douze sous la ligne, la patte en prend à six
        // de chaque côté.
        let level = 10.0;
        let fore = (Vec2::new(50.0, 8.0), Vec2::new(50.0, 30.0));
        let hind = (Vec2::new(0.0, 8.0), Vec2::new(-8.0, 30.0));
        let at = [40.0, 46.0, 49.0, 51.0, 54.0, 60.0];
        let mut rows = vec![
            at.iter()
                .map(|&x| hanging_lock(x, 4.0, 22.0))
                .collect::<Vec<_>>(),
            // Une mèche qui ne descend pas sous la ligne reste au tronc.
            vec![hanging_lock(50.5, 2.0, 9.0)],
        ];
        let tips = |rows: &[Vec<Strand>]| -> Vec<f32> {
            rows.iter()
                .flatten()
                .map(|strand| tip_of(strand).unwrap().x)
                .collect()
        };
        let (free, pieces) = fringe_pieces(&rows, level, (12.0, 1.0), [hind, fore]);
        assert_eq!(tips(&free), [40.0, 60.0, 50.5]);
        assert_eq!(pieces.len(), 2);
        let (behind, ahead) = (&pieces[0], &pieces[1]);
        assert_eq!((behind.name, behind.marker), FRINGES[1][0]);
        assert_eq!((ahead.name, ahead.marker), FRINGES[1][1]);
        assert_eq!(tips(&behind.rows), [46.0, 49.0]);
        assert_eq!(tips(&ahead.rows), [51.0, 54.0]);
        // Chaque morceau garde ses rangées, et la patte le touche au bas de
        // ce qui pend là.
        assert_eq!(behind.rows.len(), rows.len());
        assert_eq!(
            (behind.at, ahead.at),
            (Vec2::new(50.0, 22.0), Vec2::new(50.0, 22.0))
        );
        // Une frange qui descend plus bas que l'articulation de la patte :
        // elle la touche à l'articulation.
        rows[0] = at.iter().map(|&x| hanging_lock(x, 4.0, 36.0)).collect();
        let (_, pieces) = fringe_pieces(&rows, level, (12.0, 1.0), [hind, fore]);
        assert_eq!(pieces[0].at, Vec2::new(50.0, 30.0));
        // Une frange trop courte près de la patte : pas de morceau.
        rows[0] = at.iter().map(|&x| hanging_lock(x, 4.0, 10.5)).collect();
        let (free, pieces) = fringe_pieces(&rows, level, (12.0, 1.0), [hind, fore]);
        assert!(pieces.is_empty());
        assert_eq!(free.iter().flatten().count(), 7);
    }

    #[test]
    fn a_long_fringe_parts_into_pieces_around_the_fore_leg_and_a_short_one_does_not() {
        let fleece = FLESH.fleece.map(|fleece| Fleece {
            back: 0.32,
            belly: 0.32,
            breech: 0.32,
            chest: 0.32,
            neck: 0.28,
            ..fleece
        });
        let (_, _, long) = drawn(&Flesh { fleece, ..FLESH });
        let level = pivot(&long, "sway-2").y;
        // Derrière et devant l'antérieur qu'on voit : chacun pend de la
        // ligne de la frange, et la patte le touche entre le coude et le
        // genou, sur sa ligne, sous la frange.
        let (elbow, carpus) = (
            pivot(&long, "leg-front-near"),
            pivot(&long, "leg-front-near-lower"),
        );
        for [name, marker] in [
            ["fringe-3", "fringe-3-leg-front-near"],
            ["fringe-4", "fringe-4-leg-front-near"],
        ] {
            assert!(long.contains(&format!("<g id=\"{name}\"")), "{name}");
            assert!((pivot(&long, name).y - level).abs() < 0.02);
            let at = pivot(&long, marker);
            assert!(at.y > level + 3.0 && at.y <= carpus.y + 0.02, "{at:?}");
            let along = (at.y - elbow.y) / (carpus.y - elbow.y);
            assert!((at.x - elbow.lerp(carpus, along).x).abs() < 0.02, "{at:?}");
        }
        // Chaque morceau a ses mèches, et la frange libre garde les siennes.
        let locks = |layer: &str| {
            layer_text(&long, layer)
                .matches("fill=\"url(#laine)\"")
                .count()
        };
        let (free, behind, ahead) = (locks("sway-2"), locks("fringe-3"), locks("fringe-4"));
        assert!(
            behind >= 3 && ahead >= 3 && free > 30,
            "{free} {behind} {ahead}"
        );
        // Une laine courte reste d'un bloc.
        let (_, _, short) = drawn(&FLESH);
        assert!(!short.contains("id=\"fringe-"));
    }
}
