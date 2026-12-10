#!/bin/sh
#
# Wuji installer for macOS and Linux.
#
# Downloads a built ccwuji from GitHub Releases, checks it, and puts it on your
# path. No Rust toolchain and no clone needed.
#
#   curl -fsSL https://raw.githubusercontent.com/codedaptive/wuji/main/install.sh | sh
#
# Upgrade:   run the same command again.
# Uninstall: curl -fsSL https://raw.githubusercontent.com/codedaptive/wuji/main/install.sh | sh -s -- --uninstall
#
# Environment:
#   CCWUJI_VERSION      release tag to install (default: latest)
#   CCWUJI_INSTALL_DIR  where the program goes   (default: ~/.ccwuji/bin)
#   CCWUJI_BIN_DIR      where the link goes      (default: ~/.local/bin)
#
# The release is checked twice before anything is unpacked: the archive's
# sha256 must match checksums.txt, and checksums.txt must carry a valid
# minisign signature from the key embedded below. If minisign is not installed,
# a pinned copy (jedisct1/minisign 0.12, sha256 checked) is fetched into the temp folder.
set -eu

REPO="${CCWUJI_REPO:-codedaptive/wuji}"

# On macOS the binary must be signed by Codedaptive's Developer ID Application
# identity (the part after the colon names the company and team).
MACOS_CODESIGN_REQUIREMENT="${CCWUJI_MACOS_CODESIGN_REQUIREMENT:-certificate leaf[subject.CN] = \"Developer ID Application: Codedaptive*\"}"
INSTALL_DIR="${CCWUJI_INSTALL_DIR:-$HOME/.ccwuji/bin}"
BIN_DIR="${CCWUJI_BIN_DIR:-$HOME/.local/bin}"

if [ "${1:-}" = "--uninstall" ]; then
  rm -f "$BIN_DIR/ccwuji"
  rm -rf "$HOME/.ccwuji"
  echo "ccwuji removed ($HOME/.ccwuji, $BIN_DIR/ccwuji)."
  exit 0
fi

# 1. Platform, in the words the release assets use:
#    ccwuji-<tag>-<os>-<arch>.tar.gz
os="$(uname -s)"
arch="$(uname -m)"
case "$os" in
  Darwin) os="macos" ;;
  Linux)  os="linux" ;;
  *) echo "ccwuji: unsupported OS '$os'. On Windows, use install.ps1." >&2; exit 1 ;;
esac
case "$arch" in
  arm64|aarch64) arch="arm64" ;;
  x86_64|amd64)  arch="x86_64" ;;
  *) echo "ccwuji: unsupported architecture '$arch'." >&2; exit 1 ;;
esac
target="${os}-${arch}"

sha256_file() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}'
  else
    echo "ccwuji: sha256sum or shasum is required to check the download." >&2
    exit 1
  fi
}

# verify_checksum FILE CHECKSUMS_FILE ASSET_NAME
verify_checksum() {
  expected="$(awk -v name="$3" '$2 == name { print $1; found=1; exit } END { if (!found) exit 1 }' "$2")" \
    || { echo "ccwuji: no checksum for $3 in checksums.txt." >&2; exit 1; }
  actual="$(sha256_file "$1")"
  if [ "$actual" != "$expected" ]; then
    echo "ccwuji: checksum mismatch for $3." >&2
    echo "  expected: $expected" >&2
    echo "  actual:   $actual" >&2
    exit 1
  fi
}

# fetch_minisign DIR: download jedisct1/minisign 0.12 for this platform, check its pinned sha256, and print the
# path of the minisign program unpacked in DIR. Prints nothing and returns 1 if the fetch, the hash or the
# unpack fails. The trust anchor stays the embedded public key, so a bad copy cannot make a bad release pass.
fetch_minisign() {
  ms_base="https://github.com/jedisct1/minisign/releases/download/0.12"
  if [ "$os" = "macos" ]; then
    ms_file="minisign-0.12-macos.zip"
    ms_sha="89000b19535765f9cffc65a65d64a820f433ef6db8020667f7570e06bf6aac63"
  else
    ms_file="minisign-0.12-linux.tar.gz"
    ms_sha="9a599b48ba6eb7b1e80f12f36b94ceca7c00b7a5173c95c3efc88d9822957e73"
  fi
  mkdir -p "$1/minisign-bin" || return 1
  curl -fsSL "$ms_base/$ms_file" -o "$1/$ms_file" || return 1
  ms_got="$(sha256_file "$1/$ms_file")"
  if [ "$ms_got" != "$ms_sha" ]; then
    echo "ccwuji: minisign archive sha256 mismatch (expected $ms_sha, got $ms_got)." >&2
    return 1
  fi
  if [ "$os" = "macos" ]; then
    unzip -q -o "$1/$ms_file" minisign -d "$1/minisign-bin" || return 1
    ms_bin="$1/minisign-bin/minisign"
  else
    tar -xzf "$1/$ms_file" -C "$1/minisign-bin" || return 1
    if [ "$arch" = "arm64" ]; then ms_dir="aarch64"; else ms_dir="x86_64"; fi
    ms_bin="$1/minisign-bin/minisign-linux/$ms_dir/minisign"
  fi
  [ -f "$ms_bin" ] || return 1
  chmod 0755 "$ms_bin" || return 1
  printf '%s\n' "$ms_bin"
}

# verify_minisign CHECKSUMS_FILE SIG_FILE PUBLIC_KEY_FILE
verify_minisign() {
  minisign_cmd="minisign"
  if ! command -v minisign >/dev/null 2>&1; then
    echo "  minisign not found; fetching a pinned copy..."
    minisign_cmd="$(fetch_minisign "$tmp")" || minisign_cmd=""
  fi
  if [ -z "$minisign_cmd" ]; then
    echo "ccwuji: minisign is needed to check the release signature; it was not found and could not be fetched." >&2
    echo "  Homebrew (macOS, Linux):  brew install minisign" >&2
    echo "  Debian/Ubuntu:            apt-get install minisign" >&2
    echo "  Fedora:                   dnf install minisign" >&2
    echo "  Arch:                     pacman -S minisign" >&2
    exit 1
  fi
  "$minisign_cmd" -V -p "$3" -m "$1" -x "$2" >/dev/null \
    || { echo "ccwuji: the signature on checksums.txt is not valid; the release may have been tampered with." >&2; exit 1; }
}

# 2. Version: the releases/latest web redirect (no API rate limit), then the API.
version="${CCWUJI_VERSION:-}"
if [ -z "$version" ]; then
  version="$(curl -fsSLI -o /dev/null -w '%{url_effective}' "https://github.com/$REPO/releases/latest" \
    | sed -n 's#.*/releases/tag/##p' | tr -d '\r')"
fi
if [ -z "$version" ]; then
  version="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" \
    | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -n1)"
fi
[ -n "$version" ] || { echo "ccwuji: could not find the latest version; set CCWUJI_VERSION (for example v0.9.2)." >&2; exit 1; }
case "$version" in
  v*) ;;
  *) version="v$version" ;;
esac

# 3. Download, then check, then unpack.
asset="ccwuji-${version}-${target}.tar.gz"
base="https://github.com/$REPO/releases/download/$version"
echo "Installing ccwuji $version ($target)..."
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
for f in "$asset" checksums.txt checksums.txt.minisig; do
  curl -fsSL "$base/$f" -o "$tmp/$f" || { echo "ccwuji: download failed: $base/$f" >&2; exit 1; }
done

verify_checksum "$tmp/$asset" "$tmp/checksums.txt" "$asset"

# Key id BC4D1E6ABCB5B788; the same text is in distribution/minisign.pub.
printf 'untrusted comment: minisign public key BC4D1E6ABCB5B788\nRWSIt7W8ah5NvMXMLQ3+T2flXrQ+J6xoDxDrL62I+8iEkR04YIAlXa12\n' \
  > "$tmp/minisign.pub"
verify_minisign "$tmp/checksums.txt" "$tmp/checksums.txt.minisig" "$tmp/minisign.pub"

# Refuse a member with an absolute path or a '..' part, before unpacking.
members="$tmp/members.txt"
tar -tzf "$tmp/$asset" > "$members"
while IFS= read -r member; do
  case "$member" in
    /*) echo "ccwuji: archive rejected: unsafe member path '$member'." >&2; exit 1 ;;
  esac
  case "/$member/" in
    */../*) echo "ccwuji: archive rejected: unsafe member path '$member'." >&2; exit 1 ;;
  esac
done < "$members"

mkdir "$tmp/unpacked"
tar -xzf "$tmp/$asset" -C "$tmp/unpacked"
[ -f "$tmp/unpacked/ccwuji" ] || { echo "ccwuji: the archive did not hold ccwuji." >&2; exit 1; }

# macOS: refuse a binary signed by anyone but Codedaptive, or one Gatekeeper rejects. A command-line binary is
# assessed by its primary signature (type open): type execute is for app bundles and rejects every CLI.
if [ "$os" = "macos" ]; then
  codesign --verify --strict --requirement "$MACOS_CODESIGN_REQUIREMENT" "$tmp/unpacked/ccwuji" \
    || { echo "ccwuji: the binary is not signed by Codedaptive's Developer ID." >&2; exit 1; }
  spctl --assess --type open --context context:primary-signature "$tmp/unpacked/ccwuji" \
    || { echo "ccwuji: Gatekeeper rejected the binary." >&2; exit 1; }
fi

# 4. Place the program, link it onto the path.
mkdir -p "$INSTALL_DIR" "$BIN_DIR"
install -m 0755 "$tmp/unpacked/ccwuji" "$INSTALL_DIR/ccwuji"
ln -sf "$INSTALL_DIR/ccwuji" "$BIN_DIR/ccwuji"
echo "Installed  $INSTALL_DIR/ccwuji"
echo "Linked     $BIN_DIR/ccwuji"

case ":$PATH:" in
  *":$BIN_DIR:"*) ;;
  *)
    echo ""
    echo "$BIN_DIR is not on your PATH. Add it:"
    echo "  export PATH=\"$BIN_DIR:\$PATH\""
    ;;
esac

# Another ccwuji earlier on the path would run instead of this one.
winner=""
save_ifs="$IFS"
IFS=:
for dir in $PATH; do
  [ -n "$dir" ] || continue
  if [ -f "$dir/ccwuji" ] && [ -x "$dir/ccwuji" ]; then winner="$dir/ccwuji"; break; fi
done
IFS="$save_ifs"
if [ -n "$winner" ] && [ "$winner" != "$BIN_DIR/ccwuji" ]; then
  echo ""
  echo "WARNING: another ccwuji on your PATH comes first: $winner"
  echo "Running 'ccwuji' by name will use that one, not the one just installed."
  echo "Remove it, or put $BIN_DIR first on your PATH."
fi

echo ""
"$INSTALL_DIR/ccwuji" --version
echo ""
echo "Next: add the Wuji skill to your agent harnesses (optional):"
echo "  ccwuji install --no-place"
