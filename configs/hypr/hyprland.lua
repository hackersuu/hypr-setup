-- ============================================================
--  Hyprland (Lua) | Arch | A8-7600 iGPU (VGA) + RX 550 (HDMI)
--  Ana ekran: HDMI-A-2 (ASUS)  |  Yan ekran: VGA-1 (Casper)
-- ============================================================

local mainMod     = "SUPER"
local terminal    = "kitty"
local fileManager = "dolphin"
local browser     = "firefox"
local menu        = "pkill rofi || rofi -show drun"
local lock        = "hyprlock"

-- ------------------------------------------------------------
--  GPU: RX 550 (card2) ana renderer, iGPU (card1) ikinci
--  card numaraları boot'ta değişirse: ls -l /dev/dri/by-path
-- ------------------------------------------------------------
hl.env("AQ_DRM_DEVICES", "/dev/dri/card2:/dev/dri/card1")

-- ------------------------------------------------------------
--  MONİTÖRLER (HDMI solda = ana, VGA sağda = yan)
-- ------------------------------------------------------------
hl.monitor({ output = "HDMI-A-2", mode = "1440x900@60", position = "0x0",    scale = 1 })
hl.monitor({ output = "VGA-1",    mode = "1360x768@60", position = "1440x0", scale = 1 })
hl.monitor({ output = "",         mode = "preferred",   position = "auto",   scale = 1 })

-- Workspace 1-5 ana ekran (HDMI), 6-9 yan ekran (VGA)
-- default = true: HDMI açılışta 1. workspace ile odakta başlar

        -- ------------------------------------------------------------
        --  ORTAM
        -- ------------------------------------------------------------
        hl.env("XCURSOR_SIZE", "24")
hl.env("XCURSOR_THEME", "Bibata-Material-Noir")
hl.env("HYPRCURSOR_THEME", "Bibata-Material-Noir")
        hl.env("HYPRCURSOR_SIZE", "24")
        hl.env("XDG_CURRENT_DESKTOP", "Hyprland")
        hl.env("XDG_SESSION_TYPE", "wayland")
        hl.env("XDG_SESSION_DESKTOP", "Hyprland")
        hl.env("QT_QPA_PLATFORM", "wayland;xcb")
        hl.env("QT_QPA_PLATFORMTHEME", "qt6ct")
        hl.env("GDK_BACKEND", "wayland,x11,*")
        hl.env("MOZ_ENABLE_WAYLAND", "1")
        hl.env("ELECTRON_OZONE_PLATFORM_HINT", "auto")
        hl.env("GTK_THEME", "Adwaita:dark")


        -- ------------------------------------------------------------
        --  AUTOSTART
        -- ------------------------------------------------------------
        hl.on("hyprland.start", function()
        hl.exec_cmd("/usr/lib/polkit-kde-authentication-agent-1")
        hl.exec_cmd("quickshell")
    hl.exec_cmd("hyprsunset")
    hl.exec_cmd("hypridle")
        hl.exec_cmd("awww-daemon")
        hl.exec_cmd("swaync")
        hl.exec_cmd("hyprpaper")
        hl.exec_cmd("wl-paste --type text --watch cliphist store")
        hl.exec_cmd("wl-paste --type image --watch cliphist store")
        hl.exec_cmd("nm-applet --indicator")
        hl.exec_cmd("blueman-applet")
        hl.exec_cmd("kdeconnect-indicator")
        end)

        -- ------------------------------------------------------------
        --  GÖRÜNÜM (hafif blur + saydamlık, eski donanıma uygun)
        -- ------------------------------------------------------------
        hl.config({
            general = {
                gaps_in = 4,
                gaps_out = 8,
                border_size = 2,
                col = { active_border = "rgba(93cdf6ee)", inactive_border = "rgba(41484daa)" },
                layout = "dwindle",
                resize_on_border = true,
            },
            decoration = {
                rounding = 10,
                active_opacity = 0.95,
                inactive_opacity = 1.0,
                blur = {
                    enabled = true,
                    size = 3,
                    passes = 1,
                    new_optimizations = true,
                },
                shadow = { enabled = false },
            },
            animations = { enabled = true },
            misc = {
                disable_hyprland_logo = true,
                disable_splash_rendering = true,
                force_default_wallpaper = 0,
                    mouse_move_enables_dpms = true,
                    key_press_enables_dpms = true,
            },
        })
        hl.config({ dwindle = { preserve_split = true } })
        hl.config({ master  = { new_status = "master" } })

        -- ------------------------------------------------------------
        --  ANİMASYONLAR
        -- ------------------------------------------------------------
        hl.curve("easeOut", { type = "bezier", points = { { 0.16, 1 }, { 0.3, 1 } } })
        hl.curve("smooth",  { type = "bezier", points = { { 0.25, 0.1 }, { 0.25, 1 } } })

        hl.animation({ leaf = "windows",    enabled = true, speed = 4, bezier = "easeOut", style = "popin 85%" })
        hl.animation({ leaf = "windowsOut", enabled = true, speed = 4, bezier = "smooth",  style = "popin 85%" })
        hl.animation({ leaf = "fade",       enabled = true, speed = 4, bezier = "smooth" })
        hl.animation({ leaf = "border",     enabled = true, speed = 6, bezier = "smooth" })
        hl.animation({ leaf = "workspaces", enabled = true, speed = 4, bezier = "easeOut", style = "slide" })

        -- ------------------------------------------------------------
        --  GİRDİ: TÜRKÇE Q KLAVYE
        -- ------------------------------------------------------------
        hl.config({
            input = {
                kb_layout = "tr",
                kb_options = "",
                numlock_by_default = true,
                follow_mouse = 1,
                sensitivity = 0,
                repeat_rate = 35,
                repeat_delay = 250,
                touchpad = { natural_scroll = false },
            },
        })

        -- ------------------------------------------------------------
        --  KISAYOLLAR
        -- ------------------------------------------------------------
        -- Uygulamalar
        hl.bind(mainMod .. " + Return", hl.dsp.exec_cmd(terminal))
        hl.bind(mainMod .. " + E",      hl.dsp.exec_cmd(fileManager))
        hl.bind(mainMod .. " + B",      hl.dsp.exec_cmd(browser))
        hl.bind(mainMod .. " + SHIFT + T", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools tema"))
        hl.bind(mainMod .. " + T", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools tema-menu"))
        hl.bind(mainMod .. " + N", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools gece menu"))
        hl.bind(mainMod .. " + O", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools saydamlik menu"))
        hl.bind(mainMod .. " + SHIFT + O", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools saydamlik toggle"))
        hl.bind(mainMod .. " + CTRL + O", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools saydamlik up"))
        hl.bind(mainMod .. " + ALT + O", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools saydamlik down"))
        hl.bind(mainMod .. " + SHIFT + N", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools gece toggle"))
        hl.bind(mainMod .. " + CTRL + N", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools gece up"))
        hl.bind(mainMod .. " + ALT + N", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools gece down"))
        hl.bind(mainMod .. " + F10", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools parlaklik menu"))
        hl.bind(mainMod .. " + F11", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools parlaklik down"), { repeating = true })
        hl.bind(mainMod .. " + F12", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools parlaklik up"), { repeating = true })
        hl.bind("XF86MonBrightnessDown", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools parlaklik down"), { locked = true, repeating = true })
        hl.bind("XF86MonBrightnessUp",   hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools parlaklik up"),   { locked = true, repeating = true })
        hl.bind(mainMod .. " + SHIFT + question", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools kisayollar"))
        hl.bind(mainMod .. " + SHIFT + asterisk", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools kisayollar"))
        hl.bind(mainMod .. " + R",      hl.dsp.exec_cmd(menu))
        hl.bind(mainMod .. " + SHIFT + L", hl.dsp.exec_cmd(lock))
        hl.bind(mainMod .. " + V",      hl.dsp.exec_cmd("cliphist list | rofi -dmenu -i -p 'Pano' | cliphist decode | wl-copy"))

        -- Güç
        hl.bind(mainMod .. " + Escape", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools power menu"))
        hl.bind(mainMod .. " + SHIFT + P", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools power poweroff"))
        hl.bind(mainMod .. " + SHIFT + R", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools power reboot"))
        hl.bind(mainMod .. " + SHIFT + B", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools power bios"))
        hl.bind(mainMod .. " + SHIFT + S", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools power suspend"))

        -- Pencere
        hl.bind(mainMod .. " + CTRL + Q", hl.dsp.exec_cmd("kill -9 $(hyprctl activewindow -j | jq '.pid')"))
        hl.bind(mainMod .. " + Q",         hl.dsp.window.close())
        hl.bind(mainMod .. " + SHIFT + Q", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools power exit"))
        hl.bind(mainMod .. " + F",         hl.dsp.window.fullscreen())
        hl.bind(mainMod .. " + Space",     hl.dsp.window.float({ action = "toggle" }))
        hl.bind(mainMod .. " + P",         hl.dsp.window.pseudo())
        hl.bind(mainMod .. " + Y",         hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools pin"))




        hl.bind(mainMod .. " + X",         hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools ocr"))
        hl.bind(mainMod .. " + SHIFT + X", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools qr"))
        hl.bind(mainMod .. " + A",         hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools ceviri tr"))
        hl.bind(mainMod .. " + S",         hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools hesap"))
        hl.bind(mainMod .. " + F9",        hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools timer"))
        hl.bind(mainMod .. " + I",         hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools net"))
        hl.bind(mainMod .. " + SHIFT + W", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools web"))
        hl.bind(mainMod .. " + F7",        hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools health"))
        hl.bind(mainMod .. " + F8",        hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools update"))
        hl.bind(mainMod .. " + ALT + W",   hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools wifi"))
        hl.bind(mainMod .. " + ALT + B",   hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools bt"))
        hl.bind(mainMod .. " + SHIFT + A", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools ceviri en"))
for _, d in ipairs({"left","right","up","down"}) do hl.bind(mainMod .. " + SHIFT + " .. d, hl.dsp.window.move({ direction = d })) end

        -- Odak (ok tuşları + vim)
        hl.bind(mainMod .. " + left",  hl.dsp.focus({ direction = "left" }))
        hl.bind(mainMod .. " + right", hl.dsp.focus({ direction = "right" }))
        hl.bind(mainMod .. " + up",    hl.dsp.focus({ direction = "up" }))
        hl.bind(mainMod .. " + down",  hl.dsp.focus({ direction = "down" }))
        hl.bind(mainMod .. " + H",     hl.dsp.focus({ direction = "left" }))
        hl.bind(mainMod .. " + J",     hl.dsp.focus({ direction = "down" }))
        hl.bind(mainMod .. " + K",     hl.dsp.focus({ direction = "up" }))
hl.bind(mainMod .. " + L", hl.dsp.focus({ direction = "right" }))

        -- Monitörler arası
        hl.bind(mainMod .. " + comma",          hl.dsp.focus({ monitor = "l" }))
        hl.bind(mainMod .. " + period",         hl.dsp.focus({ monitor = "r" }))
        hl.bind(mainMod .. " + SHIFT + comma",  hl.dsp.workspace.move({ monitor = "l" }))
        hl.bind(mainMod .. " + SHIFT + period", hl.dsp.workspace.move({ monitor = "r" }))


            -- Mouse ile taşı / boyutlandır
            hl.bind(mainMod .. " + mouse:272", hl.dsp.window.drag(),   { mouse = true })
            hl.bind(mainMod .. " + mouse:273", hl.dsp.window.resize(), { mouse = true })

            -- Ekran görüntüsü
hl.bind("Print", hl.dsp.exec_cmd("hyprshot -m output --clipboard-only"))
hl.bind("SHIFT + Print", hl.dsp.exec_cmd("hyprshot -m region --clipboard-only"))
hl.bind("ALT + Print",   hl.dsp.exec_cmd("hyprshot -m window --clipboard-only"))
hl.bind(mainMod .. " + Print", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools ss"))

            -- Ses / medya
            hl.bind("XF86AudioRaiseVolume", hl.dsp.exec_cmd("wpctl set-volume -l 1 @DEFAULT_AUDIO_SINK@ 5%+"), { locked = true, repeating = true })
            hl.bind("XF86AudioLowerVolume", hl.dsp.exec_cmd("wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%-"),      { locked = true, repeating = true })
            hl.bind("XF86AudioMute",        hl.dsp.exec_cmd("wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle"),     { locked = true })
            hl.bind("XF86AudioPlay",        hl.dsp.exec_cmd("playerctl play-pause"), { locked = true })
            hl.bind("XF86AudioNext",        hl.dsp.exec_cmd("playerctl next"),       { locked = true })
            hl.bind("XF86AudioPrev",        hl.dsp.exec_cmd("playerctl previous"),   { locked = true })

            -- ------------------------------------------------------------
            --  PENCERE KURALLARI
            -- ------------------------------------------------------------
            hl.window_rule({ name = "float-pavucontrol", match = { class = "pavucontrol" },                      float = true })
            hl.window_rule({ name = "float-nm-editor",   match = { class = "nm-connection-editor" },             float = true })
            hl.window_rule({ name = "float-polkit",      match = { class = "polkit-kde-authentication-agent-1" }, float = true })

            -- Terminal biraz daha saydam
            -- Video/tarayıcıda saydamlık olmasın istersen:
            hl.window_rule({ name = "firefox-opaque", match = { class = "firefox" }, opacity = "1.0 0.95" })


hl.workspace_rule({ workspace = "1", monitor = "HDMI-A-2", persistent = true, default = true })
for i = 2, 5 do
    hl.workspace_rule({ workspace = tostring(i), monitor = "HDMI-A-2", persistent = true })
end
hl.workspace_rule({ workspace = "6", monitor = "VGA-1", persistent = true, default = true })
for i = 7, 9 do
    hl.workspace_rule({ workspace = tostring(i), monitor = "VGA-1", persistent = true })
end

for i = 1, 9 do
    hl.bind(mainMod .. " + " .. i, hl.dsp.focus({ workspace = i }))
    hl.bind(mainMod .. " + SHIFT + " .. i, hl.dsp.window.move({ workspace = i }))
end

for i = 1, 4 do
    hl.bind(mainMod .. " + CTRL + " .. i, hl.dsp.focus({ workspace = i + 5 }))
    hl.bind(mainMod .. " + CTRL + SHIFT + " .. i, hl.dsp.window.move({ workspace = i + 5 }))
end

-- Klavye ile fare kontrolü

local mv = "/home/hacker_su/.config/hypr/hypr-tools mouse "

hl.bind(mainMod .. " + ALT + left",  hl.dsp.exec_cmd(mv .. "left"),  { repeating = true })
hl.bind(mainMod .. " + ALT + right", hl.dsp.exec_cmd(mv .. "right"), { repeating = true })
hl.bind(mainMod .. " + ALT + up",    hl.dsp.exec_cmd(mv .. "up"),    { repeating = true })
hl.bind(mainMod .. " + ALT + down",  hl.dsp.exec_cmd(mv .. "down"),  { repeating = true })

hl.bind(mainMod .. " + ALT + H", hl.dsp.exec_cmd(mv .. "left"),  { repeating = true })
hl.bind(mainMod .. " + ALT + J", hl.dsp.exec_cmd(mv .. "down"),  { repeating = true })
hl.bind(mainMod .. " + ALT + K", hl.dsp.exec_cmd(mv .. "up"),    { repeating = true })
hl.bind(mainMod .. " + ALT + L", hl.dsp.exec_cmd(mv .. "right"), { repeating = true })


hl.config({ cursor = { no_hardware_cursors = 1 } })
hl.bind(mainMod .. " + ALT + U", hl.dsp.exec_cmd("wlrctl pointer click left"))
hl.bind(mainMod .. " + ALT + code:31", hl.dsp.exec_cmd("wlrctl pointer click right"))
hl.window_rule({ name = "dropterm", match = { class = "dropterm" }, workspace = "special:term", float = true })
hl.bind(mainMod .. " + Z", hl.dsp.exec_cmd("/home/hacker_su/.config/hypr/hypr-tools dropterm"))
hl.bind(mainMod .. " + W", hl.dsp.window.float({ action = "toggle" }))
local rs = { H = {-40, 0}, J = {0, 40}, K = {0, -40}, L = {40, 0} }
for k, v in pairs(rs) do
    hl.bind(mainMod .. " + CTRL + " .. k, hl.dsp.window.resize({ x = v[1], y = v[2], relative = true }), { repeating = true })
end
hl.bind(mainMod .. " + G", hl.dsp.group.toggle())
hl.bind(mainMod .. " + Tab", hl.dsp.group.next())
hl.bind(mainMod .. " + CTRL + Print", hl.dsp.exec_cmd("grim ~/Pictures/ss-$(date +%s).png"))
hl.bind(mainMod .. " + C", hl.dsp.exec_cmd("kitty cava"))

hl.layer_rule({
    name = "glass-layers",
    match = { namespace = "^(waybar|swaync-control-center|swaync-notification-window|wofi|rofi)$" },
    blur = true,
    blur_popups = true,
    ignore_alpha = 0.2,
})
