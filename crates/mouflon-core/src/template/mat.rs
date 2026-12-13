//! Le matelas de sous-laine, vu de côté : la peau du corps épaissie de la
//! hauteur à laquelle la laine se tient debout.
//!
//! La sous-laine pousse partout sur la peau et monte d'une même hauteur :
//! le dehors du matelas est l'ensemble des points à cette distance de la
//! peau, au plus. Il comble les creux de la peau plus étroits que deux fois
//! sa hauteur (entre la queue et la fesse, au garrot) et arrondit ses bosses.
//! Une base de mèche s'y tient dans le sens où le dehors est le plus proche ;
//! une mèche qui retombe s'y couche à la profondeur où elle sort de sa base.
//!
//! Les distances se lisent sur une grille fine (un quart de centimètre pour
//! un mouton), par la transformée en distance exacte de Felzenszwalb et
//! Huttenlocher (2012), une rangée puis une colonne à la fois.

use crate::Vec2;

/// Le pas de la grille, en unités du dessin.
const STEP: f32 = 0.25;

/// La profondeur sous le dehors du matelas, point par point.
pub(super) struct Field {
    origin: Vec2,
    columns: usize,
    rows: usize,
    /// La distance de chaque case au dehors du matelas (0 hors du matelas).
    depth: Vec<f32>,
}

impl Field {
    /// Le matelas de hauteur `height` sur la peau faite de ces morceaux (des
    /// contours fermés), sur la boîte `low`–`high` agrandie de `margin`.
    #[cfg(test)]
    pub(super) fn new(
        pieces: &[Vec<Vec2>],
        height: f32,
        bounds: (Vec2, Vec2),
        margin: f32,
    ) -> Self {
        Self::varying(pieces, &|_| height, height, bounds, margin)
    }

    /// Le matelas dont la hauteur change d'un endroit à l'autre (`height`,
    /// lue en chaque case ; `highest` au plus) : la sous-laine monte moins
    /// haut là où les mèches sont plus courtes.
    pub(super) fn varying(
        pieces: &[Vec<Vec2>],
        height: &dyn Fn(Vec2) -> f32,
        highest: f32,
        (low, high): (Vec2, Vec2),
        margin: f32,
    ) -> Self {
        let grow = margin + highest + 2.0 * STEP;
        let origin = low - Vec2::new(grow, grow);
        let columns = (((high.x - low.x) + 2.0 * grow) / STEP).ceil().max(1.0) as usize + 1;
        let rows = (((high.y - low.y) + 2.0 * grow) / STEP).ceil().max(1.0) as usize + 1;
        let skin = raster(pieces, origin, columns, rows);
        // Hors de la peau, la distance à la peau ; le matelas est ce qui en est
        // à `height` au plus.
        let outside = squared_distance(&skin, columns, rows);
        let open: Vec<bool> = outside
            .iter()
            .enumerate()
            .map(|(index, &d)| {
                let (row, column) = (index / columns, index % columns);
                let center =
                    origin + Vec2::new((column as f32 + 0.5) * STEP, (row as f32 + 0.5) * STEP);
                d > (height(center) / STEP).powi(2)
            })
            .collect();
        // Dans le matelas, la distance à son dehors.
        let inside = squared_distance(&open, columns, rows);
        let depth = inside.into_iter().map(|d| d.sqrt() * STEP).collect();
        Self {
            origin,
            columns,
            rows,
            depth,
        }
    }

    /// La profondeur d'un point sous le dehors du matelas (0 dehors).
    pub(super) fn depth(&self, point: Vec2) -> f32 {
        let at = (point - self.origin) / STEP;
        let (x, y) = (at.x.floor(), at.y.floor());
        let (fx, fy) = (at.x - x, at.y - y);
        let cell = |dx: f32, dy: f32| {
            let (cx, cy) = (x + dx, y + dy);
            if cx < 0.0 || cy < 0.0 {
                return 0.0;
            }
            let (cx, cy) = (cx as usize, cy as usize);
            if cx >= self.columns || cy >= self.rows {
                0.0
            } else {
                self.depth[cy * self.columns + cx]
            }
        };
        let top = cell(0.0, 0.0) * (1.0 - fx) + cell(1.0, 0.0) * fx;
        let bottom = cell(0.0, 1.0) * (1.0 - fx) + cell(1.0, 1.0) * fx;
        top * (1.0 - fy) + bottom * fy
    }

    /// Le sens du dehors du matelas le plus proche, depuis ce point (nul là
    /// où deux dehors sont aussi proches l'un que l'autre).
    pub(super) fn outward(&self, point: Vec2) -> Vec2 {
        let h = STEP;
        let gradient = Vec2::new(
            self.depth(point + Vec2::new(h, 0.0)) - self.depth(point - Vec2::new(h, 0.0)),
            self.depth(point + Vec2::new(0.0, h)) - self.depth(point - Vec2::new(0.0, h)),
        );
        (-gradient).normalize_or_zero()
    }
}

/// Les cases dont le centre est sur la peau : la réunion des morceaux, une
/// rangée à la fois (les morceaux se recouvrent).
fn raster(pieces: &[Vec<Vec2>], origin: Vec2, columns: usize, rows: usize) -> Vec<bool> {
    let mut cells = vec![false; columns * rows];
    let mut crossings = Vec::new();
    for row in 0..rows {
        let y = origin.y + (row as f32 + 0.5) * STEP;
        for piece in pieces {
            crossings.clear();
            for k in 0..piece.len() {
                let (a, b) = (piece[k], piece[(k + 1) % piece.len()]);
                if (a.y > y) != (b.y > y) {
                    crossings.push(a.x + (y - a.y) * (b.x - a.x) / (b.y - a.y));
                }
            }
            crossings.sort_by(f32::total_cmp);
            for &[enter, leave] in crossings.as_chunks::<2>().0 {
                let first = ((enter - origin.x) / STEP - 0.5).ceil().max(0.0) as usize;
                let last = ((leave - origin.x) / STEP - 0.5).floor();
                if last < 0.0 {
                    continue;
                }
                let last = (last as usize).min(columns - 1);
                for column in first..=last {
                    cells[row * columns + column] = true;
                }
            }
        }
    }
    cells
}

/// Le carré de la distance de chaque case à la plus proche des cases
/// marquées, en cases (l'infini s'il n'y en a aucune).
fn squared_distance(marked: &[bool], columns: usize, rows: usize) -> Vec<f32> {
    let mut grid: Vec<f32> = marked
        .iter()
        .map(|&on| if on { 0.0 } else { f32::INFINITY })
        .collect();
    let mut line = Vec::new();
    let mut out = Vec::new();
    for column in 0..columns {
        line.clear();
        line.extend((0..rows).map(|row| grid[row * columns + column]));
        lower_envelope(&line, &mut out);
        for row in 0..rows {
            grid[row * columns + column] = out[row];
        }
    }
    for row in 0..rows {
        line.clear();
        line.extend_from_slice(&grid[row * columns..(row + 1) * columns]);
        lower_envelope(&line, &mut out);
        grid[row * columns..(row + 1) * columns].copy_from_slice(&out);
    }
    grid
}

/// La transformée d'une rangée : pour chaque case p, le plus petit
/// (p − q)² + f(q), par l'enveloppe basse des paraboles.
fn lower_envelope(f: &[f32], out: &mut Vec<f32>) {
    let n = f.len();
    out.clear();
    out.resize(n, f32::INFINITY);
    let mut hulls: Vec<usize> = Vec::with_capacity(n);
    let mut starts: Vec<f32> = Vec::with_capacity(n + 1);
    for q in 0..n {
        if !f[q].is_finite() {
            continue;
        }
        loop {
            let Some(&last) = hulls.last() else {
                hulls.push(q);
                starts.push(f32::NEG_INFINITY);
                break;
            };
            let s = ((f[q] + (q * q) as f32) - (f[last] + (last * last) as f32))
                / (2.0 * (q as f32 - last as f32));
            if s <= *starts.last().unwrap_or(&f32::NEG_INFINITY) {
                hulls.pop();
                starts.pop();
            } else {
                hulls.push(q);
                starts.push(s);
                break;
            }
        }
    }
    if hulls.is_empty() {
        return;
    }
    let mut k = 0;
    for (p, value) in out.iter_mut().enumerate() {
        while k + 1 < hulls.len() && starts[k + 1] < p as f32 {
            k += 1;
        }
        let q = hulls[k];
        let d = p as f32 - q as f32;
        *value = d * d + f[q];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(low: Vec2, side: f32) -> Vec<Vec2> {
        vec![
            low,
            low + Vec2::new(side, 0.0),
            low + Vec2::new(side, side),
            low + Vec2::new(0.0, side),
        ]
    }

    #[test]
    fn the_mat_lies_its_height_above_the_skin_and_fills_the_narrow_hollows() {
        // Deux carrés de peau côte à côte, séparés d'une fente de 2.
        let left = square(Vec2::new(0.0, 0.0), 20.0);
        let right = square(Vec2::new(22.0, 0.0), 20.0);
        let pieces = vec![left, right];
        let field = Field::new(
            &pieces,
            3.0,
            (Vec2::new(0.0, 0.0), Vec2::new(42.0, 20.0)),
            1.0,
        );
        // Au milieu du flanc gauche, à 5 de son bord du haut : 5 + 3 sous le
        // dehors du matelas, qui sort par le haut.
        let deep = field.depth(Vec2::new(10.0, 5.0));
        assert!((deep - 8.0).abs() < 0.3, "{deep}");
        let up = field.outward(Vec2::new(10.0, 5.0));
        assert!(up.y < -0.95, "{up:?}");
        // Dans la fente, la laine comble : on y est encore bien sous le dehors,
        // qui est au-dessus.
        let slot = field.depth(Vec2::new(21.0, 10.0));
        assert!(slot > 9.0, "{slot}");
        assert!(field.outward(Vec2::new(21.0, 4.0)).y < -0.9);
        // À la hauteur du matelas au-dessus de la peau, on est au dehors.
        assert!(field.depth(Vec2::new(10.0, -3.0)) < 0.3);
        assert!(field.depth(Vec2::new(10.0, -5.0)) < 1e-6);
    }
}
