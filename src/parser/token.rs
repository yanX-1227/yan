#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // 关键字
    Select,
    From,
    Where,
    Insert,
    Update,
    Delete,
    Create,
    Drop,
    Table,
    And,
    Or,
    Not,
    True,
    False,
    Values,
    Set,
    Into,
    Order,
    By,
    Asc,
    Desc,
    Limit,
    Offset,

    // 标识符和字面量
    Identifier(String),
    IntegerLiteral(i64),
    FloatLiteral(f64),
    StringLiteral(String),
    BooleanLiteral(bool),

    // 运算符
    Equal,
    NotEqual,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,
    Plus,
    Minus,
    Star,
    Slash,

    // 分隔符
    Comma,
    LeftParen,
    RightParen,
    Semicolon,
    Dot,

    // 结束标记
    Eof,
}

impl Token {
    pub fn is_keyword(&self) -> bool {
        matches!(
            self,
            Token::Select
                | Token::From
                | Token::Where
                | Token::Insert
                | Token::Update
                | Token::Delete
                | Token::Create
                | Token::Drop
                | Token::Table
                | Token::And
                | Token::Or
                | Token::Not
                | Token::True
                | Token::False
                | Token::Values
                | Token::Set
                | Token::Into
                | Token::Order
                | Token::By
                | Token::Asc
                | Token::Desc
                | Token::Limit
                | Token::Offset
        )
    }
}
