# 📝 Changelog

Semua pembaruan penting pada repositori **Pakem Starter Skeleton** (`pakem-rs/pakem`) didokumentasikan di dalam berkas ini.

Format pencatatan mengacu pada [Keep a Changelog](https://keepachangelog.com/en/1.0.0/) dan mengikuti standar [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [1.17.0] - 2026-12-30

### 🔄 Sinkronisasi `pakem v1.17.0` (GitHub Issue `framework#29`)

- Memperbarui versi starter dan dependensi `pakem` di `Cargo.toml` ke `1.17.0` (`pakem-orm 0.9.0`, `pakem-blade 1.6.0`) untuk menyertakan `PaginationView`, negosiasi SSR partial (`is_partial()` / `fragment()` / `PAKEM_AJAX_JS`), hot-reload disk mode `Development` dengan invalidasi dependensi transitif, filter Blade `| default(...)`, serta helper `where_date_gte`/`where_date_lte`/`where_date_between`/`where_any_like`.

---

## [1.12.0] - 2026-12-23

### 🔄 Sinkronisasi `pakem v1.12.0` (Phase 12)

- Memperbarui dependensi `pakem` di starter `Cargo.toml` ke `1.12.0` untuk menyertakan `pakem::assets`, `pakem::health`, `pakem::request_id`, dan `pakem::testing` (opt-in).

---

## [1.11.2] - 2026-12-22

### 🔄 Sinkronisasi `pakem v1.11.2`

- Memperbarui dependensi `pakem` di starter `Cargo.toml` ke `1.11.2` untuk menyertakan perbaikan ekspor manifest tanpa menyalakan HTTP server (#28).

---

## [1.11.1] - 2026-12-22

### 🔄 Sinkronisasi `pakem v1.11.1`

- Memperbarui dependensi `pakem` di starter `Cargo.toml` ke `1.11.1` untuk menyertakan kontrak `kind: "pakem-app-manifest"` bagi `canting doctor` dan `canting mcp`.

---

## [1.10.0] - 2026-12-21

### ✨ Sinkronisasi `pakem v1.10.0` & Dukungan `canting manifest`

- **Dependensi & Feature Opt-In (`Cargo.toml`)**:
  - Memperbarui `pakem` ke `1.10.0` (`pakem-blade 1.4.0`, `pakem-derive 1.6.0`) serta menambahkan feature `manifest = ["pakem/manifest"]` dan `flow = ["pakem/flow"]`.
- **CLI Hook Manifest (`src/main.rs`)**:
  - Menambahkan dukungan flag `--manifest` (`--md`, `--pretty`, `--out <path>`) di bawah `#[cfg(feature = "manifest")]` agar `canting manifest` dapat mengekspor katalog aplikasi langsung dari proyek starter.

---

## [1.8.0] - 2026-12-14

### 🔄 Sinkronisasi `pakem v1.8.0` (Phase 10), Desktop Entrypoint & `.env.example` Lengkap

- **Dependensi**: Memperbarui `pakem` ke `1.8.0` (`pakem-orm 0.6.0`, `pakem-derive 1.4.0`) agar proyek starter langsung mendapatkan helper `pakem::helpers::*` (`digits`, `rupiah`, `terbilang`, `parse_date`, `date_iso`, `RowsExt`, `Number`, `Search`).
- **Entrypoint Desktop (`src/lib.rs`) & Server Dinamis (`src/main.rs`)**:
  - Menambahkan `create_router_and_serve` yang memanggil `Application::serve_listener` serta dukungan `APP_HOST`/`APP_PORT` pada `src/main.rs`.
- **Kelengkapan `.env.example`**:
  - Menambahkan `APP_HOST`, `APP_PORT`, opsi `APP_TIMEZONE`, `SESSION_LIFETIME`, `SESSION_SECURE_COOKIE`, dan `JWT_TTL`, serta mengganti label menjadi `Pakem Style`.

---

## [1.6.5] - 2026-12-14

### ⚡ Optimasi Ukuran `target/` Starter (~1,26 GB) & Sinkronisasi `pakem v1.6.5`

- **Profil Dev Ramping (`Cargo.toml`)**:
  - Menambahkan `[profile.dev]` (`debug = "line-tables-only"`, `incremental = true`) dan `[profile.dev.package."*"]` (`opt-level = 1`, `debug = 0`) sehingga ukuran folder `target/` hasil build awal turun dari 3–8 GB menjadi ~1,26 GB.
- **Dependensi Modular**:
  - Mengubah `pakem` menjadi `pakem = { version = "1.6.5", default-features = false, features = ["api", "blade", "storage"] }` serta menambahkan feature opt-in `fullstack = ["pakem/fullstack"]`.

---

## [1.6.2] - 2026-12-11

### 🔄 Kalibrasi Ekosistem `pakem v1.6.2` (`pakem-orm 0.5.0` & `pakem-derive 1.3.2`)

- **Upgrade Core & Dependensi**: Memperbarui `pakem = "1.6.2"` dan `version = "1.6.2"` agar proyek baru langsung menggunakan `pakem-orm 0.5.0` (Phase 8: kompatibilitas skema lintas database, konsolidasi jalur native, `PoolConfig`, dan penanganan `PoolTimedOut` HTTP 503) serta `pakem-derive 1.3.2`.
- **Sinkronisasi Versi Controller**: Memperbarui `WelcomeController` ke versi `1.6.2`.

---

## [1.5.1] - 2026-12-09

### 🚀 Kalibrasi Ekosistem `pakem v1.5.1` (`pakem-orm 0.3.1`)

- **Upgrade Core & Dependensi**: Memperbarui `pakem = "1.5.1"` dan `version = "1.5.1"`, mengganti `dotenv` ke `dotenvy`, serta memangkas fitur default `tokio` & `axum` agar kompilasi lebih cepat dan ringan.
- **Sinkronisasi Fitur Database**: Menghubungkan feature flags `sqlite`, `postgres`, `mysql`, dan `mssql` di `Cargo.toml` ke fitur `pakem/*`.
- **Sinkronisasi Versi Controller**: Memperbarui `WelcomeController` ke versi `1.5.1` dengan pola penuh `PakemResult`.

---

## [1.2.4] - 2026-12-03

### 🛡️ Mini System & WAF Monitor Widget + `pakem v1.2.4`

- **Mini System & WAF Monitor di Welcome Page**: Menambahkan widget live **System Health & Mini WAF Monitor** (`/_pakem/monitor`) pada [welcome.blade.rs](resources/views/welcome.blade.rs) yang menampilkan CPU %, System RAM, App RSS, status Integrity Guard, dan kontrol mode WAF (`Monitor` / `Block (403)` / `Blokir IP`).
- **Sinkronisasi `.env.example` & Dependensi**: Menambahkan `MONITOR_ENABLED=true`, `WAF_MODE=monitor`, `MONITOR_ROLES=developer,admin,superadmin`, serta memperbarui `pakem` ke `1.2.4` dan `WelcomeController` ke `1.2.4`.

---

## [1.2.3] - 2026-12-03

### 🚀 Sinkronisasi `pakem v1.2.3`, Konfigurasi `.env` & Filosofi PAKEM

- **Upgrade Core & Edition**: Memperbarui `pakem = "1.2.3"`, `version = "1.2.3"`, serta Rust `edition = "2024"`.
- **Sinkronisasi `.env.example` & `.gitignore`**: Menambahkan `APP_TIMEZONE=Asia/Jakarta`, `APP_LOCALE=id`, `AUTH_TRI_LAYER=false` (default full Bcrypt), `AUTH_BCRYPT_COST=12`, dan `FILESYSTEM_DISK=local`, serta mengabaikan `public/storage` dan `.env.*` (kecuali `.env.example`) di `.gitignore`.
- **Penyelarasan Filosofi PAKEM**: Memperbarui `README.md`, `WelcomeController` (versi `1.2.3`), `User` model, serta template view (`welcome.blade.rs`, `about.blade.rs`, `home/*`, `aurora/layouts/guest.blade.rs`) ke filosofi **PAKEM (_Productivity · Performance · Safety · Simplicity_)**.

---

## [1.0.6] - 2026-11-28

### 📦 Sinkronisasi `pakem v1.0.6`

- Upgrade dependensi inti ke `pakem = "1.0.6"` (termasuk `pakem-derive = "1.0.5"`, `wasmi 2.0.3`, security hardening, dan mode `.without_default_middleware()`).
- Menyelaraskan tampilan versi `1.0.6` pada `WelcomeController` (HTML & JSON).

---

## [1.0.5] - 2026-11-27

### 🎨 Rebranding Welcome & Upgrade Ekosistem 1.0.5

- **Upgrade Core Framework**: Menggunakan `pakem = "1.0.5"` berbasis **Rust 2024 Edition** dan **Axum 0.8** stack.
- **Logo & Identitas Visual Pekalongan**:
  - Memasang logo SVG resmi **Pakem Canting** pada navbar [layouts/app.blade.rs](resources/views/layouts/app.blade.rs).
  - Memperbarui hero copywriting pada [welcome.blade.rs](resources/views/welcome.blade.rs) dengan tema ketelitian canting dan batik Pekalongan (_"Crafted with Canting Precision. Driven by the Raw Speed of Rust."_).
  - Menyelaraskan tampilan versi `Pakem 1.0.5`, `Rust 2024 Edition`, dan `Axum 0.8` pada dashboard welcome serta controller.

---

## [1.0.1] - 2026-11-22

### 🎨 Rebranding Bersejarah: Pakem Starter Application Skeleton

- **Transformasi Identitas Resmi (`pakem-rs/pakem`)**:
  - Transisi penuh dari nama rintisan _Lumina_ menjadi **Pakem Framework Application Skeleton**.
  - Sinkronisasi dengan rilis crate resmi `pakem v1.0.1` di crates.io.
  - Dokumentasi resmi terhubung ke domain: **[https://pakem.my.id](https://pakem.my.id)**.
  - Repositori resmi: **[pakem-rs/pakem](https://github.com/pakem-rs/pakem)**.
- **Pembaruan Konfigurasi & Tooling**:
  - Pemasangan logo resmi Pakem (SVG & PNG) di `resources/images/`, `public/`, dan `storage/app/public/assets/`.
  - Pembaruan konfigurasi container: `Dockerfile` multi-stage build ber-cache dan `docker-compose.yml` (`pakem-app`, `pakem-net`).
  - Pembaruan konfigurasi production process manager: `supervisor/pakem.conf` (`pakem-server` dan `canting queue:work`).
  - Pembaruan template `.env.example` dengan prefix dan secret default Pakem.
  - History REPL Tinker dialihkan ke `.pakem_tinker_history`.
- **Dual-Mode Welcome Controller & Routing**:
  - `WelcomeController`: Mendukung respons HTML Blade Dashboard untuk peramban web dan JSON respons untuk panggilan API/cURL.
  - Routing terisolasi: `src/routes/web.rs` untuk rute web dan `src/routes/api.rs` untuk RESTful API endpoints.
- **Dukungan Penuh Canting CLI**:
  - Proyek ini adalah target resmi perintah `canting new <nama_proyek>`.
  - Siap digunakan untuk `canting tinker`, `canting make:controller`, `canting make:model`, dan `canting migrate`.

---

## [0.4.0] - 2026-05-18

### ⚡ Starter Skeleton Initial Architecture

- Inisialisasi struktur MVC ergonomis ala Laravel: `app/controllers`, `app/models`, `routes`, `resources/views`.
- Integrasi Tokio async runtime, Axum engine, dan SQLx database pooling (SQLite/PostgreSQL/MySQL).
- Integrasi Blade templating engine dan Tailwind CSS responsive UI.
