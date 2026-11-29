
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
        echo "Sistema operativo no compatible."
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
        echo "Arquitectura no compatible: $ARCH"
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
echo "Sistema:      $OS"
echo "Arquitectura: $ARCH"
echo "Shell:        $SHELL_NAME"
echo "Proyecto:     $PROJECT_DIR"
echo "------------------------------"

# Comprobar sistema compatible
case "$OS" in
    termux|linux) ;;
    macos)
        echo "macOS todavía no está soportado."
        exit 1
        ;;
esac

# Comprobar instalador de dependencias
if [ ! -f "$PROJECT_DIR/requirements.sh" ]; then
    echo "Error: no se encontró requirements.sh."
    exit 1
fi

# Preparar dependencias
echo ""
echo "[1/4] Comprobando dependencias..."

sh "$PROJECT_DIR/requirements.sh"

# Comprobar Cargo
if ! command -v cargo >/dev/null 2>&1; then
    echo "Error: Rust y Cargo no están instalados."
    exit 1
fi

# Compilar
echo ""
echo "[2/4] Compilando Aero Player..."

cargo build --release --manifest-path "$PROJECT_DIR/Cargo.toml"

BINARY="$PROJECT_DIR/target/release/aero-player"

if [ ! -f "$BINARY" ]; then
    echo "Error: no se encontró el ejecutable compilado."
    exit 1
fi

# Instalar binario
echo ""
echo "[3/4] Instalando Aero Player..."

INSTALL_DIR="$HOME/.local/bin"

mkdir -p "$INSTALL_DIR"
cp "$BINARY" "$INSTALL_DIR/aero-player"
chmod +x "$INSTALL_DIR/aero-player"

# Configurar PATH
echo ""
echo "[4/4] Configurando PATH..."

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
        echo "Aviso: no se pudo configurar el PATH automáticamente."
        ;;
esac

echo ""
echo "------------------------------"
echo "  AERO PLAYER INSTALADO"
echo "------------------------------"
echo "Ejecutable: $INSTALL_DIR/aero-player"
echo "Sistema:    $OS"
echo "Arquitectura: $ARCH"
echo ""
echo "Reiniciá la terminal y ejecutá:"
echo "aero-player"
echo "------------------------------"

