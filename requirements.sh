
#!/bin/sh

# Aero Player - Requirements

set -eu

echo "------------------------------"
echo "   AERO PLAYER REQUIREMENTS"
echo "------------------------------"

# Detectar sistema
if [ -n "${TERMUX_VERSION:-}" ] || [ -n "${ANDROID_ROOT:-}" ]; then
    OS="termux"
elif [ -f /etc/os-release ]; then
    . /etc/os-release

    case "${ID:-}" in
        debian|ubuntu) OS="debian" ;;
        arch) OS="arch" ;;
        *)
            echo "System not supported: ${ID:-unknown}"
            exit 1
            ;;
    esac
else
    echo "Unable to detect system."
    exit 1
fi

echo "System: $OS"
echo ""

MISSING=""

# Comprobar paquetes instalados
check_package() {
    PACKAGE="$1"
    INSTALLED=0

    case "$OS" in
        termux|debian)
            if dpkg-query -W -f='${db:Status-Status}' "$PACKAGE" 2>/dev/null |
                grep -qx "installed"; then
                INSTALLED=1
            fi
            ;;
        arch)
            if pacman -Q "$PACKAGE" >/dev/null 2>&1; then
                INSTALLED=1
            fi
            ;;
    esac

    if [ "$INSTALLED" -eq 0 ]; then
        MISSING="$MISSING $PACKAGE"
        echo "[MISSING] $PACKAGE"
    else
        echo "[OK]    $PACKAGE"
    fi
}

# Dependencias por sistema
case "$OS" in
    termux)
        check_package rust
        check_package clang
        check_package pkg-config
        check_package pulseaudio
        check_package git
        check_package chafa
        check_package python
        check_package python-yt-dlp
        check_package ffmpeg
        check_package nodejs
        ;;


    debian)
        check_package rustc
        check_package cargo
        check_package build-essential
        check_package clang
        check_package pkg-config
        check_package libpulse-dev
        check_package git
        check_package libchafa-dev
        check_package python3
        check_package yt-dlp
        check_package ffmpeg
        check_package nodejs
        ;;

    arch)
        check_package rust
        check_package gcc
        check_package make
        check_package clang
        check_package pkgconf
        check_package libpulse
        check_package git
        check_package chafa
        check_package python
        check_package yt-dlp
        check_package ffmpeg
        check_package nodejs
        ;;

esac

# No hay paquetes pendientes
if [ -z "$MISSING" ]; then
    echo ""
    echo "All dependencies are installed."
    exit 0
fi

echo ""
echo "Packages to install:"
echo "$MISSING"
echo ""

# Confirmación
printf "¿Continue with installation? [y/N]: "
read -r ANSWER

case "$ANSWER" in
    y|Y|ye|YES|yes|YE) ;;
    *)
        echo "Installation canceled."
        exit 1
        ;;
esac

# Instalar dependencias faltantes
case "$OS" in
    termux)
        pkg install -y $MISSING
        ;;

    debian)
        if [ "$(id -u)" -eq 0 ]; then
            apt-get install -y $MISSING
        else
            sudo apt-get install -y $MISSING
        fi
        ;;

    arch)
        if [ "$(id -u)" -eq 0 ]; then
            pacman -S --needed $MISSING
        else
            sudo pacman -S --needed $MISSING
        fi
        ;;
esac

echo ""
echo "Dependencies installed successfully."

