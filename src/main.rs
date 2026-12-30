#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod config;
mod csv_export;
mod db;
mod excel;
mod fs_paths;
mod models;
mod pdf;
mod reconcile;

use crate::config::{
    auto_backup_database, get_apex_root, legacy_data_folder, load_data_folder, log_info,
    save_data_folder, APP_NAME, APP_VERSION,
};
use crate::db::init_database;

fn main() {
    log_info(&format!("=== {APP_NAME} v{APP_VERSION} (Tauri v2 + Rust) starting ==="));

    // Legacy Desktop/APEX auto-detection (exact parity with Python startup)
    if load_data_folder().is_none() {
        let legacy = legacy_data_folder();
        if legacy.is_dir() && legacy.join("users.db").exists() {
            save_data_folder(&legacy);
        }
    }

    if load_data_folder().is_some() {
        if let Err(e) = init_database() {
            eprintln!("Database init warning: {e}");
        }
        auto_backup_database();
        println!("Repository Root: {}", get_apex_root().display());
    }

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            // Bootstrap & Data Folder
            commands::app_status,
            commands::pick_folder,
            commands::set_data_folder,
            commands::copy_data_folder_cmd,
            commands::reset_app_data_cmd,
            commands::open_path_cmd,
            commands::reveal_in_folder_cmd,
            commands::list_generated_files,
            // Auth
            commands::auth_login,
            commands::auth_signup,
            // Dashboard & Gates
            commands::get_dashboard,
            commands::get_gates,
            // Owner Profile
            commands::get_owner_profile,
            commands::save_owner_profile,
            commands::delete_owner_profile,
            // Properties
            commands::list_properties_cmd,
            commands::save_property_cmd,
            commands::delete_property_cmd,
            // Tenants
            commands::list_tenants_cmd,
            commands::save_tenant_cmd,
            commands::toggle_tenant_active_cmd,
            commands::delete_tenant_cmd,
            // Shared Campus Water
            commands::get_water_context,
            commands::save_water_record,
            // Billing Terminal
            commands::get_billing_context,
            commands::generate_bill,
            // Records & Ledger
            commands::get_tenant_records,
            commands::get_bill_detail,
            commands::get_txn_detail,
            commands::record_payment,
            commands::edit_payment,
            commands::delete_payment,
            commands::record_credit_refund,
            commands::edit_credit_refund,
            commands::delete_credit_refund,
            commands::apply_held_reserve,
            commands::refund_held_reserve,
            commands::delete_held_txn,
            commands::edit_bill,
            commands::delete_bill,
            commands::mark_bill_closed,
            commands::record_adjustment,
            commands::get_deposits_cmd,
            commands::settle_tenant,
            // Reports & Exports
            commands::export_monthly_summary_pdf,
            commands::export_tenant_statement_pdf,
            commands::export_transactions_csv_cmd,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Apex Ledger Pro");
}
