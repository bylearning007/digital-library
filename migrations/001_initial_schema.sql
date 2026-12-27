-- Initial schema for Digital Library (SQLite)
-- Compatible with SQLx migration runner

CREATE TABLE IF NOT EXISTS categories (
    id TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    name TEXT NOT NULL,
    slug TEXT NOT NULL UNIQUE,
    description TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS users (
    id TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    email TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    full_name TEXT NOT NULL,
    phone TEXT,
    address TEXT,
    role TEXT NOT NULL DEFAULT 'member',
    is_active INTEGER NOT NULL DEFAULT 1,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS books (
    id TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    category_id TEXT,
    title TEXT NOT NULL,
    author TEXT NOT NULL,
    publisher TEXT,
    isbn TEXT,
    publication_year INTEGER,
    total_copies INTEGER NOT NULL DEFAULT 1,
    available_copies INTEGER NOT NULL DEFAULT 1,
    cover_image TEXT,
    file_path TEXT,
    synopsis TEXT,
    is_digital INTEGER NOT NULL DEFAULT 0,
    status TEXT NOT NULL DEFAULT 'available',
    views_count INTEGER NOT NULL DEFAULT 0,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (category_id) REFERENCES categories(id)
);

CREATE TABLE IF NOT EXISTS loans (
    id TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    book_id TEXT NOT NULL,
    user_id TEXT NOT NULL,
    loan_date DATETIME DEFAULT CURRENT_TIMESTAMP,
    due_date DATETIME NOT NULL,
    return_date DATETIME,
    fine_amount INTEGER NOT NULL DEFAULT 0,
    status TEXT NOT NULL DEFAULT 'active',
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (book_id) REFERENCES books(id),
    FOREIGN KEY (user_id) REFERENCES users(id)
);

CREATE TABLE IF NOT EXISTS reservations (
    id TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    book_id TEXT NOT NULL,
    user_id TEXT NOT NULL,
    reserved_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    pickup_until DATETIME,
    status TEXT NOT NULL DEFAULT 'active',
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (book_id) REFERENCES books(id),
    FOREIGN KEY (user_id) REFERENCES users(id)
);

CREATE TABLE IF NOT EXISTS donations (
    id TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    donor_name TEXT,
    donor_email TEXT,
    amount INTEGER NOT NULL DEFAULT 0,
    currency TEXT NOT NULL DEFAULT 'IDR',
    method TEXT NOT NULL DEFAULT 'bank_transfer',
    status TEXT NOT NULL DEFAULT 'pending',
    message TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS reading_progress (
    id TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    user_id TEXT NOT NULL,
    book_id TEXT NOT NULL,
    page INTEGER NOT NULL DEFAULT 0,
    percent REAL NOT NULL DEFAULT 0.0,
    last_read_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id),
    FOREIGN KEY (book_id) REFERENCES books(id),
    UNIQUE(user_id, book_id)
);

CREATE TABLE IF NOT EXISTS favorites (
    id TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    user_id TEXT NOT NULL,
    book_id TEXT NOT NULL,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id),
    FOREIGN KEY (book_id) REFERENCES books(id),
    UNIQUE(user_id, book_id)
);

-- Seed categories
INSERT OR IGNORE INTO categories (id, name, slug, description) VALUES
('cat-fiksi', 'Fiksi', 'fiksi', 'Novel, cerita pendek, dan karya fiksi lainnya'),
('cat-nonfiksi', 'Non-Fiksi', 'non-fiksi', 'Buku pelajaran, biografi, dan karya non-fiksi'),
('cat-ilmu', 'Ilmu Pengetahuan', 'ilmu-pengetahuan', 'Sains, teknologi, matematika, dan ilmu pengetahuan'),
('cat-anak', 'Anak-Anak', 'anak-anak', 'Buku cerita dan pembelajaran untuk anak'),
('cat-referensi', 'Referensi', 'referensi', 'Ensiklopedia, kamus, dan buku referensi'),
('cat-majalah', 'Majalah', 'majalah', 'Majalah dan jurnal periodik');

-- Seed sample books (digital = available to read online)
INSERT OR IGNORE INTO books (id, category_id, title, author, publisher, isbn, publication_year, total_copies, available_copies, cover_image, file_path, synopsis, is_digital, status, views_count) VALUES
('book-001', 'cat-fiksi', 'Laskar Pelangi', 'Andrea Hirata', 'Bentang Pustaka', '978-979-1234-56-7', 2005, 5, 5, '/static/images/cover-laskar.jpg', '/uploads/books/laskar-pelangi.pdf', 'Cerita tentang sejumlah anak-anak dari pedalaman Belitung yang memiliki semangat belajar yang luar biasa.', 1, 'available', 142),
('book-002', 'cat-ilmu', 'Kosmologi Modern', 'Stephen Hawking', 'Gramedia Pustaka Utama', '978-602-1234-78-9', 2020, 3, 3, '/static/images/cover-kosmologi.jpg', '/uploads/books/kosmologi.pdf', 'Pengantar tentang alam semesta, waktu, dan ruang dari salah satu fisikawan terkemuka.', 1, 'available', 89),
('book-003', 'cat-anak', 'Dongeng Nusantara', 'Compilation', 'Pustaka Anak Indonesia', NULL, 2019, 10, 10, '/static/images/cover-dongeng.jpg', '/uploads/books/dongeng-nusantara.epub', 'Kumpulan dongeng rakyat dari berbagai daerah di Indonesia.', 1, 'available', 203),
('book-004', 'cat-nonfiksi', 'Sejarah Indonesia', 'Mohammad Yamin', 'Balai Pustaka', '978-979-407-123-4', 2018, 4, 4, '/static/images/cover-sejarah.jpg', '/uploads/books/sejarah-indonesia.pdf', 'Garis besar sejarah Indonesia dari masa prajarah hingga reformasi.', 1, 'available', 156),
('book-005', 'cat-referensi', 'Kamus Besar Bahasa Indonesia', 'Tim Penyusun', 'Balai Pustaka', NULL, 2021, 2, 2, '/static/images/cover-kbbi.jpg', NULL, 'Kamus resmi bahasa Indonesia edisi terbaru.', 0, 'available', 67),
('book-006', 'cat-majalah', 'Majalah Teknologi Edisi 2024', 'Redaksi Tekno', 'Media Tekno', NULL, 2024, 8, 8, '/static/images/cover-majalah.jpg', '/uploads/books/majalah-tekno.pdf', 'Edisi tahunan majalah teknologi dengan ulasan gadget terbaru.', 1, 'available', 45);

-- Seed admin user (password: admin123)
INSERT OR IGNORE INTO users (id, email, password_hash, full_name, role, is_active) VALUES
('admin-001', 'admin@perpus.id', '$2b$12$uPjHMs7FatZ1yBeNU6tL0.RETK7w0It2Wdzz7UO1vY4zJ.eJTO63G', 'Administrator', 'admin', 1);

-- Seed member user (password: member123)
INSERT OR IGNORE INTO users (id, email, password_hash, full_name, role, is_active) VALUES
('member-001', 'member@perpus.id', '$2b$12$ZlFB2q9vCIcSCNTHI84YP.5WaY2wz.vlwu44RExPEKYR44w/wR8w.', 'Anggota Contoh', 'member', 1);
