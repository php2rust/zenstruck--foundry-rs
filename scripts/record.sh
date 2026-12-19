#!/usr/bin/env bash
# Record vectors from real PHP (the oracle) for the Rust tests.
#
#   scripts/record.sh TARGET
#
# Each target runs oracle/recorders/<target>.php in the oracle image
# (oracle/Dockerfile: PHP 8.4.27 with ext-intl and ext-mongodb, which
# mongodb/mongodb needs) and writes its JSON under the crate's
# tests/data/. The recorders load zenstruck/foundry and its
# dependencies from a Composer install of oracle/composer.json, made in
# upstream/oracle-vendor/ with the composer:2 image on first use
# (COMPOSER_PREFER_SOURCE=1 installs from Git where dist archives are not
# reachable; CA_BUNDLE names a CA file for a proxy).
#
# Targets: extension, faker, kernel
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

docker=${DOCKER:-docker}
data=crates/foundry/tests/data
image=foundry-oracle:8.4.27

install() {
    local dir=upstream/oracle-vendor
    [[ -f $dir/vendor/autoload.php ]] && return 0
    mkdir -p "$dir"
    cp oracle/composer.json "$dir/composer.json"
    local ca=() prefer=()
    [[ -f ${CA_BUNDLE:-} ]] && ca=(-v "$CA_BUNDLE:/ca.crt:ro" -e SSL_CERT_FILE=/ca.crt -e GIT_SSL_CAINFO=/ca.crt -e COMPOSER_CAFILE=/ca.crt)
    [[ -n ${COMPOSER_PREFER_SOURCE:-} ]] && prefer=(--prefer-source)
    $docker run --rm --network host -v "$root/$dir:/app" "${ca[@]}" -e HTTPS_PROXY -e https_proxy \
        -w /app composer:2 install "${prefer[@]}" --no-interaction --no-dev --ignore-platform-reqs >&2
}

oracle() { # recorder
    $docker build --quiet --tag "$image" oracle >&2
    $docker run --rm --name oracle-foundry-recorder -v "$root:/work:ro" -v "$root/upstream/oracle-vendor:/oracle:ro" \
        -w /work "$image" -d memory_limit=2G "$@"
}

record() { # target output
    local tmp
    tmp=$(mktemp)
    oracle "oracle/recorders/$1.php" > "$tmp"
    mkdir -p "$data"
    mv "$tmp" "$data/$2"
    echo "wrote $data/$2" >&2
}

target=${1:?usage: scripts/record.sh TARGET}
install
case "$target" in
    extension) record extension extension.json ;;
    kernel) record kernel kernel.json ;;
    faker) data=crates/faker/tests/data record faker faker.json ;;
    *) echo "unknown target: $target" >&2; exit 2 ;;
esac
