//! Le modelé : de quoi poser la lumière et l'ombre sur les morceaux d'un
//! dessin à plat, sans jamais déborder de leur contour.
//!
//! Tout est fait de formes et de traits à demi transparents, blancs pour la
//! lumière, sombres pour l'ombre : ils vont sur n'importe quelle couleur de
//! poil, et suivent le morceau qui les porte quand il bouge. La lumière vient
//! d'en haut : un animal qui se retourne est dessiné en miroir, et une
//! lumière venue de devant ou de derrière changerait de côté avec lui.

use super::body::clip;
use crate::Vec2;

/// Le centre d'un ensemble de points.
#[must_use]
pub(super) fn centroid(points: &[Vec2]) -> Vec2 {
    let count = points.len().max(1) as f32;
    points.iter().fold(Vec2::ZERO, |sum, &point| sum + point) * (1.0 / count)
}

/// Ce qu'un contour fermé garde de lui-même dans une forme convexe : leur
/// intersection (le contour peut être creux, la forme non).
#[must_use]
pub(super) fn convex_clip(subject: &[Vec2], convex: &[Vec2]) -> Vec<Vec2> {
    let middle = centroid(convex);
    let mut kept = subject.to_vec();
    for index in 0..convex.len() {
        if kept.len() < 3 {
            return Vec::new();
        }
        let (from, to) = (convex[index], convex[(index + 1) % convex.len()]);
        if (to - from).length() < 1e-9 {
            continue;
        }
        let mut outward = (to - from).perp();
        if outward.dot(middle - from) > 0.0 {
            outward = -outward;
        }
        kept = clip(&kept, from, outward);
    }
    kept
}

/// Une ellipse : son milieu, ses deux demi-axes, et la direction du premier.
#[must_use]
pub(super) fn ellipse(center: Vec2, radii: (f32, f32), toward: Vec2, steps: usize) -> Vec<Vec2> {
    let first = toward.normalize_or_zero();
    let second = first.perp();
    (0..steps.max(3))
        .map(|step| {
            let angle = step as f32 * std::f32::consts::TAU / steps.max(3) as f32;
            center + first * (radii.0 * angle.cos()) + second * (radii.1 * angle.sin())
        })
        .collect()
}

/// La courbe lisse ouverte qui passe par ces points, en `steps` points de
/// l'un au suivant (ses deux bouts sont les deux points extrêmes).
#[must_use]
pub(super) fn open_curve(points: &[Vec2], steps: usize) -> Vec<Vec2> {
    let count = points.len();
    if count < 3 {
        return points.to_vec();
    }
    let steps = steps.max(1);
    let at = |index: isize| points[index.clamp(0, count as isize - 1) as usize];
    let mut curve = Vec::with_capacity((count - 1) * steps + 1);
    for index in 0..count - 1 {
        let i = index as isize;
        let (before, from, to, after) = (at(i - 1), at(i), at(i + 1), at(i + 2));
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
    curve.push(points[count - 1]);
    curve
}

/// Le côté de devant d'une patte, en chaque point de sa ligne du milieu :
/// la ligne descend la patte, et l'animal regarde vers la droite.
fn front(middle: &[(Vec2, f32)], index: usize) -> Vec2 {
    let last = middle.len() - 1;
    let along = middle[(index + 1).min(last)].0 - middle[index.saturating_sub(1)].0;
    let length = along.length().max(1e-6);
    // `tube` habille la ligne à sa gauche, puis à sa droite : en descendant
    // la patte, sa gauche est l'arrière.
    -Vec2::new(-along.y / length, along.x / length)
}

/// Une ligne le long d'une patte (ou d'un morceau de patte), à `side` de
/// sa demi-épaisseur vers l'avant (1 : son bord de devant ; -1 : celui de
/// derrière).
#[must_use]
pub(super) fn along_leg(middle: &[(Vec2, f32)], side: f32) -> Vec<Vec2> {
    (0..middle.len())
        .map(|index| middle[index].0 + front(middle, index) * (side * middle[index].1))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(outline: &[Vec2]) -> f32 {
        0.5 * (0..outline.len())
            .map(|index| outline[index].cross(outline[(index + 1) % outline.len()]))
            .sum::<f32>()
            .abs()
    }

    #[test]
    fn a_hollow_shape_clipped_by_a_convex_one_keeps_their_common_part() {
        // Un « C » de 3 sur 3 dont l'encoche fait 1 sur 2, dans un carré de
        // 2 sur 2 posé sur son coin d'en haut à gauche.
        let c = vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(3.0, 0.0),
            Vec2::new(3.0, 1.0),
            Vec2::new(1.0, 1.0),
            Vec2::new(1.0, 2.0),
            Vec2::new(3.0, 2.0),
            Vec2::new(3.0, 3.0),
            Vec2::new(0.0, 3.0),
        ];
        let square = [
            Vec2::new(0.0, 0.0),
            Vec2::new(2.0, 0.0),
            Vec2::new(2.0, 2.0),
            Vec2::new(0.0, 2.0),
        ];
        let common = convex_clip(&c, &square);
        // Tout le carré, moins l'encoche (1 sur 1 dans le carré).
        assert!((area(&common) - 3.0).abs() < 1e-4, "{}", area(&common));
        for point in &common {
            assert!(point.x > -1e-4 && point.x < 2.0 + 1e-4 && point.y < 2.0 + 1e-4);
        }
        // Une forme qui ne touche pas le contour ne garde rien.
        let far = square.map(|point| point + Vec2::new(10.0, 0.0));
        assert!(convex_clip(&c, &far).len() < 3);
    }

    #[test]
    fn an_open_curve_runs_through_its_points_from_the_first_to_the_last() {
        let points = [
            Vec2::new(0.0, 0.0),
            Vec2::new(2.0, 1.0),
            Vec2::new(4.0, 0.0),
            Vec2::new(6.0, 2.0),
        ];
        let curve = open_curve(&points, 5);
        assert_eq!(curve.len(), 16);
        assert_eq!(curve[0], points[0]);
        assert_eq!(curve[15], points[3]);
        for (index, point) in points.iter().enumerate().take(3) {
            assert!((curve[index * 5] - *point).length() < 1e-5);
        }
    }

    #[test]
    fn the_front_of_a_leg_is_toward_the_head() {
        // Une patte qui descend ; l'animal regarde vers la droite.
        let middle = [
            (Vec2::new(0.0, -30.0), 3.0),
            (Vec2::new(0.5, -20.0), 2.0),
            (Vec2::new(0.4, 0.0), 1.8),
        ];
        let front = along_leg(&middle, 1.0);
        let back = along_leg(&middle, -1.0);
        for index in 0..middle.len() {
            assert!(front[index].x > middle[index].0.x && back[index].x < middle[index].0.x);
            let width = (front[index] - back[index]).length();
            assert!((width - 2.0 * middle[index].1).abs() < 1e-4, "{width}");
        }
    }

    #[test]
    fn an_ellipse_has_the_axes_it_is_given() {
        let shape = ellipse(Vec2::new(1.0, 1.0), (3.0, 1.0), Vec2::new(0.0, 2.0), 32);
        let tall = shape.iter().map(|p| (p.y - 1.0).abs()).fold(0.0, f32::max);
        let wide = shape.iter().map(|p| (p.x - 1.0).abs()).fold(0.0, f32::max);
        assert!((tall - 3.0).abs() < 1e-4 && (wide - 1.0).abs() < 1e-2);
    }
}
