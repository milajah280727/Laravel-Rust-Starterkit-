# Migrasi Laravel React Starter Kit ke Laravel Rust

Paket ini adalah hasil porting **Laravel React Starter Kit** (React 19, TypeScript, Inertia 3, Tailwind CSS 4, shadcn/ui) ke aplikasi **Laravel Rust**. Backend autentikasi ditulis ulang memakai API Laravel Rust (`Auth`, `Passwords`, `EmailVerification`), bukan Laravel Fortify/PHP.

## Yang sudah dimigrasi

| Fitur                                   | Status  | Catatan                                                    |
| --------------------------------------- | ------- | ---------------------------------------------------------- |
| Login, logout, remember me              | Selesai | `POST /login`, `POST /logout`                              |
| Registrasi + kirim link verifikasi      | Selesai | `POST /register`                                           |
| Lupa password + reset password          | Selesai | Token disimpan di cache, email bawaan `ResetPasswordEmail` |
| Verifikasi email + kirim ulang          | Selesai | `GET/POST /verify-email`, `GET /verify-email/{id}/{hash}`  |
| Dashboard                               | Selesai | `/dashboard`, wajib login dan email terverifikasi          |
| Settings profil (nama, email)           | Selesai | `GET/PATCH/DELETE /settings/profile`                       |
| Settings keamanan (ganti password)      | Selesai | `PUT /settings/password`                                   |
| Settings appearance (light/dark/system) | Selesai | `GET /settings/appearance`                                 |
| Hapus akun + konfirmasi password        | Selesai | `DELETE /settings/profile`                                 |
| Layout, sidebar, breadcrumbs, toast     | Selesai | shadcn/ui + Sonner                                         |
| Halaman error Inertia                   | Selesai | `resources/js/pages/Error.tsx`                             |
| Tests alur auth                         | Selesai | `tests/auth.rs` (8 test)                                   |

## Yang belum dimigrasi

- **Two-factor authentication (TOTP)** dan **passkeys/WebAuthn**: belum ada API bawaan di Laravel Rust. Komponen `manage-two-factor`, `manage-passkeys`, dan `two-factor-challenge` sengaja tidak disertakan.
- **Middleware konfirmasi password** (`RequirePassword` di Laravel PHP): belum ada padanan di Laravel Rust. Halaman security dapat diakses langsung setelah login; ganti password tetap meminta password lama.
- **Tim (Jetstream)** dan **API token**: bukan bagian React Starter Kit.

## Struktur file yang berubah

```
resources/js/
  app.tsx                         # entry Inertia + layout switch + tema
  routes.ts                       # shim pengganti Wayfinder
  routes/{login,register,password,verification,profile,security,appearance}.ts
  actions/App/Http/Controllers/Settings/{ProfileController,SecurityController}.ts
  pages/auth/{login,register,forgot-password,reset-password,verify-email}.tsx
  pages/dashboard.tsx
  pages/settings/{profile,security,appearance}.tsx
  pages/welcome.tsx
  components/ hooks/ layouts/ lib/ types/   # dari starter kit
resources/css/app.css             # tema Tailwind v4 + shadcn
components.json                   # konfigurasi shadcn
src/http/handlers/auth.rs         # login, register, reset, verifikasi
src/http/handlers/dashboard.rs    # dashboard (auth page "home")
src/http/handlers/settings.rs     # profil, password, hapus akun
src/http/handlers/welcome.rs      # welcome page
src/http/middleware/handle_inertia_requests.rs  # share auth.user, status, sidebarOpen
src/routes/web.rs                 # semua route auth + settings
src/models/user.rs                # MustVerifyEmail + From<&User> untuk mail
tests/auth.rs                     # 8 feature test alur auth
```

## Cara pakai

### Project baru

1. Salin seluruh isi paket ini ke folder project.
2. Salin `.env.example` menjadi `.env`, lalu isi `APP_KEY` dan `DATABASE_URL`.
3. Install dependency frontend:

   ```bash
   npm install
   npm run build
   ```

4. Jalankan migrasi dan server:

   ```bash
   laravel migrate
   laravel dev
   ```

### Project Laravel Rust yang sudah ada

Karena project masih fresh dari `laravel new --rust`, cukup timpa file yang ada di daftar atas. Jika kamu sudah punya perubahan, salin bertahap dan jaga `Cargo.toml` milikmu (terutama nama package dan fitur database).

## Perbedaan penting dibanding starter kit PHP

- **Wayfinder diganti shim.** Starter kit PHP memakai `@laravel/vite-plugin-wayfinder` untuk menghasilkan `@/routes`. Laravel Rust belum punya generator itu, jadi file `resources/js/routes.ts` dan `resources/js/routes/*.ts` menyediakan fungsi yang sama dengan path biasa. Tidak ada Ziggy yang perlu di-install.
- **Endpoint settings mengikuti starter kit PHP**: `PATCH /settings/profile`, `DELETE /settings/profile`, `PUT /settings/password`.
- **Props `status`** dibagikan lewat `HandleInertiaRequests` dari session flash. Nilai `"verification-link-sent"` dipakai halaman verify-email dan profile untuk menampilkan pesan sukses.
- **`passwordRules`** dikirim sebagai prop string (`minlength:12;requiredletter;requireddigit;requiredsymbol`) untuk atribut `passwordrules`.
- **Email verifikasi dan reset** memakai mailable bawaan Laravel Rust (`VerificationEmail`, `ResetPasswordEmail`). Pastikan queue worker berjalan di production karena email dikirim lewat queue.

## Verifikasi yang sudah dilakukan

- `cargo check` lolos.
- `cargo test` lolos: 8 test auth + test welcome/API (dijalankan dengan SQLite; konfigurasi project tetap PostgreSQL).
- `npm run types:check` lolos.
- `npm run build` lolos (Vite + Tailwind).
- Smoke test browser: login, register, verifikasi email, resend email, dashboard, profile, security, appearance, dan logout tampil dan berfungsi.

## Menjalankan test di project kamu

```bash
cargo test
```

Test membutuhkan database PostgreSQL yang dapat dibuat ulang oleh `refresh_database`. Pastikan `DATABASE_URL` di `.env` mengarah ke database lokal dan user database punya izin membuat database.
