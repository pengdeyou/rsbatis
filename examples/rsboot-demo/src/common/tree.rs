//! 树形结构组装：菜单、部门、用户组三处共用。
//!
//! Python 版在 `common/tree.py` 里做同样的事：按 `parent_id` 把平铺列表折成
//! 嵌套 `children`。这里的输入是已经序列化好的 JSON 对象，输出仍是 JSON，
//! 所以调用方可以先按自己的 VO 序列化，再交给它拼树。

use serde_json::{json, Value};
use std::collections::HashMap;

/// 把 `id / parent_id` 平铺列表组装成树。
///
/// - 父节点不存在、`parent_id` 为 0 或等于自身 id 的，都当作根；
/// - 原列表里已经带 `children` 的会被覆盖；
/// - 保留输入顺序（同级按传入顺序排）。
pub fn build_tree(rows: Vec<Value>) -> Vec<Value> {
    let nodes: Vec<Value> = rows
        .into_iter()
        .map(|mut node| {
            node["children"] = json!([]);
            node
        })
        .collect();

    let index: HashMap<i64, usize> = nodes
        .iter()
        .enumerate()
        .filter_map(|(i, node)| node["id"].as_i64().map(|id| (id, i)))
        .collect();

    // 先把每个父节点的直接子节点收集起来（存的是节点副本，树最深 3 层，量级很小）
    let mut children_of: HashMap<i64, Vec<Value>> = HashMap::new();
    let mut is_child = vec![false; nodes.len()];

    for (i, node) in nodes.iter().enumerate() {
        let parent = node["parent_id"].as_i64();
        if let Some(pid) = parent {
            if pid != 0 && pid != node["id"].as_i64().unwrap_or(0) && index.contains_key(&pid) {
                children_of.entry(pid).or_default().push(node.clone());
                is_child[i] = true;
            }
        }
    }

    nodes
        .iter()
        .enumerate()
        .filter(|(i, _)| !is_child[*i])
        .map(|(_, node)| nest(node.clone(), &children_of))
        .collect()
}

fn nest(mut node: Value, children_of: &HashMap<i64, Vec<Value>>) -> Value {
    let id = node["id"].as_i64().unwrap_or(0);
    if let Some(kids) = children_of.get(&id) {
        let nested: Vec<Value> = kids
            .iter()
            .cloned()
            .map(|kid| nest(kid, children_of))
            .collect();
        node["children"] = Value::Array(nested);
    }
    node
}

/// 只保留树的某一层节点（用于"按模块过滤菜单"这类场景）。
pub fn prune(rows: Vec<Value>, keep: &dyn Fn(&Value) -> bool) -> Vec<Value> {
    rows.into_iter().filter(|row| keep(row)).collect()
}
