# rsboot-demo

> 位置：rsbatis 仓库 `examples/rsboot-demo`，独立 workspace，不影响根仓 `cargo build`。

用 **rsboot + rsbatis** 复刻 `pbatis-examples/sample-project/fastapi-demo` 的示例工程：
同一套权限中台数据结构、同一套分层、同一套接口形状，只是把 Python/FastAPI 换成 Rust。

- 源项目：<https://gitee.com/pbatis/pbatis-examples/tree/master/sample-project/fastapi-demo>
- 24 个 CRUD 模块（用户、角色、菜单、部门、权限策略、字典、租户、日志……），25 张表
- 通用 9 个标准端点由路由工厂统一装配，特殊模块在此之上追加业务路由
- 响应体固定 `{"code": 200, "msg": "success", "data": ...}`，业务错误的 HTTP 状态码 = `code`
- 235 个业务端点与 Python 版逐条对齐（另加一个 `/health`），差异见文末

## 分层对照

| fastapi-demo | rsboot-demo | 说明 |
|---|---|---|
| `common/config.py` | `src/common/Settings.rs` | `.env` → 环境变量 → 默认值；映射成 rsboot 的 `app.env` / `http.*` |
| `common/db.py` | `Cargo.toml` 的 `database("default", ...)` | 连接串由 rsboot 统一管理，`Context::with_db` 拿 `Session` |
| `common/base_service.py` | `src/common/CrudService.rs`（含 `PageData` / `BatchFailure` / `BatchRemove`） | `CrudService` trait + 默认实现；模块按需覆盖钩子 |
| `common/base_dto.py` | `src/common/ListQuery.rs` / `BatchIds.rs` / `BindIds.rs` / `BatchItems.rs` / `StatusValue.rs` | 分页/筛选、`BindIds`、`BatchIds` |
| `common/base_vo.py` | `#[derive(Vo)]` | 每个实体一个 `XxxVo`，`From<&Entity>` 自动生成，隐藏 password / deleted_at |
| `common/entity_base.py` | `model-derive/` 的 `#[derive(Model)]` | Rust 没有运行时反射，列信息从字段声明推导，不重复书写 |
| `common/exception.py` | `src/common/BizError.rs` | `BizError{code,msg}`，`?` 就是 Python 的 `raise` |
| `common/resp.py` | `src/common/Resp.rs` | 统一的 `{code,msg,data}` 包装 |
| `common/ids.py` | `src/common/Ids.rs` + rsbatis snowflake | 主键由驱动在 `insert` 时生成并回填 |
| `common/security.py` | `src/common/Security.rs` | PBKDF2-HMAC-SHA256 / 120000 次 / `salt$hash` |
| `common/tree.py` | `src/common/Tree.rs` | 按 `id/parent_id` 拼树 |
| `common/relations.py` | `src/common/UserGroupRel.rs` | 关系表实体 + `as_role_id` |
| `controller/crud_factory.py` | `src/controller/crud.rs` | 泛型 `router::<E, CreateDto, UpdateDto>(prefix, tag, router)` |
| `controller/__init__.py` 的 `ROUTERS` | `src/controller/mod.rs` | 按固定顺序串起 24 个模块 |
| `modules/<m>/*.py` | `src/modules/<m>/{X,XCreateDto,XUpdateDto,XVo,XService,XController}.rs` | 目录用小驼峰（`userGroup/`），一个类一个文件，文件名就是类名（`UserGroup.rs`、`UserGroupVo.rs`…） |
| `seed.py` | `src/bin/seed.rs` | 建表 + 演示数据（admin/admin123） |
| Alembic / `schema.sql` | `migrations/20261130001_init.sql` | rsboot 启动时按版本号升序执行 |

## 快速开始

```bash
# 1. 确认 Rust 版本（仓库已带 rust-toolchain.toml，固定 1.100.0）
rustc --version

# 2. 建表 + 灌演示数据（默认库 ./rsboot-demo.db）
cargo run --bin seed

# 3. 起服务（默认 127.0.0.1:8011）
cargo run --bin rsboot-demo

# 4. 自动验收（随机端口 + 临时库，跑 10 组用例后自动清理）
bash scripts/smoke.sh
```

Swagger：<http://127.0.0.1:8011/docs>；健康检查：`GET /health`。

```bash
curl -s http://127.0.0.1:8011/health
curl -s -X POST http://127.0.0.1:8011/api/user/login \
  -H 'Content-Type: application/json' \
  -d '{"username":"admin","password":"admin123"}'
```

### 配置

| 环境变量 | 默认值 | 说明 |
|---|---|---|
| `APP_NAME` | `rsboot-demo` | 启动日志里的名字 |
| `HOST` | `127.0.0.1` | 监听地址 |
| `PORT` | `8011` | 监听端口 |
| `DB_URL` | `sqlite:///./rsboot-demo.db` | 也支持 `mysql://user:pass@host/db`（需开 `mysql` feature） |

`.env.example` 可直接复制成 `.env`。

## 标准端点（每个模块都有）

以 `prefix=/api/dict-type` 为例：

| 方法 | 路径 | 说明 |
|---|---|---|
| GET | `/api/dict-type` | 全量列表；任意列过滤 + `keyword` + `sortBy/sort` |
| GET | `/api/dict-type/page` | 分页：`pageNo`（从 1 起）、`pageSize`（1..200） |
| POST | `/api/dict-type` | 新增 |
| POST | `/api/dict-type/batch` | 批量新增，逐条独立，`{"items":[...]}` |
| GET | `/api/dict-type/{pk}` | 详情 |
| PUT | `/api/dict-type/{pk}` | 更新，只写请求里出现的字段 |
| PUT | `/api/dict-type/{pk}/status` | 启停（实体有 `status/enable` 列才注册） |
| DELETE | `/api/dict-type/batch` | 批量删除，`{"ids":[...]}` 或 `?ids=1,2` |
| DELETE | `/api/dict-type/{pk}` | 删除（有软删列走软删，否则物理删） |

过滤键就是列名（`?username=admin`、`?status=1`），未知键返回 400；`sortBy` 支持 `id` 与任意列名。

## 模块与前缀

`/api/user`、`/api/user-role`、`/api/user-dept`、`/api/user-group`、`/api/role`、`/api/role-menu`、
`/api/role-button`、`/api/menu`、`/api/menu-button`、`/api/menu-param`、`/api/permission`、`/api/dept`、
`/api/org`、`/api/post`、`/api/tenant`、`/api/module`、`/api/module-menu`、`/api/app`、`/api/link`、
`/api/dict-type`、`/api/dict-data`、`/api/config`、`/api/notice`、`/api/log`。

## 特殊模块的额外接口

### user

| 方法 | 路径 | 说明 |
|---|---|---|
| POST | `/api/user/login` | 登录，返回 `{user, roles, permissions}`；401/403 |
| PUT | `/api/user/{uid}/password` | 重置密码（≥6 位），返回简要用户 |
| GET/PUT | `/api/user/{uid}/roles` | 查 / 覆盖绑定角色（角色 id 沿 `parent_id` 向上补祖先） |
| GET/PUT | `/api/user/{uid}/depts` | 查 / 覆盖绑定部门 |
| GET/PUT | `/api/user/{uid}/groups` | 查 / 覆盖绑定用户组（先校验全部存在） |
| POST/DELETE | `/api/user/{uid}/groups/{gid}` | 单个加入 / 移出（加入幂等） |
| GET | `/api/user/{uid}/menus` | 用户可见菜单树（role → role_menu → menu，补齐祖先） |
| GET | `/api/user/{uid}/permissions` | `{role_ids, permissions:[{path,method,role_id}]}` |

### role

`GET /api/role/tree`、`GET/PUT /api/role/{rid}/menus`、`GET /api/role/{rid}/permissions`。
删除保护：被用户占用 → 409"角色 X 仍被用户占用，无法删除"；有子角色 → 409；删除时清 `role_menu`。

### menu

`GET /api/menu/tree?module_id=`、`GET /api/menu/{mid}/children`。有子菜单时删除返回 409。

### dept

`GET /api/dept/tree`、`GET /api/dept/{did}/children`、`PUT /api/dept/{did}/move`（`parent_id` 支持 query 或 body）。
新增/改父节点会重算 `ancestors`，移动时级联刷新整棵子树；有子部门或被用户占用时删除返回 409。

### permission

`GET /api/permission/by-role/{rid}`。写入时 `ptype` 默认 `p`、`v3/v4/v5` 补空、`v0` 折成字符串、`v2` 大写；
同角色 + 同路径 + 同方法重复新增返回 409。

### user-group

`GET /api/user-group/tree`、`GET /api/user-group/{gid}/children`、`GET/PUT /api/user-group/{gid}/users`、
`POST/DELETE /api/user-group/{gid}/users/{uid}`、`PUT /api/user-group/{gid}/move`。
有子组或有成员时删除返回 409；移动拒绝挂到自身或自己的子孙下。

## 目录

```
rsboot-demo/
├── Cargo.toml                 # lib + 两个 bin（rsboot-demo / seed）
├── rust-toolchain.toml        # 固定 1.100.0（两个框架都 pin 了这个版本）
├── model-derive/              # #[derive(Model)]：实体元数据的编译期生成
├── migrations/
│   └── 20261130001_init.sql   # 25 张表 + 唯一/常用索引
├── scripts/
│   ├── smoke.sh               # 起临时服务 + 临时库跑冒烟
│   └── smoke.py               # 接口断言（只用标准库，可单独跑）
├── src/
│   ├── main.rs                # 读配置 → 迁移 → 注册路由 → serve
│   ├── lib.rs
│   ├── bin/seed.rs            # 建表 + 演示数据
│   ├── common/                # 一个类一个文件：Settings/BizError/Model/Resp/Security/Ids/Tree…
│   ├── controller/            # crud 路由工厂 + 模块注册表
│   └── modules/<module>/      # 目录 userGroup 风格；一个类一个文件：UserGroup.rs / UserGroupVo.rs …
```

## 与 fastapi-demo 的差异

1. **没有运行时反射**：Python 靠 SQLAlchemy 反射列名/类型，Rust 用 `#[derive(Model)]` 从字段声明推导
   （列名、JSON 名、过滤/排序类型、默认值），只有搜索列、默认排序、唯一列、状态列需要一行
   `#[model(...)]` 配置；软删除与时间戳按字段名自动识别。
2. **主键**：Python 在应用层 `next_id()`；这里由 rsbatis snowflake 在 `insert` 时生成并回填，语义等价。
3. **入参补丁**：DTO 序列化成 `Patch`（`serde_json::Map`），`skip_serializing_if` 对应 FastAPI 的
   `exclude_unset=True, exclude_none=True`。
4. **条件累加**：rsbatis 的 `.filter()` 是**替换**语义，链式过滤必须用 `.and_filter()`；本工程统一走后者。
5. **错误模型**：没有异常，Service 返回 `BizResult<T>`；`BizError::from_db` 把唯一/约束冲突折成 409，其余 500 且不泄露 SQL。
6. **UUID**：用户新增时生成 v4 UUID（Python 的 `setdefault("uuid", uuid4())` 在更新时也会重置，这里只在新增时补）。
7. **开发构建也开优化**：`Cargo.toml` 给依赖和本 crate 都开了 `-O2`。PBKDF2 的泛型实例化发生在
   调用方，纯 debug 下登录要 3 秒、优化后约 0.3 秒；增量编译仍在 15 秒左右。
8. **框架依赖是 path**：`Cargo.toml` 指向 `../../../rsboot` 与 `../../crates/rsbatis`（本工程就放在 rsbatis 仓库的
   `examples/rsboot-demo` 下）。换机器时改成自己的路径，
   或换成 crates.io / git 依赖。

## 说明

本工程是按 fastapi-demo 的接口与分层**一次性移植**的示例，不包含脚手架生成器；
实体的重复信息由 `model-derive/` 的 `#[derive(Model)]` 在编译期消除，
新增模块照 `src/modules/dictData/` 的 6 个类文件（`DictData.rs`、`DictDataCreateDto.rs`、`DictDataUpdateDto.rs`、`DictDataVo.rs`、`DictDataService.rs`、`DictDataController.rs`）+ 在 `src/modules/mod.rs`、`src/controller/mod.rs` 各加一行即可。
