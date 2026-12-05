# Mô hình dữ liệu: N-09

## users (mở rộng)

id, name, email (nullable, unique), phone (nullable, unique), password (băm), remember_token, role enum(owner|manager|staff|kitchen) default staff, active bool default true, created_at, updated_at.

## user_branches

id, user_id (FK users, cascade delete), branch_id (FK branches, cascade delete), station string nullable, created_at, updated_at; unique(user_id, branch_id).
