use glam::{Vec2, Vec3};

use super::{Garment, Piece, Placement, Seam, SeamEdge};
use crate::Pattern;

/// Outline of one panel (front and back share it), in metres from the
/// centre of the hem. Counter-clockwise from the left of the hem.
const PANEL: [(f32, f32); 12] = [
    (-0.33, 0.00), // 0: hem →
    (0.33, 0.00),  // 1: right side seam ↑
    (0.33, 0.44),  // 2: right armhole
    (0.20, 0.62),  // 3
    (0.17, 0.75),  // 4: right shoulder seam
    (0.08, 0.77),  // 5: neckline
    (0.04, 0.73),  // 6
    (-0.04, 0.73), // 7
    (-0.08, 0.77), // 8: left shoulder seam
    (-0.17, 0.75), // 9: left armhole
    (-0.20, 0.62), // 10
    (-0.33, 0.44), // 11: left side seam ↓
];
const RIGHT_SIDE: usize = 1;
const RIGHT_SHOULDER: usize = 4;
const LEFT_SHOULDER: usize = 8;
const LEFT_SIDE: usize = 11;

/// Height of the hem when the panels are first placed: high enough that the
/// shoulder seams start clearly above the shoulders (top at 1.50 m).
const HEM_HEIGHT: f32 = 0.80;
/// Radius of the cylinder the panels are wrapped on: clear of the torso
/// (0.22 m at the hips) and of the arms below the armholes.
const WRAP_RADIUS: f32 = 0.26;

/// A straight sleeveless top: identical front and back panels sewn at the
/// sides and shoulders, sized for [`mannequin`](crate::mannequin).
pub fn sleeveless_top() -> Garment {
    let (front, back) = (0, 1);
    // The back faces away, so its left edges sit on the body's right.
    let sew = |front_edge, back_edge| Seam::new(SeamEdge::new(front, front_edge), SeamEdge::new(back, back_edge));
    Garment {
        pieces: vec![
            Piece {
                pattern: panel("front"),
                placement: wrapped(0.0),
            },
            Piece {
                pattern: panel("back"),
                placement: wrapped(std::f32::consts::PI),
            },
        ],
        seams: vec![
            sew(RIGHT_SIDE, LEFT_SIDE),
            sew(LEFT_SIDE, RIGHT_SIDE),
            sew(RIGHT_SHOULDER, LEFT_SHOULDER),
            sew(LEFT_SHOULDER, RIGHT_SHOULDER),
        ],
    }
}

fn panel(name: &str) -> Pattern {
    Pattern::new(name, PANEL.map(|(x, y)| Vec2::new(x, y)).to_vec())
}

fn wrapped(yaw: f32) -> Placement {
    Placement::Wrapped {
        axis: Vec3::new(0.0, HEM_HEIGHT, 0.0),
        radius: WRAP_RADIUS,
        yaw,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_is_left_right_symmetric() {
        let pattern = panel("panel");
        for corner in &pattern.corners {
            let mirrored = Vec2::new(-corner.x, corner.y);
            assert!(
                pattern.corners.iter().any(|c| c.abs_diff_eq(mirrored, 1e-6)),
                "{corner}"
            );
        }
    }

    #[test]
    fn seams_join_edges_on_the_same_side_of_the_body() {
        let sewn = sleeveless_top().sew(0.03);
        for [a, b] in &sewn.stitches {
            let (a, b) = (sewn.cloth.positions[*a as usize], sewn.cloth.positions[*b as usize]);
            // Mirror images through the side plane: same side, same height.
            assert!((a.x - b.x).abs() < 1e-5 && (a.y - b.y).abs() < 1e-5, "{a} vs {b}");
            assert!((a.z + b.z).abs() < 1e-5, "{a} vs {b}");
        }
    }

    #[test]
    fn side_seams_start_close_together() {
        let sewn = sleeveless_top().sew(0.03);
        let gap = |[a, b]: [u32; 2]| sewn.cloth.positions[a as usize].distance(sewn.cloth.positions[b as usize]);
        let side_gap = sewn
            .stitches
            .iter()
            .map(|&pair| gap(pair))
            .fold(f32::INFINITY, f32::min);
        // Flat panels in front of and behind the body would start 0.4 m apart.
        assert!(side_gap < 0.2, "{side_gap}");
    }

    #[test]
    fn panels_start_clear_of_the_mannequin() {
        let body = crate::mannequin();
        let sewn = sleeveless_top().sew(0.03);
        for position in &sewn.cloth.positions {
            let mut point = glam::Vec3A::from(*position);
            assert!(
                body.push_out(&mut point, 0.0).is_none(),
                "{position} starts inside the body"
            );
        }
    }
}
