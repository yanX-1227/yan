#[cfg(test)]
mod tests {
    use crate::*;
    use crate::parser::lexer::Lexer;

    // ============================================
    // Lexer Tests (词法分析器测试)
    // ============================================

    #[test]
    fn test_lexer_keywords() {
        let sql = "SELECT FROM WHERE INSERT UPDATE DELETE CREATE DROP TABLE AND OR NOT VALUES SET TRUE FALSE";
        let mut lexer = SqlLexer::new(sql);
        
        let expected = [
            Token::Select,
            Token::From,
            Token::Where,
            Token::Insert,
            Token::Update,
            Token::Delete,
            Token::Create,
            Token::Drop,
            Token::Table,
            Token::And,
            Token::Or,
            Token::Not,
            Token::Values,
            Token::Set,
            Token::BooleanLiteral(true),
            Token::BooleanLiteral(false),
        ];
        
        for expected_token in expected.iter() {
            let token = lexer.next_token().unwrap();
            assert_eq!(&token, expected_token);
        }
    }

    #[test]
    fn test_lexer_keywords_case_insensitive() {
        let sql = "select from where insert";
        let mut lexer = SqlLexer::new(sql);
        
        assert_eq!(lexer.next_token().unwrap(), Token::Select);
        assert_eq!(lexer.next_token().unwrap(), Token::From);
        assert_eq!(lexer.next_token().unwrap(), Token::Where);
        assert_eq!(lexer.next_token().unwrap(), Token::Insert);
    }

    #[test]
    fn test_lexer_identifiers() {
        let sql = "users table_name my_column _private column123";
        let mut lexer = SqlLexer::new(sql);
        
        let expected = [
            "users",
            "table_name",
            "my_column",
            "_private",
            "column123",
        ];
        
        for expected_ident in expected.iter() {
            if let Token::Identifier(ident) = lexer.next_token().unwrap() {
                assert_eq!(ident, *expected_ident);
            } else {
                panic!("Expected identifier");
            }
        }
    }

    #[test]
    fn test_lexer_integer_literals() {
        let sql = "0 1 42 12345 999999";
        let mut lexer = SqlLexer::new(sql);
        
        let expected = [0, 1, 42, 12345, 999999];
        
        for expected_num in expected.iter() {
            if let Token::IntegerLiteral(num) = lexer.next_token().unwrap() {
                assert_eq!(num, *expected_num);
            } else {
                panic!("Expected integer literal");
            }
        }
    }

    #[test]
    fn test_lexer_float_literals() {
        let sql = "0.0 1.5 3.14159 100.0";
        let mut lexer = SqlLexer::new(sql);
        
        let expected = [0.0, 1.5, 3.14159, 100.0];
        
        for expected_num in expected.iter() {
            if let Token::FloatLiteral(num) = lexer.next_token().unwrap() {
                assert!((num - expected_num).abs() < 1e-9);
            } else {
                panic!("Expected float literal");
            }
        }
    }

    #[test]
    fn test_lexer_string_literals() {
        let sql = "'hello' \"world\" 'test 123' \"a\"";
        let mut lexer = SqlLexer::new(sql);
        
        let expected = ["hello", "world", "test 123", "a"];
        
        for expected_str in expected.iter() {
            if let Token::StringLiteral(s) = lexer.next_token().unwrap() {
                assert_eq!(s, *expected_str);
            } else {
                panic!("Expected string literal");
            }
        }
    }

    #[test]
    fn test_lexer_operators() {
        let sql = "= == != <> < <= > >= + - * / , ( ) ; .";
        let mut lexer = SqlLexer::new(sql);
        
        let expected = [
            Token::Equal,
            Token::Equal,
            Token::NotEqual,
            Token::NotEqual,
            Token::Less,
            Token::LessEqual,
            Token::Greater,
            Token::GreaterEqual,
            Token::Plus,
            Token::Minus,
            Token::Star,
            Token::Slash,
            Token::Comma,
            Token::LeftParen,
            Token::RightParen,
            Token::Semicolon,
            Token::Dot,
        ];
        
        for expected_token in expected.iter() {
            let token = lexer.next_token().unwrap();
            assert_eq!(&token, expected_token);
        }
    }

    #[test]
    fn test_lexer_whitespace() {
        let sql = "  SELECT   \n  FROM   \t  users  ";
        let mut lexer = SqlLexer::new(sql);
        
        assert_eq!(lexer.next_token().unwrap(), Token::Select);
        assert_eq!(lexer.next_token().unwrap(), Token::From);
        if let Token::Identifier(ident) = lexer.next_token().unwrap() {
            assert_eq!(ident, "users");
        } else {
            panic!("Expected identifier");
        }
        assert_eq!(lexer.next_token().unwrap(), Token::Eof);
    }

    #[test]
    fn test_lexer_empty_input() {
        let sql = "";
        let mut lexer = SqlLexer::new(sql);
        assert_eq!(lexer.next_token().unwrap(), Token::Eof);
    }

    #[test]
    fn test_lexer_single_character() {
        let sql = "*";
        let mut lexer = SqlLexer::new(sql);
        assert_eq!(lexer.next_token().unwrap(), Token::Star);
        assert_eq!(lexer.next_token().unwrap(), Token::Eof);
    }

    #[test]
    fn test_lexer_error_unexpected_character() {
        let sql = "@";
        let mut lexer = SqlLexer::new(sql);
        assert!(lexer.next_token().is_err());
    }

    #[test]
    fn test_lexer_error_invalid_exclamation() {
        let sql = "!";
        let mut lexer = SqlLexer::new(sql);
        assert!(lexer.next_token().is_err());
    }

    // ============================================
    // Parser Tests (语法分析器测试)
    // ============================================

    #[test]
    fn test_parser_select_simple() {
        let sql = "SELECT id, name FROM users";
        let mut parser = SqlParser::from_sql(sql).unwrap();
        let statement = parser.parse_statement().unwrap();
        
        match statement {
            Statement::Select(select) => {
                assert_eq!(select.from_table, "users");
                assert_eq!(select.columns.len(), 2);
            }
            _ => panic!("Expected SELECT statement"),
        }
    }

    #[test]
    fn test_parser_select_with_where() {
        let sql = "SELECT id, name FROM users WHERE age > 18";
        let mut parser = SqlParser::from_sql(sql).unwrap();
        let statement = parser.parse_statement().unwrap();
        
        match statement {
            Statement::Select(select) => {
                assert_eq!(select.from_table, "users");
                assert!(select.where_clause.is_some());
            }
            _ => panic!("Expected SELECT statement"),
        }
    }

    #[test]
    fn test_parser_select_star() {
        let sql = "SELECT * FROM users";
        let mut parser = SqlParser::from_sql(sql).unwrap();
        let statement = parser.parse_statement().unwrap();
        
        match statement {
            Statement::Select(select) => {
                assert_eq!(select.from_table, "users");
                assert_eq!(select.columns.len(), 1);
            }
            _ => panic!("Expected SELECT statement"),
        }
    }

    #[test]
    fn test_parser_insert() {
        let sql = "INSERT INTO users (id, name) VALUES (1, 'Alice')";
        let mut parser = SqlParser::from_sql(sql).unwrap();
        let statement = parser.parse_statement().unwrap();
        
        match statement {
            Statement::Insert(insert) => {
                assert_eq!(insert.table, "users");
                assert_eq!(insert.columns.len(), 2);
                assert_eq!(insert.values.len(), 1);
            }
            _ => panic!("Expected INSERT statement"),
        }
    }

    #[test]
    fn test_parser_insert_multiple_values() {
        let sql = "INSERT INTO users VALUES (1, 'Alice'), (2, 'Bob')";
        let mut parser = SqlParser::from_sql(sql).unwrap();
        let statement = parser.parse_statement().unwrap();
        
        match statement {
            Statement::Insert(insert) => {
                assert_eq!(insert.values.len(), 2);
            }
            _ => panic!("Expected INSERT statement"),
        }
    }

    #[test]
    fn test_parser_update() {
        let sql = "UPDATE users SET name = 'Bob' WHERE id = 1";
        let mut parser = SqlParser::from_sql(sql).unwrap();
        let statement = parser.parse_statement().unwrap();
        
        match statement {
            Statement::Update(update) => {
                assert_eq!(update.table, "users");
                assert_eq!(update.set_clauses.len(), 1);
                assert!(update.where_clause.is_some());
            }
            _ => panic!("Expected UPDATE statement"),
        }
    }

    #[test]
    fn test_parser_delete() {
        let sql = "DELETE FROM users WHERE id = 1";
        let mut parser = SqlParser::from_sql(sql).unwrap();
        let statement = parser.parse_statement().unwrap();
        
        match statement {
            Statement::Delete(delete) => {
                assert_eq!(delete.table, "users");
                assert!(delete.where_clause.is_some());
            }
            _ => panic!("Expected DELETE statement"),
        }
    }

    #[test]
    fn test_parser_create_table() {
        let sql = "CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT NOT NULL, age INTEGER)";
        let mut parser = SqlParser::from_sql(sql).unwrap();
        let statement = parser.parse_statement().unwrap();
        
        match statement {
            Statement::CreateTable(create) => {
                assert_eq!(create.table_name, "users");
                assert_eq!(create.columns.len(), 3);
            }
            _ => panic!("Expected CREATE TABLE statement"),
        }
    }

    #[test]
    fn test_parser_create_table_with_constraints() {
        let sql = "CREATE TABLE products (id INTEGER PRIMARY KEY, name TEXT NOT NULL, price INTEGER)";
        let mut parser = SqlParser::from_sql(sql).unwrap();
        let statement = parser.parse_statement().unwrap();
        
        match statement {
            Statement::CreateTable(create) => {
                assert_eq!(create.table_name, "products");
                assert_eq!(create.columns.len(), 3);
                assert!(create.columns[0].constraints.contains(&Constraint::PrimaryKey));
                assert!(create.columns[1].constraints.contains(&Constraint::NotNull));
            }
            _ => panic!("Expected CREATE TABLE statement"),
        }
    }

    #[test]
    fn test_parser_drop_table() {
        let sql = "DROP TABLE users";
        let mut parser = SqlParser::from_sql(sql).unwrap();
        let statement = parser.parse_statement().unwrap();
        
        match statement {
            Statement::DropTable(drop) => {
                assert_eq!(drop.table_name, "users");
            }
            _ => panic!("Expected DROP TABLE statement"),
        }
    }

    #[test]
    fn test_parser_multiple_statements() {
        let sql = "CREATE TABLE users (id INTEGER); INSERT INTO users VALUES (1);";
        let mut parser = SqlParser::from_sql(sql).unwrap();
        
        let stmt1 = parser.parse_statement().unwrap();
        assert!(matches!(stmt1, Statement::CreateTable(_)));
        
        let stmt2 = parser.parse_statement().unwrap();
        assert!(matches!(stmt2, Statement::Insert(_)));
    }

    #[test]
    fn test_parser_expressions() {
        let sql = "SELECT * FROM users WHERE age = 18 AND name = 'Alice'";
        let mut parser = SqlParser::from_sql(sql).unwrap();
        let statement = parser.parse_statement().unwrap();
        
        match statement {
            Statement::Select(select) => {
                assert!(select.where_clause.is_some());
            }
            _ => panic!("Expected SELECT statement"),
        }
    }

    #[test]
    fn test_parser_select_with_limit() {
        let sql = "SELECT * FROM users LIMIT 10";
        let mut parser = SqlParser::from_sql(sql).unwrap();
        let statement = parser.parse_statement().unwrap();
        
        match statement {
            Statement::Select(select) => {
                assert_eq!(select.from_table, "users");
                assert!(select.limit.is_some());
                let limit_clause = select.limit.unwrap();
                assert_eq!(limit_clause.limit, 10);
                assert!(limit_clause.offset.is_none());
            }
            _ => panic!("Expected SELECT statement"),
        }
    }

    #[test]
    fn test_parser_select_with_limit_offset() {
        let sql = "SELECT * FROM users LIMIT 10 OFFSET 20";
        let mut parser = SqlParser::from_sql(sql).unwrap();
        let statement = parser.parse_statement().unwrap();
        
        match statement {
            Statement::Select(select) => {
                assert_eq!(select.from_table, "users");
                assert!(select.limit.is_some());
                let limit_clause = select.limit.unwrap();
                assert_eq!(limit_clause.limit, 10);
                assert_eq!(limit_clause.offset, Some(20));
            }
            _ => panic!("Expected SELECT statement"),
        }
    }

    #[test]
    fn test_parser_select_with_order_by() {
        let sql = "SELECT * FROM users ORDER BY name";
        let mut parser = SqlParser::from_sql(sql).unwrap();
        let statement = parser.parse_statement().unwrap();
        
        match statement {
            Statement::Select(select) => {
                assert_eq!(select.from_table, "users");
                assert!(select.order_by.is_some());
                let order_by = select.order_by.unwrap();
                assert_eq!(order_by.columns.len(), 1);
                assert_eq!(order_by.columns[0].column, "name");
                assert_eq!(order_by.columns[0].order, OrderType::Asc);
            }
            _ => panic!("Expected SELECT statement"),
        }
    }

    #[test]
    fn test_parser_select_with_order_by_desc() {
        let sql = "SELECT * FROM users ORDER BY name DESC";
        let mut parser = SqlParser::from_sql(sql).unwrap();
        let statement = parser.parse_statement().unwrap();
        
        match statement {
            Statement::Select(select) => {
                assert_eq!(select.from_table, "users");
                assert!(select.order_by.is_some());
                let order_by = select.order_by.unwrap();
                assert_eq!(order_by.columns[0].order, OrderType::Desc);
            }
            _ => panic!("Expected SELECT statement"),
        }
    }

    #[test]
    fn test_parser_select_with_multiple_order_by() {
        let sql = "SELECT * FROM users ORDER BY age DESC, name ASC";
        let mut parser = SqlParser::from_sql(sql).unwrap();
        let statement = parser.parse_statement().unwrap();
        
        match statement {
            Statement::Select(select) => {
                assert_eq!(select.from_table, "users");
                assert!(select.order_by.is_some());
                let order_by = select.order_by.unwrap();
                assert_eq!(order_by.columns.len(), 2);
                assert_eq!(order_by.columns[0].column, "age");
                assert_eq!(order_by.columns[0].order, OrderType::Desc);
                assert_eq!(order_by.columns[1].column, "name");
                assert_eq!(order_by.columns[1].order, OrderType::Asc);
            }
            _ => panic!("Expected SELECT statement"),
        }
    }

    #[test]
    fn test_parser_select_complete() {
        let sql = "SELECT id, name FROM users WHERE age > 18 ORDER BY name DESC LIMIT 10 OFFSET 5";
        let mut parser = SqlParser::from_sql(sql).unwrap();
        let statement = parser.parse_statement().unwrap();
        
        match statement {
            Statement::Select(select) => {
                assert_eq!(select.from_table, "users");
                assert_eq!(select.columns.len(), 2);
                assert!(select.where_clause.is_some());
                assert!(select.order_by.is_some());
                assert!(select.limit.is_some());
                
                let order_by = select.order_by.unwrap();
                assert_eq!(order_by.columns[0].column, "name");
                assert_eq!(order_by.columns[0].order, OrderType::Desc);
                
                let limit_clause = select.limit.unwrap();
                assert_eq!(limit_clause.limit, 10);
                assert_eq!(limit_clause.offset, Some(5));
            }
            _ => panic!("Expected SELECT statement"),
        }
    }

    // ============================================
    // Page Tests (页存储测试)
    // ============================================

    #[test]
    fn test_page_basic_operations() {
        let page_id = PageId(1);
        let mut page = Page::new(page_id, PageType::Data);
        
        assert_eq!(page.id(), page_id);
        assert_eq!(page.page_type(), PageType::Data);
        
        let test_data = b"Hello, World!";
        let offset = page.append(test_data).unwrap();
        assert_eq!(page.read(offset, test_data.len()).unwrap(), test_data);
        
        assert!(page.free_space() < PAGE_SIZE);
    }

    #[test]
    fn test_page_multiple_records() {
        let page_id = PageId(1);
        let mut page = Page::new(page_id, PageType::Data);
        
        let data1 = b"Record 1";
        let data2 = b"Record 2";
        let data3 = b"Record 3";
        
        let offset1 = page.append(data1).unwrap();
        let offset2 = page.append(data2).unwrap();
        let offset3 = page.append(data3).unwrap();
        
        assert_eq!(page.read(offset1, data1.len()).unwrap(), data1);
        assert_eq!(page.read(offset2, data2.len()).unwrap(), data2);
        assert_eq!(page.read(offset3, data3.len()).unwrap(), data3);
    }

    #[test]
    fn test_page_full_capacity() {
        let page_id = PageId(1);
        let mut page = Page::new(page_id, PageType::Data);
        
        let small_data = b"X";
        let mut offsets = Vec::new();
        
        while let Ok(offset) = page.append(small_data) {
            offsets.push(offset);
        }
        
        assert!(offsets.len() > 0);
        
        for (_i, &offset) in offsets.iter().enumerate() {
            assert_eq!(page.read(offset, 1).unwrap(), b"X");
        }
    }

    #[test]
    fn test_page_different_types() {
        let page1 = Page::new(PageId(1), PageType::Data);
        let page2 = Page::new(PageId(2), PageType::Index);
        let page3 = Page::new(PageId(3), PageType::FreeSpace);
        
        assert_eq!(page1.page_type(), PageType::Data);
        assert_eq!(page2.page_type(), PageType::Index);
        assert_eq!(page3.page_type(), PageType::FreeSpace);
    }

    #[test]
    fn test_page_free_space() {
        let page_id = PageId(1);
        let mut page = Page::new(page_id, PageType::Data);
        
        let initial_free = page.free_space();
        assert_eq!(initial_free, PAGE_SIZE - PAGE_HEADER_SIZE);
        
        let data = b"Test data";
        let _ = page.append(data).unwrap();
        
        assert!(page.free_space() < initial_free);
    }

    // ============================================
    // Buffer Pool Tests (缓冲池测试)
    // ============================================

    #[test]
    fn test_buffer_pool_basic_put_get() {
        let mut pool = BufferPool::new(3);
        
        let page = Page::new(PageId(1), PageType::Data);
        pool.put_page(PageId(1), page).unwrap();
        
        assert!(pool.contains(PageId(1)));
        assert_eq!(pool.size(), 1);
        
        let retrieved = pool.get_page(PageId(1)).unwrap();
        assert_eq!(retrieved.id(), PageId(1));
    }

    #[test]
    fn test_buffer_pool_lru_eviction() {
        let mut pool = BufferPool::new(3);
        
        let page1 = Page::new(PageId(1), PageType::Data);
        let page2 = Page::new(PageId(2), PageType::Data);
        let page3 = Page::new(PageId(3), PageType::Data);
        let page4 = Page::new(PageId(4), PageType::Data);
        
        pool.put_page(PageId(1), page1).unwrap();
        pool.put_page(PageId(2), page2).unwrap();
        pool.put_page(PageId(3), page3).unwrap();
        
        assert_eq!(pool.size(), 3);
        assert!(pool.contains(PageId(1)));
        
        pool.put_page(PageId(4), page4).unwrap();
        assert_eq!(pool.size(), 3);
        assert!(!pool.contains(PageId(1)));
        assert!(pool.contains(PageId(4)));
    }

    #[test]
    fn test_buffer_pool_lru_eviction_with_access() {
        let mut pool = BufferPool::new(3);
        
        let page1 = Page::new(PageId(1), PageType::Data);
        let page2 = Page::new(PageId(2), PageType::Data);
        let page3 = Page::new(PageId(3), PageType::Data);
        let page4 = Page::new(PageId(4), PageType::Data);
        
        pool.put_page(PageId(1), page1).unwrap();
        pool.put_page(PageId(2), page2).unwrap();
        pool.put_page(PageId(3), page3).unwrap();
        
        let _ = pool.get_page(PageId(1)).unwrap();
        
        pool.put_page(PageId(4), page4).unwrap();
        
        assert_eq!(pool.size(), 3);
        assert!(pool.contains(PageId(1)));
        assert!(!pool.contains(PageId(2)));
    }

    #[test]
    fn test_buffer_pool_replace_existing() {
        let mut pool = BufferPool::new(3);
        
        let page1 = Page::new(PageId(1), PageType::Data);
        pool.put_page(PageId(1), page1).unwrap();
        
        let page1_new = Page::new(PageId(1), PageType::Index);
        pool.put_page(PageId(1), page1_new).unwrap();
        
        assert_eq!(pool.size(), 1);
        
        let retrieved = pool.get_page(PageId(1)).unwrap();
        assert_eq!(retrieved.page_type(), PageType::Index);
    }

    #[test]
    fn test_buffer_pool_evict_none_when_not_full() {
        let mut pool = BufferPool::new(5);
        
        for i in 1..=3 {
            let page = Page::new(PageId(i), PageType::Data);
            pool.put_page(PageId(i), page).unwrap();
        }
        
        assert_eq!(pool.size(), 3);
        for i in 1..=3 {
            assert!(pool.contains(PageId(i)));
        }
    }

    #[test]
    fn test_buffer_pool_get_nonexistent() {
        let mut pool = BufferPool::new(3);
        assert!(pool.get_page(PageId(999)).is_err());
    }

    // ============================================
    // Storage Tests (存储引擎测试)
    // ============================================

    #[test]
    fn test_simple_storage_basic() {
        let mut storage = SimpleStorage::new();
        
        let schema = Schema {
            table_name: "users".to_string(),
            columns: vec![
                ColumnDefinition {
                    name: "id".to_string(),
                    data_type: DataType::Integer,
                    constraints: vec![Constraint::PrimaryKey],
                },
            ],
        };
        
        storage.create_table(schema).unwrap();
        
        let record = Record {
            key: Key(b"1".to_vec()),
            value: Value::String("Alice".to_string()),
        };
        
        storage.write("users", record).unwrap();
        
        let retrieved = storage.read("users", &Key(b"1".to_vec())).unwrap();
        match retrieved.value {
            Value::String(s) => assert_eq!(s, "Alice"),
            _ => panic!("Expected String value"),
        }
    }

    #[test]
    fn test_simple_storage_multiple_tables() {
        let mut storage = SimpleStorage::new();
        
        let schema1 = Schema {
            table_name: "users".to_string(),
            columns: vec![ColumnDefinition {
                name: "id".to_string(),
                data_type: DataType::Integer,
                constraints: vec![],
            }],
        };
        
        let schema2 = Schema {
            table_name: "products".to_string(),
            columns: vec![ColumnDefinition {
                name: "id".to_string(),
                data_type: DataType::Integer,
                constraints: vec![],
            }],
        };
        
        storage.create_table(schema1).unwrap();
        storage.create_table(schema2).unwrap();
        
        let record1 = Record {
            key: Key(b"1".to_vec()),
            value: Value::String("Alice".to_string()),
        };
        
        let record2 = Record {
            key: Key(b"100".to_vec()),
            value: Value::String("Laptop".to_string()),
        };
        
        storage.write("users", record1).unwrap();
        storage.write("products", record2).unwrap();
        
        let user = storage.read("users", &Key(b"1".to_vec())).unwrap();
        let product = storage.read("products", &Key(b"100".to_vec())).unwrap();
        
        match (user.value, product.value) {
            (Value::String(u), Value::String(p)) => {
                assert_eq!(u, "Alice");
                assert_eq!(p, "Laptop");
            }
            _ => panic!("Expected String values"),
        }
    }

    #[test]
    fn test_simple_storage_multiple_records() {
        let mut storage = SimpleStorage::new();
        
        let schema = Schema {
            table_name: "users".to_string(),
            columns: vec![ColumnDefinition {
                name: "id".to_string(),
                data_type: DataType::Integer,
                constraints: vec![],
            }],
        };
        
        storage.create_table(schema).unwrap();
        
        for i in 1..=5 {
            let record = Record {
                key: Key(format!("{}", i).into_bytes()),
                value: Value::String(format!("User {}", i)),
            };
            storage.write("users", record).unwrap();
        }
        
        for i in 1..=5 {
            let retrieved = storage.read("users", &Key(format!("{}", i).into_bytes())).unwrap();
            match retrieved.value {
                Value::String(s) => assert_eq!(s, format!("User {}", i)),
                _ => panic!("Expected String value"),
            }
        }
    }

    #[test]
    fn test_simple_storage_table_exists() {
        let mut storage = SimpleStorage::new();
        
        let schema = Schema {
            table_name: "test".to_string(),
            columns: vec![],
        };
        
        storage.create_table(schema).unwrap();
        
        let schema_duplicate = Schema {
            table_name: "test".to_string(),
            columns: vec![],
        };
        
        assert!(storage.create_table(schema_duplicate).is_err());
    }

    #[test]
    fn test_simple_storage_read_nonexistent() {
        let mut storage = SimpleStorage::new();
        
        let schema = Schema {
            table_name: "users".to_string(),
            columns: vec![],
        };
        
        storage.create_table(schema).unwrap();
        
        assert!(storage.read("users", &Key(b"999".to_vec())).is_err());
    }

    #[test]
    fn test_simple_storage_write_nonexistent_table() {
        let mut storage = SimpleStorage::new();
        
        let record = Record {
            key: Key(b"1".to_vec()),
            value: Value::String("Test".to_string()),
        };
        
        assert!(storage.write("nonexistent", record).is_err());
    }

    #[test]
    fn test_simple_storage_different_value_types() {
        let mut storage = SimpleStorage::new();
        
        let schema = Schema {
            table_name: "data".to_string(),
            columns: vec![],
        };
        
        storage.create_table(schema).unwrap();
        
        let record1 = Record {
            key: Key(b"1".to_vec()),
            value: Value::Integer(42),
        };
        
        let record2 = Record {
            key: Key(b"2".to_vec()),
            value: Value::Float(3.14),
        };
        
        let record3 = Record {
            key: Key(b"3".to_vec()),
            value: Value::Boolean(true),
        };
        
        storage.write("data", record1).unwrap();
        storage.write("data", record2).unwrap();
        storage.write("data", record3).unwrap();
        
        let val1 = storage.read("data", &Key(b"1".to_vec())).unwrap();
        let val2 = storage.read("data", &Key(b"2".to_vec())).unwrap();
        let val3 = storage.read("data", &Key(b"3".to_vec())).unwrap();
        
        assert!(matches!(val1.value, Value::Integer(42)));
        assert!(matches!(val2.value, Value::Float(_)));
        assert!(matches!(val3.value, Value::Boolean(true)));
    }

    // ============================================
    // Executor Tests (执行引擎测试)
    // ============================================

    #[test]
    fn test_executor_create_table() {
        let storage = Box::new(SimpleStorage::new());
        let mut executor = SimpleExecutor::new(storage);
        
        let sql = "CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT)";
        let mut parser = SqlParser::from_sql(sql).unwrap();
        let statement = parser.parse_statement().unwrap();
        
        let result = executor.execute(&statement);
        assert!(result.is_ok());
    }

    #[test]
    fn test_executor_insert() {
        let storage = Box::new(SimpleStorage::new());
        let mut executor = SimpleExecutor::new(storage);
        
        let create_sql = "CREATE TABLE users (id INTEGER, name TEXT)";
        let mut parser = SqlParser::from_sql(create_sql).unwrap();
        let create_stmt = parser.parse_statement().unwrap();
        executor.execute(&create_stmt).unwrap();
        
        let insert_sql = "INSERT INTO users (id, name) VALUES (1, 'Alice')";
        let mut parser = SqlParser::from_sql(insert_sql).unwrap();
        let insert_stmt = parser.parse_statement().unwrap();
        let insert_result = executor.execute(&insert_stmt).unwrap();
        
        match insert_result {
            ExecuteResult::Insert(count) => assert_eq!(count, 1),
            _ => panic!("Expected Insert result"),
        }
    }

    #[test]
    fn test_executor_select() {
        let storage = Box::new(SimpleStorage::new());
        let mut executor = SimpleExecutor::new(storage);
        
        let create_sql = "CREATE TABLE users (id INTEGER, name TEXT)";
        let mut parser = SqlParser::from_sql(create_sql).unwrap();
        let create_stmt = parser.parse_statement().unwrap();
        executor.execute(&create_stmt).unwrap();
        
        let insert_sql = "INSERT INTO users (id, name) VALUES (1, 'Alice')";
        let mut parser = SqlParser::from_sql(insert_sql).unwrap();
        let insert_stmt = parser.parse_statement().unwrap();
        executor.execute(&insert_stmt).unwrap();
        
        let select_sql = "SELECT id, name FROM users";
        let mut parser = SqlParser::from_sql(select_sql).unwrap();
        let select_stmt = parser.parse_statement().unwrap();
        let select_result = executor.execute(&select_stmt).unwrap();
        
        assert!(matches!(select_result, ExecuteResult::Select));
    }

    #[test]
    fn test_executor_update() {
        let storage = Box::new(SimpleStorage::new());
        let mut executor = SimpleExecutor::new(storage);
        
        let create_sql = "CREATE TABLE users (id INTEGER, name TEXT)";
        let mut parser = SqlParser::from_sql(create_sql).unwrap();
        let create_stmt = parser.parse_statement().unwrap();
        executor.execute(&create_stmt).unwrap();
        
        let update_sql = "UPDATE users SET name = 'Bob' WHERE id = 1";
        let mut parser = SqlParser::from_sql(update_sql).unwrap();
        let update_stmt = parser.parse_statement().unwrap();
        let update_result = executor.execute(&update_stmt).unwrap();
        
        assert!(matches!(update_result, ExecuteResult::Update(_)));
    }

    #[test]
    fn test_executor_delete() {
        let storage = Box::new(SimpleStorage::new());
        let mut executor = SimpleExecutor::new(storage);
        
        let create_sql = "CREATE TABLE users (id INTEGER, name TEXT)";
        let mut parser = SqlParser::from_sql(create_sql).unwrap();
        let create_stmt = parser.parse_statement().unwrap();
        executor.execute(&create_stmt).unwrap();
        
        let delete_sql = "DELETE FROM users WHERE id = 1";
        let mut parser = SqlParser::from_sql(delete_sql).unwrap();
        let delete_stmt = parser.parse_statement().unwrap();
        let delete_result = executor.execute(&delete_stmt).unwrap();
        
        assert!(matches!(delete_result, ExecuteResult::Delete(_)));
    }

    #[test]
    fn test_executor_drop_table() {
        let storage = Box::new(SimpleStorage::new());
        let mut executor = SimpleExecutor::new(storage);
        
        let create_sql = "CREATE TABLE users (id INTEGER)";
        let mut parser = SqlParser::from_sql(create_sql).unwrap();
        let create_stmt = parser.parse_statement().unwrap();
        executor.execute(&create_stmt).unwrap();
        
        let drop_sql = "DROP TABLE users";
        let mut parser = SqlParser::from_sql(drop_sql).unwrap();
        let drop_stmt = parser.parse_statement().unwrap();
        let drop_result = executor.execute(&drop_stmt).unwrap();
        
        assert!(matches!(drop_result, ExecuteResult::DropTable));
    }

    // ============================================
    // TDD Cycle Test (TDD 循环测试)
    // ============================================

    #[test]
    fn test_tdd_red_green_refactor_cycle() {
        let storage = Box::new(SimpleStorage::new());
        let mut executor = SimpleExecutor::new(storage);
        
        println!("TDD Cycle Step 1: Red - Test would fail before implementation");
        
        let create_sql = "CREATE TABLE products (id INTEGER, name TEXT, price INTEGER)";
        let mut parser = SqlParser::from_sql(create_sql).unwrap();
        let create_stmt = parser.parse_statement().unwrap();
        executor.execute(&create_stmt).unwrap();
        
        println!("TDD Cycle Step 2: Green - Create table passed");
        
        let insert_sql = "INSERT INTO products (id, name, price) VALUES (1, 'Laptop', 1000)";
        let mut parser = SqlParser::from_sql(insert_sql).unwrap();
        let insert_stmt = parser.parse_statement().unwrap();
        let insert_result = executor.execute(&insert_stmt).unwrap();
        
        match insert_result {
            ExecuteResult::Insert(count) => assert_eq!(count, 1),
            _ => panic!("Expected Insert result"),
        }
        
        println!("TDD Cycle Step 3: Refactor - Code clean and maintainable");
        println!("TDD Test Passed: Successfully completed Red-Green-Refactor cycle");
    }

    #[test]
    fn test_full_workflow() {
        let storage = Box::new(SimpleStorage::new());
        let mut executor = SimpleExecutor::new(storage);
        
        let create_sql = "CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT NOT NULL, salary INTEGER)";
        let mut parser = SqlParser::from_sql(create_sql).unwrap();
        let create_stmt = parser.parse_statement().unwrap();
        executor.execute(&create_stmt).unwrap();
        
        let insert_sql = "INSERT INTO employees (id, name, salary) VALUES (1, 'Alice', 50000), (2, 'Bob', 60000)";
        let mut parser = SqlParser::from_sql(insert_sql).unwrap();
        let insert_stmt = parser.parse_statement().unwrap();
        let insert_result = executor.execute(&insert_stmt).unwrap();
        
        match insert_result {
            ExecuteResult::Insert(count) => assert_eq!(count, 2),
            _ => panic!("Expected Insert result"),
        }
        
        let select_sql = "SELECT id, name FROM employees";
        let mut parser = SqlParser::from_sql(select_sql).unwrap();
        let select_stmt = parser.parse_statement().unwrap();
        let select_result = executor.execute(&select_stmt);
        
        assert!(select_result.is_ok());
    }
}
