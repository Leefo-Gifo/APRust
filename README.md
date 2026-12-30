# Apex Ledger Pro v1.4.0 (Pure-Rust Tauri v2 Desktop Suite)

Apple-inspired glassmorphic desktop suite (`Auto` system-synced / `Light` / `Dark` theme, custom frosted dropdowns, smart full-viewport dynamic layouts, Debit/Credit/Balance ledger, interactive SVG donut + bar chart, Dynamic Island toasts) powered by the **100% pure-Rust backend** (`rusqlite` v8, deterministic FIFO reconciliation, `umya-spreadsheet` live Excel formulas, overlap-free ISO A4 Glass Pill + Midnight Slate PDFs).

- **Zero Node / npm / bundler required** (`frontendDist: "ui"`, `withGlobalTauri: true`, 100% offline CSS & JS).
- **Native Fedora Flatpak** built against `org.gnome.Platform//48` (ships WebKit2GTK 4.1 + glibc 2.40) on `ubuntu-24.04` (glibc 2.39).
- **Windows & Linux standalone binaries** built automatically via GitHub Actions.
- **Billing & Water Record years through 2050** with auto-scroll to the active month.
- **Reports restricted to past & current month** (no future months shown).
- **Overpayment & change-return handling** when recording payments: choose **Return Change to Tenant** or **Adjust to Next Payment** (advance credit) with automatic receipt and audit notes.
- **Return Credit (`credit_refund`)** in Records to return full or partial held advance credit later without altering payment history, automatically updating net paid totals, FIFO reconciliation, and Excel ledgers.
- **Consistent `DD/MM/YYYY` date format** across all UI screens, date inputs, file browser timestamps, PDFs, Excel ledgers, and CSV exports (while keeping ISO `YYYY-MM-DD` internally in SQLite).
- **Held Advance Reserve** (`held_reserve` / `held_applied` / `held_refund`): lock advance payments outside automatic FIFO billing so future PDFs print normally until you manually apply them to a chosen month or return them.
