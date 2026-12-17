/// Colorway names, taken from `KHR_materials_variants`.
pub fn names(document: &gltf::Document) -> Vec<String> {
    document
        .variants()
        .map(|variants| variants.map(|variant| variant.name().to_owned()).collect())
        .unwrap_or_default()
}
