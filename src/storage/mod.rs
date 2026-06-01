pub mod page;
pub mod buffer_pool;

pub use page::*;
pub use buffer_pool::*;

use crate::common::*;
use crate::parser::*;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Key(pub Vec<u8>);

#[derive(Debug, Clone)]
pub struct Record {
    pub key: Key,
    pub value: Value,
}

#[derive(Debug, Clone)]
pub enum Filter {
    All,
    ByKey(Vec<u8>),
}

#[derive(Debug, Clone)]
pub struct Schema {
    pub table_name: String,
    pub columns: Vec<ColumnDefinition>,
}

pub trait StorageEngine {
    fn read(&self, table: &str, key: &Key) -> Result<Record>;
    fn write(&mut self, table: &str, record: Record) -> Result<()>;
    fn scan(&self, table: &str, filter: &Filter) -> Result<Vec<Record>>;
    fn create_table(&mut self, schema: Schema) -> Result<()>;
}

pub struct SimpleStorage {
    data: HashMap<String, HashMap<Vec<u8>, Record>>,
}

impl SimpleStorage {
    pub fn new() -> Self {
        SimpleStorage {
            data: HashMap::new(),
        }
    }
}

impl Default for SimpleStorage {
    fn default() -> Self {
        Self::new()
    }
}

impl StorageEngine for SimpleStorage {
    fn read(&self, table: &str, key: &Key) -> Result<Record> {
        if let Some(table_data) = self.data.get(table) {
            if let Some(record) = table_data.get(&key.0) {
                return Ok(record.clone());
            }
        }
        Err(SqlError::StorageError("Record not found".to_string()))
    }

    fn write(&mut self, table: &str, record: Record) -> Result<()> {
        if let Some(table_data) = self.data.get_mut(table) {
            table_data.insert(record.key.0.clone(), record);
            Ok(())
        } else {
            Err(SqlError::StorageError(format!("Table '{}' does not exist", table)))
        }
    }

    fn scan(&self, table: &str, _filter: &Filter) -> Result<Vec<Record>> {
        if let Some(table_data) = self.data.get(table) {
            Ok(table_data.values().cloned().collect())
        } else {
            Ok(Vec::new())
        }
    }

    fn create_table(&mut self, schema: Schema) -> Result<()> {
        if self.data.contains_key(&schema.table_name) {
            return Err(SqlError::StorageError(format!("Table '{}' already exists", schema.table_name)));
        }
        self.data.insert(schema.table_name, HashMap::new());
        Ok(())
    }
}
