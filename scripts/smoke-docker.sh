#!/usr/bin/env bash
# Run the post-release install smoke tests for the Linux channels in Docker:
# GitHub Release (install.sh), crates.io (cargo), PyPI (pip), npm, and Hex (mix).
#
#   ./scripts/smoke-docker.sh                      # version from Cargo.toml
#   ./scripts/smoke-docker.sh --version 0.3.3
#   ./scripts/smoke-docker.sh --channels cargo,pip
#   ./scripts/smoke-docker.sh --no-cache
#
# Homebrew (macOS) and Scoop (Windows) are not Linux channels; run them on
# their own machines with: ./scripts/post-release.sh --smoke --channels brew
# or --channels scoop.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
IMAGE="${ORATOS_SMOKE_IMAGE:-oratos-smoke}"
CHANNELS="release,cargo,pip,npm,hex"
version=""
build_args=()

usage() {
  cat <<'EOF'
Usage: scripts/smoke-docker.sh [--version VERSION] [--channels LIST] [--no-cache]

Builds docker/smoke/Dockerfile and runs scripts/post-release.sh --smoke inside it.
Channels default to: release,cargo,pip,npm,hex
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --version) version="${2:?--version needs a value}"; shift 2 ;;
    --channels) CHANNELS="${2:?--channels needs a value}"; shift 2 ;;
    --no-cache) build_args+=(--no-cache); shift ;;
    -h|--help) usage; exit 0 ;;
    *) echo "error: unknown argument: $1" >&2; usage >&2; exit 2 ;;
  esac
done

if [[ -z "$version" ]]; then
  version="$(awk -F'"' '/^version = / { print $2; exit }' "${ROOT}/Cargo.toml")"
fi
version="${version#v}"

if ! docker info >/dev/null 2>&1; then
  echo "error: the Docker daemon is not running; start Docker Desktop and retry" >&2
  exit 1
fi

echo "building ${IMAGE}:${version}"
docker build ${build_args[@]+"${build_args[@]}"} -f "${ROOT}/docker/smoke/Dockerfile" \
  -t "${IMAGE}:${version}" "${ROOT}/docker/smoke"

echo "running Linux channels (${CHANNELS}) for oratos ${version}"
docker run --rm \
  -v "${ROOT}:/src:ro" \
  -e ORATOS_ROOT=/src \
  -e SMOKE_RETRIES="${SMOKE_RETRIES:-30}" \
  -e SMOKE_WAIT="${SMOKE_WAIT:-20}" \
  "${IMAGE}:${version}" \
  --smoke --smoke-require --channels "${CHANNELS}" --version "${version}"
