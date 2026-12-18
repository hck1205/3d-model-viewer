use drape_core::geometry::{Aabb, Mesh, Primitive, Vertex, compute_smooth_normals};
use drape_core::scene::{ColorwayId, MaterialBinding, MaterialId};
use glam::Vec3;

use crate::AssetError;

pub fn convert(
    document: &gltf::Document,
    buffers: &[gltf::buffer::Data],
    default_material: MaterialId,
) -> Result<Vec<Mesh>, AssetError> {
    document
        .meshes()
        .map(|mesh| convert_mesh(&mesh, buffers, default_material))
        .collect()
}

fn convert_mesh(
    mesh: &gltf::Mesh,
    buffers: &[gltf::buffer::Data],
    default_material: MaterialId,
) -> Result<Mesh, AssetError> {
    let mut primitives = Vec::with_capacity(mesh.primitives().len());
    for primitive in mesh.primitives() {
        if primitive.mode() != gltf::mesh::Mode::Triangles {
            log::warn!(
                "skipping primitive {} of mesh {}: mode {:?} is not supported",
                primitive.index(),
                mesh.index(),
                primitive.mode()
            );
            continue;
        }
        primitives.push(convert_primitive(mesh, &primitive, buffers, default_material)?);
    }

    Ok(Mesh {
        name: mesh.name().map(str::to_owned),
        primitives,
    })
}

fn convert_primitive(
    mesh: &gltf::Mesh,
    primitive: &gltf::Primitive,
    buffers: &[gltf::buffer::Data],
    default_material: MaterialId,
) -> Result<Primitive, AssetError> {
    let reader = primitive.reader(|buffer| buffers.get(buffer.index()).map(|data| &data.0[..]));

    let positions: Vec<Vec3> = reader
        .read_positions()
        .ok_or(AssetError::MissingPositions {
            mesh: mesh.index(),
            primitive: primitive.index(),
        })?
        .map(Vec3::from)
        .collect();

    let indices: Vec<u32> = match reader.read_indices() {
        Some(indices) => indices.into_u32().collect(),
        None => (0..positions.len() as u32).collect(),
    };

    let normals: Vec<Vec3> = match reader.read_normals() {
        Some(normals) => normals.map(Vec3::from).collect(),
        None => compute_smooth_normals(&positions, &indices),
    };

    let uvs: Vec<[f32; 2]> = match reader.read_tex_coords(0) {
        Some(uvs) => uvs.into_f32().collect(),
        None => vec![[0.0; 2]; positions.len()],
    };

    Ok(Primitive {
        bounds: Aabb::from_points(positions.iter().copied()),
        vertices: interleave(&positions, &normals, &uvs),
        indices,
        material: material_binding(primitive, default_material),
    })
}

fn interleave(positions: &[Vec3], normals: &[Vec3], uvs: &[[f32; 2]]) -> Vec<Vertex> {
    positions
        .iter()
        .zip(normals)
        .zip(uvs)
        .map(|((position, normal), uv)| Vertex {
            position: position.to_array(),
            normal: normal.to_array(),
            uv: *uv,
        })
        .collect()
}

fn material_binding(primitive: &gltf::Primitive, default_material: MaterialId) -> MaterialBinding {
    let to_id = |material: gltf::Material| {
        material
            .index()
            .map_or(default_material, |index| MaterialId(index as u32))
    };

    let overrides = primitive
        .mappings()
        .flat_map(|mapping| {
            let material = to_id(mapping.material());
            mapping
                .variants()
                .iter()
                .map(move |&variant| (ColorwayId(variant), material))
        })
        .collect();

    MaterialBinding {
        default: to_id(primitive.material()),
        overrides,
    }
}
