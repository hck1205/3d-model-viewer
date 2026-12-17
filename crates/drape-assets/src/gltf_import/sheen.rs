use drape_core::material::Sheen;
use glam::Vec3;
use gltf::json::Value;

const EXTENSION_NAME: &str = "KHR_materials_sheen";

/// Reads `KHR_materials_sheen` factors from a material, if present.
///
/// The `gltf` crate does not model this extension, so it is parsed from the
/// raw extension JSON. Sheen textures are not yet supported.
pub fn read(material: &gltf::Material) -> Sheen {
    material
        .extension_value(EXTENSION_NAME)
        .map(parse)
        .unwrap_or(Sheen::NONE)
}

fn parse(extension: &Value) -> Sheen {
    Sheen {
        color: extension
            .get("sheenColorFactor")
            .and_then(parse_vec3)
            .unwrap_or(Vec3::ZERO),
        roughness: extension
            .get("sheenRoughnessFactor")
            .and_then(Value::as_f64)
            .map_or(0.0, |roughness| roughness as f32),
    }
}

fn parse_vec3(value: &Value) -> Option<Vec3> {
    let components: Vec<f32> = value
        .as_array()?
        .iter()
        .filter_map(Value::as_f64)
        .map(|component| component as f32)
        .collect();
    <[f32; 3]>::try_from(components).ok().map(Vec3::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn json(text: &str) -> Value {
        gltf::json::deserialize::from_str(text).unwrap()
    }

    #[test]
    fn parses_color_and_roughness() {
        let sheen = parse(&json(r#"{"sheenColorFactor":[1,0.5,0],"sheenRoughnessFactor":0.3}"#));
        assert_eq!(sheen.color, Vec3::new(1.0, 0.5, 0.0));
        assert!((sheen.roughness - 0.3).abs() < 1e-6);
    }

    #[test]
    fn missing_fields_use_specification_defaults() {
        assert_eq!(parse(&json("{}")), Sheen::NONE);
    }

    #[test]
    fn malformed_color_is_ignored() {
        let sheen = parse(&json(r#"{"sheenColorFactor":[1,2]}"#));
        assert_eq!(sheen.color, Vec3::ZERO);
    }
}
