use crate::common::*;
use crate::parser::*;
use crate::storage::*;

pub trait Executor {
    fn execute(&mut self, statement: &Statement) -> Result<ExecuteResult>;
}

pub enum ExecuteResult {
    Select,
    Insert(usize),
    Update(usize),
    Delete(usize),
    CreateTable,
    DropTable,
}

pub struct SimpleExecutor {
    storage: Box<dyn StorageEngine>,
}

impl SimpleExecutor {
    pub fn new(storage: Box<dyn StorageEngine>) -> Self {
        SimpleExecutor { storage }
    }
}

impl Executor for SimpleExecutor {
    fn execute(&mut self, statement: &Statement) -> Result<ExecuteResult> {
        match statement {
            Statement::Select(_select) => Ok(ExecuteResult::Select),
            Statement::Insert(insert) => {
                let count = insert.values.len();
                for (i, _values) in insert.values.iter().enumerate() {
                    let record = Record {
                        key: Key(format!("row{}", i).into_bytes()),
                        value: Value::String(format!("row{}", i)),
                    };
                    self.storage.write(&insert.table, record)?;
                }
                Ok(ExecuteResult::Insert(count))
            }
            Statement::Update(_update) => Ok(ExecuteResult::Update(0)),
            Statement::Delete(_delete) => Ok(ExecuteResult::Delete(0)),
            Statement::CreateTable(create) => {
                self.storage.create_table(Schema {
                    table_name: create.table_name.clone(),
                    columns: create.columns.clone(),
                })?;
                Ok(ExecuteResult::CreateTable)
            }
            Statement::DropTable(_drop) => Ok(ExecuteResult::DropTable),
        }
    }
}
