/**
 * MARSA 3D Engine – frontend bootstrap.
 * Expects the WASM package built by wasm-pack into ../pkg
 */

import init, { MarsaEngine } from "../pkg/marsa_3d_engine.js";

let engine = null;
let selectedId = null;
const objectMeta = new Map(); // id -> { kind, name }

async function main() {
  const hud = document.getElementById("hud");
  try {
    await init();
    engine = await new MarsaEngine("marsa-canvas");
    hud.textContent = "Ready";
  } catch (err) {
    console.error(err);
    hud.textContent = "Init failed – check console (WebGPU required)";
    return;
  }

  // Initial starter cube
  objectMeta.set(1, { kind: "cube", name: "Starter Cube" });
  refreshObjectList();

  // Render loop
  function frame() {
    if (engine) {
      engine.render();
      hud.textContent = engine.status();
    }
    requestAnimationFrame(frame);
  }
  requestAnimationFrame(frame);

  setupCameraControls();
  setupToolbar();
  setupSaveLoad();
}

function setupCameraControls() {
  const canvas = document.getElementById("marsa-canvas");
  let dragging = false;
  let lastX = 0;
  let lastY = 0;
  let panMode = false;

  canvas.addEventListener("pointerdown", (e) => {
    dragging = true;
    lastX = e.clientX;
    lastY = e.clientY;
    panMode = e.button === 1 || e.shiftKey;
    canvas.setPointerCapture(e.pointerId);
  });

  canvas.addEventListener("pointermove", (e) => {
    if (!dragging || !engine) return;
    const dx = e.clientX - lastX;
    const dy = e.clientY - lastY;
    lastX = e.clientX;
    lastY = e.clientY;
    if (panMode) {
      engine.pan(dx, dy);
    } else {
      engine.orbit(dx, dy);
    }
  });

  canvas.addEventListener("pointerup", (e) => {
    dragging = false;
    try { canvas.releasePointerCapture(e.pointerId); } catch (_) {}
  });

  canvas.addEventListener("wheel", (e) => {
    e.preventDefault();
    if (engine) engine.zoom(e.deltaY);
  }, { passive: false });

  // Prevent context menu on right-click (we use LMB/MMB)
  canvas.addEventListener("contextmenu", (e) => e.preventDefault());
}

function setupToolbar() {
  document.querySelectorAll(".tools button").forEach((btn) => {
    btn.addEventListener("click", () => {
      if (!engine) return;
      const kind = btn.dataset.kind;
      const name = kind.charAt(0).toUpperCase() + kind.slice(1);
      const id = engine.add_object(kind, name);
      objectMeta.set(id, { kind, name });
      selectedId = id;
      refreshObjectList();
      showProps(id);
    });
  });
}

function refreshObjectList() {
  const list = document.getElementById("object-list");
  list.innerHTML = "";
  for (const [id, meta] of objectMeta) {
    const li = document.createElement("li");
    li.textContent = `#${id} ${meta.name}`;
    li.dataset.id = id;
    if (id === selectedId) li.classList.add("selected");
    li.addEventListener("click", () => {
      selectedId = id;
      refreshObjectList();
      showProps(id);
    });
    list.appendChild(li);
  }
}

function showProps(id) {
  const panel = document.getElementById("props-panel");
  const meta = objectMeta.get(id);
  if (!meta) {
    panel.innerHTML = `<p class="hint">Pilih objek untuk mengedit transform</p>`;
    return;
  }
  // Default values – real values would come from engine getter (future)
  panel.innerHTML = `
    <strong>${meta.name}</strong>
    <label>Position X <input type="number" step="0.1" value="0" data-axis="px"></label>
    <label>Position Y <input type="number" step="0.1" value="0.5" data-axis="py"></label>
    <label>Position Z <input type="number" step="0.1" value="0" data-axis="pz"></label>
    <label>Rotation Y (°) <input type="number" step="5" value="0" data-axis="ry"></label>
    <label>Scale <input type="number" step="0.1" value="1" data-axis="s"></label>
    <button id="btn-delete" style="margin-top:0.6rem;width:100%">Delete</button>
  `;

  panel.querySelectorAll("input").forEach((input) => {
    input.addEventListener("change", applyTransform);
    input.addEventListener("input", applyTransform);
  });

  document.getElementById("btn-delete").addEventListener("click", () => {
    if (engine) engine.remove_object(id);
    objectMeta.delete(id);
    selectedId = null;
    refreshObjectList();
    panel.innerHTML = `<p class="hint">Pilih objek untuk mengedit transform</p>`;
  });
}

function applyTransform() {
  if (!engine || selectedId == null) return;
  const panel = document.getElementById("props-panel");
  const get = (axis) => parseFloat(panel.querySelector(`[data-axis="${axis}"]`)?.value) || 0;
  const s = get("s") || 1;
  const ry = (get("ry") * Math.PI) / 180;
  engine.set_object_transform(
    selectedId,
    get("px"), get("py"), get("pz"),
    0, ry, 0,
    s, s, s
  );
}

function setupSaveLoad() {
  document.getElementById("btn-save").addEventListener("click", () => {
    if (!engine) return;
    const json = engine.save_project();
    const blob = new Blob([json], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = "marsa-project.json";
    a.click();
    URL.revokeObjectURL(url);
  });

  const fileInput = document.getElementById("file-input");
  document.getElementById("btn-load").addEventListener("click", () => fileInput.click());

  fileInput.addEventListener("change", async () => {
    const file = fileInput.files?.[0];
    if (!file || !engine) return;
    const text = await file.text();
    if (engine.load_project(text)) {
      // Rebuild meta map from a simple heuristic (ids sequential after load)
      objectMeta.clear();
      // We don't have a full object list API yet – user can re-add or we expand later.
      // For now just clear selection.
      selectedId = null;
      refreshObjectList();
      document.getElementById("props-panel").innerHTML =
        `<p class="hint">Project loaded. Object list will improve in next iteration.</p>`;
      alert("Project loaded successfully");
    } else {
      alert("Failed to load project JSON");
    }
    fileInput.value = "";
  });
}

main();