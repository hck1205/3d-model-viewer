use drape_core::material::{Material, Sheen};
use drape_sim::FabricPreset;
use glam::{Vec3, Vec4};

/// How a fabric preset looks: colour, gloss and sheen (linear RGB).
pub fn fabric_material(preset: FabricPreset) -> Material {
    let (color, roughness, sheen_color, sheen_roughness) = match preset {
        FabricPreset::Silk => (Vec3::new(0.50, 0.05, 0.09), 0.35, Vec3::new(0.85, 0.55, 0.60), 0.25),
        FabricPreset::Cotton => (Vec3::new(0.78, 0.76, 0.70), 0.85, Vec3::splat(0.35), 0.6),
        FabricPreset::Denim => (Vec3::new(0.07, 0.13, 0.30), 0.9, Vec3::new(0.18, 0.22, 0.32), 0.5),
    };
    Material {
        name: Some(preset.name().to_owned()),
        base_color: color.extend(1.0),
        metallic: 0.0,
        roughness,
        double_sided: true,
        sheen: Sheen {
            color: sheen_color,
            roughness: sheen_roughness,
        },
        ..Material::default()
    }
}

/// A matte, neutral dress-form finish that keeps attention on the fabric.
pub fn mannequin_material() -> Material {
    Material {
        name: Some("mannequin".to_owned()),
        base_color: Vec4::new(0.55, 0.55, 0.57, 1.0),
        metallic: 0.0,
        roughness: 0.6,
        ..Material::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_fabric_is_double_sided_dielectric_with_sheen() {
        for preset in FabricPreset::ALL {
            let material = fabric_material(preset);
            assert!(material.double_sided, "{preset}");
            assert_eq!(material.metallic, 0.0);
            assert_ne!(material.sheen, Sheen::NONE);
        }
    }

    #[test]
    fn silk_is_glossier_than_denim() {
        assert!(fabric_material(FabricPreset::Silk).roughness < fabric_material(FabricPreset::Denim).roughness);
    }
}
