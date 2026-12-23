#!/bin/bash
# Install a verified local archive or download a platform release.
# Compatible with stock macOS bash and Windows MSYS/MINGW/Cygwin bash.
set -euo pipefail

usage() {
  echo 'Usage: install.sh [--version TAG] [--help]'
  echo '       install.sh ARCHIVE SHA256 INSTALL_DIR'
  echo 'Before installation, verify the downloaded artifact with a current GitHub CLI:'
  echo '  gh attestation verify ARTIFACT --repo genomoncology/biomcp --signer-workflow genomoncology/biomcp/.github/workflows/release.yml --source-ref refs/tags/vX.Y.Z --source-digest COMMIT'
  echo 'Use the release tag commit for COMMIT. Stop if verification fails.'
  echo 'The installer also requires the archive SHA-256 checksum.'
}

fail() { echo "$*" >&2; exit 1; }

download() {
  if command -v curl >/dev/null 2>&1; then
    set -- --proto '=https' --proto-redir '=https' -fsSL --connect-timeout 10 --max-time 120 "$1" -o "$2"
    if [ -n "${CURL_CA_BUNDLE:-}" ]; then
      set -- --cacert "$CURL_CA_BUNDLE" "$@"
    fi
    curl "$@"
  elif command -v wget >/dev/null 2>&1; then
    # GNU wget's --https-only governs recursive links. Check each redirect
    # ourselves because its ordinary downloader may otherwise follow HTTP.
    local url=$1 header next origin
    for _ in {1..10}; do
      [[ "$url" = https://* ]] || fail 'Download redirect must use HTTPS'
      if wget --https-only --max-redirect=0 --server-response --timeout=30 --tries=1 -qO "$2" "$url" 2> "$scratch/headers"; then
        return 0
      fi
      next=''
      while IFS= read -r header; do
        header=${header%$'\r'}
        if [[ "$header" =~ ^[[:space:]]*[Ll][Oo][Cc][Aa][Tt][Ii][Oo][Nn]:[[:space:]]*(.*)$ ]]; then
          next=${BASH_REMATCH[1]}
        fi
      done < "$scratch/headers"
      [ -n "$next" ] || return 1
      # Resolve ordinary relative Location values while keeping the original
      # HTTPS authority. Never hand wget a URL with a downgraded protocol.
      case "$next" in
        https://*) url=$next ;;
        //*) url="https:$next" ;;
        /*) origin=${url#https://}; origin=${origin%%/*}; url="https://$origin$next" ;;
        *:*) fail 'Download redirect must use HTTPS' ;;
        *) url=${url%%\?*}; url=${url%%\#*}; url="${url%/*}/$next" ;;
      esac
    done
    fail 'Too many download redirects'
  else
    fail 'curl or wget is required to download biomcp'
  fi
}

checksum() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1"
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1"
  elif command -v openssl >/dev/null 2>&1; then
    openssl dgst -sha256 "$1" | sed 's/^.*= //'
  else
    fail 'A SHA-256 tool is required'
  fi
}

# Accept one digest, optionally followed by precisely this asset's filename.
read_checksum() {
  local line records=0
  expected=''
  while IFS= read -r line || [ -n "$line" ]; do
    line=${line%$'\r'}
    [[ "$line" =~ ^[[:space:]]*$ ]] && continue
    records=$((records + 1))
    [ "$records" -eq 1 ] || fail 'Invalid checksum: expected one record'
    if [[ "$line" =~ ^([[:xdigit:]]{64})$ ]]; then
      expected=${BASH_REMATCH[1]}
    elif [[ "$line" =~ ^([[:xdigit:]]{64})[[:space:]]+\*?([^[:space:]]+)$ ]] && [ "${BASH_REMATCH[2]}" = "$asset" ]; then
      expected=${BASH_REMATCH[1]}
    else
      fail 'Invalid checksum record or filename'
    fi
  done < "$1"
  [ "$records" -eq 1 ] || fail 'Missing checksum record'
}

scratch=$(mktemp -d)
stage_dir=''
cleanup() { rm -rf "$scratch"; [ -z "$stage_dir" ] || rm -rf "$stage_dir"; }
trap cleanup EXIT
install_dir=${BIOMCP_INSTALL_DIR:-}
binary=biomcp
version=''
if [ "$#" -eq 3 ] && [[ "$1" != -* ]]; then
  archive=$1
  expected=$2
  install_dir=$3
else
  version=${BIOMCP_VERSION:-latest}
  while [ "$#" -gt 0 ]; do
    case "$1" in
      -h|--help) usage; exit 0 ;;
      -V|--version)
        [ "$#" -ge 2 ] || fail '--version requires a value'
        version=$2; shift 2 ;;
      *) usage >&2; fail "Unknown argument: $1" ;;
    esac
  done
  if [ -z "$install_dir" ]; then
    [ -n "${HOME:-}" ] || fail 'HOME is unset or empty; set BIOMCP_INSTALL_DIR explicitly'
    install_dir=$HOME/.local/bin
  fi
  [[ "$version" =~ ^[[:alnum:]][[:alnum:]._-]*$ ]] || fail 'Invalid release version'
  system=$(uname -s)
  machine=$(uname -m)
  case "$system" in
    Linux) os=linux ;;
    Darwin) os=darwin ;;
    MINGW*|MSYS*|CYGWIN*) os=windows ;;
    *) fail "Unsupported OS: $system" ;;
  esac
  case "$machine" in
    x86_64|amd64) arch=x86_64 ;;
    arm64|aarch64) arch=arm64 ;;
    *) fail "Unsupported architecture: $machine" ;;
  esac
  suffix=tar.gz
  if [ "$os" = windows ]; then
    [ "$arch" = x86_64 ] || fail "Unsupported platform: $os/$arch"
    suffix=zip
    binary=biomcp.exe
  fi
  asset="biomcp-$os-$arch.$suffix"
  base=${BIOMCP_RELEASE_BASE_URL:-https://github.com/${BIOMCP_GITHUB_REPO:-genomoncology/biomcp}/releases}
  [[ "$base" = https://* ]] || fail 'Release base URL must use HTTPS'
  if [ "$version" = latest ]; then
    url="$base/latest/download/$asset"
  else
    url="$base/download/v${version#v}/$asset"
  fi
  archive="$scratch/$asset"
  download "$url" "$archive" || fail 'Could not download release archive'
  download "$url.sha256" "$scratch/checksum" || fail 'Could not download release checksum; refusing unverified installation'
  read_checksum "$scratch/checksum"
fi
[[ "$expected" =~ ^[[:xdigit:]]{64}$ ]] || fail 'Invalid checksum digest'
actual=$(checksum "$archive")
actual=${actual%% *}
expected=$(printf '%s' "$expected" | tr '[:upper:]' '[:lower:]')
[ "$actual" = "$expected" ] || fail 'Archive checksum mismatch'

# Accept the current notice-bearing layout and the legacy binary-only layout.
# Read only the regular executable. Never extract archive paths.
archive_members() {
  local member executable=$2 binary_seen=0 license_seen=0 notices_seen=0
  while IFS= read -r member; do
    case "$member" in
      "$executable")
        [ "$binary_seen" -eq 0 ] || fail 'Duplicate archive executable'
        binary_seen=1 ;;
      LICENSE)
        [ "$license_seen" -eq 0 ] || fail 'Duplicate archive license'
        license_seen=1 ;;
      THIRD-PARTY-NOTICES.txt)
        [ "$notices_seen" -eq 0 ] || fail 'Duplicate archive notices'
        notices_seen=1 ;;
      *) fail 'Unexpected archive contents' ;;
    esac
  done <<< "$1"
  [ "$binary_seen" -eq 1 ] || fail 'Missing archive executable'
  [ "$license_seen" -eq "$notices_seen" ] || fail 'Incomplete archive notices'
}
# Locate Windows's built-in bsdtar (System32/tar.exe) or bsdtar on PATH.
# Never match GNU tar, which cannot read .zip archives.
find_zip_tar() {
  local root=${SystemRoot:-${SYSTEMROOT:-${WINDIR:-}}}
  if [ -n "$root" ]; then
    if command -v cygpath >/dev/null 2>&1; then
      root=$(cygpath -u "$root" 2>/dev/null) || root=''
    fi
    if [ -n "$root" ]; then
      root=${root%/}
      if [ -x "$root/System32/tar.exe" ]; then
        printf '%s\n' "$root/System32/tar.exe"
        return 0
      fi
    fi
  fi
  if [ -x /c/Windows/System32/tar.exe ]; then
    printf '%s\n' /c/Windows/System32/tar.exe
    return 0
  fi
  if [ -x /cygdrive/c/Windows/System32/tar.exe ]; then
    printf '%s\n' /cygdrive/c/Windows/System32/tar.exe
    return 0
  fi
  if command -v bsdtar >/dev/null 2>&1; then
    command -v bsdtar
    return 0
  fi
  return 1
}
case "$archive" in
  *.zip)
    binary=biomcp.exe
    if command -v unzip >/dev/null 2>&1; then
      archive_members "$(unzip -Z -1 "$archive")" biomcp.exe
      unzip -p "$archive" biomcp.exe > "$scratch/executable"
    else
      zip_tar=$(find_zip_tar) || fail 'unzip or Windows bsdtar is required to install on Windows shells'
      zip_archive=$archive
      if command -v cygpath >/dev/null 2>&1; then
        zip_archive=$(cygpath -w "$archive")
      fi
      zip_members=$("$zip_tar" -tf "$zip_archive" | tr -d '\r')
      archive_members "$zip_members" biomcp.exe
      zip_entry=$("$zip_tar" -tvf "$zip_archive" biomcp.exe | tr -d '\r')
      [[ "$zip_entry" = -* ]] || fail 'Archive executable is not a regular file'
      "$zip_tar" -xOf "$zip_archive" biomcp.exe > "$scratch/executable"
    fi ;;
  *)
    archive_members "$(tar -tzf "$archive")" biomcp
    [[ "$(tar -tvzf "$archive" biomcp)" = -* ]] || fail 'Archive executable is not a regular file'
    tar -xOzf "$archive" biomcp > "$scratch/executable" ;;
esac
[ -s "$scratch/executable" ] || fail 'Archive executable is empty'
# Strip directory suffix aliases before -L, which follows a trailing slash or /.
while :; do
  case "$install_dir" in
    /) break ;;
    */) install_dir=${install_dir%/} ;;
    */.) install_dir=${install_dir%/.}; install_dir=${install_dir:-/} ;;
    *) break ;;
  esac
done
[ ! -L "$install_dir" ] || fail 'Refusing symbolic-link install directory'
[ ! -L "$install_dir/$binary" ] || fail 'Refusing symbolic-link executable'
[ ! -e "$install_dir/$binary" ] || [ -f "$install_dir/$binary" ] || fail 'Install target is not a regular file'
mkdir -p "$install_dir"
# Keep the native filename for Windows and stage on the destination filesystem.
stage_dir=$(mktemp -d "$install_dir/.biomcp-install.XXXXXX")
stage="$stage_dir/$binary"
cp "$scratch/executable" "$stage"
chmod 755 "$stage"
if [ -n "$version" ]; then
  banner=$("$stage" version 2>/dev/null </dev/null) || fail 'Could not start downloaded biomcp to check its version'
  banner=${banner%%$'\n'*}
  # 0.9 banners add " (git REV, build DATE)" after the version.
  banner_pattern='^biomcp ([0-9]+\.[0-9]+\.[0-9]+(-[[:alnum:].-]+)?(\+[[:alnum:].-]+)?)( \(.*\))?$'
  [[ "$banner" =~ $banner_pattern ]] || fail 'Downloaded biomcp returned an invalid version banner'
  if [ "$version" != latest ] && [ "${BASH_REMATCH[1]}" != "${version#v}" ]; then
    fail "Downloaded biomcp does not match requested version ${version#v}"
  fi
fi
mv -f "$stage" "$install_dir/$binary"
echo "Installed biomcp to $install_dir/$binary"
if [ -n "$version" ]; then
  printf '%s\n' "$banner"
fi

# Say when typing biomcp would not run this copy. Never edit the person's files.
explain_path() {
  local found first='' on_path='' folder quoted settings line quote="'\\''"
  while IFS= read -r found; do
    first=${first:-$found}
    if [ "$found" -ef "$install_dir/$binary" ]; then on_path=yes; fi
  done <<< "$(type -aP "$binary")"
  if [ -n "$first" ] && ! [ "$first" -ef "$install_dir/$binary" ]; then
    echo "A different biomcp on your PATH will run instead: $first"
  fi
  [ -z "$on_path" ] || return 0
  folder=$(CDPATH='' cd -- "$install_dir" && pwd) || folder=$install_dir
  # Single quotes, and this escape for one inside them, read the same in bash, zsh and fish.
  quoted="'${folder//\'/$quote}'"
  line="export PATH=$quoted:\"\$PATH\""
  case "${SHELL:-}" in
    */zsh) settings='~/.zshrc' ;;
    */fish)
      settings='~/.config/fish/config.fish'
      line="set -gx PATH $quoted \$PATH" ;;
    */bash)
      settings='~/.bashrc'
      # Terminal on a Mac starts bash as a login shell, which skips .bashrc.
      [ "$(uname -s)" != Darwin ] || settings='~/.bash_profile' ;;
    *) settings="your shell's settings file" ;;
  esac
  printf '\n%s\n\n  %s\n\n%s\n' \
    "$folder is not on your PATH, so your shell can't find this biomcp yet. Run this line:" \
    "$line" "To keep it, add the line to $settings and open a new terminal."
}
explain_path
