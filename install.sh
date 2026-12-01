
#!/bin/sh

# Aero Player Installer

set -eu

PROJECT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)

# Detectar sistema operativo
case "$(uname -s)" in
    Linux)
        if [ -n "${TERMUX_VERSION:-}" ] || [ -n "${ANDROID_ROOT:-}" ]; then
            OS="termux"
        else
            OS="linux"
        fi
        ;;
    Darwin)
        OS="macos"
        ;;
    *)
        echo "Unssoported OS."
        exit 1
        ;;
esac

# Detectar arquitectura
ARCH=$(uname -m)

case "$ARCH" in
    aarch64|arm64) ARCH="arm64" ;;
    x86_64|amd64) ARCH="x86_64" ;;
    armv7l) ARCH="armv7" ;;
    *)
        echo "Unssoported architecture: $ARCH"
        exit 1
        ;;
esac

# Detectar shell
SHELL_NAME=$(basename "${SHELL:-sh}")

case "$SHELL_NAME" in
    bash|zsh|fish) ;;
    *) SHELL_NAME="unknown" ;;
esac

echo "------------------------------"
echo "       AERO PLAYER"
echo "------------------------------"
echo "System:      $OS"
echo "Architecture: $ARCH"
echo "Shell:        $SHELL_NAME"
echo "Project:     $PROJECT_DIR"
echo "------------------------------"

# Comprobar sistema compatible
case "$OS" in
    termux|linux) ;;
    macos)
        echo "macOS not supported yet."
        exit 1
        ;;
esac

# Comprobar instalador de dependencias
if [ ! -f "$PROJECT_DIR/requirements.sh" ]; then
    echo "Error not found: requirements.sh."
    exit 1
fi

# Comprobar módulos Python
if [ ! -f "$PROJECT_DIR/downloader.py" ] || [ ! -f "$PROJECT_DIR/innertube.py" ]; then
    echo "Error: Python modules not found."
    exit 1
fi

# Preparar dependencias
echo ""
echo "[1/4] Verifying dependencies..."

sh "$PROJECT_DIR/requirements.sh"

# Comprobar Cargo
if ! command -v cargo >/dev/null 2>&1; then
    echo "Error: Rust and Cargo not found."
    exit 1
fi

# Compilar
echo ""
echo "[2/4] Compiling Aero Player..."

cargo build --release --manifest-path "$PROJECT_DIR/Cargo.toml"

BINARY="$PROJECT_DIR/target/release/aero-player"

if [ ! -f "$BINARY" ]; then
    echo "Error: Compiled binary not found."
    exit 1
fi

# Instalar binario
echo ""
echo "[3/4] Installing Aero Player..."

INSTALL_DIR="$HOME/.local/bin"

mkdir -p "$INSTALL_DIR"
cp "$BINARY" "$INSTALL_DIR/aero-player"
chmod +x "$INSTALL_DIR/aero-player"

# Configurar PATH
echo ""
echo "[4/4] Setting up PATH..."

case "$SHELL_NAME" in
    fish)
        CONFIG_DIR="$HOME/.config/fish"
        CONFIG_FILE="$CONFIG_DIR/config.fish"

        mkdir -p "$CONFIG_DIR"

        if ! grep -Fq 'fish_add_path "$HOME/.local/bin"' "$CONFIG_FILE" 2>/dev/null; then
            printf '\nfish_add_path "$HOME/.local/bin"\n' >> "$CONFIG_FILE"
        fi
        ;;
    bash)
        CONFIG_FILE="$HOME/.bashrc"

        if ! grep -Fq 'export PATH="$HOME/.local/bin:$PATH"' "$CONFIG_FILE" 2>/dev/null; then
            printf '\nexport PATH="$HOME/.local/bin:$PATH"\n' >> "$CONFIG_FILE"
        fi
        ;;
    zsh)
        CONFIG_FILE="$HOME/.zshrc"

        if ! grep -Fq 'export PATH="$HOME/.local/bin:$PATH"' "$CONFIG_FILE" 2>/dev/null; then
            printf '\nexport PATH="$HOME/.local/bin:$PATH"\n' >> "$CONFIG_FILE"
        fi
        ;;
    *)
        echo "Warning: could not configure PATH automatically."
        ;;
esac

echo ""
echo "------------------------------"
echo "  AERO PLAYER INSTALLED"
echo "------------------------------"
echo "Executable: $INSTALL_DIR/aero-player"
echo "System:    $OS"
echo "Architecture: $ARCH"
echo ""
echo "Restart your terminal and Run:"
echo "aero-player"
echo "------------------------------"

# Instalar módulos Python
echo ""
echo "Configuring Aero Update..."

UPDATE_DIR="$HOME/.local/share/aero-player"

mkdir -p "$UPDATE_DIR"
cp "$PROJECT_DIR/downloader.py" "$UPDATE_DIR/downloader.py"
cp "$PROJECT_DIR/innertube.py" "$UPDATE_DIR/innertube.py"
printf '%s\n' "$PROJECT_DIR" > "$UPDATE_DIR/source-path"

cat > "$INSTALL_DIR/aero-update" <<'EOF'
#!/bin/sh

set -eu

UPDATE_DIR="$HOME/.local/share/aero-player"
PROJECT_DIR=$(cat "$UPDATE_DIR/source-path")

echo "------------------------------"
echo "        AERO UPDATE"
echo "------------------------------"

if ! command -v git >/dev/null 2>&1; then
    echo "Error: Git is not installed."
    exit 1
fi

if ! git -C "$PROJECT_DIR" pull --ff-only; then
    echo "Error downloading updates."
    exit 1
fi

echo "Checking dependencies..."
sh "$PROJECT_DIR/requirements.sh"

echo "Compilling new version..."
cargo build --release \
    --manifest-path "$PROJECT_DIR/Cargo.toml" \
    --bin aero-player

echo "Installing update.."

mkdir -p "$HOME/.local/share/aero-player"

cp "$PROJECT_DIR/target/release/aero-player" \
   "$HOME/.local/bin/aero-player"

cp "$PROJECT_DIR/downloader.py" \
   "$HOME/.local/share/aero-player/downloader.py"

cp "$PROJECT_DIR/innertube.py" \
   "$HOME/.local/share/aero-player/innertube.py"

echo "Aero Player updated successfully."
EOF

echo "Update command: aero-update"
chmod +x "$INSTALL_DIR/aero-update"

