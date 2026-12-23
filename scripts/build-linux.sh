#!/usr/bin/env bash
# Build a Linux x86_64 release of AudioCraft and place it in target/dist/.
# Run from any folder:  bash scripts/build-linux.sh
# Add --no-deps when the system libraries are already installed.
#
# Everything the build reads is in this folder (vendor/crates, vendor/craft-libs, ...): it needs
# no network. It needs Rust 1.95 or newer, a C compiler, pkg-config and the ALSA headers. The
# window system (X11 or Wayland), OpenGL and the keyboard library are loaded when AudioCraft
# starts, so only their runtime libraries are needed (every desktop has them).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

NEED_RUST="1.95"

rust_help() {
  echo "Install Rust $NEED_RUST or newer with rustup (the distribution's own rust package is often older):" >&2
  if command -v dnf >/dev/null 2>&1; then
    echo "  sudo dnf install -y rustup && rustup-init -y && . \"\$HOME/.cargo/env\"" >&2
    echo "  (if a dnf 'rust'/'cargo' package is installed, remove it or put ~/.cargo/bin first in PATH)" >&2
  else
    echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y && . \"\$HOME/.cargo/env\"" >&2
  fi
  echo "then run this again." >&2
}

if ! command -v cargo >/dev/null 2>&1 || ! command -v rustc >/dev/null 2>&1; then
  echo "Rust is not installed." >&2
  rust_help
  exit 1
fi
# "rustc 1.100.0 (hash date) (distribution)" -> 1.100.0 (plain shell: minimal systems lack awk)
HAVE_RUST="$(rustc --version)"
HAVE_RUST="${HAVE_RUST#rustc }"
HAVE_RUST="${HAVE_RUST%% *}"
HAVE_RUST="${HAVE_RUST%%-*}"
if [ "$(printf '%s\n%s\n' "$NEED_RUST" "$HAVE_RUST" | sort -V | head -n1)" != "$NEED_RUST" ]; then
  echo "Rust $HAVE_RUST is too old: AudioCraft and its libraries need $NEED_RUST or newer." >&2
  if command -v rustup >/dev/null 2>&1; then
    echo "  rustup update stable" >&2
  else
    rust_help
  fi
  exit 1
fi

# the offline build reads its crates from this folder: a copy without vendor/ cannot build
for need in vendor/crates vendor/craft-libs/Cargo.toml vendor/craft-audio-dsp vendor/soundcraft-dsp .cargo/config.toml; do
  if [ ! -e "$need" ]; then
    echo "This folder is missing $need, which the build reads (it builds without a network)." >&2
    echo "Copy the whole AudioCraft folder, vendor/ and .cargo/ included." >&2
    exit 1
  fi
done

install_deps() {
  SUDO=""
  if [ "${EUID:-$(id -u)}" -ne 0 ]; then
    if ! command -v sudo >/dev/null 2>&1; then
      echo "System libraries may be missing and sudo is not available. Install them as root, then run:" >&2
      echo "  bash scripts/build-linux.sh --no-deps" >&2
      echo "Fedora: gcc pkgconf-pkg-config alsa-lib-devel dbus-devel libxkbcommon libxkbcommon-x11 libX11 libXcursor libXi libXrandr mesa-libGL mesa-libEGL libwayland-client libwayland-cursor libwayland-egl" >&2
      echo "Debian/Ubuntu: build-essential pkg-config libasound2-dev libdbus-1-dev libxkbcommon0 libxkbcommon-x11-0 libx11-6 libxcursor1 libxi6 libxrandr2 libgl1 libegl1 libwayland-client0 libwayland-cursor0 libwayland-egl1" >&2
      return 0
    fi
    # sudo asks for the password when it needs one
    SUDO=sudo
  fi
  if command -v dnf >/dev/null 2>&1; then
    $SUDO dnf install -y gcc pkgconf-pkg-config alsa-lib-devel dbus-devel \
      libxkbcommon libxkbcommon-x11 libX11 libXcursor libXi libXrandr \
      mesa-libGL mesa-libEGL libwayland-client libwayland-cursor libwayland-egl
  elif command -v apt-get >/dev/null 2>&1; then
    $SUDO apt-get update
    $SUDO apt-get install -y build-essential pkg-config libasound2-dev libdbus-1-dev \
      libxkbcommon0 libxkbcommon-x11-0 libx11-6 libxcursor1 libxi6 libxrandr2 \
      libgl1 libegl1 libwayland-client0 libwayland-cursor0 libwayland-egl1
  elif command -v pacman >/dev/null 2>&1; then
    $SUDO pacman -S --needed base-devel pkgconf alsa-lib dbus libxkbcommon libxkbcommon-x11 \
      libx11 libxcursor libxi libxrandr mesa wayland
  elif command -v zypper >/dev/null 2>&1; then
    $SUDO zypper install -y gcc pkg-config alsa-devel dbus-1-devel libxkbcommon0 libxkbcommon-x11-0 \
      libX11-6 libXcursor1 libXi6 libXrandr2 Mesa-libGL1 Mesa-libEGL1 \
      libwayland-client0 libwayland-cursor0 libwayland-egl1
  else
    echo "Unknown package manager: install a C compiler, pkg-config and the ALSA and D-Bus development packages." >&2
  fi
}

if [ "${1:-}" != "--no-deps" ]; then
  install_deps
fi

if ! pkg-config --exists alsa 2>/dev/null; then
  echo "The ALSA development files (alsa.pc) are missing: install alsa-lib-devel (Fedora)," >&2
  echo "libasound2-dev (Debian/Ubuntu) or alsa-lib (Arch), then run this again." >&2
  exit 1
fi

# the track workers ask the desktop's rtkit for real-time priority over D-Bus (ISSUES #831)
if ! pkg-config --exists dbus-1 2>/dev/null; then
  echo "The D-Bus development files (dbus-1.pc) are missing: install dbus-devel (Fedora)," >&2
  echo "libdbus-1-dev (Debian/Ubuntu), dbus (Arch) or dbus-1-devel (openSUSE), then run this again." >&2
  exit 1
fi

cargo build --release --locked --offline

# CARGO_TARGET_DIR keeps a Linux build apart from a Windows one sharing the folder
OUT="${CARGO_TARGET_DIR:-target}/release"
mkdir -p target/dist
cp "$OUT/audiocraft" target/dist/audiocraft-linux-x86_64
chmod +x target/dist/audiocraft-linux-x86_64
cp README.md LICENSE target/dist/
# every crate's licence and the vendored notices (REVIEW item 168)
python3 scripts/third-party-licenses.py target/dist/THIRD-PARTY-LICENSES.txt
# the same icon every build uses, in the icon theme's sizes, a desktop entry, and the
# installer that puts them where the desktop finds them (sh install.sh)
cp "$OUT/audiocraft.png" "$OUT/audiocraft.desktop" target/dist/ 2>/dev/null || true
rm -rf target/dist/icons
cp -r "$OUT/icons" target/dist/icons 2>/dev/null || true
cp packaging/linux/install.sh packaging/linux/uninstall.sh target/dist/
chmod +x target/dist/install.sh target/dist/uninstall.sh
if [ -f docs/COMMANDS.md ]; then cp docs/COMMANDS.md target/dist/; fi
tar -czf target/dist/audiocraft-linux-x86_64.tar.gz -C target/dist audiocraft-linux-x86_64 README.md LICENSE THIRD-PARTY-LICENSES.txt \
  install.sh uninstall.sh \
  $( [ -f target/dist/audiocraft.png ] && echo audiocraft.png audiocraft.desktop || true ) \
  $( [ -d target/dist/icons ] && echo icons || true ) \
  $( [ -f target/dist/COMMANDS.md ] && echo COMMANDS.md || true )

echo
echo "Linux build ready: $ROOT/target/dist/audiocraft-linux-x86_64"
echo "Run it with: ./target/dist/audiocraft-linux-x86_64"
