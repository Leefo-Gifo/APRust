use crate::config::{log_error, round2};
use crate::db::{get_owner_name_phone, get_tenant_balance, log_edit, open_conn};
use crate::excel::{rebuild_tenant_ledger, update_single_water_sheet_guests};
use crate::fs_paths::{ensure_dir, get_bill_dir, get_tenant_dir};
use crate::models::{BillPdfPayload, ReceiptPdfPayload};
use crate::pdf::{generate_bill_pdfs, generate_receipt_pdfs};
use chrono::Local;
use rusqlite::{params, OptionalExtension};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

pub fn recompute_tenant_from_transactions(tenant_id: i64, regen_pdfs: bool) -> Result<(), String> {
    let conn = open_conn().map_err(|e| e.to_string())?;
    let row: Option<(i64, String, String, String, String)> = conn
        .query_row(
            "SELECT t.user_id, t.name, t.tenant_uid, p.name, p.address
             FROM tenants t JOIN properties p ON t.property_id = p.id WHERE t.id=?1",
            params![tenant_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .optional()
        .map_err(|e| e.to_string())?;
    let Some((uid, _t_name, _t_uid, _p_name, _p_addr)) = row else {
        return Ok(());
    };

    // 1. Reset every non-closed_manual bill to unpaid with balance = own_charges
    let mut own_charge_map: BTreeMap<i64, f64> = BTreeMap::new();
    {
        let mut stmt = conn
            .prepare(
                "SELECT id, base_rent, elec_total, water_total, discount_total,
                        prev_due, total_payable, settled_status
                 FROM tenant_bills WHERE tenant_id=?1",
            )
            .map_err(|e| e.to_string())?;
        let bills: Vec<(i64, f64, f64, f64, f64, f64, f64, String)> = stmt
            .query_map(params![tenant_id], |r| {
                Ok((
                    r.get(0)?,
                    r.get::<_, Option<f64>>(1)?.unwrap_or(0.0),
                    r.get::<_, Option<f64>>(2)?.unwrap_or(0.0),
                    r.get::<_, Option<f64>>(3)?.unwrap_or(0.0),
                    r.get::<_, Option<f64>>(4)?.unwrap_or(0.0),
                    r.get::<_, Option<f64>>(5)?.unwrap_or(0.0),
                    r.get::<_, Option<f64>>(6)?.unwrap_or(0.0),
                    r.get::<_, Option<String>>(7)?.unwrap_or_else(|| "unpaid".into()),
                ))
            })
            .map_err(|e| e.to_string())?
            .flatten()
            .collect();

        for (bid, b_rent, e_tot, w_tot, d_tot, p_due, tot_pay, s_stat) in bills {
            let net_comp = round2((b_rent + e_tot + w_tot - d_tot).max(0.0));
            let own_c = if net_comp > 0.009 {
                net_comp
            } else {
                round2((tot_pay - p_due).max(0.0))
            };
            own_charge_map.insert(bid, own_c);
            if s_stat == "closed_manual" {
                let _ = conn.execute(
                    "UPDATE tenant_bills
                     SET amount_paid=0, balance_remaining=0,
                         payment_status='Paid', settled_status='closed_manual'
                     WHERE id=?1",
                    params![bid],
                );
            } else {
                let _ = conn.execute(
                    "UPDATE tenant_bills
                     SET amount_paid=0, balance_remaining=?1,
                         payment_status='Unpaid', settled_status='unpaid'
                     WHERE id=?2",
                    params![own_c, bid],
                );
            }
        }
    }

    // 2. Apply linked payments capped at own_charges; spillover goes to excess_linked_pool
    let linked_payments: Vec<(i64, f64)> = {
        let mut stmt = conn
            .prepare(
                "SELECT linked_bill_id, COALESCE(SUM(amount),0)
                 FROM tenant_transactions
                 WHERE tenant_id=?1 AND txn_type IN ('payment','advance','held_applied')
                   AND linked_bill_id IS NOT NULL
                 GROUP BY linked_bill_id",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![tenant_id], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(|e| e.to_string())?
            .flatten()
            .collect();
        rows
    };

    let mut excess_linked_pool = 0.0;
    let mut affected_set = BTreeSet::new();
    for (bill_id, paid_amt_raw) in linked_payments {
        let b: Option<(f64, String)> = conn
            .query_row(
                "SELECT total_payable, settled_status FROM tenant_bills WHERE id=?1",
                params![bill_id],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get::<_, Option<String>>(1)?.unwrap_or_else(|| "unpaid".into()),
                    ))
                },
            )
            .optional()
            .map_err(|e| e.to_string())?;
        let Some((total, current_status)) = b else {
            continue;
        };
        let bill_cap = *own_charge_map.get(&bill_id).unwrap_or(&round2(total));
        let paid_amt = round2(paid_amt_raw);
        let new_paid = paid_amt.min(bill_cap);
        if paid_amt > bill_cap + 0.009 {
            excess_linked_pool = round2(excess_linked_pool + (paid_amt - bill_cap));
        }
        let mut new_bal = round2((bill_cap - new_paid).max(0.0));
        let (new_status, settled) = if new_bal <= 0.009 {
            new_bal = 0.0;
            ("Paid", if current_status == "closed_manual" { "closed_manual" } else { "closed" })
        } else if new_paid > 0.009 {
            ("Partial", if current_status == "closed_manual" { "closed_manual" } else { "partial" })
        } else {
            ("Unpaid", if current_status == "closed_manual" { "closed_manual" } else { "unpaid" })
        };
        let _ = conn.execute(
            "UPDATE tenant_bills
             SET amount_paid=?1, balance_remaining=?2, payment_status=?3, settled_status=?4
             WHERE id=?5",
            params![new_paid, new_bal, new_status, settled, bill_id],
        );
        affected_set.insert(bill_id);
    }

    // 3. Apply unlinked payments + excess_linked_pool FIFO (oldest bill first)
    let unlinked_sum: f64 = conn
        .query_row(
            "SELECT COALESCE(SUM(amount),0) FROM tenant_transactions
             WHERE tenant_id=?1 AND txn_type IN ('payment','advance','held_applied')
               AND linked_bill_id IS NULL",
            params![tenant_id],
            |r| r.get(0),
        )
        .unwrap_or(0.0);
    let credit_refund_sum: f64 = conn
        .query_row(
            "SELECT COALESCE(SUM(amount),0) FROM tenant_transactions
             WHERE tenant_id=?1 AND txn_type='credit_refund'",
            params![tenant_id],
            |r| r.get(0),
        )
        .unwrap_or(0.0);
    let mut unlinked_pool = round2((unlinked_sum + excess_linked_pool - credit_refund_sum).max(0.0));
    if unlinked_pool > 0.009 {
        let unpaid: Vec<(i64, f64, String)> = {
            let mut stmt = conn
                .prepare(
                    "SELECT id, amount_paid, settled_status FROM tenant_bills
                     WHERE tenant_id=?1 AND balance_remaining > 0.009
                       AND settled_status NOT IN ('closed','closed_manual')
                     ORDER BY bill_date ASC, id ASC",
                )
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(params![tenant_id], |r| {
                    Ok((
                        r.get(0)?,
                        r.get::<_, Option<f64>>(1)?.unwrap_or(0.0),
                        r.get::<_, Option<String>>(2)?.unwrap_or_else(|| "unpaid".into()),
                    ))
                })
                .map_err(|e| e.to_string())?
                .flatten()
                .collect();
            rows
        };
        for (bid, already, current_status) in unpaid {
            if unlinked_pool <= 0.009 {
                break;
            }
            let bill_cap = *own_charge_map.get(&bid).unwrap_or(&0.0);
            let need = round2(bill_cap - already);
            if need <= 0.009 {
                continue;
            }
            let take = round2(unlinked_pool.min(need));
            let new_paid = round2(already + take);
            let mut new_bal = round2((bill_cap - new_paid).max(0.0));
            let (new_status, settled) = if new_bal <= 0.009 {
                new_bal = 0.0;
                ("Paid", if current_status == "closed_manual" { "closed_manual" } else { "closed" })
            } else if new_paid > 0.009 {
                ("Partial", if current_status == "closed_manual" { "closed_manual" } else { "partial" })
            } else {
                ("Unpaid", if current_status == "closed_manual" { "closed_manual" } else { "unpaid" })
            };
            let _ = conn.execute(
                "UPDATE tenant_bills
                 SET amount_paid=?1, balance_remaining=?2, payment_status=?3, settled_status=?4
                 WHERE id=?5",
                params![new_paid, new_bal, new_status, settled, bid],
            );
            unlinked_pool = round2(unlinked_pool - take);
            affected_set.insert(bid);
        }
    }

    if let Ok(mut stmt) = conn.prepare(
        "SELECT id FROM tenant_bills
         WHERE tenant_id=?1 AND COALESCE(prev_due,0) > 0.009
           AND balance_remaining > 0.009
           AND settled_status NOT IN ('closed','closed_manual')",
    ) {
        if let Ok(iter) = stmt.query_map(params![tenant_id], |r| r.get::<_, i64>(0)) {
            for bid in iter.flatten() {
                affected_set.insert(bid);
            }
        }
    }
    drop(conn);

    if !regen_pdfs {
        return Ok(());
    }

    if let Err(e) = rebuild_tenant_ledger(uid, tenant_id) {
        log_error(&format!("[recompute] ledger rebuild failed for tenant {tenant_id}: {e}"));
    }

    for bid in affected_set {
        if let Err(e) = regenerate_paid_bill_pdfs(bid) {
            log_error(&format!("[recompute] bill PDF regen failed for bill {bid}: {e}"));
        }
    }

    Ok(())
}

pub fn regenerate_paid_bill_pdfs(bill_id: i64) -> Result<(), String> {
    let conn = open_conn().map_err(|e| e.to_string())?;
    let row = conn
        .query_row(
            "SELECT b.user_id, b.tenant_id, b.billing_month, b.bill_date, b.base_rent,
                    b.elec_prev, b.elec_pres, b.elec_rate, b.elec_total,
                    b.water_prev, b.water_pres, b.water_rate, b.water_total,
                    b.discount_total, b.prev_due, b.total_payable, b.amount_paid,
                    b.balance_remaining, b.guests_count, b.remarks,
                    t.name, t.tenant_uid, t.occupants_count,
                    p.name, p.address, p.water_meter_type,
                    b.common_note, b.water_note
             FROM tenant_bills b
             JOIN tenants t ON b.tenant_id = t.id
             JOIN properties p ON t.property_id = p.id
             WHERE b.id=?1",
            params![bill_id],
            |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, f64>(4)?,
                    r.get::<_, Option<f64>>(5)?.unwrap_or(0.0),
                    r.get::<_, Option<f64>>(6)?.unwrap_or(0.0),
                    r.get::<_, Option<f64>>(7)?.unwrap_or(0.0),
                    r.get::<_, Option<f64>>(8)?.unwrap_or(0.0),
                    r.get::<_, Option<f64>>(9)?.unwrap_or(0.0),
                    r.get::<_, Option<f64>>(10)?.unwrap_or(0.0),
                    r.get::<_, Option<f64>>(11)?.unwrap_or(0.0),
                    r.get::<_, Option<f64>>(12)?.unwrap_or(0.0),
                    r.get::<_, Option<f64>>(13)?.unwrap_or(0.0),
                    r.get::<_, Option<f64>>(14)?.unwrap_or(0.0),
                    r.get::<_, f64>(15)?,
                    r.get::<_, Option<f64>>(16)?.unwrap_or(0.0),
                    r.get::<_, f64>(17)?,
                    r.get::<_, Option<i32>>(18)?.unwrap_or(0),
                    r.get::<_, Option<String>>(19)?.unwrap_or_default(),
                    r.get::<_, String>(20)?,
                    r.get::<_, String>(21)?,
                    r.get::<_, Option<i32>>(22)?.unwrap_or(1),
                    r.get::<_, String>(23)?,
                    r.get::<_, String>(24)?,
                    r.get::<_, Option<String>>(25)?.unwrap_or_else(|| "Common".into()),
                    r.get::<_, Option<String>>(26)?.unwrap_or_default(),
                    r.get::<_, Option<String>>(27)?.unwrap_or_default(),
                ))
            },
        )
        .optional()
        .map_err(|e| e.to_string())?;
    let Some(r) = row else {
        return Ok(());
    };

    let prior_unpaid: f64 = conn
        .query_row(
            "SELECT COALESCE(SUM(CASE WHEN balance_remaining > 0.009 THEN balance_remaining ELSE 0 END), 0)
             FROM tenant_bills WHERE tenant_id=?1 AND (bill_date < ?2 OR (bill_date = ?2 AND id < ?3))",
            params![r.1, r.3, bill_id],
            |x| x.get(0),
        )
        .unwrap_or(0.0);
    let last_pay_date: Option<String> = conn
        .query_row(
            "SELECT txn_date FROM tenant_transactions
             WHERE linked_bill_id=?1 AND txn_type IN ('payment','advance')
             ORDER BY txn_date DESC, id DESC LIMIT 1",
            params![bill_id],
            |x| x.get(0),
        )
        .optional()
        .unwrap_or(None);
    drop(conn);

    let (owner_name, owner_phone) = get_owner_name_phone(r.0);
    let raw_prev_due = round2(r.14);
    let eff_prev_due = if raw_prev_due > 0.009 {
        round2(raw_prev_due.min(prior_unpaid))
    } else {
        raw_prev_due
    };
    let mut own_charges = round2((r.4 + r.8 + r.12 - r.13).max(0.0));
    if own_charges <= 0.009 {
        own_charges = round2((r.15 - raw_prev_due).max(0.0));
    }
    let eff_total = round2((own_charges + eff_prev_due).max(0.0));
    let is_common = r.25 != "Individual";

    let year_str = r.3.split('-').next().unwrap_or("2026");
    let paid_dir = get_bill_dir(r.0, &r.24, &r.23, &r.20, &r.21, year_str, &r.2, "Paid");

    if let Some(parent) = paid_dir.parent() {
        let legacy = parent.join("Unpaid Bills");
        if legacy.is_dir() {
            remove_matching_pdfs(&legacy, &["Bill_", "Paid_Bill_"]);
            let _ = fs::remove_dir(&legacy);
        }
    }

    if r.17 <= 0.001 {
        let payload = BillPdfPayload {
            bill_id,
            owner_name,
            owner_phone,
            property_name: r.23,
            property_address: r.24,
            tenant_name: r.20,
            tenant_uid: r.21,
            occupants_count: r.22,
            billing_month: r.2,
            bill_date: r.3,
            base_rent: r.4,
            elec_prev: r.5,
            elec_pres: r.6,
            elec_rate: r.7,
            elec_total: r.8,
            water_prev: r.9,
            water_pres: r.10,
            water_rate: r.11,
            water_total: r.12,
            is_common_water: is_common,
            discount_total: r.13,
            discount_reason: String::new(),
            render_discount_customer: true,
            prev_due: eff_prev_due,
            total_payable: eff_total,
            amount_paid: r.16,
            balance_remaining: r.17,
            remarks: r.19,
            guests_count: r.18,
            common_note: r.26,
            water_note: r.27,
            payment_date: last_pay_date,
        };
        ensure_dir(&paid_dir).map_err(|e| e.to_string())?;
        generate_bill_pdfs(&paid_dir, &payload, true)?;
    } else if is_common && !r.27.trim().is_empty() {
        let _ = update_single_water_sheet_guests(r.0, &r.2, "tenant", &r.20, r.18, &r.27);
    }
    Ok(())
}

pub fn regenerate_bill_documents(
    user_id: i64,
    bill_id: i64,
    old_year: Option<&str>,
    old_month: Option<&str>,
) -> Result<(), String> {
    let conn = open_conn().map_err(|e| e.to_string())?;
    let row = conn
        .query_row(
            "SELECT b.tenant_id, b.billing_month, b.bill_date, b.base_rent,
                    b.elec_prev, b.elec_pres, b.elec_rate, b.elec_total,
                    b.water_prev, b.water_pres, b.water_rate, b.water_total,
                    b.discount_total, b.prev_due, b.total_payable, b.amount_paid,
                    b.balance_remaining, b.guests_count, b.remarks,
                    t.name, t.tenant_uid, t.occupants_count,
                    p.name, p.address, p.water_meter_type,
                    b.common_note, b.water_note
             FROM tenant_bills b
             JOIN tenants t ON b.tenant_id = t.id
             JOIN properties p ON t.property_id = p.id
             WHERE b.id=?1",
            params![bill_id],
            |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, f64>(3)?,
                    r.get::<_, Option<f64>>(4)?.unwrap_or(0.0),
                    r.get::<_, Option<f64>>(5)?.unwrap_or(0.0),
                    r.get::<_, Option<f64>>(6)?.unwrap_or(0.0),
                    r.get::<_, Option<f64>>(7)?.unwrap_or(0.0),
                    r.get::<_, Option<f64>>(8)?.unwrap_or(0.0),
                    r.get::<_, Option<f64>>(9)?.unwrap_or(0.0),
                    r.get::<_, Option<f64>>(10)?.unwrap_or(0.0),
                    r.get::<_, Option<f64>>(11)?.unwrap_or(0.0),
                    r.get::<_, Option<f64>>(12)?.unwrap_or(0.0),
                    r.get::<_, Option<f64>>(13)?.unwrap_or(0.0),
                    r.get::<_, f64>(14)?,
                    r.get::<_, Option<f64>>(15)?.unwrap_or(0.0),
                    r.get::<_, f64>(16)?,
                    r.get::<_, Option<i32>>(17)?.unwrap_or(0),
                    r.get::<_, Option<String>>(18)?.unwrap_or_default(),
                    r.get::<_, String>(19)?,
                    r.get::<_, String>(20)?,
                    r.get::<_, Option<i32>>(21)?.unwrap_or(1),
                    r.get::<_, String>(22)?,
                    r.get::<_, String>(23)?,
                    r.get::<_, Option<String>>(24)?.unwrap_or_else(|| "Common".into()),
                    r.get::<_, Option<String>>(25)?.unwrap_or_default(),
                    r.get::<_, Option<String>>(26)?.unwrap_or_default(),
                ))
            },
        )
        .optional()
        .map_err(|e| e.to_string())?;
    drop(conn);
    let Some(r) = row else {
        return Ok(());
    };

    let new_year = r.2.split('-').next().unwrap_or("2026");
    if let (Some(oy), Some(om)) = (old_year, old_month) {
        if oy != new_year || om != r.1 {
            delete_bill_pdfs(user_id, &r.23, &r.22, &r.19, &r.20, oy, om);
        }
    }

    let (owner_name, owner_phone) = get_owner_name_phone(user_id);
    let is_common = r.24 != "Individual";
    let gen_dir = get_bill_dir(user_id, &r.23, &r.22, &r.19, &r.20, new_year, &r.1, "Generated");
    let payload = BillPdfPayload {
        bill_id,
        owner_name,
        owner_phone,
        property_name: r.22.clone(),
        property_address: r.23.clone(),
        tenant_name: r.19.clone(),
        tenant_uid: r.20.clone(),
        occupants_count: r.21,
        billing_month: r.1.clone(),
        bill_date: r.2.clone(),
        base_rent: r.3,
        elec_prev: r.4,
        elec_pres: r.5,
        elec_rate: r.6,
        elec_total: r.7,
        water_prev: r.8,
        water_pres: r.9,
        water_rate: r.10,
        water_total: r.11,
        is_common_water: is_common,
        discount_total: r.12,
        discount_reason: r.18.clone(),
        render_discount_customer: true,
        prev_due: r.13,
        total_payable: r.14,
        amount_paid: r.15,
        balance_remaining: r.16,
        remarks: r.18,
        guests_count: r.17,
        common_note: r.25,
        water_note: r.26.clone(),
        payment_date: None,
    };
    generate_bill_pdfs(&gen_dir, &payload, false)?;

    if is_common {
        let _ = update_single_water_sheet_guests(user_id, &r.1, "tenant", &r.19, r.17, &r.26);
    }
    let _ = rebuild_tenant_ledger(user_id, r.0);
    Ok(())
}

fn remove_matching_pdfs(dir: &Path, prefixes: &[&str]) {
    if let Ok(entries) = fs::read_dir(dir) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.ends_with(".pdf") && prefixes.iter().any(|p| name.starts_with(p)) {
                let _ = fs::remove_file(e.path());
            }
        }
    }
}

pub fn delete_bill_pdfs(
    user_id: i64,
    address: &str,
    property_name: &str,
    tenant_name: &str,
    tenant_uid: &str,
    year_str: &str,
    b_month: &str,
) {
    for kind in ["Generated", "Paid"] {
        let dir = get_bill_dir(user_id, address, property_name, tenant_name, tenant_uid, year_str, b_month, kind);
        if dir.is_dir() {
            remove_matching_pdfs(&dir, &["Bill_", "Paid_Bill_"]);
            let _ = fs::remove_dir(&dir);
            if let Some(month_dir) = dir.parent() {
                let _ = fs::remove_dir(month_dir);
                if let Some(year_dir) = month_dir.parent() {
                    let _ = fs::remove_dir(year_dir);
                }
            }
        }
    }
}

pub fn delete_bill_record(user_id: i64, bill_id: i64) -> Result<String, String> {
    let conn = open_conn().map_err(|e| e.to_string())?;
    let row: Option<(i64, String, String, f64, String, String, String, String, String)> = conn
        .query_row(
            "SELECT b.tenant_id, b.billing_month, b.bill_date, b.total_payable,
                    t.name, t.tenant_uid, p.name, p.address, p.water_meter_type
             FROM tenant_bills b
             JOIN tenants t ON b.tenant_id = t.id
             JOIN properties p ON t.property_id = p.id
             WHERE b.id=?1",
            params![bill_id],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                    r.get(7)?,
                    r.get::<_, Option<String>>(8)?.unwrap_or_else(|| "Common".into()),
                ))
            },
        )
        .optional()
        .map_err(|e| e.to_string())?;
    let Some((tenant_id, b_month, b_date, total_payable, t_name, t_uid, p_name, p_addr, w_meter)) = row else {
        return Err("Bill record not found.".to_string());
    };

    conn.execute(
        "UPDATE tenant_transactions SET linked_bill_id = NULL
         WHERE linked_bill_id = ?1 AND txn_type IN ('payment','advance')",
        params![bill_id],
    )
    .map_err(|e| e.to_string())?;
    conn.execute(
        "DELETE FROM tenant_transactions WHERE linked_bill_id = ?1 AND txn_type = 'bill'",
        params![bill_id],
    )
    .map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM tenant_bills WHERE id = ?1", params![bill_id])
        .map_err(|e| e.to_string())?;
    drop(conn);

    log_edit(
        user_id,
        Some(tenant_id),
        Some(bill_id),
        "delete_bill",
        Some(json!({
            "bill_id": bill_id,
            "billing_month": b_month,
            "bill_date": b_date,
            "total_payable": total_payable,
            "tenant_id": tenant_id
        })),
        None,
    );

    let year_str = b_date
        .split('-')
        .next()
        .map(|s| s.to_string())
        .unwrap_or_else(|| Local::now().format("%Y").to_string());
    delete_bill_pdfs(user_id, &p_addr, &p_name, &t_name, &t_uid, &year_str, &b_month);

    if w_meter != "Individual" {
        let _ = update_single_water_sheet_guests(user_id, &b_month, "tenant", &t_name, 0, "");
    }
    let _ = recompute_tenant_from_transactions(tenant_id, true);
    Ok(format!("Bill for {b_month} deleted successfully."))
}

pub fn delete_receipt_pdfs_for_txn(user_id: i64, tenant_id: i64, txn_id: i64) {
    let Ok(conn) = open_conn() else { return };
    let row: Option<(String, String, String, String)> = conn
        .query_row(
            "SELECT t.name, t.tenant_uid, p.name, p.address
             FROM tenants t JOIN properties p ON t.property_id = p.id WHERE t.id=?1",
            params![tenant_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()
        .unwrap_or(None);
    let Some((t_name, t_uid, p_name, p_addr)) = row else { return };
    let tag = format!("R{txn_id:05}");
    let tdir = get_tenant_dir(user_id, &p_addr, &p_name, &t_name, &t_uid);
    remove_receipts_recursive(&tdir, &tag);
}

fn remove_receipts_recursive(dir: &Path, tag: &str) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            remove_receipts_recursive(&p, tag);
        } else if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
            if name.contains(tag) && name.ends_with(".pdf") {
                let _ = fs::remove_file(p);
            }
        }
    }
}

pub fn regenerate_receipt_pdfs_for_txn(user_id: i64, txn_id: i64) -> Result<(), String> {
    let conn = open_conn().map_err(|e| e.to_string())?;
    let row = conn
        .query_row(
            "SELECT tt.tenant_id, tt.txn_date, tt.txn_type, tt.description, tt.amount,
                    tt.payment_method, tt.reference_no, tt.linked_bill_id,
                    t.name, t.tenant_uid, p.name, p.address
             FROM tenant_transactions tt
             JOIN tenants t ON tt.tenant_id = t.id
             JOIN properties p ON tt.property_id = p.id
             WHERE tt.id=?1",
            params![txn_id],
            |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, Option<String>>(3)?.unwrap_or_default(),
                    r.get::<_, f64>(4)?,
                    r.get::<_, Option<String>>(5)?.unwrap_or_default(),
                    r.get::<_, Option<String>>(6)?.unwrap_or_default(),
                    r.get::<_, Option<i64>>(7)?,
                    r.get::<_, String>(8)?,
                    r.get::<_, String>(9)?,
                    r.get::<_, String>(10)?,
                    r.get::<_, String>(11)?,
                ))
            },
        )
        .optional()
        .map_err(|e| e.to_string())?;
    let Some((tid, tdate, ttype, desc, amount, method, ref_no, linked_bill, t_name, t_uid, p_name, p_addr)) = row else {
        return Ok(());
    };

    let tag = format!("R{txn_id:05}");
    let tdir = get_tenant_dir(user_id, &p_addr, &p_name, &t_name, &t_uid);
    remove_receipts_recursive(&tdir, &tag);

    let mut year_str = tdate
        .split('-')
        .next()
        .map(|s| s.to_string())
        .unwrap_or_else(|| Local::now().format("%Y").to_string());
    let mut b_month_target: Option<String> = None;
    let mut bill_total = 0.0;
    let mut bill_rem = 0.0;

    if let Some(bid) = linked_bill {
        if let Ok(Some((bm, bd, bt, br))) = conn
            .query_row(
                "SELECT billing_month, bill_date, total_payable, balance_remaining FROM tenant_bills WHERE id=?1",
                params![bid],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, f64>(2)?,
                        r.get::<_, f64>(3)?,
                    ))
                },
            )
            .optional()
        {
            b_month_target = Some(bm);
            if let Some(y) = bd.split('-').next() {
                year_str = y.to_string();
            }
            bill_total = bt;
            bill_rem = br;
        }
    }
    drop(conn);

    let folder_month = b_month_target.clone().unwrap_or_else(|| {
        chrono::NaiveDate::parse_from_str(&tdate, "%Y-%m-%d")
            .map(|d| d.format("%b %Y").to_string())
            .unwrap_or_else(|_| Local::now().format("%b %Y").to_string())
    });

    let (owner_name, owner_phone) = get_owner_name_phone(user_id);
    let bal_after = get_tenant_balance(tid);
    let gen_dir = get_bill_dir(user_id, &p_addr, &p_name, &t_name, &t_uid, &year_str, &folder_month, "Receipts");
    let payload = ReceiptPdfPayload {
        txn_id,
        owner_name,
        owner_phone,
        property_name: p_name,
        tenant_name: t_name,
        tenant_uid: t_uid,
        amount,
        paid_date: tdate,
        payment_method: if method.is_empty() { "—".into() } else { method },
        reference_no: ref_no,
        description: if desc.is_empty() {
            if ttype == "advance" { "Advance payment".into() } else { "Payment".into() }
        } else {
            desc
        },
        balance_after: bal_after,
        linked_bill_id: linked_bill,
        linked_bill_month: b_month_target,
        linked_bill_amount: bill_total,
        linked_bill_remaining: bill_rem,
    };
    generate_receipt_pdfs(&gen_dir, &payload)?;
    Ok(())
}
