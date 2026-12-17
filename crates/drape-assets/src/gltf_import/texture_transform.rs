use drape_core::material::UvTransform;
use glam::Vec2;
use gltf::json::Value;

pub const EXTENSION_NAME: &str = "KHR_texture_transform";

/// Transform of a regular texture reference, which the `gltf` crate models.
pub fn from_info(info: &gltf::texture::Info) -> UvTransform {
    info.texture_transform().map_or(UvTransform::IDENTITY, |transform| {
        UvTransform::from_components(
            Vec2::from(transform.offset()),
            transform.rotation(),
            Vec2::from(transform.scale()),
        )
    })
}

/// Transform of normal and occlusion references, which the `gltf` crate
/// leaves as raw extension JSON.
pub fn from_extension_json(extension: Option<&Value>) -> UvTransform {
    extension.map_or(UvTransform::IDENTITY, |extension| {
        UvTransform::from_components(
            read_vec2(extension, "offset").unwrap_or(Vec2::ZERO),
            extension.get("rotation").and_then(Value::as_f64).unwrap_or(0.0) as f32,
            read_vec2(extension, "scale").unwrap_or(Vec2::ONE),
        )
    })
}

fn read_vec2(extension: &Value, key: &str) -> Option<Vec2> {
    let components = extension.get(key)?.as_array()?;
    match components.as_slice() {
        [x, y] => Some(Vec2::new(x.as_f64()? as f32, y.as_f64()? as f32)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn json(text: &str) -> Value {
        gltf::json::deserialize::from_str(text).unwrap()
    }

    #[test]
    fn missing_extension_is_identity() {
        assert_eq!(from_extension_json(None), UvTransform::IDENTITY);
    }

    #[test]
    fn empty_extension_uses_specification_defaults() {
        assert_eq!(from_extension_json(Some(&json("{}"))), UvTransform::IDENTITY);
    }

    #[test]
    fn reads_offset_and_scale() {
        let transform = from_extension_json(Some(&json(r#"{"offset":[0.5,0],"scale":[2,3]}"#)));
        assert_eq!(transform.apply(Vec2::ONE), Vec2::new(2.5, 3.0));
    }

    #[test]
    fn malformed_vectors_fall_back_to_defaults() {
        let transform = from_extension_json(Some(&json(r#"{"scale":[2]}"#)));
        assert_eq!(transform, UvTransform::IDENTITY);
    }
}
