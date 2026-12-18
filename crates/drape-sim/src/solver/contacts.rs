use glam::Vec3A;

use crate::{Body, Contact};

/// Contact parameters shared by every particle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContactSettings {
    pub thickness: f32,
    pub friction: f32,
}

/// Pushes particles out of the body and applies Coulomb friction.
///
/// Friction is positional (Macklin et al. 2014): the sliding motion of this
/// substep is cancelled entirely while it is small relative to the push-out
/// depth (sticking), and reduced by `friction × depth` otherwise (sliding).
pub fn resolve_contacts(
    positions: &mut [Vec3A],
    previous: &[Vec3A],
    inverse_masses: &[f32],
    body: &Body,
    settings: ContactSettings,
) {
    for ((position, previous), &inverse_mass) in positions.iter_mut().zip(previous).zip(inverse_masses) {
        if inverse_mass == 0.0 {
            continue;
        }
        if let Some(contact) = body.push_out(position, settings.thickness) {
            apply_friction(position, *previous, contact, settings.friction);
        }
    }
}

/// Removes up to `friction × depth` of this substep's motion along the surface.
fn apply_friction(position: &mut Vec3A, previous: Vec3A, contact: Contact, friction: f32) {
    let motion = *position - previous;
    let sliding = motion - contact.normal * motion.dot(contact.normal);
    let sliding_length = sliding.length();
    let grip = friction * contact.depth;
    *position -= if sliding_length <= grip {
        sliding
    } else {
        sliding * (grip / sliding_length)
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    const SETTINGS: ContactSettings = ContactSettings {
        thickness: 0.01,
        friction: 0.5,
    };

    fn resolve(previous: Vec3A, position: Vec3A, settings: ContactSettings) -> Vec3A {
        let mut positions = [position];
        resolve_contacts(&mut positions, &[previous], &[1.0], &Body::floor_only(), settings);
        positions[0]
    }

    #[test]
    fn particle_is_lifted_out_of_the_floor() {
        let resolved = resolve(Vec3A::new(0.0, 0.1, 0.0), Vec3A::new(0.0, -0.1, 0.0), SETTINGS);
        assert!((resolved.y - 0.01).abs() < 1e-6);
    }

    #[test]
    fn small_sliding_sticks() {
        let resolved = resolve(Vec3A::new(0.0, 0.01, 0.0), Vec3A::new(0.001, -0.1, 0.0), SETTINGS);
        assert!(resolved.x.abs() < 1e-6, "{resolved:?}");
    }

    #[test]
    fn fast_sliding_is_slowed_but_not_stopped() {
        let resolved = resolve(Vec3A::new(0.0, 0.01, 0.0), Vec3A::new(1.0, 0.0, 0.0), SETTINGS);
        assert!(resolved.x > 0.9 && resolved.x < 1.0, "{resolved:?}");
    }

    #[test]
    fn frictionless_contact_keeps_tangential_motion() {
        let frictionless = ContactSettings {
            friction: 0.0,
            ..SETTINGS
        };
        let resolved = resolve(Vec3A::new(0.0, 0.01, 0.0), Vec3A::new(0.3, -0.05, 0.0), frictionless);
        assert_eq!(resolved.x, 0.3);
    }

    #[test]
    fn pinned_particles_ignore_contacts() {
        let mut positions = [Vec3A::new(0.0, -1.0, 0.0)];
        resolve_contacts(&mut positions, &[Vec3A::ZERO], &[0.0], &Body::floor_only(), SETTINGS);
        assert_eq!(positions[0].y, -1.0);
    }
}
