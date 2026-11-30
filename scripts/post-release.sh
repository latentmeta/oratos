#!/usr/bin/env bash
# After a GitHub Release exists, fill Homebrew/Scoop checksums from SHA256SUMS,
# publish those files to the tap and bucket repos, and smoke-test install channels.
#
#   ./scripts/post-release.sh --version 0.3.3
#   ./scripts/post-release.sh --version 0.3.3 --checksums --commit --push-to main
#   ./scripts/post-release.sh --dry-run --version 0.3.3
#
# Checksums and tap pushes run only when you pass the matching flag, or when
# you pass no step flags (then checksums, tap publish, and smoke all run).
# Committing and pushing this repository always requires --commit / --push-to.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [[ -n "${ORATOS_ROOT:-}" ]]; then
  ROOT="$ORATOS_ROOT"
fi

REPO="${ORATOS_REPO:-latentmeta/oratos}"
HOMEBREW_TAP_REPO="${HOMEBREW_TAP_REPO:-latentmeta/homebrew-tap}"
SCOOP_BUCKET_REPO="${SCOOP_BUCKET_REPO:-latentmeta/scoop-bucket}"
FORMULA="${ROOT}/packaging/homebrew/oratos.rb"
SCOOP="${ROOT}/packaging/scoop/oratos.json"

do_checksums=0
do_publish=0
do_smoke=0
do_commit=0
smoke_require=0
dry_run=0
version=""
sums_file=""
push_to=""
channels=""

usage() {
  cat <<'EOF'
Usage: scripts/post-release.sh [options]

Fill checksums from the GitHub Release SHA256SUMS, publish the Homebrew
formula and Scoop manifest, and smoke-test install channels.

Options:
  --version VERSION     Release version, with or without a leading v.
                        Default: version in the workspace Cargo.toml.
  --sums-file PATH      Use this SHA256SUMS file instead of downloading it.
  --checksums           Update packaging/homebrew/oratos.rb and packaging/scoop/oratos.json.
  --publish-taps        Push those files to the Homebrew tap and Scoop bucket.
  --smoke               Smoke-test install channels on this machine.
  --channels LIST       Comma-separated subset: release,cargo,pip,npm,hex,brew,scoop.
                        Default: every channel whose tool is installed.
  --smoke-require       Fail if a requested channel's tool is missing.
  --commit              Commit the checksum files in this repo. Does not push.
  --push-to REF         Push that commit to origin REF (for example main).
                        If the push is rejected, open a pull request from
                        release/checksums-v<version>.
  --dry-run             Print what would change. Do not write, publish, or install.
  -h, --help            Show this help.

With no step flags, --checksums --publish-taps and --smoke all run.
--commit and --push-to are never implied.

Environment:
  ORATOS_REPO, HOMEBREW_TAP_REPO, SCOOP_BUCKET_REPO
  PACKAGING_TOKEN   Token with contents write on the tap and bucket repos.
                    Falls back to gh's existing credentials when unset.
  SMOKE_RETRIES     Attempts while waiting for a registry (default 15).
  SMOKE_WAIT        Seconds between those attempts (default 20).
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --version)
      version="${2:?--version needs a value}"
      shift 2
      ;;
    --sums-file)
      sums_file="${2:?--sums-file needs a path}"
      shift 2
      ;;
    --checksums) do_checksums=1; shift ;;
    --publish-taps) do_publish=1; shift ;;
    --smoke) do_smoke=1; shift ;;
    --channels)
      channels="${2:?--channels needs a comma-separated list}"
      shift 2
      ;;
    --smoke-require) smoke_require=1; shift ;;
    --commit) do_commit=1; shift ;;
    --push-to)
      push_to="${2:?--push-to needs a ref}"
      shift 2
      ;;
    --dry-run) dry_run=1; shift ;;
    -h|--help) usage; exit 0 ;;
    *)
      echo "error: unknown argument: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

if (( do_checksums + do_publish + do_smoke == 0 )); then
  do_checksums=1
  do_publish=1
  do_smoke=1
fi

if [[ -z "$version" ]]; then
  version="$(awk -F'"' '/^version = / { print $2; exit }' "${ROOT}/Cargo.toml")"
fi
version="${version#v}"
if [[ -z "$version" ]]; then
  echo "error: could not determine the version" >&2
  exit 1
fi

if python3 --version >/dev/null 2>&1; then
  PYTHON="python3"
elif /usr/bin/python3 --version >/dev/null 2>&1; then
  PYTHON="/usr/bin/python3"
else
  echo "error: python3 is required" >&2
  exit 1
fi

echo "oratos ${version}"

retry() {
  local attempt=1
  local max="${SMOKE_RETRIES:-15}"
  local delay="${SMOKE_WAIT:-20}"
  while true; do
    if "$@"; then
      return 0
    fi
    if (( attempt >= max )); then
      echo "error: failed after ${max} attempts: $*" >&2
      return 1
    fi
    echo "waiting for registry (${attempt}/${max}): $*" >&2
    sleep "$delay"
    attempt=$((attempt + 1))
  done
}

require_tool() {
  local name="$1"
  if command -v "$name" >/dev/null 2>&1; then
    return 0
  fi
  if (( smoke_require )); then
    echo "error: ${name} is required for this smoke channel" >&2
    exit 1
  fi
  echo "skip: ${name} is not installed"
  return 1
}

expect_version() {
  local bin="$1"
  local out
  out="$("$bin" --version 2>&1)" || true
  printf '%s\n' "$out"
  [[ "$out" == *"${version}"* ]]
}

download_sums() {
  local dest="$1"
  if [[ -n "$sums_file" ]]; then
    cp "$sums_file" "$dest"
    return 0
  fi
  local url="https://github.com/${REPO}/releases/download/v${version}/SHA256SUMS"
  echo "fetch ${url}"
  if (( dry_run )); then
    : >"$dest"
    return 0
  fi
  curl -fsSL "$url" -o "$dest"
}

apply_checksums() {
  local sums="$1"
  "$PYTHON" - "$sums" "$FORMULA" "$SCOOP" "$version" "$dry_run" <<'PY'
import json, re, sys
from pathlib import Path

sums_path, formula_path, scoop_path, version, dry = sys.argv[1:]
dry = dry == "1"
text = Path(sums_path).read_text()
wanted = {
    f"oratos-v{version}-macos-aarch64.tar.gz": None,
    f"oratos-v{version}-macos-x86_64.tar.gz": None,
    f"oratos-v{version}-linux-aarch64.tar.gz": None,
    f"oratos-v{version}-linux-x86_64.tar.gz": None,
    f"oratos-v{version}-windows-x86_64.zip": None,
}
if dry and not text.strip():
    for name in wanted:
        print(f"dry-run: would read {name} from SHA256SUMS")
    sys.exit(0)

for line in text.splitlines():
    line = line.strip()
    if not line or line.startswith("#"):
        continue
    parts = line.split()
    if len(parts) < 2:
        continue
    digest, name = parts[0], parts[-1].lstrip("*")
    if name in wanted:
        if not re.fullmatch(r"[0-9a-fA-F]{64}", digest):
            sys.exit(f"error: bad digest for {name}: {digest}")
        wanted[name] = digest.lower()

missing = [name for name, digest in wanted.items() if digest is None]
if missing:
    sys.exit("error: SHA256SUMS is missing:\n  " + "\n  ".join(missing))

formula = Path(formula_path).read_text()
formula2, n = re.subn(
    r'^(  version ")[^"]+(")',
    rf"\g<1>{version}\2",
    formula,
    count=1,
    flags=re.M,
)
if n != 1:
    sys.exit("error: Homebrew formula has no version line")

lines = formula2.splitlines(keepends=True)
out = []
i = 0
seen = set()
while i < len(lines):
    line = lines[i]
    out.append(line)
    match = re.search(r"oratos-v#\{version\}-([A-Za-z0-9_-]+)\.tar\.gz", line)
    if match and "url " in line:
        asset = f"oratos-v{version}-{match.group(1)}.tar.gz"
        digest = wanted[asset]
        indent = re.match(r"[ \t]*", line).group(0)
        if i + 1 < len(lines) and re.match(r'[ \t]*#?[ \t]*sha256[ \t]+"', lines[i + 1]):
            i += 1
        out.append(f'{indent}sha256 "{digest}"\n')
        seen.add(asset)
    i += 1

expected = {name for name in wanted if name.endswith(".tar.gz")}
if seen != expected:
    missing = sorted(expected - seen)
    sys.exit("error: Homebrew formula is missing a url for:\n  " + "\n  ".join(missing))

scoop = json.loads(Path(scoop_path).read_text())
win = f"oratos-v{version}-windows-x86_64.zip"
scoop["version"] = version
scoop["architecture"]["64bit"]["url"] = (
    f"https://github.com/latentmeta/oratos/releases/download/v{version}/{win}"
)
scoop["architecture"]["64bit"]["hash"] = wanted[win]
scoop_text = json.dumps(scoop, indent=2) + "\n"

print("homebrew:")
for name in sorted(seen):
    print(f"  {name}  {wanted[name]}")
print(f"scoop: {win}  {wanted[win]}")

if dry:
    print("dry-run: packaging files not written")
else:
    Path(formula_path).write_text("".join(out))
    Path(scoop_path).write_text(scoop_text)
PY
}

commit_checksums() {
  if (( dry_run )); then
    echo "dry-run: would commit ${FORMULA#"$ROOT"/} and ${SCOOP#"$ROOT"/}"
    return 0
  fi
  git -C "$ROOT" add -- packaging/homebrew/oratos.rb packaging/scoop/oratos.json
  if git -C "$ROOT" diff --cached --quiet; then
    echo "checksums already committed"
  else
    local name email
    name="${GIT_AUTHOR_NAME:-$(git -C "$ROOT" config user.name || true)}"
    email="${GIT_AUTHOR_EMAIL:-$(git -C "$ROOT" config user.email || true)}"
    if [[ -z "$name" || -z "$email" ]]; then
      echo "error: git user.name and user.email are required to commit" >&2
      exit 1
    fi
    git -C "$ROOT" -c "user.name=${name}" -c "user.email=${email}" commit -m "Fill Homebrew and Scoop checksums for v${version}."
  fi
  if [[ -n "$push_to" ]]; then
    if git -C "$ROOT" push origin "HEAD:${push_to}"; then
      echo "pushed checksums to ${push_to}"
      return 0
    fi
    local branch="release/checksums-v${version}"
    echo "push to ${push_to} was rejected; opening ${branch}"
    git -C "$ROOT" branch -f "$branch" HEAD
    git -C "$ROOT" push -u origin "$branch"
    gh pr create --repo "$REPO" --base "$push_to" --head "$branch" \
      --title "Fill Homebrew and Scoop checksums for v${version}" \
      --body "SHA256 values come from the GitHub Release SHA256SUMS asset."
  fi
}

publish_file() {
  local repo="$1" src="$2" dest="$3"
  echo "publish ${src#"$ROOT"/} -> ${repo}:${dest}"
  if (( dry_run )); then
    echo "dry-run: would push ${dest} to ${repo}"
    return 0
  fi
  local work token name email
  work="$(mktemp -d)"
  token="${PACKAGING_TOKEN:-${GH_TOKEN:-}}"
  if [[ -n "$token" ]]; then
    GH_TOKEN="$token" gh repo clone "$repo" "$work" -- --depth 1
  else
    gh repo clone "$repo" "$work" -- --depth 1
  fi
  mkdir -p "${work}/$(dirname "$dest")"
  cp "$src" "${work}/${dest}"
  git -C "$work" add -- "$dest"
  if git -C "$work" diff --cached --quiet; then
    echo "unchanged: ${repo}:${dest}"
    return 0
  fi
  name="${GIT_AUTHOR_NAME:-$(git config user.name || true)}"
  email="${GIT_AUTHOR_EMAIL:-$(git config user.email || true)}"
  if [[ -z "$name" || -z "$email" ]]; then
    echo "error: git user.name and user.email are required to publish ${repo}" >&2
    exit 1
  fi
  git -C "$work" -c "user.name=${name}" -c "user.email=${email}" \
    commit -m "oratos ${version}"
  if [[ -n "$token" ]]; then
    git -C "$work" push "https://x-access-token:${token}@github.com/${repo}.git" HEAD:main
  else
    git -C "$work" push origin HEAD:main
  fi
  echo "pushed ${repo}"
}

channel_selected() {
  local name="$1"
  if [[ -z "$channels" ]]; then
    return 0
  fi
  [[ ",${channels}," == *",${name},"* ]]
}

smoke_release() {
  channel_selected release || return 0
  local dir bin
  dir="$(mktemp -d)"
  echo "smoke: GitHub Release via scripts/install.sh"
  if (( dry_run )); then
    echo "dry-run: ORATOS_VERSION=v${version} scripts/install.sh"
    return 0
  fi
  ORATOS_VERSION="v${version}" ORATOS_INSTALL_DIR="${dir}/bin" ORATOS_REPO="$REPO" \
    bash "${ROOT}/scripts/install.sh"
  bin="${dir}/bin/oratos"
  [[ -x "$bin" ]] || bin="${dir}/bin/oratos.exe"
  expect_version "$bin"
}

smoke_cargo() {
  channel_selected cargo || return 0
  require_tool cargo || return 0
  local dir
  dir="$(mktemp -d)"
  echo "smoke: cargo install oratos --version ${version}"
  if (( dry_run )); then
    return 0
  fi
  retry cargo info "oratos@${version}" >/dev/null
  cargo install oratos --version "$version" --root "$dir"
  expect_version "${dir}/bin/oratos"
}

smoke_pip() {
  channel_selected pip || return 0
  require_tool python3 || return 0
  local dir
  dir="$(mktemp -d)"
  echo "smoke: pip install oratos==${version}"
  if (( dry_run )); then
    return 0
  fi
  retry curl -fsS "https://pypi.org/pypi/oratos/${version}/json" -o /dev/null
  "$PYTHON" -m venv "${dir}/venv"
  "${dir}/venv/bin/pip" install --disable-pip-version-check "oratos==${version}"
  expect_version "${dir}/venv/bin/oratos"
}

smoke_npm() {
  channel_selected npm || return 0
  require_tool npm || return 0
  local dir
  dir="$(mktemp -d)"
  echo "smoke: npm install @latentmeta/oratos@${version}"
  if (( dry_run )); then
    return 0
  fi
  retry npm view "@latentmeta/oratos@${version}" version >/dev/null
  (
    cd "$dir"
    npm init -y >/dev/null
    npm install "@latentmeta/oratos@${version}"
  )
  expect_version "${dir}/node_modules/.bin/oratos"
}

smoke_hex() {
  channel_selected hex || return 0
  require_tool mix || return 0
  local dir
  dir="$(mktemp -d)"
  echo "smoke: mix oratos --version (Hex ${version})"
  if (( dry_run )); then
    return 0
  fi
  retry "$PYTHON" -c '
import json, sys, urllib.request
version = sys.argv[1]
with urllib.request.urlopen("https://hex.pm/api/packages/oratos") as response:
    releases = json.load(response)["releases"]
versions = [item["version"] for item in releases]
sys.exit(0 if version in versions else 1)
' "$version"
  cat >"${dir}/mix.exs" <<EOF
defmodule Smoke.MixProject do
  use Mix.Project

  def project do
    [
      app: :smoke,
      version: "0.0.0",
      elixir: "~> 1.17",
      deps: [{:oratos, "${version}", runtime: false}]
    ]
  end
end
EOF
  (
    cd "$dir"
    mix local.hex --force
    mix deps.get
    mix oratos --version
  ) | tee "${dir}/mix.out"
  grep -q "$version" "${dir}/mix.out"
}

smoke_brew() {
  channel_selected brew || return 0
  require_tool brew || return 0
  echo "smoke: brew install packaging/homebrew/oratos.rb"
  if (( dry_run )); then
    return 0
  fi
  if [[ -n "${GITHUB_ACTIONS:-}" ]]; then
    HOMEBREW_NO_AUTO_UPDATE=1 brew install --formula "$FORMULA"
  elif brew list --formula oratos >/dev/null 2>&1; then
    echo "skip: oratos is already installed with Homebrew; set GITHUB_ACTIONS or reinstall it yourself to replace it"
    return 0
  else
    HOMEBREW_NO_AUTO_UPDATE=1 brew install --formula "$FORMULA"
  fi
  expect_version "$(brew --prefix oratos)/bin/oratos"
}

smoke_scoop() {
  channel_selected scoop || return 0
  require_tool scoop || return 0
  echo "smoke: scoop install packaging/scoop/oratos.json"
  if (( dry_run )); then
    return 0
  fi
  if [[ -n "${GITHUB_ACTIONS:-}" ]]; then
    scoop install "$SCOOP"
  elif scoop list oratos >/dev/null 2>&1; then
    echo "skip: oratos is already installed with Scoop"
    return 0
  else
    scoop install "$SCOOP"
  fi
  expect_version "$(scoop prefix oratos)/oratos.exe"
}

if (( do_checksums || do_commit || do_publish )); then
  sums_tmp="$(mktemp)"
  download_sums "$sums_tmp"
  apply_checksums "$sums_tmp"
fi

if (( do_commit )); then
  commit_checksums
elif [[ -n "$push_to" ]]; then
  echo "error: --push-to requires --commit" >&2
  exit 2
fi

if (( do_publish )); then
  command -v gh >/dev/null 2>&1 || {
    echo "error: gh is required to publish the tap and bucket" >&2
    exit 1
  }
  publish_file "$HOMEBREW_TAP_REPO" "$FORMULA" "Formula/oratos.rb"
  publish_file "$SCOOP_BUCKET_REPO" "$SCOOP" "oratos.json"
fi

if (( do_smoke )); then
  smoke_release
  smoke_cargo
  smoke_pip
  smoke_npm
  smoke_hex
  smoke_brew
  smoke_scoop
fi

echo "done"
