use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn home_dir() -> PathBuf {
    PathBuf::from(env::var("HOME").unwrap_or_else(|_| "/home/hacker_su".into()))
}

fn read_trimmed(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

fn write_str(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, content);
}

fn notify(timeout_ms: u32, title: &str, body: &str) {
    let _ = Command::new("notify-send")
        .arg("-t")
        .arg(timeout_ms.to_string())
        .arg(title)
        .arg(body)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

fn notify_icon(timeout_ms: u32, icon: &str, title: &str, body: &str) {
    let _ = Command::new("notify-send")
        .arg("-t")
        .arg(timeout_ms.to_string())
        .arg("-i")
        .arg(icon)
        .arg(title)
        .arg(body)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

fn rofi_dmenu(input: &str, args: &[&str]) -> Option<String> {
    let ok = Command::new("pgrep")
        .args(["-x", "rofi"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if ok {
        let _ = Command::new("pkill").args(["-x", "rofi"]).status();
        return None;
    }
    let mut child = Command::new("rofi")
        .arg("-dmenu")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(input.as_bytes());
    }
    let out = child.wait_with_output().ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

fn dmenu(input: &str, prompt: &str, extra_args: &[&str]) -> Option<String> {
    let mut args = vec!["-i", "-p", prompt];
    args.extend_from_slice(extra_args);
    rofi_dmenu(input, &args)
}

fn wl_copy(text: &str) {
    if let Ok(mut child) = Command::new("wl-copy")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(text.as_bytes());
        }
        let _ = child.wait();
    }
}

fn wl_paste() -> Option<String> {
    for args in [&["--no-newline"][..], &["-p", "--no-newline"][..]] {
        if let Ok(out) = Command::new("wl-paste").args(args).output()
            && out.status.success()
        {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !s.is_empty() {
                return Some(s);
            }
        }
    }
    None
}

fn ensure_hyprsunset() {
    let running = Command::new("pgrep")
        .args(["-x", "hyprsunset"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !running {
        let _ = Command::new("setsid")
            .arg("hyprsunset")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        thread::sleep(Duration::from_millis(300));
    }
}

fn collect_wallpapers(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file()
                && let Some(ext) = p.extension().and_then(|e| e.to_str())
            {
                let ext = ext.to_ascii_lowercase();
                if matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp") {
                    files.push(p);
                }
            }
        }
    }
    files.sort();
    files
}

fn replace_path_line(file: &Path, new_path: &str) {
    if let Ok(content) = fs::read_to_string(file) {
        let updated: Vec<String> = content
            .lines()
            .map(|line| {
                if line.starts_with("    path = ") {
                    format!("    path = {new_path}")
                } else {
                    line.to_string()
                }
            })
            .collect();
        let _ = fs::write(file, updated.join("\n") + "\n");
    }
}

fn cmd_tema(target: Option<&str>) {
    let home = home_dir();
    let dir = home.join("Pictures/temalar");
    let idx_file = home.join(".cache/tema-idx");
    let files = collect_wallpapers(&dir);
    if files.is_empty() {
        return;
    }

    let chosen = if let Some(t) = target {
        let tp = PathBuf::from(t);
        if tp.is_file() {
            if let Some(pos) = files.iter().position(|p| p == &tp) {
                write_str(&idx_file, &pos.to_string());
            }
            tp
        } else {
            return;
        }
    } else {
        let prev = read_trimmed(&idx_file)
            .and_then(|s| s.parse::<usize>().ok())
            .map(|i| (i + 1) % files.len())
            .unwrap_or(0);
        write_str(&idx_file, &prev.to_string());
        files[prev].clone()
    };

    let base = chosen
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("tema");
    let chosen_str = chosen.to_string_lossy().to_string();
    let thumb = home.join(".cache/tema-thumbs").join(format!("{base}.png"));
    let matugen_src = if thumb.is_file() {
        thumb.to_string_lossy().to_string()
    } else {
        chosen_str.clone()
    };

    // Run wallpaper switch, config persistence, and matugen in parallel
    thread::scope(|s| {
        s.spawn(|| {
            let _ = Command::new("hyprctl")
                .args(["hyprpaper", "wallpaper", &format!(",{chosen_str}")])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        });
        s.spawn(|| {
            replace_path_line(&home.join(".config/hypr/hyprpaper.conf"), &chosen_str);
            replace_path_line(&home.join(".config/hypr/hyprlock.conf"), &chosen_str);
        });
        s.spawn(|| {
            if base == "3.jpeg" {
                let _ = Command::new("matugen")
                    .args([
                        "-q",
                        "color",
                        "hex",
                        "#808080",
                        "-t",
                        "scheme-monochrome",
                        "-m",
                        "dark",
                    ])
                    .status();
            } else {
                let _ = Command::new("matugen")
                    .args([
                        "-q",
                        "-r",
                        "nearest",
                        "image",
                        &matugen_src,
                        "-m",
                        "dark",
                        "--source-color-index",
                        "0",
                    ])
                    .status();
            }
        });
    });

    // Reload all themed apps in parallel
    thread::scope(|s| {
        s.spawn(|| {
            let _ = Command::new("pkill").args(["-SIGUSR2", "waybar"]).status();
        });
        s.spawn(|| {
            let _ = Command::new("swaync-client")
                .arg("-rs")
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        });
        s.spawn(|| {
            let _ = Command::new("pkill").args(["-SIGUSR1", "kitty"]).status();
        });
        s.spawn(|| {
            let _ = Command::new("pkill").args(["-SIGUSR1", "cava"]).status();
        });
        s.spawn(|| {
            let border_sh = home.join(".cache/hypr-border.sh");
            if border_sh.is_file() {
                let _ = Command::new("sh").arg(border_sh).status();
            }
        });
    });

    let notif_icon = if thumb.is_file() {
        thumb.to_string_lossy().to_string()
    } else {
        chosen_str.clone()
    };
    notify_icon(2500, &notif_icon, "Tema Değişti", base);
}

fn ensure_thumb(src: &Path, dst: &Path) {
    let needs = match (fs::metadata(src), fs::metadata(dst)) {
        (Ok(sm), Ok(dm)) => sm.modified().ok() > dm.modified().ok(),
        (Ok(_), Err(_)) => true,
        _ => false,
    };
    if !needs {
        return;
    }
    let _ = Command::new("ffmpeg")
        .args([
            "-y",
            "-v",
            "error",
            "-i",
            &src.to_string_lossy(),
            "-vf",
            "scale=320:180:force_original_aspect_ratio=increase:flags=lanczos,crop=320:180",
            "-frames:v",
            "1",
            &dst.to_string_lossy(),
        ])
        .status();
}

fn cmd_tema_menu() {
    let home = home_dir();
    let dir = home.join("Pictures/temalar");
    let tdir = home.join(".cache/tema-thumbs");
    let _ = fs::create_dir_all(&tdir);

    let files = collect_wallpapers(&dir);
    let cur_base = fs::read_to_string(home.join(".config/hypr/hyprpaper.conf"))
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("    path = "))
                .map(|l| l.trim_start_matches("    path = ").trim().to_string())
        })
        .and_then(|p| Path::new(&p).file_name().map(|n| n.to_string_lossy().to_string()))
        .unwrap_or_default();

    let mut input = String::with_capacity(files.len() * 80);
    for f in &files {
        let base = f.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let thumb = tdir.join(format!("{base}.png"));
        ensure_thumb(f, &thumb);
        let label = if base == cur_base {
            format!("★ {base} (Aktif)")
        } else {
            base.to_string()
        };
        if thumb.is_file() {
            input.push_str(&format!("{label}\0icon\x1f{}\n", thumb.to_string_lossy()));
        } else {
            input.push_str(&format!("{label}\n"));
        }
    }

    let grid_theme = home.join(".config/rofi/tema-grid.rasi");
    let grid_str = grid_theme.to_string_lossy().to_string();
    if let Some(chosen) = rofi_dmenu(&input, &["-i", "-p", "Tema Seç", "-theme", &grid_str]) {
        let name = chosen
            .trim_start_matches("★ ")
            .trim_end_matches(" (Aktif)");
        let target = dir.join(name);
        if target.is_file() {
            cmd_tema(Some(&target.to_string_lossy()));
        }
    }
}

fn cmd_saydamlik(action: &str, arg: Option<&str>) {
    let home = home_dir();
    let state_file = home.join(".cache/saydamlik-op");
    let cur: f64 = read_trimmed(&state_file)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.95);

    let apply = |op: f64, silent: bool| {
        let op_str = format!("{op:.2}");
        write_str(&state_file, &op_str);
        let lua = format!(
            "hl.config({{ decoration = {{ active_opacity = {op_str}, inactive_opacity = {op_str}, blur = {{ enabled = true, size = 6, passes = 2 }} }} }})"
        );
        let _ = Command::new("hyprctl")
            .args(["eval", &lua])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        if !silent {
            let pct = (op * 100.0).round() as i32;
            notify(
                1500,
                "Saydamlık",
                &format!("Opaklık: %{pct} (Buzlu cam açık)"),
            );
        }
    };

    match action {
        "set" => {
            if let Some(v) = arg.and_then(|s| s.parse::<f64>().ok()) {
                apply((v / 100.0).clamp(0.50, 1.00), true);
            }
        }
        "toggle" => {
            if (cur - 1.0).abs() < 0.01 {
                apply(0.88, false);
            } else {
                apply(1.00, false);
            }
        }
        "up" => apply((cur + 0.05).min(1.00), false),
        "down" => apply((cur - 0.05).max(0.50), false),
        _ => {
            let pct = (cur * 100.0).round() as i32;
            let prompt = format!("Saydamlık (Şu an: %{pct})");
            let list = "Opak (%100)\nHafif Saydam (%95)\nDengeli Saydam (%88)\nÇok Saydam (%78)\n";
            if let Some(choice) = dmenu(list, &prompt, &[]) {
                if choice.contains("100") {
                    apply(1.00, false);
                } else if choice.contains("95") {
                    apply(0.95, false);
                } else if choice.contains("88") {
                    apply(0.88, false);
                } else if choice.contains("78") {
                    apply(0.78, false);
                }
            }
        }
    }
}

fn cmd_gece(action: &str) {
    let home = home_dir();
    let state_file = home.join(".cache/gece-isigi-pct");
    let last_file = home.join(".cache/gece-isigi-last");
    let cur: i32 = read_trimmed(&state_file)
        .and_then(|s| s.parse().ok())
        .unwrap_or(40);
    let mut last: i32 = read_trimmed(&last_file)
        .and_then(|s| s.parse().ok())
        .unwrap_or(50);
    if last <= 0 {
        last = 50;
    }

    let apply = |pct: i32| {
        let pct = pct.clamp(0, 100);
        ensure_hyprsunset();
        write_str(&state_file, &pct.to_string());
        if pct == 0 {
            let _ = Command::new("hyprctl")
                .args(["hyprsunset", "identity"])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
            notify(1500, "Gece Işığı", "Kapalı (%0)");
        } else {
            write_str(&last_file, &pct.to_string());
            let temp = 6500 - (pct * 40);
            let _ = Command::new("hyprctl")
                .args(["hyprsunset", "temperature", &temp.to_string()])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
            notify(1500, "Gece Işığı", &format!("%{pct} ({temp}K)"));
        }
    };

    match action {
        "toggle" => apply(if cur == 0 { last } else { 0 }),
        "up" => apply(cur + 10),
        "down" => apply(cur - 10),
        _ => {
            let prompt = format!("Gece Işığı (Şu an: %{cur})");
            let list = "Kapalı (%0)\n%20 (Hafif)\n%40 (Orta)\n%60 (Sıcak)\n%80 (Koyu Sıcak)\n%100 (Maksimum)\n";
            if let Some(choice) = dmenu(list, &prompt, &[]) {
                if choice.contains("%0") {
                    apply(0);
                } else if choice.contains("%20") {
                    apply(20);
                } else if choice.contains("%40") {
                    apply(40);
                } else if choice.contains("%60") {
                    apply(60);
                } else if choice.contains("%80") {
                    apply(80);
                } else if choice.contains("%100") {
                    apply(100);
                }
            }
        }
    }
}

fn cmd_parlaklik(action: &str, arg: Option<&str>) {
    let home = home_dir();
    let state_file = home.join(".cache/parlaklik-pct");
    let cur: i32 = read_trimmed(&state_file)
        .and_then(|s| s.parse().ok())
        .unwrap_or(100);

    let apply = |pct: i32, silent: bool| {
        let pct = pct.clamp(20, 150);
        ensure_hyprsunset();
        write_str(&state_file, &pct.to_string());
        let _ = Command::new("hyprctl")
            .args(["hyprsunset", "gamma", &pct.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        if !silent {
            notify(1200, "Parlaklık", &format!("%{pct}"));
        }
    };

    match action {
        "set" => {
            if let Some(v) = arg.and_then(|s| s.parse::<f64>().ok()) {
                apply(v.round() as i32, true);
            }
        }
        "up" => apply(cur + 10, false),
        "down" => apply(cur - 10, false),
        _ => {
            let prompt = format!("Parlaklık (Şu an: %{cur})");
            let list = "%40 (Çok Kısık)\n%60 (Kısık)\n%80 (Orta)\n%100 (Normal)\n%120 (Parlak)\n%150 (Maksimum)\n";
            if let Some(choice) = dmenu(list, &prompt, &[]) {
                if choice.contains("%40") {
                    apply(40, false);
                } else if choice.contains("%60") {
                    apply(60, false);
                } else if choice.contains("%80") {
                    apply(80, false);
                } else if choice.contains("%100") {
                    apply(100, false);
                } else if choice.contains("%120") {
                    apply(120, false);
                } else if choice.contains("%150") {
                    apply(150, false);
                }
            }
        }
    }
}

fn json_bool_field(json: &str, key: &str) -> bool {
    let pat = format!("\"{key}\":");
    if let Some(pos) = json.find(&pat) {
        let rest = json[pos + pat.len()..].trim_start();
        return rest.starts_with("true");
    }
    false
}

fn cmd_pin() {
    let out = match Command::new("hyprctl")
        .args(["activewindow", "-j"])
        .output()
    {
        Ok(o) => String::from_utf8_lossy(&o.stdout).to_string(),
        Err(_) => return,
    };
    let is_float = json_bool_field(&out, "floating");
    let is_pinned = json_bool_field(&out, "pinned");

    if is_pinned {
        let _ = Command::new("hyprctl")
            .args(["dispatch", "hl.dsp.window.pin()"])
            .stdout(Stdio::null())
            .status();
        notify(1500, "Pencere", "Sabitleme kaldırıldı");
    } else {
        if !is_float {
            let _ = Command::new("hyprctl")
                .args(["dispatch", "hl.dsp.window.float({ action = 'toggle' })"])
                .stdout(Stdio::null())
                .status();
        }
        let _ = Command::new("hyprctl")
            .args(["dispatch", "hl.dsp.window.pin()"])
            .stdout(Stdio::null())
            .status();
        notify(1500, "Pencere", "Tüm çalışma alanlarına sabitlendi");
    }
}

fn cmd_power(action: &str) {
    if action == "menu" {
        let list = "\
󰌾  Ekranı Kilitle
󰤄  Uyku Modu
󰍃  Hyprland'dan Çık
󰜉  Yeniden Başlat
󰒓  BIOS / UEFI
󰐥  Bilgisayarı Kapat
";
        let Some(choice) = dmenu(list, "Güç & Oturum", &[]) else {
            return;
        };
        if choice.contains("Kilitle") {
            let _ = Command::new("setsid")
                .arg("hyprlock")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
        } else if choice.contains("Uyku") {
            cmd_power("suspend");
        } else if choice.contains("Çık") {
            cmd_power("exit");
        } else if choice.contains("Yeniden") {
            cmd_power("reboot");
        } else if choice.contains("BIOS") {
            cmd_power("bios");
        } else if choice.contains("Kapat") {
            cmd_power("poweroff");
        }
        return;
    }

    let (prompt, is_exit, args): (&str, bool, &[&str]) = match action {
        "poweroff" => ("Bilgisayarı kapatmak istediğine emin misin?", false, &["poweroff"]),
        "reboot" => ("Yeniden başlatmak istediğine emin misin?", false, &["reboot"]),
        "bios" => (
            "BIOS/UEFI kurulumuna girmek istediğine emin misin?",
            false,
            &["reboot", "--firmware-setup"],
        ),
        "suspend" => ("Uyku moduna geçmek istediğine emin misin?", false, &["suspend"]),
        "exit" => ("Hyprland oturumundan çıkmak istediğine emin misin?", true, &[]),
        _ => return,
    };
    if let Some(choice) = dmenu("Hayır\nEvet\n", prompt, &[])
        && choice == "Evet"
    {
        if is_exit {
            let ok = Command::new("hyprctl")
                .args(["dispatch", "hl.dsp.exit()"])
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if !ok {
                let _ = Command::new("uwsm").arg("stop").status();
            }
        } else {
            let _ = Command::new("systemctl").args(args).status();
        }
    }
}

fn cmd_kisayollar() {
    let list = "\
Super + Enter            │ Terminal (Kitty)
Super + E                │ Dosya Yöneticisi (Dolphin)
Super + B                │ Tarayıcı (Firefox)
Super + R                │ Uygulama Menüsü (Wofi)
Super + V                │ Pano Geçmişi (Cliphist)
Super + Z                │ Açılır Terminal (Dropterm)
Super + C                │ Ses Görselleştirici (Cava)
Super + T                │ Tema Seçme Menüsü (Görsel Galeri)
Super + Shift + T        │ Sonraki Temaya Geç
Super + Shift + L        │ Ekranı Kilitle (Hyprlock)
Super + ?                │ Bu Kısayol Rehberi
Super + N                │ Gece Işığı Yüzde Menüsü
Super + Shift + N        │ Gece Işığı Aç / Kapat
Super + Ctrl / Alt + N   │ Gece Işığı +%10 / -%10
Super + O                │ Saydamlık Menüsü
Super + Shift + O        │ Saydam (%88) / Opak (%100)
Super + Ctrl / Alt + O   │ Saydamlık +%5 / -%5
Super + F10              │ Ekran Parlaklığı Menüsü
Super + F11 / F12        │ Ekran Parlaklığı -%10 / +%10
Super + S                │ Hızlı Hesap Makinesi (Wofi)
Super + F7               │ Sistem Sağlık & Sıcaklık Özeti
Super + F8               │ Sistem Güncelleme & Önbellek Menüsü
Super + F9               │ Hızlı Zamanlayıcı / Sayaç
Super + Shift + W        │ Hızlı Web / YouTube / ArchWiki Arama
Super + I                │ Ağ / IP & Ping Özeti
Super + Alt + W          │ Rofi Wi-Fi Bağlantı Menüsü
Super + Alt + B          │ Bluetooth Hızlı Menü
Super + X                │ Ekrandan Yazı Kopyala (OCR - TR/EN)
Super + Shift + X        │ Ekrandan QR Kod Oku
Super + A                │ Panodaki Metni Türkçeye Çevir
Super + Shift + A        │ Panodaki Metni İngilizceye Çevir
─────────────────────────┼──────────────────────────────────────
Super + Escape           │ Tekli Güç & Oturum Menüsü
Super + Shift + P        │ Bilgisayarı Kapat (Onaylı)
Super + Shift + R        │ Yeniden Başlat (Onaylı)
Super + Shift + B        │ BIOS'a Gir (Onaylı)
Super + Shift + S        │ Uyku Modu (Onaylı)
─────────────────────────┼──────────────────────────────────────
Super + Q                │ Pencereyi Kapat
Super + Ctrl + Q         │ Pencereyi Zorla Kapat (kill -9)
Super + Shift + Q        │ Hyprland'dan Çık (Onaylı)
Super + F                │ Tam Ekran
Super + Space / W        │ Yüzer (Float) Pencere Aç/Kapat
Super + P                │ Pseudo Döşeme
Super + Y                │ Pencereyi Sabitle (PiP / Tüm Alanlar)
Super + G                │ Pencere Grubu Aç/Kapat
Super + Tab              │ Gruptaki Sonraki Pencere
─────────────────────────┼──────────────────────────────────────
Super + Oklar / H J K L  │ Pencere Odağını Değiştir
Super + Shift + Oklar    │ Pencereyi Taşı
Super + Ctrl + H J K L   │ Pencereyi Boyutlandır
Super + Sol Tık          │ Pencereyi Sürükle
Super + Sağ Tık          │ Pencereyi Boyutlandır
─────────────────────────┼──────────────────────────────────────
Super + 1..9             │ Çalışma Alanına Git (1-5 Ana, 6-9 Yan)
Super + Shift + 1..9     │ Pencereyi Çalışma Alanına Taşı
Super + Ctrl + 1..4      │ Yan Monitör Çalışma Alanları (6-9)
Super + , / .            │ Sol / Sağ Monitöre Odaklan
Super + Shift + , / .    │ Çalışma Alanını Diğer Monitöre Taşı
─────────────────────────┼──────────────────────────────────────
Print                    │ Tam Ekran Görüntüsü (Panoya)
Shift + Print            │ Bölge Ekran Görüntüsü (Panoya)
Alt + Print              │ Aktif Pencere Ekran Görüntüsü (Panoya)
Super + Print            │ Ekran Görüntüsü Aracı (ss)
Super + Ctrl + Print     │ Ekran Görüntüsünü ~/Pictures'a Kaydet
Super + Alt + Ok / HJKL  │ Klavye ile Fare İmleci
Super + Alt + U / I      │ Klavye ile Sol / Sağ Tık
";
    let _ = dmenu(list, "Kısayollar (Ara)", &[]);
}

struct ExprParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> ExprParser<'a> {
    fn new(s: &'a str) -> Self {
        Self {
            bytes: s.as_bytes(),
            pos: 0,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.skip_ws();
        self.bytes.get(self.pos).copied()
    }

    fn parse_expr(&mut self) -> Result<f64, ()> {
        let mut val = self.parse_term()?;
        while let Some(c) = self.peek() {
            if c == b'+' {
                self.pos += 1;
                val += self.parse_term()?;
            } else if c == b'-' {
                self.pos += 1;
                val -= self.parse_term()?;
            } else {
                break;
            }
        }
        Ok(val)
    }

    fn parse_term(&mut self) -> Result<f64, ()> {
        let mut val = self.parse_power()?;
        while let Some(c) = self.peek() {
            if c == b'*' {
                self.pos += 1;
                val *= self.parse_power()?;
            } else if c == b'/' {
                self.pos += 1;
                let rhs = self.parse_power()?;
                if rhs == 0.0 {
                    return Err(());
                }
                val /= rhs;
            } else {
                break;
            }
        }
        Ok(val)
    }

    fn parse_power(&mut self) -> Result<f64, ()> {
        let base = self.parse_unary()?;
        if let Some(b'^') = self.peek() {
            self.pos += 1;
            let exp = self.parse_power()?;
            Ok(base.powf(exp))
        } else {
            Ok(base)
        }
    }

    fn parse_unary(&mut self) -> Result<f64, ()> {
        match self.peek() {
            Some(b'+') => {
                self.pos += 1;
                self.parse_unary()
            }
            Some(b'-') => {
                self.pos += 1;
                Ok(-self.parse_unary()?)
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Result<f64, ()> {
        let mut val = self.parse_primary()?;
        while let Some(b'%') = self.peek() {
            self.pos += 1;
            val /= 100.0;
        }
        Ok(val)
    }

    fn parse_primary(&mut self) -> Result<f64, ()> {
        match self.peek() {
            Some(b'(') => {
                self.pos += 1;
                let v = self.parse_expr()?;
                if self.peek() != Some(b')') {
                    return Err(());
                }
                self.pos += 1;
                Ok(v)
            }
            Some(c) if c.is_ascii_digit() || c == b'.' => {
                let start = self.pos;
                while self.pos < self.bytes.len()
                    && (self.bytes[self.pos].is_ascii_digit() || self.bytes[self.pos] == b'.')
                {
                    self.pos += 1;
                }
                let s = std::str::from_utf8(&self.bytes[start..self.pos]).map_err(|_| ())?;
                s.parse::<f64>().map_err(|_| ())
            }
            Some(c) if c.is_ascii_alphabetic() => {
                let start = self.pos;
                while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_alphanumeric() {
                    self.pos += 1;
                }
                let ident = std::str::from_utf8(&self.bytes[start..self.pos])
                    .map_err(|_| ())?
                    .to_ascii_lowercase();
                if ident == "pi" {
                    return Ok(std::f64::consts::PI);
                }
                if ident == "e" {
                    return Ok(std::f64::consts::E);
                }
                if self.peek() != Some(b')') && self.peek() == Some(b'(') {
                    self.pos += 1;
                    let arg = self.parse_expr()?;
                    if self.peek() != Some(b')') {
                        return Err(());
                    }
                    self.pos += 1;
                    return match ident.as_str() {
                        "sqrt" => Ok(arg.sqrt()),
                        "sin" => Ok(arg.sin()),
                        "cos" => Ok(arg.cos()),
                        "tan" => Ok(arg.tan()),
                        "abs" => Ok(arg.abs()),
                        "round" => Ok(arg.round()),
                        "ln" => Ok(arg.ln()),
                        "log" => Ok(arg.log10()),
                        _ => Err(()),
                    };
                }
                Err(())
            }
            _ => Err(()),
        }
    }
}

pub fn eval_math(expr: &str) -> Result<String, ()> {
    let normalized = expr
        .trim()
        .trim_end_matches('=')
        .replace(',', ".")
        .replace("**", "^")
        .replace('×', "*")
        .replace('÷', "/");
    let mut p = ExprParser::new(&normalized);
    let val = p.parse_expr()?;
    if p.peek().is_some() || !val.is_finite() {
        return Err(());
    }
    if (val - val.round()).abs() < 1e-9 && val.abs() < 1e15 {
        Ok(format!("{}", val.round() as i64))
    } else {
        let s = format!("{val:.6}");
        Ok(s.trim_end_matches('0').trim_end_matches('.').to_string())
    }
}

fn cmd_hesap() {
    if let Some(expr) = dmenu(
        "",
        "Hesapla (ör: 250*1.18)",
        &["-l", "0", "-theme-str", "listview { enabled: false; }"],
    ) {
        match eval_math(&expr) {
            Ok(res) => {
                wl_copy(&res);
                notify(
                    2500,
                    &format!("Hesap: {expr}"),
                    &format!("Sonuç: {res} (Panoya kopyalandı)"),
                );
            }
            Err(_) => {
                notify(2000, "Hesap Makinesi", &format!("Geçersiz ifade: {expr}"));
            }
        }
    }
}

fn slurp_region() -> Option<String> {
    let out = Command::new("slurp").output().ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

fn temp_png_path(prefix: &str) -> PathBuf {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    PathBuf::from(format!("/tmp/{prefix}-{ts}.png"))
}

fn cmd_ocr() {
    let Some(region) = slurp_region() else {
        return;
    };
    let tmp = temp_png_path("ocr");
    let _ = Command::new("grim")
        .args(["-g", &region, &tmp.to_string_lossy()])
        .status();
    let text = Command::new("tesseract")
        .args([&tmp.to_string_lossy(), "stdout", "-l", "tur+eng", "--psm", "6"])
        .stderr(Stdio::null())
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    let _ = fs::remove_file(&tmp);

    if text.is_empty() {
        notify(2000, "OCR", "Seçilen alanda yazı bulunamadı");
    } else {
        wl_copy(&text);
        let preview: String = text.replace('\n', " ").chars().take(120).collect();
        notify(2500, "OCR Panoya Kopyalandı", &preview);
    }
}

fn cmd_qr() {
    let Some(region) = slurp_region() else {
        return;
    };
    let tmp = temp_png_path("qr");
    let _ = Command::new("grim")
        .args(["-g", &region, &tmp.to_string_lossy()])
        .status();
    let data = Command::new("zbarimg")
        .args(["-q", "--raw", &tmp.to_string_lossy()])
        .stderr(Stdio::null())
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    let _ = fs::remove_file(&tmp);

    if data.is_empty() {
        notify(2000, "QR Okuyucu", "Seçilen alanda QR kod bulunamadı");
        return;
    }
    wl_copy(&data);
    if data.starts_with("http://") || data.starts_with("https://") {
        if let Some(choice) = dmenu("Panoya Kopyalandı (Kapat)\nFirefox'ta Aç\n", &data, &[])
            && choice == "Firefox'ta Aç"
        {
            let _ = Command::new("setsid")
                .args(["firefox", &data])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
        }
    } else {
        notify(3000, "QR Panoya Kopyalandı", &data);
    }
}

fn cmd_ceviri(target: &str) {
    let Some(text) = wl_paste() else {
        notify(2000, "Çeviri", "Panoda çevrilecek metin yok");
        return;
    };
    let short_text: String = text.chars().take(1500).collect();
    let result = Command::new("trans")
        .args(["-b", &format!(":{target}"), &short_text])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();

    if result.is_empty() {
        notify(2000, "Çeviri", "Çeviri yapılamadı (bağlantıyı kontrol et)");
        return;
    }
    let prompt = format!("Çeviri ({}) — Enter: Kopyala", target.to_uppercase());
    if dmenu(&format!("{result}\n"), &prompt, &[]).is_some() {
        wl_copy(&result);
        notify(1500, "Çeviri", "Çeviri panoya kopyalandı");
    }
}

fn cmd_ss() {
    let home = home_dir();
    let pics = home.join("Pictures");
    let _ = fs::create_dir_all(&pics);
    let list = "\
Bölge Seç (Pano + Kaydet)
Bölge Seç (Sadece Panoya)
Aktif Pencere (Pano + Kaydet)
Aktif Monitör (Pano + Kaydet)
Tüm Ekranlar (Dosyaya Kaydet)
3 sn Gecikmeli Bölge
5 sn Gecikmeli Tüm Ekran
Ekrandan Yazı Kopyala (OCR)
Ekrandan QR Kod Oku
";
    let Some(choice) = dmenu(list, "Ekran Aracı", &[]) else {
        return;
    };

    let save_all = || {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let out = pics.join(format!("ss-{ts}.png"));
        let out_str = out.to_string_lossy().to_string();
        if Command::new("grim").arg(&out_str).status().map(|s| s.success()).unwrap_or(false) {
            if let Ok(bytes) = fs::read(&out) {
                if let Ok(mut c) = Command::new("wl-copy").stdin(Stdio::piped()).spawn() {
                    if let Some(mut stdin) = c.stdin.take() {
                        let _ = stdin.write_all(&bytes);
                    }
                    let _ = c.wait();
                }
            }
            notify(2000, "Ekran Görüntüsü", &format!("Kaydedildi: ss-{ts}.png"));
        }
    };

    match choice.as_str() {
        "Bölge Seç (Pano + Kaydet)" => {
            let _ = Command::new("hyprshot").args(["-m", "region", "-z"]).status();
        }
        "Bölge Seç (Sadece Panoya)" => {
            let _ = Command::new("hyprshot")
                .args(["-m", "region", "--clipboard-only", "-z"])
                .status();
        }
        "Aktif Pencere (Pano + Kaydet)" => {
            let _ = Command::new("hyprshot").args(["-m", "window", "-z"]).status();
        }
        "Aktif Monitör (Pano + Kaydet)" => {
            let _ = Command::new("hyprshot").args(["-m", "output", "-z"]).status();
        }
        "Tüm Ekranlar (Dosyaya Kaydet)" => save_all(),
        "3 sn Gecikmeli Bölge" => {
            thread::sleep(Duration::from_secs(3));
            let _ = Command::new("hyprshot").args(["-m", "region", "-z"]).status();
        }
        "5 sn Gecikmeli Tüm Ekran" => {
            thread::sleep(Duration::from_secs(5));
            save_all();
        }
        "Ekrandan Yazı Kopyala (OCR)" => cmd_ocr(),
        "Ekrandan QR Kod Oku" => cmd_qr(),
        _ => {}
    }
}

fn cmd_mouse(dir: &str) {
    let step: i32 = 40;
    let (dx, dy) = match dir {
        "left" => (-step, 0),
        "right" => (step, 0),
        "up" => (0, -step),
        "down" => (0, step),
        _ => return,
    };
    let Ok(out) = Command::new("hyprctl").arg("cursorpos").output() else {
        return;
    };
    let s = String::from_utf8_lossy(&out.stdout);
    let mut parts = s.split(',').map(|p| p.trim().split('.').next().unwrap_or("0"));
    let x: i32 = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    let y: i32 = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    let nx = x + dx;
    let ny = y + dy;
    let _ = Command::new("hyprctl")
        .args(["dispatch", &format!("hl.dsp.cursor.move({{ x = {nx}, y = {ny} }})")])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn cmd_dropterm() {
    let has_dropterm = Command::new("hyprctl")
        .arg("clients")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).contains("dropterm"))
        .unwrap_or(false);
    if has_dropterm {
        let _ = Command::new("hyprctl")
            .args(["dispatch", "hl.dsp.workspace.toggle_special(\"term\")"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    } else {
        let _ = Command::new("setsid")
            .args(["kitty", "--class", "dropterm"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}

fn parse_timer_secs(input: &str) -> Option<(u64, String)> {
    let s = input.trim().to_ascii_lowercase();
    if s.is_empty() {
        return None;
    }
    if let Some(num) = s.strip_suffix('s') {
        let v: u64 = num.trim().parse().ok()?;
        if v == 0 { return None; }
        return Some((v, format!("{v} saniye")));
    }
    if let Some(num) = s.strip_suffix('h') {
        let v: u64 = num.trim().parse().ok()?;
        if v == 0 { return None; }
        return Some((v * 3600, format!("{v} saat")));
    }
    let num = s.strip_suffix('m').unwrap_or(&s);
    let v: u64 = num.trim().parse().ok()?;
    if v == 0 { return None; }
    Some((v * 60, format!("{v} dakika")))
}

fn cmd_timer() {
    let Some(raw) = dmenu("5\n10\n15\n30\n", "Sayaç (ör: 5 = 5dk, 30s = 30sn, 1h)", &[]) else {
        return;
    };
    let Some((secs, label)) = parse_timer_secs(&raw) else {
        notify(2000, "Zamanlayıcı", &format!("Geçersiz süre: {raw}"));
        return;
    };
    if let Ok(exe) = env::current_exe() {
        let _ = Command::new("setsid")
            .arg(exe)
            .args(["timer-wait", &secs.to_string(), &label])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        notify(2000, "Zamanlayıcı Başladı", &format!("{label} sonra haber verilecek"));
    }
}

fn cmd_timer_wait(secs_str: &str, label: &str) {
    if let Ok(secs) = secs_str.parse::<u64>() {
        thread::sleep(Duration::from_secs(secs));
        let _ = Command::new("notify-send")
            .args(["-u", "critical", "-t", "0", "Süre Doldu!", label])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

fn cmd_net() {
    let (local_ip, pub_ip, ping_ms) = thread::scope(|s| {
        let h_local = s.spawn(|| {
            Command::new("ip")
                .args(["-4", "route", "get", "1.1.1.1"])
                .output()
                .ok()
                .and_then(|o| {
                    let txt = String::from_utf8_lossy(&o.stdout);
                    let mut it = txt.split_whitespace();
                    while let Some(tok) = it.next() {
                        if tok == "src" {
                            return it.next().map(str::to_string);
                        }
                    }
                    None
                })
                .unwrap_or_else(|| "Yok".into())
        });
        let h_pub = s.spawn(|| {
            Command::new("curl")
                .args(["-fsSL", "--max-time", "2", "https://api.ipify.org"])
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| "Yok".into())
        });
        let h_ping = s.spawn(|| {
            Command::new("ping")
                .args(["-c", "1", "-W", "2", "1.1.1.1"])
                .output()
                .ok()
                .filter(|o| o.status.success())
                .and_then(|o| {
                    let txt = String::from_utf8_lossy(&o.stdout);
                    txt.split("time=").nth(1).and_then(|r| r.split_whitespace().next()).map(|v| format!("{v} ms"))
                })
                .unwrap_or_else(|| "Zaman aşımı".into())
        });

        (
            h_local.join().unwrap_or_else(|_| "Yok".into()),
            h_pub.join().unwrap_or_else(|_| "Yok".into()),
            h_ping.join().unwrap_or_else(|_| "Zaman aşımı".into()),
        )
    });

    notify(
        4000,
        "Ağ Özeti",
        &format!("Yerel IP: {local_ip}\nDış IP: {pub_ip}\nPing (1.1.1.1): {ping_ms}"),
    );
}

fn cmd_wifi() {
    let out = Command::new("nmcli")
        .args(["-t", "-f", "IN-USE,SSID,SIGNAL,SECURITY", "device", "wifi", "list", "--rescan", "auto"])
        .output();
    let Ok(out) = out else {
        notify(2000, "Wi-Fi", "nmcli bulunamadı");
        return;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut lines = Vec::new();
    let mut ssids = Vec::new();
    for line in text.lines() {
        let parts: Vec<&str> = line.split(':').collect();
        if parts.len() < 4 {
            continue;
        }
        let ssid = parts[1].trim();
        if ssid.is_empty() || ssids.contains(&ssid.to_string()) {
            continue;
        }
        ssids.push(ssid.to_string());
        let mark = if parts[0] == "*" { "★ " } else { "  " };
        let sig = parts[2];
        let sec = if parts[3].is_empty() { "Açık" } else { parts[3] };
        lines.push(format!("{mark}{ssid}  (%{sig} · {sec})"));
    }
    if lines.is_empty() {
        notify(2000, "Wi-Fi", "Ağ bulunamadı");
        return;
    }
    let menu = lines.join("\n") + "\n";
    let Some(choice) = rofi_dmenu(&menu, &["-i", "-p", "Wi-Fi Seç"]) else {
        return;
    };
    let ssid = choice
        .trim_start_matches("★ ")
        .trim_start()
        .split("  (")
        .next()
        .unwrap_or("")
        .trim();
    if ssid.is_empty() {
        return;
    }
    notify(1500, "Wi-Fi", &format!("{ssid} ağına bağlanılıyor..."));
    let res = Command::new("nmcli")
        .args(["device", "wifi", "connect", ssid])
        .output();
    let ok = res.as_ref().map(|o| o.status.success()).unwrap_or(false);
    if ok {
        notify(2000, "Wi-Fi", &format!("{ssid} bağlandı"));
    } else if let Some(pass) = rofi_dmenu("", &["-password", "-p", &format!("{ssid} Şifresi")]) {
        let ok2 = Command::new("nmcli")
            .args(["device", "wifi", "connect", ssid, "password", &pass])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok2 {
            notify(2000, "Wi-Fi", &format!("{ssid} bağlandı"));
        } else {
            notify(2500, "Wi-Fi", &format!("{ssid} bağlantısı başarısız"));
        }
    }
}

fn cmd_bt() {
    let has_btctl = Command::new("which")
        .arg("bluetoothctl")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !has_btctl {
        let _ = Command::new("setsid")
            .arg("blueman-manager")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        return;
    }
    let out = Command::new("bluetoothctl").args(["devices"]).output();
    let Ok(out) = out else { return; };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut entries = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("Device ") {
            if let Some((mac, name)) = rest.split_once(' ') {
                entries.push(format!("{name}  [{mac}]"));
            }
        }
    }
    if entries.is_empty() {
        let _ = Command::new("setsid").arg("blueman-manager").spawn();
        return;
    }
    let menu = entries.join("\n") + "\n";
    if let Some(choice) = rofi_dmenu(&menu, &["-i", "-p", "Bluetooth Cihazı"])
        && let Some(mac) = choice.split('[').nth(1).and_then(|s| s.strip_suffix(']'))
    {
        let info = Command::new("bluetoothctl")
            .args(["info", mac])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
            .unwrap_or_default();
        let connected = info.contains("Connected: yes");
        let act = if connected { "disconnect" } else { "connect" };
        let ok = Command::new("bluetoothctl")
            .args([act, mac])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        let msg = if ok {
            if connected { "Bağlantı kesildi" } else { "Bağlandı" }
        } else {
            "İşlem başarısız"
        };
        notify(2000, "Bluetooth", msg);
    }
}

fn cmd_update() {
    let updates = Command::new("pacman")
        .arg("-Qu")
        .output()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .filter(|l| !l.trim().is_empty())
                .count()
        })
        .unwrap_or(0);
    let cache_size = Command::new("du")
        .args(["-sh", "/var/cache/pacman/pkg"])
        .output()
        .ok()
        .and_then(|o| String::from_utf8_lossy(&o.stdout).split_whitespace().next().map(str::to_string))
        .unwrap_or_else(|| "?".into());

    let menu = format!(
        "Sistemi Güncelle (Bekleyen: {updates} paket)\nPacman Önbelleğini Temizle ({cache_size})\nKapat\n"
    );
    let Some(choice) = rofi_dmenu(&menu, &["-i", "-p", "Sistem Bakımı"]) else {
        return;
    };
    if choice.starts_with("Sistemi Güncelle") {
        let _ = Command::new("setsid")
            .args([
                "kitty",
                "-e",
                "bash",
                "-c",
                "sudo pacman -Syu; echo; read -p 'Kapatmak için Enter...' _",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    } else if choice.starts_with("Pacman Önbelleğini Temizle") {
        let _ = Command::new("setsid")
            .args([
                "kitty",
                "-e",
                "bash",
                "-c",
                "sudo pacman -Sc; echo; read -p 'Kapatmak için Enter...' _",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}

fn read_hwmon_temps() -> (String, String) {
    let mut cpu_temp = String::new();
    let mut gpu_max: Option<f64> = None;
    if let Ok(entries) = fs::read_dir("/sys/class/hwmon") {
        for entry in entries.flatten() {
            let p = entry.path();
            let dev = p.join("device");
            let base = if p.join("name").is_file() { &p } else { &dev };
            let name = fs::read_to_string(base.join("name"))
                .unwrap_or_default()
                .trim()
                .to_ascii_lowercase();
            let t_raw = fs::read_to_string(base.join("temp1_input"))
                .ok()
                .and_then(|s| s.trim().parse::<f64>().ok());
            if let Some(milli) = t_raw {
                let c = milli / 1000.0;
                // Skip k10temp on FM2+ APUs (reports synthetic Tctl ~0-15C instead of real Celsius)
                if (name.contains("f718")
                    || name.contains("coretemp")
                    || name.contains("zenpower")
                    || name.starts_with("it87")
                    || name.starts_with("nct67"))
                    && c > 15.0
                {
                    cpu_temp = format!("{c:.0}°C");
                } else if name.contains("amdgpu") || name.contains("radeon") || name.contains("nvidia") {
                    gpu_max = Some(gpu_max.map_or(c, |prev| prev.max(c)));
                }
            }
        }
    }
    let gpu_temp = gpu_max.map(|c| format!("{c:.0}°C")).unwrap_or_else(|| "?".into());
    (cpu_temp, gpu_temp)
}

fn cmd_health() {
    let (cpu_temp, gpu_temp) = read_hwmon_temps();
    let disk = Command::new("df")
        .args(["-h", "/"])
        .output()
        .ok()
        .and_then(|o| {
            let txt = String::from_utf8_lossy(&o.stdout);
            txt.lines().nth(1).map(|line| {
                let cols: Vec<&str> = line.split_whitespace().collect();
                if cols.len() >= 5 {
                    format!("{}/{} ({})", cols[2], cols[1], cols[4])
                } else {
                    "?".into()
                }
            })
        })
        .unwrap_or_else(|| "?".into());
    let ram = Command::new("free")
        .arg("-h")
        .output()
        .ok()
        .and_then(|o| {
            let txt = String::from_utf8_lossy(&o.stdout);
            txt.lines().nth(1).map(|line| {
                let cols: Vec<&str> = line.split_whitespace().collect();
                if cols.len() >= 3 {
                    format!("{}/{}", cols[2], cols[1])
                } else {
                    "?".into()
                }
            })
        })
        .unwrap_or_else(|| "?".into());
    let up = Command::new("uptime")
        .arg("-p")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().trim_start_matches("up ").to_string())
        .unwrap_or_else(|| "?".into());

    let cpu_str = if cpu_temp.is_empty() {
        format!("GPU: {gpu_temp}")
    } else {
        format!("CPU: {cpu_temp} | GPU: {gpu_temp}")
    };
    notify(
        4500,
        "Sistem Sağlığı",
        &format!("{cpu_str}\nRAM: {ram}\nDisk (/): {disk}\nÇalışma: {up}"),
    );
}

fn read_cpu_pct() -> u32 {
    let home = home_dir();
    let prev_file = home.join(".cache/qs-cpu-prev");
    let Ok(stat) = fs::read_to_string("/proc/stat") else {
        return 0;
    };
    let Some(line) = stat.lines().next() else {
        return 0;
    };
    let nums: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .filter_map(|v| v.parse().ok())
        .collect();
    if nums.len() < 4 {
        return 0;
    }
    let idle = nums[3] + nums.get(4).copied().unwrap_or(0);
    let total: u64 = nums.iter().sum();

    let (p_total, p_idle) = read_trimmed(&prev_file)
        .and_then(|s| {
            let mut it = s.split_whitespace();
            Some((it.next()?.parse::<u64>().ok()?, it.next()?.parse::<u64>().ok()?))
        })
        .unwrap_or((total, idle));
    write_str(&prev_file, &format!("{total} {idle}"));

    let dt = total.saturating_sub(p_total);
    let di = idle.saturating_sub(p_idle);
    if dt == 0 {
        0
    } else {
        (((dt - di) * 100) / dt).min(100) as u32
    }
}

fn read_ram_pct() -> u32 {
    let Ok(txt) = fs::read_to_string("/proc/meminfo") else {
        return 0;
    };
    let (mut total, mut avail) = (0u64, 0u64);
    for line in txt.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total = rest.split_whitespace().next().and_then(|v| v.parse().ok()).unwrap_or(0);
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            avail = rest.split_whitespace().next().and_then(|v| v.parse().ok()).unwrap_or(0);
        }
    }
    if total == 0 {
        0
    } else {
        (((total.saturating_sub(avail)) * 100) / total).min(100) as u32
    }
}

fn read_rx550_stats() -> (u32, u32) {
    // card2 is RX 550 per hyprland.lua; fallback to any card with gpu_busy_percent
    for card in ["card2", "card1", "card0"] {
        let base = PathBuf::from(format!("/sys/class/drm/{card}/device"));
        let gpu_p = base.join("gpu_busy_percent");
        let vram_p = base.join("mem_busy_percent");
        if gpu_p.is_file() {
            let g = read_trimmed(&gpu_p).and_then(|v| v.parse().ok()).unwrap_or(0);
            let v = read_trimmed(&vram_p).and_then(|v| v.parse().ok()).unwrap_or(0);
            return (g, v);
        }
    }
    (0, 0)
}

fn cmd_stats() {
    let cpu = read_cpu_pct();
    let ram = read_ram_pct();
    let (gpu, vram) = read_rx550_stats();
    let (cpu_temp, gpu_temp) = read_hwmon_temps();

    let (vol_pct, muted) = Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
        .output()
        .ok()
        .map(|o| {
            let s = String::from_utf8_lossy(&o.stdout);
            let muted = s.contains("MUTED");
            let v = s
                .split_whitespace()
                .nth(1)
                .and_then(|x| x.parse::<f64>().ok())
                .map(|x| (x * 100.0).round() as u32)
                .unwrap_or(0);
            (v, muted)
        })
        .unwrap_or((0, false));

    let net = Command::new("nmcli")
        .args(["-t", "-f", "TYPE,STATE,CONNECTION", "device"])
        .output()
        .ok()
        .and_then(|o| {
            let s = String::from_utf8_lossy(&o.stdout);
            for line in s.lines() {
                let p: Vec<&str> = line.split(':').collect();
                if p.len() >= 3 && p[1] == "connected" {
                    if p[0] == "wifi" {
                        return Some(p[2].to_string());
                    }
                    if p[0] == "ethernet" {
                        return Some("Ethernet".to_string());
                    }
                }
            }
            None
        })
        .unwrap_or_else(|| "Bağlantı yok".into());

    println!(
        "{cpu}|{cpu_temp}|{ram}|{gpu}|{gpu_temp}|{vram}|{vol_pct}|{}|{net}",
        if muted { 1 } else { 0 }
    );
}

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn cmd_web() {
    let Some(raw) = dmenu(
        "",
        "Ara (y: YouTube, w: ArchWiki, boş: DuckDuckGo)",
        &["-l", "0", "-theme-str", "listview { enabled: false; }"],
    ) else {
        return;
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return;
    }
    let url = if let Some(q) = trimmed.strip_prefix("y:").or_else(|| trimmed.strip_prefix("y ")) {
        format!("https://www.youtube.com/results?search_query={}", url_encode(q.trim()))
    } else if let Some(q) = trimmed.strip_prefix("w:").or_else(|| trimmed.strip_prefix("w ")) {
        format!("https://wiki.archlinux.org/index.php?search={}", url_encode(q.trim()))
    } else {
        format!("https://duckduckgo.com/?q={}", url_encode(trimmed))
    };
    let _ = Command::new("setsid")
        .args(["firefox", &url])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

fn cmd_nowplaying() {
    let status = Command::new("playerctl")
        .arg("status")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    if status != "Playing" && status != "Paused" {
        return;
    }
    let title = Command::new("playerctl")
        .args(["metadata", "xesam:title"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    if title.is_empty() {
        return;
    }
    let artist = Command::new("playerctl")
        .args(["metadata", "xesam:artist"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    let icon = if status == "Playing" { "󰎈" } else { "󰏤" };
    let full = if artist.is_empty() {
        format!("{icon} {title}")
    } else {
        format!("{icon} {artist} - {title}")
    };
    let clipped: String = full.chars().take(48).collect();
    println!("{clipped}");
}

fn cmd_lock_info() {
    let (cpu_temp, gpu_temp) = read_hwmon_temps();
    let ram = read_ram_pct();
    let net = Command::new("nmcli")
        .args(["-t", "-f", "TYPE,STATE,CONNECTION", "device"])
        .output()
        .ok()
        .and_then(|o| {
            let s = String::from_utf8_lossy(&o.stdout);
            for line in s.lines() {
                let p: Vec<&str> = line.split(':').collect();
                if p.len() >= 3 && p[1] == "connected" {
                    if p[0] == "wifi" {
                        return Some(format!("󰤨 {}", p[2]));
                    }
                    if p[0] == "ethernet" {
                        return Some("󰈀 Ethernet".to_string());
                    }
                }
            }
            None
        })
        .unwrap_or_else(|| "󰤮 Çevrimdışı".into());
    if cpu_temp.is_empty() {
        println!("󰢮 GPU {gpu_temp}  ·  󰘚 RAM %{ram}  ·  {net}");
    } else {
        println!("󰍛 CPU {cpu_temp}  ·  󰢮 GPU {gpu_temp}  ·  󰘚 RAM %{ram}  ·  {net}");
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        eprintln!("Kullanım: hypr-tools <tema|tema-menu|saydamlik|gece|parlaklik|pin|power|hesap|kisayollar|ss|ocr|qr|ceviri>");
        std::process::exit(1);
    };
    let arg1 = args.get(1).map(String::as_str);

    match cmd {
        "tema" => cmd_tema(arg1),
        "tema-menu" => cmd_tema_menu(),
        "saydamlik" => cmd_saydamlik(arg1.unwrap_or("menu"), args.get(2).map(String::as_str)),
        "gece" => cmd_gece(arg1.unwrap_or("menu")),
        "parlaklik" => cmd_parlaklik(arg1.unwrap_or("menu"), args.get(2).map(String::as_str)),
        "pin" => cmd_pin(),
        "power" => cmd_power(arg1.unwrap_or("")),
        "hesap" => cmd_hesap(),
        "kisayollar" => cmd_kisayollar(),
        "ss" => cmd_ss(),
        "ocr" => cmd_ocr(),
        "qr" => cmd_qr(),
        "ceviri" => cmd_ceviri(arg1.unwrap_or("tr")),
        "mouse" => cmd_mouse(arg1.unwrap_or("")),
        "dropterm" => cmd_dropterm(),
        "timer" => cmd_timer(),
        "timer-wait" => cmd_timer_wait(arg1.unwrap_or("0"), args.get(2).map(String::as_str).unwrap_or("Süre")),
        "net" => cmd_net(),
        "wifi" => cmd_wifi(),
        "bt" => cmd_bt(),
        "update" => cmd_update(),
        "health" => cmd_health(),
        "stats" => cmd_stats(),
        "web" => cmd_web(),
        "nowplaying" => cmd_nowplaying(),
        "lock-info" => cmd_lock_info(),
        _ => std::process::exit(1),
    }
}

#[cfg(test)]
mod tests {
    use super::{eval_math, parse_timer_secs};

    #[test]
    fn math_basic() {
        assert_eq!(eval_math("250 * 1.18").unwrap(), "295");
        assert_eq!(eval_math("2^10").unwrap(), "1024");
        assert_eq!(eval_math("sqrt(144)").unwrap(), "12");
        assert_eq!(eval_math("500 * 20%").unwrap(), "100");
        assert_eq!(eval_math("(10 + 5) / 2").unwrap(), "7.5");
        assert!(eval_math("10 / 0").is_err());
    }

    #[test]
    fn timer_parse() {
        assert_eq!(parse_timer_secs("5").unwrap().0, 300);
        assert_eq!(parse_timer_secs("30s").unwrap().0, 30);
        assert_eq!(parse_timer_secs("2m").unwrap().0, 120);
        assert_eq!(parse_timer_secs("1h").unwrap().0, 3600);
        assert!(parse_timer_secs("0").is_none());
    }
}
