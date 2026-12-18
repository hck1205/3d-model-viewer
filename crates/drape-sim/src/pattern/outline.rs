use glam::Vec2;

/// A flat pattern piece: a closed outline in metres, counter-clockwise.
///
/// Edge `i` runs from corner `i` to corner `i + 1` (wrapping), so seams can
/// name the edges they join.
#[derive(Debug, Clone, PartialEq)]
pub struct Pattern {
    pub name: String,
    pub corners: Vec<Vec2>,
}

impl Pattern {
    /// Takes the corners in either winding; they are stored counter-clockwise
    /// so that the pattern's front faces +Z.
    pub fn new(name: impl Into<String>, mut corners: Vec<Vec2>) -> Self {
        if signed_area(&corners) < 0.0 {
            corners.reverse();
        }
        Self {
            name: name.into(),
            corners,
        }
    }

    pub fn edge_count(&self) -> usize {
        self.corners.len()
    }

    /// Start and end corner of edge `index`.
    pub fn edge(&self, index: usize) -> (Vec2, Vec2) {
        (self.corners[index], self.corners[(index + 1) % self.corners.len()])
    }

    pub fn edge_length(&self, index: usize) -> f32 {
        let (start, end) = self.edge(index);
        start.distance(end)
    }

    pub fn area(&self) -> f32 {
        signed_area(&self.corners).abs()
    }

    /// Even-odd rule; points exactly on the outline may go either way.
    pub fn contains(&self, point: Vec2) -> bool {
        let mut inside = false;
        for index in 0..self.edge_count() {
            let (a, b) = self.edge(index);
            if (a.y > point.y) != (b.y > point.y) {
                let crossing_x = a.x + (point.y - a.y) / (b.y - a.y) * (b.x - a.x);
                if point.x < crossing_x {
                    inside = !inside;
                }
            }
        }
        inside
    }

    /// Distance from `point` to the nearest point of the outline.
    pub fn distance_to_outline(&self, point: Vec2) -> f32 {
        (0..self.edge_count())
            .map(|index| {
                let (a, b) = self.edge(index);
                distance_to_segment(point, a, b)
            })
            .fold(f32::INFINITY, f32::min)
    }

    pub fn bounds(&self) -> (Vec2, Vec2) {
        let min = self.corners.iter().copied().fold(Vec2::INFINITY, Vec2::min);
        let max = self.corners.iter().copied().fold(Vec2::NEG_INFINITY, Vec2::max);
        (min, max)
    }
}

/// Shoelace formula: positive for counter-clockwise polygons.
fn signed_area(corners: &[Vec2]) -> f32 {
    let count = corners.len();
    (0..count)
        .map(|i| corners[i].perp_dot(corners[(i + 1) % count]))
        .sum::<f32>()
        * 0.5
}

fn distance_to_segment(point: Vec2, start: Vec2, end: Vec2) -> f32 {
    let axis = end - start;
    let length_squared = axis.length_squared();
    let t = if length_squared > 0.0 {
        ((point - start).dot(axis) / length_squared).clamp(0.0, 1.0)
    } else {
        0.0
    };
    point.distance(start + axis * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit_square() -> Pattern {
        Pattern::new("square", vec![Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y])
    }

    /// An L: the unit square minus its top-right quarter.
    fn l_shape() -> Pattern {
        let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 0.5), (0.5, 0.5), (0.5, 1.0), (0.0, 1.0)];
        Pattern::new("L", corners.map(|(x, y)| Vec2::new(x, y)).to_vec())
    }

    #[test]
    fn clockwise_input_is_stored_counter_clockwise() {
        let clockwise = Pattern::new("square", vec![Vec2::ZERO, Vec2::Y, Vec2::ONE, Vec2::X]);
        assert!(signed_area(&clockwise.corners) > 0.0);
        assert_eq!(clockwise.area(), 1.0);
    }

    #[test]
    fn edges_wrap_around_to_the_first_corner() {
        let square = unit_square();
        assert_eq!(square.edge_count(), 4);
        assert_eq!(square.edge(3), (Vec2::Y, Vec2::ZERO));
        assert_eq!(square.edge_length(0), 1.0);
    }

    #[test]
    fn containment_handles_concave_outlines() {
        let shape = l_shape();
        assert!(shape.contains(Vec2::new(0.25, 0.75)));
        assert!(!shape.contains(Vec2::new(0.75, 0.75)));
        assert!(!shape.contains(Vec2::new(1.5, 0.25)));
        assert_eq!(shape.area(), 0.75);
    }

    #[test]
    fn distance_to_outline_is_to_the_nearest_edge() {
        let square = unit_square();
        assert!((square.distance_to_outline(Vec2::new(0.5, 0.2)) - 0.2).abs() < 1e-6);
        assert!((square.distance_to_outline(Vec2::new(2.0, 1.0)) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn bounds_enclose_every_corner() {
        assert_eq!(l_shape().bounds(), (Vec2::ZERO, Vec2::ONE));
    }
}
