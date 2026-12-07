# hypr-setup

Arch Linux + Hyprland (Lua) masaüstü yapılandırması ve sıfır bağımlılıklı **Rust** yardımcı aracı (`hypr-tools`).

## İçindekiler
- `hypr-tools/`: Tema yöneticisi, Rofi menüleri, saydamlık/gece ışığı/parlaklık kontrolü, OCR, QR okuyucu, çeviri, hesap makinesi, zamanlayıcı, ağ/sağlık özeti ve sistem istatistikleri (`std`-only Rust).
- `configs/`: `hypr`, `quickshell`, `matugen`, `swaync`, `rofi`, `wofi`, `kitty`, `waybar`, `dunst`, `btop`, `cava`, `gtk-3.0`, `gtk-4.0`, `qt6ct`, `kdeglobals` ayarları.
- `install.sh`: Eksik Arch paketlerini kurar, mevcut `~/.config` yedeğini alır, `hypr-tools`'u kaynak koddan derler ve tüm ayarları yerleştirir.

## Kurulum
```bash
./install.sh
```
Rootsuz (`sudo` olmadan) yalnızca derleme ve `~/.config` kurulumu için:
```bash
./install.sh --no-root
```

> **Not:** `configs/hypr/hyprland.lua` içindeki monitör (`HDMI-A-2`, `VGA-1`) ve `AQ_DRM_DEVICES` satırlarını kendi donanımına göre düzenleyebilirsin.
