use crate::config::{
    get_backup_dir, get_db_path, hash_password, is_credit_type, is_debit_type, log_error, log_info,
    round2, SCHEMA_VERSION,
};
use crate::models::*;
use crate::reconcile::recompute_tenant_from_transactions;
use chrono::{Datelike, Local, NaiveDate};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::Value;
use std::collections::HashSet;
use std::fs;

pub fn open_conn() -> rusqlite::Result<Connection> {
    let conn = Connection::open(get_db_path())?;
    let _ = conn.execute("PRAGMA foreign_keys = ON", []);
    Ok(conn)
}

fn pre_upgrade_backup_v2() {
    let db_path = get_db_path();
    if !db_path.exists() {
        return;
    }
    let Ok(conn) = Connection::open(&db_path) else {
        return;
    };
    let has_meta: bool = conn
        .query_row(
            "SELECT 1 FROM sqlite_master WHERE type='table' AND name='app_meta'",
            [],
            |_| Ok(true),
        )
        .unwrap_or(false);
    if !has_meta {
        return;
    }
    let stored_str: Option<String> = conn
        .query_row(
            "SELECT value FROM app_meta WHERE key='schema_version'",
            [],
            |r| r.get(0),
        )
        .optional()
        .unwrap_or(None);
    let stored = stored_str
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(0);
    if stored >= SCHEMA_VERSION {
        return;
    }
    let stamp = Local::now().format("%Y%m%d_%H%M%S");
    let dst = get_backup_dir().join(format!("pre_v2_{stamp}.db"));
    match fs::copy(&db_path, &dst) {
        Ok(_) => log_info(&format!("Pre-v2 upgrade backup written to {}", dst.display())),
        Err(e) => log_error(&format!("Pre-upgrade backup failed: {e}")),
    }
}

pub fn init_database() -> Result<(), String> {
    pre_upgrade_backup_v2();
    let conn = open_conn().map_err(|e| e.to_string())?;

    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS app_meta (key TEXT PRIMARY KEY, value TEXT);
        CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT, fullname TEXT NOT NULL,
            username TEXT UNIQUE NOT NULL, password_hash TEXT NOT NULL,
            created_at TEXT DEFAULT CURRENT_TIMESTAMP);
        CREATE TABLE IF NOT EXISTS profiles (
            user_id INTEGER PRIMARY KEY, owner_name TEXT NOT NULL, phone TEXT NOT NULL, email TEXT,
            address TEXT NOT NULL, city TEXT NOT NULL, state TEXT NOT NULL,
            country TEXT NOT NULL, pin TEXT NOT NULL, excel_pdf_dir TEXT,
            FOREIGN KEY(user_id) REFERENCES users(id) ON DELETE CASCADE);
        CREATE TABLE IF NOT EXISTS properties (
            id INTEGER PRIMARY KEY AUTOINCREMENT, user_id INTEGER NOT NULL,
            name TEXT NOT NULL, address TEXT NOT NULL, property_type TEXT NOT NULL,
            bhk TEXT, area_sqft REAL, rate_per_sqft REAL, rent REAL NOT NULL,
            water_available INTEGER DEFAULT 0, water_meter_type TEXT DEFAULT 'Common',
            electricity_available INTEGER DEFAULT 0, card_color TEXT DEFAULT '#10B981',
            owner_members INTEGER DEFAULT 1,
            FOREIGN KEY(user_id) REFERENCES users(id) ON DELETE CASCADE);
        CREATE TABLE IF NOT EXISTS tenants (
            id INTEGER PRIMARY KEY AUTOINCREMENT, user_id INTEGER NOT NULL,
            property_id INTEGER NOT NULL, tenant_uid TEXT UNIQUE NOT NULL,
            name TEXT NOT NULL, phone TEXT NOT NULL, permanent_address TEXT NOT NULL,
            security_deposit REAL NOT NULL, monthly_rent REAL NOT NULL,
            entry_date TEXT NOT NULL, exit_date TEXT,
            occupants_count INTEGER NOT NULL DEFAULT 1, is_active INTEGER NOT NULL DEFAULT 1,
            FOREIGN KEY(user_id) REFERENCES users(id) ON DELETE CASCADE,
            FOREIGN KEY(property_id) REFERENCES properties(id) ON DELETE CASCADE);
        CREATE TABLE IF NOT EXISTS tenant_bills (
            id INTEGER PRIMARY KEY AUTOINCREMENT, user_id INTEGER NOT NULL,
            tenant_id INTEGER NOT NULL, billing_month TEXT NOT NULL, bill_date TEXT NOT NULL,
            base_rent REAL NOT NULL,
            elec_prev REAL DEFAULT 0, elec_pres REAL DEFAULT 0, elec_units REAL DEFAULT 0,
            elec_rate REAL DEFAULT 0, elec_total REAL DEFAULT 0,
            water_prev REAL DEFAULT 0, water_pres REAL DEFAULT 0,
            water_units REAL DEFAULT 0, water_rate REAL DEFAULT 0, water_total REAL DEFAULT 0,
            discount_total REAL DEFAULT 0, prev_due REAL DEFAULT 0,
            total_payable REAL NOT NULL, amount_paid REAL DEFAULT 0,
            balance_remaining REAL NOT NULL,
            payment_status TEXT DEFAULT 'Unpaid', settled_status TEXT DEFAULT 'unpaid',
            guests_count INTEGER DEFAULT 0, owner_members_snapshot INTEGER DEFAULT 1,
            campus_persons_snapshot INTEGER DEFAULT 0, remarks TEXT,
            common_note TEXT, water_note TEXT,
            FOREIGN KEY(user_id) REFERENCES users(id) ON DELETE CASCADE,
            FOREIGN KEY(tenant_id) REFERENCES tenants(id) ON DELETE CASCADE);
        CREATE TABLE IF NOT EXISTS tenant_transactions (
            id INTEGER PRIMARY KEY AUTOINCREMENT, user_id INTEGER NOT NULL,
            tenant_id INTEGER NOT NULL, property_id INTEGER NOT NULL,
            txn_date TEXT NOT NULL, txn_type TEXT NOT NULL, description TEXT,
            amount REAL NOT NULL, payment_method TEXT, reference_no TEXT,
            linked_bill_id INTEGER, affects_deposit INTEGER DEFAULT 0, notes TEXT,
            created_at TEXT DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY(user_id) REFERENCES users(id) ON DELETE CASCADE,
            FOREIGN KEY(tenant_id) REFERENCES tenants(id) ON DELETE CASCADE,
            FOREIGN KEY(property_id) REFERENCES properties(id) ON DELETE CASCADE);
        CREATE TABLE IF NOT EXISTS campus_water_records (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            user_id INTEGER NOT NULL,
            billing_month TEXT NOT NULL,
            reading_date TEXT NOT NULL,
            prev_reading REAL NOT NULL,
            pres_reading REAL NOT NULL,
            rate_elec REAL NOT NULL,
            total_bill REAL NOT NULL,
            total_persons INTEGER NOT NULL,
            rate_per_person REAL NOT NULL,
            breakdown_json TEXT,
            remarks TEXT,
            created_at TEXT DEFAULT CURRENT_TIMESTAMP,
            UNIQUE(user_id, billing_month),
            FOREIGN KEY(user_id) REFERENCES users(id) ON DELETE CASCADE);
        CREATE TABLE IF NOT EXISTS edit_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            user_id INTEGER NOT NULL,
            tenant_id INTEGER,
            txn_id INTEGER,
            action TEXT NOT NULL,
            old_values TEXT,
            new_values TEXT,
            event_time TEXT DEFAULT CURRENT_TIMESTAMP
        );",
    )
    .map_err(|e| e.to_string())?;

    let migrations = [
        "ALTER TABLE properties ADD COLUMN water_meter_type TEXT DEFAULT 'Common'",
        "ALTER TABLE properties ADD COLUMN owner_members INTEGER NOT NULL DEFAULT 1",
        "ALTER TABLE profiles ADD COLUMN owner_name TEXT NOT NULL DEFAULT ''",
        "ALTER TABLE profiles ADD COLUMN excel_pdf_dir TEXT",
        "ALTER TABLE tenants ADD COLUMN exit_date TEXT",
        "ALTER TABLE tenant_bills ADD COLUMN water_prev REAL DEFAULT 0",
        "ALTER TABLE tenant_bills ADD COLUMN water_pres REAL DEFAULT 0",
        "ALTER TABLE tenant_bills ADD COLUMN water_units REAL DEFAULT 0",
        "ALTER TABLE tenant_bills ADD COLUMN water_rate REAL DEFAULT 0",
        "ALTER TABLE tenant_bills ADD COLUMN water_total REAL DEFAULT 0",
        "ALTER TABLE tenant_bills ADD COLUMN discount_total REAL DEFAULT 0",
        "ALTER TABLE tenant_bills ADD COLUMN guests_count INTEGER DEFAULT 0",
        "ALTER TABLE tenant_bills ADD COLUMN settled_status TEXT DEFAULT 'unpaid'",
        "ALTER TABLE tenant_bills ADD COLUMN owner_members_snapshot INTEGER DEFAULT 1",
        "ALTER TABLE tenant_bills ADD COLUMN campus_persons_snapshot INTEGER DEFAULT 0",
        "ALTER TABLE tenant_bills ADD COLUMN common_note TEXT",
        "ALTER TABLE tenant_bills ADD COLUMN water_note TEXT",
    ];
    for sql in migrations {
        let _ = conn.execute(sql, []);
    }

    let _ = conn.execute(
        "UPDATE tenant_bills
         SET total_payable = ROUND(total_payable, 2),
             amount_paid = ROUND(amount_paid, 2),
             balance_remaining = ROUND(balance_remaining, 2)",
        [],
    );

    // Fix historical bill transactions that accidentally included prev_due in tenant_transactions.amount
    let mut fixed_tids = HashSet::new();
    {
        let mut stmt = conn
            .prepare(
                "SELECT t.id, t.tenant_id,
                    ROUND(MAX(0, COALESCE(b.base_rent,0) + COALESCE(b.elec_total,0) + COALESCE(b.water_total,0) - COALESCE(b.discount_total,0)), 2) AS net_comp,
                    ROUND(MAX(0, COALESCE(b.total_payable,0) - COALESCE(b.prev_due,0)), 2) AS net_diff,
                    t.amount
                 FROM tenant_transactions t
                 JOIN tenant_bills b ON t.linked_bill_id = b.id
                 WHERE t.txn_type = 'bill' AND COALESCE(b.prev_due, 0) != 0",
            )
            .map_err(|e| e.to_string())?;
        let rows: Vec<(i64, i64, f64, f64, f64)> = stmt
            .query_map([], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
            })
            .map_err(|e| e.to_string())?
            .flatten()
            .collect();

        for (txn_id, tid_fix, net_comp, net_diff, old_amt) in rows {
            let own_amt = if net_comp > 0.009 { net_comp } else { net_diff };
            if (old_amt - own_amt).abs() > 0.009 {
                let _ = conn.execute(
                    "UPDATE tenant_transactions SET amount=?1 WHERE id=?2",
                    params![own_amt, txn_id],
                );
                fixed_tids.insert(tid_fix);
            }
        }
    }

    if let Ok(mut stmt) =
        conn.prepare("SELECT DISTINCT tenant_id FROM tenant_bills WHERE COALESCE(prev_due, 0) != 0")
    {
        if let Ok(iter) = stmt.query_map([], |r| r.get::<_, i64>(0)) {
            for tid in iter.flatten() {
                fixed_tids.insert(tid);
            }
        }
    }

    let _ = conn.execute(
        "UPDATE tenant_bills
         SET settled_status='closed', payment_status='Paid', balance_remaining=0
         WHERE (ROUND(balance_remaining, 2) <= 0.009 OR (ROUND(amount_paid, 2) >= ROUND(total_payable, 2) AND total_payable > 0))
           AND settled_status NOT IN ('closed', 'closed_manual')",
        [],
    );

    let _ = conn.execute(
        "INSERT OR REPLACE INTO app_meta (key, value) VALUES ('schema_version', ?1)",
        params![SCHEMA_VERSION.to_string()],
    );
    drop(conn);

    for tid_fix in fixed_tids {
        if let Err(e) = recompute_tenant_from_transactions(tid_fix, false) {
            log_error(&format!(
                "Startup prev_due reconciliation failed for tenant {tid_fix}: {e}"
            ));
        }
    }
    Ok(())
}

pub fn log_edit(
    user_id: i64,
    tenant_id: Option<i64>,
    txn_id: Option<i64>,
    action: &str,
    old_values: Option<Value>,
    new_values: Option<Value>,
) {
    if let Ok(conn) = open_conn() {
        let old_s = old_values.map(|v| v.to_string());
        let new_s = new_values.map(|v| v.to_string());
        if let Err(e) = conn.execute(
            "INSERT INTO edit_history (user_id, tenant_id, txn_id, action, old_values, new_values)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![user_id, tenant_id, txn_id, action, old_s, new_s],
        ) {
            log_error(&format!("edit_history write failed: {e}"));
        }
    }
}

pub fn has_any_user() -> bool {
    let Ok(conn) = open_conn() else {
        return false;
    };
    conn.query_row("SELECT id FROM users LIMIT 1", [], |_| Ok(true))
        .unwrap_or(false)
}

pub fn authenticate_user(username: &str, password: &str) -> Result<Option<User>, String> {
    let conn = open_conn().map_err(|e| e.to_string())?;
    let pw_hash = hash_password(password);
    conn.query_row(
        "SELECT id, fullname, username FROM users WHERE username=?1 AND password_hash=?2",
        params![username, pw_hash],
        |r| {
            Ok(User {
                id: r.get(0)?,
                fullname: r.get(1)?,
                username: r.get(2)?,
            })
        },
    )
    .optional()
    .map_err(|e| e.to_string())
}

pub fn create_user(fullname: &str, username: &str, password: &str) -> Result<(), String> {
    let conn = open_conn().map_err(|e| e.to_string())?;
    let pw_hash = hash_password(password);
    conn.execute(
        "INSERT INTO users (fullname, username, password_hash) VALUES (?1, ?2, ?3)",
        params![fullname, username, pw_hash],
    )
    .map_err(|e| {
        if e.to_string().contains("UNIQUE") {
            "Username already exists.".to_string()
        } else {
            e.to_string()
        }
    })?;
    Ok(())
}

pub fn get_profile(user_id: i64) -> Option<Profile> {
    let conn = open_conn().ok()?;
    conn.query_row(
        "SELECT user_id, owner_name, phone, email, address, city, state, country, pin, excel_pdf_dir
         FROM profiles WHERE user_id=?1",
        params![user_id],
        |r| {
            Ok(Profile {
                user_id: r.get(0)?,
                owner_name: r.get(1)?,
                phone: r.get(2)?,
                email: r.get::<_, Option<String>>(3)?.unwrap_or_default(),
                address: r.get(4)?,
                city: r.get(5)?,
                state: r.get(6)?,
                country: r.get(7)?,
                pin: r.get(8)?,
                excel_pdf_dir: r.get(9)?,
            })
        },
    )
    .optional()
    .ok()
    .flatten()
}

pub fn upsert_profile(p: &Profile) -> Result<(), String> {
    let conn = open_conn().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT OR REPLACE INTO profiles
         (user_id, owner_name, phone, email, address, city, state, country, pin, excel_pdf_dir)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            p.user_id,
            p.owner_name,
            p.phone,
            p.email,
            p.address,
            p.city,
            p.state,
            p.country,
            p.pin,
            p.excel_pdf_dir
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn update_profile_dir(user_id: i64, dir: &str) -> Result<(), String> {
    let conn = open_conn().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE profiles SET excel_pdf_dir=?1 WHERE user_id=?2",
        params![dir, user_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn delete_profile(user_id: i64) -> Result<(), String> {
    let conn = open_conn().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM profiles WHERE user_id=?1", params![user_id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn get_owner_name_phone(user_id: i64) -> (String, String) {
    get_profile(user_id)
        .map(|p| {
            let name = if p.owner_name.is_empty() {
                "Property Administrator".to_string()
            } else {
                p.owner_name
            };
            let phone = if p.phone.is_empty() {
                "—".to_string()
            } else {
                p.phone
            };
            (name, phone)
        })
        .unwrap_or_else(|| ("Property Administrator".to_string(), "—".to_string()))
}

pub fn list_properties(user_id: i64) -> Vec<Property> {
    let Ok(conn) = open_conn() else {
        return Vec::new();
    };
    let Ok(mut stmt) = conn.prepare(
        "SELECT id, user_id, name, address, property_type, bhk, area_sqft, rate_per_sqft,
                rent, water_available, water_meter_type, electricity_available, card_color, owner_members
         FROM properties WHERE user_id=?1 ORDER BY id DESC",
    ) else {
        return Vec::new();
    };
    stmt.query_map(params![user_id], |r| {
        Ok(Property {
            id: r.get(0)?,
            user_id: r.get(1)?,
            name: r.get(2)?,
            address: r.get(3)?,
            property_type: r.get(4)?,
            bhk: r.get(5)?,
            area_sqft: r.get(6)?,
            rate_per_sqft: r.get(7)?,
            rent: r.get(8)?,
            water_available: r.get::<_, i32>(9)? != 0,
            water_meter_type: r
                .get::<_, Option<String>>(10)?
                .unwrap_or_else(|| "Common".to_string()),
            electricity_available: r.get::<_, i32>(11)? != 0,
            card_color: r
                .get::<_, Option<String>>(12)?
                .unwrap_or_else(|| "#10B981".to_string()),
            owner_members: r.get::<_, Option<i32>>(13)?.unwrap_or(1),
        })
    })
    .map(|iter| iter.flatten().collect())
    .unwrap_or_default()
}

pub fn save_property(prop: &Property, is_edit: bool) -> Result<(), String> {
    let conn = open_conn().map_err(|e| e.to_string())?;
    let water = if prop.water_available { 1 } else { 0 };
    let elec = if prop.electricity_available { 1 } else { 0 };
    if is_edit {
        conn.execute(
            "UPDATE properties SET name=?1, address=?2, property_type=?3, bhk=?4, area_sqft=?5,
             rate_per_sqft=?6, rent=?7, water_available=?8, water_meter_type=?9,
             electricity_available=?10, owner_members=?11 WHERE id=?12",
            params![
                prop.name,
                prop.address,
                prop.property_type,
                prop.bhk,
                prop.area_sqft,
                prop.rate_per_sqft,
                prop.rent,
                water,
                prop.water_meter_type,
                elec,
                prop.owner_members,
                prop.id
            ],
        )
        .map_err(|e| e.to_string())?;
    } else {
        conn.execute(
            "INSERT INTO properties (user_id, name, address, property_type, bhk, area_sqft,
             rate_per_sqft, rent, water_available, water_meter_type, electricity_available, owner_members)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                prop.user_id,
                prop.name,
                prop.address,
                prop.property_type,
                prop.bhk,
                prop.area_sqft,
                prop.rate_per_sqft,
                prop.rent,
                water,
                prop.water_meter_type,
                elec,
                prop.owner_members
            ],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn delete_property(pid: i64) -> Result<(), String> {
    let conn = open_conn().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM properties WHERE id=?1", params![pid])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn list_tenants(user_id: i64, active_only: bool) -> Vec<Tenant> {
    let Ok(conn) = open_conn() else {
        return Vec::new();
    };
    let sql = if active_only {
        "SELECT t.id, t.user_id, t.property_id, t.tenant_uid, t.name, t.phone,
                t.permanent_address, t.security_deposit, t.monthly_rent,
                t.entry_date, t.exit_date, t.occupants_count, t.is_active,
                p.name, p.address, p.water_meter_type
         FROM tenants t JOIN properties p ON t.property_id = p.id
         WHERE t.user_id=?1 AND t.is_active=1 ORDER BY t.id DESC"
    } else {
        "SELECT t.id, t.user_id, t.property_id, t.tenant_uid, t.name, t.phone,
                t.permanent_address, t.security_deposit, t.monthly_rent,
                t.entry_date, t.exit_date, t.occupants_count, t.is_active,
                p.name, p.address, p.water_meter_type
         FROM tenants t JOIN properties p ON t.property_id = p.id
         WHERE t.user_id=?1 ORDER BY t.is_active DESC, t.id DESC"
    };
    let Ok(mut stmt) = conn.prepare(sql) else {
        return Vec::new();
    };
    stmt.query_map(params![user_id], |r| {
        Ok(Tenant {
            id: r.get(0)?,
            user_id: r.get(1)?,
            property_id: r.get(2)?,
            tenant_uid: r.get(3)?,
            name: r.get(4)?,
            phone: r.get(5)?,
            permanent_address: r.get(6)?,
            security_deposit: r.get(7)?,
            monthly_rent: r.get(8)?,
            entry_date: r.get(9)?,
            exit_date: r.get(10)?,
            occupants_count: r.get::<_, Option<i32>>(11)?.unwrap_or(1),
            is_active: r.get::<_, i32>(12)? != 0,
            property_name: r.get(13)?,
            property_address: r.get(14)?,
            water_meter_type: r
                .get::<_, Option<String>>(15)?
                .unwrap_or_else(|| "Common".to_string()),
        })
    })
    .map(|iter| iter.flatten().collect())
    .unwrap_or_default()
}

pub fn save_tenant(t: &Tenant, is_edit: bool) -> Result<i64, String> {
    let conn = open_conn().map_err(|e| e.to_string())?;
    if is_edit {
        conn.execute(
            "UPDATE tenants SET property_id=?1, name=?2, phone=?3, permanent_address=?4,
             security_deposit=?5, monthly_rent=?6, entry_date=?7, occupants_count=?8
             WHERE id=?9",
            params![
                t.property_id,
                t.name,
                t.phone,
                t.permanent_address,
                t.security_deposit,
                t.monthly_rent,
                t.entry_date,
                t.occupants_count,
                t.id
            ],
        )
        .map_err(|e| e.to_string())?;
        Ok(t.id)
    } else {
        let occupied: bool = conn
            .query_row(
                "SELECT 1 FROM tenants WHERE property_id=?1 AND is_active=1 LIMIT 1",
                params![t.property_id],
                |_| Ok(true),
            )
            .unwrap_or(false);
        if occupied {
            return Err("This property already has an active tenant.".to_string());
        }
        let mut used = HashSet::new();
        {
            let mut stmt = conn
                .prepare("SELECT tenant_uid FROM tenants")
                .map_err(|e| e.to_string())?;
            let iter = stmt
                .query_map([], |r| r.get::<_, String>(0))
                .map_err(|e| e.to_string())?;
            for u in iter.flatten() {
                used.insert(u);
            }
        }
        let mut n = used.len() + 1;
        let uid_str = loop {
            let candidate = format!("TNT-{n:05}");
            if !used.contains(&candidate) {
                break candidate;
            }
            n += 1;
        };
        conn.execute(
            "INSERT INTO tenants (user_id, property_id, tenant_uid, name, phone, permanent_address,
             security_deposit, monthly_rent, entry_date, occupants_count, is_active)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 1)",
            params![
                t.user_id,
                t.property_id,
                uid_str,
                t.name,
                t.phone,
                t.permanent_address,
                t.security_deposit,
                t.monthly_rent,
                t.entry_date,
                t.occupants_count
            ],
        )
        .map_err(|e| e.to_string())?;
        Ok(conn.last_insert_rowid())
    }
}

pub fn toggle_tenant_active(tid: i64, prop_id: i64, activate: bool) -> Result<(), String> {
    let conn = open_conn().map_err(|e| e.to_string())?;
    if activate {
        let occupied: bool = conn
            .query_row(
                "SELECT 1 FROM tenants WHERE property_id=?1 AND is_active=1 AND id!=?2 LIMIT 1",
                params![prop_id, tid],
                |_| Ok(true),
            )
            .unwrap_or(false);
        if occupied {
            return Err("This property already has another active tenant.".to_string());
        }
    }
    conn.execute(
        "UPDATE tenants SET is_active=?1 WHERE id=?2",
        params![if activate { 1 } else { 0 }, tid],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn delete_tenant_and_data(user_id: i64, tid: i64) -> Result<(), String> {
    let conn = open_conn().map_err(|e| e.to_string())?;
    let info: Option<(String, String, String, String)> = conn
        .query_row(
            "SELECT t.name, t.tenant_uid, p.address, p.name
             FROM tenants t JOIN properties p ON t.property_id=p.id WHERE t.id=?1",
            params![tid],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()
        .map_err(|e| e.to_string())?;

    conn.execute("DELETE FROM tenant_bills WHERE tenant_id=?1", params![tid])
        .map_err(|e| e.to_string())?;
    conn.execute(
        "DELETE FROM tenant_transactions WHERE tenant_id=?1",
        params![tid],
    )
    .map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM tenants WHERE id=?1", params![tid])
        .map_err(|e| e.to_string())?;
    drop(conn);

    if let Some((tname, tuid, addr, pname)) = info {
        let tdir = crate::fs_paths::get_tenant_dir(user_id, &addr, &pname, &tname, &tuid);
        if tdir.exists() {
            let _ = fs::remove_dir_all(&tdir);
            log_info(&format!("Deleted tenant folder: {}", tdir.display()));
        }
    }
    Ok(())
}

pub fn get_tenant_balance(tenant_id: i64) -> f64 {
    let Ok(conn) = open_conn() else {
        return 0.0;
    };
    let Ok(mut stmt) = conn.prepare(
        "SELECT txn_type, SUM(amount) FROM tenant_transactions WHERE tenant_id=?1 GROUP BY txn_type",
    ) else {
        return 0.0;
    };
    let mut debits = 0.0;
    let mut credits = 0.0;
    if let Ok(iter) = stmt.query_map(params![tenant_id], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, Option<f64>>(1)?))
    }) {
        for (ttype, sum) in iter.flatten() {
            let s = sum.unwrap_or(0.0);
            if is_debit_type(&ttype) {
                debits += s;
            } else if is_credit_type(&ttype) {
                credits += s;
            }
        }
    }
    debits - credits
}

pub fn get_owner_max_members(user_id: i64) -> i32 {
    open_conn()
        .ok()
        .and_then(|c| {
            c.query_row(
                "SELECT COALESCE(MAX(owner_members), 1) FROM properties WHERE user_id=?1",
                params![user_id],
                |r| r.get::<_, i32>(0),
            )
            .ok()
        })
        .unwrap_or(1)
}

pub fn fetch_campus_water_record(user_id: i64, billing_month: &str) -> Option<CampusWaterRecord> {
    let conn = open_conn().ok()?;
    conn.query_row(
        "SELECT id, billing_month, reading_date, prev_reading, pres_reading, rate_elec,
                total_bill, total_persons, rate_per_person, breakdown_json, remarks
         FROM campus_water_records WHERE user_id=?1 AND billing_month=?2",
        params![user_id, billing_month],
        |r| {
            Ok(CampusWaterRecord {
                id: r.get(0)?,
                billing_month: r.get(1)?,
                reading_date: r.get(2)?,
                prev_reading: r.get(3)?,
                pres_reading: r.get(4)?,
                rate_elec: r.get(5)?,
                total_bill: r.get(6)?,
                total_persons: r.get(7)?,
                rate_per_person: r.get(8)?,
                breakdown_json: r.get::<_, Option<String>>(9)?.unwrap_or_default(),
                remarks: r.get::<_, Option<String>>(10)?.unwrap_or_default(),
            })
        },
    )
    .optional()
    .ok()
    .flatten()
}

pub fn fetch_last_water_reading(user_id: i64) -> Option<(f64, f64)> {
    let conn = open_conn().ok()?;
    conn.query_row(
        "SELECT pres_reading, rate_elec FROM campus_water_records WHERE user_id=?1 ORDER BY id DESC LIMIT 1",
        params![user_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .optional()
    .ok()
    .flatten()
}

pub fn upsert_campus_water_record(
    user_id: i64,
    billing_month: &str,
    reading_date: &str,
    prev_reading: f64,
    pres_reading: f64,
    rate_elec: f64,
    total_bill: f64,
    total_persons: i32,
    rate_per_person: f64,
    breakdown_json: &str,
    remarks: &str,
) -> Result<(), String> {
    let conn = open_conn().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO campus_water_records
         (user_id, billing_month, reading_date, prev_reading, pres_reading, rate_elec,
          total_bill, total_persons, rate_per_person, breakdown_json, remarks)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
         ON CONFLICT(user_id, billing_month) DO UPDATE SET
             reading_date=excluded.reading_date,
             prev_reading=excluded.prev_reading,
             pres_reading=excluded.pres_reading,
             rate_elec=excluded.rate_elec,
             total_bill=excluded.total_bill,
             total_persons=excluded.total_persons,
             rate_per_person=excluded.rate_per_person,
             breakdown_json=excluded.breakdown_json,
             remarks=excluded.remarks",
        params![
            user_id,
            billing_month,
            reading_date,
            prev_reading,
            pres_reading,
            rate_elec,
            total_bill,
            total_persons,
            rate_per_person,
            breakdown_json,
            remarks
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn get_last_meter_readings(tenant_id: i64) -> (f64, f64) {
    open_conn()
        .ok()
        .and_then(|c| {
            c.query_row(
                "SELECT elec_pres, water_pres FROM tenant_bills WHERE tenant_id=?1 ORDER BY id DESC LIMIT 1",
                params![tenant_id],
                |r| Ok((r.get::<_, Option<f64>>(0)?.unwrap_or(0.0), r.get::<_, Option<f64>>(1)?.unwrap_or(0.0))),
            )
            .ok()
        })
        .unwrap_or((0.0, 0.0))
}

pub fn fetch_tenant_ledger(tenant_id: i64) -> Vec<TenantTransaction> {
    let Ok(conn) = open_conn() else {
        return Vec::new();
    };
    let Ok(mut stmt) = conn.prepare(
        "SELECT id, user_id, tenant_id, property_id, txn_date, txn_type, description,
                amount, payment_method, reference_no, linked_bill_id, affects_deposit, notes
         FROM tenant_transactions WHERE tenant_id=?1 ORDER BY txn_date ASC, id ASC",
    ) else {
        return Vec::new();
    };
    stmt.query_map(params![tenant_id], |r| {
        Ok(TenantTransaction {
            id: r.get(0)?,
            user_id: r.get(1)?,
            tenant_id: r.get(2)?,
            property_id: r.get(3)?,
            txn_date: r.get(4)?,
            txn_type: r.get(5)?,
            description: r.get::<_, Option<String>>(6)?.unwrap_or_default(),
            amount: r.get(7)?,
            payment_method: r.get::<_, Option<String>>(8)?.unwrap_or_default(),
            reference_no: r.get::<_, Option<String>>(9)?.unwrap_or_default(),
            linked_bill_id: r.get(10)?,
            affects_deposit: r.get::<_, Option<i32>>(11)?.unwrap_or(0) != 0,
            notes: r.get::<_, Option<String>>(12)?.unwrap_or_default(),
        })
    })
    .map(|iter| iter.flatten().collect())
    .unwrap_or_default()
}

pub fn fetch_tenant_totals(tenant_id: i64) -> (f64, f64) {
    let Ok(conn) = open_conn() else {
        return (0.0, 0.0);
    };
    let billed = conn
        .query_row(
            "SELECT COALESCE(SUM(amount),0) FROM tenant_transactions WHERE tenant_id=?1 AND txn_type='bill'",
            params![tenant_id],
            |r| r.get::<_, f64>(0),
        )
        .unwrap_or(0.0);
    let paid_gross = conn
        .query_row(
            "SELECT COALESCE(SUM(amount),0) FROM tenant_transactions WHERE tenant_id=?1 AND txn_type IN ('payment','advance','held_reserve')",
            params![tenant_id],
            |r| r.get::<_, f64>(0),
        )
        .unwrap_or(0.0);
    let credit_refunded = conn
        .query_row(
            "SELECT COALESCE(SUM(amount),0) FROM tenant_transactions WHERE tenant_id=?1 AND txn_type IN ('credit_refund','held_refund')",
            params![tenant_id],
            |r| r.get::<_, f64>(0),
        )
        .unwrap_or(0.0);
    let paid = round2((paid_gross - credit_refunded).max(0.0));
    (billed, paid)
}

pub fn get_tenant_held_reserve(tenant_id: i64) -> f64 {
    let Ok(conn) = open_conn() else {
        return 0.0;
    };
    let added = conn
        .query_row(
            "SELECT COALESCE(SUM(amount),0) FROM tenant_transactions WHERE tenant_id=?1 AND txn_type='held_reserve'",
            params![tenant_id],
            |r| r.get::<_, f64>(0),
        )
        .unwrap_or(0.0);
    let used = conn
        .query_row(
            "SELECT COALESCE(SUM(amount),0) FROM tenant_transactions WHERE tenant_id=?1 AND txn_type IN ('held_applied','held_refund')",
            params![tenant_id],
            |r| r.get::<_, f64>(0),
        )
        .unwrap_or(0.0);
    round2((added - used).max(0.0))
}

pub fn fetch_tenant_bills(tenant_id: i64) -> Vec<TenantBill> {
    let Ok(conn) = open_conn() else {
        return Vec::new();
    };
    let Ok(mut stmt) = conn.prepare(
        "SELECT id, user_id, tenant_id, billing_month, bill_date, base_rent,
                elec_prev, elec_pres, elec_units, elec_rate, elec_total,
                water_prev, water_pres, water_units, water_rate, water_total,
                discount_total, prev_due, total_payable, amount_paid, balance_remaining,
                payment_status, settled_status, guests_count, owner_members_snapshot,
                campus_persons_snapshot, remarks, common_note, water_note
         FROM tenant_bills WHERE tenant_id=?1 ORDER BY bill_date ASC, id ASC",
    ) else {
        return Vec::new();
    };
    stmt.query_map(params![tenant_id], map_bill)
        .map(|iter| iter.flatten().collect())
        .unwrap_or_default()
}

pub fn fetch_bill_by_id(bill_id: i64) -> Option<TenantBill> {
    let conn = open_conn().ok()?;
    conn.query_row(
        "SELECT id, user_id, tenant_id, billing_month, bill_date, base_rent,
                elec_prev, elec_pres, elec_units, elec_rate, elec_total,
                water_prev, water_pres, water_units, water_rate, water_total,
                discount_total, prev_due, total_payable, amount_paid, balance_remaining,
                payment_status, settled_status, guests_count, owner_members_snapshot,
                campus_persons_snapshot, remarks, common_note, water_note
         FROM tenant_bills WHERE id=?1",
        params![bill_id],
        map_bill,
    )
    .optional()
    .ok()
    .flatten()
}

fn map_bill(r: &rusqlite::Row<'_>) -> rusqlite::Result<TenantBill> {
    Ok(TenantBill {
        id: r.get(0)?,
        user_id: r.get(1)?,
        tenant_id: r.get(2)?,
        billing_month: r.get(3)?,
        bill_date: r.get(4)?,
        base_rent: r.get(5)?,
        elec_prev: r.get::<_, Option<f64>>(6)?.unwrap_or(0.0),
        elec_pres: r.get::<_, Option<f64>>(7)?.unwrap_or(0.0),
        elec_units: r.get::<_, Option<f64>>(8)?.unwrap_or(0.0),
        elec_rate: r.get::<_, Option<f64>>(9)?.unwrap_or(0.0),
        elec_total: r.get::<_, Option<f64>>(10)?.unwrap_or(0.0),
        water_prev: r.get::<_, Option<f64>>(11)?.unwrap_or(0.0),
        water_pres: r.get::<_, Option<f64>>(12)?.unwrap_or(0.0),
        water_units: r.get::<_, Option<f64>>(13)?.unwrap_or(0.0),
        water_rate: r.get::<_, Option<f64>>(14)?.unwrap_or(0.0),
        water_total: r.get::<_, Option<f64>>(15)?.unwrap_or(0.0),
        discount_total: r.get::<_, Option<f64>>(16)?.unwrap_or(0.0),
        prev_due: r.get::<_, Option<f64>>(17)?.unwrap_or(0.0),
        total_payable: r.get(18)?,
        amount_paid: r.get::<_, Option<f64>>(19)?.unwrap_or(0.0),
        balance_remaining: r.get(20)?,
        payment_status: r
            .get::<_, Option<String>>(21)?
            .unwrap_or_else(|| "Unpaid".to_string()),
        settled_status: r
            .get::<_, Option<String>>(22)?
            .unwrap_or_else(|| "unpaid".to_string()),
        guests_count: r.get::<_, Option<i32>>(23)?.unwrap_or(0),
        owner_members_snapshot: r.get::<_, Option<i32>>(24)?.unwrap_or(1),
        campus_persons_snapshot: r.get::<_, Option<i32>>(25)?.unwrap_or(0),
        remarks: r.get::<_, Option<String>>(26)?.unwrap_or_default(),
        common_note: r.get::<_, Option<String>>(27)?.unwrap_or_default(),
        water_note: r.get::<_, Option<String>>(28)?.unwrap_or_default(),
    })
}

pub fn fetch_unpaid_bills_for_tenant(tenant_id: i64) -> Vec<TenantBill> {
    fetch_tenant_bills(tenant_id)
        .into_iter()
        .filter(|b| {
            b.balance_remaining > 0.001
                && b.payment_status != "Paid"
                && !matches!(
                    b.settled_status.as_str(),
                    "closed" | "closed_manual" | "settled" | "settled_deposit"
                )
        })
        .collect()
}

pub fn fetch_txn_by_id(txn_id: i64) -> Option<TenantTransaction> {
    let conn = open_conn().ok()?;
    conn.query_row(
        "SELECT id, user_id, tenant_id, property_id, txn_date, txn_type, description,
                amount, payment_method, reference_no, linked_bill_id, affects_deposit, notes
         FROM tenant_transactions WHERE id=?1",
        params![txn_id],
        |r| {
            Ok(TenantTransaction {
                id: r.get(0)?,
                user_id: r.get(1)?,
                tenant_id: r.get(2)?,
                property_id: r.get(3)?,
                txn_date: r.get(4)?,
                txn_type: r.get(5)?,
                description: r.get::<_, Option<String>>(6)?.unwrap_or_default(),
                amount: r.get(7)?,
                payment_method: r.get::<_, Option<String>>(8)?.unwrap_or_default(),
                reference_no: r.get::<_, Option<String>>(9)?.unwrap_or_default(),
                linked_bill_id: r.get(10)?,
                affects_deposit: r.get::<_, Option<i32>>(11)?.unwrap_or(0) != 0,
                notes: r.get::<_, Option<String>>(12)?.unwrap_or_default(),
            })
        },
    )
    .optional()
    .ok()
    .flatten()
}

pub fn get_tab_gates(user_id: i64) -> TabGates {
    let Ok(conn) = open_conn() else {
        return TabGates {
            has_profile: false,
            has_props: false,
            has_common_water: false,
            has_active_tenants: false,
        };
    };
    let has_profile = conn
        .query_row(
            "SELECT 1 FROM profiles WHERE user_id=?1 LIMIT 1",
            params![user_id],
            |_| Ok(true),
        )
        .unwrap_or(false);
    let has_props = conn
        .query_row(
            "SELECT 1 FROM properties WHERE user_id=?1 LIMIT 1",
            params![user_id],
            |_| Ok(true),
        )
        .unwrap_or(false);
    let has_common_water = conn
        .query_row(
            "SELECT 1 FROM properties WHERE user_id=?1 AND water_meter_type='Common' LIMIT 1",
            params![user_id],
            |_| Ok(true),
        )
        .unwrap_or(false);
    let has_active_tenants = conn
        .query_row(
            "SELECT 1 FROM tenants WHERE user_id=?1 AND is_active=1 LIMIT 1",
            params![user_id],
            |_| Ok(true),
        )
        .unwrap_or(false);
    TabGates {
        has_profile,
        has_props,
        has_common_water,
        has_active_tenants,
    }
}

pub fn get_dashboard_metrics(user_id: i64) -> DashboardMetrics {
    let Ok(conn) = open_conn() else {
        return DashboardMetrics {
            total_billed: 0.0,
            total_collected: 0.0,
            total_outstanding: 0.0,
            advance_credit: 0.0,
            held_reserve_total: 0.0,
            deposits_held: 0.0,
            unpaid_count: 0,
            active_tenants: 0,
            property_count: 0,
            months: vec!["—".into(); 6],
            billed_series: vec![0.0; 6],
            collected_series: vec![0.0; 6],
            unpaid_bills: Vec::new(),
        };
    };

    let total_billed = round2(
        conn.query_row(
            "SELECT COALESCE(SUM(amount),0) FROM tenant_transactions WHERE user_id=?1 AND txn_type='bill'",
            params![user_id],
            |r| r.get::<_, f64>(0),
        )
        .unwrap_or(0.0),
    );
    let total_collected_gross = conn
        .query_row(
            "SELECT COALESCE(SUM(amount),0) FROM tenant_transactions WHERE user_id=?1 AND txn_type IN ('payment','advance','held_reserve')",
            params![user_id],
            |r| r.get::<_, f64>(0),
        )
        .unwrap_or(0.0);
    let total_credit_refunded = conn
        .query_row(
            "SELECT COALESCE(SUM(amount),0) FROM tenant_transactions WHERE user_id=?1 AND txn_type IN ('credit_refund','held_refund')",
            params![user_id],
            |r| r.get::<_, f64>(0),
        )
        .unwrap_or(0.0);
    let total_collected = round2((total_collected_gross - total_credit_refunded).max(0.0));
    let deposits_held = conn
        .query_row(
            "SELECT COALESCE(SUM(security_deposit),0) FROM tenants WHERE user_id=?1 AND is_active=1",
            params![user_id],
            |r| r.get::<_, f64>(0),
        )
        .unwrap_or(0.0);
    let unpaid_count = conn
        .query_row(
            "SELECT COUNT(*) FROM tenant_bills WHERE user_id=?1 AND balance_remaining > 0.009
             AND payment_status != 'Paid'
             AND settled_status NOT IN ('closed', 'closed_manual', 'settled', 'settled_deposit')",
            params![user_id],
            |r| r.get::<_, i64>(0),
        )
        .unwrap_or(0);
    let active_tenants = conn
        .query_row(
            "SELECT COUNT(*) FROM tenants WHERE user_id=?1 AND is_active=1",
            params![user_id],
            |r| r.get::<_, i64>(0),
        )
        .unwrap_or(0);
    let property_count = conn
        .query_row(
            "SELECT COUNT(*) FROM properties WHERE user_id=?1",
            params![user_id],
            |r| r.get::<_, i64>(0),
        )
        .unwrap_or(0);

    let mut total_outstanding = 0.0;
    let mut advance_credit = 0.0;
    let mut held_reserve_total = 0.0;
    if let Ok(mut stmt) = conn.prepare("SELECT id, is_active FROM tenants WHERE user_id=?1") {
        if let Ok(iter) = stmt.query_map(params![user_id], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, i32>(1)? != 0))
        }) {
            for (tid, is_act) in iter.flatten() {
                let b = get_tenant_balance(tid);
                if b > 0.009 {
                    total_outstanding += b;
                } else if b < -0.009 && is_act {
                    advance_credit += -b;
                }
                if is_act {
                    held_reserve_total += get_tenant_held_reserve(tid);
                }
            }
        }
    }
    total_outstanding = round2(total_outstanding);
    advance_credit = round2(advance_credit);
    held_reserve_total = round2(held_reserve_total);

    let mut months = Vec::with_capacity(6);
    let mut billed_series = Vec::with_capacity(6);
    let mut collected_series = Vec::with_capacity(6);
    let today = Local::now().date_naive();
    for i in (0..6).rev() {
        let d = shift_months(today, -i);
        let mon_idx = (d.month() - 1) as usize;
        let m_label = MONTHS[mon_idx].to_uppercase();
        let m_str = format!("{} {}", MONTHS[mon_idx], d.year());
        months.push(m_label);

        let b_val = round2(
            conn.query_row(
                "SELECT COALESCE(SUM(
                     CASE
                         WHEN ROUND(MAX(0, COALESCE(base_rent,0)+COALESCE(elec_total,0)+COALESCE(water_total,0)-COALESCE(discount_total,0)), 2) > 0.009
                         THEN ROUND(MAX(0, COALESCE(base_rent,0)+COALESCE(elec_total,0)+COALESCE(water_total,0)-COALESCE(discount_total,0)), 2)
                         ELSE ROUND(MAX(0, total_payable - COALESCE(prev_due,0)), 2)
                     END
                 ), 0) FROM tenant_bills WHERE user_id=?1 AND billing_month=?2",
                params![user_id, m_str],
                |r| r.get::<_, f64>(0),
            )
            .unwrap_or(0.0),
        );
        let c_val = round2(
            conn.query_row(
                "SELECT COALESCE(SUM(amount_paid),0) FROM tenant_bills WHERE user_id=?1 AND billing_month=?2",
                params![user_id, m_str],
                |r| r.get::<_, f64>(0),
            )
            .unwrap_or(0.0),
        );
        billed_series.push(b_val);
        collected_series.push(c_val);
    }

    let mut unpaid_bills = Vec::new();
    if let Ok(mut stmt) = conn.prepare(
        "SELECT b.id, t.name, p.name, b.billing_month, b.balance_remaining, b.bill_date
         FROM tenant_bills b JOIN tenants t ON b.tenant_id = t.id
         JOIN properties p ON t.property_id = p.id
         WHERE b.user_id=?1 AND b.balance_remaining > 0.001
           AND b.payment_status != 'Paid'
           AND b.settled_status NOT IN ('closed', 'closed_manual', 'settled', 'settled_deposit')
         ORDER BY b.bill_date ASC LIMIT 50",
    ) {
        if let Ok(iter) = stmt.query_map(params![user_id], |r| {
            Ok(UnpaidBillSummary {
                bill_id: r.get(0)?,
                tenant_name: r.get(1)?,
                property_name: r.get(2)?,
                billing_month: r.get(3)?,
                balance_remaining: r.get(4)?,
                bill_date: r.get(5)?,
            })
        }) {
            unpaid_bills = iter.flatten().collect();
        }
    }

    DashboardMetrics {
        total_billed,
        total_collected,
        total_outstanding,
        advance_credit,
        held_reserve_total,
        deposits_held,
        unpaid_count,
        active_tenants,
        property_count,
        months,
        billed_series,
        collected_series,
        unpaid_bills,
    }
}

pub fn shift_months(date: NaiveDate, delta: i32) -> NaiveDate {
    let total = date.year() * 12 + (date.month() as i32 - 1) + delta;
    let year = total.div_euclid(12);
    let month = (total.rem_euclid(12) + 1) as u32;
    NaiveDate::from_ymd_opt(year, month, 1).unwrap_or(date)
}

pub fn get_deposits_report(user_id: i64) -> Vec<DepositRow> {
    let Ok(conn) = open_conn() else {
        return Vec::new();
    };
    let Ok(mut stmt) = conn.prepare(
        "SELECT t.id, t.name, p.name, t.security_deposit, t.is_active
         FROM tenants t JOIN properties p ON t.property_id=p.id
         WHERE t.user_id=?1 ORDER BY t.is_active DESC, t.name ASC",
    ) else {
        return Vec::new();
    };
    let tenants: Vec<(i64, String, String, f64, bool)> = stmt
        .query_map(params![user_id], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get::<_, Option<f64>>(3)?.unwrap_or(0.0),
                r.get::<_, i32>(4)? != 0,
            ))
        })
        .map(|it| it.flatten().collect())
        .unwrap_or_default();

    let mut out = Vec::with_capacity(tenants.len());
    for (tid, tname, pname, dep, active) in tenants {
        let sum_type = |tt: &str| -> f64 {
            conn.query_row(
                "SELECT COALESCE(SUM(amount),0) FROM tenant_transactions WHERE tenant_id=?1 AND txn_type=?2",
                params![tid, tt],
                |r| r.get::<_, f64>(0),
            )
            .unwrap_or(0.0)
        };
        let dmg = sum_type("damage_charge");
        let adj = sum_type("deposit_adjust");
        let refund = sum_type("deposit_refund");
        let adjusted = dmg + adj + refund;
        out.push(DepositRow {
            tenant_name: tname,
            property_name: pname,
            deposit_held: dep,
            adjusted,
            net_held: dep - adjusted,
            is_active: active,
        });
    }
    out
}

pub fn get_tenant_by_id(tid: i64) -> Option<Tenant> {
    let conn = open_conn().ok()?;
    conn.query_row(
        "SELECT t.id, t.user_id, t.property_id, t.tenant_uid, t.name, t.phone,
                t.permanent_address, t.security_deposit, t.monthly_rent,
                t.entry_date, t.exit_date, t.occupants_count, t.is_active,
                p.name, p.address, p.water_meter_type
         FROM tenants t JOIN properties p ON t.property_id = p.id
         WHERE t.id=?1",
        params![tid],
        |r| {
            Ok(Tenant {
                id: r.get(0)?,
                user_id: r.get(1)?,
                property_id: r.get(2)?,
                tenant_uid: r.get(3)?,
                name: r.get(4)?,
                phone: r.get(5)?,
                permanent_address: r.get(6)?,
                security_deposit: r.get(7)?,
                monthly_rent: r.get(8)?,
                entry_date: r.get(9)?,
                exit_date: r.get(10)?,
                occupants_count: r.get::<_, Option<i32>>(11)?.unwrap_or(1),
                is_active: r.get::<_, i32>(12)? != 0,
                property_name: r.get(13)?,
                property_address: r.get(14)?,
                water_meter_type: r
                    .get::<_, Option<String>>(15)?
                    .unwrap_or_else(|| "Common".to_string()),
            })
        },
    )
    .optional()
    .ok()
    .flatten()
}
