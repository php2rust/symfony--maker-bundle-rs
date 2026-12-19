#!/usr/bin/env bash
# Record vectors from real PHP (the oracle) for the Rust tests.
#
#   scripts/record.sh TARGET
#
# Each target runs oracle/recorders/<target>.php in the oracle image
# (oracle/Dockerfile: PHP 8.4.27) and writes its JSON under
# crates/maker-bundle/tests/data/. The recorders load symfony/maker-bundle
# and its dependencies from a Composer install of oracle/composer.json, made
# in upstream/oracle-vendor/ with the composer:2 image on first use.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
export MSYS_NO_PATHCONV=1

docker=${DOCKER:-docker}
data=crates/maker-bundle/tests/data
vendor=upstream/oracle-vendor
image=php2rust-maker-bundle-oracle:8.4.27

install() {
    [[ -f $vendor/vendor/autoload.php ]] && return 0
    mkdir -p "$vendor"
    cp oracle/composer.json "$vendor/composer.json"
    $docker run --rm --name oracle-maker-bundle-install -v "$root/$vendor:/app" -w /app composer:2 \
        install --no-interaction --no-dev --ignore-platform-reqs >&2
}

target=${1:?usage: scripts/record.sh TARGET}
[[ -f oracle/recorders/$target.php ]] || { echo "no recorder oracle/recorders/$target.php" >&2; exit 2; }
install
$docker build -q -t "$image" oracle >/dev/null

tmp=$(mktemp)
$docker run --rm --name "oracle-maker-bundle-$target" \
    -v "$root:/work:ro" -v "$root/$vendor:/oracle:ro" "$image" \
    "oracle/recorders/$target.php" > "$tmp"
python -c 'import json,sys; json.load(open(sys.argv[1], encoding="utf-8"))' "$tmp"
mkdir -p "$data"
mv "$tmp" "$data/$target.json"
echo "wrote $data/$target.json" >&2
