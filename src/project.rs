//! JSON project format for save / load.

use serde::{Deserialize, Serialize};
use glam::Vec3;

use crate::scene::{ObjectKind, Scene, SceneObject};

#[derive(Serialize, Deserialize)]
pub struct Project {
    pub version: u32,
    pub name: String,
    pub objects: Vec<ProjectObject>,
}

#[derive(Serialize, Deserialize)]
pub struct ProjectObject {
    pub id: u32,
    pub kind: ObjectKind,
    pub name: String,
    pub position: [f32; 3],
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
    pub material_id: u32,
}

impl Project {
    pub fn from_scene(scene: &Scene) -> Self {
        let objects = scene
            .objects
            .iter()
            .map(|o| ProjectObject {
                id: o.id,
                kind: o.kind,
                name: o.name.clone(),
                position: o.position.to_array(),
                rotation: o.rotation.to_array(),
                scale: o.scale.to_array(),
                material_id: o.material_id,
            })
            .collect();

        Self {
            version: 1,
            name: "Untitled Building".into(),
            objects,
        }
    }

    pub fn into_scene(self) -> Scene {
        let mut scene = Scene::new();
        let mut max_id = 0u32;
        for o in self.objects {
            max_id = max_id.max(o.id);
            scene.add(SceneObject {
                id: o.id,
                kind: o.kind,
                name: o.name,
                position: Vec3::from_array(o.position),
                rotation: Vec3::from_array(o.rotation),
                scale: Vec3::from_array(o.scale),
                material_id: o.material_id,
            });
        }
        scene.next_id = max_id + 1;
        scene
    }
}