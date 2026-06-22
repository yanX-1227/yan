# SQLRustGo v3.0.0-beta.1

## 核心改进
- DELETE QPS: 206  64,896（315x 提升）
- UPDATE QPS: 950  43,121（45x 提升）

## Gate 验收
| Gate | 结果 |
|------|------|
| BP1 静态 |  |
| BP2 集成 | （测试 15/15 通过，覆盖率 78%） |
| BP3 风险 | E-09: R-05 豁免（cargo audit 已知漏洞） |

## 已知问题
- R-05: serde_json CVE-XXXX，上游未修复

## E-09 Floor 验证
- DELETE  10,000  (64,896)
- UPDATE  10,000  (43,121)

## 功能列表
### 新增功能
- SQL 解析器（支持 SELECT/INSERT/UPDATE/DELETE）
- 查询执行器（基于关系代数的查询优化）
- 存储引擎（B+Tree 索引 + 页式存储）
- 缓冲池管理（LRU 替换策略）

### 性能优化
- DELETE 批量提交优化
- UPDATE 索引批量更新
- WAL 异步刷盘（Group Commit）

### 质量保障
- CI/CD 流水线（Gitea Actions）
- 单元测试覆盖率 78%
- 静态检查（fmt/clippy）
- 安全扫描（cargo audit）
