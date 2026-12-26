//! Basic building block geometries.

use bytemuck::{Pod, Zeroable};
use glam::Vec3;

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
}

impl Vertex {
    pub const ATTRIBS: [wgpu::VertexAttribute; 3] = wgpu::vertex_attr_array![
        0 => Float32x3,
        1 => Float32x3,
        2 => Float32x2,
    ];

    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &Self::ATTRIBS,
        }
    }
}

pub struct MeshData {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u16>,
}

/// Unit cube centered at origin, size 1×1×1.
pub fn cube() -> MeshData {
    // 24 vertices (4 per face) so normals & UVs are correct
    let mut vertices = Vec::with_capacity(24);
    let mut indices = Vec::with_capacity(36);

    let faces = [
        // +Z
        ([0.0, 0.0, 1.0], [[-0.5, -0.5, 0.5], [0.5, -0.5, 0.5], [0.5, 0.5, 0.5], [-0.5, 0.5, 0.5]]),
        // -Z
        ([0.0, 0.0, -1.0], [[0.5, -0.5, -0.5], [-0.5, -0.5, -0.5], [-0.5, 0.5, -0.5], [0.5, 0.5, -0.5]]),
        // +Y
        ([0.0, 1.0, 0.0], [[-0.5, 0.5, 0.5], [0.5, 0.5, 0.5], [0.5, 0.5, -0.5], [-0.5, 0.5, -0.5]]),
        // -Y
        ([0.0, -1.0, 0.0], [[-0.5, -0.5, -0.5], [0.5, -0.5, -0.5], [0.5, -0.5, 0.5], [-0.5, -0.5, 0.5]]),
        // +X
        ([1.0, 0.0, 0.0], [[0.5, -0.5, 0.5], [0.5, -0.5, -0.5], [0.5, 0.5, -0.5], [0.5, 0.5, 0.5]]),
        // -X
        ([-1.0, 0.0, 0.0], [[-0.5, -0.5, -0.5], [-0.5, -0.5, 0.5], [-0.5, 0.5, 0.5], [-0.5, 0.5, -0.5]]),
    ];

    let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];

    for (normal, positions) in faces {
        let base = vertices.len() as u16;
        for i in 0..4 {
            vertices.push(Vertex {
                position: positions[i],
                normal,
                uv: uvs[i],
            });
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    MeshData { vertices, indices }
}

/// Thin floor / ground plane (XZ).
pub fn floor(size: f32) -> MeshData {
    let h = 0.05;
    let s = size * 0.5;
    let vertices = vec![
        Vertex { position: [-s, 0.0, -s], normal: [0.0, 1.0, 0.0], uv: [0.0, 0.0] },
        Vertex { position: [ s, 0.0, -s], normal: [0.0, 1.0, 0.0], uv: [1.0, 0.0] },
        Vertex { position: [ s, 0.0,  s], normal: [0.0, 1.0, 0.0], uv: [1.0, 1.0] },
        Vertex { position: [-s, 0.0,  s], normal: [0.0, 1.0, 0.0], uv: [0.0, 1.0] },
        // underside
        Vertex { position: [-s, -h, -s], normal: [0.0, -1.0, 0.0], uv: [0.0, 0.0] },
        Vertex { position: [ s, -h, -s], normal: [0.0, -1.0, 0.0], uv: [1.0, 0.0] },
        Vertex { position: [ s, -h,  s], normal: [0.0, -1.0, 0.0], uv: [1.0, 1.0] },
        Vertex { position: [-s, -h,  s], normal: [0.0, -1.0, 0.0], uv: [0.0, 1.0] },
    ];
    let indices = vec![
        0, 1, 2, 0, 2, 3,
        4, 6, 5, 4, 7, 6,
    ];
    MeshData { vertices, indices }
}

/// Vertical wall (XY plane, thin in Z).
pub fn wall(width: f32, height: f32) -> MeshData {
    let t = 0.08; // thickness
    let w = width * 0.5;
    let h = height;
    // Simplified box
    let mut m = cube();
    for v in &mut m.vertices {
        v.position[0] *= width;
        v.position[1] = (v.position[1] + 0.5) * height;
        v.position[2] *= t;
    }
    m
}

/// Simple door (taller thin box with opening hint via UV).
pub fn door() -> MeshData {
    let mut m = wall(0.9, 2.1);
    // shift up a bit
    for v in &mut m.vertices {
        v.position[1] += 0.05;
    }
    m
}

/// Window (smaller thinner panel).
pub fn window() -> MeshData {
    let mut m = wall(1.2, 1.0);
    for v in &mut m.vertices {
        v.position[1] += 1.0; // place higher
    }
    m
}

/// Simple pitched roof (two slanted quads + base).
pub fn roof(width: f32, depth: f32, height: f32) -> MeshData {
    let w = width * 0.5;
    let d = depth * 0.5;
    let vertices = vec![
        // left slope
        Vertex { position: [-w, 0.0, -d], normal: [-0.5, 0.7, 0.0], uv: [0.0, 1.0] },
        Vertex { position: [ 0.0, height, -d], normal: [-0.5, 0.7, 0.0], uv: [0.5, 0.0] },
        Vertex { position: [ 0.0, height,  d], normal: [-0.5, 0.7, 0.0], uv: [0.5, 1.0] },
        Vertex { position: [-w, 0.0,  d], normal: [-0.5, 0.7, 0.0], uv: [0.0, 0.0] },
        // right slope
        Vertex { position: [ w, 0.0, -d], normal: [0.5, 0.7, 0.0], uv: [1.0, 1.0] },
        Vertex { position: [ 0.0, height, -d], normal: [0.5, 0.7, 0.0], uv: [0.5, 0.0] },
        Vertex { position: [ 0.0, height,  d], normal: [0.5, 0.7, 0.0], uv: [0.5, 1.0] },
        Vertex { position: [ w, 0.0,  d], normal: [0.5, 0.7, 0.0], uv: [1.0, 0.0] },
    ];
    let indices = vec![
        0, 1, 2, 0, 2, 3,
        4, 6, 5, 4, 7, 6,
    ];
    MeshData { vertices, indices }
}

pub fn mesh_for_kind(kind: super::scene::ObjectKind) -> MeshData {
    use super::scene::ObjectKind::*;
    match kind {
        Cube => cube(),
        Floor => floor(4.0),
        Wall => wall(2.0, 2.5),
        Door => door(),
        Window => window(),
        Roof => roof(2.2, 2.2, 0.9),
    }
}