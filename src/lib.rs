//! MARSA 3D Engine – foundation for a browser-based building object editor.
//!
//! Version 0.1 focuses on:
//! - Textured cube rendering via wgpu (WebGPU / WebGL fallback)
//! - Orbit / zoom / pan camera
//! - Simple scene graph of building primitives (cube, floor, wall, door, window, roof)
//! - Material + texture support
//! - Basic lighting
//! - JSON project save / load
//! - HTML/CSS/JS editor UI calling into this WASM module

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlCanvasElement, window};

mod camera;
mod mesh;
mod material;
mod scene;
mod renderer;
mod project;

use camera::OrbitCamera;
use renderer::Renderer;
use scene::{ObjectKind, Scene, SceneObject};
use project::Project;

/// Global engine handle exposed to JavaScript.
#[wasm_bindgen]
pub struct MarsaEngine {
    renderer: Renderer,
    scene: Scene,
    camera: OrbitCamera,
    canvas: HtmlCanvasElement,
    last_frame: f64,
}

#[wasm_bindgen]
impl MarsaEngine {
    /// Create and initialize the engine on the given canvas element id.
    #[wasm_bindgen(constructor)]
    pub async fn new(canvas_id: &str) -> Result<MarsaEngine, JsValue> {
        // Better panic messages in browser console
        #[cfg(feature = "console_error_panic_hook")]
        console_error_panic_hook::set_once();

        console_log::init_with_level(log::Level::Info)
            .map_err(|e| JsValue::from_str(&format!("log init failed: {e}")))?;

        log::info!("MARSA 3D Engine starting…");

        let window = window().ok_or_else(|| JsValue::from_str("no window"))?;
        let document = window.document().ok_or_else(|| JsValue::from_str("no document"))?;
        let canvas = document
            .get_element_by_id(canvas_id)
            .ok_or_else(|| JsValue::from_str(&format!("canvas #{canvas_id} not found")))?
            .dyn_into::<HtmlCanvasElement>()?;

        // Make canvas fill its container
        let width = canvas.client_width() as u32;
        let height = canvas.client_height() as u32;
        canvas.set_width(width);
        canvas.set_height(height);

        let renderer = Renderer::new(&canvas).await
            .map_err(|e| JsValue::from_str(&format!("Renderer init failed: {e}")))?;

        let mut scene = Scene::new();
        // Seed with a simple textured cube so something is visible immediately
        let starter_id = scene.next_id();
        scene.add(SceneObject {
            id: starter_id,
            kind: ObjectKind::Cube,
            position: glam::Vec3::ZERO,
            rotation: glam::Vec3::ZERO,
            scale: glam::Vec3::ONE,
            material_id: 0,
            name: "Starter Cube".into(),
        });

        let camera = OrbitCamera::new(
            glam::Vec3::new(3.0, 2.5, 4.0),
            glam::Vec3::ZERO,
            width as f32 / height as f32,
        );

        let last_frame = window
            .performance()
            .map(|p| p.now())
            .unwrap_or(0.0);

        Ok(MarsaEngine {
            renderer,
            scene,
            camera,
            canvas,
            last_frame,
        })
    }

    /// Call every animation frame from JS.
    #[wasm_bindgen]
    pub fn render(&mut self) {
        let now = window()
            .and_then(|w| w.performance())
            .map(|p| p.now())
            .unwrap_or(self.last_frame);
        let _dt = ((now - self.last_frame) / 1000.0) as f32;
        self.last_frame = now;

        // Resize if needed
        let w = self.canvas.client_width() as u32;
        let h = self.canvas.client_height() as u32;
        if w != self.canvas.width() || h != self.canvas.height() {
            self.canvas.set_width(w);
            self.canvas.set_height(h);
            self.renderer.resize(w, h);
            self.camera.set_aspect(w as f32 / h.max(1) as f32);
        }

        if let Err(e) = self.renderer.render(&self.scene, &self.camera) {
            log::error!("render error: {e}");
        }
    }

    // ---------- Camera controls (called from JS mouse / wheel handlers) ----------

    #[wasm_bindgen]
    pub fn orbit(&mut self, dx: f32, dy: f32) {
        self.camera.orbit(dx, dy);
    }

    #[wasm_bindgen]
    pub fn pan(&mut self, dx: f32, dy: f32) {
        self.camera.pan(dx, dy);
    }

    #[wasm_bindgen]
    pub fn zoom(&mut self, delta: f32) {
        self.camera.zoom(delta);
    }

    // ---------- Object management ----------

    #[wasm_bindgen]
    pub fn add_object(&mut self, kind: &str, name: &str) -> u32 {
        let k = match kind {
            "cube" => ObjectKind::Cube,
            "floor" => ObjectKind::Floor,
            "wall" => ObjectKind::Wall,
            "door" => ObjectKind::Door,
            "window" => ObjectKind::Window,
            "roof" => ObjectKind::Roof,
            _ => ObjectKind::Cube,
        };
        let id = self.scene.next_id();
        self.scene.add(SceneObject {
            id,
            kind: k,
            position: glam::Vec3::new(0.0, 0.5, 0.0),
            rotation: glam::Vec3::ZERO,
            scale: glam::Vec3::ONE,
            material_id: 0,
            name: name.into(),
        });
        id
    }

    #[wasm_bindgen]
    pub fn remove_object(&mut self, id: u32) {
        self.scene.remove(id);
    }

    #[wasm_bindgen]
    pub fn set_object_transform(
        &mut self,
        id: u32,
        px: f32, py: f32, pz: f32,
        rx: f32, ry: f32, rz: f32,
        sx: f32, sy: f32, sz: f32,
    ) {
        if let Some(obj) = self.scene.get_mut(id) {
            obj.position = glam::Vec3::new(px, py, pz);
            obj.rotation = glam::Vec3::new(rx, ry, rz);
            obj.scale = glam::Vec3::new(sx, sy, sz);
        }
    }

    #[wasm_bindgen]
    pub fn get_object_count(&self) -> u32 {
        self.scene.objects.len() as u32
    }

    // ---------- Project I/O ----------

    /// Serialize current scene to JSON string.
    #[wasm_bindgen]
    pub fn save_project(&self) -> String {
        let project = Project::from_scene(&self.scene);
        serde_json::to_string_pretty(&project).unwrap_or_else(|_| "{}".into())
    }

    /// Load scene from JSON string. Returns true on success.
    #[wasm_bindgen]
    pub fn load_project(&mut self, json: &str) -> bool {
        match serde_json::from_str::<Project>(json) {
            Ok(project) => {
                self.scene = project.into_scene();
                true
            }
            Err(e) => {
                log::error!("load_project failed: {e}");
                false
            }
        }
    }

    /// Simple status for UI
    #[wasm_bindgen]
    pub fn status(&self) -> String {
        format!(
            "objects: {} | camera: {:.1},{:.1},{:.1}",
            self.scene.objects.len(),
            self.camera.eye.x,
            self.camera.eye.y,
            self.camera.eye.z
        )
    }
}

/// Called once from JS after the WASM module is loaded.
#[wasm_bindgen(start)]
pub fn start() {
    // Optional global init
}