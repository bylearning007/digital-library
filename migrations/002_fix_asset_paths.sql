-- Point seed covers/books at assets that actually ship with the project.
UPDATE books SET cover_image = replace(cover_image, '.jpg', '.svg') WHERE cover_image LIKE '%.jpg';
UPDATE books SET file_path = '/uploads/books/dongeng-nusantara.pdf' WHERE id = 'book-003';
