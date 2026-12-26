//! Simple material definition. Textures will be expanded later.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Material {
    pub id: u32,
    pub name: String,
    /// Base color (linear RGB)
    pub color: [f32; 3],
    /// Optional texture path / name (loaded by renderer when available)
    pub texture: Option<String>,
    pub metallic: f32,
    pub roughness: f32,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            id: 0,
            name: "Default".into(),
            color: [0.75, 0.75, 0.78],
            texture: None,
            metallic: 0.0,
            roughness: 0.6,
        }
    }
}

pub fn default_palette() -> Vec<Material> {
    vec![
        Material {
            id: 0,
            name: "Concrete".into(),
            color: [0.72, 0.72, 0.74],
            texture: Some("concrete".into()),
            ..Default::default()
        },
        Material {
            id: 1,
            name: "Brick".into(),
            color: [0.65, 0.35, 0.28],
            texture: Some("brick".into()),
            ..Default::default()
        },
        Material {
            id: 2,
            name: "Wood".into(),
            color: [0.55, 0.38, 0.22],
            texture: Some("wood".into()),
            ..Default::default()
        },
        Material {
            id: 3,
            name: "Glass".into(),
            color: [0.6, 0.75, 0.9],
            metallic: 0.1,
            roughness: 0.15,
            ..Default::default()
        },
        Material {
            id: 4,
            name: "RoofTile".into(),
            color: [0.45, 0.22, 0.18],
            ..Default::default()
        },
    ]
}