# Bản đồ code (tự sinh — không sửa tay)

Sinh bởi `scripts/gen-code-map.sh`. Chạy lại sau khi thêm/xóa file để cập nhật.
Dùng để tra nhanh đường dẫn file theo thư mục/module **trước khi Glob/Grep tìm theo tên**;
vẫn cần Grep khi tìm theo nội dung/symbol bên trong file.

## `app/be/src/`

- `app/be/src/app.rs`
- `app/be/src/audit.rs`
- `app/be/src/events.rs`
- `app/be/src/lib.rs`
- `app/be/src/main.rs`
- `app/be/src/testing.rs`

### `app/be/src/config/`

- `app/be/src/config/cors.rs`
- `app/be/src/config/database.rs`
- `app/be/src/config/mod.rs`

### `app/be/src/http/`

- `app/be/src/http/error.rs`
- `app/be/src/http/handlers/areas.rs`
- `app/be/src/http/handlers/auth.rs`
- `app/be/src/http/handlers/branch_hours.rs`
- `app/be/src/http/handlers/branch_item_overrides.rs`
- `app/be/src/http/handlers/branch_item_prices.rs`
- `app/be/src/http/handlers/branch_item_sold_out.rs`
- `app/be/src/http/handlers/branch_settings.rs`
- `app/be/src/http/handlers/branches.rs`
- `app/be/src/http/handlers/brand.rs`
- `app/be/src/http/handlers/categories.rs`
- `app/be/src/http/handlers/customer_menu.rs`
- `app/be/src/http/handlers/customer_sessions.rs`
- `app/be/src/http/handlers/health.rs`
- `app/be/src/http/handlers/item_option_groups.rs`
- `app/be/src/http/handlers/menu_item_status.rs`
- `app/be/src/http/handlers/menu_items.rs`
- `app/be/src/http/handlers/mod.rs`
- `app/be/src/http/handlers/option_groups.rs`
- `app/be/src/http/handlers/orders.rs`
- `app/be/src/http/handlers/service_requests.rs`
- `app/be/src/http/handlers/tables.rs`
- `app/be/src/http/handlers/uploads.rs`
- `app/be/src/http/handlers/users.rs`
- `app/be/src/http/middleware/branches.rs`
- `app/be/src/http/middleware/menu_cache.rs`
- `app/be/src/http/middleware/mod.rs`
- `app/be/src/http/middleware/roles.rs`
- `app/be/src/http/mod.rs`

### `app/be/src/models/`

- `app/be/src/models/mod.rs`
- `app/be/src/models/order_batch.rs`
- `app/be/src/models/order_item.rs`
- `app/be/src/models/user.rs`

### `app/be/src/routes/`

- `app/be/src/routes/api.rs`
- `app/be/src/routes/api/accounts.rs`
- `app/be/src/routes/api/approvals.rs`
- `app/be/src/routes/api/brand.rs`
- `app/be/src/routes/api/calls.rs`
- `app/be/src/routes/api/customer.rs`
- `app/be/src/routes/api/kds.rs`
- `app/be/src/routes/api/menu.rs`
- `app/be/src/routes/api/orders.rs`
- `app/be/src/routes/api/overrides.rs`
- `app/be/src/routes/api/pricing.rs`
- `app/be/src/routes/api/realtime.rs`
- `app/be/src/routes/api/reports.rs`
- `app/be/src/routes/api/service.rs`
- `app/be/src/routes/api/tables.rs`
- `app/be/src/routes/channels.rs`
- `app/be/src/routes/mod.rs`
- `app/be/src/routes/web.rs`

### `app/be/src/services/`

- `app/be/src/services/areas.rs`
- `app/be/src/services/branch_hours.rs`
- `app/be/src/services/branches.rs`
- `app/be/src/services/categories.rs`
- `app/be/src/services/effective_menu.rs`
- `app/be/src/services/images.rs`
- `app/be/src/services/menu_cache.rs`
- `app/be/src/services/menu_items.rs`
- `app/be/src/services/mod.rs`
- `app/be/src/services/opening_hours.rs`
- `app/be/src/services/option_groups.rs`
- `app/be/src/services/table_sessions.rs`
- `app/be/src/services/tables.rs`

## `app/be/database/migrations/`

- `app/be/database/migrations/2026_12_05_000001_create_users_table.rs`
- `app/be/database/migrations/2026_12_05_000002_create_jobs_table.rs`
- `app/be/database/migrations/2026_12_05_000003_create_brand_settings_table.rs`
- `app/be/database/migrations/2026_12_05_000004_create_branches_table.rs`
- `app/be/database/migrations/2026_12_05_000005_alter_users_add_role_phone_active.rs`
- `app/be/database/migrations/2026_12_05_000006_create_user_branches_table.rs`
- `app/be/database/migrations/2026_12_05_000007_create_audit_logs_table.rs`
- `app/be/database/migrations/2026_12_05_000008_create_categories_table.rs`
- `app/be/database/migrations/2026_12_05_000009_create_menu_items_table.rs`
- `app/be/database/migrations/2026_12_05_000010_create_areas_table.rs`
- `app/be/database/migrations/2026_12_05_000011_create_cache_table.rs`
- `app/be/database/migrations/2026_12_05_000020_create_tables_table.rs`
- `app/be/database/migrations/2026_12_05_000021_create_table_sessions_table.rs`
- `app/be/database/migrations/2026_12_05_000022_create_branch_item_overrides_table.rs`
- `app/be/database/migrations/2026_12_06_000001_create_option_groups_table.rs`
- `app/be/database/migrations/2026_12_06_000002_create_options_table.rs`
- `app/be/database/migrations/2026_12_06_000003_create_item_option_groups_table.rs`
- `app/be/database/migrations/2026_12_06_000023_alter_branches_add_kitchen_alert_minutes.rs`
- `app/be/database/migrations/2026_12_06_000030_create_service_requests_table.rs`
- `app/be/database/migrations/2026_12_06_000040_create_order_batches_table.rs`
- `app/be/database/migrations/2026_12_06_000041_create_order_items_table.rs`
- `app/be/database/migrations/2026_12_06_000050_alter_branch_item_overrides_add_sold_out.rs`
- `app/be/database/migrations/2026_12_06_000051_alter_branch_item_overrides_add_price.rs`
- `app/be/database/migrations/2026_12_07_000001_alter_menu_items_add_approval_status.rs`
- `app/be/database/migrations/2026_12_07_000002_create_item_approvals_table.rs`
- `app/be/database/migrations/2026_12_07_000060_create_price_history_table.rs`

## `app/be/database/seeders/`

- `app/be/database/seeders/branches.rs`
- `app/be/database/seeders/mod.rs`
- `app/be/database/seeders/orders.rs`
- `app/be/database/seeders/users.rs`

## `app/be/tests/`

- `app/be/tests/api.rs`
- `app/be/tests/areas.rs`
- `app/be/tests/audit_logs.rs`
- `app/be/tests/auth.rs`
- `app/be/tests/auth_throttle.rs`
- `app/be/tests/branch_hours.rs`
- `app/be/tests/branch_item_overrides.rs`
- `app/be/tests/branch_item_prices.rs`
- `app/be/tests/branch_item_sold_out.rs`
- `app/be/tests/branch_settings.rs`
- `app/be/tests/branches.rs`
- `app/be/tests/branches_access.rs`
- `app/be/tests/branches_pause.rs`
- `app/be/tests/brand.rs`
- `app/be/tests/brand_settings_and_branches.rs`
- `app/be/tests/broadcast_auth.rs`
- `app/be/tests/broadcast_spike.rs`
- `app/be/tests/categories.rs`
- `app/be/tests/categories_reorder.rs`
- `app/be/tests/channels_realtime.rs`
- `app/be/tests/customer_menu.rs`
- `app/be/tests/customer_scan.rs`
- `app/be/tests/database.rs`
- `app/be/tests/effective_menu.rs`
- `app/be/tests/errors.rs`
- `app/be/tests/garage_spike.rs`
- `app/be/tests/item_approvals_migration.rs`
- `app/be/tests/item_option_groups.rs`
- `app/be/tests/menu_item_api.rs`
- `app/be/tests/menu_items.rs`
- `app/be/tests/menu_items_list.rs`
- `app/be/tests/opening_hours.rs`
- `app/be/tests/option_groups.rs`
- `app/be/tests/order_batches.rs`
- `app/be/tests/price_history.rs`
- `app/be/tests/roles.rs`
- `app/be/tests/seeders.rs`
- `app/be/tests/service_requests.rs`
- `app/be/tests/session_orders.rs`
- `app/be/tests/session_revoke.rs`
- `app/be/tests/staff_accounts.rs`
- `app/be/tests/staff_status.rs`
- `app/be/tests/table_sessions.rs`
- `app/be/tests/tables.rs`
- `app/be/tests/uploads.rs`
- `app/be/tests/users_and_user_branches.rs`

## `app/fe/src/`

- `app/fe/src/App.vue`
- `app/fe/src/main.ts`

### `app/fe/src/__tests__/`

- `app/fe/src/__tests__/admin-layout.spec.ts`
- `app/fe/src/__tests__/api-error.spec.ts`
- `app/fe/src/__tests__/area-form.spec.ts`
- `app/fe/src/__tests__/area-view.spec.ts`
- `app/fe/src/__tests__/areas.spec.ts`
- `app/fe/src/__tests__/auth-guard.spec.ts`
- `app/fe/src/__tests__/auth.spec.ts`
- `app/fe/src/__tests__/branch-form.spec.ts`
- `app/fe/src/__tests__/branch-hours.spec.ts`
- `app/fe/src/__tests__/branch-menu-view.spec.ts`
- `app/fe/src/__tests__/branch-settings.spec.ts`
- `app/fe/src/__tests__/branch-view.spec.ts`
- `app/fe/src/__tests__/branch.spec.ts`
- `app/fe/src/__tests__/branches.spec.ts`
- `app/fe/src/__tests__/brand-view.spec.ts`
- `app/fe/src/__tests__/brand.spec.ts`
- `app/fe/src/__tests__/categories.spec.ts`
- `app/fe/src/__tests__/category-form.spec.ts`
- `app/fe/src/__tests__/category-view.spec.ts`
- `app/fe/src/__tests__/customer-scan.spec.ts`
- `app/fe/src/__tests__/customerLayout.spec.ts`
- `app/fe/src/__tests__/echo.spec.ts`
- `app/fe/src/__tests__/form-errors.spec.ts`
- `app/fe/src/__tests__/format.spec.ts`
- `app/fe/src/__tests__/image-upload.spec.ts`
- `app/fe/src/__tests__/image-uploader.spec.ts`
- `app/fe/src/__tests__/kds-layout.spec.ts`
- `app/fe/src/__tests__/login-view.spec.ts`
- `app/fe/src/__tests__/menu-item-form.spec.ts`
- `app/fe/src/__tests__/menu-item-list-view.spec.ts`
- `app/fe/src/__tests__/menu-items.spec.ts`
- `app/fe/src/__tests__/option-groups.spec.ts`
- `app/fe/src/__tests__/router.spec.ts`
- `app/fe/src/__tests__/staff-actions.spec.ts`
- `app/fe/src/__tests__/staff-form.spec.ts`
- `app/fe/src/__tests__/staff-view.spec.ts`
- `app/fe/src/__tests__/staff.spec.ts`
- `app/fe/src/__tests__/table-view.spec.ts`
- `app/fe/src/__tests__/tables.spec.ts`
- `app/fe/src/__tests__/theme.spec.ts`
- `app/fe/src/__tests__/useEcho.spec.ts`
- `app/fe/src/__tests__/utils.spec.ts`

### `app/fe/src/assets/`


### `app/fe/src/components/`

- `app/fe/src/components/BranchSwitcher.vue`
- `app/fe/src/components/ConnectionBanner.vue`
- `app/fe/src/components/FieldError.vue`
- `app/fe/src/components/ImageUploader.vue`
- `app/fe/src/components/LogoutButton.vue`
- `app/fe/src/components/ThemeToggle.vue`
- `app/fe/src/components/admin/AdminLayout.vue`
- `app/fe/src/components/admin/AreaFormDialog.vue`
- `app/fe/src/components/admin/BranchFormDialog.vue`
- `app/fe/src/components/admin/BranchHoursDialog.vue`
- `app/fe/src/components/admin/BranchSettingsDialog.vue`
- `app/fe/src/components/admin/CategoryFormDialog.vue`
- `app/fe/src/components/admin/MenuItemFormDialog.vue`
- `app/fe/src/components/admin/OptionFormDialog.vue`
- `app/fe/src/components/admin/StaffConfirmDialog.vue`
- `app/fe/src/components/admin/StaffFormDialog.vue`
- `app/fe/src/components/admin/StaffPasswordDialog.vue`
- `app/fe/src/components/admin/TableBulkDialog.vue`
- `app/fe/src/components/customer/CustomerFooter.vue`
- `app/fe/src/components/ui/button/Button.vue`
- `app/fe/src/components/ui/button/index.ts`

### `app/fe/src/composables/`

- `app/fe/src/composables/useEcho.ts`

### `app/fe/src/layouts/`

- `app/fe/src/layouts/CustomerLayout.vue`
- `app/fe/src/layouts/KdsLayout.vue`
- `app/fe/src/layouts/useCustomerShell.ts`

### `app/fe/src/lib/`

- `app/fe/src/lib/admin-nav.ts`
- `app/fe/src/lib/api.ts`
- `app/fe/src/lib/areas.ts`
- `app/fe/src/lib/branchHours.ts`
- `app/fe/src/lib/branchMenu.ts`
- `app/fe/src/lib/branches.ts`
- `app/fe/src/lib/brand.ts`
- `app/fe/src/lib/categories.ts`
- `app/fe/src/lib/echo.ts`
- `app/fe/src/lib/formErrors.ts`
- `app/fe/src/lib/format.ts`
- `app/fe/src/lib/imageUpload.ts`
- `app/fe/src/lib/menuItems.ts`
- `app/fe/src/lib/optionGroups.ts`
- `app/fe/src/lib/staff.ts`
- `app/fe/src/lib/tables.ts`
- `app/fe/src/lib/theme.ts`
- `app/fe/src/lib/utils.ts`

### `app/fe/src/router/`

- `app/fe/src/router/admin.ts`
- `app/fe/src/router/auth.ts`
- `app/fe/src/router/branch.ts`
- `app/fe/src/router/customer.ts`
- `app/fe/src/router/guard.ts`
- `app/fe/src/router/index.ts`
- `app/fe/src/router/kds.ts`

### `app/fe/src/stores/`

- `app/fe/src/stores/auth.ts`
- `app/fe/src/stores/customerSession.ts`

### `app/fe/src/views/`

- `app/fe/src/views/AuthSpikeView.vue`
- `app/fe/src/views/BranchSelectView.vue`
- `app/fe/src/views/EchoSpikeView.vue`
- `app/fe/src/views/HomeView.vue`
- `app/fe/src/views/LoginView.vue`
- `app/fe/src/views/NotFoundView.vue`
- `app/fe/src/views/PrivateEchoSpikeView.vue`
- `app/fe/src/views/admin/AreaListView.vue`
- `app/fe/src/views/admin/BranchListView.vue`
- `app/fe/src/views/admin/BranchMenuView.vue`
- `app/fe/src/views/admin/BrandView.vue`
- `app/fe/src/views/admin/CategoryListView.vue`
- `app/fe/src/views/admin/MenuItemListView.vue`
- `app/fe/src/views/admin/OptionGroupListView.vue`
- `app/fe/src/views/admin/StaffListView.vue`
- `app/fe/src/views/admin/TableListView.vue`
- `app/fe/src/views/customer/ScanView.vue`
- `app/fe/src/views/placeholder/AdminHomeView.vue`
- `app/fe/src/views/placeholder/CustomerHomeView.vue`
- `app/fe/src/views/placeholder/KdsHomeView.vue`

