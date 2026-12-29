use crate::config::{fmt_date_dmy, fmt_pdf_money, round2, APP_VERSION};
use crate::db::open_conn;
use crate::fs_paths::ensure_dir;
use crate::models::{
    BillPdfPayload, FinalSettlementPayload, ReceiptPdfPayload, TenantTransaction,
};
use chrono::Local;
use printpdf::path::{PaintMode, WindingOrder};
use printpdf::*;
use rusqlite::params;
use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};

// ISO A4 portrait dimensions (mm)
const PAGE_W: f32 = 210.0;
const PAGE_H: f32 = 297.0;
const MARGIN_X: f32 = 14.0;
const CONTENT_W: f32 = PAGE_W - MARGIN_X * 2.0; // 182.0 mm

// Glass Pill + Midnight Slate palette
const C_CANVAS: (f32, f32, f32) = (0.965, 0.973, 0.988);       // #F6F8FC cool airy paper
const C_WHITE: (f32, f32, f32) = (1.0, 1.0, 1.0);              // #FFFFFF floating card
const C_SHADOW_1: (f32, f32, f32) = (0.922, 0.937, 0.965);     // soft outer diffused halo
const C_SHADOW_2: (f32, f32, f32) = (0.890, 0.910, 0.945);     // inner subtle drop shadow
const C_INK: (f32, f32, f32) = (0.094, 0.118, 0.165);          // #181E2A deep slate
const C_INK_SOFT: (f32, f32, f32) = (0.278, 0.325, 0.408);     // #475368 body slate
const C_MUTED: (f32, f32, f32) = (0.525, 0.569, 0.643);        // #8691A4 micro label
const C_LINE: (f32, f32, f32) = (0.898, 0.918, 0.949);         // #E5EAF2 hairline
const C_ROW_ALT: (f32, f32, f32) = (0.976, 0.984, 0.996);      // #F9FBFE subtle zebra

const C_SLATE: (f32, f32, f32) = (0.200, 0.255, 0.333);        // #334155 Midnight Slate primary
const C_SLATE_SOFT: (f32, f32, f32) = (0.945, 0.961, 0.976);   // #F1F5F9 soft slate pill
const C_SLATE_BORDER: (f32, f32, f32) = (0.796, 0.835, 0.882); // #CBD5E1 soft rim

// Semantic pastel accents
const C_GREEN_TXT: (f32, f32, f32) = (0.020, 0.588, 0.412);    // #059669
const C_GREEN_BG: (f32, f32, f32) = (0.925, 0.992, 0.961);     // #ECFDF5
const C_GREEN_BD: (f32, f32, f32) = (0.655, 0.953, 0.816);     // #A7F3D0
const C_AMBER_TXT: (f32, f32, f32) = (0.851, 0.467, 0.024);    // #D97706
const C_AMBER_BG: (f32, f32, f32) = (1.000, 0.984, 0.922);     // #FFFBEB
const C_AMBER_BD: (f32, f32, f32) = (0.992, 0.902, 0.541);     // #FDE68A
const C_ROSE_TXT: (f32, f32, f32) = (0.882, 0.114, 0.282);     // #E11D48
const C_ROSE_BG: (f32, f32, f32) = (1.000, 0.945, 0.949);      // #FFF1F2
const C_ROSE_BD: (f32, f32, f32) = (0.996, 0.804, 0.827);      // #FECDD3
const C_SKY_DOT: (f32, f32, f32) = (0.055, 0.647, 0.914);      // #0EA5E9

fn rgb(c: (f32, f32, f32)) -> Color {
    Color::Rgb(Rgb::new(c.0, c.1, c.2, None))
}

fn rounded_rect_pts(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<(Point, bool)> {
    let r = r.min(w * 0.5).min(h * 0.5);
    let mut pts = Vec::with_capacity(28);
    let steps = 6;
    let corners = [
        (x + w - r, y + r, -90.0_f32, 0.0_f32),
        (x + w - r, y + h - r, 0.0, 90.0),
        (x + r, y + h - r, 90.0, 180.0),
        (x + r, y + r, 180.0, 270.0),
    ];
    for (cx, cy, start_deg, end_deg) in corners {
        for i in 0..=steps {
            let a = (start_deg + (end_deg - start_deg) * (i as f32 / steps as f32)).to_radians();
            pts.push((Point::new(Mm(cx + r * a.cos()), Mm(cy + r * a.sin())), false));
        }
    }
    pts
}

fn fill_round_rect(layer: &PdfLayerReference, x: f32, y: f32, w: f32, h: f32, r: f32, color: (f32, f32, f32)) {
    layer.set_fill_color(rgb(color));
    layer.add_polygon(Polygon {
        rings: vec![rounded_rect_pts(x, y, w, h, r)],
        mode: PaintMode::Fill,
        winding_order: WindingOrder::NonZero,
    });
}

fn fill_stroke_round_rect(
    layer: &PdfLayerReference,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    fill: (f32, f32, f32),
    stroke: (f32, f32, f32),
    thickness: f32,
) {
    fill_round_rect(layer, x, y, w, h, r, fill);
    layer.set_outline_color(rgb(stroke));
    layer.set_outline_thickness(thickness);
    layer.add_polygon(Polygon {
        rings: vec![rounded_rect_pts(x, y, w, h, r)],
        mode: PaintMode::Stroke,
        winding_order: WindingOrder::NonZero,
    });
}

/// Renders an airy Glass Pill floating card with two soft diffused shadow layers.
fn draw_glass_card(layer: &PdfLayerReference, x: f32, y: f32, w: f32, h: f32, r: f32) {
    fill_round_rect(layer, x - 0.6, y - 1.5, w + 1.2, h + 1.2, r + 0.5, C_SHADOW_1);
    fill_round_rect(layer, x, y - 0.8, w, h, r, C_SHADOW_2);
    fill_stroke_round_rect(layer, x, y, w, h, r, C_WHITE, C_LINE, 0.35);
}

fn fill_rect(layer: &PdfLayerReference, x: f32, y: f32, w: f32, h: f32, color: (f32, f32, f32)) {
    layer.set_fill_color(rgb(color));
    layer.add_polygon(Polygon {
        rings: vec![vec![
            (Point::new(Mm(x), Mm(y)), false),
            (Point::new(Mm(x + w), Mm(y)), false),
            (Point::new(Mm(x + w), Mm(y + h)), false),
            (Point::new(Mm(x), Mm(y + h)), false),
        ]],
        mode: PaintMode::Fill,
        winding_order: WindingOrder::NonZero,
    });
}

fn paint_page_canvas(layer: &PdfLayerReference) {
    fill_rect(layer, 0.0, 0.0, PAGE_W, PAGE_H, C_CANVAS);
}

fn hline(layer: &PdfLayerReference, x1: f32, x2: f32, y: f32, color: (f32, f32, f32), thickness: f32) {
    layer.set_outline_color(rgb(color));
    layer.set_outline_thickness(thickness);
    layer.add_line(Line {
        points: vec![
            (Point::new(Mm(x1), Mm(y)), false),
            (Point::new(Mm(x2), Mm(y)), false),
        ],
        is_closed: false,
    });
}

fn fill_dot(layer: &PdfLayerReference, cx: f32, cy: f32, r: f32, color: (f32, f32, f32)) {
    layer.set_fill_color(rgb(color));
    let mut pts = Vec::with_capacity(14);
    for i in 0..14 {
        let a = (i as f32 / 14.0) * std::f32::consts::TAU;
        pts.push((Point::new(Mm(cx + r * a.cos()), Mm(cy + r * a.sin())), false));
    }
    layer.add_polygon(Polygon {
        rings: vec![pts],
        mode: PaintMode::Fill,
        winding_order: WindingOrder::NonZero,
    });
}

fn draw_text(
    layer: &PdfLayerReference,
    text: &str,
    size: f32,
    x: f32,
    y: f32,
    font: &IndirectFontRef,
    color: (f32, f32, f32),
) {
    layer.set_fill_color(rgb(color));
    layer.use_text(sanitize_ascii_pdf(text), size, Mm(x), Mm(y), font);
}

/// Accurate per-character Helvetica / Helvetica-Bold width estimator (in mm).
/// Prevents text overlaps and misaligned right-aligned columns/pills.
fn measure_text_mm(text: &str, font_size_pt: f32, bold: bool) -> f32 {
    let clean = sanitize_ascii_pdf(text);
    let bold_mul = if bold { 1.07 } else { 1.0 };
    let em_units: f32 = clean
        .chars()
        .map(|c| match c {
            'i' | 'l' | 'I' | '!' | '.' | ',' | ':' | ';' | '|' | '\'' => 0.27,
            'j' | 't' | 'f' | 'r' | '(' | ')' | '[' | ']' | '-' => 0.34,
            ' ' => 0.28,
            's' | 'c' | 'z' | 'a' | 'e' | 'k' | 'v' | 'x' | 'y' => 0.51,
            'm' | 'w' => 0.80,
            'M' | 'W' => 0.88,
            'A'..='Z' => 0.69,
            '0'..='9' => 0.57,
            _ => 0.56,
        })
        .sum();
    em_units * bold_mul * font_size_pt * 0.352778
}

fn truncate_to_mm(text: &str, font_size_pt: f32, max_mm: f32, bold: bool) -> String {
    let clean = sanitize_ascii_pdf(text);
    if measure_text_mm(&clean, font_size_pt, bold) <= max_mm {
        return clean;
    }
    let mut out = String::new();
    for ch in clean.chars() {
        let mut next = out.clone();
        next.push(ch);
        if measure_text_mm(&format!("{next}..."), font_size_pt, bold) > max_mm {
            break;
        }
        out = next;
    }
    if out.is_empty() { "...".into() } else { format!("{out}...") }
}

fn draw_text_right(
    layer: &PdfLayerReference,
    text: &str,
    size: f32,
    right_x: f32,
    y: f32,
    font: &IndirectFontRef,
    color: (f32, f32, f32),
) {
    let clean = sanitize_ascii_pdf(text);
    let est_w = measure_text_mm(&clean, size, true);
    draw_text(layer, &clean, size, (right_x - est_w).max(MARGIN_X), y, font, color);
}

fn draw_text_right_sized(
    layer: &PdfLayerReference,
    text: &str,
    size: f32,
    right_x: f32,
    y: f32,
    font: &IndirectFontRef,
    bold: bool,
    color: (f32, f32, f32),
) {
    let clean = sanitize_ascii_pdf(text);
    let est_w = measure_text_mm(&clean, size, bold);
    draw_text(layer, &clean, size, (right_x - est_w).max(MARGIN_X), y, font, color);
}

fn draw_pill(
    layer: &PdfLayerReference,
    font: &IndirectFontRef,
    right_x: f32,
    y_center: f32,
    label: &str,
    font_size: f32,
    fg: (f32, f32, f32),
    bg: (f32, f32, f32),
    border: (f32, f32, f32),
) -> f32 {
    let clean = sanitize_ascii_pdf(label);
    let est_w = measure_text_mm(&clean, font_size, true);
    let w = est_w + 7.2;
    let h = 5.8;
    let x = right_x - w;
    fill_stroke_round_rect(layer, x, y_center - h * 0.5, w, h, h * 0.5, bg, border, 0.35);
    let text_x = x + (w - est_w) * 0.5;
    draw_text(layer, &clean, font_size, text_x, y_center - font_size * 0.12, font, fg);
    w
}

fn sanitize_ascii_pdf(s: &str) -> String {
    s.replace('₹', "Rs.")
        .replace('—', "-")
        .replace('–', "-")
        .replace('·', "|")
        .replace('×', "x")
        .replace('÷', "/")
        .replace('→', "->")
        .replace('•', "*")
        .chars()
        .map(|c| if c.is_ascii() { c } else { '?' })
        .collect()
}

fn wrap_text_mm(s: &str, font_size_pt: f32, max_mm: f32, bold: bool) -> Vec<String> {
    let mut lines = Vec::new();
    for para in s.split('\n') {
        let mut cur = String::new();
        for word in para.split_whitespace() {
            let candidate = if cur.is_empty() {
                word.to_string()
            } else {
                format!("{cur} {word}")
            };
            if cur.is_empty() || measure_text_mm(&candidate, font_size_pt, bold) <= max_mm {
                cur = candidate;
            } else {
                lines.push(cur);
                cur = word.to_string();
            }
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn draw_glass_header(
    layer: &PdfLayerReference,
    bold: &IndirectFontRef,
    regular: &IndirectFontRef,
    doc_title: &str,
    ref_code: &str,
    badge: Option<(&str, (f32, f32, f32), (f32, f32, f32), (f32, f32, f32))>,
) -> f32 {
    paint_page_canvas(layer);

    let card_h = 27.0;
    let card_y = PAGE_H - 13.0 - card_h;
    draw_glass_card(layer, MARGIN_X, card_y, CONTENT_W, card_h, 5.8);

    // Midnight Slate rounded brand mark
    fill_round_rect(layer, MARGIN_X + 6.0, card_y + 8.0, 11.0, 11.0, 3.2, C_SLATE);
    draw_text(layer, "A", 13.5, MARGIN_X + 9.4, card_y + 11.4, bold, C_WHITE);
    let apex_part = "Apex Ledger ";
    draw_text(layer, apex_part, 12.6, MARGIN_X + 20.5, card_y + 14.2, bold, C_INK);
    let apex_w = measure_text_mm(apex_part, 12.6, true);
    draw_text(layer, "Pro", 12.6, MARGIN_X + 20.5 + apex_w, card_y + 14.2, bold, C_SLATE);
    draw_text(
        layer,
        &format!("Property Accounts | v{APP_VERSION}"),
        7.6,
        MARGIN_X + 20.5,
        card_y + 9.0,
        regular,
        C_MUTED,
    );

    // Right side stacked cleanly in 3 non-overlapping rows: ref pill / title / status badge
    let rx = PAGE_W - MARGIN_X - 6.0;
    if !ref_code.is_empty() {
        draw_pill(layer, regular, rx, card_y + 20.6, ref_code, 6.8, C_INK_SOFT, C_SLATE_SOFT, C_LINE);
    }
    if let Some((lbl, fg, bg, bd)) = badge {
        draw_text_right_sized(layer, doc_title, 12.0, rx, card_y + 11.8, bold, true, C_INK);
        draw_pill(layer, bold, rx, card_y + 5.6, lbl, 6.6, fg, bg, bd);
    } else {
        draw_text_right_sized(layer, doc_title, 12.8, rx, card_y + 9.8, bold, true, C_INK);
    }

    card_y - 7.0
}

fn draw_glass_party_cards(
    layer: &PdfLayerReference,
    bold: &IndirectFontRef,
    regular: &IndirectFontRef,
    y_top: f32,
    left_title: &str,
    left_lines: &[String],
    right_title: &str,
    right_lines: &[String],
) -> f32 {
    let gap = 6.0;
    let cw = (CONTENT_W - gap) * 0.5;
    let inner_w = cw - 11.0;

    let expand = |raw: &[String]| -> Vec<(String, bool)> {
        let mut out = Vec::new();
        for (idx, line) in raw.iter().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let is_first = idx == 0;
            let sz = if is_first { 9.5 } else { 8.0 };
            for wl in wrap_text_mm(line, sz, inner_w, is_first) {
                out.push((wl, is_first));
            }
        }
        out
    };

    let l_exp = expand(left_lines);
    let r_exp = expand(right_lines);
    let max_lines = l_exp.len().max(r_exp.len()).max(2);
    let ch = 13.5 + (max_lines as f32) * 4.8;
    let y_bot = y_top - ch;

    for (x, title, lines) in [
        (MARGIN_X, left_title, &l_exp),
        (MARGIN_X + cw + gap, right_title, &r_exp),
    ] {
        draw_glass_card(layer, x, y_bot, cw, ch, 5.2);
        draw_text(layer, title, 6.8, x + 5.5, y_top - 5.6, bold, C_SLATE);
        let mut ly = y_top - 11.2;
        for (txt, is_first) in lines {
            let f = if *is_first { bold } else { regular };
            let col = if *is_first { C_INK } else { C_INK_SOFT };
            let sz = if *is_first { 9.5 } else { 8.0 };
            draw_text(layer, txt, sz, x + 5.5, ly, f, col);
            ly -= 4.8;
        }
    }
    y_bot - 6.5
}

/// Renders individual floating pill chips for document metadata, wrapping onto a second row cleanly.
fn draw_meta_pills(
    layer: &PdfLayerReference,
    bold: &IndirectFontRef,
    regular: &IndirectFontRef,
    y_top: f32,
    pairs: &[(&str, String)],
) -> f32 {
    let h = 8.4;
    let gap_x = 3.2;
    let gap_y = 2.6;
    let mut x = MARGIN_X;
    let mut y = y_top;
    for (k, v) in pairs {
        let txt_k = format!("{k}: ");
        let kw = measure_text_mm(&txt_k, 7.1, false);
        let v_clean = truncate_to_mm(v, 7.2, CONTENT_W - kw - 12.0, true);
        let vw = measure_text_mm(&v_clean, 7.2, true);
        let pw = (kw + vw + 9.2).min(CONTENT_W);
        if x > MARGIN_X && x + pw > PAGE_W - MARGIN_X + 0.5 {
            x = MARGIN_X;
            y -= h + gap_y;
        }
        fill_round_rect(layer, x, y - h - 0.6, pw, h, h * 0.5, C_SHADOW_1);
        fill_stroke_round_rect(layer, x, y - h, pw, h, h * 0.5, C_WHITE, C_LINE, 0.35);
        draw_text(layer, &txt_k, 7.1, x + 4.6, y - 5.2, regular, C_MUTED);
        draw_text(layer, &v_clean, 7.2, x + 4.6 + kw, y - 5.2, bold, C_INK);
        x += pw + gap_x;
    }
    y - h - 6.5
}

fn draw_dark_total_pill_card(
    layer: &PdfLayerReference,
    bold: &IndirectFontRef,
    regular: &IndirectFontRef,
    x: f32,
    y_top: f32,
    w: f32,
    h: f32,
    label: &str,
    amount: &str,
    sub: Option<&str>,
    paid_row: Option<(f64, f64)>,
) {
    let min_h = if paid_row.is_some() { 34.0 } else if sub.is_some() { 24.0 } else { 20.5 };
    let hh = h.max(min_h);
    fill_round_rect(layer, x - 0.8, y_top - hh - 1.8, w + 1.6, hh + 1.4, 6.2, C_SHADOW_2);
    fill_round_rect(layer, x, y_top - hh, w, hh, 5.6, C_SLATE);
    draw_text(layer, label, 7.0, x + 6.0, y_top - 5.8, bold, (0.80, 0.84, 0.89));
    draw_text_right_sized(layer, amount, 14.5, x + w - 6.0, y_top - 13.6, bold, true, C_WHITE);
    if let Some(s) = sub {
        draw_text_right_sized(layer, s, 7.3, x + w - 6.0, y_top - 19.6, regular, false, (0.65, 0.95, 0.82));
    }
    if let Some((paid, bal)) = paid_row {
        hline(layer, x + 5.5, x + w - 5.5, y_top - 18.8, (0.39, 0.46, 0.55), 0.35);
        draw_text(layer, "Received", 7.8, x + 6.0, y_top - 24.0, regular, (0.65, 0.95, 0.82));
        draw_text_right_sized(layer, &fmt_pdf_money(paid), 8.2, x + w - 6.0, y_top - 24.0, bold, true, (0.65, 0.95, 0.82));
        draw_text(layer, "Balance Due", 7.8, x + 6.0, y_top - 29.6, bold, C_WHITE);
        draw_text_right_sized(layer, &fmt_pdf_money(bal), 8.2, x + w - 6.0, y_top - 29.6, bold, true, C_WHITE);
    }
}

fn draw_footer(layer: &PdfLayerReference, regular: &IndirectFontRef, label: &str) {
    let y = 12.5;
    hline(layer, MARGIN_X, PAGE_W - MARGIN_X, y + 5.2, C_SLATE_BORDER, 0.4);
    let ts = Local::now().format("%d/%m/%Y | %H:%M");
    draw_text(layer, "Thank you for your timely payment.", 7.5, MARGIN_X, y, regular, C_SLATE);
    let right_txt = if label.is_empty() {
        format!("Apex Ledger Pro v{APP_VERSION}  |  Generated {ts}")
    } else {
        format!("{label}  |  Apex Ledger Pro v{APP_VERSION}  |  Generated {ts}")
    };
    draw_text_right_sized(layer, &right_txt, 7.2, PAGE_W - MARGIN_X, y, regular, false, C_MUTED);
}

fn save_doc(doc: PdfDocumentReference, path: &Path) -> Result<(), String> {
    if let Some(p) = path.parent() {
        ensure_dir(p).map_err(|e| e.to_string())?;
    }
    let f = File::create(path).map_err(|e| e.to_string())?;
    let mut writer = BufWriter::new(f);
    doc.save(&mut writer).map_err(|e| e.to_string())
}

pub fn generate_bill_pdfs(
    target_dir: &Path,
    data: &BillPdfPayload,
    is_paid: bool,
) -> Result<(PathBuf, PathBuf), String> {
    ensure_dir(target_dir).map_err(|e| e.to_string())?;
    let prefix = if is_paid { "Paid_Bill" } else { "Bill" };
    let cust_path = target_dir.join(format!("{prefix}_Customer_Copy.pdf"));
    let own_path = target_dir.join(format!("{prefix}_Owner_Audit.pdf"));

    let elec_units = (data.elec_pres - data.elec_prev).max(0.0);
    let elec_sub = format!(
        "Meter: {:.0} -> {:.0} ({:.1} u x Rs.{:.2})",
        data.elec_prev, data.elec_pres, elec_units, data.elec_rate
    );
    let badge = if is_paid {
        Some(("PAID IN FULL", C_GREEN_TXT, C_GREEN_BG, C_GREEN_BD))
    } else if data.amount_paid > 0.009 {
        Some(("PARTIAL DUE", C_AMBER_TXT, C_AMBER_BG, C_AMBER_BD))
    } else {
        Some(("PAYMENT DUE", C_ROSE_TXT, C_ROSE_BG, C_ROSE_BD))
    };

    // ---- CUSTOMER COPY ----
    {
        let (doc, p1, l1) = PdfDocument::new("Rent Invoice", Mm(PAGE_W), Mm(PAGE_H), "Layer 1");
        let regular = doc.add_builtin_font(BuiltinFont::Helvetica).map_err(|e| e.to_string())?;
        let bold = doc.add_builtin_font(BuiltinFont::HelveticaBold).map_err(|e| e.to_string())?;
        let layer = doc.get_page(p1).get_layer(l1);

        let mut y = draw_glass_header(&layer, &bold, &regular, "RENT INVOICE", &format!("INV-{:05}", data.bill_id), badge);
        y = draw_glass_party_cards(
            &layer, &bold, &regular, y,
            "FROM (PROPERTY OWNER)", &[data.owner_name.clone(), data.property_name.clone()],
            "BILLED TO (TENANT)", &[data.tenant_name.clone(), format!("ID: {}", data.tenant_uid)],
        );
        let mut meta = vec![
            ("Date", fmt_date_dmy(&data.bill_date)),
            ("Cycle", data.billing_month.clone()),
            ("Unit", data.property_name.clone()),
        ];
        if is_paid {
            if let Some(pd) = &data.payment_date {
                if !pd.is_empty() { meta.push(("Paid", fmt_date_dmy(pd))); }
            }
        }
        y = draw_meta_pills(&layer, &bold, &regular, y, &meta);

        let mut items: Vec<(String, String, Option<String>, (f32, f32, f32))> = vec![
            ("Base Rent".into(), fmt_pdf_money(data.base_rent), None, C_SLATE),
            ("Electricity".into(), fmt_pdf_money(data.elec_total), Some(elec_sub.clone()), C_AMBER_TXT),
            ("Water".into(), fmt_pdf_money(data.water_total), None, C_SKY_DOT),
        ];
        if data.prev_due.abs() > 0.001 {
            let lbl = if data.prev_due > 0.0 { "Previous Balance" } else { "Advance Credit" };
            let dot = if data.prev_due > 0.0 { C_ROSE_TXT } else { C_GREEN_TXT };
            items.push((lbl.into(), fmt_pdf_money(data.prev_due), None, dot));
        }
        if data.discount_total > 0.0 && data.render_discount_customer {
            items.push(("Discount".into(), format!("-{}", fmt_pdf_money(data.discount_total)), None, C_GREEN_TXT));
        }

        let hdr_h = 9.0;
        let body_h: f32 = items.iter().map(|it| if it.2.is_some() { 13.5 } else { 10.0 }).sum();
        let tbl_h = hdr_h + body_h + 2.0;
        let tbl_bot = y - tbl_h;
        draw_glass_card(&layer, MARGIN_X, tbl_bot, CONTENT_W, tbl_h, 5.4);

        fill_round_rect(&layer, MARGIN_X + 1.5, y - hdr_h, CONTENT_W - 3.0, hdr_h - 1.0, 3.8, C_SLATE_SOFT);
        draw_text(&layer, "CHARGE DESCRIPTION", 7.4, MARGIN_X + 9.0, y - 5.6, &bold, C_SLATE);
        draw_text_right(&layer, "AMOUNT (RS.)", 7.4, PAGE_W - MARGIN_X - 6.0, y - 5.6, &bold, C_SLATE);
        let mut ry = y - hdr_h;

        for (i, (label, amt, sub, dot)) in items.iter().enumerate() {
            let rh = if sub.is_some() { 13.5 } else { 10.0 };
            if i % 2 == 1 {
                fill_rect(&layer, MARGIN_X + 1.5, ry - rh, CONTENT_W - 3.0, rh, C_ROW_ALT);
            }
            fill_dot(&layer, MARGIN_X + 5.5, ry - 5.2, 1.35, *dot);
            draw_text(&layer, label, 9.6, MARGIN_X + 9.5, ry - 5.9, &bold, C_INK);
            if let Some(s) = sub {
                draw_text(&layer, s, 7.6, MARGIN_X + 9.5, ry - 10.2, &regular, C_MUTED);
            }
            draw_text_right(&layer, amt, 9.6, PAGE_W - MARGIN_X - 6.0, ry - 5.9, &bold, C_INK);
            if i + 1 < items.len() {
                hline(&layer, MARGIN_X + 4.0, PAGE_W - MARGIN_X - 4.0, ry - rh, C_LINE, 0.3);
            }
            ry -= rh;
        }
        y = tbl_bot - 8.0;

        let box_w = 84.0;
        let box_h = if is_paid { 24.5 } else { 21.0 };
        let bx = PAGE_W - MARGIN_X - box_w;
        draw_dark_total_pill_card(
            &layer, &bold, &regular, bx, y, box_w, box_h,
            "TOTAL PAYABLE",
            &fmt_pdf_money(data.total_payable),
            if is_paid { Some("Settled in full") } else { None },
            None,
        );
        if data.discount_total > 0.0 && data.render_discount_customer && !data.discount_reason.trim().is_empty() {
            let lw = CONTENT_W - box_w - 6.0;
            let dlines = wrap_text_mm(data.discount_reason.trim(), 8.0, lw - 11.0, false);
            let show_n = dlines.len().min(3);
            let lh = box_h.max(12.0 + (show_n as f32) * 4.3);
            fill_stroke_round_rect(&layer, MARGIN_X, y - lh, lw, lh, 5.2, C_GREEN_BG, C_GREEN_BD, 0.45);
            draw_text(&layer, "DISCOUNT APPLIED", 7.0, MARGIN_X + 5.5, y - 6.4, &bold, C_GREEN_TXT);
            for (li, ln) in dlines.iter().take(3).enumerate() {
                draw_text(&layer, ln, 8.0, MARGIN_X + 5.5, y - 11.4 - (li as f32) * 4.2, &regular, C_INK_SOFT);
            }
        }

        draw_footer(&layer, &regular, "Customer Copy");
        save_doc(doc, &cust_path)?;
    }

    // ---- OWNER AUDIT COPY ----
    {
        let (doc, p1, l1) = PdfDocument::new("Owner Audit Invoice", Mm(PAGE_W), Mm(PAGE_H), "Layer 1");
        let regular = doc.add_builtin_font(BuiltinFont::Helvetica).map_err(|e| e.to_string())?;
        let bold = doc.add_builtin_font(BuiltinFont::HelveticaBold).map_err(|e| e.to_string())?;
        let layer = doc.get_page(p1).get_layer(l1);

        let mut y = draw_glass_header(&layer, &bold, &regular, "OWNER AUDIT COPY", &format!("INV-{:05}", data.bill_id), badge);
        y = draw_glass_party_cards(
            &layer, &bold, &regular, y,
            "OWNER & PROPERTY",
            &[data.owner_name.clone(), format!("Phone: {}", data.owner_phone), format!("{} - {}", data.property_name, data.property_address)],
            "TENANT & OCCUPANCY",
            &[data.tenant_name.clone(), format!("UID: {}", data.tenant_uid), format!("{} occupants + {} guest(s)", data.occupants_count, data.guests_count)],
        );
        let mut meta = vec![
            ("Date", fmt_date_dmy(&data.bill_date)),
            ("Cycle", data.billing_month.clone()),
            ("Status", if is_paid { "Paid".into() } else { "Open".into() }),
        ];
        if is_paid {
            if let Some(pd) = &data.payment_date {
                if !pd.is_empty() { meta.push(("Paid", fmt_date_dmy(pd))); }
            }
        }
        y = draw_meta_pills(&layer, &bold, &regular, y, &meta);

        let water_basis = if data.is_common_water {
            if data.guests_count > 0 {
                format!("Shared pump | {} flat + {} guest(s)", data.occupants_count, data.guests_count)
            } else {
                format!("Shared pump | {} persons in flat", data.occupants_count)
            }
        } else {
            format!("Meter: {:.0} -> {:.0}", data.water_prev, data.water_pres)
        };
        let mut own_items = vec![
            ("Base Rent".to_string(), fmt_pdf_money(data.base_rent), fmt_pdf_money(data.base_rent), "Contract rate".to_string(), C_SLATE),
            ("Electricity".to_string(), format!("Rs.{:.2}", data.elec_rate), fmt_pdf_money(data.elec_total), elec_sub, C_AMBER_TXT),
            ("Water".to_string(), fmt_pdf_money(data.water_rate), fmt_pdf_money(data.water_total), water_basis, C_SKY_DOT),
        ];
        if data.prev_due.abs() > 0.001 {
            let lbl = if data.prev_due > 0.0 { "Previous Balance" } else { "Advance Credit" };
            own_items.push((lbl.into(), "-".into(), fmt_pdf_money(data.prev_due), "Carried forward".into(), C_ROSE_TXT));
        }
        if data.discount_total > 0.0 {
            own_items.push(("Discount".into(), "-".into(), format!("-{}", fmt_pdf_money(data.discount_total)), String::new(), C_GREEN_TXT));
        }

        let hdr_h = 9.0;
        let body_h: f32 = own_items.iter().map(|it| if it.3.is_empty() { 10.0 } else { 13.5 }).sum();
        let tbl_h = hdr_h + body_h + 2.0;
        let tbl_bot = y - tbl_h;
        draw_glass_card(&layer, MARGIN_X, tbl_bot, CONTENT_W, tbl_h, 5.4);

        fill_round_rect(&layer, MARGIN_X + 1.5, y - hdr_h, CONTENT_W - 3.0, hdr_h - 1.0, 3.8, C_SLATE_SOFT);
        draw_text(&layer, "ITEM & METER BASIS", 7.4, MARGIN_X + 9.0, y - 5.6, &bold, C_SLATE);
        draw_text_right(&layer, "RATE", 7.4, PAGE_W - MARGIN_X - 42.0, y - 5.6, &bold, C_SLATE);
        draw_text_right(&layer, "AMOUNT (RS.)", 7.4, PAGE_W - MARGIN_X - 6.0, y - 5.6, &bold, C_SLATE);
        let mut ry = y - hdr_h;

        for (i, (label, rate, amt, sub, dot)) in own_items.iter().enumerate() {
            let rh = if sub.is_empty() { 10.0 } else { 13.5 };
            if i % 2 == 1 {
                fill_rect(&layer, MARGIN_X + 1.5, ry - rh, CONTENT_W - 3.0, rh, C_ROW_ALT);
            }
            fill_dot(&layer, MARGIN_X + 5.5, ry - 5.2, 1.35, *dot);
            draw_text(&layer, label, 9.5, MARGIN_X + 9.5, ry - 5.9, &bold, C_INK);
            if !sub.is_empty() {
                draw_text(&layer, sub, 7.6, MARGIN_X + 9.5, ry - 10.2, &regular, C_MUTED);
            }
            draw_text_right_sized(&layer, rate, 8.4, PAGE_W - MARGIN_X - 42.0, ry - 5.9, &regular, false, C_INK_SOFT);
            draw_text_right(&layer, amt, 9.5, PAGE_W - MARGIN_X - 6.0, ry - 5.9, &bold, C_INK);
            if i + 1 < own_items.len() {
                hline(&layer, MARGIN_X + 4.0, PAGE_W - MARGIN_X - 4.0, ry - rh, C_LINE, 0.3);
            }
            ry -= rh;
        }
        y = tbl_bot - 7.0;

        let mut note_lines: Vec<(&str, String)> = Vec::new();
        if !data.common_note.trim().is_empty() { note_lines.push(("Rent & Electricity", data.common_note.trim().to_string())); }
        if !data.water_note.trim().is_empty() { note_lines.push(("Water", data.water_note.trim().to_string())); }
        if !data.discount_reason.trim().is_empty() { note_lines.push(("Discount Reason", data.discount_reason.trim().to_string())); }
        if !note_lines.is_empty() {
            let mut box_h = 9.5;
            let wrapped: Vec<(&str, Vec<String>)> = note_lines
                .iter()
                .map(|(k, v)| {
                    let w = wrap_text_mm(v, 8.0, CONTENT_W - 48.0, false);
                    box_h += (w.len() as f32) * 4.4 + 2.2;
                    (*k, w)
                })
                .collect();
            fill_stroke_round_rect(&layer, MARGIN_X, y - box_h, CONTENT_W, box_h, 4.8, C_AMBER_BG, C_AMBER_BD, 0.45);
            fill_round_rect(&layer, MARGIN_X + 1.8, y - box_h + 3.0, 1.8, box_h - 6.0, 0.9, C_AMBER_TXT);
            let mut ny = y - 5.8;
            draw_text(&layer, "INTERNAL NOTES (OWNER ONLY)", 7.2, MARGIN_X + 6.5, ny, &bold, C_AMBER_TXT);
            ny -= 5.2;
            for (k, lines) in wrapped {
                draw_text(&layer, &format!("{k}:"), 7.8, MARGIN_X + 6.5, ny, &bold, C_INK);
                for ln in lines {
                    draw_text(&layer, &ln, 8.0, MARGIN_X + 42.0, ny, &regular, C_INK_SOFT);
                    ny -= 4.4;
                }
                ny -= 1.6;
            }
            y -= box_h + 7.0;
        }

        let box_w = 86.0;
        let box_h = if is_paid { 34.0 } else { 21.0 };
        let bx = PAGE_W - MARGIN_X - box_w;
        draw_dark_total_pill_card(
            &layer, &bold, &regular, bx, y, box_w, box_h,
            "TOTAL PAYABLE",
            &fmt_pdf_money(data.total_payable),
            None,
            if is_paid { Some((data.amount_paid, data.balance_remaining)) } else { None },
        );

        draw_footer(&layer, &regular, "Owner Audit | Page 1 of 1");
        save_doc(doc, &own_path)?;
    }
    Ok((cust_path, own_path))
}

pub fn generate_receipt_pdfs(
    target_dir: &Path,
    data: &ReceiptPdfPayload,
) -> Result<(PathBuf, PathBuf), String> {
    ensure_dir(target_dir).map_err(|e| e.to_string())?;
    let tag = format!("R{:05}", data.txn_id);
    let bill_tag = data.linked_bill_id.map(|bid| format!("_INV{bid:05}")).unwrap_or_default();
    let date_clean = data.paid_date.replace(['-', '/'], "");
    let date_tag = if date_clean.is_empty() { String::new() } else { format!("_{date_clean}") };
    let amt_int = data.amount.round() as i64;
    let amt_tag = if amt_int > 0 { format!("_Rs{amt_int}") } else { String::new() };

    let cust_path = target_dir.join(format!("Receipt_{tag}{bill_tag}{date_tag}{amt_tag}_Customer.pdf"));
    let own_path = target_dir.join(format!("Receipt_{tag}{bill_tag}{date_tag}{amt_tag}_Owner.pdf"));

    let linked_label = match (&data.linked_bill_month, data.linked_bill_id) {
        (Some(m), Some(id)) => format!("{m} (INV-{id:05})"),
        (None, Some(id)) => format!("INV-{id:05}"),
        (Some(m), None) => m.clone(),
        (None, None) => String::new(),
    };
    let method_line = if data.reference_no.is_empty() {
        if data.payment_method.is_empty() { "-".into() } else { data.payment_method.clone() }
    } else {
        format!("{} | Ref {}", data.payment_method, data.reference_no)
    };
    let badge = if data.linked_bill_remaining > 0.001 {
        Some(("PARTIAL PAYMENT", C_AMBER_TXT, C_AMBER_BG, C_AMBER_BD))
    } else {
        Some(("RECEIVED · PAID", C_GREEN_TXT, C_GREEN_BG, C_GREEN_BD))
    };

    for (path, is_owner) in [(&cust_path, false), (&own_path, true)] {
        let (doc, p1, l1) = PdfDocument::new("Payment Receipt", Mm(PAGE_W), Mm(PAGE_H), "Layer 1");
        let regular = doc.add_builtin_font(BuiltinFont::Helvetica).map_err(|e| e.to_string())?;
        let bold = doc.add_builtin_font(BuiltinFont::HelveticaBold).map_err(|e| e.to_string())?;
        let layer = doc.get_page(p1).get_layer(l1);

        let mut y = draw_glass_header(
            &layer, &bold, &regular,
            if is_owner { "OWNER RECEIPT" } else { "PAYMENT RECEIPT" },
            &format!("RCPT-{:05}", data.txn_id),
            badge,
        );
        let owner_lines = if is_owner {
            vec![data.owner_name.clone(), format!("Phone: {}", data.owner_phone), data.property_name.clone()]
        } else {
            vec![data.owner_name.clone(), data.property_name.clone()]
        };
        y = draw_glass_party_cards(
            &layer, &bold, &regular, y,
            "RECEIVED BY", &owner_lines,
            "RECEIVED FROM", &[data.tenant_name.clone(), format!("UID: {}", data.tenant_uid)],
        );
        y = draw_meta_pills(
            &layer, &bold, &regular, y,
            &[
                ("Paid", fmt_date_dmy(&data.paid_date)),
                ("Method", method_line.clone()),
                ("Bill", if linked_label.is_empty() { "General Credit".into() } else { linked_label.clone() }),
            ],
        );

        let gap = 6.0;
        let cw = (CONTENT_W - gap) * 0.5;
        let ch = 26.0;
        fill_stroke_round_rect(&layer, MARGIN_X, y - ch, cw, ch, 5.6, C_GREEN_BG, C_GREEN_BD, 0.45);
        draw_text(&layer, "AMOUNT RECEIVED", 7.6, MARGIN_X + 6.0, y - 7.4, &bold, C_GREEN_TXT);
        draw_text(&layer, &fmt_pdf_money(data.amount), 17.5, MARGIN_X + 6.0, y - 16.8, &bold, C_INK);
        draw_text(&layer, "Verified in Tenant Master Ledger", 7.2, MARGIN_X + 6.0, y - 22.0, &regular, C_GREEN_TXT);

        draw_dark_total_pill_card(
            &layer, &bold, &regular,
            MARGIN_X + cw + gap, y, cw, ch,
            "REMAINING ON BILL",
            &fmt_pdf_money(data.linked_bill_remaining),
            if data.linked_bill_remaining <= 0.001 { Some("Paid in full") } else { None },
            None,
        );
        y -= ch + 8.0;

        if is_owner {
            let rows = [
                ("Against Bill", if linked_label.is_empty() { "Unlinked / Advance".into() } else { linked_label.clone() }),
                ("Bill Total", fmt_pdf_money(data.linked_bill_amount)),
                ("This Payment", fmt_pdf_money(data.amount)),
                ("Remaining Due", fmt_pdf_money(data.linked_bill_remaining)),
                ("Running Balance After", fmt_pdf_money(data.balance_after)),
            ];
            let card_h = (rows.len() as f32) * 9.2 + 4.0;
            draw_glass_card(&layer, MARGIN_X, y - card_h, CONTENT_W, card_h, 5.2);
            let mut ry = y - 2.0;
            for (i, (k, v)) in rows.iter().enumerate() {
                if i % 2 == 1 { fill_rect(&layer, MARGIN_X + 1.5, ry - 9.2, CONTENT_W - 3.0, 9.2, C_ROW_ALT); }
                draw_text(&layer, k, 9.0, MARGIN_X + 5.5, ry - 5.8, &regular, C_INK_SOFT);
                draw_text_right(&layer, v, 9.2, PAGE_W - MARGIN_X - 5.5, ry - 5.8, &bold, C_INK);
                ry -= 9.2;
            }
            y -= card_h + 6.0;
        }
        if !data.description.is_empty() {
            let nlines = wrap_text_mm(&format!("Notes: {}", data.description), 8.2, CONTENT_W - 6.0, false);
            for (li, ln) in nlines.iter().take(6).enumerate() {
                draw_text(&layer, ln, 8.2, MARGIN_X + 2.0, y - (li as f32) * 4.4, &regular, C_INK_SOFT);
            }
        }

        draw_footer(&layer, &regular, if is_owner { "Owner Copy | Page 1 of 1" } else { "Customer Copy" });
        save_doc(doc, path)?;
    }

    Ok((cust_path, own_path))
}

pub fn generate_final_settlement_pdfs(
    target_dir: &Path,
    data: &FinalSettlementPayload,
) -> Result<(PathBuf, PathBuf), String> {
    ensure_dir(target_dir).map_err(|e| e.to_string())?;
    let cust_path = target_dir.join("Final_Settlement_Customer.pdf");
    let own_path = target_dir.join("Final_Settlement_Owner.pdf");

    let total_owed = data.prev_due + data.damages;
    let refund = (data.deposit - total_owed).max(0.0);
    let shortfall = (total_owed - data.deposit).max(0.0);
    let badge = if refund > 0.0 {
        Some(("REFUND ISSUED", C_GREEN_TXT, C_GREEN_BG, C_GREEN_BD))
    } else if shortfall > 0.0 {
        Some(("SHORTFALL DUE", C_ROSE_TXT, C_ROSE_BG, C_ROSE_BD))
    } else {
        Some(("SQUARED OFF", C_GREEN_TXT, C_GREEN_BG, C_GREEN_BD))
    };

    for (path, is_owner) in [(&cust_path, false), (&own_path, true)] {
        let (doc, p1, l1) = PdfDocument::new("Final Settlement", Mm(PAGE_W), Mm(PAGE_H), "Layer 1");
        let regular = doc.add_builtin_font(BuiltinFont::Helvetica).map_err(|e| e.to_string())?;
        let bold = doc.add_builtin_font(BuiltinFont::HelveticaBold).map_err(|e| e.to_string())?;
        let layer = doc.get_page(p1).get_layer(l1);

        let mut y = draw_glass_header(
            &layer, &bold, &regular,
            if is_owner { "OWNER SETTLEMENT" } else { "FINAL SETTLEMENT" },
            &format!("EXIT | {}", fmt_date_dmy(&data.bill_date)),
            badge,
        );
        y = draw_glass_party_cards(
            &layer, &bold, &regular, y,
            "OWNER & PROPERTY",
            &[data.owner_name.clone(), data.property_name.clone(), if is_owner { format!("Phone: {}", data.owner_phone) } else { String::new() }],
            "VACATING TENANT",
            &[data.tenant_name.clone(), format!("UID: {}", data.tenant_uid), format!("Exit Date: {}", fmt_date_dmy(&data.bill_date))],
        );

        let rows = [
            ("Security Deposit Held", fmt_pdf_money(data.deposit), C_GREEN_TXT),
            ("Less: Outstanding Dues", format!("-{}", fmt_pdf_money(data.prev_due)), C_ROSE_TXT),
            ("Less: Damage Charges", format!("-{}", fmt_pdf_money(data.damages)), C_ROSE_TXT),
        ];
        let card_h = (rows.len() as f32) * 11.0 + 4.0;
        draw_glass_card(&layer, MARGIN_X, y - card_h, CONTENT_W, card_h, 5.4);
        let mut ry = y - 2.0;
        for (i, (k, v, dot)) in rows.iter().enumerate() {
            if i % 2 == 1 { fill_rect(&layer, MARGIN_X + 1.5, ry - 11.0, CONTENT_W - 3.0, 11.0, C_ROW_ALT); }
            fill_dot(&layer, MARGIN_X + 5.5, ry - 5.6, 1.35, *dot);
            draw_text(&layer, k, 9.6, MARGIN_X + 9.5, ry - 6.2, &bold, C_INK);
            draw_text_right(&layer, v, 9.8, PAGE_W - MARGIN_X - 6.0, ry - 6.2, &bold, C_INK);
            ry -= 11.0;
        }
        y -= card_h + 8.0;

        let (lbl, amt, sub) = if refund > 0.0 {
            ("NET REFUND TO TENANT", fmt_pdf_money(refund), "All dues & deposit squared off")
        } else {
            ("BALANCE OWED BY TENANT", fmt_pdf_money(shortfall), "Shortfall after deposit adjustment")
        };
        draw_dark_total_pill_card(&layer, &bold, &regular, MARGIN_X, y, CONTENT_W, 23.0, lbl, &amt, Some(sub), None);
        y -= 30.0;

        if is_owner && !data.remarks.is_empty() {
            let nlines = wrap_text_mm(&format!("Notes: {}", data.remarks), 8.2, CONTENT_W - 6.0, false);
            for (li, ln) in nlines.iter().take(6).enumerate() {
                draw_text(&layer, ln, 8.2, MARGIN_X + 2.0, y - (li as f32) * 4.4, &regular, C_INK_SOFT);
            }
        }
        draw_footer(&layer, &regular, if is_owner { "Owner Audit" } else { "Customer Copy" });
        save_doc(doc, path)?;
    }
    Ok((cust_path, own_path))
}

pub fn generate_tenant_statement_pdf(
    target_path: &Path,
    tenant_name: &str,
    tenant_uid: &str,
    property_name: &str,
    txns: &[TenantTransaction],
) -> Result<(), String> {
    let (doc, p1, l1) = PdfDocument::new("Account Statement", Mm(PAGE_W), Mm(PAGE_H), "Layer 1");
    let regular = doc.add_builtin_font(BuiltinFont::Helvetica).map_err(|e| e.to_string())?;
    let bold = doc.add_builtin_font(BuiltinFont::HelveticaBold).map_err(|e| e.to_string())?;
    let mut layer = doc.get_page(p1).get_layer(l1);

    let mut y = draw_glass_header(&layer, &bold, &regular, "ACCOUNT STATEMENT", &format!("{tenant_uid}"), None);
    y = draw_meta_pills(
        &layer, &bold, &regular, y,
        &[
            ("Tenant", tenant_name.to_string()),
            ("Property", property_name.to_string()),
            ("Generated", Local::now().format("%d/%m/%Y").to_string()),
        ],
    );

    let draw_tbl_hdr = |ly: &PdfLayerReference, yy: f32| {
        fill_round_rect(ly, MARGIN_X, yy - 7.8, CONTENT_W, 7.8, 3.6, C_SLATE_SOFT);
        draw_text(ly, "DATE", 7.0, MARGIN_X + 3.0, yy - 5.0, &bold, C_SLATE);
        draw_text(ly, "TYPE", 7.0, MARGIN_X + 24.0, yy - 5.0, &bold, C_SLATE);
        draw_text(ly, "DESCRIPTION", 7.0, MARGIN_X + 49.0, yy - 5.0, &bold, C_SLATE);
        draw_text_right_sized(ly, "DEBIT", 7.0, MARGIN_X + 125.0, yy - 5.0, &bold, true, C_SLATE);
        draw_text_right_sized(ly, "CREDIT", 7.0, MARGIN_X + 152.0, yy - 5.0, &bold, true, C_SLATE);
        draw_text_right_sized(ly, "BALANCE", 7.0, PAGE_W - MARGIN_X - 3.0, yy - 5.0, &bold, true, C_SLATE);
    };

    draw_tbl_hdr(&layer, y);
    y -= 8.6;

    let mut running = 0.0;
    for (i, t) in txns.iter().enumerate() {
        if y < 28.0 {
            draw_footer(&layer, &regular, "Continued...");
            let (np, nl) = doc.add_page(Mm(PAGE_W), Mm(PAGE_H), "Layer");
            layer = doc.get_page(np).get_layer(nl);
            paint_page_canvas(&layer);
            y = PAGE_H - 18.0;
            draw_tbl_hdr(&layer, y);
            y -= 8.6;
        }
        let (debit, credit) = if crate::config::is_debit_type(&t.txn_type) {
            running += t.amount;
            (t.amount, 0.0)
        } else if crate::config::is_credit_type(&t.txn_type) {
            running -= t.amount;
            (0.0, t.amount)
        } else {
            (0.0, 0.0)
        };
        let row_bg = if i % 2 == 1 { C_WHITE } else { C_CANVAS };
        fill_rect(&layer, MARGIN_X, y - 7.0, CONTENT_W, 7.0, row_bg);
        draw_text(&layer, &fmt_date_dmy(&t.txn_date), 7.4, MARGIN_X + 3.0, y - 4.8, &regular, C_INK_SOFT);
        let type_txt = truncate_to_mm(&t.txn_type.replace('_', " "), 7.3, 23.0, false);
        draw_text(&layer, &type_txt, 7.3, MARGIN_X + 24.0, y - 4.8, &regular, C_INK);
        let desc = truncate_to_mm(&t.description, 7.4, 48.0, false);
        draw_text(&layer, &desc, 7.4, MARGIN_X + 49.0, y - 4.8, &regular, C_INK);
        let debit_str = if debit > 0.0 { fmt_pdf_money(debit) } else { "-".to_string() };
        let credit_str = if credit > 0.0 { fmt_pdf_money(credit) } else { "-".to_string() };
        draw_text_right_sized(&layer, &debit_str, 7.4, MARGIN_X + 125.0, y - 4.8, &regular, false, C_INK);
        draw_text_right_sized(&layer, &credit_str, 7.4, MARGIN_X + 152.0, y - 4.8, &regular, false, C_GREEN_TXT);
        draw_text_right_sized(&layer, &fmt_pdf_money(running), 7.4, PAGE_W - MARGIN_X - 3.0, y - 4.8, &bold, true, if running > 0.0 { C_ROSE_TXT } else { C_GREEN_TXT });
        hline(&layer, MARGIN_X, PAGE_W - MARGIN_X, y - 7.0, C_LINE, 0.25);
        y -= 7.0;
    }

    y -= 7.0;
    if y < 44.0 {
        draw_footer(&layer, &regular, "Continued...");
        let (np, nl) = doc.add_page(Mm(PAGE_W), Mm(PAGE_H), "Layer");
        layer = doc.get_page(np).get_layer(nl);
        paint_page_canvas(&layer);
        y = PAGE_H - 22.0;
    }
    let bx = PAGE_W - MARGIN_X - 76.0;
    draw_dark_total_pill_card(&layer, &bold, &regular, bx, y, 76.0, 19.0, "CLOSING BALANCE", &fmt_pdf_money(running), None, None);
    draw_footer(&layer, &regular, "Account Statement");
    save_doc(doc, target_path)
}

pub fn generate_monthly_summary_pdf(
    target_path: &Path,
    user_id: i64,
    month_str: &str,
) -> Result<(), String> {
    let conn = open_conn().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT t.name, p.name,
                CASE
                    WHEN ROUND(MAX(0, COALESCE(b.base_rent,0)+COALESCE(b.elec_total,0)+COALESCE(b.water_total,0)-COALESCE(b.discount_total,0)), 2) > 0.009
                    THEN ROUND(MAX(0, COALESCE(b.base_rent,0)+COALESCE(b.elec_total,0)+COALESCE(b.water_total,0)-COALESCE(b.discount_total,0)), 2)
                    ELSE ROUND(MAX(0, COALESCE(b.total_payable,0)-COALESCE(b.prev_due,0)), 2)
                END AS own_billed,
                b.amount_paid, b.balance_remaining
             FROM tenant_bills b
             JOIN tenants t ON b.tenant_id = t.id
             JOIN properties p ON t.property_id = p.id
             WHERE b.user_id=?1 AND b.billing_month=?2 ORDER BY t.name",
        )
        .map_err(|e| e.to_string())?;
    let rows: Vec<(String, String, f64, f64, f64)> = stmt
        .query_map(params![user_id, month_str], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })
        .map_err(|e| e.to_string())?
        .flatten()
        .collect();
    drop(stmt);
    drop(conn);

    let total_billed = round2(rows.iter().map(|r| r.2).sum());
    let total_paid = round2(rows.iter().map(|r| r.3).sum());
    let total_out = round2(rows.iter().map(|r| r.4).sum());
    let pct = if total_billed > 0.0 { (total_paid / total_billed * 100.0).clamp(0.0, 100.0) } else { 0.0 };

    let (doc, p1, l1) = PdfDocument::new("Monthly Summary", Mm(PAGE_W), Mm(PAGE_H), "Layer 1");
    let regular = doc.add_builtin_font(BuiltinFont::Helvetica).map_err(|e| e.to_string())?;
    let bold = doc.add_builtin_font(BuiltinFont::HelveticaBold).map_err(|e| e.to_string())?;
    let layer = doc.get_page(p1).get_layer(l1);

    let mut y = draw_glass_header(
        &layer, &bold, &regular,
        "MONTHLY SUMMARY",
        &month_str.to_uppercase(),
        Some((&format!("{pct:.0}% COLLECTED"), C_SLATE, C_SLATE_SOFT, C_SLATE_BORDER)),
    );
    y = draw_meta_pills(
        &layer, &bold, &regular, y,
        &[
            ("Billed", fmt_pdf_money(total_billed)),
            ("Collected", fmt_pdf_money(total_paid)),
            ("Due", fmt_pdf_money(total_out)),
            ("Rate", format!("{pct:.0}%")),
        ],
    );

    // Pill collection progress bar
    let bar_h = 4.2;
    fill_round_rect(&layer, MARGIN_X, y - bar_h, CONTENT_W, bar_h, bar_h * 0.5, C_SLATE_BORDER);
    if pct > 0.5 {
        fill_round_rect(&layer, MARGIN_X, y - bar_h, CONTENT_W * (pct as f32 / 100.0), bar_h, bar_h * 0.5, C_SLATE);
    }
    y -= bar_h + 7.5;

    let hdr_h = 8.4;
    let tbl_h = hdr_h + (rows.len().max(1) as f32) * 8.6 + 2.0;
    let tbl_bot = y - tbl_h;
    draw_glass_card(&layer, MARGIN_X, tbl_bot, CONTENT_W, tbl_h, 5.4);

    fill_round_rect(&layer, MARGIN_X + 1.5, y - hdr_h, CONTENT_W - 3.0, hdr_h - 1.0, 3.8, C_SLATE_SOFT);
    draw_text(&layer, "TENANT", 7.1, MARGIN_X + 4.0, y - 5.3, &bold, C_SLATE);
    draw_text(&layer, "PROPERTY", 7.1, MARGIN_X + 40.0, y - 5.3, &bold, C_SLATE);
    draw_text_right_sized(&layer, "BILLED", 7.1, MARGIN_X + 100.0, y - 5.3, &bold, true, C_SLATE);
    draw_text_right_sized(&layer, "PAID", 7.1, MARGIN_X + 129.0, y - 5.3, &bold, true, C_SLATE);
    draw_text_right_sized(&layer, "DUE", 7.1, MARGIN_X + 158.0, y - 5.3, &bold, true, C_SLATE);
    draw_text(&layer, "STATUS", 7.1, MARGIN_X + 162.5, y - 5.3, &bold, C_SLATE);
    let mut ry = y - hdr_h;

    for (i, (tname, pname, billed, paid, rem)) in rows.iter().enumerate() {
        let (status, s_fg, s_bg, s_bd) = if *rem <= 0.001 {
            ("PAID", C_GREEN_TXT, C_GREEN_BG, C_GREEN_BD)
        } else if *paid > 0.001 {
            ("PARTIAL", C_AMBER_TXT, C_AMBER_BG, C_AMBER_BD)
        } else {
            ("UNPAID", C_ROSE_TXT, C_ROSE_BG, C_ROSE_BD)
        };
        if i % 2 == 1 { fill_rect(&layer, MARGIN_X + 1.5, ry - 8.6, CONTENT_W - 3.0, 8.6, C_ROW_ALT); }
        let tn = truncate_to_mm(tname, 8.0, 34.0, true);
        let pn = truncate_to_mm(pname, 7.8, 30.0, false);
        draw_text(&layer, &tn, 8.0, MARGIN_X + 4.0, ry - 5.4, &bold, C_INK);
        draw_text(&layer, &pn, 7.8, MARGIN_X + 40.0, ry - 5.4, &regular, C_INK_SOFT);
        draw_text_right_sized(&layer, &fmt_pdf_money(*billed), 7.8, MARGIN_X + 100.0, ry - 5.4, &regular, false, C_INK);
        draw_text_right_sized(&layer, &fmt_pdf_money(*paid), 7.8, MARGIN_X + 129.0, ry - 5.4, &regular, false, C_GREEN_TXT);
        draw_text_right_sized(&layer, &fmt_pdf_money(*rem), 7.8, MARGIN_X + 158.0, ry - 5.4, &bold, true, if *rem > 0.001 { C_ROSE_TXT } else { C_MUTED });
        let sw = measure_text_mm(status, 5.8, true);
        let pill_x = MARGIN_X + 161.0;
        let pill_w = 18.0;
        fill_stroke_round_rect(&layer, pill_x, ry - 6.8, pill_w, 4.9, 2.45, s_bg, s_bd, 0.3);
        draw_text(&layer, status, 5.8, pill_x + (pill_w - sw) * 0.5, ry - 5.1, &bold, s_fg);
        ry -= 8.6;
    }

    if rows.is_empty() {
        draw_text(&layer, "No bills recorded for this month.", 8.4, MARGIN_X + 6.0, ry - 5.4, &regular, C_MUTED);
    }

    draw_footer(&layer, &regular, "Monthly Audit | Page 1 of 1");
    save_doc(doc, target_path)
}
