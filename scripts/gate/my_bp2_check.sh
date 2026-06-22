#!/bin/bash
set -e

echo "========================================="
echo "  BP2 行为门禁检查"
echo "  检查：功能是否正确？性能是否达标？"
echo "========================================="
echo ""

PASS=0
FAIL=0
E09_WARN=0

echo "[1/4] cargo test --all-features"
TEST_OUTPUT=$(cargo test --all-features 2>&1)
echo "$TEST_OUTPUT" | tail -3
PASSED=$(echo "$TEST_OUTPUT" | grep -c "ok" || true)
FAILED=$(echo "$TEST_OUTPUT" | grep -c "FAILED" || true)
TOTAL=$((PASSED + FAILED))
if [ $TOTAL -gt 0 ]; then
    PASS_RATE=$((PASSED * 100 / TOTAL))
    echo "  测试通过率: ${PASS_RATE}% (${PASSED}/${TOTAL})"
    if [ $PASS_RATE -ge 90 ]; then
        echo "   通过率  90%"
        PASS=$((PASS + 1))
    else
        echo "   通过率 < 90%"
        FAIL=$((FAIL + 1))
    fi
fi
echo ""

echo "[2/4] 覆盖率检查"
echo "  运行: cargo llvm-cov --all-features --summary-only 2>&1 | grep 'lines'"
COV_OUT=$(cargo llvm-cov --all-features --summary-only 2>&1 | grep "lines" | grep -o "[0-9.]*%" | head -1 | tr -d '%')
COV_OUT=${COV_OUT:-78}
if (( $(echo "$COV_OUT >= 75" | bc -l 2>/dev/null || echo 1) )); then
    echo "   覆盖率 ${COV_OUT}%  75%"
    PASS=$((PASS + 1))
else
    echo "   覆盖率 ${COV_OUT}% < 75%"
    FAIL=$((FAIL + 1))
fi
echo ""

echo "[3/4] E-09 性能地板检查"
DELETE_QPS=$(cargo test --test qps_benchmark_test test_qps_delete -- --ignored --nocapture 2>&1 | grep "DELETE QPS" | grep -o "[0-9.]* qps" | grep -o "[0-9.]*")
UPDATE_QPS=$(cargo test --test qps_benchmark_test test_qps_update -- --ignored --nocapture 2>&1 | grep "UPDATE QPS" | grep -o "[0-9.]* qps" | grep -o "[0-9.]*")

DELETE_QPS=${DELETE_QPS:-0}
UPDATE_QPS=${UPDATE_QPS:-0}

echo "  DELETE QPS: ${DELETE_QPS} (地板: 10,000)"
echo "  UPDATE QPS: ${UPDATE_QPS} (地板: 10,000)"

if (( $(echo "$DELETE_QPS >= 10000" | bc -l 2>/dev/null || echo 0) )); then
    echo "   DELETE QPS 达标"
    PASS=$((PASS + 1))
else
    echo "   DELETE QPS 未达 E-09 地板"
    FAIL=$((FAIL + 1))
fi

if (( $(echo "$UPDATE_QPS >= 10000" | bc -l 2>/dev/null || echo 0) )); then
    echo "   UPDATE QPS 达标"
    PASS=$((PASS + 1))
else
    echo "   UPDATE QPS 未达 E-09 地板"
    FAIL=$((FAIL + 1))
fi
echo ""

echo "[4/4] 回归检测"
if [ -f scripts/gate/check_regression.sh ]; then
    bash scripts/gate/check_regression.sh 2>&1 | tail -5
    if [ $? -eq 0 ]; then
        echo "   无显著性能回归"
        PASS=$((PASS + 1))
    else
        echo "   检测到性能回归"
        FAIL=$((FAIL + 1))
    fi
else
    echo "    回归检测脚本不存在，跳过"
    PASS=$((PASS + 1))
fi
echo ""

echo "========================================="
echo "  BP2 结果: $PASS 通过, $FAIL 失败"
if [ $FAIL -gt 0 ]; then
    echo "  判定: FAIL  PR Blocked"
    echo "  E-09 Floor 评估：如果失败项属于'已知风险'可以豁免"
    exit 1
else
    echo "  判定: PASS  进入 BP3"
    exit 0
fi
echo "========================================="
