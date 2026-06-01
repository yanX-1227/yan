use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum SqlError {
    LexerError(String),
    ParserError(String),
    StorageError(String),
    TransactionError(String),
    ExecutorError(String),
    IOError(String),
}

impl fmt::Display for SqlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SqlError::LexerError(msg) => write!(f, "Lexer Error: {}", msg),
            SqlError::ParserError(msg) => write!(f, "Parser Error: {}", msg),
            SqlError::StorageError(msg) => write!(f, "Storage Error: {}", msg),
            SqlError::TransactionError(msg) => write!(f, "Transaction Error: {}", msg),
            SqlError::ExecutorError(msg) => write!(f, "Executor Error: {}", msg),
            SqlError::IOError(msg) => write!(f, "IO Error: {}", msg),
        }
    }
}

impl std::error::Error for SqlError {}

pub type Result<T> = std::result::Result<T, SqlError>;
