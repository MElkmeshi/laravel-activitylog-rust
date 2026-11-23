use rusqlite::{Connection, params, params_from_iter, types::Value as SqlValue};
use serde_json::Value;
use spatie_laravel_contracts::{
    Error, Result,
    database::{AfterCommit, Attributes, ColumnType, Database, Key, Migration, Query, Table},
};
use std::{collections::HashSet, path::Path, rc::Rc};

/// SQLite is a real local backend; it is not an Eloquent or SQL-dialect compatibility layer.
pub struct SqliteDatabase {
    connection: Rc<Connection>,
    callbacks: Vec<Vec<AfterCommit>>,
}

fn backend(error: rusqlite::Error) -> Error {
    Error::Backend(error.to_string())
}

fn identifier(name: &str) -> Result<String> {
    if name.is_empty()
        || name.to_ascii_lowercase().starts_with("_standin_")
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        || name.as_bytes()[0].is_ascii_digit()
    {
        return Err(Error::Invalid(format!("invalid SQL identifier: {name}")));
    }
    Ok(format!("\"{name}\""))
}

struct Field {
    name: String,
    kind: String,
    nullable: bool,
}

impl SqliteDatabase {
    pub fn memory() -> Result<Self> {
        Self::from_connection(Connection::open_in_memory().map_err(backend)?)
    }

    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Self::from_connection(Connection::open(path).map_err(backend)?)
    }

    fn from_connection(connection: Connection) -> Result<Self> {
        connection
            .execute_batch(
                "PRAGMA foreign_keys = ON;
             CREATE TABLE IF NOT EXISTS _standin_migrations (name TEXT PRIMARY KEY NOT NULL);",
            )
            .map_err(backend)?;
        Ok(Self {
            connection: Rc::new(connection),
            callbacks: Vec::new(),
        })
    }

    fn fields(&self, table: &str) -> Result<Vec<Field>> {
        let mut statement = self
            .connection
            .prepare(&format!("PRAGMA table_info({})", identifier(table)?))
            .map_err(backend)?;
        let fields = statement
            .query_map([], |row| {
                Ok(Field {
                    name: row.get(1)?,
                    kind: row.get(2)?,
                    nullable: row.get::<_, i64>(3)? == 0,
                })
            })
            .map_err(backend)?
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(backend)?;
        if fields.is_empty() {
            return Err(Error::NotFound(table.into()));
        }
        Ok(fields)
    }

    fn encode(fields: &[Field], key: &str, value: &Value) -> Result<SqlValue> {
        let field = fields
            .iter()
            .find(|field| field.name == key)
            .ok_or_else(|| Error::Invalid(format!("unknown column: {key}")))?;
        let encoded = match (field.kind.as_str(), value) {
            (_, Value::Null) if field.nullable => SqlValue::Null,
            ("TEXT", Value::String(value)) => SqlValue::Text(value.clone()),
            ("BLOB", Value::String(value)) => SqlValue::Text(value.clone()),
            ("BLOB", Value::Number(value)) if value.is_i64() => {
                SqlValue::Integer(value.as_i64().unwrap())
            }
            ("INTEGER", Value::Number(value)) if value.is_i64() => {
                SqlValue::Integer(value.as_i64().unwrap())
            }
            ("BOOLEAN", Value::Bool(value)) => SqlValue::Integer(i64::from(*value)),
            ("JSON", value) if !value.is_null() => SqlValue::Text(serde_json::to_string(value)?),
            _ => {
                return Err(Error::Invalid(format!(
                    "invalid value for {key} ({})",
                    field.kind
                )));
            }
        };
        Ok(encoded)
    }

    fn write_values(
        &self,
        table: &str,
        attributes: &Attributes,
    ) -> Result<(Vec<String>, Vec<SqlValue>)> {
        if attributes.contains_key("id") {
            return Err(Error::Invalid("id is managed by the database".into()));
        }
        let fields = self.fields(table)?;
        let values = attributes
            .iter()
            .map(|(key, value)| Ok((identifier(key)?, Self::encode(&fields, key, value)?)))
            .collect::<Result<Vec<_>>>()?;
        Ok(values.into_iter().unzip())
    }
}

impl Database for SqliteDatabase {
    fn create_index(&mut self, table: &str, columns: &[&str]) -> Result<()> {
        let fields = self.fields(table)?;
        if columns.is_empty()
            || columns
                .iter()
                .any(|name| !fields.iter().any(|field| &field.name == name))
        {
            return Err(Error::Invalid(
                "index must reference existing columns".into(),
            ));
        }
        let name = identifier(&format!("{table}_{}_index", columns.join("_")))?;
        let columns = columns
            .iter()
            .map(|column| identifier(column))
            .collect::<Result<Vec<_>>>()?;
        self.connection
            .execute_batch(&format!(
                "CREATE INDEX {name} ON {} ({})",
                identifier(table)?,
                columns.join(",")
            ))
            .map_err(backend)
    }

    fn create_table(&mut self, table: &Table) -> Result<()> {
        self.create_keyed_table(table, false)
    }

    fn create_keyed_table(&mut self, table: &Table, string_key: bool) -> Result<()> {
        let mut names = HashSet::from(["id".to_owned()]);
        let mut definitions = vec![
            if string_key {
                "id TEXT PRIMARY KEY NOT NULL"
            } else {
                "id INTEGER PRIMARY KEY AUTOINCREMENT"
            }
            .to_owned(),
        ];
        for column in &table.columns {
            if !names.insert(column.name.clone()) {
                return Err(Error::Duplicate(column.name.clone()));
            }
            let kind = match column.kind {
                ColumnType::Text => "TEXT",
                ColumnType::Integer => "INTEGER",
                ColumnType::Boolean => "BOOLEAN",
                ColumnType::Json => "JSON",
                ColumnType::Key => "BLOB",
            };
            definitions.push(format!(
                "{} {kind}{}",
                identifier(&column.name)?,
                if column.nullable { "" } else { " NOT NULL" }
            ));
        }
        for unique in &table.unique {
            if unique.is_empty() || unique.iter().any(|name| !names.contains(name)) {
                return Err(Error::Invalid(
                    "unique index must reference existing columns".into(),
                ));
            }
            let columns = unique
                .iter()
                .map(|name| identifier(name))
                .collect::<Result<Vec<_>>>()?;
            definitions.push(format!("UNIQUE ({})", columns.join(", ")));
        }
        self.connection
            .execute_batch(&format!(
                "CREATE TABLE {} ({})",
                identifier(&table.name)?,
                definitions.join(", ")
            ))
            .map_err(backend)
    }

    fn insert(&mut self, table: &str, attributes: &Attributes) -> Result<i64> {
        match self.insert_keyed(table, None, attributes)? {
            Key::Integer(id) => Ok(id),
            Key::String(_) | Key::Null => unreachable!("no supplied string key"),
        }
    }

    fn insert_keyed(
        &mut self,
        table: &str,
        key: Option<&Key>,
        attributes: &Attributes,
    ) -> Result<Key> {
        if key == Some(&Key::Null) {
            return Err(Error::Invalid(
                "null cannot be a persisted primary key".into(),
            ));
        }
        let (mut columns, mut values) = self.write_values(table, attributes)?;
        if let Some(key) = key {
            columns.push("\"id\"".into());
            values.push(Self::encode(
                &self.fields(table)?,
                "id",
                &serde_json::to_value(key)?,
            )?);
        }
        let sql = if columns.is_empty() {
            format!("INSERT INTO {} DEFAULT VALUES", identifier(table)?)
        } else {
            format!(
                "INSERT INTO {} ({}) VALUES ({})",
                identifier(table)?,
                columns.join(", "),
                vec!["?"; columns.len()].join(", ")
            )
        };
        self.connection
            .execute(&sql, params_from_iter(values))
            .map_err(backend)?;
        Ok(key
            .cloned()
            .unwrap_or_else(|| Key::Integer(self.connection.last_insert_rowid())))
    }

    fn find(&self, table: &str, id: i64) -> Result<Option<Attributes>> {
        self.query(
            table,
            &Query {
                equals: Attributes::from_iter([("id".into(), Value::from(id))]),
                limit: Some(1),
                ..Query::default()
            },
        )
        .map(|mut rows| rows.pop())
    }

    fn find_keyed(&self, table: &str, key: &Key) -> Result<Option<Attributes>> {
        if key == &Key::Null {
            return Ok(None);
        }
        let key = match (
            self.fields(table)?
                .iter()
                .find(|field| field.name == "id")
                .map(|field| field.kind.as_str()),
            key,
        ) {
            (Some("INTEGER"), Key::String(value)) => Key::Integer(
                value
                    .parse()
                    .map_err(|_| Error::Invalid("invalid integer primary key".into()))?,
            ),
            _ => key.clone(),
        };
        self.query(
            table,
            &Query {
                equals: Attributes::from_iter([("id".into(), serde_json::to_value(key)?)]),
                limit: Some(1),
                ..Query::default()
            },
        )
        .map(|mut rows| rows.pop())
    }

    fn query(&self, table: &str, query: &Query) -> Result<Vec<Attributes>> {
        let fields = self.fields(table)?;
        let mut values = Vec::new();
        let mut predicates = Vec::new();
        for (key, value) in &query.equals {
            values.push(Self::encode(&fields, key, value)?);
            predicates.push(format!("{} IS ?", identifier(key)?));
        }
        for (key, choices) in &query.any_of {
            if choices.is_empty() {
                predicates.push("0".into());
                continue;
            }
            let mut alternatives = Vec::new();
            for value in choices {
                values.push(Self::encode(&fields, key, value)?);
                alternatives.push(format!("{} IS ?", identifier(key)?));
            }
            predicates.push(format!("({})", alternatives.join(" OR ")));
        }
        for (key, value) in &query.before {
            values.push(Self::encode(&fields, key, value)?);
            predicates.push(format!("{} < ?", identifier(key)?));
        }
        let filter = if predicates.is_empty() {
            String::new()
        } else {
            format!(" WHERE {}", predicates.join(" AND "))
        };
        let sql = format!(
            "SELECT * FROM {}{filter} ORDER BY id ASC LIMIT ? OFFSET ?",
            identifier(table)?
        );
        values.push(SqlValue::Integer(query.limit.map(i64::from).unwrap_or(-1)));
        values.push(SqlValue::Integer(i64::from(query.offset)));
        let mut statement = self.connection.prepare(&sql).map_err(backend)?;
        let mut rows = statement.query(params_from_iter(values)).map_err(backend)?;
        let mut result = Vec::new();
        while let Some(row) = rows.next().map_err(backend)? {
            let mut attributes = Attributes::new();
            for (index, field) in fields.iter().enumerate() {
                let sql_value: SqlValue = row.get(index).map_err(backend)?;
                let value = match (field.kind.as_str(), sql_value) {
                    (_, SqlValue::Null) => Value::Null,
                    ("BOOLEAN", SqlValue::Integer(value)) => Value::Bool(value != 0),
                    ("JSON", SqlValue::Text(value)) => serde_json::from_str(&value)?,
                    (_, SqlValue::Integer(value)) => Value::from(value),
                    (_, SqlValue::Text(value)) => Value::String(value),
                    _ => {
                        return Err(Error::Invalid(format!(
                            "unsupported stored type for {}",
                            field.name
                        )));
                    }
                };
                attributes.insert(field.name.clone(), value);
            }
            result.push(attributes);
        }
        Ok(result)
    }

    fn update(&mut self, table: &str, id: i64, attributes: &Attributes) -> Result<()> {
        self.update_keyed(table, &Key::Integer(id), attributes)
    }

    fn update_keyed(&mut self, table: &str, id: &Key, attributes: &Attributes) -> Result<()> {
        let (columns, mut values) = self.write_values(table, attributes)?;
        if columns.is_empty() {
            return self
                .find_keyed(table, id)?
                .map(|_| ())
                .ok_or_else(|| Error::NotFound(format!("{table}:{id}")));
        }
        let assignments = columns
            .iter()
            .map(|column| format!("{column} = ?"))
            .collect::<Vec<_>>()
            .join(", ");
        values.push(Self::encode(
            &self.fields(table)?,
            "id",
            &serde_json::to_value(id)?,
        )?);
        let changed = self
            .connection
            .execute(
                &format!(
                    "UPDATE {} SET {assignments} WHERE id = ?",
                    identifier(table)?
                ),
                params_from_iter(values),
            )
            .map_err(backend)?;
        if changed == 0 {
            return Err(Error::NotFound(format!("{table}:{id}")));
        }
        Ok(())
    }

    fn delete(&mut self, table: &str, id: i64) -> Result<()> {
        self.delete_keyed(table, &Key::Integer(id))
    }

    fn delete_keyed(&mut self, table: &str, id: &Key) -> Result<()> {
        let changed = self
            .connection
            .execute(
                &format!("DELETE FROM {} WHERE id = ?", identifier(table)?),
                [Self::encode(
                    &self.fields(table)?,
                    "id",
                    &serde_json::to_value(id)?,
                )?],
            )
            .map_err(backend)?;
        if changed == 0 {
            return Err(Error::NotFound(format!("{table}:{id}")));
        }
        Ok(())
    }

    fn transaction(&mut self, work: &mut dyn FnMut(&mut dyn Database) -> Result<()>) -> Result<()> {
        let level = self.callbacks.len();
        let begin = if level == 0 {
            "BEGIN IMMEDIATE".into()
        } else {
            format!("SAVEPOINT activity_scope_{level}")
        };
        self.connection.execute_batch(&begin).map_err(backend)?;
        self.callbacks.push(Vec::new());
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(self)));
        let callbacks = self.callbacks.pop().expect("transaction frame exists");
        let rollback = if level == 0 {
            "ROLLBACK".into()
        } else {
            format!("ROLLBACK TO activity_scope_{level}; RELEASE activity_scope_{level}")
        };
        match outcome {
            Ok(Ok(())) => {
                let commit = if level == 0 {
                    "COMMIT".into()
                } else {
                    format!("RELEASE activity_scope_{level}")
                };
                if let Err(error) = self.connection.execute_batch(&commit) {
                    let _ = self.connection.execute_batch(&rollback);
                    return Err(backend(error));
                }
                if let Some(parent) = self.callbacks.last_mut() {
                    parent.extend(callbacks);
                } else {
                    for callback in callbacks {
                        callback(self)?;
                    }
                }
                Ok(())
            }
            Ok(Err(error)) => {
                self.connection.execute_batch(&rollback).map_err(backend)?;
                Err(error)
            }
            Err(panic) => {
                let _ = self.connection.execute_batch(&rollback);
                std::panic::resume_unwind(panic)
            }
        }
    }

    fn transaction_level(&self) -> usize {
        self.callbacks.len()
    }

    fn after_commit(&mut self, callback: AfterCommit) -> Result<()> {
        if let Some(frame) = self.callbacks.last_mut() {
            frame.push(callback);
            return Ok(());
        }
        callback(self)
    }

    fn insert_many(&mut self, table: &str, records: &[Attributes]) -> Result<()> {
        let Some(first) = records.first() else {
            return Ok(());
        };
        let (columns, _) = self.write_values(table, first)?;
        if columns.is_empty() {
            for record in records {
                self.insert(table, record)?;
            }
            return Ok(());
        }
        for chunk in records.chunks((900 / columns.len()).max(1)) {
            let mut values = Vec::new();
            for record in chunk {
                let (keys, row) = self.write_values(table, record)?;
                if keys != columns {
                    return Err(Error::Invalid(
                        "bulk records must have identical columns".into(),
                    ));
                }
                values.extend(row);
            }
            let row = format!("({})", vec!["?"; columns.len()].join(","));
            let sql = format!(
                "INSERT INTO {} ({}) VALUES {}",
                identifier(table)?,
                columns.join(","),
                vec![row; chunk.len()].join(",")
            );
            self.connection
                .execute(&sql, params_from_iter(values))
                .map_err(backend)?;
        }
        Ok(())
    }

    fn migrate(&mut self, migrations: &[&dyn Migration]) -> Result<()> {
        let mut names = HashSet::new();
        for migration in migrations {
            if migration.name().is_empty() || !names.insert(migration.name()) {
                return Err(Error::Invalid(
                    "migration names must be nonempty and unique".into(),
                ));
            }
        }
        for migration in migrations {
            let connection = self.connection.clone();
            self.transaction(&mut |database| {
                let applied: bool = connection
                    .query_row(
                        "SELECT EXISTS(SELECT 1 FROM _standin_migrations WHERE name = ?)",
                        [migration.name()],
                        |row| row.get(0),
                    )
                    .map_err(backend)?;
                if !applied {
                    migration.up(database)?;
                    connection
                        .execute(
                            "INSERT INTO _standin_migrations (name) VALUES (?)",
                            params![migration.name()],
                        )
                        .map_err(backend)?;
                }
                Ok(())
            })?;
        }
        Ok(())
    }
}
