#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DRY_RUN=false
NO_ROOT=false

for arg in "$@"; do
    case "$arg" in
        --check) DRY_RUN=true ;;
        --no-root|--user) NO_ROOT=true ;;
        -h|--help)
            echo "Kullanım: $0 [--no-root | --check]"
            echo "  --no-root  sudo/root kullanmadan yalnızca derleme ve ~/.config kurulumunu yapar"
            echo "  --check    değişiklik yapmadan eksik paketleri kontrol eder"
            exit 0
            ;;
    esac
done

if [ "$EUID" -eq 0 ]; then
    echo "Hata: Bu betiği doğrudan root olarak değil, normal kullanıcı ile çalıştırın."
    exit 1
fi

if ! id -nG | grep -qwE "wheel|sudo|adm"; then
    NO_ROOT=true
fi

PKGS=(
    hyprland
    hyprpaper
    hyprlock
    hypridle
    hyprsunset
    hyprshot
    quickshell
    swaync
    rofi
    wofi
    kitty
    waybar
    dunst
    matugen
    dolphin
    firefox
    btop
    cava
    qt6ct-kde
    fish
    rust
    ffmpeg
    grim
    slurp
    wl-clipboard
    cliphist
    tesseract
    tesseract-data-tur
    tesseract-data-eng
    zbar
    translate-shell
    playerctl
    pipewire-pulse
    wireplumber
    pavucontrol
    networkmanager
    nm-connection-editor
    blueman
    polkit-kde-agent
    xdg-desktop-portal-hyprland
    xdg-desktop-portal-gtk
    ttf-jetbrains-mono-nerd
    noto-fonts
    breeze-icons
    wlrctl
    curl
    lm_sensors
    jq
)

echo "=== [1/5] Eksik paketler kontrol ediliyor ==="
MISSING=()
for pkg in "${PKGS[@]}"; do
    if ! pacman -Qi "$pkg" >/dev/null 2>&1; then
        MISSING+=("$pkg")
    fi
done

if [ ${#MISSING[@]} -gt 0 ]; then
    echo "Eksik paketler (${#MISSING[@]}): ${MISSING[*]}"
    if [ "$DRY_RUN" = false ]; then
        if [ "$NO_ROOT" = true ]; then
            echo "Uyarı: --no-root modunda paket kurulumu atlandı (sistem genelinde zaten kurulu olmalı)."
        else
            sudo pacman -S --needed --noconfirm "${MISSING[@]}"
        fi
    fi
else
    echo "Tüm gerekli paketler zaten kurulu."
fi

if [ "$DRY_RUN" = true ]; then
    echo "=== [--check] Modu: Dosya ve derleme adımları atlandı ==="
    echo "Kaynak dizini: $SCRIPT_DIR"
    exit 0
fi

echo "=== [2/5] Mevcut ~/.config yedeği alınıyor ==="
mkdir -p "$HOME/.config"
BACKUP_DIR="$HOME/config-yedek-$(date +%Y%m%d-%H%M%S)"
mkdir -p "$BACKUP_DIR"
for item in hypr matugen quickshell swaync rofi wofi kitty waybar dunst btop cava gtk-3.0 gtk-4.0 qt6ct kdeglobals; do
    if [ -e "$HOME/.config/$item" ]; then
        cp -a "$HOME/.config/$item" "$BACKUP_DIR/"
    fi
done
echo "Yedek kaydedildi: $BACKUP_DIR"

echo "=== [3/5] hypr-tools (Rust) kaynak koddan derleniyor ==="
BUILD_DIR="$(mktemp -d /tmp/hypr-tools-build-XXXXXX)"
trap 'rm -rf "$BUILD_DIR"' EXIT
cp -a "$SCRIPT_DIR/hypr-tools" "$BUILD_DIR/hypr-tools"
pushd "$BUILD_DIR/hypr-tools" >/dev/null
cargo test
cargo build --release
popd >/dev/null

echo "=== [4/5] Yapılandırma dosyaları yerleştiriliyor ==="
cp -a "$SCRIPT_DIR/configs/.config/." "$HOME/.config/"
install -Dm755 "$BUILD_DIR/hypr-tools/target/release/hypr-tools" "$HOME/.config/hypr/hypr-tools"

# Replace hardcoded /home/hacker_su with current $HOME for portability
if [ "$HOME" != "/home/hacker_su" ]; then
    find "$HOME/.config" -maxdepth 4 -type f \
        \( -name "*.lua" -o -name "*.json" -o -name "*.jsonc" -o -name "*.toml" -o -name "*.conf" -o -name "*.qml" -o -name "*.rasi" -o -name "*.sh" -o -name "*.css" \) \
        -exec sed -i "s|/home/hacker_su|$HOME|g" {} +
fi

mkdir -p "$HOME/Pictures/temalar" "$HOME/.cache"
if [ -z "$(ls -A "$HOME/Pictures/temalar" 2>/dev/null)" ] && [ -f "$HOME/.config/hypr/duvar.jpeg" ]; then
    cp -a "$HOME/.config/hypr/duvar.jpeg" "$HOME/Pictures/temalar/1.jpeg"
fi

echo "=== [5/5] Sistem sensörü ve servis kontrolleri ==="
if [ "$NO_ROOT" = true ]; then
    echo "--no-root modu: modprobe ve systemctl adımları atlandı."
else
    if modinfo f71882fg >/dev/null 2>&1; then
        if sudo modprobe f71882fg 2>/dev/null; then
            echo "f71882fg" | sudo tee /etc/modules-load.d/f71882fg.conf >/dev/null
            echo "f71882fg sensör sürücüsü etkinleştirildi."
        fi
    fi

    if ! systemctl is-enabled NetworkManager >/dev/null 2>&1; then
        sudo systemctl enable --now NetworkManager || true
    fi
fi

# Generate initial Matugen theme if wall exists
first_wall=$(find "$HOME/Pictures/temalar" -maxdepth 1 -type f \( -iname "*.png" -o -iname "*.jpg" -o -iname "*.jpeg" -o -iname "*.webp" \) | sort | head -n1 || true)
if [ -n "$first_wall" ]; then
    "$HOME/.config/hypr/hypr-tools" tema "$first_wall" >/dev/null 2>&1 || true
fi

echo
echo "Kurulum başarıyla tamamlandı!"
echo "TTY'den masaüstünü başlatmak için: start-hyprland"
