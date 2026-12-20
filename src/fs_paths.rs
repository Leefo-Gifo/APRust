use crate::config::{get_db_path, sanitize_fs_name};
use rusqlite::{params, Connection};
use std::fs;
use std::path::{Path, PathBuf};

pub fn get_output_root(user_id: i64) -> PathBuf {
    if let Ok(conn) = Connection::open(get_db_path()) {
        if let Ok(dir) = conn.query_row(
            "SELECT excel_pdf_dir FROM profiles WHERE user_id=?1",
            params![user_id],
            |r| r.get::<_, Option<String>>(0),
        ) {
            if let Some(d) = dir {
                let p = PathBuf::from(d);
                if p.is_dir() {
                    return p;
                }
            }
        }
    }
    if let Some(home) = dirs::home_dir() {
        let desktop = home.join("Desktop");
        if desktop.is_dir() {
            return desktop;
        }
        let docs = home.join("Documents");
        if docs.is_dir() {
            return docs;
        }
        return home;
    }
    PathBuf::from(".")
}

pub fn get_location_dir(user_id: i64, address: &str) -> PathBuf {
    get_output_root(user_id).join(format!("Location_{}", sanitize_fs_name(address)))
}

pub fn get_property_dir(user_id: i64, address: &str, property_name: &str) -> PathBuf {
    get_location_dir(user_id, address).join(format!("Property_{}", sanitize_fs_name(property_name)))
}

pub fn get_tenant_dir(
    user_id: i64,
    address: &str,
    property_name: &str,
    tenant_name: &str,
    tenant_uid: &str,
) -> PathBuf {
    let combined = format!("{tenant_name}_{tenant_uid}");
    get_property_dir(user_id, address, property_name)
        .join(format!("Tenant_{}", sanitize_fs_name(&combined)))
}

pub fn get_bill_dir(
    user_id: i64,
    address: &str,
    property_name: &str,
    tenant_name: &str,
    tenant_uid: &str,
    year: &str,
    month_str: &str,
    kind: &str,
) -> PathBuf {
    let base = get_tenant_dir(user_id, address, property_name, tenant_name, tenant_uid);
    let m_clean = month_str.replace('_', " ").trim().to_string();
    let month_folder = if m_clean.ends_with("- Bill") {
        m_clean
    } else {
        format!("{m_clean} - Bill")
    };
    let sub_folder = match kind {
        "Generated" => "Generated Bill",
        "Paid" | "Receipts" => "Paid Receipts",
        "Final" => "Final Settlement",
        other => other,
    };
    base.join(year).join(month_folder).join(sub_folder)
}

pub fn get_master_water_path(user_id: i64) -> PathBuf {
    get_output_root(user_id).join("Master_Water_Ledger.xlsx")
}

pub fn ensure_dir(path: &Path) -> std::io::Result<()> {
    fs::create_dir_all(path)
}
