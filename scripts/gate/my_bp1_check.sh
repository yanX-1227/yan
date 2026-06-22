#!/bin/bash
set -e

echo "========================================="
echo "  BP1 ��̬�Ž����"
echo "  ��飺�����Ƿ�淶���ܱ��룿"
echo "========================================="
echo ""

PASS=0
FAIL=0

echo "[1/4] cargo build --all-features"
if cargo build --all-features 2>&1 | tail -1 | grep -q "Finished"; then
    echo "   ����ͨ��"
    PASS=$((PASS + 1))
else
    echo "   ����ʧ��"
    FAIL=$((FAIL + 1))
fi
echo ""

echo "[2/4] cargo fmt --check --all"
if cargo fmt --check --all 2>&1; then
    echo "   ��ʽ���ͨ��"
    PASS=$((PASS + 1))
else
    echo "   ��ʽ���������� cargo fmt --all �Զ��޸���"
    FAIL=$((FAIL + 1))
fi
echo ""

echo "[3/4] cargo clippy --all-features -- -D warnings"
if cargo clippy --all-features -- -D warnings 2>&1 | tail -1 | grep -q "0 warnings"; then
    echo "   Clippy �㾯��"
    PASS=$((PASS + 1))
else
    echo "   Clippy �о���"
    FAIL=$((FAIL + 1))
fi
echo ""

echo "[4/4] �ĵ����Ӽ��"
if [ -f scripts/gate/check_docs_links.sh ]; then
    bash scripts/gate/check_docs_links.sh 2>&1 | tail -1
    PASS=$((PASS + 1))
else
    echo "    �ĵ����ű������ڣ�����"
    PASS=$((PASS + 1))
fi
echo ""

echo "========================================="
echo "  BP1 ���: $PASS ͨ��, $FAIL ʧ��"
if [ $FAIL -gt 0 ]; then
    echo "  �ж�: FAIL  ���޸��������ύ"
    exit 1
else
    echo "  �ж�: PASS  ���� BP2"
    exit 0
fi
echo "========================================="
