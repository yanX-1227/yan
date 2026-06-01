use crate::common::*;
use crate::parser::token::*;
use std::collections::HashSet;

pub trait Lexer {
    fn next_token(&mut self) -> Result<Token>;
}

pub struct SqlLexer {
    input: Vec<char>,
    position: usize,
    keywords: HashSet<&'static str>,
}

impl SqlLexer {
    pub fn new(input: &str) -> Self {
        let mut keywords = HashSet::new();
        keywords.insert("SELECT");
        keywords.insert("FROM");
        keywords.insert("WHERE");
        keywords.insert("INSERT");
        keywords.insert("UPDATE");
        keywords.insert("DELETE");
        keywords.insert("CREATE");
        keywords.insert("DROP");
        keywords.insert("TABLE");
        keywords.insert("AND");
        keywords.insert("OR");
        keywords.insert("NOT");
        keywords.insert("TRUE");
        keywords.insert("FALSE");
        keywords.insert("VALUES");
        keywords.insert("SET");
        keywords.insert("INTO");
        keywords.insert("ORDER");
        keywords.insert("BY");
        keywords.insert("ASC");
        keywords.insert("DESC");
        keywords.insert("LIMIT");
        keywords.insert("OFFSET");

        SqlLexer {
            input: input.chars().collect(),
            position: 0,
            keywords,
        }
    }

    fn peek(&self) -> Option<char> {
        self.input.get(self.position).copied()
    }

    fn peek_ahead(&self, n: usize) -> Option<char> {
        self.input.get(self.position + n).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let c = self.input.get(self.position).copied();
        self.position += 1;
        c
    }

    fn skip_whitespace(&mut self) {
        while let Some(c) = self.peek() {
            if c.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn read_identifier(&mut self) -> String {
        let mut identifier = String::new();
        while let Some(c) = self.peek() {
            if c.is_alphanumeric() || c == '_' {
                identifier.push(c);
                self.advance();
            } else {
                break;
            }
        }
        identifier
    }

    fn read_number(&mut self) -> Token {
        let mut number = String::new();
        let mut is_float = false;

        while let Some(c) = self.peek() {
            if c.is_ascii_digit() {
                number.push(c);
                self.advance();
            } else if c == '.' {
                if is_float {
                    break;
                }
                is_float = true;
                number.push(c);
                self.advance();
            } else {
                break;
            }
        }

        if is_float {
            if let Ok(float_val) = number.parse() {
                Token::FloatLiteral(float_val)
            } else {
                Token::FloatLiteral(0.0)
            }
        } else if let Ok(int_val) = number.parse() {
            Token::IntegerLiteral(int_val)
        } else {
            Token::IntegerLiteral(0)
        }
    }

    fn read_string(&mut self, quote: char) -> Token {
        let mut string = String::new();
        self.advance();

        while let Some(c) = self.peek() {
            if c == quote {
                self.advance();
                break;
            }
            string.push(c);
            self.advance();
        }

        Token::StringLiteral(string)
    }

    fn lookup_identifier(&self, ident: &str) -> Token {
        let upper = ident.to_uppercase();
        match upper.as_str() {
            "SELECT" => Token::Select,
            "FROM" => Token::From,
            "WHERE" => Token::Where,
            "INSERT" => Token::Insert,
            "UPDATE" => Token::Update,
            "DELETE" => Token::Delete,
            "CREATE" => Token::Create,
            "DROP" => Token::Drop,
            "TABLE" => Token::Table,
            "AND" => Token::And,
            "OR" => Token::Or,
            "NOT" => Token::Not,
            "TRUE" => Token::BooleanLiteral(true),
            "FALSE" => Token::BooleanLiteral(false),
            "VALUES" => Token::Values,
            "SET" => Token::Set,
            "INTO" => Token::Into,
            "ORDER" => Token::Order,
            "BY" => Token::By,
            "ASC" => Token::Asc,
            "DESC" => Token::Desc,
            "LIMIT" => Token::Limit,
            "OFFSET" => Token::Offset,
            _ => Token::Identifier(ident.to_string()),
        }
    }
}

impl Lexer for SqlLexer {
    fn next_token(&mut self) -> Result<Token> {
        self.skip_whitespace();

        match self.peek() {
            Some(c) => {
                let token = match c {
                    '=' => {
                        self.advance();
                        if self.peek() == Some('=') {
                            self.advance();
                            Token::Equal
                        } else if self.peek() == Some('>') {
                            self.advance();
                            Token::GreaterEqual
                        } else {
                            Token::Equal
                        }
                    }
                    '!' => {
                        self.advance();
                        if self.peek() == Some('=') {
                            self.advance();
                            Token::NotEqual
                        } else {
                            return Err(SqlError::LexerError(format!(
                                "Unexpected character: !"
                            )));
                        }
                    }
                    '<' => {
                        self.advance();
                        if self.peek() == Some('=') {
                            self.advance();
                            Token::LessEqual
                        } else if self.peek() == Some('>') {
                            self.advance();
                            Token::NotEqual
                        } else {
                            Token::Less
                        }
                    }
                    '>' => {
                        self.advance();
                        if self.peek() == Some('=') {
                            self.advance();
                            Token::GreaterEqual
                        } else {
                            Token::Greater
                        }
                    }
                    '+' => {
                        self.advance();
                        Token::Plus
                    }
                    '-' => {
                        self.advance();
                        Token::Minus
                    }
                    '*' => {
                        self.advance();
                        Token::Star
                    }
                    '/' => {
                        self.advance();
                        Token::Slash
                    }
                    ',' => {
                        self.advance();
                        Token::Comma
                    }
                    '(' => {
                        self.advance();
                        Token::LeftParen
                    }
                    ')' => {
                        self.advance();
                        Token::RightParen
                    }
                    ';' => {
                        self.advance();
                        Token::Semicolon
                    }
                    '.' => {
                        self.advance();
                        Token::Dot
                    }
                    '\'' | '"' => self.read_string(c),
                    '0'..='9' => self.read_number(),
                    'a'..='z' | 'A'..='Z' | '_' => {
                        let ident = self.read_identifier();
                        self.lookup_identifier(&ident)
                    }
                    _ => {
                        return Err(SqlError::LexerError(format!(
                            "Unexpected character: {}",
                            c
                        )));
                    }
                };
                Ok(token)
            }
            None => Ok(Token::Eof),
        }
    }
}
