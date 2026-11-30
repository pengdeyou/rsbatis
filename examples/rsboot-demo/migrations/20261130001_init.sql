-- rsboot-demo 初始化表结构（SQLite）
-- 与 fastapi-demo 的 SQLAlchemy 模型一一对应：25 张表（24 个 CRUD 模块 + 1 张仅内部使用的用户组关系表）。
-- 主键由应用层 snowflake 生成，这里只声明 INTEGER PRIMARY KEY，不用 AUTOINCREMENT。
-- 布尔/状态列统一用 INTEGER（0/1），时间列用 DATETIME（TEXT 存 ISO 时间）。

CREATE TABLE IF NOT EXISTS "tb_sys_app" (
    "id" INTEGER PRIMARY KEY,
    "tenant_id" INTEGER NOT NULL,
    "app_code" TEXT NOT NULL,
    "short_name" TEXT,
    "app_name" TEXT,
    "source" TEXT,
    "sort" INTEGER,
    "remark" TEXT,
    "created_by" INTEGER,
    "create_dept" INTEGER,
    "updated_by" INTEGER,
    "status" INTEGER NOT NULL,
    "created_at" DATETIME,
    "updated_at" DATETIME,
    "deleted_at" DATETIME,
    "is_deleted" INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS "tb_sys_config" (
    "id" INTEGER PRIMARY KEY,
    "tenant_id" INTEGER NOT NULL,
    "config_key" TEXT NOT NULL,
    "config_value" TEXT,
    "config_type" TEXT,
    "remark" TEXT,
    "status" INTEGER NOT NULL,
    "created_at" DATETIME,
    "updated_at" DATETIME,
    "deleted_at" DATETIME,
    "is_deleted" INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS "tb_sys_dept" (
    "id" INTEGER PRIMARY KEY,
    "tenant_id" INTEGER NOT NULL,
    "parent_id" INTEGER NOT NULL,
    "ancestors" TEXT NOT NULL,
    "dept_code" TEXT,
    "dept_category" INTEGER,
    "dept_name" TEXT NOT NULL,
    "full_name" TEXT,
    "sort" INTEGER NOT NULL,
    "remark" TEXT,
    "short_name" TEXT,
    "source" TEXT,
    "status" INTEGER,
    "created_at" DATETIME,
    "updated_at" DATETIME,
    "deleted_at" DATETIME,
    "is_deleted" INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS "tb_sys_dict_data" (
    "id" INTEGER PRIMARY KEY,
    "label" TEXT NOT NULL,
    "value" TEXT NOT NULL,
    "extend" TEXT,
    "status" INTEGER NOT NULL,
    "sort" INTEGER NOT NULL,
    "dict_type_id" INTEGER NOT NULL,
    "created_at" DATETIME,
    "updated_at" DATETIME,
    "deleted_at" DATETIME
);

CREATE TABLE IF NOT EXISTS "tb_sys_dict_type" (
    "id" INTEGER PRIMARY KEY,
    "name" TEXT NOT NULL,
    "type" TEXT NOT NULL,
    "status" INTEGER NOT NULL,
    "desc" TEXT,
    "created_at" DATETIME,
    "updated_at" DATETIME,
    "deleted_at" DATETIME
);

CREATE TABLE IF NOT EXISTS "tb_sys_link" (
    "id" INTEGER PRIMARY KEY,
    "tenant_id" TEXT NOT NULL,
    "code" TEXT,
    "url" TEXT,
    "name" TEXT,
    "source" TEXT,
    "sort" INTEGER,
    "remark" TEXT,
    "created_by" INTEGER,
    "create_dept" INTEGER,
    "updated_by" INTEGER,
    "status" INTEGER NOT NULL,
    "created_at" DATETIME,
    "updated_at" DATETIME,
    "deleted_at" DATETIME,
    "is_deleted" INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS "tb_sys_operation_log" (
    "id" INTEGER PRIMARY KEY,
    "ip" TEXT,
    "method" TEXT,
    "path" TEXT,
    "status" INTEGER,
    "latency" INTEGER,
    "agent" TEXT,
    "error_message" TEXT,
    "body" TEXT,
    "resp" TEXT,
    "user_id" INTEGER,
    "created_at" DATETIME,
    "updated_at" DATETIME,
    "deleted_at" DATETIME
);

CREATE TABLE IF NOT EXISTS "tb_sys_menu" (
    "id" INTEGER PRIMARY KEY,
    "menu_level" INTEGER NOT NULL,
    "parent_id" INTEGER NOT NULL,
    "module_id" INTEGER,
    "path" TEXT,
    "name" TEXT,
    "hidden" INTEGER NOT NULL,
    "component" TEXT,
    "sort" INTEGER NOT NULL,
    "active_name" TEXT,
    "keep_alive" INTEGER NOT NULL,
    "default_menu" INTEGER NOT NULL,
    "title" TEXT,
    "icon" TEXT,
    "close_tab" INTEGER NOT NULL,
    "created_at" DATETIME,
    "updated_at" DATETIME,
    "deleted_at" DATETIME
);

CREATE TABLE IF NOT EXISTS "tb_sys_menu_button" (
    "id" INTEGER PRIMARY KEY,
    "menu_id" INTEGER NOT NULL,
    "name" TEXT NOT NULL,
    "desc" TEXT,
    "created_at" DATETIME,
    "updated_at" DATETIME,
    "deleted_at" DATETIME
);

CREATE TABLE IF NOT EXISTS "tb_sys_menu_param" (
    "id" INTEGER PRIMARY KEY,
    "menu_id" INTEGER NOT NULL,
    "name" TEXT NOT NULL,
    "value" TEXT,
    "type" TEXT
);

CREATE TABLE IF NOT EXISTS "tb_sys_module" (
    "id" INTEGER PRIMARY KEY,
    "tenant_id" INTEGER NOT NULL,
    "module_code" TEXT NOT NULL,
    "short_name" TEXT,
    "module_name" TEXT,
    "source" TEXT,
    "sort" INTEGER,
    "remark" TEXT,
    "created_by" INTEGER,
    "create_dept" INTEGER,
    "updated_by" INTEGER,
    "status" INTEGER NOT NULL,
    "created_at" DATETIME,
    "updated_at" DATETIME,
    "deleted_at" DATETIME,
    "is_deleted" INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS "tb_sys_module_menu" (
    "id" INTEGER PRIMARY KEY,
    "module_id" TEXT NOT NULL,
    "menu_id" INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS "tb_sys_notice" (
    "id" INTEGER PRIMARY KEY,
    "tenant_id" TEXT NOT NULL,
    "title" TEXT,
    "category" INTEGER,
    "release_time" DATETIME,
    "contact" TEXT,
    "content" TEXT,
    "created_by" INTEGER,
    "create_dept" INTEGER,
    "updated_by" INTEGER,
    "status" INTEGER NOT NULL,
    "created_at" DATETIME,
    "updated_at" DATETIME,
    "deleted_at" DATETIME,
    "is_deleted" INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS "tb_sys_org" (
    "id" INTEGER PRIMARY KEY,
    "tenant_id" INTEGER NOT NULL,
    "category" INTEGER,
    "org_code" TEXT,
    "org_name" TEXT,
    "sort" INTEGER,
    "remark" TEXT,
    "created_by" INTEGER,
    "create_dept" INTEGER,
    "updated_by" INTEGER,
    "status" INTEGER NOT NULL,
    "short_name" TEXT,
    "source" TEXT,
    "created_at" DATETIME,
    "updated_at" DATETIME,
    "deleted_at" DATETIME,
    "is_deleted" INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS "tb_sys_permission" (
    "id" INTEGER PRIMARY KEY,
    "ptype" TEXT NOT NULL,
    "v0" TEXT,
    "v1" TEXT,
    "v2" TEXT,
    "v3" TEXT,
    "v4" TEXT,
    "v5" TEXT,
    "created_at" DATETIME,
    "updated_at" DATETIME,
    "deleted_at" DATETIME
);

CREATE TABLE IF NOT EXISTS "tb_sys_post" (
    "id" INTEGER PRIMARY KEY,
    "tenant_id" INTEGER NOT NULL,
    "category" INTEGER,
    "post_code" TEXT,
    "post_name" TEXT,
    "sort" INTEGER,
    "remark" TEXT,
    "created_by" INTEGER,
    "create_dept" INTEGER,
    "updated_by" INTEGER,
    "status" INTEGER NOT NULL,
    "created_at" DATETIME,
    "updated_at" DATETIME,
    "deleted_at" DATETIME,
    "is_deleted" INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS "tb_sys_role" (
    "id" INTEGER PRIMARY KEY,
    "has_children" INTEGER NOT NULL,
    "role_name" TEXT NOT NULL,
    "parent_id" INTEGER NOT NULL,
    "default_router" TEXT,
    "created_at" DATETIME,
    "updated_at" DATETIME,
    "deleted_at" DATETIME
);

CREATE TABLE IF NOT EXISTS "tb_sys_role_button" (
    "id" INTEGER PRIMARY KEY,
    "role_id" TEXT NOT NULL,
    "button_id" INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS "tb_sys_role_menu" (
    "id" INTEGER PRIMARY KEY,
    "role_id" TEXT NOT NULL,
    "menu_id" INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS "tb_sys_tenant" (
    "id" INTEGER PRIMARY KEY,
    "tenant_id" TEXT NOT NULL,
    "tenant_name" TEXT,
    "domain" TEXT,
    "background_url" TEXT,
    "linkman" TEXT,
    "contact_number" TEXT,
    "address" TEXT,
    "account_number" INTEGER,
    "expire_time" DATETIME,
    "datasource_id" INTEGER,
    "license_key" TEXT,
    "created_by" INTEGER,
    "create_dept" INTEGER,
    "updated_by" INTEGER,
    "status" INTEGER NOT NULL,
    "created_at" DATETIME,
    "updated_at" DATETIME,
    "deleted_at" DATETIME,
    "is_deleted" INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS "tb_sys_user" (
    "id" INTEGER PRIMARY KEY,
    "uuid" TEXT,
    "username" TEXT NOT NULL,
    "password" TEXT,
    "nick_name" TEXT,
    "side_mode" TEXT,
    "header_img" TEXT,
    "base_color" TEXT,
    "role_id" INTEGER,
    "phone" TEXT,
    "email" TEXT,
    "enable" INTEGER NOT NULL,
    "created_at" DATETIME,
    "updated_at" DATETIME,
    "deleted_at" DATETIME
);

CREATE TABLE IF NOT EXISTS "tb_sys_user_dept" (
    "id" INTEGER PRIMARY KEY,
    "user_id" INTEGER NOT NULL,
    "dept_id" INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS "tb_sys_user_group" (
    "id" INTEGER PRIMARY KEY,
    "parent_id" INTEGER NOT NULL,
    "group_code" TEXT,
    "group_name" TEXT NOT NULL,
    "sort" INTEGER NOT NULL,
    "status" INTEGER,
    "remark" TEXT,
    "created_at" DATETIME,
    "updated_at" DATETIME,
    "deleted_at" DATETIME,
    "is_deleted" INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS "tb_sys_user_role" (
    "id" INTEGER PRIMARY KEY,
    "user_id" INTEGER NOT NULL,
    "role_id" INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS "tb_sys_user_group_rel" (
    "id" INTEGER PRIMARY KEY,
    "user_id" INTEGER NOT NULL,
    "group_id" INTEGER NOT NULL
);

CREATE UNIQUE INDEX IF NOT EXISTS "ux_tb_sys_user_username" ON "tb_sys_user" ("username");

CREATE UNIQUE INDEX IF NOT EXISTS "ux_tb_sys_user_uuid" ON "tb_sys_user" ("uuid");

CREATE UNIQUE INDEX IF NOT EXISTS "ux_tb_sys_user_group_code" ON "tb_sys_user_group" ("group_code");

CREATE INDEX IF NOT EXISTS "ix_tb_sys_user_role_user" ON "tb_sys_user_role" ("user_id");

CREATE INDEX IF NOT EXISTS "ix_tb_sys_user_role_role" ON "tb_sys_user_role" ("role_id");

CREATE INDEX IF NOT EXISTS "ix_tb_sys_user_dept_user" ON "tb_sys_user_dept" ("user_id");

CREATE INDEX IF NOT EXISTS "ix_tb_sys_user_dept_dept" ON "tb_sys_user_dept" ("dept_id");

CREATE INDEX IF NOT EXISTS "ix_tb_sys_user_group_rel_user" ON "tb_sys_user_group_rel" ("user_id");

CREATE INDEX IF NOT EXISTS "ix_tb_sys_user_group_rel_group" ON "tb_sys_user_group_rel" ("group_id");

CREATE INDEX IF NOT EXISTS "ix_tb_sys_role_menu_role" ON "tb_sys_role_menu" ("role_id");

CREATE INDEX IF NOT EXISTS "ix_tb_sys_module_menu_module" ON "tb_sys_module_menu" ("module_id");

CREATE INDEX IF NOT EXISTS "ix_tb_sys_role_button_role" ON "tb_sys_role_button" ("role_id");

CREATE INDEX IF NOT EXISTS "ix_tb_sys_permission_v0" ON "tb_sys_permission" ("v0");

CREATE INDEX IF NOT EXISTS "ix_tb_sys_dept_parent" ON "tb_sys_dept" ("parent_id");

CREATE INDEX IF NOT EXISTS "ix_tb_sys_menu_parent" ON "tb_sys_menu" ("parent_id");
