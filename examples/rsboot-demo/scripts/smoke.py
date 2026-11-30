#!/usr/bin/env python3
"""rsboot-demo 冒烟验收：对着已启动的服务跑一遍关键接口。

用法：
    BASE_URL=http://127.0.0.1:8011 python3 scripts/smoke.py

脚本只依赖标准库；每个用例自己创建数据并在结束时清理，可重复执行。
"""
import json
import os
import sys
import time
import urllib.error
import urllib.request

BASE = os.environ.get("BASE_URL", "http://127.0.0.1:8011").rstrip("/")
SUFFIX = str(int(time.time()))[-6:]
passed = 0
created = {"dict_type": [], "user": [], "role": [], "dept": [], "permission": [], "user_group": []}


def call(method, path, body=None, expect=200, contains=None):
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(
        BASE + path, data=data, method=method, headers={"Content-Type": "application/json"}
    )
    try:
        with urllib.request.urlopen(req) as r:
            status, payload = r.status, json.loads(r.read() or b"{}")
    except urllib.error.HTTPError as e:
        status, payload = e.code, json.loads(e.read() or b"{}")
    assert status == expect, f"{method} {path} -> {status}, 期望 {expect}: {payload}"
    assert payload.get("code") == expect, f"响应体 code 不一致: {payload}"
    if contains is not None:
        assert contains in payload.get("msg", ""), f"msg 不含 {contains!r}: {payload}"
    return payload.get("data")


def ok(name):
    global passed
    passed += 1
    print(f"  PASS  {name}")


def main():
    # 健康检查 + 登录
    call("GET", "/health")
    ok("health")
    login = call("POST", "/api/user/login", {"username": "admin", "password": "admin123"})
    admin_role = login["roles"][0]["id"]
    call("POST", "/api/user/login", {"username": "admin", "password": "bad"}, 401, "账号或密码错误")
    ok("login 成功 / 错密码 401")

    # 标准 CRUD（dict-type 当样本）
    dt = call("POST", "/api/dict-type", {"name": f"smoke_{SUFFIX}", "type": "string", "status": 1})
    created["dict_type"].append(dt["id"])
    detail = call("GET", f"/api/dict-type/{dt['id']}")
    assert detail["id"] == dt["id"] and detail["type"] == "string"
    call("PUT", f"/api/dict-type/{dt['id']}", {"description": "updated"})
    assert call("GET", f"/api/dict-type/{dt['id']}")["description"] == "updated"
    call("PUT", f"/api/dict-type/{dt['id']}/status", {"status": 0})
    assert call("GET", f"/api/dict-type/{dt['id']}")["status"] == 0
    rows = call("GET", "/api/dict-type?status=0&sortBy=id&sort=desc")
    assert any(r["id"] == dt["id"] for r in rows)
    page = call("GET", "/api/dict-type/page?pageNo=1&pageSize=5")
    assert set(page) == {"total", "pageNo", "pageSize", "list"}
    ok("CRUD：创建/详情/更新/改状态/过滤/排序/分页")

    batch = call("POST", "/api/dict-type/batch", {"items": [
        {"name": f"smoke_a_{SUFFIX}", "type": "int"},
        {"name": f"smoke_b_{SUFFIX}", "type": "int"},
    ]})
    assert batch["success"] == 2
    created["dict_type"] += [i["id"] for i in batch["items"]]
    gone = created["dict_type"][1]
    deleted = call("DELETE", "/api/dict-type/batch", {"ids": [gone, 999999999]})
    assert deleted["success"] == 1 and deleted["notFound"] == [999999999]
    created["dict_type"].pop(1)
    call("GET", f"/api/dict-type/{gone}", expect=404, contains="不存在")
    call("GET", "/api/dict-type?sortBy=nope", expect=400, contains="不支持")
    ok("批量新增 / 批量删除（含 notFound）/ 404 / 非法排序 400")

    # 角色：树、授权、占用保护
    tree = call("GET", "/api/role/tree")
    assert tree[0]["id"] == admin_role
    role = call("POST", "/api/role", {"role_name": f"smoke_role_{SUFFIX}", "parent_id": admin_role})
    created["role"].append(role["id"])
    assert call("GET", "/api/role/tree")[0]["has_children"] == 1
    call("PUT", f"/api/role/{role['id']}/menus", {"ids": [call("GET", "/api/menu/tree")[0]["id"]]})
    assert call("GET", f"/api/role/{role['id']}/menus")
    call("DELETE", f"/api/role/{admin_role}", None, 409, "仍被用户占用")
    ok("角色树 / 菜单授权 / 占用删除保护 409")

    # 部门：祖先链 + 移动级联
    root = call("GET", "/api/dept/tree")[0]["id"]
    a = call("POST", "/api/dept", {"dept_name": f"smoke_a_{SUFFIX}", "parent_id": root})
    created["dept"].append(a["id"])
    b = call("POST", "/api/dept", {"dept_name": f"smoke_b_{SUFFIX}", "parent_id": a["id"]})
    created["dept"].append(b["id"])
    assert a["ancestors"] == f"0,{root}" and b["ancestors"] == f"0,{root},{a['id']}"
    call("PUT", f"/api/dept/{a['id']}/move", {"parent_id": 0})
    assert call("GET", f"/api/dept/{b['id']}")["ancestors"] == f"0,{a['id']}"
    call("DELETE", f"/api/dept/{a['id']}", None, 409, "子部门")
    ok("部门祖先链 / 移动后子孙级联 / 子部门删除保护 409")

    # 用户：唯一、绑定、删除级联
    user = call("POST", "/api/user", {"username": f"smoke_{SUFFIX}", "password": "smoke123456"})
    created["user"].append(user["id"])
    call("POST", "/api/user", {"username": f"smoke_{SUFFIX}", "password": "x"}, 409, "已存在")
    call("POST", "/api/user/login", {"username": f"smoke_{SUFFIX}", "password": "smoke123456"})
    call("PUT", f"/api/user/{user['id']}/roles", {"ids": [admin_role]})
    assert any(r["id"] == admin_role for r in call("GET", f"/api/user/{user['id']}/roles")["roles"])
    call("PUT", f"/api/user/{user['id']}/depts", {"ids": [root]})
    assert call("GET", f"/api/user/{user['id']}/depts")["depts"]
    call("PUT", f"/api/user/{user['id']}/password", {"password": "short"}, 422, "password")
    call("PUT", f"/api/user/{user['id']}/password", {"password": "smoke654321"})
    call("POST", "/api/user/login", {"username": f"smoke_{SUFFIX}", "password": "smoke654321"})
    call("DELETE", f"/api/user/{user['id']}")
    call("POST", "/api/user/login", {"username": f"smoke_{SUFFIX}", "password": "smoke654321"}, 401)
    created["user"].clear()
    ok("用户：唯一 409 / 绑定角色部门 / 重置密码 / 删除后 401")

    # 权限策略：规范化 + 去重
    perm = call("POST", "/api/permission", {"v0": str(admin_role), "v1": "/api/smoke", "v2": "get"})
    created["permission"].append(perm["id"])
    assert perm["ptype"] == "p" and perm["v2"] == "GET" and isinstance(perm["v0"], str)
    call("POST", "/api/permission", {"v0": str(admin_role), "v1": "/api/smoke", "v2": "GET"}, 409, "已存在")
    by_role = call("GET", f"/api/permission/by-role/{admin_role}")
    assert any(p["v1"] == "/api/smoke" for p in by_role)
    ok("权限策略：默认 ptype / v2 大写 / 重复 409 / by-role")

    # 用户组：树、成员增量、删除保护
    group = call("POST", "/api/user-group", {"group_name": f"smoke_g_{SUFFIX}", "group_code": f"sg{SUFFIX}"})
    created["user_group"].append(group["id"])
    child = call("POST", "/api/user-group", {"group_name": f"smoke_gc_{SUFFIX}", "parent_id": group["id"]})
    created["user_group"].append(child["id"])
    member = call("POST", "/api/user", {"username": f"smoke_m_{SUFFIX}", "password": "smoke123456"})
    created["user"].append(member["id"])
    call("POST", f"/api/user-group/{group['id']}/users/{member['id']}")
    assert call("POST", f"/api/user-group/{group['id']}/users/{member['id']}")["changed"] is False
    call("PUT", f"/api/user-group/{group['id']}/users", {"ids": [member["id"]]})
    call("DELETE", f"/api/user-group/{group['id']}", None, 409, "子用户组")
    call("DELETE", f"/api/user-group/{child['id']}")
    call("DELETE", f"/api/user-group/{group['id']}", None, 409, "成员")
    call("DELETE", f"/api/user-group/{group['id']}/users/{member['id']}")
    call("DELETE", f"/api/user-group/{group['id']}")
    created["user_group"].clear()
    ok("用户组：树 / 成员幂等 / 子组与成员删除保护 409")

    # 菜单：树 + 删除保护
    menutree = call("GET", "/api/menu/tree")
    assert menutree and "children" in menutree[0]
    call("DELETE", f"/api/menu/{menutree[0]['id']}", None, 409, "子菜单")
    call("GET", "/api/menu/999999999", expect=404, contains="不存在")
    ok("菜单树 / 子菜单删除保护 409")

    print(f"\n全部通过：{passed} 组用例")


def cleanup():
    if not created["dict_type"] and not created["user"] and not created["role"] \
            and not created["dept"] and not created["permission"] and not created["user_group"]:
        return
    kinds = {
        "dict_type": "/api/dict-type", "user": "/api/user", "role": "/api/role",
        "dept": "/api/dept", "permission": "/api/permission", "user_group": "/api/user-group",
    }
    for kind, prefix in kinds.items():
        for rid in created[kind]:
            try:
                call("DELETE", f"{prefix}/{rid}", None, 200)
            except Exception:
                pass


if __name__ == "__main__":
    try:
        main()
    except AssertionError as e:
        print(f"\nFAIL  {e}", file=sys.stderr)
        cleanup()
        sys.exit(1)
    cleanup()
