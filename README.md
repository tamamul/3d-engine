# MARSA 3D Engine

**Engine 3D sederhana berbasis Rust + wgpu + WebAssembly** untuk editor objek bangunan bertekstur.  
Fondasi awal pembangunan lingkungan sekolah lengkap.

> Prioritas v0.1: **benar-benar bisa dijalankan di browser**, bukan sekadar mockup UI.

## Fitur versi pertama

| # | Fitur | Status |
|---|-------|--------|
| 1 | Viewport 3D + kamera orbit / zoom / pan | ✅ |
| 2 | Objek: kubus, lantai, dinding, pintu, jendela, atap | ✅ (geometri dasar) |
| 3 | Posisi, rotasi, skala objek | ✅ |
| 4 | Material & tekstur gambar | 🚧 warna per jenis + slot tekstur (siap diperluas) |
| 5 | Pencahayaan & bayangan sederhana | ✅ lighting arah + depth |
| 6 | Simpan / buka proyek (JSON) | ✅ |
| 7 | UI editor HTML / CSS / JS | ✅ |
| 8 | Rendering Rust + wgpu → WASM | ✅ |

## Struktur proyek

```
marsa-3d-engine/
├── Cargo.toml
├── src/
│   ├── lib.rs          # Entry WASM + MarsaEngine API
│   ├── camera.rs       # Orbit / pan / zoom
│   ├── mesh.rs         # Geometri kubus, lantai, dinding, …
│   ├── material.rs     # Material sederhana
│   ├── scene.rs        # Scene graph ringan
│   ├── project.rs      # Serialisasi JSON
│   ├── renderer.rs     # wgpu pipeline
│   └── shader.wgsl     # Shader lit
├── web/
│   ├── index.html
│   ├── style.css
│   └── main.js         # UI + kontrol kamera + save/load
├── assets/             # Tekstur (nanti)
├── .github/workflows/
│   ├── ci.yml          # Check + build WASM
│   └── pages.yml       # Deploy GitHub Pages
└── README.md
```

Modular dan ringan — mudah dikembangkan menjadi editor lingkungan sekolah.

## Prasyarat

- **Rust** (stable, disarankan ≥ 1.80)
- **wasm-pack**: `cargo install wasm-pack`
- Target WASM: `rustup target add wasm32-unknown-unknown`
- Browser modern dengan **WebGPU** (Chrome / Edge / Firefox terbaru). WebGL fallback tersedia lewat feature wgpu.

## Build & jalankan lokal

```bash
# 1. Clone / masuk ke folder proyek
cd marsa-3d-engine

# 2. Build WASM (output ke folder pkg/)
wasm-pack build --target web --out-dir pkg --release

# 3. Serve folder web + pkg
#    Karena main.js mengimpor dari "../pkg/...", jalankan server dari root proyek:
python3 -m http.server 8080
# atau
npx serve .
```

Buka: **http://localhost:8080/web/**

> Jika path import bermasalah, salin `pkg/` ke dalam `web/pkg/` dan sesuaikan path di `main.js`.

### Alternatif cepat dengan `basic-http-server` / `miniserve`

```bash
cargo install miniserve
miniserve . -p 8080
```

## Kontrol viewport

| Input | Aksi |
|-------|------|
| LMB drag | Orbit kamera |
| MMB / Shift + LMB drag | Pan |
| Mouse wheel | Zoom |

Toolbar atas: tambah objek bangunan.  
Sidebar kiri: daftar objek + transform dasar.  
Save / Load: unduh / unggah file JSON proyek.

## GitHub workflow

Sudah disertakan dua workflow:

1. **CI** (`.github/workflows/ci.yml`)  
   - `cargo fmt`, `clippy`, `check` native + wasm  
   - Build `wasm-pack` dan unggah artifact `pkg/`

2. **GitHub Pages** (`.github/workflows/pages.yml`)  
   - Build WASM  
   - Rakit folder `site/` (HTML + JS + pkg)  
   - Deploy otomatis ke GitHub Pages

Aktifkan Pages di **Settings → Pages → Source: GitHub Actions**.

## Langkah pengembangan selanjutnya (disarankan)

1. Load tekstur gambar nyata (PNG/JPG) ke material  
2. Getter objek lengkap dari Rust → JS (sync list setelah load)  
3. Gizmo transform visual  
4. Multi-select & group  
5. Export glTF sederhana  
6. Lighting lebih baik (shadow map)  
7. Primitive sekolah (meja, papan tulis, dll.)

## Catatan teknis

- wgpu dikonfigurasi dengan `downlevel_webgl2_defaults` agar lebih toleran di browser yang belum penuh WebGPU.  
- Uniform buffer sederhana (view-proj + model + warna + light).  
- Depth buffer `Depth32Float`.  
- Semua geometri dibuat di CPU lalu di-upload sekali; instance transform di-update per frame via uniform.

## Lisensi

MIT – bebas digunakan dan dikembangkan.

---

Semoga berhasil membangun fondasi lingkungan sekolah 3D dengan MARSA!  
Pull request dan issue sangat diterima.