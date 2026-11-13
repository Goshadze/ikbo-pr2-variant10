#!/usr/bin/env bash
# Собирает проект и визуализирует граф тестового репозитория офлайн.
set -euo pipefail
cd "$(dirname "$0")"

cargo build --release --locked
mkdir -p output

./target/release/depgraph \
    --package A \
    --repo tests/fixtures/diamond.txt \
    --test-mode file \
    --filter C \
    --ascii-tree on \
    --output output/graph.png
