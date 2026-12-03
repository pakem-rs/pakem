# 🎨 Pakem Starter Kit

<p align="center">
  <img src="resources/images/logo.svg" alt="Pakem Framework Logo" width="160">
</p>

<p align="center">
  <strong>Official starter template for Pakem Framework applications.</strong><br>
  <em>Productivity · Performance · Safety · Simplicity. Menenun mahakarya perangkat lunak modern dengan ketelitian canting dan kekuatan pakem berkecepatan Rust.</em>
</p>

<p align="center">
  <a href="https://crates.io/crates/pakem"><img src="https://img.shields.io/crates/v/pakem.svg" alt="Crates.io Version"></a>
  <a href="https://crates.io/crates/canting"><img src="https://img.shields.io/badge/CLI-canting-ec4899.svg" alt="Canting CLI"></a>
  <a href="https://github.com/pakem-rs/framework"><img src="https://img.shields.io/badge/Framework-pakem--rs%2Fframework-blue.svg" alt="Framework Repo"></a>
  <a href="https://github.com/pakem-rs/pakem"><img src="https://img.shields.io/badge/Starter%20Template-pakem--rs%2Fpakem-6366f1.svg" alt="Starter Repo"></a>
  <a href="https://pakem.my.id"><img src="https://img.shields.io/badge/Docs-pakem.my.id-06b6d4.svg" alt="Documentation"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-amber.svg" alt="License"></a>
</p>

---

## ⚡ Quick Start

### 1. Install Canting CLI
```bash
cargo install canting
```
*(Untuk memperbarui Canting ke versi terbaru kapan saja: `canting upgrade`)*

### 2. Buat Proyek Baru atau Siapkan Environment
```bash
# Membuat proyek baru (otomatis generate .env, APP_KEY, JWT_SECRET, dan storage link):
canting new my-app
cd my-app
```
Atau jika Anda meng-clone repository starter ini secara langsung:
```bash
cp .env.example .env
canting key:generate --jwt
canting storage:link
```

### 3. Jalankan Server Pengembangan
```bash
canting serve
# atau dengan auto-reload saat file berubah:
canting watch
```
Kunjungi aplikasi di browser 👉 **http://127.0.0.1:8000** 🎉

---

## 🛠️ Perintah CLI Canting

### Project, Server & Dependencies
- `canting new <Name> [--db sqlite|postgres|mysql|all]` — Membuat proyek Pakem baru lengkap dengan `.env`, `APP_KEY`, `JWT_SECRET`, dan symlink storage
- `canting serve` — Menjalankan server aplikasi (`cargo run`)
- `canting watch` — Menjalankan server dengan auto-reload saat kode berubah
- `canting tinker` — Terminal REPL interaktif untuk model, hash, dan query database
- `canting clean [--full]` — Membersihkan artifak build & cache yang tidak terpakai
- `canting update [--pakem-only]` — Memperbarui dependensi proyek (`Cargo.lock`)
- `canting upgrade` — Memperbarui toolchain CLI `canting` ke versi terbaru

### Scaffolding & Code Generators
- `canting make:controller <Name>` — Membuat Controller baru
- `canting make:model <Name>` — Membuat Model ORM & berkas migrasi
- `canting make:migration <Name>` — Membuat file migrasi kosong baru
- `canting make:crud <Name> [fields]` — Membuat fitur CRUD lengkap (Model, Controller, Migration, Views)
- `canting make:view <Name>` — Membuat template Blade baru (`resources/views/`)
- `canting make:factory <Name>` — Membuat Model Factory untuk seeding & testing
- `canting make:seeder <Name>` — Membuat Database Seeder baru
- `canting make:job <Name>` — Membuat Background Job queue baru
- `canting make:live <Name>` — Membuat komponen reaktif Pakem Live
- `canting make:auth` — Membuat sistem autentikasi instan (Register & Login)
- `canting aurora:install` — Memasang starter kit autentikasi & dashboard **Pakem Aurora**

### Database, Queue & Storage
- `canting migrate` — Menjalankan seluruh migrasi database yang tertunda
- `canting migrate:rollback` — Membatalkan migrasi database terakhir
- `canting migrate:status` — Menampilkan status masing-masing migrasi (`Ran` / `Pending`)
- `canting db:seed [--class UserSeeder]` — Mengisi data awal database via Seeder
- `canting queue:work` — Memproses antrean background job
- `canting storage:link` — Menghubungkan `public/storage` ke `storage/app/public` agar upload dapat diakses publik

### Security, AI & Deployment
- `canting key:generate [--jwt] [--show] [--force]` — Menghasilkan `APP_KEY` (dan opsional `JWT_SECRET`) 256-bit di `.env`
- `canting audit` — Audit keamanan, secret `.env`, dan konfigurasi produksi (Pakem Shield)
- `canting make:ai-context` — Membuat/menyegarkan konteks AI Agent (`AGENTS.md`, `.cursorrules`, `CLAUDE.md`)
- `canting make:ai-skill <Name>` — Membuat stub AI Skill & Tool Calling
- `canting clone:db [--with-controllers] [--with-factories]` — Reverse-engineering database yang sudah ada menjadi Model, Relasi & Migrasi Pakem
- `canting deploy:init [name] [--port 8000]` — Menghasilkan template deployment VPS internal (`systemd`, `nginx.conf`, `deploy.sh`, `.env.production.example`)

---

## 📚 Dokumentasi
Pelajari panduan lengkap dan tutorial berseri di portal resmi:  
👉 **[https://pakem.my.id](https://pakem.my.id)**

---

## 📄 Lisensi
Pakem Starter Kit dirilis di bawah [Lisensi MIT](LICENSE).
