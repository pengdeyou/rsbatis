use super::*;

#[derive(Clone, Debug)]
pub struct InsertStmt {
    pub(crate) table: &'static str,
    /// (列名, 值)。列顺序同时决定 VALUES 里的参数顺序。
    pub(crate) values: Vec<(&'static str, Value)>,
    pub(crate) returning: Vec<&'static str>,
    pub(crate) on_conflict_do_nothing: bool,
    /// 冲突目标列。SQLite / PG 的 `ON CONFLICT (…)` 需要它；MySQL 按主键/唯一键
    /// 自动判断，这里是空也照样渲染 `ON DUPLICATE KEY UPDATE`。
    pub(crate) conflict_target: Vec<&'static str>,
    /// 冲突时要执行的 SET 列表。**非空即表示走 upsert**，优先于 do_nothing。
    pub(crate) conflict_sets: Vec<(&'static str, ConflictSet)>,
    /// 自动创建时间列（行为规范 B09）。构建时若该列还没赋值则填当前时间。
    pub(crate) auto_create_time: Option<&'static str>,
}

impl InsertStmt {
    /// 语句写入的表（行为规范 B21：缓存失效用）。
    pub fn table(&self) -> &'static str {
        self.table
    }

    /// 自动创建时间列（行为规范 B09）：构建时若该列未赋值则填当前时间。
    pub fn auto_create_time(mut self, column: &'static str) -> Self {
        self.auto_create_time = Some(column);
        self
    }

    /// 换成另一张物理表（水平分片用：逻辑表 → 物理分片表）。
    pub fn set_table(mut self, table: &'static str) -> Self {
        self.table = table;
        self
    }

    pub fn new(table: &'static str) -> Self {
        Self {
            table,
            values: Vec::new(),
            returning: Vec::new(),
            on_conflict_do_nothing: false,
            conflict_target: Vec::new(),
            conflict_sets: Vec::new(),
            auto_create_time: None,
        }
    }

    /// 设置一列。`T` 是列的值类型，所以 `Column<i32>` 只能收 `i32`/`Option<i32>`。
    pub fn set<T>(mut self, col: crate::column::Column<T>, v: impl IntoValue<T>) -> Self {
        self.values.push((col.name(), v.into_value()));
        self
    }

    /// 显式写入 NULL。类型参数只用来取列名——NULL 本身与 T 无关。
    pub fn set_null<T>(mut self, col: crate::column::Column<T>) -> Self {
        self.values.push((col.name(), Value::Null));
        self
    }

    /// 设置一列（用列名，类型由调用方保证）。用于动态列场景。
    pub fn set_raw(mut self, col: &'static str, v: Value) -> Self {
        self.values.push((col, v));
        self
    }

    /// `INSERT ... RETURNING cols`。MySQL 不支持时会进入 `Sql::warnings`。
    pub fn returning<I>(mut self, cols: I) -> Self
    where
        I: IntoIterator<Item = &'static str>,
    {
        self.returning.extend(cols);
        self
    }

    pub fn on_conflict_do_nothing(mut self) -> Self {
        self.on_conflict_do_nothing = true;
        self
    }

    /// upsert 的常用形态：冲突时**用本次插入的值**覆盖这些列。
    ///
    /// ```ignore
    /// insert::<User>()
    ///     .set(User::id(), 1)
    ///     .set(User::name(), "张三")
    ///     .on_conflict_do_update(["id"], ["name"]);
    /// // SQLite/PG: ON CONFLICT ("id") DO UPDATE SET "name" = excluded."name"
    /// // MySQL    : ON DUPLICATE KEY UPDATE "name" = VALUES("name")
    /// ```
    ///
    /// `target` 只在 SQLite / PostgreSQL 生效（MySQL 按主键与唯一键自动判断冲突）。
    pub fn on_conflict_do_update<T, U>(self, target: T, columns: U) -> Self
    where
        T: IntoIterator<Item = &'static str>,
        U: IntoIterator<Item = &'static str>,
    {
        let sets: Vec<(&'static str, ConflictSet)> = columns
            .into_iter()
            .map(|c| (c, ConflictSet::KeepInserted))
            .collect();
        self.on_conflict_do_update_with(target, sets)
    }

    /// upsert 的完整形态：每列可以自己决定"用插入值覆盖"还是"写常量"。
    pub fn on_conflict_do_update_with<T, U>(mut self, target: T, sets: U) -> Self
    where
        T: IntoIterator<Item = &'static str>,
        U: IntoIterator<Item = (&'static str, ConflictSet)>,
    {
        self.conflict_target = target.into_iter().collect();
        self.conflict_sets = sets.into_iter().collect();
        self
    }

    pub fn build(&self, d: Dialect) -> Sql {
        // 自动创建时间（行为规范 B09）：该列没赋值就填当前时间
        #[allow(unused_mut)]
        let mut values = self.values.clone();
        #[cfg(feature = "chrono")]
        let auto_time_warning: Option<String> = None;
        #[cfg(not(feature = "chrono"))]
        let auto_time_warning: Option<String> =
            Some("自动时间戳需要开启 chrono feature，本次不填充该列".to_string());
        if let Some(col) = self.auto_create_time {
            if !values.iter().any(|(c, _)| *c == col) {
                #[cfg(feature = "chrono")]
                {
                    values.push((col, Value::DateTime(chrono::Local::now().naive_local())));
                }
            }
        }
        let mut out = String::from("INSERT INTO ");
        out.push_str(&d.quote(self.table));

        let mut params = Vec::new();
        let mut warnings = Vec::new();
        if let Some(w) = auto_time_warning {
            warnings.push(w);
        }

        if values.is_empty() {
            // 没有任何列时用 DEFAULT VALUES（SQLite / PostgreSQL 支持）
            if d.supports_returning() {
                out.push_str(" DEFAULT VALUES");
            } else {
                warnings.push(format!(
                    "{} 不支持没有列的 INSERT，必须至少给一列赋值",
                    d.name()
                ));
            }
        } else {
            out.push_str(" (");
            for (i, (c, _)) in values.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                out.push_str(&d.quote(c));
            }
            out.push_str(") VALUES (");
            for (i, (_, v)) in values.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                params.push(v.clone());
                out.push_str(&d.placeholder(params.len()));
            }
            out.push(')');
        }

        if !self.conflict_sets.is_empty() {
            // upsert 优先于 do_nothing（同时设置时以后者无意义）
            self.append_upsert(&mut out, d, &mut params, &mut warnings);
        } else if self.on_conflict_do_nothing && d.uses_on_conflict() {
            out.push_str(" ON CONFLICT DO NOTHING");
        } else if self.on_conflict_do_nothing {
            // MySQL 没有 ON CONFLICT DO NOTHING。用"把某列赋给它自己"达成真正的
            // 空操作：它只处理重复键，**不会**像 INSERT IGNORE 那样顺手吞掉
            // 类型截断之类的其他错误。
            match self.values.first() {
                Some((c, _)) => {
                    let q = d.quote(c);
                    out.push_str(&format!(" ON DUPLICATE KEY UPDATE {q} = {q}"));
                }
                None => warnings.push(format!(
                    "{} 不支持 ON CONFLICT DO NOTHING，且本次 INSERT 没有任何列可自指，已忽略",
                    d.name()
                )),
            }
        }

        self.append_returning(&mut out, d, &mut warnings);

        Sql {
            text: out,
            params,
            warnings,
            table: Some(self.table),
        }
    }

    /// 渲染 upsert 的尾部子句。
    pub(crate) fn append_upsert(
        &self,
        out: &mut String,
        d: Dialect,
        params: &mut Vec<Value>,
        warnings: &mut Vec<String>,
    ) {
        let sets = &self.conflict_sets;

        if d.uses_on_conflict() {
            if self.conflict_target.is_empty() {
                // SQLite 允许不带目标的 DO UPDATE；PostgreSQL 对此会直接报错，
                // 所以只在 PG 上给警告，而不是一律拒绝。
                if matches!(d, Dialect::Postgres) {
                    warnings.push(
                        "PostgreSQL 的 ON CONFLICT DO UPDATE 必须指定冲突目标列（主键或唯一索引）"
                            .to_string(),
                    );
                }
                out.push_str(" ON CONFLICT DO UPDATE SET ");
            } else {
                out.push_str(" ON CONFLICT (");
                for (i, c) in self.conflict_target.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    out.push_str(&d.quote(c));
                }
                out.push_str(") DO UPDATE SET ");
            }
            for (i, (c, v)) in sets.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                let q = d.quote(c);
                match v {
                    ConflictSet::KeepInserted => {
                        // SQLite 与 PostgreSQL 用 excluded 伪表引用"本会被插入的那一行"
                        out.push_str(&format!("{q} = excluded.{q}"));
                    }
                    ConflictSet::Value(val) => {
                        params.push(val.clone());
                        out.push_str(&format!("{q} = {}", d.placeholder(params.len())));
                    }
                }
            }
        } else {
            // MySQL：冲突目标由主键与唯一键自动决定，`VALUES(col)` 指向本次要插入的值
            if !self.conflict_target.is_empty() {
                warnings.push(format!(
                    "{} 忽略冲突目标列（{:?}）：MySQL 按主键与唯一键自动判定冲突",
                    d.name(),
                    self.conflict_target
                ));
            }
            out.push_str(" ON DUPLICATE KEY UPDATE ");
            for (i, (c, v)) in sets.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                let q = d.quote(c);
                match v {
                    ConflictSet::KeepInserted => {
                        out.push_str(&format!("{q} = VALUES({q})"));
                    }
                    ConflictSet::Value(val) => {
                        params.push(val.clone());
                        out.push_str(&format!("{q} = {}", d.placeholder(params.len())));
                    }
                }
            }
        }
    }

    pub(crate) fn append_returning(
        &self,
        out: &mut String,
        d: Dialect,
        warnings: &mut Vec<String>,
    ) {
        if self.returning.is_empty() {
            return;
        }
        if d.supports_returning() {
            out.push_str(" RETURNING ");
            for (i, c) in self.returning.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                out.push_str(&d.quote(c));
            }
        } else {
            warnings.push(format!(
                "{} 不支持 RETURNING，已省略；请改用 {} 获取自增主键",
                d.name(),
                if d == Dialect::MySql {
                    "LAST_INSERT_ID()"
                } else {
                    "库自身的返回机制"
                }
            ));
        }
    }
}
