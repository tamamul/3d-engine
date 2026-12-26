//! Lightweight scene graph for building objects.

use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ObjectKind {
    Cube,
    Floor,
    Wall,
    Door,
    Window,
    Roof,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SceneObject {
    pub id: u32,
    pub kind: ObjectKind,
    pub position: Vec3,
    pub rotation: Vec3, // Euler XYZ in radians
    pub scale: Vec3,
    pub material_id: u32,
    pub name: String,
}

pub struct Scene {
    pub objects: Vec<SceneObject>,
    pub next_id: u32,
}

impl Scene {
    pub fn new() -> Self {
        Self {
            objects: Vec::new(),
            next_id: 1,
        }
    }

    pub fn next_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn add(&mut self, obj: SceneObject) {
        self.objects.push(obj);
    }

    pub fn remove(&mut self, id: u32) {
        self.objects.retain(|o| o.id != id);
    }

    pub fn get_mut(&mut self, id: u32) -> Option<&mut SceneObject> {
        self.objects.iter_mut().find(|o| o.id == id)
    }
}