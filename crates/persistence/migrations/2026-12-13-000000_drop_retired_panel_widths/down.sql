ALTER TABLE windows ADD COLUMN warp_ai_width FLOAT CHECK (warp_ai_width >= 0);
ALTER TABLE windows ADD COLUMN warp_drive_index_width FLOAT CHECK (warp_drive_index_width >= 0);
