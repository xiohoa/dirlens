#!/bin/sh
# dirlens quick install (Linux / macOS)
# Usage: curl -sSfL https://raw.githubusercontent.com/xiohoa/dirlens/main/install.sh | sh
set -eu

REPO="xiohoa/dirlens"
INSTALL_DIR="${DIRLENS_INSTALL_DIR:-/usr/local/bin}"

os="$(uname -s)"
arch="$(uname -m)"

case "$os" in
  Linux)  platform_os="linux" ;;
  Darwin) platform_os="macos" ;;
  *) echo "不支持的操作系统: $os（Windows 请到 Releases 下载 zip）" >&2; exit 1 ;;
esac

case "$arch" in
  x86_64|amd64)  platform_arch="x86_64" ;;
  arm64|aarch64) platform_arch="aarch64" ;;
  *) echo "不支持的架构: $arch" >&2; exit 1 ;;
esac

# Resolve the latest release tag
tag="$(curl -sSfL "https://api.github.com/repos/${REPO}/releases/latest" \
  | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -n 1)"
if [ -z "$tag" ]; then
  echo "无法获取最新版本，请到 https://github.com/${REPO}/releases 手动下载" >&2
  exit 1
fi

pkg="dirlens-${tag}-${platform_os}-${platform_arch}"
url="https://github.com/${REPO}/releases/download/${tag}/${pkg}.tar.gz"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

echo "下载 ${pkg}.tar.gz ..."
curl -sSfL "$url" -o "$tmp/${pkg}.tar.gz"
tar -xzf "$tmp/${pkg}.tar.gz" -C "$tmp"

if [ -w "$INSTALL_DIR" ]; then
  install -m 755 "$tmp/${pkg}/dirlens" "$INSTALL_DIR/dirlens"
else
  echo "需要管理员权限写入 ${INSTALL_DIR} ..."
  sudo install -m 755 "$tmp/${pkg}/dirlens" "$INSTALL_DIR/dirlens"
fi

echo "安装完成: $("$INSTALL_DIR/dirlens" --version)"
echo "试试: dirlens ~"
