#!/usr/bin/env bash
set -euo pipefail

# Подтянуть изменения из SpolzerMod/yamusic-rs между двумя тегами.
# Пример: ./tools/sync_upstream.sh v1.2.2 v1.2.3

if [[ $# -ne 2 ]]; then
  echo "Использование: $0 <старый_тег> <новый_тег>"
  echo "Пример:        $0 v1.2.2 v1.2.3"
  exit 1
fi

FROM_TAG="$1"
TO_TAG="$2"

if ! git remote get-url upstream >/dev/null 2>&1; then
  git remote add upstream https://github.com/SpolzerMod/yamusic-rs.git
fi

echo "==> Загрузка тегов из SpolzerMod/yamusic-rs"
git fetch upstream --tags

echo "==> Применение патча ${FROM_TAG}..${TO_TAG} на crates/, src/, ui/, vendor/"
git diff "${FROM_TAG}..${TO_TAG}" -- crates/ src/ ui/ vendor/ | git apply --3way

echo "==> Готово. Проверь git status, обнови version в Cargo.toml и запусти ./tools/build_dmg.sh (или запушь тег ${TO_TAG} для сборки в GitHub Actions)."
