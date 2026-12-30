use chrono::Local;
use regex::Regex;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub const APP_NAME: &str = "Apex Ledger Pro";
pub const APP_VERSION: &str = "1.4.0";
pub const APP_SUBTITLE: &str = "Financial Management Node";
pub const SCHEMA_VERSION: i32 = 8;

pub const DEBIT_TYPES: &[&str] = &["bill", "damage_charge", "other_debit", "credit_refund"];
pub const CREDIT_TYPES: &[&str] = &["payment", "advance", "other_credit", "deposit_adjust", "held_applied"];

pub fn is_debit_type(t: &str) -> bool {
    DEBIT_TYPES.contains(&t)
}

pub fn is_credit_type(t: &str) -> bool {
    CREDIT_TYPES.contains(&t)
}

pub fn config_dir() -> PathBuf {
    let base = if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.is_empty() {
            PathBuf::from(xdg)
        } else {
            default_config_base()
        }
    } else if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
        if !local_app.is_empty() {
            PathBuf::from(local_app)
        } else {
            default_config_base()
        }
    } else {
        default_config_base()
    };
    let dir = base.join("ApexLedgerPro");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn default_config_base() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".config")
}

pub fn config_file() -> PathBuf {
    config_dir().join("location.ini")
}

pub fn default_data_folder() -> PathBuf {
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    let docs = home.join("Documents");
    let base = if docs.is_dir() { docs } else { home };
    base.join("ApexLedgerPro")
}

pub fn legacy_data_folder() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Desktop")
        .join("APEX")
}

pub fn save_data_folder(path: &Path) {
    let line = format!("data_folder={}\n", path.display());
    if let Err(e) = fs::write(config_file(), line) {
        log_error(&format!("Could not save data folder config: {e}"));
    }
}

pub fn load_data_folder() -> Option<PathBuf> {
    let content = fs::read_to_string(config_file()).ok()?;
    for line in content.lines() {
        if let Some(val) = line.trim().strip_prefix("data_folder=") {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                return Some(PathBuf::from(trimmed));
            }
        }
    }
    None
}

pub fn get_apex_root() -> PathBuf {
    if let Some(configured) = load_data_folder() {
        let _ = fs::create_dir_all(&configured);
        return configured;
    }
    let legacy = legacy_data_folder();
    if legacy.is_dir() && legacy.join("users.db").exists() {
        return legacy;
    }
    let default = default_data_folder();
    let _ = fs::create_dir_all(&default);
    default
}

pub fn get_db_path() -> PathBuf {
    let root = get_apex_root();
    let _ = fs::create_dir_all(&root);
    root.join("users.db")
}

pub fn get_log_path() -> PathBuf {
    let root = get_apex_root();
    let _ = fs::create_dir_all(&root);
    root.join("apex.log")
}

pub fn get_backup_dir() -> PathBuf {
    let d = get_apex_root().join("backups");
    let _ = fs::create_dir_all(&d);
    d
}

pub fn get_settings_path() -> PathBuf {
    let root = get_apex_root();
    let _ = fs::create_dir_all(&root);
    root.join("settings.ini")
}

fn write_log(level: &str, msg: &str) {
    let stamp = Local::now().format("%Y-%m-%d %H:%M:%S,%3f");
    let line = format!("{stamp} [{level}] {msg}\n");
    if let Ok(mut f) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(get_log_path())
    {
        let _ = f.write_all(line.as_bytes());
    }
}

pub fn log_info(msg: &str) {
    write_log("INFO", msg);
}

pub fn log_warn(msg: &str) {
    write_log("WARNING", msg);
}

pub fn log_error(msg: &str) {
    write_log("ERROR", msg);
    eprintln!("[ERROR] {msg}");
}

pub fn auto_backup_database() {
    let src = get_db_path();
    if !src.exists() {
        return;
    }
    let stamp = Local::now().format("%Y%m%d_%H%M%S");
    let backup_dir = get_backup_dir();
    let dst = backup_dir.join(format!("users_{stamp}.db"));
    match fs::copy(&src, &dst) {
        Ok(_) => {
            if let Ok(entries) = fs::read_dir(&backup_dir) {
                let mut files: Vec<(std::time::SystemTime, PathBuf)> = entries
                    .flatten()
                    .filter_map(|e| {
                        let name = e.file_name().to_string_lossy().to_string();
                        if !name.starts_with("users_") {
                            return None;
                        }
                        let mtime = e.metadata().ok()?.modified().ok()?;
                        Some((mtime, e.path()))
                    })
                    .collect();
                files.sort_by(|a, b| b.0.cmp(&a.0));
                for (_, old) in files.into_iter().skip(10) {
                    let _ = fs::remove_file(old);
                }
            }
            log_info(&format!("DB backed up to {}", dst.display()));
        }
        Err(e) => log_error(&format!("Backup failed: {e}")),
    }
}

pub fn sanitize_fs_name(name: &str) -> String {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r#"[\\/*?:"<>|, ]"#).unwrap());
    re.replace_all(name.trim(), "_")
        .trim_matches('_')
        .to_string()
}

pub fn hash_password(password: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(password.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn fmt_date_dmy(s: &str) -> String {
    let trimmed = s.trim();
    if trimmed.len() >= 10 {
        let bytes = trimmed.as_bytes();
        if bytes[4] == b'-'
            && bytes[7] == b'-'
            && bytes[0..4].iter().all(|b| b.is_ascii_digit())
            && bytes[5..7].iter().all(|b| b.is_ascii_digit())
            && bytes[8..10].iter().all(|b| b.is_ascii_digit())
        {
            let y = &trimmed[0..4];
            let m = &trimmed[5..7];
            let d = &trimmed[8..10];
            let rest = &trimmed[10..];
            return format!("{d}/{m}/{y}{rest}");
        }
    }
    trimmed.to_string()
}

pub fn fmt_money(v: f64) -> String {
    let neg = v < 0.0;
    let abs = v.abs();
    let formatted = format!("{abs:.2}");
    let mut parts = formatted.split('.');
    let int_part = parts.next().unwrap_or("0");
    let dec_part = parts.next().unwrap_or("00");
    let with_commas = insert_commas(int_part);
    if neg {
        format!("₹-{with_commas}.{dec_part}")
    } else {
        format!("₹{with_commas}.{dec_part}")
    }
}

pub fn fmt_pdf_money(v: f64) -> String {
    let neg = v < 0.0;
    let abs = v.abs();
    let formatted = format!("{abs:.2}");
    let mut parts = formatted.split('.');
    let int_part = parts.next().unwrap_or("0");
    let dec_part = parts.next().unwrap_or("00");
    let with_commas = insert_commas(int_part);
    if neg {
        format!("Rs.-{with_commas}.{dec_part}")
    } else {
        format!("Rs.{with_commas}.{dec_part}")
    }
}

pub fn fmt_plain_money(v: f64) -> String {
    let neg = v < 0.0;
    let abs = v.abs();
    let formatted = format!("{abs:.2}");
    let mut parts = formatted.split('.');
    let int_part = parts.next().unwrap_or("0");
    let dec_part = parts.next().unwrap_or("00");
    let with_commas = insert_commas(int_part);
    if neg {
        format!("-{with_commas}.{dec_part}")
    } else {
        format!("{with_commas}.{dec_part}")
    }
}

fn insert_commas(digits: &str) -> String {
    let chars: Vec<char> = digits.chars().collect();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in chars.iter().enumerate() {
        if i > 0 && (chars.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(*ch);
    }
    out
}

pub fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub fn load_settings() -> HashMap<String, String> {
    let mut out = HashMap::new();
    if let Ok(content) = fs::read_to_string(get_settings_path()) {
        for line in content.lines() {
            if let Some((k, v)) = line.trim().split_once('=') {
                out.insert(k.to_string(), v.to_string());
            }
        }
    }
    out
}

pub fn save_settings(map: &HashMap<String, String>) {
    let mut content = String::new();
    for (k, v) in map {
        content.push_str(&format!("{k}={v}\n"));
    }
    if let Err(e) = fs::write(get_settings_path(), content) {
        log_error(&format!("Settings save failed: {e}"));
    }
}

pub fn reset_app_data() -> Result<(), String> {
    let root = get_apex_root();
    for name in ["users.db", "settings.ini"] {
        let p = root.join(name);
        if p.exists() {
            if let Err(e) = fs::remove_file(&p) {
                log_warn(&format!("Reset: could not remove {name}: {e}"));
            }
        }
    }
    let bk = root.join("backups");
    if bk.is_dir() {
        let _ = fs::remove_dir_all(&bk);
    }
    let pointer = config_file();
    if pointer.exists() {
        fs::remove_file(&pointer).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn copy_data_folder(old_path: &Path, new_path: &Path, copy_files: bool) -> Result<(), String> {
    fs::create_dir_all(new_path).map_err(|e| e.to_string())?;
    if copy_files {
        for name in ["users.db", "settings.ini", "apex.log"] {
            let src = old_path.join(name);
            let dst = new_path.join(name);
            if src.exists() {
                fs::copy(&src, &dst).map_err(|e| format!("Failed copying {name}: {e}"))?;
            }
        }
        let src_bk = old_path.join("backups");
        let dst_bk = new_path.join("backups");
        if src_bk.is_dir() {
            if dst_bk.is_dir() {
                let _ = fs::remove_dir_all(&dst_bk);
            }
            fs::create_dir_all(&dst_bk).map_err(|e| e.to_string())?;
            for entry in fs::read_dir(&src_bk).map_err(|e| e.to_string())?.flatten() {
                let p = entry.path();
                if p.is_file() {
                    let target = dst_bk.join(entry.file_name());
                    let _ = fs::copy(p, target);
                }
            }
        }
    }
    save_data_folder(new_path);
    Ok(())
}

pub fn open_path(path: &Path) -> Result<(), String> {
    open::that(path).map_err(|e| e.to_string())
}

pub fn reveal_in_folder(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .args(["/select,", &path.to_string_lossy()])
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .args(["-R", &path.to_string_lossy()])
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let dir = path.parent().unwrap_or(path);
        open::that(dir).map_err(|e| e.to_string())
    }
}
