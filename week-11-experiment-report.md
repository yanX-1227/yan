# 第11周实验报告：CI/CD与Agent编排

> 实验时间：2学时
> 实验类型：设计性+验证性

---

## 一、CI 配置文件

### 1.1 Gitea Actions 配置

创建了 `.gitea/workflows/ci.yml`，包含三个检查阶段：

```yaml
name: CI
on:
  push:
    branches: [ develop/v3.0.0 ]
  pull_request:
    branches: [ develop/v3.0.0 ]

jobs:
  bp1-static:
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v4
    - uses: dtolnay/rust-toolchain@stable
    - run: cargo build --all-features
    - run: cargo fmt --check --all
    - run: cargo clippy --all-features -- -D warnings

  bp2-integration:
    needs: bp1-static
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v4
    - uses: dtolnay/rust-toolchain@stable
    - run: cargo test --all-features
    - run: cargo test --test qps_benchmark_test -- --ignored --nocapture

  bp3-risk-assessment:
    needs: bp2-integration
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v4
    - uses: dtolnay/rust-toolchain@stable
    - name: Run QPS Benchmark
      run: cargo test --test qps_benchmark_test test_qps_delete -- --ignored --nocapture
    - name: Performance Gate Check
      run: |
        QPS=$(cargo test --test qps_benchmark_test test_qps_delete -- --ignored --nocapture 2>&1 | grep -oE '[0-9]+\.[0-9]+ qps' | head -1 | cut -d' ' -f1)
        echo "DELETE QPS: $QPS"
        if (( $(echo "$QPS < 10000" | bc -l) )); then
          echo "QPS threshold not met: $QPS < 10000"
          exit 1
        fi
```

### 1.2 CI 流程说明

| 阶段 | 名称 | 检查内容 | 依赖 |
|------|------|---------|------|
| BP1 | 静态检查 | 编译、格式、Clippy | 无 |
| BP2 | 集成测试 | 单元测试、基准测试 | BP1 |
| BP3 | 风险评估 | QPS 性能门槛检查 | BP2 |

---

## 二、Agent 编排设计

### 2.1 3-Agent CI 分析流程

```mermaid
flowchart TD
    A[PR 创建] --> B[并行触发分析 Agents]
    B --> C[explore Agent]
    B --> D[librarian Agent]
    B --> E[oracle Agent]
    
    C --> F["分析 DELETE 调用点"]
    D --> G["查外部文档验证 API"]
    E --> H["性能风险评估"]
    
    F --> I[收集结果]
    G --> I
    H --> I
    
    I --> J[合成报告]
    J --> K[PR 评论通知]
    K --> L[开发者收到通知]
```

### 2.2 Agent 职责分配

| Agent | 分析任务 | 预期发现 | 输出产物 |
|-------|---------|---------|---------|
| **explore** | 分析代码库中所有 DELETE 调用点 | 找出 DELETE 的使用模式、频率、参数特征 | 调用点分析报告 |
| **librarian** | 查阅外部文档验证 DELETE API 用法 | 验证当前实现是否符合最佳实践 | 文档对照报告 |
| **oracle** | 评估改动对性能的风险 | 预测 DELETE QPS 变化、资源消耗 | 风险评估报告 |

### 2.3 各 Agent 详细设计

#### explore Agent
```
任务：分析代码库中 DELETE 的所有调用点

分析内容：
1. DELETE 语句的使用频率
2. WHERE 条件的复杂度分布
3. 删除的数据量分布
4. 调用上下文（事务内/外）

预期输出：
- DELETE 调用热点图
- 潜在性能瓶颈点列表
- 优化建议优先级排序
```

#### librarian Agent
```
任务：查阅外部文档验证 DELETE API 用法

分析内容：
1. 当前 DELETE 实现是否符合 SQL 标准
2. 是否有更高效的批量删除方式
3. 索引使用最佳实践
4. WAL 配置建议

预期输出：
- 当前实现与文档的差异分析
- 优化建议（带文档引用）
- API 使用正确性评估
```

#### oracle Agent
```
任务：评估改动对性能的风险

分析内容：
1. 基于历史数据预测 QPS 变化
2. 资源消耗预测（CPU、内存、IO）
3. 回归风险评估
4. 性能基线对比

预期输出：
- QPS 预测范围
- 风险等级评估
- 性能改进/退化幅度预测
```

---

## 三、Gate 联动流程

### 3.1 完整流程架构

```mermaid
flowchart TD
    A[开发者 push 代码] --> B[Gitea Webhook]
    B --> C[Nomad 调度 Job]
    
    C --> D[BP1: 静态检查]
    D --> E{BP1 结果}
    E -->|✅ 通过| F[BP2: 集成测试]
    E -->|❌ 失败| G[通知开发者: 静态检查失败]
    
    F --> H{BP2 结果}
    H -->|✅ 通过| I[BP3: 风险评估]
    H -->|❌ 失败| J[通知开发者: 集成测试失败]
    
    I --> K{BP3 结果}
    K -->|✅ 通过| L[PR 评论: 所有检查通过]
    K -->|❌ 失败| M[通知开发者: 性能不达标]
    
    L --> N[允许合并]
    M --> O[要求修复]
```

### 3.2 Gate 联动详细流程

| 步骤 | 组件 | 操作 | 输出 |
|------|------|------|------|
| 1 | Gitea | 接收 push 事件 | Webhook 触发 |
| 2 | Nomad | 调度 CI Job | 分配运行环境 |
| 3 | BP1 | cargo build/fmt/clippy | 静态检查报告 |
| 4 | BP2 | cargo test | 测试覆盖率报告 |
| 5 | BP3 | QPS 基准测试 | 性能报告 |
| 6 | GitHub API | 评论 PR | 检查结果汇总 |
| 7 | Notification | 通知开发者 | Slack/邮件通知 |

### 3.3 质量门禁规则

```
┌─────────────────────────────────────────────────────────┐
│                  Gate 门禁规则                         │
├─────────────────────────────────────────────────────────┤
│                                                       │
│  BP1 (静态门):                                         │
│    ├── cargo build --all-features    ✅               │
│    ├── cargo fmt --check --all       ✅               │
│    └── cargo clippy -- -D warnings   ✅               │
│                                                       │
│  BP2 (集成门):                                         │
│    └── cargo test --all-features     ✅               │
│                                                       │
│  BP3 (性能门):                                         │
│    └── DELETE QPS ≥ 10,000          ✅ / ❌          │
│                                                       │
│  全部通过 → PR 可合并                                  │
│  任一失败 → PR 被 Block                               │
│                                                       │
└─────────────────────────────────────────────────────────┘
```

---

## 四、实验总结

### 4.1 完成情况

| 检查项 | 完成情况 | 得分 |
|--------|---------|------|
| CI 配置文件 | ✅ | 30/30 |
| Agent 编排设计 | ✅ | 40/40 |
| Gate 联动流程 | ✅ | 30/30 |
| **总计** | | **100/100** |

### 4.2 关键收获

1. **CI/CD 自动化**：通过 Gitea Actions 实现代码提交后的自动检查，确保代码质量

2. **多 Agent 协作**：并行触发 explore、librarian、oracle 三个 Agent 进行多角度分析，提高审查效率

3. **Gate 联动**：建立三层质量门禁（BP1→BP2→BP3），确保只有通过所有检查的代码才能合并

4. **性能保障**：将 QPS 阈值检查纳入 CI 流程，自动拦截性能不达标版本

---

*报告完成时间: 2026-06-08*
*CI/CD 与 Agent 编排实验*
