//! 开发库种子数据：建表 + 一套可直接登录的演示数据。
//!
//! ```bash
//! cargo run --bin seed
//! ```
//!
//! 重复执行不会叠加数据：检测到 `admin` 已存在就只打印提示。
//! 演示账号：`admin / admin123`（密码按 `hash_password` 落库，与接口登录同一套校验）。

use chrono::Local;
use rsbatis::{Engine, Session};
use rsboot_demo::common::hash_password;
use rsboot_demo::common::new_uuid;
use rsboot_demo::common::Model;
use rsboot_demo::common::Settings;
use rsboot_demo::common::{as_role_id, UserGroupRel};
use rsboot_demo::modules::dept::Dept;
use rsboot_demo::modules::menu::Menu;
use rsboot_demo::modules::module::Module;
use rsboot_demo::modules::permission::Permission;
use rsboot_demo::modules::role::Role;
use rsboot_demo::modules::role_menu::RoleMenu;
use rsboot_demo::modules::user::User;
use rsboot_demo::modules::user_dept::UserDept;
use rsboot_demo::modules::user_group::UserGroup;
use rsboot_demo::modules::user_role::UserRole;
use std::error::Error;

const INIT_SQL: &str = include_str!("../../migrations/20261130001_init.sql");

fn main() -> Result<(), Box<dyn Error>> {
    let settings = Settings::from_env();
    let mut db = Engine::open(&settings.db_url)?;
    db.execute_batch(INIT_SQL)?;
    println!("表结构已就绪：{}", settings.db_url);

    if find_user(&mut db, "admin")?.is_some() {
        println!("检测到用户 admin 已存在，跳过种子数据。");
        return Ok(());
    }

    let now = Local::now().naive_local();

    // ---------------- 模块 ----------------
    let mut module = Module {
        tenant_id: 0,
        module_code: "system".to_string(),
        module_name: Some("系统管理".to_string()),
        short_name: Some("系统".to_string()),
        sort: Some(1),
        ..Default::default()
    };
    module.touch_create(now);
    let module_id = db.insert(&module)?;

    // ---------------- 角色 ----------------
    let mut admin_role = Role {
        role_name: "超级管理员".to_string(),
        parent_id: 0,
        default_router: Some("/system/user".to_string()),
        has_children: 1,
        ..Default::default()
    };
    admin_role.touch_create(now);
    let admin_role_id = db.insert(&admin_role)?;

    let mut ops_role = Role {
        role_name: "运营角色".to_string(),
        parent_id: admin_role_id,
        default_router: Some("/system/user".to_string()),
        has_children: 0,
        ..Default::default()
    };
    ops_role.touch_create(now);
    let ops_role_id = db.insert(&ops_role)?;

    // ---------------- 部门 ----------------
    let mut root_dept = Dept {
        parent_id: 0,
        ancestors: "0".to_string(),
        dept_name: "总公司".to_string(),
        full_name: Some("总公司".to_string()),
        dept_code: Some("HQ".to_string()),
        sort: 1,
        ..Default::default()
    };
    root_dept.touch_create(now);
    let root_dept_id = db.insert(&root_dept)?;

    let mut dev_dept = Dept {
        parent_id: root_dept_id,
        ancestors: format!("0,{root_dept_id}"),
        dept_name: "研发部".to_string(),
        full_name: Some("总公司/研发部".to_string()),
        dept_code: Some("RD".to_string()),
        sort: 2,
        ..Default::default()
    };
    dev_dept.touch_create(now);
    let dev_dept_id = db.insert(&dev_dept)?;

    // ---------------- 菜单 ----------------
    let mut root_menu = Menu {
        menu_level: 1,
        parent_id: 0,
        module_id: Some(module_id),
        path: Some("/system".to_string()),
        name: Some("System".to_string()),
        title: Some("系统管理".to_string()),
        icon: Some("setting".to_string()),
        sort: 1,
        ..Default::default()
    };
    root_menu.touch_create(now);
    let root_menu_id = db.insert(&root_menu)?;

    let mut user_menu = Menu {
        menu_level: 2,
        parent_id: root_menu_id,
        module_id: Some(module_id),
        path: Some("/system/user".to_string()),
        name: Some("SystemUser".to_string()),
        title: Some("用户管理".to_string()),
        component: Some("system/user/index".to_string()),
        sort: 1,
        ..Default::default()
    };
    user_menu.touch_create(now);
    let user_menu_id = db.insert(&user_menu)?;

    let mut role_menu = Menu {
        menu_level: 2,
        parent_id: root_menu_id,
        module_id: Some(module_id),
        path: Some("/system/role".to_string()),
        name: Some("SystemRole".to_string()),
        title: Some("角色管理".to_string()),
        component: Some("system/role/index".to_string()),
        sort: 2,
        ..Default::default()
    };
    role_menu.touch_create(now);
    let role_menu_id = db.insert(&role_menu)?;

    // ---------------- 用户组 ----------------
    let mut group = UserGroup {
        parent_id: 0,
        group_code: Some("default".to_string()),
        group_name: "默认用户组".to_string(),
        sort: 1,
        status: Some(1),
        remark: Some("seed 生成".to_string()),
        ..Default::default()
    };
    group.touch_create(now);
    let group_id = db.insert(&group)?;

    // ---------------- 用户 ----------------
    let mut user = User {
        uuid: Some(new_uuid()),
        username: "admin".to_string(),
        password: Some(hash_password("admin123")),
        nick_name: Some("管理员".to_string()),
        role_id: Some(admin_role_id),
        phone: Some("13800000000".to_string()),
        email: Some("admin@example.com".to_string()),
        enable: 1,
        ..Default::default()
    };
    user.touch_create(now);
    let user_id = db.insert(&user)?;

    // ---------------- 关系 --------------
    for rid in [admin_role_id, ops_role_id] {
        db.insert(&UserRole {
            id: 0,
            user_id,
            role_id: rid,
        })?;
    }
    db.insert(&UserDept {
        id: 0,
        user_id,
        dept_id: dev_dept_id,
    })?;
    db.insert(&UserGroupRel {
        id: 0,
        user_id,
        group_id,
    })?;

    let rid = as_role_id(admin_role_id);
    for mid in [root_menu_id, user_menu_id, role_menu_id] {
        db.insert(&RoleMenu {
            id: 0,
            role_id: rid.clone(),
            menu_id: mid,
        })?;
    }

    // ---------------- 权限策略 ----------------
    for (path, method) in [
        ("/api/user", "GET"),
        ("/api/user", "POST"),
        ("/api/role", "GET"),
        ("/api/menu", "GET"),
        ("/api/dept", "GET"),
    ] {
        let mut policy = Permission {
            ptype: "p".to_string(),
            v0: Some(rid.clone()),
            v1: Some(path.to_string()),
            v2: Some(method.to_string()),
            v3: Some("*".to_string()),
            ..Default::default()
        };
        policy.touch_create(now);
        db.insert(&policy)?;
    }

    println!("种子数据已写入。");
    println!("演示账号：admin / admin123");
    Ok(())
}

fn find_user(db: &mut Session<Engine>, username: &str) -> Result<Option<User>, Box<dyn Error>> {
    use rsbatis::select;
    let rows = db.all::<User>(
        &select::<User>()
            .and_filter(User::username().eq(username.to_string()))
            .and_filter(User::deleted_at().is_null()),
    )?;
    Ok(rows.into_iter().next())
}
