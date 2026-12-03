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

### 1. Jalankan Server Pengembangan
```bash
canting serve
# atau dengan auto-reload:
canting watch
```
Kunjungi aplikasi di browser 👉 **http://127.0.0.1:8000** 🎉

---

## 🛠️ Perintah CLI Canting
- `canting make:controller <Name>` — Membuat Controller baru
- `canting make:model <Name>` — Membuat Model ORM & Berkas Migrasi
- `canting make:crud <Name> [fields]` — Membuat fitur CRUD lengkap dalam 1 detik
- `canting make:auth` — Membuat sistem autentikasi instan
- `canting aurora:install` — Memasang starter kit autentikasi & dashboard **Pakem Aurora**
- `canting make:live <Name>` — Membuat komponen reaktif Pakem Live
- `canting key:generate` — Menghasilkan `APP_KEY` 256-bit untuk enkripsi & session
- `canting migrate` — Menjalankan migrasi database
- `canting tinker` — Terminal REPL interaktif model & database
- `canting audit` — Audit keamanan dan postur konfigurasi aplikasi
- `canting update` — Memperbarui dependensi proyek (`--pakem-only`)

---

## 📚 Dokumentasi
Pelajari panduan lengkap dan tutorial berseri di portal resmi:  
👉 **[https://pakem.my.id](https://pakem.my.id)**

---

## 📄 Lisensi
Pakem Starter Kit dirilis di bawah [Lisensi MIT](LICENSE).
