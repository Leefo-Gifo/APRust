use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: i64,
    pub fullname: String,
    pub username: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Profile {
    pub user_id: i64,
    pub owner_name: String,
    pub phone: String,
    pub email: String,
    pub address: String,
    pub city: String,
    pub state: String,
    pub country: String,
    pub pin: String,
    pub excel_pdf_dir: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Property {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub address: String,
    pub property_type: String,
    pub bhk: Option<String>,
    pub area_sqft: Option<f64>,
    pub rate_per_sqft: Option<f64>,
    pub rent: f64,
    pub water_available: bool,
    pub water_meter_type: String, // "Common" | "Individual"
    pub electricity_available: bool,
    pub card_color: String,
    pub owner_members: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tenant {
    pub id: i64,
    pub user_id: i64,
    pub property_id: i64,
    pub tenant_uid: String,
    pub name: String,
    pub phone: String,
    pub permanent_address: String,
    pub security_deposit: f64,
    pub monthly_rent: f64,
    pub entry_date: String,
    pub exit_date: Option<String>,
    pub occupants_count: i32,
    pub is_active: bool,
    pub property_name: String,
    pub property_address: String,
    pub water_meter_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantBill {
    pub id: i64,
    pub user_id: i64,
    pub tenant_id: i64,
    pub billing_month: String,
    pub bill_date: String,
    pub base_rent: f64,
    pub elec_prev: f64,
    pub elec_pres: f64,
    pub elec_units: f64,
    pub elec_rate: f64,
    pub elec_total: f64,
    pub water_prev: f64,
    pub water_pres: f64,
    pub water_units: f64,
    pub water_rate: f64,
    pub water_total: f64,
    pub discount_total: f64,
    pub prev_due: f64,
    pub total_payable: f64,
    pub amount_paid: f64,
    pub balance_remaining: f64,
    pub payment_status: String,
    pub settled_status: String,
    pub guests_count: i32,
    pub owner_members_snapshot: i32,
    pub campus_persons_snapshot: i32,
    pub remarks: String,
    pub common_note: String,
    pub water_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantTransaction {
    pub id: i64,
    pub user_id: i64,
    pub tenant_id: i64,
    pub property_id: i64,
    pub txn_date: String,
    pub txn_type: String,
    pub description: String,
    pub amount: f64,
    pub payment_method: String,
    pub reference_no: String,
    pub linked_bill_id: Option<i64>,
    pub affects_deposit: bool,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExtraPerson {
    pub name: String,
    pub headcount: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WaterBreakdown {
    #[serde(default)]
    pub owner_family: i32,
    #[serde(default)]
    pub tenant_families: BTreeMap<String, i32>,
    #[serde(default)]
    pub extra_persons: Vec<ExtraPerson>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CampusWaterRecord {
    pub id: i64,
    pub billing_month: String,
    pub reading_date: String,
    pub prev_reading: f64,
    pub pres_reading: f64,
    pub rate_elec: f64,
    pub total_bill: f64,
    pub total_persons: i32,
    pub rate_per_person: f64,
    pub breakdown_json: String,
    pub remarks: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BillPdfPayload {
    pub bill_id: i64,
    pub owner_name: String,
    pub owner_phone: String,
    pub property_name: String,
    pub property_address: String,
    pub tenant_name: String,
    pub tenant_uid: String,
    pub occupants_count: i32,
    pub billing_month: String,
    pub bill_date: String,
    pub base_rent: f64,
    pub elec_prev: f64,
    pub elec_pres: f64,
    pub elec_rate: f64,
    pub elec_total: f64,
    pub water_prev: f64,
    pub water_pres: f64,
    pub water_rate: f64,
    pub water_total: f64,
    pub is_common_water: bool,
    pub discount_total: f64,
    pub discount_reason: String,
    pub render_discount_customer: bool,
    pub prev_due: f64,
    pub total_payable: f64,
    pub amount_paid: f64,
    pub balance_remaining: f64,
    pub remarks: String,
    pub guests_count: i32,
    pub common_note: String,
    pub water_note: String,
    pub payment_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReceiptPdfPayload {
    pub txn_id: i64,
    pub owner_name: String,
    pub owner_phone: String,
    pub property_name: String,
    pub tenant_name: String,
    pub tenant_uid: String,
    pub amount: f64,
    pub paid_date: String,
    pub payment_method: String,
    pub reference_no: String,
    pub description: String,
    pub balance_after: f64,
    pub linked_bill_id: Option<i64>,
    pub linked_bill_month: Option<String>,
    pub linked_bill_amount: f64,
    pub linked_bill_remaining: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FinalSettlementPayload {
    pub owner_name: String,
    pub owner_phone: String,
    pub property_name: String,
    pub tenant_name: String,
    pub tenant_uid: String,
    pub bill_date: String,
    pub prev_due: f64,
    pub damages: f64,
    pub deposit: f64,
    pub remarks: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnpaidBillSummary {
    pub bill_id: i64,
    pub tenant_name: String,
    pub property_name: String,
    pub billing_month: String,
    pub balance_remaining: f64,
    pub bill_date: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardMetrics {
    pub total_billed: f64,
    pub total_collected: f64,
    pub total_outstanding: f64,
    pub advance_credit: f64,
    #[serde(default)]
    pub held_reserve_total: f64,
    pub deposits_held: f64,
    pub unpaid_count: i64,
    pub active_tenants: i64,
    pub property_count: i64,
    pub months: Vec<String>,
    pub billed_series: Vec<f64>,
    pub collected_series: Vec<f64>,
    pub unpaid_bills: Vec<UnpaidBillSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabGates {
    pub has_profile: bool,
    pub has_props: bool,
    pub has_common_water: bool,
    pub has_active_tenants: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepositRow {
    pub tenant_name: String,
    pub property_name: String,
    pub deposit_held: f64,
    pub adjusted: f64,
    pub net_held: f64,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaterPartyRow {
    pub name: String,
    pub family: i32,
    pub guests: i32,
}

pub const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

pub const PAYMENT_METHODS: [&str; 6] = [
    "Cash",
    "UPI",
    "Bank Transfer",
    "Cheque",
    "Card",
    "Other",
];
