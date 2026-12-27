# Perpustakaan Digital Nusantara

Aplikasi perpustakaan digital berbasis web dengan Rust, Axum, SQLite, dan Tailwind CSS. Dirancang untuk standar pengelolaan perpustakaan profesional dan bermutu.

## Fitur Utama

### Akses Terbuka (Open Access)
- Setiap pengunjung dapat langsung membaca seluruh buku digital tanpa harus daftar anggota
- Tidak ada paywall atau wajib login untuk membaca e-book

### Katalog Publik
- Pencarian buku (judul, penulis, ISBN)
- Filter berdasarkan kategori
- Pagination
- Tampilan responsif (mobile-friendly)

### Pembaca Buku Digital
- PDF.js viewer di browser (tidak perlu download)
- Simpan progres baca (untuk anggota yang login)

### Keanggunaan Opsional
- Registrasi dan login anggota
- Peminjaman buku fisik (dengan batas waktu dan denda keterlambatan)
- Reservasi / Hold buku
- Favorit / daftar bacaan
- Riwayat peminjaman

### Donasi / Apresiasi
- Halaman donasi dengan multiple metode (PayPal, Saweria, Trakteer, Transfer Bank)
- Formulir donasi langsung (status awal `pending` sampai diverifikasi admin)
- Admin memverifikasi donasi di `/admin/donations` (Terima → `completed`, Tolak → `cancelled`); hanya donasi `completed` yang dihitung ke total
- Tampilan total terkumpul (donasi `completed`)
- `GET /health` dan `GET /api/health` - Pemeriksaan kesehatan server & database

### REST API (untuk Aplikasi Mobile / APK)
- `GET /api/books` - Daftar buku
- `GET /api/books/:id` - Detail buku
- `GET /api/search` - Pencarian
- `GET /api/categories` - Kategori
- `GET /api/books/:id/read` - URL pembaca
- `POST /api/auth/register` - Registrasi
- `POST /api/auth/login` - Login
- `GET /api/member/profile` - Profil anggota
- `GET /api/member/loans` - Peminjaman anggota
- `GET/POST /api/member/favorites` - Favorit
- `GET/POST /api/member/reading-progress/:book_id` - Progres baca
- `GET /api/donasi` - Info donasi

### Admin & Petugas
- Dashboard statistik
- Kelola buku (CRUD)
- Kelola kategori
- Kelola anggota
- Peminjaman & pengembalian buku fisik
- Laporan

## Teknologi Stack

| Layer | Teknologi |
|-------|-----------|
| Runtime | Tokio |
| Web Framework | Axum |
| Database | SQLite (SQLx) - mudah diganti ke PostgreSQL |
| Template | Askama |
| CSS | Tailwind CSS |
| PDF Viewer | PDF.js (Mozilla) |
| Interaktivitas | Alpine.js (via CDN) |
| Auth | Session cookie + bcrypt |

## Instalasi & Menjalankan

### 1. Clone / Buat folder proyek
```bash
cd digital-library
```

### 2. Konfigurasi environment
```bash
cp .env.example .env
# Edit .env sesuai kebutuhan
```

### 3. Jalankan dengan cargo
```bash
cargo run
```

Akses: `http://localhost:3000`

> File database SQLite dibuat otomatis (`create_if_missing`) dan migrasi + data contoh dijalankan saat pertama kali server start — tidak perlu `touch database.sqlite`.

### 4. Build untuk produksi
```bash
cargo build --release
```

### 5. Docker
```bash
docker build -t digital-library .
docker run -p 3000:3000 --env-file .env digital-library
```

## Akun Default (Seed Data)

| Role | Email | Password |
|------|-------|----------|
| Admin | admin@perpus.id | admin123 |
| Member | member@perpus.id | member123 |

## Struktur Folder

```
digital-library/
├── Cargo.toml
├── .env.example
├── Dockerfile
├── migrations/
│   ├── 001_initial_schema.sql
│   └── 002_fix_asset_paths.sql
├── src/
│   ├── main.rs
│   ├── config.rs
│   ├── db.rs
│   ├── state.rs
│   ├── errors.rs
│   ├── models/         # Model data (user, book, loan, donation, etc.)
│   ├── handlers/       # Route handlers (public, auth, admin, api, etc.)
│   ├── middleware/
│   ├── services/
│   └── utils/
├── templates/          # Askama HTML templates
│   ├── layout/
│   ├── public/
│   ├── auth/
│   ├── member/
│   ├── admin/
│   └── librarian/
├── static/             # CSS, JS, gambar sampul
│   ├── images/         # Sampul contoh (.svg)
│   └── uploads/books/  # File buku contoh (.pdf) — ganti dengan koleksi asli
└── templates/          # Template HTML (layout lama; halaman aktif dirender dari handlers)
```

## REST API untuk Mobile App / APK

Semua endpoint API berada di prefix `/api`. Contoh penggunaan:

```bash
# Daftar buku
GET /api/books?q=pelangi&page=1&per_page=20

# Detail buku
GET /api/books/book-001

# Login anggota
POST /api/auth/login
Content-Type: application/json
{"email": "member@perpus.id", "password": "member123"}

# Progres baca (dengan token Bearer)
POST /api/member/reading-progress/book-001
Authorization: Bearer session_UUID
{"page": 45, "percent": 23.5}
```

Untuk membangun APK (Android), Anda dapat menggunakan Flutter, React Native, atau native Android yang memanggil API di atas. Sertakan `Authorization: Bearer session_<user_id>` header untuk endpoint yang memerlukan autentikasi.

## Lisensi

MIT
