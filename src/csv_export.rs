use crate::config::fmt_date_dmy;
use crate::db::open_conn;
use crate::fs_paths::ensure_dir;
use rusqlite::params;
use std::path::Path;

pub fn export_transactions_csv(user_id: i64, output_path: &Path) -> Result<usize, String> {
    if let Some(parent) = output_path.parent() {
        ensure_dir(parent).map_err(|e| e.to_string())?;
    }
    let conn = open_conn().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT tt.txn_date, t.name, p.name, tt.txn_type, tt.description,
                    tt.amount, tt.payment_method, tt.reference_no, tt.notes
             FROM tenant_transactions tt
             JOIN tenants t ON tt.tenant_id = t.id
             JOIN properties p ON tt.property_id = p.id
             WHERE tt.user_id=?1 ORDER BY tt.txn_date ASC, tt.id ASC",
        )
        .map_err(|e| e.to_string())?;

    let mut wtr = csv::Writer::from_path(output_path).map_err(|e| e.to_string())?;
    wtr.write_record([
        "Date",
        "Tenant",
        "Property",
        "Type",
        "Description",
        "Amount",
        "Method",
        "Reference",
        "Notes",
    ])
    .map_err(|e| e.to_string())?;

    let mut count = 0usize;
    let iter = stmt
        .query_map(params![user_id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, Option<String>>(4)?.unwrap_or_default(),
                r.get::<_, f64>(5)?,
                r.get::<_, Option<String>>(6)?.unwrap_or_default(),
                r.get::<_, Option<String>>(7)?.unwrap_or_default(),
                r.get::<_, Option<String>>(8)?.unwrap_or_default(),
            ))
        })
        .map_err(|e| e.to_string())?;

    for row in iter.flatten() {
        wtr.write_record([
            fmt_date_dmy(&row.0),
            row.1,
            row.2,
            row.3,
            row.4,
            format!("{:.2}", row.5),
            row.6,
            row.7,
            row.8,
        ])
        .map_err(|e| e.to_string())?;
        count += 1;
    }
    wtr.flush().map_err(|e| e.to_string())?;
    Ok(count)
}
