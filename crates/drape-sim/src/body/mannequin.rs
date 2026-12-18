use glam::Vec3A;

use super::{Body, Collider};

/// A neutral standing figure, about 1.8 m tall, feet on the floor at y = 0,
/// in the A-pose used for fitting: arms about 45° from the body, so side
/// seams can close between arm and torso. Built from capsules so collisions
/// stay exact and cheap. A placeholder until real avatars are imported.
pub fn mannequin() -> Body {
    let capsule = |start: [f32; 3], end: [f32; 3], radius| Collider::Capsule {
        start: Vec3A::from_array(start),
        end: Vec3A::from_array(end),
        radius,
    };
    let mirrored = |start: [f32; 3], end: [f32; 3], radius| {
        let flip = |[x, y, z]: [f32; 3]| [-x, y, z];
        [capsule(start, end, radius), capsule(flip(start), flip(end), radius)]
    };

    let mut colliders = vec![
        Collider::floor(),
        // Head and neck.
        Collider::Sphere {
            center: Vec3A::new(0.0, 1.70, 0.0),
            radius: 0.10,
        },
        capsule([0.0, 1.46, 0.0], [0.0, 1.60, 0.0], 0.055),
        // Shoulder line, chest, waist and hips.
        capsule([-0.17, 1.44, 0.0], [0.17, 1.44, 0.0], 0.06),
        capsule([-0.08, 1.30, 0.01], [0.08, 1.30, 0.01], 0.13),
        capsule([0.0, 1.05, 0.0], [0.0, 1.30, 0.0], 0.12),
        capsule([-0.08, 0.92, 0.0], [0.08, 0.92, 0.0], 0.14),
    ];
    // Upper arms, forearms and legs.
    colliders.extend(mirrored([0.20, 1.42, 0.0], [0.40, 1.20, 0.0], 0.045));
    colliders.extend(mirrored([0.40, 1.20, 0.0], [0.58, 1.00, 0.04], 0.038));
    colliders.extend(mirrored([0.09, 0.88, 0.0], [0.10, 0.06, 0.0], 0.07));
    Body::new(colliders)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn top_of(collider: &Collider) -> f32 {
        match *collider {
            Collider::Sphere { center, radius } => center.y + radius,
            Collider::Capsule { start, end, radius } => start.y.max(end.y) + radius,
            Collider::Plane { .. } => 0.0,
        }
    }

    #[test]
    fn stands_on_the_floor_and_is_adult_height() {
        let body = mannequin();
        let height = body.colliders.iter().map(top_of).fold(0.0, f32::max);
        assert!((1.7..1.9).contains(&height), "{height}");
        assert!(body.colliders.contains(&Collider::floor()));
    }

    #[test]
    fn is_left_right_symmetric() {
        let body = mannequin();
        let mirror = |p: Vec3A| Vec3A::new(-p.x, p.y, p.z);
        for collider in &body.colliders {
            if let Collider::Capsule { start, end, radius } = *collider {
                let flipped = Collider::Capsule {
                    start: mirror(start),
                    end: mirror(end),
                    radius,
                };
                let reversed = Collider::Capsule {
                    start: mirror(end),
                    end: mirror(start),
                    radius,
                };
                assert!(
                    body.colliders.contains(&flipped) || body.colliders.contains(&reversed),
                    "{collider:?}"
                );
            }
        }
    }
}
