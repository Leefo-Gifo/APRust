use crate::config::{
    auto_backup_database, copy_data_folder, default_data_folder, fmt_money,
    load_data_folder, log_error, reset_app_data, round2, sanitize_fs_name, save_data_folder,
    open_path, reveal_in_folder, APP_VERSION,
};
use crate::csv_export::export_transactions_csv;
use crate::db::{
    authenticate_user, create_user, delete_profile, delete_property, delete_tenant_and_data,
    fetch_bill_by_id, fetch_campus_water_record, fetch_last_water_reading, fetch_tenant_bills,
    fetch_tenant_ledger, fetch_tenant_totals, fetch_txn_by_id, get_dashboard_metrics,
    get_last_meter_readings, get_owner_max_members, get_owner_name_phone, get_profile,
    get_tab_gates, get_tenant_balance, get_tenant_by_id, get_tenant_held_reserve, has_any_user, init_database,
    list_properties, list_tenants, log_edit, open_conn, save_property, save_tenant,
    toggle_tenant_active, update_profile_dir, upsert_campus_water_record, upsert_profile,
};
use crate::excel::{
    ensure_all_water_sheets, rebuild_tenant_ledger, record_tenant_entry_in_water_ledger,
    record_tenant_exit_in_water_ledger, update_single_water_sheet_guests,
};
use crate::fs_paths::{ensure_dir, get_bill_dir, get_master_water_path, get_output_root, get_tenant_dir};
use crate::models::{
    BillPdfPayload, CampusWaterRecord, DashboardMetrics, DepositRow, ExtraPerson,
    FinalSettlementPayload, Profile, Property, ReceiptPdfPayload, TabGates, Tenant, TenantBill,
    TenantTransaction, User, WaterBreakdown, WaterPartyRow,
};
use crate::pdf::{
    generate_bill_pdfs, generate_final_settlement_pdfs, generate_monthly_summary_pdf,
    generate_receipt_pdfs, generate_tenant_statement_pdf,
};
use crate::reconcile::{
    delete_bill_record, delete_receipt_pdfs_for_txn, recompute_tenant_from_transactions,
    regenerate_bill_documents, regenerate_receipt_pdfs_for_txn,
};
use chrono::Local;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

// =============================================================================
// DTOs
// =============================================================================
#[derive(Serialize)]
pub struct AppStatus {
    pub version: String,
    pub first_run: bool,
    pub has_users: bool,
    pub data_folder: String,
    pub default_data_folder: String,
}

#[derive(Serialize)]
pub struct WaterContext {
    pub owner_name: String,
    pub owner_max_members: i32,
    pub tenants: Vec<Tenant>,
    pub record: Option<CampusWaterRecord>,
    pub breakdown: WaterBreakdown,
    pub last_reading: Option<(f64, f64)>,
    pub master_water_path: String,
}

#[derive(Deserialize)]
pub struct SaveWaterInput {
    pub user_id: i64,
    pub billing_month: String,
    pub reading_date: String,
    pub prev_reading: f64,
    pub pres_reading: f64,
    pub rate_elec: f64,
    pub owner_family: i32,
    pub tenant_families: BTreeMap<String, i32>,
    pub extra_persons: Vec<ExtraPerson>,
    pub remarks: String,
}

#[derive(Serialize)]
pub struct BillingContext {
    pub tenant: Tenant,
    pub last_elec_pres: f64,
    pub last_water_pres: f64,
    pub running_balance: f64,
    pub water_record: Option<CampusWaterRecord>,
    pub water_breakdown: WaterBreakdown,
    pub owner_name: String,
    pub owner_family: i32,
    pub tenant_family: i32,
}

#[derive(Deserialize)]
pub struct GenerateBillInput {
    pub user_id: i64,
    pub tenant_id: i64,
    pub billing_month: String,
    pub bill_date: String,
    pub base_rent: f64,
    pub elec_prev: f64,
    pub elec_pres: f64,
    pub elec_rate: f64,
    pub water_prev: f64,
    pub water_pres: f64,
    pub water_rate: f64,
    pub guests: i32,
    pub disc_rent: f64,
    pub disc_elec: f64,
    pub disc_water: f64,
    pub disc_misc: f64,
    pub disc_reason: String,
    pub render_discount_customer: bool,
    pub common_note: String,
    pub water_note: String,
}

#[derive(Serialize)]
pub struct TenantRecordsResponse {
    pub tenant: Tenant,
    pub total_billed: f64,
    pub total_paid: f64,
    pub balance: f64,
    pub held_reserve: f64,
    pub bills: Vec<TenantBill>,
    pub transactions: Vec<TenantTransaction>,
}

#[derive(Deserialize)]
pub struct ApplyReserveInput {
    pub user_id: i64,
    pub tenant_id: i64,
    pub bill_id: i64,
    pub amount: f64,
    pub date: String,
    pub notes: String,
}

#[derive(Deserialize)]
pub struct PaymentInput {
    pub user_id: i64,
    pub tenant_id: i64,
    pub is_advance: bool,
    pub amount: f64,
    pub date: String,
    pub method: String,
    pub reference: String,
    pub linked_bill_id: Option<i64>,
    pub notes: String,
    #[serde(default)]
    pub overpay_mode: String,
    #[serde(default)]
    pub hold_in_reserve: bool,
}

#[derive(Deserialize)]
pub struct EditPaymentInput {
    pub user_id: i64,
    pub txn_id: i64,
    pub amount: f64,
    pub date: String,
    pub method: String,
    pub reference: String,
    pub linked_bill_id: Option<i64>,
    pub notes: String,
}

#[derive(Deserialize)]
pub struct CreditRefundInput {
    pub user_id: i64,
    pub tenant_id: i64,
    pub amount: f64,
    pub date: String,
    pub method: String,
    pub reference: String,
    pub notes: String,
}

#[derive(Deserialize)]
pub struct EditCreditRefundInput {
    pub user_id: i64,
    pub txn_id: i64,
    pub amount: f64,
    pub date: String,
    pub method: String,
    pub reference: String,
    pub notes: String,
}

#[derive(Deserialize)]
pub struct EditBillInput {
    pub user_id: i64,
    pub bill_id: i64,
    pub billing_month: String,
    pub bill_date: String,
    pub base_rent: f64,
    pub elec_prev: f64,
    pub elec_pres: f64,
    pub elec_rate: f64,
    pub water_prev: f64,
    pub water_pres: f64,
    pub water_rate: f64,
    pub guests: i32,
    pub discount_total: f64,
    pub prev_due: f64,
    pub remarks: String,
    pub common_note: String,
    pub water_note: String,
}

#[derive(Deserialize)]
pub struct AdjustmentInput {
    pub user_id: i64,
    pub tenant_id: i64,
    pub txn_type: String,
    pub amount: f64,
    pub date: String,
    pub description: String,
    pub notes: String,
}

#[derive(Deserialize)]
pub struct SettleInput {
    pub user_id: i64,
    pub tenant_id: i64,
    pub damages: f64,
    pub damage_desc: String,
    pub remarks: String,
}

#[derive(Serialize)]
pub struct GeneratedFileEntry {
    pub name: String,
    pub path: String,
    pub rel_path: String,
    pub ext: String,
    pub size_bytes: u64,
    pub modified: String,
}

// =============================================================================
// Bootstrap & Folder Commands
// =============================================================================
#[tauri::command(rename_all = "snake_case")]
pub fn app_status() -> AppStatus {
    let cur = load_data_folder();
    let first_run = cur.is_none();
    let has_users = if first_run { false } else { has_any_user() };
    AppStatus {
        version: APP_VERSION.to_string(),
        first_run,
        has_users,
        data_folder: cur.map(|p| p.display().to_string()).unwrap_or_default(),
        default_data_folder: default_data_folder().display().to_string(),
    }
}

#[tauri::command(rename_all = "snake_case")]
pub async fn pick_folder() -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        rfd::FileDialog::new()
            .pick_folder()
            .map(|p| p.display().to_string())
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn set_data_folder(path: String) -> Result<AppStatus, String> {
    let p = PathBuf::from(path.trim());
    if p.as_os_str().is_empty() {
        return Err("Please choose a valid folder.".into());
    }
    ensure_dir(&p).map_err(|e| e.to_string())?;
    save_data_folder(&p);
    init_database()?;
    auto_backup_database();
    Ok(app_status())
}

#[tauri::command(rename_all = "snake_case")]
pub fn copy_data_folder_cmd(old_path: String, new_path: String, copy_files: bool) -> Result<AppStatus, String> {
    copy_data_folder(Path::new(&old_path), Path::new(&new_path), copy_files)?;
    save_data_folder(Path::new(&new_path));
    init_database()?;
    auto_backup_database();
    Ok(app_status())
}

#[tauri::command(rename_all = "snake_case")]
pub fn reset_app_data_cmd() -> Result<AppStatus, String> {
    reset_app_data()?;
    Ok(app_status())
}

#[tauri::command(rename_all = "snake_case")]
pub fn open_path_cmd(path: String) -> Result<(), String> {
    open_path(Path::new(&path))
}

#[tauri::command(rename_all = "snake_case")]
pub fn reveal_in_folder_cmd(path: String) -> Result<(), String> {
    reveal_in_folder(Path::new(&path))
}

#[tauri::command(rename_all = "snake_case")]
pub fn list_generated_files(user_id: i64) -> Vec<GeneratedFileEntry> {
    let root = get_output_root(user_id);
    let mut out = Vec::new();
    fn walk(dir: &Path, root: &Path, out: &mut Vec<GeneratedFileEntry>) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_dir() {
                walk(&p, root, out);
            } else if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
                let el = ext.to_lowercase();
                if matches!(el.as_str(), "pdf" | "xlsx" | "csv") {
                    let meta = entry.metadata().ok();
                    let size_bytes = meta.as_ref().map(|m| m.len()).unwrap_or(0);
                    let modified = meta
                        .and_then(|m| m.modified().ok())
                        .map(|st| chrono::DateTime::<Local>::from(st).format("%d/%m/%Y %H:%M").to_string())
                        .unwrap_or_default();
                    let rel = p
                        .strip_prefix(root)
                        .unwrap_or(&p)
                        .display()
                        .to_string()
                        .replace('\\', "/");
                    out.push(GeneratedFileEntry {
                        name: p.file_name().unwrap_or_default().to_string_lossy().to_string(),
                        path: p.display().to_string(),
                        rel_path: rel,
                        ext: el,
                        size_bytes,
                        modified,
                    });
                }
            }
        }
    }
    if root.exists() {
        walk(&root, &root, &mut out);
    }
    out.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));
    out
}

// =============================================================================
// Auth
// =============================================================================
#[tauri::command(rename_all = "snake_case")]
pub fn auth_login(username: String, password: String) -> Result<Option<User>, String> {
    authenticate_user(username.trim(), &password)
}

#[tauri::command(rename_all = "snake_case")]
pub fn auth_signup(fullname: String, username: String, password: String) -> Result<User, String> {
    let fn_t = fullname.trim();
    let un_t = username.trim();
    if fn_t.is_empty() || un_t.is_empty() || password.is_empty() {
        return Err("All fields are required.".into());
    }
    create_user(fn_t, un_t, &password)?;
    authenticate_user(un_t, &password)?
        .ok_or_else(|| "Account created, please sign in.".into())
}

// =============================================================================
// Dashboard & Tab Gates
// =============================================================================
#[tauri::command(rename_all = "snake_case")]
pub fn get_dashboard(user_id: i64) -> DashboardMetrics {
    get_dashboard_metrics(user_id)
}

#[tauri::command(rename_all = "snake_case")]
pub fn get_gates(user_id: i64) -> TabGates {
    get_tab_gates(user_id)
}

// =============================================================================
// Owner Profile
// =============================================================================
#[tauri::command(rename_all = "snake_case")]
pub fn get_owner_profile(user_id: i64) -> Option<Profile> {
    get_profile(user_id)
}

#[tauri::command(rename_all = "snake_case")]
pub fn save_owner_profile(profile: Profile) -> Result<(), String> {
    if profile.owner_name.trim().is_empty() {
        return Err("Owner name is required.".into());
    }
    upsert_profile(&profile)?;
    if let Some(dir) = &profile.excel_pdf_dir {
        if !dir.trim().is_empty() {
            let _ = update_profile_dir(profile.user_id, dir.trim());
        }
    }
    Ok(())
}

#[tauri::command(rename_all = "snake_case")]
pub fn delete_owner_profile(user_id: i64) -> Result<(), String> {
    delete_profile(user_id)
}

// =============================================================================
// Properties
// =============================================================================
#[tauri::command(rename_all = "snake_case")]
pub fn list_properties_cmd(user_id: i64) -> Vec<Property> {
    list_properties(user_id)
}

#[tauri::command(rename_all = "snake_case")]
pub fn save_property_cmd(property: Property, is_edit: bool) -> Result<(), String> {
    if property.name.trim().is_empty() {
        return Err("Property name is required.".into());
    }
    save_property(&property, is_edit)
}

#[tauri::command(rename_all = "snake_case")]
pub fn delete_property_cmd(property_id: i64) -> Result<(), String> {
    delete_property(property_id)
}

// =============================================================================
// Tenants
// =============================================================================
#[tauri::command(rename_all = "snake_case")]
pub fn list_tenants_cmd(user_id: i64, active_only: bool) -> Vec<Tenant> {
    list_tenants(user_id, active_only)
}

#[tauri::command(rename_all = "snake_case")]
pub fn save_tenant_cmd(tenant: Tenant, is_edit: bool) -> Result<i64, String> {
    if tenant.name.trim().is_empty() {
        return Err("Tenant name is required.".into());
    }
    let tid = save_tenant(&tenant, is_edit)?;
    if let Err(e) = rebuild_tenant_ledger(tenant.user_id, tid) {
        log_error(&format!("Tenant ledger rebuild warning: {e}"));
    }
    if !is_edit {
        let _ = record_tenant_entry_in_water_ledger(
            tenant.user_id,
            tenant.name.trim(),
            &tenant.entry_date,
            tenant.occupants_count.max(1),
        );
    }
    Ok(tid)
}

#[tauri::command(rename_all = "snake_case")]
pub fn toggle_tenant_active_cmd(tenant_id: i64, property_id: i64, activate: bool) -> Result<(), String> {
    toggle_tenant_active(tenant_id, property_id, activate)
}

#[tauri::command(rename_all = "snake_case")]
pub fn delete_tenant_cmd(user_id: i64, tenant_id: i64) -> Result<(), String> {
    delete_tenant_and_data(user_id, tenant_id)
}

// =============================================================================
// Shared Campus Water
// =============================================================================
#[tauri::command(rename_all = "snake_case")]
pub fn get_water_context(user_id: i64, billing_month: String) -> WaterContext {
    let (owner_name, _) = get_owner_name_phone(user_id);
    let owner_max = get_owner_max_members(user_id);
    let tenants: Vec<Tenant> = list_tenants(user_id, true)
        .into_iter()
        .filter(|t| t.water_meter_type == "Common")
        .collect();
    let rec = fetch_campus_water_record(user_id, &billing_month);
    let breakdown = rec
        .as_ref()
        .and_then(|r| serde_json::from_str::<WaterBreakdown>(&r.breakdown_json).ok())
        .unwrap_or_else(|| {
            let mut tf = BTreeMap::new();
            for t in &tenants {
                tf.insert(t.id.to_string(), t.occupants_count.max(1));
            }
            WaterBreakdown {
                owner_family: owner_max,
                tenant_families: tf,
                extra_persons: Vec::new(),
            }
        });
    let last_reading = fetch_last_water_reading(user_id);
    let master_water_path = get_master_water_path(user_id).display().to_string();
    WaterContext {
        owner_name,
        owner_max_members: owner_max,
        tenants,
        record: rec,
        breakdown,
        last_reading,
        master_water_path,
    }
}

#[tauri::command(rename_all = "snake_case")]
pub fn save_water_record(input: SaveWaterInput) -> Result<String, String> {
    let units = (input.pres_reading - input.prev_reading).max(0.0);
    let total_bill = round2(units * input.rate_elec);
    let extra_sum: i32 = input.extra_persons.iter().map(|e| e.headcount.max(0)).sum();
    let tenants: Vec<Tenant> = list_tenants(input.user_id, true)
        .into_iter()
        .filter(|t| t.water_meter_type == "Common")
        .collect();
    let tenant_sum: i32 = tenants
        .iter()
        .map(|t| {
            input
                .tenant_families
                .get(&t.id.to_string())
                .copied()
                .unwrap_or(t.occupants_count.max(1))
        })
        .sum();
    let total_persons = (input.owner_family.max(0) + tenant_sum + extra_sum).max(1);
    let rate_per_person = round2(total_bill / total_persons as f64);

    let bd = WaterBreakdown {
        owner_family: input.owner_family.max(0),
        tenant_families: input.tenant_families.clone(),
        extra_persons: input.extra_persons.clone(),
    };
    let bd_json = serde_json::to_string(&bd).map_err(|e| e.to_string())?;
    upsert_campus_water_record(
        input.user_id,
        &input.billing_month,
        &input.reading_date,
        input.prev_reading,
        input.pres_reading,
        input.rate_elec,
        total_bill,
        total_persons,
        rate_per_person,
        &bd_json,
        input.remarks.trim(),
    )?;

    let (owner_name, _) = get_owner_name_phone(input.user_id);
    let rows: Vec<WaterPartyRow> = tenants
        .iter()
        .map(|t| WaterPartyRow {
            name: t.name.clone(),
            family: input
                .tenant_families
                .get(&t.id.to_string())
                .copied()
                .unwrap_or(t.occupants_count.max(1)),
            guests: 0,
        })
        .collect();
    let path = ensure_all_water_sheets(
        input.user_id,
        &input.billing_month,
        &input.reading_date,
        input.prev_reading,
        input.pres_reading,
        input.rate_elec,
        &owner_name,
        input.owner_family.max(0),
        &rows,
        input.remarks.trim(),
    )?;
    Ok(path.display().to_string())
}

// =============================================================================
// Billing Terminal
// =============================================================================
#[tauri::command(rename_all = "snake_case")]
pub fn get_billing_context(user_id: i64, tenant_id: i64, billing_month: String) -> Result<BillingContext, String> {
    let tenant = get_tenant_by_id(tenant_id).ok_or_else(|| "Tenant not found.".to_string())?;
    let (last_elec_pres, last_water_pres) = get_last_meter_readings(tenant_id);
    let running_balance = get_tenant_balance(tenant_id);
    let water_record = fetch_campus_water_record(user_id, &billing_month);
    let water_breakdown = water_record
        .as_ref()
        .and_then(|r| serde_json::from_str::<WaterBreakdown>(&r.breakdown_json).ok())
        .unwrap_or_default();
    let (owner_name, _) = get_owner_name_phone(user_id);
    let owner_family = if water_breakdown.owner_family > 0 {
        water_breakdown.owner_family
    } else {
        get_owner_max_members(user_id)
    };
    let tenant_family = water_breakdown
        .tenant_families
        .get(&tenant_id.to_string())
        .copied()
        .unwrap_or(tenant.occupants_count.max(1));

    Ok(BillingContext {
        tenant,
        last_elec_pres,
        last_water_pres,
        running_balance,
        water_record,
        water_breakdown,
        owner_name,
        owner_family,
        tenant_family,
    })
}

#[tauri::command(rename_all = "snake_case")]
pub fn generate_bill(input: GenerateBillInput) -> Result<Vec<String>, String> {
    let info = get_tenant_by_id(input.tenant_id).ok_or_else(|| "Tenant not found.".to_string())?;
    let is_common = info.water_meter_type == "Common";
    let b_month = input.billing_month.trim().to_string();
    let b_date = input.bill_date.trim().to_string();
    let year_str = b_date.split('-').next().unwrap_or("2026").to_string();

    let eunits = (input.elec_pres - input.elec_prev).max(0.0);
    let elec_total = round2(eunits * input.elec_rate);

    let (wprev, wpres, wrate, wunits, water_total, campus_persons_snapshot, guests) = if is_common {
        let rec = fetch_campus_water_record(input.user_id, &b_month)
            .ok_or_else(|| format!("No shared Water Record found for {b_month}. Save it in Water Record first."))?;
        let bd: WaterBreakdown = serde_json::from_str(&rec.breakdown_json).unwrap_or_default();
        let fam = bd
            .tenant_families
            .get(&info.id.to_string())
            .copied()
            .unwrap_or(info.occupants_count.max(1));
        let g = input.guests.max(0);
        let wt = round2((fam + g) as f64 * rec.rate_per_person);
        (
            rec.prev_reading,
            rec.pres_reading,
            rec.rate_per_person,
            (rec.pres_reading - rec.prev_reading).max(0.0),
            wt,
            rec.total_persons,
            g,
        )
    } else {
        let wu = (input.water_pres - input.water_prev).max(0.0);
        let wt = round2(wu * input.water_rate);
        (input.water_prev, input.water_pres, input.water_rate, wu, wt, 0, 0)
    };

    let discounts = round2(input.disc_rent.max(0.0) + input.disc_elec.max(0.0) + input.disc_water.max(0.0) + input.disc_misc.max(0.0));
    let current_charges = round2((input.base_rent + elec_total + water_total - discounts).max(0.0));
    let prev_due = get_tenant_balance(info.id);
    let grand_total = round2((current_charges + prev_due).max(0.0));

    let common_note = input.common_note.trim().to_string();
    let water_note = input.water_note.trim().to_string();
    let remarks = input.disc_reason.trim().to_string();

    let conn = open_conn().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO tenant_bills
         (user_id, tenant_id, billing_month, bill_date, base_rent,
          elec_prev, elec_pres, elec_units, elec_rate, elec_total,
          water_prev, water_pres, water_units, water_rate, water_total,
          discount_total, prev_due, total_payable, amount_paid, balance_remaining,
          payment_status, settled_status, remarks, guests_count,
          owner_members_snapshot, campus_persons_snapshot,
          common_note, water_note)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,0,?19,'Unpaid','unpaid',?20,?21,0,?22,?23,?24)",
        params![
            input.user_id, info.id, b_month, b_date, input.base_rent,
            input.elec_prev, input.elec_pres, eunits, input.elec_rate, elec_total,
            wprev, wpres, wunits, wrate, water_total,
            discounts, prev_due, grand_total, current_charges,
            remarks, guests, campus_persons_snapshot, common_note, water_note
        ],
    )
    .map_err(|e| e.to_string())?;
    let bill_id = conn.last_insert_rowid();

    conn.execute(
        "INSERT INTO tenant_transactions
         (user_id, tenant_id, property_id, txn_date, txn_type, description, amount, linked_bill_id)
         VALUES (?1,?2,?3,?4,'bill',?5,?6,?7)",
        params![
            input.user_id, info.id, info.property_id, b_date,
            format!("Bill for {b_month}"), current_charges, bill_id
        ],
    )
    .map_err(|e| e.to_string())?;
    drop(conn);

    if let Err(e) = recompute_tenant_from_transactions(info.id, false) {
        log_error(&format!("Post-bill recompute failed: {e}"));
    }

    let (owner_name, owner_phone) = get_owner_name_phone(input.user_id);
    let gen_dir = get_bill_dir(
        input.user_id,
        &info.property_address,
        &info.property_name,
        &info.name,
        &info.tenant_uid,
        &year_str,
        &b_month,
        "Generated",
    );
    let payload = BillPdfPayload {
        bill_id,
        owner_name,
        owner_phone,
        property_name: info.property_name.clone(),
        property_address: info.property_address.clone(),
        tenant_name: info.name.clone(),
        tenant_uid: info.tenant_uid.clone(),
        occupants_count: info.occupants_count,
        billing_month: b_month.clone(),
        bill_date: b_date,
        base_rent: input.base_rent,
        elec_prev: input.elec_prev,
        elec_pres: input.elec_pres,
        elec_rate: input.elec_rate,
        elec_total,
        water_prev: wprev,
        water_pres: wpres,
        water_rate: wrate,
        water_total,
        is_common_water: is_common,
        discount_total: discounts,
        discount_reason: remarks.clone(),
        render_discount_customer: input.render_discount_customer,
        prev_due,
        total_payable: grand_total,
        amount_paid: 0.0,
        balance_remaining: grand_total,
        remarks,
        guests_count: guests,
        common_note,
        water_note: water_note.clone(),
        payment_date: None,
    };

    let mut results = Vec::new();
    if is_common {
        let _ = update_single_water_sheet_guests(input.user_id, &b_month, "tenant", &info.name, guests, &water_note);
    }
    if let Some(p) = rebuild_tenant_ledger(input.user_id, info.id)? {
        results.push(p.display().to_string());
    }
    let (cust, own) = generate_bill_pdfs(&gen_dir, &payload, false)?;
    results.push(cust.display().to_string());
    results.push(own.display().to_string());
    Ok(results)
}

// =============================================================================
// Records & Ledger
// =============================================================================
#[tauri::command(rename_all = "snake_case")]
pub fn get_tenant_records(tenant_id: i64) -> Result<TenantRecordsResponse, String> {
    let tenant = get_tenant_by_id(tenant_id).ok_or_else(|| "Tenant not found.".to_string())?;
    let (total_billed, total_paid) = fetch_tenant_totals(tenant_id);
    let balance = get_tenant_balance(tenant_id);
    let held_reserve = get_tenant_held_reserve(tenant_id);
    let bills = fetch_tenant_bills(tenant_id);
    let transactions = fetch_tenant_ledger(tenant_id);
    Ok(TenantRecordsResponse {
        tenant,
        total_billed,
        total_paid,
        balance,
        held_reserve,
        bills,
        transactions,
    })
}

#[tauri::command(rename_all = "snake_case")]
pub fn get_bill_detail(bill_id: i64) -> Option<TenantBill> {
    fetch_bill_by_id(bill_id)
}

#[tauri::command(rename_all = "snake_case")]
pub fn get_txn_detail(txn_id: i64) -> Option<TenantTransaction> {
    fetch_txn_by_id(txn_id)
}

#[tauri::command(rename_all = "snake_case")]
pub fn record_payment(input: PaymentInput) -> Result<i64, String> {
    if input.amount <= 0.0 {
        return Err("Enter a valid positive amount.".into());
    }
    let info = get_tenant_by_id(input.tenant_id).ok_or_else(|| "Tenant not found.".to_string())?;
    let tendered = round2(input.amount);

    // Locked Held Advance Reserve path (does NOT auto-apply to next bill via FIFO)
    if input.is_advance && input.hold_in_reserve {
        let desc = format!("Held advance reserve received ({})", fmt_money(tendered));
        let notes = if input.notes.trim().is_empty() {
            "Locked in Held Reserve (apply to a chosen bill or return anytime)".to_string()
        } else {
            input.notes.trim().to_string()
        };
        let conn = open_conn().map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO tenant_transactions
             (user_id, tenant_id, property_id, txn_date, txn_type, description,
              amount, payment_method, reference_no, notes)
             VALUES (?1,?2,?3,?4,'held_reserve',?5,?6,?7,?8,?9)",
            params![
                input.user_id, info.id, info.property_id, input.date.trim(),
                desc, tendered, input.method, input.reference.trim(), notes
            ],
        )
        .map_err(|e| e.to_string())?;
        let txn_id = conn.last_insert_rowid();
        drop(conn);
        if let Err(e) = rebuild_tenant_ledger(input.user_id, info.id) {
            log_error(&format!("Excel rebuild after held reserve failed: {e}"));
        }
        log_edit(
            input.user_id,
            Some(info.id),
            Some(txn_id),
            "record_held_reserve",
            None,
            Some(json!({"amount": tendered, "method": input.method, "reference": input.reference.trim()})),
        );
        return Ok(txn_id);
    }

    let ttype = if input.is_advance { "advance" } else { "payment" };
    let overpay_mode = input.overpay_mode.trim().to_lowercase();
    let due_ref = if !input.is_advance {
        if let Some(bid) = input.linked_bill_id {
            fetch_bill_by_id(bid).map(|b| b.balance_remaining.max(0.0)).unwrap_or(0.0)
        } else {
            get_tenant_balance(info.id).max(0.0)
        }
    } else {
        0.0
    };
    let excess = if !input.is_advance && due_ref > 0.009 && tendered > due_ref + 0.009 {
        round2(tendered - due_ref)
    } else {
        0.0
    };
    let mut split_reserve = 0.0;
    let (applied_amount, desc, final_notes, change_returned) = if excess > 0.009 && overpay_mode == "return" {
        let net = round2(due_ref);
        let d = format!(
            "Payment received (Tendered {}, change returned {})",
            fmt_money(tendered),
            fmt_money(excess)
        );
        let extra = format!(
            "Received {}, returned {} change to tenant",
            fmt_money(tendered),
            fmt_money(excess)
        );
        let n = if input.notes.trim().is_empty() {
            extra
        } else {
            format!("{} | {}", input.notes.trim(), extra)
        };
        (net, d, n, excess)
    } else if excess > 0.009 && overpay_mode == "reserve" {
        split_reserve = excess;
        let net = round2(due_ref);
        let d = format!(
            "Payment received ({} extra held in reserve)",
            fmt_money(excess)
        );
        let extra = format!(
            "Tendered {}; {} applied to bill, {} locked in Held Reserve",
            fmt_money(tendered),
            fmt_money(net),
            fmt_money(excess)
        );
        let n = if input.notes.trim().is_empty() {
            extra
        } else {
            format!("{} | {}", input.notes.trim(), extra)
        };
        (net, d, n, 0.0)
    } else if excess > 0.009 {
        let d = if input.is_advance { "Advance payment".to_string() } else { "Payment received".to_string() };
        let extra = format!(
            "Overpayment {} carried forward as advance credit",
            fmt_money(excess)
        );
        let n = if input.notes.trim().is_empty() {
            extra
        } else {
            format!("{} | {}", input.notes.trim(), extra)
        };
        (tendered, d, n, 0.0)
    } else {
        let d = if input.is_advance { "Advance payment".to_string() } else { "Payment received".to_string() };
        (tendered, d, input.notes.trim().to_string(), 0.0)
    };

    let conn = open_conn().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO tenant_transactions
         (user_id, tenant_id, property_id, txn_date, txn_type, description,
          amount, payment_method, reference_no, linked_bill_id, notes)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
        params![
            input.user_id, info.id, info.property_id, input.date.trim(),
            ttype, desc, applied_amount, input.method, input.reference.trim(),
            input.linked_bill_id, final_notes
        ],
    )
    .map_err(|e| e.to_string())?;
    let txn_id = conn.last_insert_rowid();
    if split_reserve > 0.009 {
        let r_desc = format!("Held advance reserve (from payment #{txn_id})");
        let r_notes = format!(
            "Split from payment of {}: {} held locked for future bill",
            fmt_money(tendered),
            fmt_money(split_reserve)
        );
        conn.execute(
            "INSERT INTO tenant_transactions
             (user_id, tenant_id, property_id, txn_date, txn_type, description,
              amount, payment_method, reference_no, notes)
             VALUES (?1,?2,?3,?4,'held_reserve',?5,?6,?7,?8,?9)",
            params![
                input.user_id, info.id, info.property_id, input.date.trim(),
                r_desc, split_reserve, input.method, input.reference.trim(), r_notes
            ],
        )
        .map_err(|e| e.to_string())?;
    }
    drop(conn);

    let _ = recompute_tenant_from_transactions(info.id, true);

    // Receipt PDF generation
    let (owner_name, owner_phone) = get_owner_name_phone(input.user_id);
    let mut year_str = input.date.split('-').next().unwrap_or("2026").to_string();
    let mut linked_month = None;
    let mut bill_total = 0.0;
    let mut bill_rem = 0.0;
    if let Some(bid) = input.linked_bill_id {
        if let Some(b) = fetch_bill_by_id(bid) {
            linked_month = Some(b.billing_month);
            if let Some(y) = b.bill_date.split('-').next() {
                year_str = y.to_string();
            }
            bill_total = b.total_payable;
            bill_rem = b.balance_remaining;
        }
    }
    let folder_month = linked_month
        .clone()
        .unwrap_or_else(|| Local::now().format("%b %Y").to_string());
    let dir = get_bill_dir(
        input.user_id,
        &info.property_address,
        &info.property_name,
        &info.name,
        &info.tenant_uid,
        &year_str,
        &folder_month,
        "Receipts",
    );
    let payload = ReceiptPdfPayload {
        txn_id,
        owner_name,
        owner_phone,
        property_name: info.property_name.clone(),
        tenant_name: info.name.clone(),
        tenant_uid: info.tenant_uid.clone(),
        amount: applied_amount,
        paid_date: input.date.clone(),
        payment_method: input.method.clone(),
        reference_no: input.reference.clone(),
        description: if excess > 0.009 { final_notes.clone() } else { desc.clone() },
        balance_after: get_tenant_balance(info.id),
        linked_bill_id: input.linked_bill_id,
        linked_bill_month: linked_month,
        linked_bill_amount: bill_total,
        linked_bill_remaining: bill_rem,
    };
    let _ = generate_receipt_pdfs(&dir, &payload);
    log_edit(
        input.user_id,
        Some(info.id),
        Some(txn_id),
        if input.is_advance { "record_advance" } else { "record_payment" },
        None,
        Some(json!({
            "tendered_amount": tendered,
            "amount_applied": applied_amount,
            "change_returned": change_returned,
            "overpay_mode": if excess > 0.009 { overpay_mode } else { String::new() },
            "linked_bill_id": input.linked_bill_id
        })),
    );
    Ok(txn_id)
}

#[tauri::command(rename_all = "snake_case")]
pub fn edit_payment(input: EditPaymentInput) -> Result<(), String> {
    if input.amount <= 0.0 {
        return Err("Enter a valid positive amount.".into());
    }
    let old = fetch_txn_by_id(input.txn_id).ok_or_else(|| "Transaction not found.".to_string())?;
    let conn = open_conn().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE tenant_transactions
         SET amount=?1, txn_date=?2, payment_method=?3, reference_no=?4, linked_bill_id=?5, notes=?6
         WHERE id=?7",
        params![
            round2(input.amount),
            input.date.trim(),
            input.method,
            input.reference.trim(),
            input.linked_bill_id,
            input.notes.trim(),
            input.txn_id
        ],
    )
    .map_err(|e| e.to_string())?;
    drop(conn);

    delete_receipt_pdfs_for_txn(input.user_id, old.tenant_id, input.txn_id);
    let _ = recompute_tenant_from_transactions(old.tenant_id, true);
    let _ = regenerate_receipt_pdfs_for_txn(input.user_id, input.txn_id);
    log_edit(
        input.user_id,
        Some(old.tenant_id),
        Some(input.txn_id),
        "edit_payment",
        Some(json!({"amount": old.amount, "linked_bill_id": old.linked_bill_id})),
        Some(json!({"amount": round2(input.amount), "linked_bill_id": input.linked_bill_id})),
    );
    Ok(())
}

#[tauri::command(rename_all = "snake_case")]
pub fn delete_payment(user_id: i64, txn_id: i64) -> Result<(), String> {
    let old = fetch_txn_by_id(txn_id).ok_or_else(|| "Transaction not found.".to_string())?;
    delete_receipt_pdfs_for_txn(user_id, old.tenant_id, txn_id);
    let conn = open_conn().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM tenant_transactions WHERE id=?1", params![txn_id])
        .map_err(|e| e.to_string())?;
    drop(conn);
    let _ = recompute_tenant_from_transactions(old.tenant_id, true);
    log_edit(user_id, Some(old.tenant_id), Some(txn_id), "delete_payment", Some(json!({"amount": old.amount})), None);
    Ok(())
}

#[tauri::command(rename_all = "snake_case")]
pub fn record_credit_refund(input: CreditRefundInput) -> Result<i64, String> {
    let amt = round2(input.amount);
    if amt <= 0.0 {
        return Err("Enter a valid positive refund amount.".into());
    }
    let info = get_tenant_by_id(input.tenant_id).ok_or_else(|| "Tenant not found.".to_string())?;
    let avail_credit = (-get_tenant_balance(info.id)).max(0.0);
    if avail_credit <= 0.009 {
        return Err("This tenant has no advance credit balance to return.".into());
    }
    if amt > avail_credit + 0.009 {
        return Err(format!(
            "Refund exceeds available credit ({}).",
            fmt_money(avail_credit)
        ));
    }
    let capped_amt = amt.min(round2(avail_credit));
    let desc = format!("Credit returned to tenant ({})", fmt_money(capped_amt));
    let notes = if input.notes.trim().is_empty() {
        format!("Advance credit {} returned to tenant", fmt_money(capped_amt))
    } else {
        input.notes.trim().to_string()
    };

    let conn = open_conn().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO tenant_transactions
         (user_id, tenant_id, property_id, txn_date, txn_type, description,
          amount, payment_method, reference_no, notes)
         VALUES (?1,?2,?3,?4,'credit_refund',?5,?6,?7,?8,?9)",
        params![
            input.user_id,
            info.id,
            info.property_id,
            input.date.trim(),
            desc,
            capped_amt,
            input.method,
            input.reference.trim(),
            notes
        ],
    )
    .map_err(|e| e.to_string())?;
    let txn_id = conn.last_insert_rowid();
    drop(conn);

    // Recompute balances and rebuild Tenant Excel ledger (no receipt PDF generated)
    let _ = recompute_tenant_from_transactions(info.id, false);
    if let Err(e) = rebuild_tenant_ledger(input.user_id, info.id) {
        log_error(&format!("Excel rebuild after credit refund failed: {e}"));
    }
    log_edit(
        input.user_id,
        Some(info.id),
        Some(txn_id),
        "record_credit_refund",
        None,
        Some(json!({"amount": capped_amt, "method": input.method, "reference": input.reference.trim()})),
    );
    Ok(txn_id)
}

#[tauri::command(rename_all = "snake_case")]
pub fn edit_credit_refund(input: EditCreditRefundInput) -> Result<(), String> {
    let amt = round2(input.amount);
    if amt <= 0.0 {
        return Err("Enter a valid positive refund amount.".into());
    }
    let old = fetch_txn_by_id(input.txn_id).ok_or_else(|| "Transaction not found.".to_string())?;
    let avail_without_old = round2((-get_tenant_balance(old.tenant_id) + old.amount).max(0.0));
    if amt > avail_without_old + 0.009 {
        return Err(format!(
            "Refund exceeds available credit ({}).",
            fmt_money(avail_without_old)
        ));
    }
    let desc = format!("Credit returned to tenant ({})", fmt_money(amt));
    let notes = if input.notes.trim().is_empty() {
        format!("Advance credit {} returned to tenant", fmt_money(amt))
    } else {
        input.notes.trim().to_string()
    };

    let conn = open_conn().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE tenant_transactions
         SET amount=?1, txn_date=?2, description=?3, payment_method=?4, reference_no=?5, notes=?6
         WHERE id=?7",
        params![
            amt,
            input.date.trim(),
            desc,
            input.method,
            input.reference.trim(),
            notes,
            input.txn_id
        ],
    )
    .map_err(|e| e.to_string())?;
    drop(conn);

    let _ = recompute_tenant_from_transactions(old.tenant_id, false);
    if let Err(e) = rebuild_tenant_ledger(input.user_id, old.tenant_id) {
        log_error(&format!("Excel rebuild after edit credit refund failed: {e}"));
    }
    log_edit(
        input.user_id,
        Some(old.tenant_id),
        Some(input.txn_id),
        "edit_credit_refund",
        Some(json!({"amount": old.amount})),
        Some(json!({"amount": amt})),
    );
    Ok(())
}

#[tauri::command(rename_all = "snake_case")]
pub fn delete_credit_refund(user_id: i64, txn_id: i64) -> Result<(), String> {
    let old = fetch_txn_by_id(txn_id).ok_or_else(|| "Transaction not found.".to_string())?;
    let conn = open_conn().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM tenant_transactions WHERE id=?1", params![txn_id])
        .map_err(|e| e.to_string())?;
    drop(conn);
    let _ = recompute_tenant_from_transactions(old.tenant_id, false);
    if let Err(e) = rebuild_tenant_ledger(user_id, old.tenant_id) {
        log_error(&format!("Excel rebuild after delete credit refund failed: {e}"));
    }
    log_edit(
        user_id,
        Some(old.tenant_id),
        Some(txn_id),
        "delete_credit_refund",
        Some(json!({"amount": old.amount})),
        None,
    );
    Ok(())
}

#[tauri::command(rename_all = "snake_case")]
pub fn apply_held_reserve(input: ApplyReserveInput) -> Result<i64, String> {
    let amt = round2(input.amount);
    if amt <= 0.0 {
        return Err("Enter a valid positive amount to apply.".into());
    }
    let info = get_tenant_by_id(input.tenant_id).ok_or_else(|| "Tenant not found.".to_string())?;
    let bill = fetch_bill_by_id(input.bill_id).ok_or_else(|| "Bill not found.".to_string())?;
    if bill.tenant_id != info.id {
        return Err("Selected bill does not belong to this tenant.".into());
    }
    let avail_res = get_tenant_held_reserve(info.id);
    if avail_res <= 0.009 {
        return Err("This tenant has no Held Reserve balance available.".into());
    }
    if amt > avail_res + 0.009 {
        return Err(format!("Amount exceeds Held Reserve ({}).", fmt_money(avail_res)));
    }
    let bill_due = bill.balance_remaining.max(0.0);
    if bill_due <= 0.009 {
        return Err("This bill is already paid in full.".into());
    }
    if amt > bill_due + 0.009 {
        return Err(format!("Amount exceeds bill balance remaining ({}).", fmt_money(bill_due)));
    }
    let apply_amt = amt.min(round2(avail_res)).min(round2(bill_due));
    let desc = format!("Applied from Held Reserve to {}", bill.billing_month);
    let notes = if input.notes.trim().is_empty() {
        format!("Moved {} from Held Reserve to Bill #{} ({})", fmt_money(apply_amt), bill.id, bill.billing_month)
    } else {
        input.notes.trim().to_string()
    };

    let conn = open_conn().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO tenant_transactions
         (user_id, tenant_id, property_id, txn_date, txn_type, description,
          amount, payment_method, linked_bill_id, notes)
         VALUES (?1,?2,?3,?4,'held_applied',?5,?6,'Held Reserve',?7,?8)",
        params![
            input.user_id, info.id, info.property_id, input.date.trim(),
            desc, apply_amt, bill.id, notes
        ],
    )
    .map_err(|e| e.to_string())?;
    let txn_id = conn.last_insert_rowid();
    drop(conn);

    let _ = recompute_tenant_from_transactions(info.id, false);
    if let Err(e) = rebuild_tenant_ledger(input.user_id, info.id) {
        log_error(&format!("Excel rebuild after applying held reserve failed: {e}"));
    }
    log_edit(
        input.user_id,
        Some(info.id),
        Some(txn_id),
        "apply_held_reserve",
        None,
        Some(json!({"amount": apply_amt, "bill_id": bill.id, "billing_month": bill.billing_month})),
    );
    Ok(txn_id)
}

#[tauri::command(rename_all = "snake_case")]
pub fn refund_held_reserve(input: CreditRefundInput) -> Result<i64, String> {
    let amt = round2(input.amount);
    if amt <= 0.0 {
        return Err("Enter a valid positive refund amount.".into());
    }
    let info = get_tenant_by_id(input.tenant_id).ok_or_else(|| "Tenant not found.".to_string())?;
    let avail_res = get_tenant_held_reserve(info.id);
    if avail_res <= 0.009 {
        return Err("This tenant has no Held Reserve balance to return.".into());
    }
    if amt > avail_res + 0.009 {
        return Err(format!("Refund exceeds Held Reserve ({}).", fmt_money(avail_res)));
    }
    let refund_amt = amt.min(round2(avail_res));
    let desc = format!("Held Reserve returned to tenant ({})", fmt_money(refund_amt));
    let notes = if input.notes.trim().is_empty() {
        format!("Returned {} from Held Reserve to tenant", fmt_money(refund_amt))
    } else {
        input.notes.trim().to_string()
    };

    let conn = open_conn().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO tenant_transactions
         (user_id, tenant_id, property_id, txn_date, txn_type, description,
          amount, payment_method, reference_no, notes)
         VALUES (?1,?2,?3,?4,'held_refund',?5,?6,?7,?8,?9)",
        params![
            input.user_id, info.id, info.property_id, input.date.trim(),
            desc, refund_amt, input.method, input.reference.trim(), notes
        ],
    )
    .map_err(|e| e.to_string())?;
    let txn_id = conn.last_insert_rowid();
    drop(conn);

    if let Err(e) = rebuild_tenant_ledger(input.user_id, info.id) {
        log_error(&format!("Excel rebuild after held reserve refund failed: {e}"));
    }
    log_edit(
        input.user_id,
        Some(info.id),
        Some(txn_id),
        "refund_held_reserve",
        None,
        Some(json!({"amount": refund_amt, "method": input.method, "reference": input.reference.trim()})),
    );
    Ok(txn_id)
}

#[tauri::command(rename_all = "snake_case")]
pub fn delete_held_txn(user_id: i64, txn_id: i64) -> Result<(), String> {
    let old = fetch_txn_by_id(txn_id).ok_or_else(|| "Transaction not found.".to_string())?;
    if old.txn_type == "held_reserve" {
        let cur_res = get_tenant_held_reserve(old.tenant_id);
        if cur_res + 0.009 < old.amount {
            return Err("Cannot delete this reserve because part or all of it has already been applied or returned.".into());
        }
    }
    let conn = open_conn().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM tenant_transactions WHERE id=?1", params![txn_id])
        .map_err(|e| e.to_string())?;
    drop(conn);
    let _ = recompute_tenant_from_transactions(old.tenant_id, false);
    if let Err(e) = rebuild_tenant_ledger(user_id, old.tenant_id) {
        log_error(&format!("Excel rebuild after deleting held reserve txn failed: {e}"));
    }
    log_edit(
        user_id,
        Some(old.tenant_id),
        Some(txn_id),
        "delete_held_txn",
        Some(json!({"txn_type": old.txn_type, "amount": old.amount})),
        None,
    );
    Ok(())
}

#[tauri::command(rename_all = "snake_case")]
pub fn edit_bill(input: EditBillInput) -> Result<(), String> {
    let old = fetch_bill_by_id(input.bill_id).ok_or_else(|| "Bill not found.".to_string())?;
    let info = get_tenant_by_id(old.tenant_id).ok_or_else(|| "Tenant not found.".to_string())?;
    let is_common = info.water_meter_type == "Common";
    let old_year = old.bill_date.split('-').next().unwrap_or("2026").to_string();
    let old_month = old.billing_month.clone();

    let eunits = (input.elec_pres - input.elec_prev).max(0.0);
    let elec_total = round2(eunits * input.elec_rate);
    let (wunits, water_total) = if is_common {
        let fam = info.occupants_count.max(1);
        let rec = fetch_campus_water_record(input.user_id, &input.billing_month);
        let rpp = rec.map(|r| r.rate_per_person).unwrap_or(input.water_rate);
        (old.water_units, round2((fam + input.guests.max(0)) as f64 * rpp))
    } else {
        let wu = (input.water_pres - input.water_prev).max(0.0);
        (wu, round2(wu * input.water_rate))
    };
    let own_charges = round2((input.base_rent + elec_total + water_total - input.discount_total).max(0.0));
    let total_payable = round2((own_charges + input.prev_due).max(0.0));

    let conn = open_conn().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE tenant_bills
         SET billing_month=?1, bill_date=?2, base_rent=?3,
             elec_prev=?4, elec_pres=?5, elec_units=?6, elec_rate=?7, elec_total=?8,
             water_prev=?9, water_pres=?10, water_units=?11, water_rate=?12, water_total=?13,
             guests_count=?14, discount_total=?15, prev_due=?16, total_payable=?17,
             remarks=?18, common_note=?19, water_note=?20
         WHERE id=?21",
        params![
            input.billing_month.trim(), input.bill_date.trim(), input.base_rent,
            input.elec_prev, input.elec_pres, eunits, input.elec_rate, elec_total,
            input.water_prev, input.water_pres, wunits, input.water_rate, water_total,
            input.guests.max(0), input.discount_total.max(0.0), input.prev_due.max(0.0), total_payable,
            input.remarks.trim(), input.common_note.trim(), input.water_note.trim(), input.bill_id
        ],
    )
    .map_err(|e| e.to_string())?;
    let _ = conn.execute(
        "UPDATE tenant_transactions SET amount=?1, txn_date=?2, description=?3 WHERE linked_bill_id=?4 AND txn_type='bill'",
        params![own_charges, input.bill_date.trim(), format!("Bill for {}", input.billing_month.trim()), input.bill_id],
    );
    drop(conn);

    let _ = recompute_tenant_from_transactions(old.tenant_id, false);
    let _ = regenerate_bill_documents(input.user_id, input.bill_id, Some(&old_year), Some(&old_month));
    Ok(())
}

#[tauri::command(rename_all = "snake_case")]
pub fn delete_bill(user_id: i64, bill_id: i64) -> Result<String, String> {
    delete_bill_record(user_id, bill_id)
}

#[tauri::command(rename_all = "snake_case")]
pub fn mark_bill_closed(user_id: i64, bill_id: i64) -> Result<(), String> {
    let old = fetch_bill_by_id(bill_id).ok_or_else(|| "Bill not found.".to_string())?;
    let conn = open_conn().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE tenant_bills SET settled_status='closed_manual', balance_remaining=0, payment_status='Paid' WHERE id=?1",
        params![bill_id],
    )
    .map_err(|e| e.to_string())?;
    drop(conn);
    let _ = rebuild_tenant_ledger(user_id, old.tenant_id);
    log_edit(
        user_id,
        Some(old.tenant_id),
        Some(bill_id),
        "mark_bill_closed",
        Some(json!({"payment_status": old.payment_status, "balance_remaining": old.balance_remaining})),
        Some(json!({"payment_status": "Paid", "settled_status": "closed_manual", "balance_remaining": 0.0})),
    );
    Ok(())
}

#[tauri::command(rename_all = "snake_case")]
pub fn record_adjustment(input: AdjustmentInput) -> Result<(), String> {
    if input.amount <= 0.0 {
        return Err("Enter a valid positive amount.".into());
    }
    let info = get_tenant_by_id(input.tenant_id).ok_or_else(|| "Tenant not found.".to_string())?;
    let desc = if input.description.trim().is_empty() {
        input.txn_type.replace('_', " ")
    } else {
        input.description.trim().to_string()
    };
    let affects_deposit: i32 = if matches!(input.txn_type.as_str(), "damage_charge" | "deposit_adjust" | "deposit_refund") {
        1
    } else {
        0
    };
    let conn = open_conn().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO tenant_transactions
         (user_id, tenant_id, property_id, txn_date, txn_type, description, amount, affects_deposit, notes)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        params![
            input.user_id, info.id, info.property_id, input.date.trim(),
            input.txn_type, desc, round2(input.amount), affects_deposit, input.notes.trim()
        ],
    )
    .map_err(|e| e.to_string())?;
    drop(conn);
    let _ = recompute_tenant_from_transactions(info.id, false);
    Ok(())
}

#[tauri::command(rename_all = "snake_case")]
pub fn get_deposits_cmd(user_id: i64) -> Vec<DepositRow> {
    get_deposits_report(user_id)
}

fn get_deposits_report(user_id: i64) -> Vec<DepositRow> {
    crate::db::get_deposits_report(user_id)
}

#[tauri::command(rename_all = "snake_case")]
pub fn settle_tenant(input: SettleInput) -> Result<Vec<String>, String> {
    let tenant = get_tenant_by_id(input.tenant_id).ok_or_else(|| "Tenant not found.".to_string())?;
    let today = Local::now().format("%Y-%m-%d").to_string();
    let outstanding = get_tenant_balance(tenant.id).max(0.0);
    let damages = input.damages.max(0.0);
    let deposit = tenant.security_deposit.max(0.0);
    let total_owed = outstanding + damages;
    let deposit_applied = deposit.min(total_owed.max(0.0));
    let refund = (deposit - total_owed).max(0.0);

    let conn = open_conn().map_err(|e| e.to_string())?;
    if damages > 0.0 {
        let desc = if input.damage_desc.trim().is_empty() {
            "Damage charge: Not specified".to_string()
        } else {
            format!("Damage charge: {}", input.damage_desc.trim())
        };
        conn.execute(
            "INSERT INTO tenant_transactions
             (user_id, tenant_id, property_id, txn_date, txn_type, description, amount, affects_deposit, notes)
             VALUES (?1,?2,?3,?4,'damage_charge',?5,?6,1,?7)",
            params![input.user_id, tenant.id, tenant.property_id, today, desc, damages, input.damage_desc.trim()],
        )
        .map_err(|e| e.to_string())?;
    }
    if deposit_applied > 0.0 {
        conn.execute(
            "INSERT INTO tenant_transactions
             (user_id, tenant_id, property_id, txn_date, txn_type, description, amount, affects_deposit, notes)
             VALUES (?1,?2,?3,?4,'deposit_adjust',?5,?6,1,'Settle: deposit coverage')",
            params![
                input.user_id, tenant.id, tenant.property_id, today,
                format!("Deposit applied against dues ({})", fmt_money(deposit_applied)), deposit_applied
            ],
        )
        .map_err(|e| e.to_string())?;
    }
    if refund > 0.0 {
        conn.execute(
            "INSERT INTO tenant_transactions
             (user_id, tenant_id, property_id, txn_date, txn_type, description, amount, affects_deposit, notes)
             VALUES (?1,?2,?3,?4,'deposit_refund',?5,?6,1,'Settle: cash refund (no balance effect)')",
            params![
                input.user_id, tenant.id, tenant.property_id, today,
                format!("Deposit refunded to tenant ({})", fmt_money(refund)), refund
            ],
        )
        .map_err(|e| e.to_string())?;
    }

    let unpaid_ids: Vec<(i64, String)> = {
        let mut stmt = conn
            .prepare("SELECT id, settled_status FROM tenant_bills WHERE tenant_id=?1 AND balance_remaining > 0.001")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![tenant.id], |r| {
                Ok((
                    r.get(0)?,
                    r.get::<_, Option<String>>(1)?.unwrap_or_else(|| "unpaid".into()),
                ))
            })
            .map_err(|e| e.to_string())?
            .flatten()
            .collect();
        rows
    };
    for (bid, st) in unpaid_ids {
        if st == "closed_manual" {
            continue;
        }
        let new_st = if deposit >= total_owed { "settled_deposit" } else { "open" };
        let _ = conn.execute("UPDATE tenant_bills SET settled_status=?1 WHERE id=?2", params![new_st, bid]);
    }
    conn.execute("UPDATE tenants SET is_active=0, exit_date=?1 WHERE id=?2", params![today, tenant.id])
        .map_err(|e| e.to_string())?;
    drop(conn);

    if let Err(e) = rebuild_tenant_ledger(input.user_id, tenant.id) {
        log_error(&format!("Ledger rebuild after settle failed: {e}"));
    }
    if let Err(e) = record_tenant_exit_in_water_ledger(input.user_id, &tenant.name, &today) {
        log_error(&format!("Water ledger exit record failed: {e}"));
    }

    let (owner_name, owner_phone) = get_owner_name_phone(input.user_id);
    let year_str = &today[..4];
    let month_folder = format!("{}_Exit_{today}", &today[5..7]);
    let gen_dir = get_bill_dir(
        input.user_id,
        &tenant.property_address,
        &tenant.property_name,
        &tenant.name,
        &tenant.tenant_uid,
        year_str,
        &month_folder,
        "Final Settlement",
    );
    let payload = FinalSettlementPayload {
        owner_name,
        owner_phone,
        property_name: tenant.property_name,
        tenant_name: tenant.name,
        tenant_uid: tenant.tenant_uid,
        bill_date: today,
        prev_due: outstanding,
        damages,
        deposit,
        remarks: input.remarks.trim().to_string(),
    };
    let (cust, own) = generate_final_settlement_pdfs(&gen_dir, &payload)?;
    Ok(vec![cust.display().to_string(), own.display().to_string()])
}

// =============================================================================
// Reports & Exports
// =============================================================================
#[tauri::command(rename_all = "snake_case")]
pub fn export_monthly_summary_pdf(user_id: i64, month_str: String) -> Result<String, String> {
    let dir = get_output_root(user_id).join("Reports");
    ensure_dir(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("Monthly_Summary_{}.pdf", sanitize_fs_name(&month_str)));
    generate_monthly_summary_pdf(&path, user_id, &month_str)?;
    Ok(path.display().to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn export_tenant_statement_pdf(user_id: i64, tenant_id: i64) -> Result<String, String> {
    let t = get_tenant_by_id(tenant_id).ok_or_else(|| "Tenant not found.".to_string())?;
    let txns = fetch_tenant_ledger(tenant_id);
    let dir = get_tenant_dir(user_id, &t.property_address, &t.property_name, &t.name, &t.tenant_uid);
    ensure_dir(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("Account_Statement_{}.pdf", sanitize_fs_name(&t.name)));
    generate_tenant_statement_pdf(&path, &t.name, &t.tenant_uid, &t.property_name, &txns)?;
    Ok(path.display().to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn export_transactions_csv_cmd(user_id: i64) -> Result<String, String> {
    let dir = get_output_root(user_id).join("Reports");
    ensure_dir(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("Apex_Transactions_{}.csv", Local::now().format("%Y%m%d_%H%M%S")));
    let _count = export_transactions_csv(user_id, &path)?;
    Ok(path.display().to_string())
}
