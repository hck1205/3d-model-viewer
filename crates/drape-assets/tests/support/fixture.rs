use drape_assets::AssetError;
use drape_core::scene::Scene;
use serde_json::{Value, json};

use super::base64;

/// A 1x1 RGBA PNG, the smallest image glTF loaders accept.
const ONE_PIXEL_PNG: [u8; 70] = [
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00,
    0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4, 0x89, 0x00, 0x00, 0x00, 0x0d, 0x49,
    0x44, 0x41, 0x54, 0x78, 0xda, 0x63, 0x64, 0x60, 0xf8, 0x5f, 0x0f, 0x00, 0x02, 0x87, 0x01, 0x80, 0xeb, 0x47, 0xba,
    0x92, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

const FLOAT: u32 = 5126;
const UNSIGNED_SHORT: u32 = 5123;

/// Builds a self-contained glTF JSON document with one embedded buffer.
#[derive(Debug, Default)]
pub struct GltfFixture {
    buffer: Vec<u8>,
    buffer_views: Vec<Value>,
    accessors: Vec<Value>,
    meshes: Vec<Value>,
    materials: Vec<Value>,
    nodes: Vec<Value>,
    scenes: Vec<Value>,
    images: Vec<Value>,
    textures: Vec<Value>,
    extensions_used: Vec<String>,
    root_extensions: serde_json::Map<String, Value>,
    default_scene: Option<usize>,
}

impl GltfFixture {
    pub fn new() -> Self {
        Self::default()
    }

    /// One mesh with one counter-clockwise triangle in the XY plane, placed by
    /// a single root node: the smallest complete scene.
    pub fn single_triangle(primitive_extras: Value) -> Self {
        let mut fixture = Self::new();
        let mut primitive = fixture.triangle_primitive();
        merge(&mut primitive, primitive_extras);
        let mesh = fixture.mesh(vec![primitive]);
        let node = fixture.node(json!({ "mesh": mesh }));
        fixture.scene(&[node]);
        fixture
    }

    pub fn triangle_primitive(&mut self) -> Value {
        let position = self.positions(&[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]);
        let indices = self.indices(&[0, 1, 2]);
        json!({ "attributes": { "POSITION": position }, "indices": indices })
    }

    pub fn positions(&mut self, positions: &[[f32; 3]]) -> usize {
        let (min, max) = component_bounds(positions);
        let accessor = self.float_accessor(positions.iter().flatten().copied(), positions.len(), "VEC3");
        self.accessors[accessor]["min"] = json!(min);
        self.accessors[accessor]["max"] = json!(max);
        accessor
    }

    pub fn normals(&mut self, normals: &[[f32; 3]]) -> usize {
        self.float_accessor(normals.iter().flatten().copied(), normals.len(), "VEC3")
    }

    pub fn tex_coords(&mut self, uvs: &[[f32; 2]]) -> usize {
        self.float_accessor(uvs.iter().flatten().copied(), uvs.len(), "VEC2")
    }

    pub fn indices(&mut self, indices: &[u16]) -> usize {
        let bytes: Vec<u8> = indices.iter().flat_map(|index| index.to_le_bytes()).collect();
        self.accessor(&bytes, indices.len(), UNSIGNED_SHORT, "SCALAR")
    }

    pub fn mesh(&mut self, primitives: Vec<Value>) -> usize {
        push(&mut self.meshes, json!({ "primitives": primitives }))
    }

    pub fn material(&mut self, material: Value) -> usize {
        push(&mut self.materials, material)
    }

    pub fn node(&mut self, node: Value) -> usize {
        push(&mut self.nodes, node)
    }

    pub fn scene(&mut self, nodes: &[usize]) -> usize {
        push(&mut self.scenes, json!({ "nodes": nodes }))
    }

    pub fn set_default_scene(&mut self, scene: usize) {
        self.default_scene = Some(scene);
    }

    /// A texture backed by its own 1x1 PNG image.
    ///
    /// The image is embedded through a buffer view, as in `.glb` files:
    /// in-memory imports reject image URIs, even data URIs.
    pub fn texture(&mut self) -> usize {
        let view = self.buffer_view(&ONE_PIXEL_PNG);
        let image = push(&mut self.images, json!({ "bufferView": view, "mimeType": "image/png" }));
        push(&mut self.textures, json!({ "source": image }))
    }

    pub fn use_extension(&mut self, name: &str) {
        if !self.extensions_used.iter().any(|used| used == name) {
            self.extensions_used.push(name.to_owned());
        }
    }

    pub fn set_root_extension(&mut self, name: &str, value: Value) {
        self.use_extension(name);
        self.root_extensions.insert(name.to_owned(), value);
    }

    pub fn to_json(&self) -> Value {
        let mut document = json!({
            "asset": { "version": "2.0" },
            "buffers": [{
                "byteLength": self.buffer.len(),
                "uri": format!("data:application/octet-stream;base64,{}", base64::encode(&self.buffer)),
            }],
            "bufferViews": self.buffer_views,
            "accessors": self.accessors,
            "meshes": self.meshes,
            "nodes": self.nodes,
            "scenes": self.scenes,
        });
        let optional = [
            ("materials", json!(self.materials)),
            ("images", json!(self.images)),
            ("textures", json!(self.textures)),
            ("extensionsUsed", json!(self.extensions_used)),
            ("extensions", Value::Object(self.root_extensions.clone())),
        ];
        for (key, value) in optional {
            if !is_empty(&value) {
                document[key] = value;
            }
        }
        if let Some(scene) = self.default_scene {
            document["scene"] = json!(scene);
        }
        document
    }

    pub fn load(&self) -> Result<Scene, AssetError> {
        drape_assets::load_gltf_from_bytes(self.to_json().to_string().as_bytes())
    }

    fn float_accessor(&mut self, values: impl Iterator<Item = f32>, count: usize, kind: &str) -> usize {
        let bytes: Vec<u8> = values.flat_map(f32::to_le_bytes).collect();
        self.accessor(&bytes, count, FLOAT, kind)
    }

    fn accessor(&mut self, bytes: &[u8], count: usize, component_type: u32, kind: &str) -> usize {
        let view = self.buffer_view(bytes);
        push(
            &mut self.accessors,
            json!({ "bufferView": view, "componentType": component_type, "count": count, "type": kind }),
        )
    }
}

impl GltfFixture {
    fn buffer_view(&mut self, bytes: &[u8]) -> usize {
        // Buffer views must start on a 4-byte boundary for float data.
        while !self.buffer.len().is_multiple_of(4) {
            self.buffer.push(0);
        }
        let view = push(
            &mut self.buffer_views,
            json!({ "buffer": 0, "byteOffset": self.buffer.len(), "byteLength": bytes.len() }),
        );
        self.buffer.extend_from_slice(bytes);
        view
    }
}

fn push(list: &mut Vec<Value>, value: Value) -> usize {
    list.push(value);
    list.len() - 1
}

fn merge(target: &mut Value, extra: Value) {
    if let (Value::Object(target), Value::Object(extra)) = (target, extra) {
        target.extend(extra);
    }
}

fn is_empty(value: &Value) -> bool {
    match value {
        Value::Array(items) => items.is_empty(),
        Value::Object(fields) => fields.is_empty(),
        _ => false,
    }
}

fn component_bounds(points: &[[f32; 3]]) -> ([f32; 3], [f32; 3]) {
    points
        .iter()
        .fold(([f32::MAX; 3], [f32::MIN; 3]), |(mut min, mut max), point| {
            for axis in 0..3 {
                min[axis] = min[axis].min(point[axis]);
                max[axis] = max[axis].max(point[axis]);
            }
            (min, max)
        })
}
