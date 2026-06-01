use crate::common::*;
use crate::parser::ast::*;
use crate::parser::lexer::Lexer;
use crate::parser::token::Token;

pub trait Parser {
    fn parse(&mut self, sql: &str) -> Result<Statement>;
}

pub struct SqlParser {
    lexer: Box<dyn Lexer>,
    current_token: Token,
}

impl SqlParser {
    pub fn new(lexer: Box<dyn Lexer>) -> Result<Self> {
        let mut parser = SqlParser {
            lexer,
            current_token: Token::Eof,
        };
        parser.advance()?;
        Ok(parser)
    }

    pub fn from_sql(sql: &str) -> Result<Self> {
        use crate::parser::lexer::SqlLexer;
        let lexer = Box::new(SqlLexer::new(sql));
        SqlParser::new(lexer)
    }

    fn advance(&mut self) -> Result<()> {
        self.current_token = self.lexer.next_token()?;
        Ok(())
    }

    fn eat(&mut self, expected_token: Token) -> Result<()> {
        if self.current_token == expected_token {
            self.advance()?;
            Ok(())
        } else {
            Err(SqlError::ParserError(format!(
                "Expected token {:?}, got {:?}",
                expected_token, self.current_token
            )))
        }
    }

    pub fn parse_statement(&mut self) -> Result<Statement> {
        // 跳过开头的分号
        while self.current_token == Token::Semicolon {
            self.advance()?;
        }

        let result = match &self.current_token {
            Token::Select => self.parse_select(),
            Token::Insert => self.parse_insert(),
            Token::Update => self.parse_update(),
            Token::Delete => self.parse_delete(),
            Token::Create => {
                self.advance()?;
                if self.current_token == Token::Table {
                    self.parse_create_table()
                } else {
                    Err(SqlError::ParserError(
                        "Expected TABLE after CREATE".to_string(),
                    ))
                }
            }
            Token::Drop => {
                self.advance()?;
                if self.current_token == Token::Table {
                    self.parse_drop_table()
                } else {
                    Err(SqlError::ParserError("Expected TABLE after DROP".to_string()))
                }
            }
            Token::Eof => Err(SqlError::ParserError("Unexpected end of input".to_string())),
            _ => Err(SqlError::ParserError(format!(
                "Unexpected token: {:?}, expected a statement",
                self.current_token
            ))),
        };

        // 跳过结尾的分号
        if result.is_ok() && self.current_token == Token::Semicolon {
            self.advance()?;
        }

        result
    }

    fn parse_select(&mut self) -> Result<Statement> {
        self.eat(Token::Select)?;

        let mut columns = Vec::new();
        loop {
            columns.push(self.parse_expression()?);
            if self.current_token == Token::Comma {
                self.advance()?;
            } else {
                break;
            }
        }

        self.eat(Token::From)?;

        let from_table = match &self.current_token {
            Token::Identifier(name) => name.clone(),
            _ => {
                return Err(SqlError::ParserError(
                    "Expected table name after FROM".to_string(),
                ))
            }
        };
        self.advance()?;

        let where_clause = if self.current_token == Token::Where {
            self.advance()?;
            Some(self.parse_expression()?)
        } else {
            None
        };

        let order_by = if self.current_token == Token::Order {
            Some(self.parse_order_by()?)
        } else {
            None
        };

        let limit = if self.current_token == Token::Limit {
            Some(self.parse_limit()?)
        } else {
            None
        };

        Ok(Statement::Select(SelectStatement {
            columns,
            from_table,
            where_clause,
            order_by,
            limit,
        }))
    }

    fn parse_order_by(&mut self) -> Result<OrderByClause> {
        self.eat(Token::Order)?;
        self.eat(Token::By)?;

        let mut columns = Vec::new();
        loop {
            let column = match &self.current_token {
                Token::Identifier(name) => name.clone(),
                _ => {
                    return Err(SqlError::ParserError(
                        "Expected column name in ORDER BY".to_string(),
                    ))
                }
            };
            self.advance()?;

            let order = match &self.current_token {
                Token::Asc => {
                    self.advance()?;
                    OrderType::Asc
                }
                Token::Desc => {
                    self.advance()?;
                    OrderType::Desc
                }
                _ => OrderType::Asc,
            };

            columns.push(OrderByItem { column, order });

            if self.current_token == Token::Comma {
                self.advance()?;
            } else {
                break;
            }
        }

        Ok(OrderByClause { columns })
    }

    fn parse_limit(&mut self) -> Result<LimitClause> {
        self.eat(Token::Limit)?;

        let limit = match &self.current_token {
            Token::IntegerLiteral(n) => *n as usize,
            _ => {
                return Err(SqlError::ParserError(
                    "Expected integer after LIMIT".to_string(),
                ))
            }
        };
        self.advance()?;

        let offset = if self.current_token == Token::Offset {
            self.advance()?;
            match &self.current_token {
                Token::IntegerLiteral(n) => Some(*n as usize),
                _ => {
                    return Err(SqlError::ParserError(
                        "Expected integer after OFFSET".to_string(),
                    ))
                }
            }
        } else {
            None
        };

        Ok(LimitClause { limit, offset })
    }

    fn parse_insert(&mut self) -> Result<Statement> {
        self.eat(Token::Insert)?;
        self.eat(Token::Into)?;

        let table = match &self.current_token {
            Token::Identifier(name) => name.clone(),
            _ => {
                return Err(SqlError::ParserError(
                    "Expected table name after INSERT INTO".to_string(),
                ))
            }
        };
        self.advance()?;

        let columns = if self.current_token == Token::LeftParen {
            self.advance()?;
            let mut cols = Vec::new();
            loop {
                match &self.current_token {
                    Token::Identifier(name) => {
                        cols.push(name.clone());
                        self.advance()?;
                    }
                    _ => break,
                }
                if self.current_token == Token::Comma {
                    self.advance()?;
                } else {
                    break;
                }
            }
            self.eat(Token::RightParen)?;
            cols
        } else {
            Vec::new()
        };

        self.eat(Token::Values)?;

        let mut values = Vec::new();
        loop {
            self.eat(Token::LeftParen)?;
            let mut value_list = Vec::new();
            loop {
                value_list.push(self.parse_expression()?);
                if self.current_token == Token::Comma {
                    self.advance()?;
                } else {
                    break;
                }
            }
            self.eat(Token::RightParen)?;
            values.push(value_list);

            if self.current_token == Token::Comma {
                self.advance()?;
            } else {
                break;
            }
        }

        Ok(Statement::Insert(InsertStatement {
            table,
            columns,
            values,
        }))
    }

    fn parse_update(&mut self) -> Result<Statement> {
        self.eat(Token::Update)?;

        let table = match &self.current_token {
            Token::Identifier(name) => name.clone(),
            _ => {
                return Err(SqlError::ParserError(
                    "Expected table name after UPDATE".to_string(),
                ))
            }
        };
        self.advance()?;

        self.eat(Token::Set)?;

        let mut set_clauses = Vec::new();
        loop {
            let column = match &self.current_token {
                Token::Identifier(name) => name.clone(),
                _ => {
                    return Err(SqlError::ParserError(
                        "Expected column name in SET clause".to_string(),
                    ))
                }
            };
            self.advance()?;
            self.eat(Token::Equal)?;
            let value = self.parse_expression()?;
            set_clauses.push(SetClause { column, value });

            if self.current_token == Token::Comma {
                self.advance()?;
            } else {
                break;
            }
        }

        let where_clause = if self.current_token == Token::Where {
            self.advance()?;
            Some(self.parse_expression()?)
        } else {
            None
        };

        Ok(Statement::Update(UpdateStatement {
            table,
            set_clauses,
            where_clause,
        }))
    }

    fn parse_delete(&mut self) -> Result<Statement> {
        self.eat(Token::Delete)?;
        self.eat(Token::From)?;

        let table = match &self.current_token {
            Token::Identifier(name) => name.clone(),
            _ => {
                return Err(SqlError::ParserError(
                    "Expected table name after DELETE FROM".to_string(),
                ))
            }
        };
        self.advance()?;

        let where_clause = if self.current_token == Token::Where {
            self.advance()?;
            Some(self.parse_expression()?)
        } else {
            None
        };

        Ok(Statement::Delete(DeleteStatement {
            table,
            where_clause,
        }))
    }

    fn parse_create_table(&mut self) -> Result<Statement> {
        self.eat(Token::Table)?;

        let table_name = match &self.current_token {
            Token::Identifier(name) => name.clone(),
            _ => {
                return Err(SqlError::ParserError(
                    "Expected table name in CREATE TABLE".to_string(),
                ))
            }
        };
        self.advance()?;

        self.eat(Token::LeftParen)?;

        let mut columns = Vec::new();
        loop {
            let name = match &self.current_token {
                Token::Identifier(name) => name.clone(),
                _ => {
                    return Err(SqlError::ParserError(
                        "Expected column name".to_string(),
                    ))
                }
            };
            self.advance()?;

            let data_type = match &self.current_token {
                Token::Identifier(ident) => {
                    let dt = match ident.to_uppercase().as_str() {
                        "INTEGER" | "INT" => DataType::Integer,
                        "FLOAT" | "DOUBLE" => DataType::Float,
                        "TEXT" | "VARCHAR" => DataType::Text,
                        "BOOLEAN" | "BOOL" => DataType::Boolean,
                        _ => {
                            return Err(SqlError::ParserError(format!(
                                "Unknown data type: {}",
                                ident
                            )))
                        }
                    };
                    self.advance()?;
                    dt
                }
                _ => {
                    return Err(SqlError::ParserError(
                        "Expected data type after column name".to_string(),
                    ))
                }
            };

            let mut constraints = Vec::new();
            loop {
                match &self.current_token {
                    Token::Not => {
                        self.advance()?;
                        match &self.current_token {
                            Token::Identifier(next_ident) if next_ident.to_uppercase() == "NULL" => {
                                self.advance()?;
                                constraints.push(Constraint::NotNull);
                            }
                            _ => {
                                return Err(SqlError::ParserError("Expected NULL after NOT".to_string()));
                            }
                        }
                    }
                    Token::Identifier(ident) => {
                        let upper = ident.to_uppercase();
                        match upper.as_str() {
                            "PRIMARY" => {
                                self.advance()?;
                                match &self.current_token {
                                    Token::Identifier(key_ident) if key_ident.to_uppercase() == "KEY" => {
                                        self.advance()?;
                                        constraints.push(Constraint::PrimaryKey);
                                    }
                                    _ => {
                                        return Err(SqlError::ParserError("Expected KEY after PRIMARY".to_string()));
                                    }
                                }
                            }
                            "UNIQUE" => {
                                self.advance()?;
                                constraints.push(Constraint::Unique);
                            }
                            _ => break,
                        }
                    }
                    _ => break,
                }
            }

            columns.push(ColumnDefinition {
                name,
                data_type,
                constraints,
            });

            if self.current_token == Token::Comma {
                self.advance()?;
            } else {
                break;
            }
        }

        self.eat(Token::RightParen)?;

        Ok(Statement::CreateTable(CreateTableStatement {
            table_name,
            columns,
        }))
    }

    fn parse_drop_table(&mut self) -> Result<Statement> {
        self.eat(Token::Table)?;

        let table_name = match &self.current_token {
            Token::Identifier(name) => name.clone(),
            _ => {
                return Err(SqlError::ParserError(
                    "Expected table name in DROP TABLE".to_string(),
                ))
            }
        };
        self.advance()?;

        Ok(Statement::DropTable(DropTableStatement {
            table_name,
        }))
    }

    fn parse_expression(&mut self) -> Result<Expression> {
        self.parse_or_expression()
    }

    fn parse_or_expression(&mut self) -> Result<Expression> {
        let mut expr = self.parse_and_expression()?;

        while self.current_token == Token::Or {
            self.advance()?;
            let right = self.parse_and_expression()?;
            expr = Expression::BinaryOp(Box::new(expr), BinaryOperator::Or, Box::new(right));
        }

        Ok(expr)
    }

    fn parse_and_expression(&mut self) -> Result<Expression> {
        let mut expr = self.parse_equality_expression()?;

        while self.current_token == Token::And {
            self.advance()?;
            let right = self.parse_equality_expression()?;
            expr = Expression::BinaryOp(Box::new(expr), BinaryOperator::And, Box::new(right));
        }

        Ok(expr)
    }

    fn parse_equality_expression(&mut self) -> Result<Expression> {
        let mut expr = self.parse_comparison_expression()?;

        loop {
            match &self.current_token {
                Token::Equal => {
                    self.advance()?;
                    let right = self.parse_comparison_expression()?;
                    expr = Expression::BinaryOp(Box::new(expr), BinaryOperator::Equal, Box::new(right));
                }
                Token::NotEqual => {
                    self.advance()?;
                    let right = self.parse_comparison_expression()?;
                    expr = Expression::BinaryOp(
                        Box::new(expr),
                        BinaryOperator::NotEqual,
                        Box::new(right),
                    );
                }
                _ => break,
            }
        }

        Ok(expr)
    }

    fn parse_comparison_expression(&mut self) -> Result<Expression> {
        let mut expr = self.parse_additive_expression()?;

        loop {
            match &self.current_token {
                Token::Less => {
                    self.advance()?;
                    let right = self.parse_additive_expression()?;
                    expr = Expression::BinaryOp(Box::new(expr), BinaryOperator::Less, Box::new(right));
                }
                Token::LessEqual => {
                    self.advance()?;
                    let right = self.parse_additive_expression()?;
                    expr = Expression::BinaryOp(
                        Box::new(expr),
                        BinaryOperator::LessEqual,
                        Box::new(right),
                    );
                }
                Token::Greater => {
                    self.advance()?;
                    let right = self.parse_additive_expression()?;
                    expr =
                        Expression::BinaryOp(Box::new(expr), BinaryOperator::Greater, Box::new(right));
                }
                Token::GreaterEqual => {
                    self.advance()?;
                    let right = self.parse_additive_expression()?;
                    expr = Expression::BinaryOp(
                        Box::new(expr),
                        BinaryOperator::GreaterEqual,
                        Box::new(right),
                    );
                }
                _ => break,
            }
        }

        Ok(expr)
    }

    fn parse_additive_expression(&mut self) -> Result<Expression> {
        let mut expr = self.parse_multiplicative_expression()?;

        loop {
            match &self.current_token {
                Token::Plus => {
                    self.advance()?;
                    let right = self.parse_multiplicative_expression()?;
                    expr = Expression::BinaryOp(Box::new(expr), BinaryOperator::Plus, Box::new(right));
                }
                Token::Minus => {
                    self.advance()?;
                    let right = self.parse_multiplicative_expression()?;
                    expr = Expression::BinaryOp(Box::new(expr), BinaryOperator::Minus, Box::new(right));
                }
                _ => break,
            }
        }

        Ok(expr)
    }

    fn parse_multiplicative_expression(&mut self) -> Result<Expression> {
        let mut expr = self.parse_unary_expression()?;

        loop {
            match &self.current_token {
                Token::Star => {
                    self.advance()?;
                    let right = self.parse_unary_expression()?;
                    expr =
                        Expression::BinaryOp(Box::new(expr), BinaryOperator::Multiply, Box::new(right));
                }
                Token::Slash => {
                    self.advance()?;
                    let right = self.parse_unary_expression()?;
                    expr =
                        Expression::BinaryOp(Box::new(expr), BinaryOperator::Divide, Box::new(right));
                }
                _ => break,
            }
        }

        Ok(expr)
    }

    fn parse_unary_expression(&mut self) -> Result<Expression> {
        match &self.current_token {
            Token::Not => {
                self.advance()?;
                let expr = self.parse_primary_expression()?;
                Ok(Expression::UnaryOp(UnaryOperator::Not, Box::new(expr)))
            }
            Token::Minus => {
                self.advance()?;
                let expr = self.parse_primary_expression()?;
                Ok(Expression::UnaryOp(UnaryOperator::Minus, Box::new(expr)))
            }
            _ => self.parse_primary_expression(),
        }
    }

    fn parse_primary_expression(&mut self) -> Result<Expression> {
        // 先克隆，避免借用问题
        let token = self.current_token.clone();
        match token {
            Token::LeftParen => {
                self.advance()?;
                let expr = self.parse_expression()?;
                self.eat(Token::RightParen)?;
                Ok(expr)
            }
            Token::Identifier(name) => {
                self.advance()?;
                Ok(Expression::Column(name))
            }
            Token::IntegerLiteral(n) => {
                let val = n;
                self.advance()?;
                Ok(Expression::Literal(Value::Integer(val)))
            }
            Token::FloatLiteral(f) => {
                let val = f;
                self.advance()?;
                Ok(Expression::Literal(Value::Float(val)))
            }
            Token::StringLiteral(s) => {
                let val = s;
                self.advance()?;
                Ok(Expression::Literal(Value::String(val)))
            }
            Token::BooleanLiteral(b) => {
                let val = b;
                self.advance()?;
                Ok(Expression::Literal(Value::Boolean(val)))
            }
            Token::Star => {
                self.advance()?;
                Ok(Expression::Column("*".to_string()))
            }
            _ => Err(SqlError::ParserError(format!(
                "Unexpected token in expression: {:?}",
                self.current_token
            ))),
        }
    }
}

impl Parser for SqlParser {
    fn parse(&mut self, sql: &str) -> Result<Statement> {
        use crate::parser::lexer::SqlLexer;
        let lexer = Box::new(SqlLexer::new(sql));
        let mut parser = SqlParser::new(lexer)?;
        parser.parse_statement()
    }
}
