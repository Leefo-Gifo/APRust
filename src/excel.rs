use crate::config::{fmt_date_dmy, fmt_money, log_error, round2};
use crate::db::open_conn;
use crate::fs_paths::{ensure_dir, get_master_water_path, get_tenant_dir};
use crate::models::WaterPartyRow;
use chrono::Local;
use regex::Regex;
use rusqlite::{params, OptionalExtension};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use umya_spreadsheet::{
    reader, writer, Border, HorizontalAlignmentValues, Spreadsheet, VerticalAlignmentValues,
    Worksheet,
};

const WATER_HEADERS: [&str; 14] = [
    "Month",
    "Reading Date",
    "Previous Reading",
    "Present Reading",
    "Units Consumed",
    "Rate per Unit",
    "Campus Water Bill",
    "Campus Persons",
    "Per-Head Cost",
    "This Party's Family",
    "Guests This Month",
    "This Party's Water Bill",
    "Remarks",
    "Bill Note",
];

fn safe_save_workbook(wb: &Spreadsheet, target_path: &Path) -> Result<(), String> {
    if let Some(parent) = target_path.parent() {
        ensure_dir(parent).map_err(|e| e.to_string())?;
    }
    match writer::xlsx::write(wb, target_path) {
        Ok(_) => Ok(()),
        Err(e) => {
            if target_path.exists() {
                let stamp = Local::now().format("%H%M%S");
                let backup = target_path.with_file_name(format!(
                    "{}.locked_{stamp}",
                    target_path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                ));
                if fs::rename(target_path, &backup).is_ok() {
                    if writer::xlsx::write(wb, target_path).is_ok() {
                        return Ok(());
                    }
                }
                return Err(format!(
                    "Cannot write to '{}'.\n\nThe file appears to be open in another program (likely Excel).\nPlease close it and try again.\n\nOriginal error: {e}",
                    target_path.file_name().unwrap_or_default().to_string_lossy()
                ));
            }
            Err(e.to_string())
        }
    }
}

fn calc_row_height(specs: &[(&str, f64)], min_height: f64) -> f64 {
    let line_height = 14.5;
    let pad = 8.0;
    let mut max_lines = 1usize;
    for &(text, col_width) in specs {
        if text.is_empty() {
            continue;
        }
        let chars_per_line = ((col_width.max(14.0)) * 0.92).floor().max(8.0) as usize;
        let mut total_lines = 0usize;
        for para in text.split('\n') {
            if para.is_empty() {
                total_lines += 1;
                continue;
            }
            let mut cur_len = 0usize;
            let mut lines_in_para = 1usize;
            for word in para.split(' ') {
                let wlen = word.chars().count();
                if cur_len == 0 {
                    if wlen > chars_per_line {
                        lines_in_para += (wlen - 1) / chars_per_line;
                        cur_len = match wlen % chars_per_line {
                            0 => chars_per_line,
                            r => r,
                        };
                    } else {
                        cur_len = wlen;
                    }
                } else if cur_len + 1 + wlen <= chars_per_line {
                    cur_len += 1 + wlen;
                } else {
                    lines_in_para += 1;
                    if wlen > chars_per_line {
                        lines_in_para += (wlen - 1) / chars_per_line;
                        cur_len = match wlen % chars_per_line {
                            0 => chars_per_line,
                            r => r,
                        };
                    } else {
                        cur_len = wlen;
                    }
                }
            }
            total_lines += lines_in_para;
        }
        if total_lines > max_lines {
            max_lines = total_lines;
        }
    }
    ((max_lines as f64) * line_height + pad).ceil().max(min_height)
}

fn apply_thin_border(ws: &mut Worksheet, col: u32, row: u32, argb: &str) {
    let style = ws.get_style_mut((col, row));
    let borders = style.get_borders_mut();
    borders.get_left_mut().set_border_style(Border::BORDER_THIN);
    borders.get_left_mut().get_color_mut().set_argb(argb);
    borders.get_right_mut().set_border_style(Border::BORDER_THIN);
    borders.get_right_mut().get_color_mut().set_argb(argb);
    borders.get_top_mut().set_border_style(Border::BORDER_THIN);
    borders.get_top_mut().get_color_mut().set_argb(argb);
    borders.get_bottom_mut().set_border_style(Border::BORDER_THIN);
    borders.get_bottom_mut().get_color_mut().set_argb(argb);
}

fn style_cell(
    ws: &mut Worksheet,
    col: u32,
    row: u32,
    font_size: f64,
    bold: bool,
    font_argb: &str,
    bg_argb: Option<&str>,
    border_argb: &str,
    halign: HorizontalAlignmentValues,
    valign: VerticalAlignmentValues,
    wrap: bool,
) {
    apply_thin_border(ws, col, row, border_argb);
    let style = ws.get_style_mut((col, row));
    if let Some(bg) = bg_argb {
        style.set_background_color(bg);
    }
    let font = style.get_font_mut();
    font.set_name("Calibri");
    font.set_size(font_size);
    font.set_bold(bold);
    font.get_color_mut().set_argb(font_argb);

    let align = style.get_alignment_mut();
    align.set_horizontal(halign);
    align.set_vertical(valign);
    align.set_wrap_text(wrap);
}

fn set_money_fmt(ws: &mut Worksheet, col: u32, row: u32) {
    ws.get_style_mut((col, row))
        .get_number_format_mut()
        .set_format_code("\"₹\"#,##0.00");
}

pub fn rebuild_tenant_ledger(user_id: i64, tenant_id: i64) -> Result<Option<PathBuf>, String> {
    let conn = open_conn().map_err(|e| e.to_string())?;
    let trow: Option<(String, String, String, String, f64, String, String, bool)> = conn
        .query_row(
            "SELECT t.name, t.tenant_uid, p.name, p.address,
                    t.security_deposit, t.entry_date, COALESCE(t.exit_date,''), t.is_active
             FROM tenants t JOIN properties p ON t.property_id = p.id
             WHERE t.id=?1",
            params![tenant_id],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get::<_, Option<f64>>(4)?.unwrap_or(0.0),
                    r.get::<_, Option<String>>(5)?.unwrap_or_default(),
                    r.get(6)?,
                    r.get::<_, i32>(7)? != 0,
                ))
            },
        )
        .optional()
        .map_err(|e| e.to_string())?;

    let Some((tenant_name, tenant_uid, prop_name, prop_address, sec_deposit, entry_date, exit_date, is_active)) = trow else {
        return Ok(None);
    };

    #[derive(Clone)]
    struct BillRow {
        id: i64,
        b_month: String,
        b_date: String,
        base_rent: f64,
        eprev: f64,
        epres: f64,
        erate: f64,
        e_total: f64,
        w_total: f64,
        disc: f64,
        prev_due: f64,
        total_payable: f64,
        amt_paid: f64,
        bal_remaining: f64,
        settled: String,
        common_note: String,
        water_note: String,
    }

    let bills: Vec<BillRow> = {
        let mut stmt = conn
            .prepare(
                "SELECT id, billing_month, bill_date, base_rent,
                        elec_prev, elec_pres, elec_rate, elec_total,
                        water_total, discount_total, prev_due, total_payable,
                        amount_paid, balance_remaining, settled_status,
                        common_note, water_note
                 FROM tenant_bills WHERE tenant_id=?1 ORDER BY bill_date ASC, id ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![tenant_id], |r| {
                Ok(BillRow {
                    id: r.get(0)?,
                    b_month: r.get(1)?,
                    b_date: r.get(2)?,
                    base_rent: r.get::<_, Option<f64>>(3)?.unwrap_or(0.0),
                    eprev: r.get::<_, Option<f64>>(4)?.unwrap_or(0.0),
                    epres: r.get::<_, Option<f64>>(5)?.unwrap_or(0.0),
                    erate: r.get::<_, Option<f64>>(6)?.unwrap_or(0.0),
                    e_total: r.get::<_, Option<f64>>(7)?.unwrap_or(0.0),
                    w_total: r.get::<_, Option<f64>>(8)?.unwrap_or(0.0),
                    disc: r.get::<_, Option<f64>>(9)?.unwrap_or(0.0),
                    prev_due: r.get::<_, Option<f64>>(10)?.unwrap_or(0.0),
                    total_payable: r.get::<_, Option<f64>>(11)?.unwrap_or(0.0),
                    amt_paid: r.get::<_, Option<f64>>(12)?.unwrap_or(0.0),
                    bal_remaining: r.get::<_, Option<f64>>(13)?.unwrap_or(0.0),
                    settled: r
                        .get::<_, Option<String>>(14)?
                        .unwrap_or_else(|| "unpaid".to_string()),
                    common_note: r.get::<_, Option<String>>(15)?.unwrap_or_default(),
                    water_note: r.get::<_, Option<String>>(16)?.unwrap_or_default(),
                })
            })
            .map_err(|e| e.to_string())?
            .flatten()
            .collect();
        rows
    };

    let mut payments_by_bill: BTreeMap<i64, Vec<(String, f64, String, String, String)>> =
        BTreeMap::new();
    for b in &bills {
        let mut stmt = conn
            .prepare(
                "SELECT txn_date, amount, payment_method, reference_no, notes
                 FROM tenant_transactions
                 WHERE linked_bill_id=?1 AND txn_type IN ('payment','advance','held_applied')
                 ORDER BY txn_date ASC, id ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![b.id], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, f64>(1)?,
                    r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                    r.get::<_, Option<String>>(3)?.unwrap_or_default(),
                    r.get::<_, Option<String>>(4)?.unwrap_or_default(),
                ))
            })
            .map_err(|e| e.to_string())?
            .flatten()
            .collect();
        payments_by_bill.insert(b.id, rows);
    }

    let unlinked_payments: Vec<(String, f64, String, String, String)> = {
        let mut stmt = conn
            .prepare(
                "SELECT txn_date, amount, payment_method, reference_no, notes
                 FROM tenant_transactions
                 WHERE tenant_id=?1 AND txn_type IN ('payment','advance','held_applied')
                   AND linked_bill_id IS NULL
                 ORDER BY txn_date ASC, id ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![tenant_id], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, f64>(1)?,
                    r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                    r.get::<_, Option<String>>(3)?.unwrap_or_default(),
                    r.get::<_, Option<String>>(4)?.unwrap_or_default(),
                ))
            })
            .map_err(|e| e.to_string())?
            .flatten()
            .collect();
        rows
    };

    let held_reserve_txns: Vec<(String, String, String, f64, String, String, String)> = {
        let mut stmt = conn
            .prepare(
                "SELECT txn_date, txn_type, description, amount, payment_method, reference_no, notes
                 FROM tenant_transactions
                 WHERE tenant_id=?1 AND txn_type IN ('held_reserve','held_applied','held_refund')
                 ORDER BY txn_date ASC, id ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![tenant_id], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                    r.get::<_, f64>(3)?,
                    r.get::<_, Option<String>>(4)?.unwrap_or_default(),
                    r.get::<_, Option<String>>(5)?.unwrap_or_default(),
                    r.get::<_, Option<String>>(6)?.unwrap_or_default(),
                ))
            })
            .map_err(|e| e.to_string())?
            .flatten()
            .collect();
        rows
    };

    let credit_refunds: Vec<(String, String, f64, String, String, String)> = {
        let mut stmt = conn
            .prepare(
                "SELECT txn_date, description, amount, payment_method, reference_no, notes
                 FROM tenant_transactions
                 WHERE tenant_id=?1 AND txn_type='credit_refund'
                 ORDER BY txn_date ASC, id ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![tenant_id], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, Option<String>>(1)?.unwrap_or_default(),
                    r.get::<_, f64>(2)?,
                    r.get::<_, Option<String>>(3)?.unwrap_or_default(),
                    r.get::<_, Option<String>>(4)?.unwrap_or_default(),
                    r.get::<_, Option<String>>(5)?.unwrap_or_default(),
                ))
            })
            .map_err(|e| e.to_string())?
            .flatten()
            .collect();
        rows
    };

    let settlement_txns: Vec<(String, String, String, f64, String, String, String)> = {
        let mut stmt = conn
            .prepare(
                "SELECT txn_date, txn_type, description, amount, payment_method, reference_no, notes
                 FROM tenant_transactions
                 WHERE tenant_id=?1 AND (affects_deposit=1 OR txn_type IN ('damage_charge','deposit_adjust','deposit_refund'))
                 ORDER BY txn_date ASC, id ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![tenant_id], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                    r.get::<_, f64>(3)?,
                    r.get::<_, Option<String>>(4)?.unwrap_or_default(),
                    r.get::<_, Option<String>>(5)?.unwrap_or_default(),
                    r.get::<_, Option<String>>(6)?.unwrap_or_default(),
                ))
            })
            .map_err(|e| e.to_string())?
            .flatten()
            .collect();
        rows
    };
    drop(conn);

    let file_path = get_tenant_dir(user_id, &prop_address, &prop_name, &tenant_name, &tenant_uid)
        .join("Tenant_Master_Ledger.xlsx");
    let mut wb = umya_spreadsheet::new_file();
    let ws = wb
        .get_sheet_by_name_mut("Sheet1")
        .ok_or("Missing default Sheet1")?;
    ws.set_name("Tenant Ledger");

    let border = "FF94A3B8";
    ws.add_merge_cells("A1:S1");
    ws.get_cell_mut((1, 1)).set_value(format!(
        "APEX LEDGER PRO — {} | {}",
        tenant_name.to_uppercase(),
        tenant_uid
    ));
    style_cell(
        ws,
        1,
        1,
        12.0,
        true,
        "FFFFFFFF",
        Some("FF0F172A"),
        border,
        HorizontalAlignmentValues::Center,
        VerticalAlignmentValues::Center,
        false,
    );
    ws.get_row_dimension_mut(&1).set_height(32.0);

    let headers = [
        "Month", "Bill Date", "Base Rent", "Elec Prev", "Elec Pres", "Units", "Rate", "Elec Bill",
        "Water Bill", "Discount", "Prev Due", "Total", "Paid", "Pay Date", "Balance", "Remarks",
        "Status", "Common Note", "Water Note",
    ];
    ws.get_row_dimension_mut(&3).set_height(40.0);
    for (idx, h) in headers.iter().enumerate() {
        let col = (idx + 1) as u32;
        ws.get_cell_mut((col, 3)).set_value(*h);
        style_cell(
            ws,
            col,
            3,
            10.0,
            true,
            "FF0F172A",
            Some("FFE2E8F0"),
            border,
            HorizontalAlignmentValues::Center,
            VerticalAlignmentValues::Center,
            true,
        );
    }

    let mut row: u32 = 4;

    // 1. Opening Security Deposit Row
    if sec_deposit > 0.0 || !entry_date.is_empty() {
        let entry_dmy = fmt_date_dmy(&entry_date);
        ws.get_cell_mut((1, row)).set_value("Opening");
        ws.get_cell_mut((2, row)).set_value(&entry_dmy);
        for c in 3..=11 {
            ws.get_cell_mut((c, row)).set_value("—");
        }
        ws.get_cell_mut((12, row)).set_value_number(round2(sec_deposit));
        set_money_fmt(ws, 12, row);
        ws.get_cell_mut((13, row)).set_value_number(round2(sec_deposit));
        set_money_fmt(ws, 13, row);
        ws.get_cell_mut((14, row)).set_value(&entry_dmy);
        ws.get_cell_mut((15, row)).set_value_number(0.0);
        set_money_fmt(ws, 15, row);
        let rem = format!("Security Deposit Received at Entry ({})", fmt_money(sec_deposit));
        let note = format!("Initial security deposit received at lease start ({entry_dmy})");
        ws.get_cell_mut((16, row)).set_value(&rem);
        ws.get_cell_mut((17, row)).set_value("Deposit Held");
        ws.get_cell_mut((18, row)).set_value(&note);
        ws.get_cell_mut((19, row)).set_value("—");
        ws.get_row_dimension_mut(&row)
            .set_height(calc_row_height(&[(&rem, 30.0), (&note, 34.0)], 24.0));
        for col in 1..=19 {
            let (fcol, bold) = match col {
                12 | 13 | 15 => ("FF15803D", true),
                17 => ("FF0F766E", true),
                16 | 18 | 19 => ("FF334155", false),
                _ => ("FF0F172A", false),
            };
            let halign = match col {
                1 | 2 | 14 | 17 => HorizontalAlignmentValues::Center,
                16 | 18 | 19 => HorizontalAlignmentValues::Left,
                _ => HorizontalAlignmentValues::Right,
            };
            style_cell(
                ws,
                col,
                row,
                if matches!(col, 16 | 18 | 19) { 9.0 } else { 10.0 },
                bold,
                fcol,
                Some("FFF0FDF4"),
                border,
                halign,
                VerticalAlignmentValues::Center,
                matches!(col, 16 | 18 | 19),
            );
        }
        row += 1;
    }

    // 2. Monthly Bills & Linked Payments
    let mut cumulative_prior_unpaid = 0.0;
    for b in &bills {
        let raw_prev_due = round2(b.prev_due);
        let eff_prev_due = if raw_prev_due > 0.009 {
            round2(raw_prev_due.min(cumulative_prior_unpaid))
        } else {
            raw_prev_due
        };
        let mut own_charges = round2((b.base_rent + b.e_total + b.w_total - b.disc).max(0.0));
        if own_charges <= 0.009 {
            own_charges = round2((b.total_payable - raw_prev_due).max(0.0));
        }
        let eff_total = round2((own_charges + eff_prev_due).max(0.0));

        // Group payments by date
        let mut date_totals: BTreeMap<String, (f64, String, String, String)> = BTreeMap::new();
        if let Some(plist) = payments_by_bill.get(&b.id) {
            for (pdate, pamt, pmethod, pref, pnotes) in plist {
                let entry = date_totals
                    .entry(pdate.clone())
                    .or_insert_with(|| (0.0, String::new(), String::new(), String::new()));
                entry.0 += *pamt;
                if !pmethod.is_empty() {
                    entry.1 = pmethod.clone();
                }
                if !pref.is_empty() {
                    entry.2 = pref.clone();
                }
                if !pnotes.is_empty() {
                    entry.3 = pnotes.clone();
                }
            }
        }
        let payment_dates: Vec<String> = date_totals.keys().cloned().collect();
        let block_rows = payment_dates.len().max(1) as u32;
        let start_row = row;
        let end_row = row + block_rows - 1;

        ws.get_cell_mut((1, start_row)).set_value(&b.b_month);
        ws.get_cell_mut((2, start_row)).set_value(fmt_date_dmy(&b.b_date));
        ws.get_cell_mut((3, start_row)).set_value_number(round2(b.base_rent));
        ws.get_cell_mut((4, start_row)).set_value_number(round2(b.eprev));
        ws.get_cell_mut((5, start_row)).set_value_number(round2(b.epres));
        ws.get_cell_mut((6, start_row))
            .set_formula(format!("ROUND(E{start_row}-D{start_row},2)"));
        ws.get_cell_mut((7, start_row)).set_value_number(round2(b.erate));
        ws.get_cell_mut((8, start_row))
            .set_formula(format!("ROUND(F{start_row}*G{start_row},2)"));
        ws.get_cell_mut((9, start_row)).set_value_number(round2(b.w_total));
        ws.get_cell_mut((10, start_row)).set_value_number(round2(b.disc));
        ws.get_cell_mut((11, start_row)).set_value_number(eff_prev_due);
        ws.get_cell_mut((12, start_row)).set_formula(format!(
            "ROUND(C{start_row}+H{start_row}+I{start_row}+K{start_row}-J{start_row},2)"
        ));

        let mut running_balance = eff_total;
        let mut remark_texts: Vec<String> = Vec::new();
        if !payment_dates.is_empty() {
            for (i, d) in payment_dates.iter().enumerate() {
                let r = start_row + i as u32;
                let (amt, method, pref, notes) = &date_totals[d];
                running_balance = round2(running_balance - *amt);
                ws.get_cell_mut((13, r)).set_value_number(round2(*amt));
                set_money_fmt(ws, 13, r);
                ws.get_cell_mut((14, r)).set_value(fmt_date_dmy(d));
                ws.get_cell_mut((15, r)).set_value_number(round2(running_balance.max(0.0)));
                set_money_fmt(ws, 15, r);
                let mut bits = Vec::new();
                if !method.is_empty() {
                    bits.push(method.clone());
                }
                if !pref.is_empty() {
                    bits.push(format!("Ref {pref}"));
                }
                if !notes.is_empty() {
                    bits.push(notes.clone());
                }
                let txt = bits.join(" · ");
                if !txt.is_empty() {
                    ws.get_cell_mut((16, r)).set_value(&txt);
                }
                remark_texts.push(txt);
            }
        } else {
            ws.get_cell_mut((13, start_row)).set_value_number(0.0);
            set_money_fmt(ws, 13, start_row);
            ws.get_cell_mut((14, start_row)).set_value("");
            ws.get_cell_mut((15, start_row)).set_value_number(round2(eff_total));
            set_money_fmt(ws, 15, start_row);
            remark_texts.push(String::new());
        }

        let mut eff_bal = round2(b.bal_remaining);
        if !payment_dates.is_empty() {
            eff_bal = eff_bal.min(round2(running_balance.max(0.0)));
        }
        let (status_str, status_color) = if eff_bal <= 0.009
            || matches!(b.settled.as_str(), "closed" | "closed_manual" | "settled")
        {
            ("Paid", "FF15803D")
        } else if b.amt_paid > 0.009 {
            ("Partial", "FFB45309")
        } else {
            ("Unpaid", "FFB91C1C")
        };

        cumulative_prior_unpaid = round2(cumulative_prior_unpaid + b.bal_remaining.max(0.0));
        ws.get_cell_mut((17, end_row)).set_value(status_str);
        ws.get_cell_mut((18, start_row)).set_value(&b.common_note);
        ws.get_cell_mut((19, start_row)).set_value(&b.water_note);

        if block_rows > 1 {
            for col in 1..=12u32 {
                let c = col_letter(col);
                ws.add_merge_cells(format!("{c}{start_row}:{c}{end_row}"));
            }
            ws.add_merge_cells(format!("R{start_row}:R{end_row}"));
            ws.add_merge_cells(format!("S{start_row}:S{end_row}"));
        }

        let mut heights: Vec<f64> = (0..block_rows)
            .map(|i| {
                let rem = remark_texts.get(i as usize).map(|s| s.as_str()).unwrap_or("");
                calc_row_height(&[(&b.b_month, 14.0), (rem, 30.0)], 24.0)
            })
            .collect();
        let notes_h = calc_row_height(&[(&b.common_note, 34.0), (&b.water_note, 34.0)], 24.0);
        let sum_h: f64 = heights.iter().sum();
        if sum_h < notes_h {
            let extra = ((notes_h - sum_h) / block_rows as f64).ceil();
            for h in &mut heights {
                *h += extra;
            }
        }

        for i in 0..block_rows {
            let r = start_row + i;
            ws.get_row_dimension_mut(&r).set_height(heights[i as usize]);
            for col in 1..=19u32 {
                let (size, bold, color) = if col == 17 && r == end_row {
                    (10.0, true, status_color)
                } else if matches!(col, 6 | 8 | 12) {
                    (10.0, true, "FF0F766E")
                } else if col == 15 {
                    (10.0, true, "FFB91C1C")
                } else if col == 13 {
                    (10.0, false, "FF1E40AF")
                } else if col == 16 {
                    (10.0, false, "FF1E40AF")
                } else if matches!(col, 18 | 19) {
                    (9.0, false, "FF334155")
                } else {
                    (10.0, false, "FF0F172A")
                };
                let halign = match col {
                    1 | 2 | 14 | 17 => HorizontalAlignmentValues::Center,
                    16 | 18 | 19 => HorizontalAlignmentValues::Left,
                    _ => HorizontalAlignmentValues::Right,
                };
                let valign = if matches!(col, 18 | 19) {
                    VerticalAlignmentValues::Top
                } else {
                    VerticalAlignmentValues::Center
                };
                style_cell(
                    ws,
                    col,
                    r,
                    size,
                    bold,
                    color,
                    None,
                    border,
                    halign,
                    valign,
                    matches!(col, 1 | 16 | 17 | 18 | 19),
                );
            }
        }
        row = end_row + 1;
    }

    // 3. Unlinked Payments Banner
    if !unlinked_payments.is_empty() {
        row += 1;
        ws.add_merge_cells(format!("A{row}:S{row}"));
        ws.get_cell_mut((1, row))
            .set_value("UNLINKED PAYMENTS (not yet attached to a bill)");
        style_cell(
            ws,
            1,
            row,
            10.0,
            true,
            "FFFFFFFF",
            Some("FFB45309"),
            border,
            HorizontalAlignmentValues::Center,
            VerticalAlignmentValues::Center,
            false,
        );
        ws.get_row_dimension_mut(&row).set_height(26.0);
        row += 1;
        for (pdate, pamt, pmethod, pref, pnotes) in &unlinked_payments {
            ws.get_cell_mut((1, row)).set_value("—");
            ws.get_cell_mut((2, row)).set_value(pdate);
            ws.get_cell_mut((13, row)).set_value_number(round2(*pamt));
            set_money_fmt(ws, 13, row);
            let mut bits = Vec::new();
            if !pmethod.is_empty() {
                bits.push(pmethod.clone());
            }
            if !pref.is_empty() {
                bits.push(format!("Ref {pref}"));
            }
            if !pnotes.is_empty() {
                bits.push(pnotes.clone());
            }
            let txt = bits.join(" · ");
            ws.get_cell_mut((16, row)).set_value(&txt);
            ws.get_cell_mut((17, row)).set_value("Unlinked");
            for col in 1..=19u32 {
                let halign = match col {
                    1 | 2 | 17 => HorizontalAlignmentValues::Center,
                    16 | 18 | 19 => HorizontalAlignmentValues::Left,
                    _ => HorizontalAlignmentValues::Right,
                };
                style_cell(
                    ws,
                    col,
                    row,
                    10.0,
                    false,
                    "FF0F172A",
                    None,
                    border,
                    halign,
                    VerticalAlignmentValues::Center,
                    matches!(col, 16 | 18 | 19),
                );
            }
            ws.get_row_dimension_mut(&row)
                .set_height(calc_row_height(&[(&txt, 30.0)], 24.0));
            row += 1;
        }
    }

    // 3a. Held Advance Reserve Ledger Section
    if !held_reserve_txns.is_empty() {
        row += 1;
        ws.add_merge_cells(format!("A{row}:S{row}"));
        ws.get_cell_mut((1, row))
            .set_value("HELD ADVANCE RESERVE LEDGER (LOCKED FUNDS — APPLIED OR RETURNED MANUALLY)");
        style_cell(
            ws,
            1,
            row,
            10.0,
            true,
            "FFFFFFFF",
            Some("FF4338CA"),
            border,
            HorizontalAlignmentValues::Center,
            VerticalAlignmentValues::Center,
            false,
        );
        ws.get_row_dimension_mut(&row).set_height(26.0);
        row += 1;

        let mut running_res = 0.0;
        for (hr_date, hr_type, hr_desc, hr_amt, hr_method, hr_ref, hr_notes) in &held_reserve_txns {
            let hr_dmy = fmt_date_dmy(hr_date);
            let (lbl, col_hex, bg_hex) = match hr_type.as_str() {
                "held_reserve" => {
                    running_res = round2(running_res + *hr_amt);
                    ("Held in Reserve", "FF4338CA", "FFEEF2FF")
                }
                "held_applied" => {
                    running_res = round2((running_res - *hr_amt).max(0.0));
                    ("Applied to Bill", "FF15803D", "FFECFDF5")
                }
                _ => {
                    running_res = round2((running_res - *hr_amt).max(0.0));
                    ("Reserve Returned", "FFB45309", "FFFFFBEB")
                }
            };
            ws.get_cell_mut((1, row)).set_value("Held Reserve");
            ws.get_cell_mut((2, row)).set_value(&hr_dmy);
            for c in 3..=11u32 {
                ws.get_cell_mut((c, row)).set_value("—");
            }
            ws.get_cell_mut((12, row)).set_value_number(round2(*hr_amt));
            set_money_fmt(ws, 12, row);
            ws.get_cell_mut((13, row)).set_value_number(if hr_type == "held_reserve" { round2(*hr_amt) } else { 0.0 });
            set_money_fmt(ws, 13, row);
            ws.get_cell_mut((14, row)).set_value(&hr_dmy);
            ws.get_cell_mut((15, row)).set_value_number(running_res);
            set_money_fmt(ws, 15, row);
            let mut desc = if !hr_desc.is_empty() { hr_desc.clone() } else { lbl.to_string() };
            if !hr_method.is_empty() {
                desc.push_str(&format!(" via {hr_method}"));
            }
            if !hr_ref.is_empty() {
                desc.push_str(&format!(" (Ref {hr_ref})"));
            }
            ws.get_cell_mut((16, row)).set_value(&desc);
            ws.get_cell_mut((17, row)).set_value(lbl);
            let note_txt = if hr_notes.trim().is_empty() {
                format!("Reserve balance after: {}", fmt_money(running_res))
            } else {
                hr_notes.trim().to_string()
            };
            ws.get_cell_mut((18, row)).set_value(&note_txt);
            ws.get_cell_mut((19, row)).set_value("—");
            ws.get_row_dimension_mut(&row)
                .set_height(calc_row_height(&[(&desc, 30.0), (&note_txt, 34.0)], 24.0));
            for col in 1..=19u32 {
                let (bold, color) = if col == 17 { (true, col_hex) } else { (false, "FF0F172A") };
                let halign = match col {
                    1 | 2 | 14 | 17 => HorizontalAlignmentValues::Center,
                    16 | 18 | 19 => HorizontalAlignmentValues::Left,
                    _ => HorizontalAlignmentValues::Right,
                };
                style_cell(
                    ws,
                    col,
                    row,
                    10.0,
                    bold,
                    color,
                    Some(bg_hex),
                    border,
                    halign,
                    VerticalAlignmentValues::Center,
                    matches!(col, 16 | 17 | 18 | 19),
                );
            }
            row += 1;
        }
    }

    // 3b. Credit / Change Returned to Tenant Section
    if !credit_refunds.is_empty() {
        row += 1;
        ws.add_merge_cells(format!("A{row}:S{row}"));
        ws.get_cell_mut((1, row))
            .set_value("ADVANCE CREDIT / BALANCE RETURNED TO TENANT");
        style_cell(
            ws,
            1,
            row,
            10.0,
            true,
            "FFFFFFFF",
            Some("FFB45309"),
            border,
            HorizontalAlignmentValues::Center,
            VerticalAlignmentValues::Center,
            false,
        );
        ws.get_row_dimension_mut(&row).set_height(26.0);
        row += 1;

        for (cr_date, cr_desc, cr_amt, cr_method, cr_ref, cr_notes) in &credit_refunds {
            let cr_dmy = fmt_date_dmy(cr_date);
            ws.get_cell_mut((1, row)).set_value("Credit Return");
            ws.get_cell_mut((2, row)).set_value(&cr_dmy);
            for c in 3..=11u32 {
                ws.get_cell_mut((c, row)).set_value("—");
            }
            ws.get_cell_mut((12, row)).set_value_number(round2(*cr_amt));
            set_money_fmt(ws, 12, row);
            ws.get_cell_mut((13, row)).set_value_number(round2(*cr_amt));
            set_money_fmt(ws, 13, row);
            ws.get_cell_mut((14, row)).set_value(&cr_dmy);
            ws.get_cell_mut((15, row)).set_value_number(0.0);
            set_money_fmt(ws, 15, row);
            let mut desc = if !cr_desc.is_empty() {
                cr_desc.clone()
            } else {
                format!("Advance credit of {} returned to tenant", fmt_money(*cr_amt))
            };
            if !cr_method.is_empty() {
                desc.push_str(&format!(" via {cr_method}"));
            }
            if !cr_ref.is_empty() {
                desc.push_str(&format!(" (Ref {cr_ref})"));
            }
            ws.get_cell_mut((16, row)).set_value(&desc);
            ws.get_cell_mut((17, row)).set_value("Credit Returned");
            let note_txt = if cr_notes.trim().is_empty() {
                format!("Returned {} to tenant on {cr_dmy}", fmt_money(*cr_amt))
            } else {
                cr_notes.trim().to_string()
            };
            ws.get_cell_mut((18, row)).set_value(&note_txt);
            ws.get_cell_mut((19, row)).set_value("—");
            ws.get_row_dimension_mut(&row)
                .set_height(calc_row_height(&[(&desc, 30.0), (&note_txt, 34.0)], 24.0));
            for col in 1..=19u32 {
                let (bold, color) = if col == 17 {
                    (true, "FFB45309")
                } else {
                    (false, "FF0F172A")
                };
                let halign = match col {
                    1 | 2 | 14 | 17 => HorizontalAlignmentValues::Center,
                    16 | 18 | 19 => HorizontalAlignmentValues::Left,
                    _ => HorizontalAlignmentValues::Right,
                };
                style_cell(
                    ws,
                    col,
                    row,
                    10.0,
                    bold,
                    color,
                    Some("FFFFFBEB"),
                    border,
                    halign,
                    VerticalAlignmentValues::Center,
                    matches!(col, 16 | 17 | 18 | 19),
                );
            }
            row += 1;
        }
    }

    // 4. Exit / Closing Settlement Section
    if !is_active || !settlement_txns.is_empty() || !exit_date.is_empty() {
        row += 1;
        ws.add_merge_cells(format!("A{row}:S{row}"));
        let exit_dmy = if exit_date.is_empty() {
            "CLOSED".to_string()
        } else {
            fmt_date_dmy(&exit_date)
        };
        let label = format!("TENANT VACATED & LEASE TERMINATED — EXIT DATE: {exit_dmy}");
        ws.get_cell_mut((1, row)).set_value(label);
        style_cell(
            ws,
            1,
            row,
            10.0,
            true,
            "FFFFFFFF",
            Some("FF0F172A"),
            border,
            HorizontalAlignmentValues::Center,
            VerticalAlignmentValues::Center,
            false,
        );
        ws.get_row_dimension_mut(&row).set_height(28.0);
        row += 1;

        for (st_date, st_type, st_desc, st_amt, _st_method, st_ref, st_notes) in &settlement_txns {
            let st_dmy = fmt_date_dmy(st_date);
            ws.get_cell_mut((1, row)).set_value("Settlement");
            ws.get_cell_mut((2, row)).set_value(&st_dmy);
            for c in 3..=11u32 {
                ws.get_cell_mut((c, row)).set_value("—");
            }
            ws.get_cell_mut((12, row)).set_value_number(round2(*st_amt));
            set_money_fmt(ws, 12, row);
            if st_type == "deposit_adjust" || st_type == "deposit_refund" {
                ws.get_cell_mut((13, row)).set_value_number(round2(*st_amt));
            } else {
                ws.get_cell_mut((13, row)).set_value_number(0.0);
            }
            set_money_fmt(ws, 13, row);
            ws.get_cell_mut((14, row)).set_value(&st_dmy);
            ws.get_cell_mut((15, row)).set_value_number(0.0);
            set_money_fmt(ws, 15, row);
            let mut desc = if !st_desc.is_empty() {
                st_desc.clone()
            } else if !st_notes.is_empty() {
                st_notes.clone()
            } else {
                "Deposit settlement".to_string()
            };
            if !st_ref.is_empty() {
                desc.push_str(&format!(" (Ref {st_ref})"));
            }
            ws.get_cell_mut((16, row)).set_value(&desc);
            let (st_label, st_color) = match st_type.as_str() {
                "damage_charge" => ("Damages Deducted", "FFB91C1C"),
                "deposit_adjust" => ("Dues Adjusted", "FF1E40AF"),
                "deposit_refund" => ("Deposit Refunded", "FF15803D"),
                _ => ("Settled", "FF0F766E"),
            };
            ws.get_cell_mut((17, row)).set_value(st_label);
            let exit_note = format!("Exit reconciliation: {}", st_type.replace('_', " "));
            ws.get_cell_mut((18, row)).set_value(&exit_note);
            ws.get_cell_mut((19, row)).set_value("—");
            ws.get_row_dimension_mut(&row)
                .set_height(calc_row_height(&[(&desc, 30.0), (&exit_note, 34.0)], 24.0));
            for col in 1..=19u32 {
                let (bold, color) = if col == 17 {
                    (true, st_color)
                } else {
                    (false, "FF0F172A")
                };
                let halign = match col {
                    1 | 2 | 14 | 17 => HorizontalAlignmentValues::Center,
                    16 | 18 | 19 => HorizontalAlignmentValues::Left,
                    _ => HorizontalAlignmentValues::Right,
                };
                style_cell(
                    ws,
                    col,
                    row,
                    10.0,
                    bold,
                    color,
                    None,
                    border,
                    halign,
                    VerticalAlignmentValues::Center,
                    matches!(col, 16 | 17 | 18 | 19),
                );
            }
            row += 1;
        }

        ws.add_merge_cells(format!("A{row}:N{row}"));
        ws.get_cell_mut((1, row))
            .set_value("FINAL ACCOUNT STATUS: TENANT LEFT — ALL DUES & SECURITY DEPOSIT SQUARED OFF");
        ws.get_cell_mut((15, row)).set_value_number(0.0);
        set_money_fmt(ws, 15, row);
        ws.get_cell_mut((16, row))
            .set_value("Account closed with zero outstanding balance");
        ws.get_cell_mut((17, row)).set_value("Squared Off");
        ws.get_cell_mut((18, row)).set_value("—");
        ws.get_cell_mut((19, row)).set_value("—");
        for col in 1..=19u32 {
            let halign = if col <= 14 || col == 16 {
                HorizontalAlignmentValues::Left
            } else if col == 15 {
                HorizontalAlignmentValues::Right
            } else {
                HorizontalAlignmentValues::Center
            };
            style_cell(
                ws,
                col,
                row,
                if matches!(col, 16 | 18 | 19) { 9.0 } else { 10.0 },
                !matches!(col, 18 | 19),
                "FF15803D",
                Some("FFDCFCE7"),
                border,
                halign,
                VerticalAlignmentValues::Center,
                false,
            );
        }
        ws.get_row_dimension_mut(&row).set_height(26.0);
    }

    let widths: [(&str, f64); 19] = [
        ("A", 14.0), ("B", 14.0), ("C", 12.0), ("D", 12.0), ("E", 12.0),
        ("F", 12.0), ("G", 12.0), ("H", 12.0), ("I", 12.0), ("J", 12.0),
        ("K", 12.0), ("L", 14.0), ("M", 12.0), ("N", 14.0), ("O", 12.0),
        ("P", 30.0), ("Q", 18.0), ("R", 34.0), ("S", 34.0),
    ];
    for (cl, w) in widths {
        ws.get_column_dimension_mut(cl).set_width(w);
    }

    safe_save_workbook(&wb, &file_path)?;
    Ok(Some(file_path))
}

fn col_letter(col: u32) -> &'static str {
    match col {
        1 => "A", 2 => "B", 3 => "C", 4 => "D", 5 => "E",
        6 => "F", 7 => "G", 8 => "H", 9 => "I", 10 => "J",
        11 => "K", 12 => "L", 13 => "M", 14 => "N", 15 => "O",
        16 => "P", 17 => "Q", 18 => "R", 19 => "S",
        _ => "A",
    }
}

pub fn sanitize_sheet_name(name: &str, fallback: &str) -> String {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"[\[\]:*?/\\]").unwrap());
    let clean = re.replace_all(name.trim(), "_").to_string();
    let truncated: String = clean.chars().take(31).collect();
    if truncated.is_empty() {
        fallback.to_string()
    } else {
        truncated
    }
}

fn open_or_create_water_book(path: &Path) -> Spreadsheet {
    if path.exists() {
        if let Ok(book) = reader::xlsx::read(path) {
            return book;
        }
        let _ = fs::remove_file(path);
    }
    let mut wb = umya_spreadsheet::new_file();
    let _ = wb.remove_sheet_by_name("Sheet1");
    wb
}

fn ensure_water_sheet<'a>(wb: &'a mut Spreadsheet, sheet_name: &str) -> &'a mut Worksheet {
    if wb.get_sheet_by_name(sheet_name).is_none() {
        let _ = wb.new_sheet(sheet_name);
        if let Some(ws) = wb.get_sheet_by_name_mut(sheet_name) {
            for (idx, h) in WATER_HEADERS.iter().enumerate() {
                let col = (idx + 1) as u32;
                ws.get_cell_mut((col, 1)).set_value(*h);
                style_cell(
                    ws,
                    col,
                    1,
                    11.0,
                    true,
                    "FFFFFFFF",
                    Some("FF1E293B"),
                    "FF000000",
                    HorizontalAlignmentValues::Center,
                    VerticalAlignmentValues::Center,
                    true,
                );
            }
            let widths: [(&str, f64); 14] = [
                ("A", 14.0), ("B", 14.0), ("C", 12.0), ("D", 12.0), ("E", 12.0),
                ("F", 12.0), ("G", 14.0), ("H", 12.0), ("I", 12.0), ("J", 14.0),
                ("K", 12.0), ("L", 16.0), ("M", 32.0), ("N", 40.0),
            ];
            for (cl, w) in widths {
                ws.get_column_dimension_mut(cl).set_width(w);
            }
            ws.get_row_dimension_mut(&1).set_height(52.0);
        }
    }
    wb.get_sheet_by_name_mut(sheet_name).unwrap()
}

fn find_or_create_month_row(ws: &mut Worksheet, billing_month: &str) -> u32 {
    let max_row = ws.get_highest_row();
    for r in 2..=max_row {
        let v = ws.get_cell_value((1, r)).get_value().to_string();
        if v.trim() == billing_month {
            return r;
        }
    }
    let target = if max_row >= 2 && ws.get_cell_value((1, max_row)).get_value().contains("Exit") {
        ws.insert_new_row(&max_row, &1);
        max_row
    } else {
        (max_row + 1).max(2)
    };
    ws.get_row_dimension_mut(&target).set_height(45.0);
    target
}

fn write_water_row(
    ws: &mut Worksheet,
    row: u32,
    billing_month: &str,
    reading_date: &str,
    prev_reading: f64,
    pres_reading: f64,
    rate_elec: f64,
    total_persons: i32,
    this_party_family: i32,
    guests_this_month: i32,
    remarks: &str,
    bill_note: &str,
) {
    ws.get_cell_mut((1, row)).set_value(billing_month);
    ws.get_cell_mut((2, row)).set_value(fmt_date_dmy(reading_date));
    ws.get_cell_mut((3, row)).set_value_number(prev_reading);
    ws.get_cell_mut((4, row)).set_value_number(pres_reading);
    ws.get_cell_mut((5, row)).set_formula(format!("D{row}-C{row}"));
    ws.get_cell_mut((6, row)).set_value_number(rate_elec);
    ws.get_cell_mut((7, row)).set_formula(format!("E{row}*F{row}"));
    ws.get_cell_mut((8, row)).set_value_number(total_persons as f64);
    ws.get_cell_mut((9, row))
        .set_formula(format!("IF(H{row}>0,G{row}/H{row},0)"));
    ws.get_cell_mut((10, row)).set_value_number(this_party_family as f64);
    ws.get_cell_mut((11, row)).set_value_number(guests_this_month as f64);
    ws.get_cell_mut((12, row))
        .set_formula(format!("IF(I{row}>0,(J{row}+K{row})*I{row},0)"));
    ws.get_cell_mut((13, row)).set_value(remarks);
    ws.get_cell_mut((14, row)).set_value(bill_note);

    for c in [6u32, 7, 9, 12] {
        set_money_fmt(ws, c, row);
    }
    for c in 1..=14u32 {
        let bold = matches!(c, 5 | 7 | 9 | 12);
        let halign = match c {
            1 | 2 => HorizontalAlignmentValues::Center,
            13 | 14 => HorizontalAlignmentValues::Left,
            _ => HorizontalAlignmentValues::Right,
        };
        style_cell(
            ws,
            c,
            row,
            11.0,
            bold,
            "FF0F172A",
            None,
            "FF000000",
            halign,
            VerticalAlignmentValues::Center,
            matches!(c, 13 | 14),
        );
    }
    ws.get_row_dimension_mut(&row)
        .set_height(calc_row_height(&[(remarks, 32.0), (bill_note, 40.0)], 32.0));
}

pub fn ensure_all_water_sheets(
    user_id: i64,
    month_str: &str,
    reading_date: &str,
    prev_reading: f64,
    pres_reading: f64,
    rate_elec: f64,
    owner_name: &str,
    owner_family: i32,
    tenants_data: &[WaterPartyRow],
    remarks: &str,
) -> Result<PathBuf, String> {
    let path = get_master_water_path(user_id);
    if let Some(p) = path.parent() {
        ensure_dir(p).map_err(|e| e.to_string())?;
    }
    let mut wb = open_or_create_water_book(&path);
    let total_persons = owner_family + tenants_data.iter().map(|t| t.family).sum::<i32>();

    let owner_sheet = sanitize_sheet_name(&format!("Owner_{owner_name}"), "Owner");
    {
        let ws = ensure_water_sheet(&mut wb, &owner_sheet);
        let r = find_or_create_month_row(ws, month_str);
        write_water_row(
            ws,
            r,
            month_str,
            reading_date,
            prev_reading,
            pres_reading,
            rate_elec,
            total_persons,
            owner_family,
            0,
            remarks,
            "",
        );
    }

    for t in tenants_data {
        let t_sheet = sanitize_sheet_name(&format!("Tenant_{}", t.name), "Tenant");
        let ws = ensure_water_sheet(&mut wb, &t_sheet);
        let r = find_or_create_month_row(ws, month_str);
        let existing_note = ws.get_cell_value((14, r)).get_value().to_string();
        write_water_row(
            ws,
            r,
            month_str,
            reading_date,
            prev_reading,
            pres_reading,
            rate_elec,
            total_persons,
            t.family,
            t.guests,
            remarks,
            &existing_note,
        );
    }

    safe_save_workbook(&wb, &path)?;
    Ok(path)
}

pub fn update_single_water_sheet_guests(
    user_id: i64,
    month_str: &str,
    party_kind: &str,
    party_name: &str,
    new_guests: i32,
    bill_note: &str,
) -> Result<PathBuf, String> {
    let path = get_master_water_path(user_id);
    if let Some(p) = path.parent() {
        ensure_dir(p).map_err(|e| e.to_string())?;
    }
    let mut wb = open_or_create_water_book(&path);
    let sheet_name = if party_kind == "owner" {
        sanitize_sheet_name(&format!("Owner_{party_name}"), "Owner")
    } else {
        sanitize_sheet_name(&format!("Tenant_{party_name}"), "Tenant")
    };
    let ws = ensure_water_sheet(&mut wb, &sheet_name);
    let max_row = ws.get_highest_row();
    let mut found = None;
    for r in 2..=max_row {
        if ws.get_cell_value((1, r)).get_value().trim() == month_str {
            found = Some(r);
            break;
        }
    }
    if let Some(r) = found {
        ws.get_cell_mut((11, r)).set_value_number(new_guests as f64);
        ws.get_style_mut((11, r))
            .get_number_format_mut()
            .set_format_code("0");
        ws.get_cell_mut((5, r)).set_formula(format!("D{r}-C{r}"));
        ws.get_cell_mut((7, r)).set_formula(format!("E{r}*F{r}"));
        ws.get_cell_mut((9, r))
            .set_formula(format!("IF(H{r}>0,G{r}/H{r},0)"));
        ws.get_cell_mut((12, r))
            .set_formula(format!("IF(I{r}>0,(J{r}+K{r})*I{r},0)"));
        ws.get_cell_mut((14, r)).set_value(bill_note);
        let align = ws.get_style_mut((14, r)).get_alignment_mut();
        align.set_horizontal(HorizontalAlignmentValues::Left);
        align.set_vertical(VerticalAlignmentValues::Center);
        align.set_wrap_text(true);
        let rem = ws.get_cell_value((13, r)).get_value().to_string();
        ws.get_row_dimension_mut(&r)
            .set_height(calc_row_height(&[(&rem, 32.0), (bill_note, 40.0)], 32.0));
    }
    safe_save_workbook(&wb, &path)?;
    Ok(path)
}

pub fn record_tenant_entry_in_water_ledger(
    user_id: i64,
    tenant_name: &str,
    entry_date: &str,
    family_count: i32,
) -> Result<PathBuf, String> {
    let path = get_master_water_path(user_id);
    if let Some(p) = path.parent() {
        ensure_dir(p).map_err(|e| e.to_string())?;
    }
    let mut wb = open_or_create_water_book(&path);
    let sheet_name = sanitize_sheet_name(&format!("Tenant_{tenant_name}"), "Tenant");
    let ws = ensure_water_sheet(&mut wb, &sheet_name);

    let max_row = ws.get_highest_row();
    let mut entry_row = None;
    for r in 2..=max_row {
        let v1 = ws.get_cell_value((1, r)).get_value().to_string();
        let v13 = ws.get_cell_value((13, r)).get_value().to_string();
        if v1.contains("Entry") || v13.to_lowercase().contains("entered") {
            entry_row = Some(r);
            break;
        }
    }
    let r = match entry_row {
        Some(idx) => idx,
        None => {
            if max_row >= 2 && !ws.get_cell_value((1, 2)).get_value().is_empty() {
                ws.insert_new_row(&2, &1);
            }
            2
        }
    };
    let entry_dmy = fmt_date_dmy(entry_date);
    let rem = format!("Tenant entered on {entry_dmy}. Initial family: {family_count}.");
    let note = "Lease commencement · Water metering starts";
    ws.get_cell_mut((1, r)).set_value("Tenant Entry");
    ws.get_cell_mut((2, r)).set_value(&entry_dmy);
    for c in 3..=9u32 {
        ws.get_cell_mut((c, r)).set_value("—");
    }
    ws.get_cell_mut((10, r)).set_value_number(family_count as f64);
    ws.get_cell_mut((11, r)).set_value_number(0.0);
    ws.get_cell_mut((12, r)).set_value_number(0.0);
    set_money_fmt(ws, 12, r);
    ws.get_cell_mut((13, r)).set_value(&rem);
    ws.get_cell_mut((14, r)).set_value(note);
    ws.get_row_dimension_mut(&r)
        .set_height(calc_row_height(&[(&rem, 32.0), (note, 40.0)], 32.0));
    for c in 1..=14u32 {
        let (fcol, halign) = match c {
            13 | 14 => ("FF334155", HorizontalAlignmentValues::Left),
            10 | 11 | 12 => ("FF15803D", HorizontalAlignmentValues::Right),
            _ => ("FF15803D", HorizontalAlignmentValues::Center),
        };
        style_cell(
            ws,
            c,
            r,
            if matches!(c, 13 | 14) { 9.0 } else { 10.0 },
            !matches!(c, 13 | 14),
            fcol,
            Some("FFF0FDF4"),
            "FF000000",
            halign,
            VerticalAlignmentValues::Center,
            matches!(c, 13 | 14),
        );
    }
    safe_save_workbook(&wb, &path)?;
    Ok(path)
}

pub fn record_tenant_exit_in_water_ledger(
    user_id: i64,
    tenant_name: &str,
    exit_date: &str,
) -> Result<Option<PathBuf>, String> {
    let path = get_master_water_path(user_id);
    if !path.exists() {
        return Ok(None);
    }
    let mut wb = match reader::xlsx::read(&path) {
        Ok(b) => b,
        Err(e) => {
            log_error(&format!("Cannot load water ledger for exit record: {e}"));
            return Ok(None);
        }
    };
    let sheet_name = sanitize_sheet_name(&format!("Tenant_{tenant_name}"), "Tenant");
    let Some(ws) = wb.get_sheet_by_name_mut(&sheet_name) else {
        return Ok(None);
    };
    let max_row = ws.get_highest_row();
    for r in 2..=max_row {
        if ws.get_cell_value((1, r)).get_value().contains("Exit")
            || ws.get_cell_value((13, r)).get_value().to_lowercase().contains("exited")
        {
            return Ok(Some(path));
        }
    }
    let target = (max_row + 1).max(2);
    let rem = format!("Tenant exited on {exit_date}. Water account squared off & closed.");
    let note = format!("Lease terminated on {exit_date}. Final settlement complete.");
    ws.get_cell_mut((1, target)).set_value("Tenant Exited");
    ws.get_cell_mut((2, target)).set_value(exit_date);
    for c in 3..=11u32 {
        ws.get_cell_mut((c, target)).set_value("—");
    }
    ws.get_cell_mut((12, target)).set_value_number(0.0);
    set_money_fmt(ws, 12, target);
    ws.get_cell_mut((13, target)).set_value(&rem);
    ws.get_cell_mut((14, target)).set_value(&note);
    ws.get_row_dimension_mut(&target)
        .set_height(calc_row_height(&[(&rem, 32.0), (&note, 40.0)], 34.0));
    for c in 1..=14u32 {
        let (fcol, halign) = match c {
            13 | 14 => ("FF475569", HorizontalAlignmentValues::Left),
            _ => ("FFB91C1C", HorizontalAlignmentValues::Center),
        };
        style_cell(
            ws,
            c,
            target,
            if matches!(c, 13 | 14) { 9.0 } else { 10.0 },
            !matches!(c, 13 | 14),
            fcol,
            Some("FFFEE2E2"),
            "FF000000",
            halign,
            VerticalAlignmentValues::Center,
            matches!(c, 13 | 14),
        );
    }
    safe_save_workbook(&wb, &path)?;
    Ok(Some(path))
}
