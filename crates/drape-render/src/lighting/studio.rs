use glam::{Mat4, Vec3};

/// A distant light. Its direction is expressed in **view space**, so the rig
/// follows the camera: the garment always appears lit like a product on a
/// turntable in a photo studio, whichever side is being inspected.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectionalLight {
    /// Unit vector from the surface towards the light, in view space.
    pub direction_to_light: Vec3,
    pub color: Vec3,
    pub intensity: f32,
}

impl DirectionalLight {
    pub fn radiance(&self) -> Vec3 {
        self.color * self.intensity
    }

    /// Direction in world space for a camera whose view matrix is `view`.
    pub fn world_direction(&self, view: &Mat4) -> Vec3 {
        view.inverse().transform_vector3(self.direction_to_light).normalize()
    }
}

/// Directional lights plus a sky/ground hemisphere for ambient light.
#[derive(Debug, Clone, PartialEq)]
pub struct StudioLighting {
    pub lights: Vec<DirectionalLight>,
    pub sky: Vec3,
    pub ground: Vec3,
}

impl StudioLighting {
    /// Classic key / fill / rim set-up.
    pub fn three_point() -> Self {
        Self {
            lights: vec![
                DirectionalLight {
                    direction_to_light: Vec3::new(0.6, 0.6, 0.55).normalize(),
                    color: Vec3::new(1.0, 0.97, 0.92),
                    intensity: 2.6,
                },
                DirectionalLight {
                    direction_to_light: Vec3::new(-0.7, 0.2, 0.6).normalize(),
                    color: Vec3::new(0.9, 0.95, 1.0),
                    intensity: 0.9,
                },
                DirectionalLight {
                    direction_to_light: Vec3::new(0.0, 0.5, -1.0).normalize(),
                    color: Vec3::ONE,
                    intensity: 1.4,
                },
            ],
            sky: Vec3::new(0.42, 0.43, 0.46),
            ground: Vec3::new(0.16, 0.15, 0.14),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn light_towards(direction: Vec3) -> DirectionalLight {
        DirectionalLight {
            direction_to_light: direction,
            color: Vec3::ONE,
            intensity: 2.0,
        }
    }

    #[test]
    fn radiance_is_colour_times_intensity() {
        assert_eq!(light_towards(Vec3::Z).radiance(), Vec3::splat(2.0));
    }

    #[test]
    fn light_follows_the_camera_orientation() {
        // Camera on +X looking at the origin: view-space +Z points back at the eye, i.e. world +X.
        let view = Mat4::look_at_rh(Vec3::X, Vec3::ZERO, Vec3::Y);
        let world = light_towards(Vec3::Z).world_direction(&view);
        assert!(world.abs_diff_eq(Vec3::X, 1e-5), "{world:?}");
    }

    #[test]
    fn three_point_rig_has_key_fill_and_rim() {
        let rig = StudioLighting::three_point();
        assert_eq!(rig.lights.len(), 3);
        assert!(
            rig.lights
                .iter()
                .all(|light| (light.direction_to_light.length() - 1.0).abs() < 1e-5)
        );
    }
}
