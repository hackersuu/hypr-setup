#!/bin/sh
sed -i 's|active_border = "[^"]*", inactive_border = "[^"]*"|active_border = "rgba({{colors.primary.default.hex_stripped}}ee)", inactive_border = "rgba({{colors.outline_variant.default.hex_stripped}}aa)"|' /home/hacker_su/.config/hypr/hyprland.lua
hyprctl eval 'hl.config({ general = { col = { active_border = "rgba({{colors.primary.default.hex_stripped}}ee)", inactive_border = "rgba({{colors.outline_variant.default.hex_stripped}}aa)" } } })' >/dev/null 2>&1 || true
