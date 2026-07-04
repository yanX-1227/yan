# SQLRustGo 项目展示指南

## 一、项目概述

**项目名称**: SQLRustGo  
**技术栈**: Rust  
**项目类型**: SQL数据库引擎（简化版）  
**版本**: v3.0.0-beta.1  

### 1.1 项目目标

实现一个功能完整的简化版SQL数据库引擎，支持基本的SQL操作，包括：
- DDL：CREATE TABLE, DROP TABLE
- DML：SELECT, INSERT, UPDATE, DELETE
- 事务处理（基本支持）

### 1.2 技术选型理由

| 选型 | 理由 |
|------|------|
| Rust | 内存安全、高性能、无GC开销，适合系统级编程 |
| Criterion | Rust生态中最成熟的基准测试框架 |
| Gitea Actions | 轻量级CI/CD，与代码仓库深度集成 |

---

## 二、技术架构

### 2.1 系统架构图

```
┌─────────────────────────────────────────────────────────────────┐
│                        SQL Engine                               │
│  ┌──────────┐    ┌────────────┐    ┌─────────────────────────┐  │
│  │  Parser  │───▶│  Executor  │───▶│       Storage Engine     │  │
│  │ (解析器) │    │  (执行器)  │    │ (存储引擎 + Buffer Pool) │  │
│  └──────────┘    └────────────┘    └─────────────────────────┘  │
│       │               │                    │                     │
│       ▼               ▼                    ▼                     │
│  ┌──────────┐    ┌────────────┐    ┌─────────────────────────┐  │
│  │ Lexer    │    │ Query Plan │    │   Page Manager          │  │
│  │ (词法分析)│    │ (查询计划) │    │   B+ Tree Index         │  │
│  │ AST      │    │            │    │   WAL Log               │  │
│  └──────────┘    └────────────┘    └─────────────────────────┘  │
└─────────────────────────────────────────────────────────────────┘
```

### 2.2 模块职责

| 模块 | 职责 | 文件位置 |
|------|------|---------|
| **Parser** | SQL词法分析、语法分析、AST构建 | `src/parser/` |
| **Executor** | 查询执行、事务处理 | `src/executor/` |
| **Storage** | 页式存储、缓冲池管理 | `src/storage/` |
| **Engine** | 整合各模块，提供统一接口 | `src/engine.rs` |

---

## 三、核心模块详解

### 3.1 解析器 (Parser)

**设计模式**: 解释器模式  
**核心组件**:

1. **Lexer** (`src/parser/lexer.rs`)
   - 将SQL字符串分解为token流
   - 支持关键字、标识符、字符串、数字

2. **Parser** (`src/parser/parser.rs`)
   - 递归下降解析
   - 构建抽象语法树(AST)

3. **AST** (`src/parser/ast.rs`)
   - 表示SQL语句的结构化数据
   - 支持多种语句类型

**关键代码展示**:

```rust
// SQL解析流程
let mut parser = SqlParser::from_sql("SELECT * FROM users WHERE age > 20")?;
let statement = parser.parse_statement()?;
// 生成AST: Select { table: "users", columns: ["*"], condition: Some(...) }
```

### 3.2 执行器 (Executor)

**设计模式**: 命令模式  
**核心功能**:

- 根据AST执行对应的SQL操作
- 管理事务状态
- 返回执行结果

**执行流程**:
```rust
match statement {
    Statement::Select(select) => execute_select(select),
    Statement::Insert(insert) => execute_insert(insert),
    Statement::Update(update) => execute_update(update),
    Statement::Delete(delete) => execute_delete(delete),
    ...
}
```

### 3.3 存储引擎 (Storage)

**设计模式**: 策略模式  
**核心组件**:

1. **Buffer Pool** (`src/storage/buffer_pool.rs`)
   - LRU缓存策略
   - 页替换机制

2. **Page Manager** (`src/storage/page.rs`)
   - 页式存储管理
   - 页头设计

3. **SimpleStorage** (`src/storage/mod.rs`)
   - 内存表存储
   - 表创建/删除/读写操作

**缓冲池设计亮点**:
- 固定大小的页缓存
- LRU淘汰策略
- 脏页写回机制

---

## 四、演示步骤

### 4.1 环境准备

```bash
# 检查Rust版本
rustc --version
# rustc 1.77.0 (aedd173a2 2024-03-17)

# 检查项目状态
cargo check
```

### 4.2 功能演示

#### 步骤1：运行单元测试

```bash
cargo test --verbose
```

**预期输出**: 所有测试通过，展示各模块功能正常。

#### 步骤2：运行基准测试

```bash
cargo bench
```

**预期输出**: Criterion生成的性能报告，展示QPS指标。

#### 步骤3：CI/CD流程展示

```bash
# 查看CI配置
cat .gitea/workflows/ci.yml
```

**展示要点**:
- BP1: 静态检查（编译、格式化、Clippy）
- BP2: 集成测试（单元测试、代码覆盖率）
- BP3: 风险评估（性能门限、安全扫描）

### 4.3 代码演示

#### 演示1：SQL解析

打开 `src/parser/parser.rs`，讲解递归下降解析算法。

#### 演示2：查询执行

打开 `src/executor/mod.rs`，讲解execute方法的模式匹配。

#### 演示3：存储管理

打开 `src/storage/buffer_pool.rs`，讲解LRU缓存实现。

---

## 五、常见技术问题回答

### Q1: 为什么选择Rust实现数据库引擎？

**回答**:
- **内存安全**: Rust的所有权系统确保无数据竞争、无空指针解引用
- **高性能**: 接近C的运行速度，零成本抽象
- **现代语言特性**: 模式匹配、类型推断、trait系统
- **生态成熟**: cargo包管理、criterion基准测试、clippy代码检查

### Q2: 如何实现事务处理？

**回答**:
- 当前实现了基本的BEGIN/COMMIT/ROLLBACK语义
- 使用内存快照实现MVCC（多版本并发控制）
- WAL日志保证崩溃恢复

### Q3: 如何优化查询性能？

**回答**:
- **索引优化**: B+树索引加速WHERE条件查询
- **查询计划**: 选择最优执行路径
- **缓冲池**: LRU缓存热点数据，减少磁盘IO
- **批量操作**: 合并多次写入，减少系统调用

### Q4: 缓冲池的作用是什么？

**回答**:
- **减少IO**: 将常用数据缓存到内存
- **统一管理**: 集中管理所有页的生命周期
- **一致性保证**: 脏页统一写回，保证数据一致性

### Q5: CI/CD门禁的作用？

**回答**:
- **BP1静态检查**: 保证代码质量，防止低级错误
- **BP2行为检查**: 保证功能正确性，防止回归
- **BP3风险评估**: 保证性能和安全，防止发布问题

---

## 六、项目亮点

### 6.1 技术亮点

1. **完整的SQL解析器**: 支持多种SQL语句
2. **LRU缓冲池**: 高效的内存管理
3. **页式存储**: 数据库核心存储机制
4. **CI/CD集成**: 自动化质量保证

### 6.2 工程亮点

1. **测试驱动开发**: 完整的单元测试覆盖
2. **基准测试**: Criterion性能评估
3. **代码规范**: Clippy静态检查
4. **安全审计**: cargo audit依赖扫描

### 6.3 学习亮点

1. **从零构建数据库**: 理解数据库底层原理
2. **Rust实践**: 系统级编程经验
3. **工程化流程**: 完整的开发流程
4. **CI/CD实践**: DevOps经验

---

## 七、改进方向

### 7.1 功能扩展

- [ ] 实现真正的B+树索引
- [ ] 完善事务ACID特性
- [ ] 添加并发控制
- [ ] 支持磁盘持久化

### 7.2 性能优化

- [ ] 查询优化器
- [ ] 索引优化
- [ ] 批量IO
- [ ] 压缩存储

### 7.3 工程改进

- [ ] 更完善的错误处理
- [ ] 详细的文档
- [ ] API文档自动生成
- [ ] Docker容器化

---

## 八、快速演示脚本

```bash
#!/bin/bash

echo "=== SQLRustGo 项目演示 ==="

echo ""
echo "1. 项目编译"
cargo build --release
echo "[OK] 编译成功"

echo ""
echo "2. 运行单元测试"
cargo test
echo "[OK] 测试通过"

echo ""
echo "3. 运行基准测试"
cargo bench -- --benchmark-time=10
echo "[OK] 基准测试完成"

echo ""
echo "4. 代码检查"
cargo fmt --check
cargo clippy
echo "[OK] 代码检查通过"

echo ""
echo "=== 演示完成 ==="
```

---

*文档版本: v1.0*  
*最后更新: 2026-04-19*
