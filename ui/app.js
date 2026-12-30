// =============================================================================
// Apex Ledger Pro v1.4.0 — Apple Glassmorphic Tauri v2 Frontend
// Auto (System) / Light / Dark · Custom Glass Dropdowns · Zero Native Selects
// 100% Wired to the Pure-Rust Backend (40 Tauri Commands)
// =============================================================================

const invoke = (cmd, args = {}) => window.__TAURI__.core.invoke(cmd, args);

const MONTHS = ['Jan','Feb','Mar','Apr','May','Jun','Jul','Aug','Sep','Oct','Nov','Dec'];
const PAYMENT_METHODS = ['Cash','UPI','Bank Transfer','Cheque','Card','Other'];
const PROP_TYPES = ['Apartment','Land','House','Commercial'];
const BHK_OPTIONS = ['1 RK','1 BHK','2 BHK','3 BHK','4 BHK','Penthouse'];
const WATER_METERS = [
  { value: 'Common', label: 'Common (Shared Pump)' },
  { value: 'Individual', label: 'Individual Sub-Meter' },
];
const ADJ_TYPES = [
  { value: 'other_debit', label: 'Other Debit (+ Due)' },
  { value: 'other_credit', label: 'Other Credit (− Due)' },
  { value: 'damage_charge', label: 'Damage Charge (+ Due)' },
  { value: 'deposit_adjust', label: 'Deposit Adjust (− Due)' },
  { value: 'deposit_refund', label: 'Deposit Refund (no balance effect)' },
];
const DEBIT_TYPES = new Set(['bill', 'damage_charge', 'other_debit', 'credit_refund']);
const CREDIT_TYPES = new Set(['payment', 'advance', 'other_credit', 'deposit_adjust', 'held_applied']);

const ICONS = {
  dashboard: '<rect x="3" y="3" width="7" height="8" rx="2"/><rect x="14" y="3" width="7" height="5" rx="2"/><rect x="14" y="12" width="7" height="9" rx="2"/><rect x="3" y="15" width="7" height="6" rx="2"/>',
  owner: '<circle cx="12" cy="8" r="4"/><path d="M4 20c0-4 3.6-7 8-7s8 3 8 7"/>',
  properties: '<path d="M3 21h18M5 21V7l7-4 7 4v14M9 21v-4h6v4M9 10h.01M15 10h.01M9 14h.01M15 14h.01"/>',
  tenants: '<path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M22 21v-2a4 4 0 0 0-3-3.87M16 3.13a4 4 0 0 1 0 7.75"/>',
  water: '<path d="M12 3l5.5 6a7.5 7.5 0 1 1-11 0z"/>',
  billing: '<path d="M13 2L4 14h7l-1 8 10-12h-7l0-8z"/>',
  records: '<path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><path d="M14 2v6h6M8 13h8M8 17h6"/>',
  reports: '<path d="M4 20V10M10 20V4M16 20v-7M22 20H2"/>',
  check: '<polyline points="20 6 9 17 4 12"/>',
  chevron: '<polyline points="6 9 12 15 18 9"/>',
  plus: '<path d="M12 5v14M5 12h14"/>',
  edit: '<path d="M12 20h9M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z"/>',
  trash: '<path d="M3 6h18M8 6V4h8v2M19 6l-1 14H6L5 6"/>',
  power: '<path d="M18.36 6.64a9 9 0 1 1-12.73 0"/><line x1="12" y1="2" x2="12" y2="12"/>',
  logout: '<path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/><polyline points="16 17 21 12 16 7"/><line x1="21" y1="12" x2="9" y2="12"/>',
  folder: '<path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/>',
  file: '<path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/>',
  ext: '<path d="M14 3h7v7M10 14L21 3M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/>',
  dl: '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4M7 10l5 5 5-5M12 15V3"/>',
  dollar: '<line x1="12" y1="1" x2="12" y2="23"/><path d="M17 5H9.5a3.5 3.5 0 0 0 0 7h5a3.5 3.5 0 0 1 0 7H6"/>',
  alert: '<circle cx="12" cy="12" r="10"/><line x1="12" y1="8" x2="12" y2="12"/><line x1="12" y1="16" x2="12.01" y2="16"/>',
  refresh: '<polyline points="23 4 23 10 17 10"/><path d="M20.49 15a9 9 0 1 1-2.12-9.36L23 10"/>',
  copy: '<rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/>',
  play: '<polygon points="6 4 20 12 6 20 6 4"/>',
  calendar: '<rect x="3" y="4" width="18" height="18" rx="2"/><line x1="16" y1="2" x2="16" y2="6"/><line x1="8" y1="2" x2="8" y2="6"/><line x1="3" y1="10" x2="21" y2="10"/>',
  refund: '<polyline points="9 14 4 9 9 4"/><path d="M20 20v-7a4 4 0 0 0-4-4H4"/>',
  lock: '<rect x="3" y="11" width="18" height="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/>',
};
const ic = (k, s = 15) => `<svg width="${s}" height="${s}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">${ICONS[k] || ''}</svg>`;

const esc = (s) => String(s ?? '').replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;');
const fmt = (n) => '₹' + Number(n || 0).toLocaleString('en-IN', { minimumFractionDigits: 2, maximumFractionDigits: 2 });
const fmtSize = (b) => b < 1024 ? `${b} B` : b < 1048576 ? `${(b/1024).toFixed(1)} KB` : `${(b/1048576).toFixed(2)} MB`;
const todayISO = () => {
  const d = new Date();
  return `${d.getFullYear()}-${String(d.getMonth()+1).padStart(2,'0')}-${String(d.getDate()).padStart(2,'0')}`;
};
// Display any YYYY-MM-DD (or YYYY-MM-DD HH:MM) as unambiguous DD/MM/YYYY
const fmtDate = (s) => {
  const t = String(s ?? '').trim();
  if (!t) return '';
  const m = t.match(/^(\d{4})-(\d{2})-(\d{2})(.*)$/);
  if (m) return `${m[3]}/${m[2]}/${m[1]}${m[4]}`;
  return t;
};
// Parse DD/MM/YYYY (or YYYY-MM-DD) back to ISO YYYY-MM-DD for SQLite storage & sorting
const dmyToISO = (s) => {
  const t = String(s ?? '').trim();
  if (!t) return '';
  if (/^\d{4}-\d{2}-\d{2}$/.test(t)) return t;
  const m = t.match(/^(\d{1,2})[\/\-](\d{1,2})[\/\-](\d{4})$/);
  if (!m) return t;
  const dd = m[1].padStart(2, '0');
  const mm = m[2].padStart(2, '0');
  const yyyy = m[3];
  return `${yyyy}-${mm}-${dd}`;
};
const isValidDMY = (s) => {
  const t = String(s ?? '').trim();
  const m = t.match(/^(\d{2})\/(\d{2})\/(\d{4})$/);
  if (!m) return false;
  const d = parseInt(m[1], 10), mo = parseInt(m[2], 10), y = parseInt(m[3], 10);
  if (mo < 1 || mo > 12 || d < 1 || d > 31 || y < 1900 || y > 2100) return false;
  const dt = new Date(y, mo - 1, d);
  return dt.getFullYear() === y && dt.getMonth() === mo - 1 && dt.getDate() === d;
};
function formatDMYTyping(el) {
  const raw = el.value.replace(/\D/g, '').slice(0, 8);
  let out = raw;
  if (raw.length > 4) out = `${raw.slice(0,2)}/${raw.slice(2,4)}/${raw.slice(4)}`;
  else if (raw.length > 2) out = `${raw.slice(0,2)}/${raw.slice(2)}`;
  el.value = out;
}
function onDateTextInput(el, stateKey) {
  formatDMYTyping(el);
  if (isValidDMY(el.value)) {
    const iso = dmyToISO(el.value);
    const proxy = document.getElementById(el.id + '-native');
    if (proxy) proxy.value = iso;
    if (stateKey === 'water') state.waterForm.reading_date = iso;
    else if (stateKey === 'bill') state.billForm.bill_date = iso;
  }
}
function openDateProxy(id) {
  const proxy = document.getElementById(id + '-native');
  if (!proxy) return;
  if (typeof proxy.showPicker === 'function') {
    try { proxy.showPicker(); return; } catch (_) {}
  }
  proxy.focus();
  proxy.click();
}
function onDateProxyChange(id, stateKey) {
  const proxy = document.getElementById(id + '-native');
  const txt = document.getElementById(id);
  if (!proxy || !txt || !proxy.value) return;
  txt.value = fmtDate(proxy.value);
  if (stateKey === 'water') state.waterForm.reading_date = proxy.value;
  else if (stateKey === 'bill') state.billForm.bill_date = proxy.value;
}
function dateInputHtml(id, isoValue, stateKey = '') {
  const iso = /^\d{4}-\d{2}-\d{2}$/.test(String(isoValue || '')) ? isoValue : dmyToISO(isoValue) || todayISO();
  const dmy = fmtDate(iso);
  return `
    <div class="date-wrap">
      <input id="${esc(id)}" type="text" inputmode="numeric" maxlength="10" class="input" placeholder="DD/MM/YYYY" value="${esc(dmy)}" oninput="onDateTextInput(this, '${esc(stateKey)}')" />
      <input id="${esc(id)}-native" type="date" class="date-native-proxy" tabindex="-1" value="${esc(iso)}" onchange="onDateProxyChange('${esc(id)}', '${esc(stateKey)}')" />
      <button type="button" class="date-pick-btn" title="Pick date" onclick="openDateProxy('${esc(id)}')">${ic('calendar', 14)}</button>
    </div>`;
}
function readDateISO(id, fallback = '') {
  const el = document.getElementById(id);
  const val = (el?.value || '').trim();
  if (!val) return fallback || todayISO();
  if (isValidDMY(val)) return dmyToISO(val);
  const iso = dmyToISO(val);
  if (/^\d{4}-\d{2}-\d{2}$/.test(iso)) return iso;
  throw new Error('Please enter a valid date in DD/MM/YYYY format.');
}
const currentMonthStr = () => {
  const d = new Date();
  return `${MONTHS[d.getMonth()]} ${d.getFullYear()}`;
};
const monthOptions = () => {
  const nowY = new Date().getFullYear();
  const startY = Math.min(2020, nowY - 3);
  const out = [];
  for (let y = 2050; y >= startY; y--) {
    for (let mi = 11; mi >= 0; mi--) out.push(`${MONTHS[mi]} ${y}`);
  }
  return out;
};
const reportMonthOptions = () => {
  const d = new Date();
  const nowY = d.getFullYear();
  const nowM = d.getMonth();
  const startY = Math.min(2020, nowY - 3);
  const out = [];
  for (let y = nowY; y >= startY; y--) {
    const maxM = (y === nowY) ? nowM : 11;
    for (let mi = maxM; mi >= 0; mi--) out.push(`${MONTHS[mi]} ${y}`);
  }
  return out;
};

// =============================================================================
// Theme Engine: System Auto + Manual Light / Dark Override (Sandbox-safe)
// =============================================================================
function safeGet(k) { try { return localStorage.getItem(k); } catch (_) { return null; } }
function safeSet(k, v) { try { localStorage.setItem(k, v); } catch (_) {} }
const sysMQ = (typeof window !== 'undefined' && window.matchMedia)
  ? window.matchMedia('(prefers-color-scheme: dark)')
  : { matches: true, addEventListener: null, addListener: null };
let themeMode = safeGet('apex_theme_mode') || 'system';

function applyTheme() {
  const resolved = themeMode === 'system' ? (sysMQ.matches ? 'dark' : 'light') : themeMode;
  document.documentElement.setAttribute('data-theme', resolved);
  document.querySelectorAll('.seg-btn[data-mode]').forEach((b) => b.classList.toggle('active', b.dataset.mode === themeMode));
  const lbl = themeMode === 'system' ? `Auto (${resolved === 'dark' ? 'Dark' : 'Light'})` : (resolved === 'dark' ? 'Dark' : 'Light');
  const el = document.getElementById('theme-status');
  if (el) el.textContent = lbl;
}
function setThemeMode(mode) {
  themeMode = mode;
  safeSet('apex_theme_mode', mode);
  applyTheme();
  toast(`Appearance: ${mode === 'system' ? 'Auto (System)' : mode.charAt(0).toUpperCase() + mode.slice(1)}`);
}
if (sysMQ.addEventListener) sysMQ.addEventListener('change', () => { if (themeMode === 'system') applyTheme(); });
else if (sysMQ.addListener) sysMQ.addListener(() => { if (themeMode === 'system') applyTheme(); });

function themeSegmentedHtml() {
  return `
    <div class="seg-control">
      <button type="button" class="seg-btn ${themeMode==='system'?'active':''}" data-mode="system" onclick="setThemeMode('system')">Auto</button>
      <button type="button" class="seg-btn ${themeMode==='light'?'active':''}" data-mode="light" onclick="setThemeMode('light')">Light</button>
      <button type="button" class="seg-btn ${themeMode==='dark'?'active':''}" data-mode="dark" onclick="setThemeMode('dark')">Dark</button>
    </div>`;
}

// =============================================================================
// Custom Apple Glass Dropdown Component (Zero White Native GTK Boxes)
// =============================================================================
const ddHandlers = {};
function dropdown(id, selectedValue, items, onPick, opts = {}) {
  ddHandlers[id] = onPick;
  const normalized = items.map((it) => typeof it === 'string' ? { value: it, label: it } : { value: String(it.value), label: String(it.label) });
  const selStr = String(selectedValue ?? '');
  const active = normalized.find((it) => it.value === selStr) || normalized[0] || { value: '', label: 'Select…' };
  const dis = opts.disabled ? 'style="opacity:0.55;pointer-events:none"' : '';
  return `
    <div class="dd ${opts.block ? 'block' : ''} ${opts.left ? 'left' : ''}" id="dd-${esc(id)}" ${dis}>
      <button type="button" class="dd-trigger" onclick="toggleDD('${esc(id)}', event)">
        <span id="dd-lbl-${esc(id)}">${esc(active.label)}</span>${ic('chevron', 14)}
      </button>
      <div class="dd-menu">
        ${normalized.map((it) => `
          <button type="button" class="dd-opt ${it.value === active.value ? 'sel' : ''}" data-dd="${esc(id)}" data-val="${esc(it.value)}" data-lbl="${esc(it.label)}" onclick="selectDD(this)">
            <span>${esc(it.label)}</span>${it.value === active.value ? ic('check', 13) : ''}
          </button>
        `).join('')}
      </div>
    </div>`;
}
function closeAllDD() {
  document.querySelectorAll('.dd.open').forEach((d) => d.classList.remove('open'));
  document.querySelectorAll('.has-open-dd').forEach((p) => p.classList.remove('has-open-dd'));
}
function toggleDD(id, e) {
  e.stopPropagation();
  const el = document.getElementById('dd-' + id);
  if (!el) return;
  const was = el.classList.contains('open');
  closeAllDD();
  if (!was) {
    el.classList.add('open');
    const host = el.closest('.page-hdr, .card, .modal-box');
    if (host) host.classList.add('has-open-dd');
    const selOpt = el.querySelector('.dd-opt.sel');
    if (selOpt) selOpt.scrollIntoView({ block: 'center' });
  }
}
function selectDD(btn) {
  const id = btn.dataset.dd;
  const val = btn.dataset.val;
  const lbl = btn.dataset.lbl;
  const wrap = document.getElementById('dd-' + id);
  if (wrap) {
    closeAllDD();
    const lblEl = document.getElementById('dd-lbl-' + id);
    if (lblEl) lblEl.textContent = lbl;
    wrap.querySelectorAll('.dd-opt').forEach((o) => {
      const sel = o.dataset.val === val;
      o.classList.toggle('sel', sel);
      o.innerHTML = `<span>${esc(o.dataset.lbl)}</span>${sel ? ic('check', 13) : ''}`;
    });
  }
  const fn = ddHandlers[id];
  if (typeof fn === 'function') fn(val);
}
document.addEventListener('click', closeAllDD);

// =============================================================================
// Toast & Modal
// =============================================================================
let toastTimer = null;
function toast(msg, color = 'var(--green)') {
  const el = document.getElementById('toast');
  document.getElementById('toast-txt').textContent = msg;
  document.getElementById('toast-dot').style.background = color;
  el.classList.add('show');
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => el.classList.remove('show'), 2600);
}
function openModal(title, bodyHtml, opts = {}) {
  closeTreeCtx();
  const root = document.getElementById('modal-root');
  root.classList.remove('hidden');
  root.innerHTML = `
    <div class="modal-box ${opts.xl ? 'xl' : opts.wide ? 'wide' : opts.sm ? 'sm' : ''} fade-up">
      <div class="modal-hdr">
        <h3 class="modal-title">${opts.icon ? `<span style="color:var(--accent-text)">${ic(opts.icon, 16)}</span>` : ''}${esc(title)}</h3>
        <button type="button" class="modal-close" onclick="closeModal()" aria-label="Close">✕</button>
      </div>
      <div>${bodyHtml}</div>
    </div>`;
}
function closeModal() {
  closeTreeCtx();
  const root = document.getElementById('modal-root');
  root.classList.add('hidden');
  root.innerHTML = '';
}
document.addEventListener('keydown', (e) => { if (e.key === 'Escape') { closeTreeCtx(); closeModal(); } });

// =============================================================================
// App State
// =============================================================================
const state = {
  status: null,
  user: null,
  gates: { has_profile: false, has_props: false, has_common_water: false, has_active_tenants: false },
  page: 'dashboard',
  authTab: 'login',
  authError: '',
  suPass: '',
  dashboard: null,
  ownerName: '',
  profile: null,
  properties: [],
  tenants: [],
  showInactiveTenants: false,
  waterMonth: currentMonthStr(),
  waterCtx: null,
  waterForm: null,
  billMonth: currentMonthStr(),
  billTenantId: null,
  billCtx: null,
  billForm: null,
  recTenantId: null,
  recShowInactive: true,
  recData: null,
  recTab: 'txns',
  reportMonth: currentMonthStr(),
  reportTenantId: null,
  // Modal form temp values (for custom dropdowns inside modals)
  pf: {}, tf: {}, pm: {}, epm: {}, adj: {}, cr: {}, ecr: {}, hr: {},
  modalBill: null,
};

const NAV_ITEMS = [
  { id: 'dashboard',  label: 'Dashboard',     icon: 'dashboard',  enabled: () => true },
  { id: 'owner',      label: 'Owner Details', icon: 'owner',      enabled: () => true },
  { id: 'properties', label: 'Properties',    icon: 'properties', enabled: () => state.gates.has_profile },
  { id: 'tenants',    label: 'Tenants',       icon: 'tenants',    enabled: () => state.gates.has_profile && state.gates.has_props },
  { id: 'water',      label: 'Water Record',  icon: 'water',      enabled: () => state.gates.has_profile && state.gates.has_common_water },
  { id: 'billing',    label: 'Billing',       icon: 'billing',    enabled: () => state.gates.has_profile && state.gates.has_props && state.gates.has_active_tenants },
  { id: 'records',    label: 'Records',       icon: 'records',    enabled: () => state.gates.has_profile && state.gates.has_props },
  { id: 'reports',    label: 'Reports',       icon: 'reports',    enabled: () => state.gates.has_profile && state.gates.has_props },
];

async function refreshGates() {
  if (!state.user) return;
  state.gates = await invoke('get_gates', { user_id: state.user.id });
}

function updateSidebar() {
  const pill = document.getElementById('nav-pill');
  const idx = Math.max(0, NAV_ITEMS.findIndex((n) => n.id === state.page));
  if (pill) pill.style.transform = `translate3d(0, ${idx * 39}px, 0)`;
  document.querySelectorAll('.nav-btn[data-nav]').forEach((btn) => {
    const item = NAV_ITEMS.find((n) => n.id === btn.dataset.nav);
    btn.classList.toggle('active', btn.dataset.nav === state.page);
    if (item) btn.disabled = !item.enabled();
  });
}

async function navigate(page) {
  state.page = page;
  updateSidebar();
  await loadPageData(page);
  renderView();
  if (page === 'dashboard') {
    animateOdometers();
    requestAnimationFrame(() => requestAnimationFrame(() => {
      document.querySelectorAll('.bar[data-pct]').forEach((b) => { b.style.height = b.dataset.pct + '%'; });
      const arc = document.getElementById('donut-arc');
      if (arc) arc.style.strokeDashoffset = arc.dataset.offset;
    }));
  }
}

function animateOdometers() {
  document.querySelectorAll('[data-odo]').forEach((el) => {
    const target = Number(el.dataset.odo || 0);
    const isMoney = el.dataset.money === '1';
    const dur = 480, t0 = performance.now();
    const step = (now) => {
      const p = Math.min(1, (now - t0) / dur);
      const ease = 1 - Math.pow(1 - p, 3);
      el.textContent = isMoney ? fmt(target * ease) : String(Math.round(target * ease));
      if (p < 1) requestAnimationFrame(step);
    };
    requestAnimationFrame(step);
  });
}

async function loadPageData(page) {
  if (!state.user) return;
  const uid = state.user.id;
  try {
    if (page === 'dashboard') {
      state.dashboard = await invoke('get_dashboard', { user_id: uid });
      const prof = await invoke('get_owner_profile', { user_id: uid });
      state.ownerName = prof?.owner_name || state.user.fullname;
    } else if (page === 'owner') {
      state.profile = await invoke('get_owner_profile', { user_id: uid }) || {
        user_id: uid, owner_name: state.user.fullname, phone: '', email: '',
        address: '', city: '', state: '', country: 'India', pin: '', excel_pdf_dir: state.status?.data_folder || ''
      };
    } else if (page === 'properties') {
      state.properties = await invoke('list_properties_cmd', { user_id: uid });
    } else if (page === 'tenants') {
      state.properties = await invoke('list_properties_cmd', { user_id: uid });
      state.tenants = await invoke('list_tenants_cmd', { user_id: uid, active_only: !state.showInactiveTenants });
    } else if (page === 'water') {
      await loadWater(state.waterMonth);
    } else if (page === 'billing') {
      state.tenants = await invoke('list_tenants_cmd', { user_id: uid, active_only: true });
      if (!state.billTenantId && state.tenants.length) state.billTenantId = state.tenants[0].id;
      if (state.billTenantId) await loadBillingCtx();
    } else if (page === 'records') {
      state.tenants = await invoke('list_tenants_cmd', { user_id: uid, active_only: !state.recShowInactive });
      if (!state.recTenantId && state.tenants.length) state.recTenantId = state.tenants[0].id;
      if (state.recTenantId) state.recData = await invoke('get_tenant_records', { tenant_id: state.recTenantId });
    } else if (page === 'reports') {
      state.tenants = await invoke('list_tenants_cmd', { user_id: uid, active_only: false });
      if (!state.reportTenantId && state.tenants.length) state.reportTenantId = state.tenants[0].id;
    }
  } catch (err) {
    toast(String(err), 'var(--red)');
  }
}

async function loadWater(monthStr) {
  state.waterMonth = monthStr;
  const ctx = await invoke('get_water_context', { user_id: state.user.id, billing_month: monthStr });
  state.waterCtx = ctx;
  const rec = ctx.record;
  const tf = {};
  for (const t of ctx.tenants) {
    tf[String(t.id)] = ctx.breakdown?.tenant_families?.[String(t.id)] ?? Math.max(1, t.occupants_count);
  }
  state.waterForm = {
    reading_date: rec?.reading_date || todayISO(),
    prev_reading: rec ? rec.prev_reading : (ctx.last_reading ? ctx.last_reading[0] : 0),
    pres_reading: rec ? rec.pres_reading : (ctx.last_reading ? ctx.last_reading[0] : 0),
    rate_elec: rec ? rec.rate_elec : (ctx.last_reading ? ctx.last_reading[1] : 8.5),
    owner_family: ctx.breakdown?.owner_family ?? ctx.owner_max_members ?? 1,
    tenant_families: tf,
    extra_persons: Array.isArray(ctx.breakdown?.extra_persons) ? ctx.breakdown.extra_persons.map((e) => ({ ...e })) : [],
    remarks: rec?.remarks || '',
  };
}

async function loadBillingCtx() {
  if (!state.billTenantId) { state.billCtx = null; return; }
  const ctx = await invoke('get_billing_context', {
    user_id: state.user.id, tenant_id: state.billTenantId, billing_month: state.billMonth,
  });
  state.billCtx = ctx;
  state.billForm = {
    bill_date: todayISO(),
    base_rent: ctx.tenant.monthly_rent,
    elec_prev: ctx.last_elec_pres || 0,
    elec_pres: ctx.last_elec_pres || 0,
    elec_rate: 8.5,
    water_prev: ctx.last_water_pres || 0,
    water_pres: ctx.last_water_pres || 0,
    water_rate: 8.5,
    guests: 0, disc_rent: 0, disc_elec: 0, disc_water: 0, disc_misc: 0,
    disc_reason: '', render_discount_customer: true, common_note: '', water_note: '',
  };
}

// =============================================================================
// Auth View
// =============================================================================
function passwordStrength(pw) {
  const rules = [
    { ok: pw.length >= 8, label: '8+ chars' },
    { ok: /[A-Z]/.test(pw), label: 'Uppercase' },
    { ok: /[a-z]/.test(pw), label: 'Lowercase' },
    { ok: /\d/.test(pw), label: 'Number' },
    { ok: /[^A-Za-z0-9]/.test(pw), label: 'Symbol' },
  ];
  const score = rules.filter((r) => r.ok).length;
  const meta = score <= 2 ? ['Weak', 'var(--red)'] : score === 3 ? ['Fair', 'var(--amber)'] : score === 4 ? ['Good', 'var(--blue)'] : ['Strong', 'var(--green)'];
  return { rules, score, label: meta[0], color: meta[1] };
}

function renderAuth() {
  if (state.status?.first_run) {
    return `
      <div class="auth-wrap">
        <div class="card auth-card fade-up">
          <div style="text-align:center;margin-bottom:22px">
            <div class="brand-icon" style="margin:0 auto 12px;width:40px;height:40px;font-size:18px;border-radius:12px">A</div>
            <h1 style="margin:0;font-size:22px;font-weight:700;letter-spacing:-0.02em">Choose Data Folder</h1>
            <p class="page-sub" style="margin-top:6px">Where should Apex store your SQLite database, Excel ledgers, and A4 PDFs?</p>
          </div>
          <div class="mb-12">
            <label class="field-lbl">Storage Folder</label>
            <input id="first-dir" class="input" value="${esc(state.status.default_data_folder)}" />
          </div>
          <div class="row mb-14">
            <button type="button" class="btn btn-secondary" style="flex:1" onclick="pickFirstRunDir()">${ic('folder',14)} Browse…</button>
            <button type="button" class="btn btn-primary" style="flex:1.4" onclick="confirmFirstRunDir()">Use This Folder →</button>
          </div>
          <div class="banner banner-indigo" style="margin-bottom:14px">100% offline storage with automatic rolling backups.</div>
          ${themeSegmentedHtml()}
        </div>
      </div>`;
  }
  const isSu = state.authTab === 'signup';
  const ps = passwordStrength(state.suPass);
  return `
    <div class="auth-wrap">
      <div class="card auth-card fade-up">
        <div style="text-align:center;margin-bottom:20px">
          <div class="brand-icon" style="margin:0 auto 12px;width:40px;height:40px;font-size:18px;border-radius:12px">A</div>
          <h1 style="margin:0;font-size:23px;font-weight:700;letter-spacing:-0.025em">${isSu ? 'Create Account' : 'Welcome Back'}</h1>
          <p class="page-sub">Apex Ledger Pro · v${esc(state.status?.version || '1.4.0')}</p>
        </div>

        <div class="seg-control mb-14" style="grid-template-columns:1fr 1fr;padding:4px">
          <button type="button" class="seg-btn ${!isSu?'active':''}" style="height:32px" onclick="state.authTab='login';state.authError='';renderRoot()">Sign In</button>
          <button type="button" class="seg-btn ${isSu?'active':''}" style="height:32px" onclick="state.authTab='signup';state.authError='';renderRoot()">Create Account</button>
        </div>

        ${isSu ? `
          <form onsubmit="handleSignup(event)">
            <div class="mb-12"><label class="field-lbl">Full Name</label><input id="su-name" class="input" placeholder="Haridas Kalita" required /></div>
            <div class="mb-12"><label class="field-lbl">Username</label><input id="su-user" class="input" placeholder="haridas" required /></div>
            <div>
              <label class="field-lbl">Password</label>
              <input id="su-pass" type="password" class="input" placeholder="Create strong password" value="${esc(state.suPass)}" oninput="onSuPassInput(this.value)" required />
              <div class="pw-bar"><div id="pw-fill" style="width:${ps.score*20}%;background:${ps.color}"></div></div>
              <div class="row-between" style="font-size:11px;margin-bottom:5px"><span style="color:var(--text-3)">Strength</span><span id="pw-lbl" style="color:${ps.color};font-weight:600">${ps.label}</span></div>
              <div id="pw-rules" class="pw-rules">${ps.rules.map((r)=>`<span class="${r.ok?'ok':''}">${r.ok?'✓':'○'} ${r.label}</span>`).join('')}</div>
            </div>
            ${state.authError ? `<div class="err-text mb-12">${esc(state.authError)}</div>` : ''}
            <button type="submit" class="btn btn-primary btn-full">Create Account</button>
          </form>
        ` : `
          <form onsubmit="handleLogin(event)">
            <div class="mb-12"><label class="field-lbl">Username</label><input id="li-user" class="input" placeholder="Enter username" required autofocus /></div>
            <div class="mb-12"><label class="field-lbl">Password</label><input id="li-pass" type="password" class="input" placeholder="Enter password" required /></div>
            ${state.authError ? `<div class="err-text mb-12">${esc(state.authError)}</div>` : ''}
            <button type="submit" class="btn btn-primary btn-full">Sign In</button>
          </form>
        `}

        <div class="row-between mt-16" style="padding-top:14px;border-top:1px solid var(--divider)">
          <button type="button" class="btn btn-secondary btn-sm" onclick="openDataFolderModal()">${ic('folder',13)} Data Folder</button>
          <button type="button" class="btn btn-tint-red btn-sm" onclick="openResetModal()">Reset App</button>
        </div>
        <div class="mt-12">${themeSegmentedHtml()}</div>
      </div>
    </div>`;
}

function onSuPassInput(v) {
  state.suPass = v;
  const ps = passwordStrength(v);
  const f = document.getElementById('pw-fill'), l = document.getElementById('pw-lbl'), r = document.getElementById('pw-rules');
  if (f) { f.style.width = `${ps.score*20}%`; f.style.background = ps.color; }
  if (l) { l.textContent = ps.label; l.style.color = ps.color; }
  if (r) r.innerHTML = ps.rules.map((x)=>`<span class="${x.ok?'ok':''}">${x.ok?'✓':'○'} ${x.label}</span>`).join('');
}
async function pickFirstRunDir() {
  const dir = await invoke('pick_folder');
  if (dir) document.getElementById('first-dir').value = dir;
}
async function confirmFirstRunDir() {
  try {
    state.status = await invoke('set_data_folder', { path: document.getElementById('first-dir').value.trim() });
    state.authTab = state.status.has_users ? 'login' : 'signup';
    toast('Data folder configured');
    renderRoot();
  } catch (e) { toast(String(e), 'var(--red)'); }
}
async function handleLogin(e) {
  e.preventDefault();
  try {
    const user = await invoke('auth_login', {
      username: document.getElementById('li-user').value.trim(),
      password: document.getElementById('li-pass').value,
    });
    if (!user) { state.authError = 'Invalid username or password.'; renderRoot(); return; }
    state.user = user; state.authError = '';
    await refreshGates();
    toast(`Welcome back, ${user.fullname}`);
    renderRoot();
    await navigate('dashboard');
  } catch (err) { state.authError = String(err); renderRoot(); }
}
async function handleSignup(e) {
  e.preventDefault();
  try {
    const user = await invoke('auth_signup', {
      fullname: document.getElementById('su-name').value.trim(),
      username: document.getElementById('su-user').value.trim(),
      password: state.suPass,
    });
    state.user = user; state.suPass = ''; state.authError = '';
    await refreshGates();
    toast('Account created');
    renderRoot();
    await navigate('dashboard');
  } catch (err) { state.authError = String(err); renderRoot(); }
}
function openDataFolderModal() {
  openModal('Data Folder', `
    <p class="page-sub mb-12">Current location for your SQLite database, Excel ledgers, and PDFs:</p>
    <input id="df-input" class="input mb-12" value="${esc(state.status?.data_folder || state.status?.default_data_folder || '')}" />
    <div class="row" style="justify-content:flex-end">
      <button type="button" class="btn btn-secondary" onclick="pickModalDir('df-input')">${ic('folder',14)} Browse…</button>
      <button type="button" class="btn btn-primary" onclick="saveModalDataFolder()">Switch Folder</button>
    </div>`, { icon: 'folder', sm: true });
}
async function pickModalDir(id) {
  const d = await invoke('pick_folder');
  if (d && document.getElementById(id)) document.getElementById(id).value = d;
}
async function saveModalDataFolder() {
  try {
    state.status = await invoke('set_data_folder', { path: document.getElementById('df-input').value.trim() });
    closeModal(); toast('Data folder updated'); renderRoot();
  } catch (e) { toast(String(e), 'var(--red)'); }
}
function openResetModal() {
  openModal('Reset App Link', `
    <div class="banner banner-red">Clears only the saved folder link. Files on disk remain untouched.</div>
    <div class="row" style="justify-content:flex-end">
      <button type="button" class="btn btn-secondary" onclick="closeModal()">Cancel</button>
      <button type="button" class="btn btn-danger" onclick="confirmResetApp()">Reset Link</button>
    </div>`, { icon: 'alert', sm: true });
}
async function confirmResetApp() {
  try {
    state.status = await invoke('reset_app_data_cmd');
    closeModal(); toast('App link reset', 'var(--amber)'); renderRoot();
  } catch (e) { toast(String(e), 'var(--red)'); }
}
function logout() {
  state.user = null; state.dashboard = null; state.page = 'dashboard'; state.authTab = 'login';
  toast('Signed out', 'var(--text-3)'); renderRoot();
}

// =============================================================================
// Dashboard View
// =============================================================================
function renderDashboard() {
  const d = state.dashboard;
  if (!d) return `<div class="page-sub">Loading dashboard…</div>`;
  const totalB = d.billed_series.reduce((a, b) => a + b, 0);
  const totalC = d.collected_series.reduce((a, b) => a + b, 0);
  const pct = totalB > 0 ? Math.min(100, Math.max(0, totalC / totalB * 100)) : 0;
  const r = 52, circ = 2 * Math.PI * r, offset = circ * (1 - pct / 100);
  const mx = Math.max(100, ...d.billed_series, ...d.collected_series) * 1.12;

  return `
    <div class="page-hdr fade-up">
      <div>
        <h1 class="page-title">Portfolio Overview</h1>
        <p class="page-sub">${esc(state.ownerName || state.user.fullname)} · ${d.property_count} properties · ${d.active_tenants} active tenants</p>
      </div>
      <div class="hdr-right">
        ${state.gates.has_active_tenants ? `<button type="button" class="btn btn-secondary" onclick="navigate('billing')">${ic('billing',14)} New Bill</button>` : ''}
        <button type="button" class="btn btn-tint-red" onclick="logout()">${ic('logout',14)} Sign Out</button>
      </div>
    </div>

    <div class="kpi-grid-4 mb-12">
      <div class="card kpi fade-up" style="--d:25ms"><div class="kpi-top"><span class="kpi-label">Total Billed</span><span class="kpi-ico">${ic('dollar',13)}</span></div><div class="kpi-val" data-odo="${d.total_billed}" data-money="1">${fmt(d.total_billed)}</div></div>
      <div class="card kpi fade-up" style="--d:50ms"><div class="kpi-top"><span class="kpi-label">Collected</span><span class="kpi-ico" style="color:var(--green-fg);background:var(--green-soft)">${ic('check',13)}</span></div><div class="kpi-val" style="color:var(--green-fg)" data-odo="${d.total_collected}" data-money="1">${fmt(d.total_collected)}</div></div>
      <div class="card kpi fade-up" style="--d:75ms"><div class="kpi-top"><span class="kpi-label">Outstanding</span><span class="kpi-ico" style="color:var(--red-fg);background:var(--red-soft)">${ic('alert',13)}</span></div><div class="kpi-val" style="color:var(--red-fg)" data-odo="${d.total_outstanding}" data-money="1">${fmt(d.total_outstanding)}</div></div>
      <div class="card kpi fade-up" style="--d:100ms"><div class="kpi-top"><span class="kpi-label">Deposits Held</span><span class="kpi-ico" style="color:var(--violet-fg);background:var(--violet-soft)">${ic('folder',13)}</span></div><div class="kpi-val" style="color:var(--violet-fg)" data-odo="${d.deposits_held}" data-money="1">${fmt(d.deposits_held)}</div></div>
    </div>

    <div class="kpi-grid-4 mb-14">
      <div class="card kpi fade-up" style="--d:120ms"><span class="kpi-label">Advance Credit</span><div class="kpi-val" style="color:var(--blue-fg)" data-odo="${d.advance_credit}" data-money="1">${fmt(d.advance_credit)}</div>${d.held_reserve_total > 0.009 ? `<div class="kpi-hint" style="color:var(--indigo-fg)">+ ${fmt(d.held_reserve_total)} Held Reserve</div>` : ''}</div>
      <div class="card kpi fade-up" style="--d:140ms"><span class="kpi-label">Unpaid Bills</span><div class="kpi-val" style="color:var(--amber-fg)" data-odo="${d.unpaid_count}" data-money="0">${d.unpaid_count}</div></div>
      <div class="card kpi fade-up" style="--d:160ms"><span class="kpi-label">Active Tenants</span><div class="kpi-val" data-odo="${d.active_tenants}" data-money="0">${d.active_tenants}</div></div>
      <div class="card kpi fade-up" style="--d:180ms"><span class="kpi-label">Properties</span><div class="kpi-val" data-odo="${d.property_count}" data-money="0">${d.property_count}</div></div>
    </div>

    <div class="split-main grow">
      <div class="card chart-card fade-up" style="--d:210ms">
        <div class="sec-hdr" style="margin-bottom:0">
          <span>Billed vs Collected (6-Month Trend)</span>
          <span style="font-size:11.5px;font-weight:500;color:var(--text-3)">
            <span style="display:inline-block;width:9px;height:9px;border-radius:3px;background:var(--indigo);margin-right:5px"></span>Billed
            <span style="display:inline-block;width:9px;height:9px;border-radius:3px;background:var(--green);margin:0 5px 0 12px"></span>Collected
          </span>
        </div>
        <div class="chart-body">
          <div class="donut-wrap">
            <svg viewBox="0 0 134 134">
              <circle cx="67" cy="67" r="${r}" fill="none" stroke="var(--divider)" stroke-width="12"/>
              <circle id="donut-arc" class="donut-arc" cx="67" cy="67" r="${r}" fill="none" stroke="var(--green)" stroke-width="12" stroke-linecap="round"
                stroke-dasharray="${circ}" stroke-dashoffset="${circ}" data-offset="${offset}" transform="rotate(-90 67 67)"/>
            </svg>
            <div style="position:absolute;inset:0;display:flex;flex-direction:column;align-items:center;justify-content:center">
              <div style="font-size:clamp(22px,1.7vw,30px);font-weight:700">${Math.round(pct)}%</div>
              <div style="font-size:11px;color:var(--text-3)">Collected</div>
            </div>
          </div>
          <div class="bars">
            ${d.months.map((m, i) => {
              const bv = d.billed_series[i] || 0, cv = d.collected_series[i] || 0;
              const bp = Math.max(3, Math.round(bv / mx * 100));
              const cp = Math.max(3, Math.round(cv / mx * 100));
              const rate = bv > 0 ? Math.round(cv / bv * 100) : 0;
              return `
                <div class="bcol">
                  <div class="btip">
                    <div style="font-weight:700;margin-bottom:2px">${esc(m)}</div>
                    <div style="color:var(--indigo-fg)">Billed: ${fmt(bv)}</div>
                    <div style="color:var(--green-fg)">Collected: ${fmt(cv)}</div>
                    <div style="color:var(--text-3)">Rate: ${rate}%</div>
                  </div>
                  <div class="bpair">
                    <div class="bar" style="height:3%;background:var(--indigo)" data-pct="${bp}"></div>
                    <div class="bar" style="height:3%;background:var(--green)" data-pct="${cp}"></div>
                  </div>
                  <span class="blbl">${esc(m)}</span>
                </div>`;
            }).join('')}
          </div>
        </div>
        <div class="metric-strip pin-bottom">
          <div class="metric-chip"><span class="k">6-Month Billed</span><span class="v">${fmt(totalB)}</span></div>
          <div class="metric-chip"><span class="k">6-Month Collected</span><span class="v" style="color:var(--green-fg)">${fmt(totalC)}</span></div>
          <div class="metric-chip"><span class="k">6-Month Gap</span><span class="v" style="color:${totalB-totalC>0.01?'var(--red-fg)':'var(--green-fg)'}">${fmt(Math.max(0, totalB - totalC))}</span></div>
          <div class="metric-chip"><span class="k">Collection Rate</span><span class="v">${Math.round(pct)}%</span></div>
        </div>
      </div>

      <div class="card card-pad fill-card fade-up" style="--d:240ms">
        <div class="sec-hdr">
          <span>Unpaid Bills</span>
          <span class="badge ${d.unpaid_bills.length?'b-red':'b-green'}">${d.unpaid_bills.length ? `${d.unpaid_bills.length} due` : 'All paid'}</span>
        </div>
        ${d.unpaid_bills.length === 0
          ? `<div class="grow" style="display:flex;flex-direction:column;align-items:center;justify-content:center;gap:8px;color:var(--text-3);padding:20px 0">
               <div class="kpi-ico" style="width:40px;height:40px;color:var(--green-fg);background:var(--green-soft)">${ic('check',18)}</div>
               <div style="font-weight:600;color:var(--text)">All caught up!</div>
               <div style="font-size:12px">Zero outstanding balances across your portfolio.</div>
             </div>`
          : `<div class="scroll-list">
              ${d.unpaid_bills.map((b) => `
                <div style="display:flex;justify-content:space-between;align-items:center;padding:12px 14px;border-radius:12px;background:var(--surface-inset);border:1px solid var(--border);cursor:pointer;transition:background 0.14s" onclick="openUnpaidBill(${b.bill_id})">
                  <div style="min-width:0">
                    <div style="font-weight:600">${esc(b.tenant_name)}</div>
                    <div style="font-size:11.5px;color:var(--text-3)">${esc(b.property_name)} · ${esc(b.billing_month)}</div>
                  </div>
                  <div style="font-weight:700;color:var(--red-fg);font-variant-numeric:tabular-nums;margin-left:10px">${fmt(b.balance_remaining)}</div>
                </div>`).join('')}
            </div>`}
        <div class="pin-bottom" style="padding-top:14px;border-top:1px solid var(--divider);display:flex;gap:8px;flex-wrap:wrap">
          ${state.gates.has_props ? `<button type="button" class="btn btn-secondary btn-sm" style="flex:1" onclick="navigate('records')">${ic('records',13)} Open Ledger</button>` : ''}
          ${state.gates.has_active_tenants ? `<button type="button" class="btn btn-primary btn-sm" style="flex:1" onclick="navigate('billing')">${ic('billing',13)} Create Bill</button>` : ''}
        </div>
      </div>
    </div>`;
}
async function openUnpaidBill(billId) {
  try {
    const b = await invoke('get_bill_detail', { bill_id: billId });
    if (!b) return toast('Bill not found', 'var(--red)');
    let meta = null;
    try {
      const rec = await invoke('get_tenant_records', { tenant_id: b.tenant_id });
      if (rec?.tenant) {
        meta = {
          tenant_name: rec.tenant.name,
          tenant_uid: rec.tenant.tenant_uid,
          property_name: rec.tenant.property_name,
        };
      }
    } catch (_) {}
    showBillDetailModal(b, meta);
  } catch (err) {
    toast(String(err), 'var(--red)');
  }
}

// =============================================================================
// Owner Details View
// =============================================================================
function updateOwnerPreview() {
  const g = (id) => (document.getElementById(id)?.value || '').trim();
  const s = (id, v) => { const e = document.getElementById(id); if (e) e.textContent = v; };
  const name = g('ow-name') || 'Owner Name';
  const phone = g('ow-phone');
  const email = g('ow-email');
  const addrParts = [g('ow-addr'), g('ow-city'), g('ow-state'), g('ow-pin'), g('ow-country')].filter(Boolean);
  s('ow-prev-name', name);
  s('ow-prev-contact', [phone, email].filter(Boolean).join(' · ') || 'Phone & email will appear here');
  s('ow-prev-addr', addrParts.join(', ') || 'Property owner address');
  s('ow-prev-dir', g('ow-dir') || state.status?.data_folder || 'Default data folder');
}
function renderOwner() {
  const p = state.profile || {};
  const addrLine = [p.address, p.city, p.state, p.pin, p.country || 'India'].filter(Boolean).join(', ');
  const contactLine = [p.phone, p.email].filter(Boolean).join(' · ');
  return `
    <div class="page-hdr fade-up">
      <div>
        <h1 class="page-title">Owner Details</h1>
        <p class="page-sub">Shown on every Excel ledger, A4 PDF invoice, receipt, and exit settlement</p>
      </div>
    </div>
    <div class="split-main grow">
      <form class="card card-pad fill-card fade-up" style="--d:35ms" onsubmit="saveOwner(event)">
        <div class="sec-hdr"><span>Identity &amp; Contact Information</span><span class="badge b-blue">Live Sync</span></div>
        <div class="grid-2 mb-12">
          <div><label class="field-lbl">Owner Full Name *</label><input id="ow-name" class="input" value="${esc(p.owner_name)}" oninput="updateOwnerPreview()" required /></div>
          <div><label class="field-lbl">Phone Number</label><input id="ow-phone" class="input" value="${esc(p.phone)}" placeholder="+91 98765 43210" oninput="updateOwnerPreview()" /></div>
          <div><label class="field-lbl">Email</label><input id="ow-email" class="input" value="${esc(p.email)}" placeholder="owner@example.com" oninput="updateOwnerPreview()" /></div>
          <div><label class="field-lbl">Street Address</label><input id="ow-addr" class="input" value="${esc(p.address)}" oninput="updateOwnerPreview()" /></div>
          <div><label class="field-lbl">City</label><input id="ow-city" class="input" value="${esc(p.city)}" oninput="updateOwnerPreview()" /></div>
          <div><label class="field-lbl">State</label><input id="ow-state" class="input" value="${esc(p.state)}" oninput="updateOwnerPreview()" /></div>
          <div><label class="field-lbl">Country</label><input id="ow-country" class="input" value="${esc(p.country || 'India')}" oninput="updateOwnerPreview()" /></div>
          <div><label class="field-lbl">PIN / Postal Code</label><input id="ow-pin" class="input" value="${esc(p.pin)}" oninput="updateOwnerPreview()" /></div>
        </div>
        <div class="mb-14">
          <label class="field-lbl">Output Directory (Excel &amp; PDFs)</label>
          <div class="row">
            <input id="ow-dir" class="input" style="flex:1" value="${esc(p.excel_pdf_dir || state.status?.data_folder || '')}" oninput="updateOwnerPreview()" />
            <button type="button" class="btn btn-secondary" onclick="pickModalDir('ow-dir');setTimeout(updateOwnerPreview,250)">${ic('folder',14)} Browse…</button>
          </div>
        </div>
        <div class="metric-strip mb-14">
          <div class="metric-chip"><span class="k">Storage Mode</span><span class="v">100% Offline</span></div>
          <div class="metric-chip"><span class="k">PDF Format</span><span class="v">ISO A4 Glass Pill</span></div>
          <div class="metric-chip"><span class="k">Ledger Engine</span><span class="v">SQLite + Excel</span></div>
        </div>
        <div class="row-between pin-bottom" style="padding-top:14px;border-top:1px solid var(--divider)">
          <button type="button" class="btn btn-tint-red" onclick="confirmDeleteOwner()">${ic('trash',14)} Delete Profile</button>
          <button type="submit" class="btn btn-primary">${ic('check',14)} Save Profile</button>
        </div>
      </form>

      <div class="card card-pad fill-card fade-up" style="--d:70ms">
        <div class="sec-hdr"><span>Live A4 Invoice Preview</span><span class="badge b-gray">Glass Pill</span></div>
        <div class="a4-live-card">
          <div class="a4-glass-hdr">
            <div style="display:flex;align-items:center;gap:10px;min-width:0">
              <div class="a4-mark">A</div>
              <div style="min-width:0">
                <div style="font-size:13.5px;font-weight:700;color:#0F172A">Apex Ledger <span style="color:#1E293B">Pro</span></div>
                <div style="font-size:10px;color:#64748B">Property Accounts | v${esc(state.status?.version || '1.4.0')}</div>
              </div>
            </div>
            <div style="text-align:right;flex-shrink:0">
              <div style="font-size:9px;padding:2px 8px;border-radius:99px;background:#F1F5F9;border:1px solid #E2E8F0;display:inline-block;color:#334155;font-weight:600">INV-00001</div>
              <div style="font-size:11.5px;font-weight:700;color:#0F172A;margin-top:3px">RENT INVOICE</div>
            </div>
          </div>
          <div class="a4-party">
            <span class="tag">FROM (PROPERTY OWNER)</span>
            <span class="nm" id="ow-prev-name">${esc(p.owner_name || 'Owner Name')}</span>
            <span id="ow-prev-contact">${esc(contactLine || 'Phone & email will appear here')}</span>
            <span id="ow-prev-addr" style="color:#64748B">${esc(addrLine || 'Property owner address')}</span>
          </div>
          <div class="a4-party" style="background:#F8FAFC">
            <span class="tag">OUTPUT ARCHIVE FOLDER</span>
            <span id="ow-prev-dir" style="font-size:11px;word-break:break-all;color:#334155">${esc(p.excel_pdf_dir || state.status?.data_folder || 'Default data folder')}</span>
          </div>
          <div class="a4-total-pill">
            <span style="font-size:10px;font-weight:700;color:#CBD5E1;letter-spacing:0.04em">TOTAL PAYABLE</span>
            <span style="font-size:16px;font-weight:700;font-variant-numeric:tabular-nums">Rs.13,000.00</span>
          </div>
        </div>
      </div>
    </div>`;
}
async function saveOwner(e) {
  e.preventDefault();
  const profile = {
    user_id: state.user.id,
    owner_name: document.getElementById('ow-name').value.trim(),
    phone: document.getElementById('ow-phone').value.trim(),
    email: document.getElementById('ow-email').value.trim(),
    address: document.getElementById('ow-addr').value.trim(),
    city: document.getElementById('ow-city').value.trim(),
    state: document.getElementById('ow-state').value.trim(),
    country: document.getElementById('ow-country').value.trim(),
    pin: document.getElementById('ow-pin').value.trim(),
    excel_pdf_dir: document.getElementById('ow-dir').value.trim() || null,
  };
  try {
    await invoke('save_owner_profile', { profile });
    state.profile = profile; state.ownerName = profile.owner_name;
    await refreshGates(); updateSidebar();
    toast('Owner profile saved');
  } catch (err) { toast(String(err), 'var(--red)'); }
}
function confirmDeleteOwner() {
  openModal('Delete Owner Profile', `
    <p class="page-sub mb-14">Removes profile info only. Properties and tenants remain intact.</p>
    <div class="row" style="justify-content:flex-end">
      <button type="button" class="btn btn-secondary" onclick="closeModal()">Cancel</button>
      <button type="button" class="btn btn-danger" onclick="doDeleteOwner()">Delete</button>
    </div>`, { icon: 'trash', sm: true });
}
async function doDeleteOwner() {
  await invoke('delete_owner_profile', { user_id: state.user.id });
  await refreshGates(); closeModal(); toast('Profile deleted', 'var(--amber)');
  await loadPageData('owner'); renderView(); updateSidebar();
}

// =============================================================================
// Properties View
// =============================================================================
function renderProperties() {
  const props = state.properties;
  const totalRent = props.reduce((a, p) => a + Number(p.rent || 0), 0);
  const sharedCnt = props.filter((p) => p.water_available && p.water_meter_type === 'Common').length;
  const elecCnt = props.filter((p) => p.electricity_available).length;
  return `
    <div class="page-hdr fade-up">
      <div>
        <h1 class="page-title">Properties</h1>
        <p class="page-sub">Units, rent baselines, electricity, and shared/individual water metering</p>
      </div>
      <button type="button" class="btn btn-primary" onclick="openPropertyModal(null)">${ic('plus',14)} Add Property</button>
    </div>

    <div class="kpi-grid-4 mb-12">
      <div class="card kpi fade-up" style="--d:20ms"><div class="kpi-top"><span class="kpi-label">Total Units</span><span class="kpi-ico">${ic('properties',13)}</span></div><div class="kpi-val">${props.length}</div></div>
      <div class="card kpi fade-up" style="--d:40ms"><div class="kpi-top"><span class="kpi-label">Monthly Rent Roll</span><span class="kpi-ico" style="color:var(--green-fg);background:var(--green-soft)">${ic('dollar',13)}</span></div><div class="kpi-val" style="color:var(--green-fg)">${fmt(totalRent)}</div></div>
      <div class="card kpi fade-up" style="--d:60ms"><div class="kpi-top"><span class="kpi-label">Shared Water</span><span class="kpi-ico" style="color:var(--blue-fg);background:var(--blue-soft)">${ic('water',13)}</span></div><div class="kpi-val" style="color:var(--blue-fg)">${sharedCnt}</div></div>
      <div class="card kpi fade-up" style="--d:80ms"><div class="kpi-top"><span class="kpi-label">Electricity Metered</span><span class="kpi-ico" style="color:var(--amber-fg);background:var(--amber-soft)">${ic('billing',13)}</span></div><div class="kpi-val" style="color:var(--amber-fg)">${elecCnt}</div></div>
    </div>

    <div class="auto-grid mb-12">
      ${props.map((p, i) => `
        <div class="card interactive card-pad entity-card fade-up" style="--d:${Math.min(i,8)*35}ms" onclick="openPropertyDetail(${p.id})">
          <div>
            <div class="row-between mb-8">
              <div class="row">
                <div class="kpi-ico" style="width:34px;height:34px;border-radius:10px;background:var(--indigo-soft);color:var(--indigo-fg)">${ic('properties',16)}</div>
                <div>
                  <div style="font-size:16px;font-weight:700;letter-spacing:-0.015em">${esc(p.name)}</div>
                  <div style="font-size:11.5px;color:var(--text-3)">${esc(p.property_type==='Apartment'&&p.bhk?`${p.property_type} · ${p.bhk}`:p.property_type)}</div>
                </div>
              </div>
              <div class="row" style="gap:6px" onclick="event.stopPropagation()">
                <button type="button" class="ico-act" title="Edit" onclick="openPropertyModal(${p.id})">${ic('edit',13)}</button>
                <button type="button" class="ico-act red" title="Delete" onclick="confirmDeleteProp(${p.id})">${ic('trash',13)}</button>
              </div>
            </div>
            <div class="page-sub" style="margin-top:6px">${esc(p.address || 'No address added yet')}</div>
          </div>

          <div class="metric-strip">
            <div class="metric-chip"><span class="k">Monthly Rent</span><span class="v" style="color:var(--green-fg)">${fmt(p.rent)}</span></div>
            <div class="metric-chip"><span class="k">Water Meter</span><span class="v">${p.water_available ? (p.water_meter_type==='Common'?'Shared Pump':'Sub-Meter') : 'None'}</span></div>
            <div class="metric-chip"><span class="k">Electricity</span><span class="v">${p.electricity_available ? 'Metered' : 'Disabled'}</span></div>
            <div class="metric-chip"><span class="k">Owner Share</span><span class="v">${p.owner_members} p</span></div>
          </div>
        </div>`).join('')}
    </div>

    <div class="card card-pad fill-card fade-up" style="--d:110ms">
      <div class="sec-hdr" style="flex-shrink:0">
        <span>Portfolio Unit Matrix</span>
        <span class="badge b-gray">${props.length} unit${props.length===1?'':'s'} · ${fmt(totalRent)} / mo</span>
      </div>
      <div class="tbl-scroll">
        <table>
          <thead><tr><th>Property</th><th>Type</th><th>Address</th><th>Water</th><th>Electricity</th><th class="num">Owner</th><th class="num">Rent / Mo</th><th class="num">Actions</th></tr></thead>
          <tbody>
            ${props.length === 0 ? `<tr><td colspan="8" style="text-align:center;color:var(--text-3)">No properties registered yet. Click “Add Property” to begin.</td></tr>` : props.map((p) => `
              <tr>
                <td style="font-weight:600">${esc(p.name)}</td>
                <td><span class="badge b-gray">${esc(p.property_type==='Apartment'&&p.bhk?`${p.property_type} · ${p.bhk}`:p.property_type)}</span></td>
                <td style="color:var(--text-2)">${esc(p.address || '—')}</td>
                <td><span class="badge ${p.water_available?'b-blue':'b-gray'}">${p.water_available ? (p.water_meter_type==='Common'?'Shared':'Sub-Meter') : 'Off'}</span></td>
                <td><span class="badge ${p.electricity_available?'b-amber':'b-gray'}">${p.electricity_available ? 'Enabled' : 'Off'}</span></td>
                <td class="num">${p.owner_members}</td>
                <td class="num" style="font-weight:700;color:var(--green-fg)">${fmt(p.rent)}</td>
                <td class="num" style="white-space:nowrap">
                  <button type="button" class="ico-act" title="View" onclick="openPropertyDetail(${p.id})">${ic('file',12)}</button>
                  <button type="button" class="ico-act" title="Edit" onclick="openPropertyModal(${p.id})">${ic('edit',12)}</button>
                  <button type="button" class="ico-act red" title="Delete" onclick="confirmDeleteProp(${p.id})">${ic('trash',12)}</button>
                </td>
              </tr>`).join('')}
          </tbody>
        </table>
      </div>
    </div>`;
}
function openPropertyModal(id) {
  const p = id ? state.properties.find((x) => x.id === id) : null;
  const isEdit = !!p;
  state.pf = p ? { ...p } : {
    id: 0, user_id: state.user.id, name: '', address: '', property_type: 'Apartment', bhk: '2 BHK',
    area_sqft: null, rate_per_sqft: null, rent: 0, water_available: true, water_meter_type: 'Common',
    electricity_available: true, card_color: '#5E5CE6', owner_members: 2,
  };
  const pr = state.pf;
  openModal(isEdit ? 'Edit Property' : 'Add Property', `
    <form onsubmit="submitProperty(event, ${isEdit})">
      <div class="mb-12"><label class="field-lbl">Property Name *</label><input id="pf-name" class="input" value="${esc(pr.name)}" required /></div>
      <div class="grid-2 mb-12">
        <div><label class="field-lbl">Type</label>${dropdown('pf-type', pr.property_type, PROP_TYPES, (v)=>{ state.pf.property_type=v; togglePropTypeFields(); }, { block:true, left:true })}</div>
        <div id="pf-bhk-wrap" style="${pr.property_type==='Apartment'?'':'display:none'}"><label class="field-lbl">BHK</label>${dropdown('pf-bhk', pr.bhk||'2 BHK', BHK_OPTIONS, (v)=>{ state.pf.bhk=v; }, { block:true, left:true })}</div>
      </div>
      <div id="pf-land-wrap" class="grid-2 mb-12" style="${pr.property_type==='Land'?'':'display:none'}">
        <div><label class="field-lbl">Area (Sq. Ft)</label><input id="pf-area" type="number" step="0.01" class="input" value="${pr.area_sqft ?? ''}" oninput="calcLandRent()" /></div>
        <div><label class="field-lbl">Rate / Sq. Ft (₹)</label><input id="pf-rate" type="number" step="0.01" class="input" value="${pr.rate_per_sqft ?? ''}" oninput="calcLandRent()" /></div>
      </div>
      <div class="mb-12"><label class="field-lbl">Address</label><input id="pf-addr" class="input" value="${esc(pr.address)}" /></div>
      <div class="grid-2 mb-12">
        <div><label class="field-lbl">Monthly Rent (₹) *</label><input id="pf-rent" type="number" step="0.01" class="input" value="${pr.rent || ''}" required /></div>
        <div><label class="field-lbl">Owner Members</label><input id="pf-ownmem" type="number" min="0" class="input" value="${pr.owner_members ?? 2}" /></div>
      </div>
      <div class="mb-12"><label class="field-lbl">Water Meter Type</label>${dropdown('pf-wtype', pr.water_meter_type, WATER_METERS, (v)=>{ state.pf.water_meter_type=v; }, { block:true, left:true })}</div>
      <div class="grid-2 mb-14">
        <div class="switch-row" onclick="state.pf.water_available=!state.pf.water_available;this.querySelector('.switch').classList.toggle('on',state.pf.water_available)"><span>Water Available</span><div class="switch ${pr.water_available?'on':''}"></div></div>
        <div class="switch-row" onclick="state.pf.electricity_available=!state.pf.electricity_available;this.querySelector('.switch').classList.toggle('on',state.pf.electricity_available)"><span>Electricity</span><div class="switch ${pr.electricity_available?'on':''}"></div></div>
      </div>
      <div class="row" style="justify-content:flex-end">
        <button type="button" class="btn btn-secondary" onclick="closeModal()">Cancel</button>
        <button type="submit" class="btn btn-primary">${isEdit?'Save Changes':'Register Property'}</button>
      </div>
    </form>`, { icon: 'properties' });
}
function togglePropTypeFields() {
  const t = state.pf.property_type;
  const b = document.getElementById('pf-bhk-wrap'), l = document.getElementById('pf-land-wrap');
  if (b) b.style.display = t === 'Apartment' ? '' : 'none';
  if (l) l.style.display = t === 'Land' ? '' : 'none';
}
function calcLandRent() {
  const a = parseFloat(document.getElementById('pf-area').value) || 0;
  const r = parseFloat(document.getElementById('pf-rate').value) || 0;
  if (a > 0 && r > 0) document.getElementById('pf-rent').value = (a * r).toFixed(2);
}
async function submitProperty(e, isEdit) {
  e.preventDefault();
  const type = state.pf.property_type;
  const property = {
    id: state.pf.id, user_id: state.user.id,
    name: document.getElementById('pf-name').value.trim(),
    address: document.getElementById('pf-addr').value.trim(),
    property_type: type,
    bhk: type === 'Apartment' ? (state.pf.bhk || '2 BHK') : null,
    area_sqft: type === 'Land' ? (parseFloat(document.getElementById('pf-area').value) || null) : null,
    rate_per_sqft: type === 'Land' ? (parseFloat(document.getElementById('pf-rate').value) || null) : null,
    rent: parseFloat(document.getElementById('pf-rent').value) || 0,
    water_available: !!state.pf.water_available,
    water_meter_type: state.pf.water_meter_type || 'Common',
    electricity_available: !!state.pf.electricity_available,
    card_color: '#5E5CE6',
    owner_members: parseInt(document.getElementById('pf-ownmem').value, 10) || 0,
  };
  try {
    await invoke('save_property_cmd', { property, is_edit: isEdit });
    closeModal(); await refreshGates(); await loadPageData('properties');
    updateSidebar(); renderView();
    toast(isEdit ? 'Property updated' : 'Property registered');
  } catch (err) { toast(String(err), 'var(--red)'); }
}
function openPropertyDetail(id) {
  const p = state.properties.find((x) => x.id === id);
  if (!p) return;
  openModal(p.name, `
    <div class="grid-2" style="font-size:13px;gap:14px">
      <div><div class="field-lbl">Type</div>${esc(p.property_type)}${p.bhk?` · ${esc(p.bhk)}`:''}</div>
      <div><div class="field-lbl">Monthly Rent</div><span style="color:var(--green-fg);font-weight:700">${fmt(p.rent)}</span></div>
      <div><div class="field-lbl">Address</div>${esc(p.address || '—')}</div>
      <div><div class="field-lbl">Water Meter</div>${esc(p.water_meter_type)}</div>
      <div><div class="field-lbl">Owner Members</div>${p.owner_members}</div>
      <div><div class="field-lbl">Electricity</div>${p.electricity_available?'Enabled':'Disabled'}</div>
    </div>`, { icon: 'properties', sm: true });
}
function confirmDeleteProp(id) {
  const p = state.properties.find((x) => x.id === id);
  openModal('Delete Property', `
    <p class="page-sub mb-14">Delete <b>${esc(p?.name || 'property')}</b>? Linked tenants may be affected.</p>
    <div class="row" style="justify-content:flex-end">
      <button type="button" class="btn btn-secondary" onclick="closeModal()">Cancel</button>
      <button type="button" class="btn btn-danger" onclick="doDeleteProp(${id})">Delete</button>
    </div>`, { icon: 'trash', sm: true });
}
async function doDeleteProp(id) {
  try {
    await invoke('delete_property_cmd', { property_id: id });
    closeModal(); await refreshGates(); await loadPageData('properties');
    updateSidebar(); renderView(); toast('Property deleted', 'var(--amber)');
  } catch (e) { toast(String(e), 'var(--red)'); }
}

// =============================================================================
// Tenants View
// =============================================================================
function renderTenants() {
  const list = state.tenants;
  const activeRent = list.filter((t) => t.is_active).reduce((a, t) => a + Number(t.monthly_rent || 0), 0);
  const totalDep = list.reduce((a, t) => a + Number(t.security_deposit || 0), 0);
  const totalOcc = list.filter((t) => t.is_active).reduce((a, t) => a + Number(t.occupants_count || 0), 0);
  return `
    <div class="page-hdr fade-up">
      <div>
        <h1 class="page-title">Tenants</h1>
        <p class="page-sub">Single-occupancy enforcement, auto TNT-##### UID, and instant Excel ledger setup</p>
      </div>
      <div class="hdr-right">
        <div class="switch-row" style="padding:0 6px" onclick="state.showInactiveTenants=!state.showInactiveTenants;loadPageData('tenants').then(renderView)">
          <span style="font-size:12.5px;color:var(--text-2)">Show Inactive</span>
          <div class="switch ${state.showInactiveTenants?'on':''}"></div>
        </div>
        <button type="button" class="btn btn-primary" onclick="openTenantModal(null)">${ic('plus',14)} Register Tenant</button>
      </div>
    </div>

    <div class="kpi-grid-4 mb-12">
      <div class="card kpi fade-up" style="--d:20ms"><div class="kpi-top"><span class="kpi-label">Listed Tenants</span><span class="kpi-ico">${ic('tenants',13)}</span></div><div class="kpi-val">${list.length}</div></div>
      <div class="card kpi fade-up" style="--d:40ms"><div class="kpi-top"><span class="kpi-label">Active Rent Roll</span><span class="kpi-ico" style="color:var(--green-fg);background:var(--green-soft)">${ic('dollar',13)}</span></div><div class="kpi-val" style="color:var(--green-fg)">${fmt(activeRent)}</div></div>
      <div class="card kpi fade-up" style="--d:60ms"><div class="kpi-top"><span class="kpi-label">Deposits Held</span><span class="kpi-ico" style="color:var(--violet-fg);background:var(--violet-soft)">${ic('folder',13)}</span></div><div class="kpi-val" style="color:var(--violet-fg)">${fmt(totalDep)}</div></div>
      <div class="card kpi fade-up" style="--d:80ms"><div class="kpi-top"><span class="kpi-label">Active Occupants</span><span class="kpi-ico" style="color:var(--blue-fg);background:var(--blue-soft)">${ic('owner',13)}</span></div><div class="kpi-val" style="color:var(--blue-fg)">${totalOcc}</div></div>
    </div>

    <div class="auto-grid mb-12">
      ${list.map((t, i) => `
        <div class="card interactive card-pad entity-card fade-up" style="--d:${Math.min(i,8)*35}ms" onclick="openTenantDetail(${t.id})">
          <div>
            <div class="row-between mb-8">
              <div class="row">
                <div class="kpi-ico" style="width:34px;height:34px;border-radius:10px;background:var(--green-soft);color:var(--green-fg);font-weight:700;font-size:14px">${esc((t.name||'?').charAt(0).toUpperCase())}</div>
                <div>
                  <div class="row" style="gap:8px">
                    <span style="font-size:16px;font-weight:700;letter-spacing:-0.015em">${esc(t.name)}</span>
                    <span class="badge ${t.is_active?'b-green':'b-red'}">${t.is_active?'Active':'Inactive'}</span>
                  </div>
                  <div style="font-size:11.5px;color:var(--text-3)">${esc(t.property_name)} · ${esc(t.tenant_uid)}</div>
                </div>
              </div>
              <div class="row" style="gap:6px" onclick="event.stopPropagation()">
                <button type="button" class="ico-act" title="Edit" onclick="openTenantModal(${t.id})">${ic('edit',13)}</button>
                <button type="button" class="ico-act indigo" title="Toggle Active" onclick="toggleTenant(${t.id},${t.property_id},${!t.is_active})">${ic('power',13)}</button>
                <button type="button" class="ico-act red" title="Delete Tenant" onclick="confirmDeleteTenant(${t.id})">${ic('trash',13)}</button>
              </div>
            </div>
            <div class="page-sub" style="margin-top:6px">${esc(t.phone || 'No phone saved')} · ${esc(t.water_meter_type)} water</div>
          </div>

          <div class="metric-strip">
            <div class="metric-chip"><span class="k">Monthly Rent</span><span class="v" style="color:var(--green-fg)">${fmt(t.monthly_rent)}</span></div>
            <div class="metric-chip"><span class="k">Deposit</span><span class="v" style="color:var(--violet-fg)">${fmt(t.security_deposit)}</span></div>
            <div class="metric-chip"><span class="k">Occupants</span><span class="v">${t.occupants_count} p</span></div>
            <div class="metric-chip"><span class="k">Entry</span><span class="v">${esc(fmtDate(t.entry_date) || '—')}</span></div>
          </div>
        </div>`).join('')}
    </div>

    <div class="card card-pad fill-card fade-up" style="--d:110ms">
      <div class="sec-hdr" style="flex-shrink:0">
        <span>Lease &amp; Occupancy Directory</span>
        <span class="badge b-gray">${list.length} record${list.length===1?'':'s'} · ${fmt(totalDep)} held</span>
      </div>
      <div class="tbl-scroll">
        <table>
          <thead><tr><th>UID</th><th>Tenant</th><th>Property</th><th>Entry Date</th><th class="num">Persons</th><th class="num">Deposit</th><th class="num">Rent / Mo</th><th>Status</th><th class="num">Quick Actions</th></tr></thead>
          <tbody>
            ${list.length === 0 ? `<tr><td colspan="9" style="text-align:center;color:var(--text-3)">No tenants found.</td></tr>` : list.map((t) => `
              <tr>
                <td style="color:var(--text-3);font-variant-numeric:tabular-nums">${esc(t.tenant_uid)}</td>
                <td style="font-weight:600">${esc(t.name)}</td>
                <td>${esc(t.property_name)}</td>
                <td style="color:var(--text-2)">${esc(fmtDate(t.entry_date) || '—')}</td>
                <td class="num">${t.occupants_count}</td>
                <td class="num" style="color:var(--violet-fg)">${fmt(t.security_deposit)}</td>
                <td class="num" style="font-weight:700;color:var(--green-fg)">${fmt(t.monthly_rent)}</td>
                <td><span class="badge ${t.is_active?'b-green':'b-red'}">${t.is_active?'Active':'Exited'}</span></td>
                <td class="num" style="white-space:nowrap">
                  <button type="button" class="btn btn-secondary btn-sm" style="height:26px;padding:0 9px;font-size:11px" onclick="state.recTenantId=${t.id};navigate('records')">Ledger</button>
                  ${t.is_active ? `<button type="button" class="btn btn-tint-indigo btn-sm" style="height:26px;padding:0 9px;font-size:11px" onclick="state.billTenantId=${t.id};navigate('billing')">Bill</button>` : ''}
                </td>
              </tr>`).join('')}
          </tbody>
        </table>
      </div>
    </div>`;
}
function openTenantModal(id) {
  const t = id ? state.tenants.find((x) => x.id === id) : null;
  const isEdit = !!t;
  state.tf = t ? { ...t } : {
    id: 0, user_id: state.user.id, property_id: state.properties[0]?.id || 0,
    tenant_uid: '', name: '', phone: '', permanent_address: '',
    security_deposit: 0, monthly_rent: state.properties[0]?.rent || 0,
    entry_date: todayISO(), occupants_count: 1, is_active: true,
  };
  const tf = state.tf;
  const propItems = state.properties.map((p) => ({ value: String(p.id), label: `${p.name} (${fmt(p.rent)})` }));
  openModal(isEdit ? 'Edit Tenant' : 'Register Tenant', `
    <form onsubmit="submitTenant(event, ${isEdit})">
      <div class="mb-12"><label class="field-lbl">Property *</label>${dropdown('tf-prop', String(tf.property_id), propItems, (v)=>{
        state.tf.property_id = parseInt(v,10);
        const found = state.properties.find((p)=>p.id===state.tf.property_id);
        if (found) document.getElementById('tf-rent').value = found.rent;
      }, { block:true, left:true, disabled:isEdit })}</div>
      <div class="grid-2 mb-12">
        <div><label class="field-lbl">Tenant Name *</label><input id="tf-name" class="input" value="${esc(tf.name)}" required /></div>
        <div><label class="field-lbl">Phone</label><input id="tf-phone" class="input" value="${esc(tf.phone)}" /></div>
      </div>
      <div class="mb-12"><label class="field-lbl">Permanent Address</label><input id="tf-addr" class="input" value="${esc(tf.permanent_address)}" /></div>
      <div class="grid-2 mb-12">
        <div><label class="field-lbl">Monthly Rent (₹)</label><input id="tf-rent" type="number" step="0.01" class="input" value="${tf.monthly_rent}" required /></div>
        <div><label class="field-lbl">Security Deposit (₹)</label><input id="tf-dep" type="number" step="0.01" class="input" value="${tf.security_deposit}" /></div>
      </div>
      <div class="grid-2 mb-14">
        <div><label class="field-lbl">Entry Date (DD/MM/YYYY)</label>${dateInputHtml('tf-date', tf.entry_date)}</div>
        <div><label class="field-lbl">Occupants</label><input id="tf-occ" type="number" min="1" class="input" value="${tf.occupants_count || 1}" /></div>
      </div>
      <div class="row" style="justify-content:flex-end">
        <button type="button" class="btn btn-secondary" onclick="closeModal()">Cancel</button>
        <button type="submit" class="btn btn-primary">${isEdit?'Save Changes':'Register Tenant'}</button>
      </div>
    </form>`, { icon: 'tenants' });
}
async function submitTenant(e, isEdit) {
  e.preventDefault();
  let entryDate;
  try { entryDate = readDateISO('tf-date'); } catch (err) { return toast(err.message, 'var(--red)'); }
  const prop = state.properties.find((p) => p.id === state.tf.property_id) || {};
  const tenant = {
    id: state.tf.id, user_id: state.user.id, property_id: state.tf.property_id,
    tenant_uid: state.tf.tenant_uid || '',
    name: document.getElementById('tf-name').value.trim(),
    phone: document.getElementById('tf-phone').value.trim(),
    permanent_address: document.getElementById('tf-addr').value.trim(),
    security_deposit: parseFloat(document.getElementById('tf-dep').value) || 0,
    monthly_rent: parseFloat(document.getElementById('tf-rent').value) || 0,
    entry_date: entryDate,
    exit_date: state.tf.exit_date || null,
    occupants_count: parseInt(document.getElementById('tf-occ').value, 10) || 1,
    is_active: isEdit ? !!state.tf.is_active : true,
    property_name: prop.name || '', property_address: prop.address || '', water_meter_type: prop.water_meter_type || 'Common',
  };
  try {
    await invoke('save_tenant_cmd', { tenant, is_edit: isEdit });
    closeModal(); await refreshGates(); await loadPageData('tenants');
    updateSidebar(); renderView();
    toast(isEdit ? 'Tenant updated' : 'Tenant registered & ledger created');
  } catch (err) { toast(String(err), 'var(--red)'); }
}
async function toggleTenant(tid, pid, activate) {
  try {
    await invoke('toggle_tenant_active_cmd', { tenant_id: tid, property_id: pid, activate });
    await refreshGates(); await loadPageData('tenants'); updateSidebar(); renderView();
    toast('Tenant status updated');
  } catch (e) { toast(String(e), 'var(--red)'); }
}
function openTenantDetail(id) {
  const t = state.tenants.find((x) => x.id === id);
  if (!t) return;
  openModal(t.name, `
    <div class="grid-2" style="font-size:13px;gap:14px">
      <div><div class="field-lbl">UID</div>${esc(t.tenant_uid)}</div>
      <div><div class="field-lbl">Status</div><span class="badge ${t.is_active?'b-green':'b-red'}">${t.is_active?'Active':'Inactive'}</span></div>
      <div><div class="field-lbl">Property</div>${esc(t.property_name)}</div>
      <div><div class="field-lbl">Phone</div>${esc(t.phone || '—')}</div>
      <div><div class="field-lbl">Rent</div><span style="color:var(--green-fg);font-weight:700">${fmt(t.monthly_rent)}</span></div>
      <div><div class="field-lbl">Deposit</div>${fmt(t.security_deposit)}</div>
      <div><div class="field-lbl">Entry Date</div>${esc(fmtDate(t.entry_date))}</div>
      <div><div class="field-lbl">Occupants</div>${t.occupants_count}</div>
    </div>`, { icon: 'tenants', sm: true });
}
function confirmDeleteTenant(id) {
  const t = state.tenants.find((x) => x.id === id);
  openModal('Delete Tenant', `
    <div class="banner banner-red">Permanently delete <b>${esc(t?.name || 'tenant')}</b>, all bills, payments, and generated files?</div>
    <div class="row" style="justify-content:flex-end">
      <button type="button" class="btn btn-secondary" onclick="closeModal()">Cancel</button>
      <button type="button" class="btn btn-danger" onclick="doDeleteTenant(${id})">Delete Everything</button>
    </div>`, { icon: 'trash', sm: true });
}
async function doDeleteTenant(id) {
  try {
    await invoke('delete_tenant_cmd', { user_id: state.user.id, tenant_id: id });
    closeModal(); await refreshGates(); await loadPageData('tenants'); updateSidebar(); renderView();
    toast('Tenant deleted', 'var(--amber)');
  } catch (e) { toast(String(e), 'var(--red)'); }
}

// =============================================================================
// Water Record View (Balanced 2-Column + Live Stepper + In-Place Updates)
// =============================================================================
function calcWaterLive() {
  const f = state.waterForm, ctx = state.waterCtx;
  if (!f || !ctx) return { units:0, total:0, heads:1, perHead:0 };
  const units = Math.max(0, (Number(f.pres_reading)||0) - (Number(f.prev_reading)||0));
  const total = units * (Number(f.rate_elec)||0);
  const tSum = ctx.tenants.reduce((a, t) => a + (Number(f.tenant_families[String(t.id)])||0), 0);
  const eSum = (f.extra_persons||[]).reduce((a, e) => a + (Number(e.headcount)||0), 0);
  const heads = Math.max(1, (Number(f.owner_family)||0) + tSum + eSum);
  return { units, total, heads, perHead: total / heads };
}
function updateWaterNums() {
  const c = calcWaterLive();
  const s = (id, v) => { const e = document.getElementById(id); if (e) e.textContent = v; };
  s('w-units', c.units.toFixed(1));
  s('w-total', fmt(c.total));
  s('w-heads', c.heads);
  s('w-perhead', fmt(c.perHead));
  s('w-sum-units', c.units.toFixed(1));
  s('w-sum-total', fmt(c.total));
  s('w-sum-ph', fmt(c.perHead));
  s('w-cnt-owner', state.waterForm.owner_family);
  s('w-ownshare', fmt(state.waterForm.owner_family * c.perHead));
  for (const t of (state.waterCtx?.tenants || [])) {
    const fam = Number(state.waterForm.tenant_families[String(t.id)]) || 0;
    s(`w-cnt-${t.id}`, fam);
    s(`w-tshare-${t.id}`, fmt(fam * c.perHead));
  }
  (state.waterForm.extra_persons || []).forEach((ep, i) => s(`w-eshare-${i}`, fmt(ep.headcount * c.perHead)));
}
function stepWaterParty(key, delta) {
  if (key === 'owner') state.waterForm.owner_family = Math.max(0, (state.waterForm.owner_family||0) + delta);
  else state.waterForm.tenant_families[key] = Math.max(0, (Number(state.waterForm.tenant_families[key])||0) + delta);
  updateWaterNums();
}
function renderWater() {
  const ctx = state.waterCtx, f = state.waterForm;
  if (!ctx || !f) return `<div class="page-sub">Loading water record…</div>`;
  const c = calcWaterLive();
  return `
    <div class="page-hdr fade-up">
      <div>
        <h1 class="page-title">Water Record</h1>
        <p class="page-sub">Split shared campus pump electricity fairly by live headcount</p>
      </div>
      <div class="hdr-right">
        ${dropdown('w-month', state.waterMonth, monthOptions(), (v) => loadWater(v).then(renderView))}
        <button type="button" class="btn btn-secondary" onclick="openExternal('${esc(ctx.master_water_path)}')">${ic('ext',14)} Open Excel</button>
      </div>
    </div>

    <div class="kpi-grid-4 mb-14">
      <div class="card kpi fade-up" style="--d:25ms"><span class="kpi-label">Units Consumed</span><div class="kpi-val" id="w-units" style="color:var(--blue-fg)">${c.units.toFixed(1)}</div></div>
      <div class="card kpi fade-up" style="--d:50ms"><span class="kpi-label">Total Water Bill</span><div class="kpi-val" id="w-total" style="color:var(--amber-fg)">${fmt(c.total)}</div></div>
      <div class="card kpi fade-up" style="--d:75ms"><span class="kpi-label">Total Persons</span><div class="kpi-val" id="w-heads">${c.heads}</div></div>
      <div class="card kpi fade-up" style="--d:100ms"><span class="kpi-label">Cost Per Head</span><div class="kpi-val" id="w-perhead" style="color:var(--green-fg)">${fmt(c.perHead)}</div></div>
    </div>

    <div class="split-main grow">
      <div class="card card-pad fill-card fade-up" style="--d:130ms">
        <div class="sec-hdr">
          <span>Headcount Allocation</span>
          <button type="button" class="btn btn-secondary btn-sm" onclick="openExtraPersonModal()">${ic('plus',13)} Extra Occupant</button>
        </div>
        <div class="tbl-scroll mb-12">
          <table>
            <thead><tr><th>Party</th><th>Unit</th><th class="num">Persons</th><th class="num">Share</th></tr></thead>
            <tbody>
              <tr>
                <td style="font-weight:600">${esc(ctx.owner_name)}</td>
                <td><span class="badge b-orange">Owner</span></td>
                <td class="num"><div class="stepper"><button type="button" onclick="stepWaterParty('owner',-1)">−</button><span id="w-cnt-owner">${f.owner_family}</span><button type="button" onclick="stepWaterParty('owner',1)">+</button></div></td>
                <td class="num" id="w-ownshare" style="font-weight:600;color:var(--amber-fg)">${fmt(f.owner_family*c.perHead)}</td>
              </tr>
              ${ctx.tenants.map((t) => {
                const fam = f.tenant_families[String(t.id)] ?? t.occupants_count;
                return `
                  <tr>
                    <td style="font-weight:600">${esc(t.name)}</td>
                    <td><span class="badge b-gray">${esc(t.property_name)}</span></td>
                    <td class="num"><div class="stepper"><button type="button" onclick="stepWaterParty('${t.id}',-1)">−</button><span id="w-cnt-${t.id}">${fam}</span><button type="button" onclick="stepWaterParty('${t.id}',1)">+</button></div></td>
                    <td class="num" id="w-tshare-${t.id}" style="font-weight:600;color:var(--green-fg)">${fmt(fam*c.perHead)}</td>
                  </tr>`;
              }).join('')}
              ${f.extra_persons.map((ep, i) => `
                <tr>
                  <td>${esc(ep.name)}</td>
                  <td><span class="badge b-amber">Extra</span></td>
                  <td class="num">${ep.headcount} <button type="button" class="ico-act red" style="width:24px;height:24px;margin-left:6px" onclick="state.waterForm.extra_persons.splice(${i},1);renderView()">✕</button></td>
                  <td class="num" id="w-eshare-${i}">${fmt(ep.headcount*c.perHead)}</td>
                </tr>`).join('')}
            </tbody>
          </table>
        </div>
        <div class="pin-bottom">
          <div class="mb-12">
            <label class="field-lbl">Remarks</label>
            <input class="input" value="${esc(f.remarks)}" oninput="state.waterForm.remarks=this.value" placeholder="Optional meter note or adjustment remark" />
          </div>
          <div class="metric-strip">
            <div class="metric-chip"><span class="k">Formula</span><span class="v" style="font-weight:600;font-size:12px">Units × Rate ÷ Persons</span></div>
            <div class="metric-chip"><span class="k">Billing Cycle</span><span class="v">${esc(state.waterMonth)}</span></div>
            <div class="metric-chip"><span class="k">Saved Status</span><span class="v" style="color:${ctx.record?'var(--green-fg)':'var(--amber-fg)'}">${ctx.record?'Saved':'Draft'}</span></div>
          </div>
        </div>
      </div>

      <div class="card card-pad fill-card fade-up" style="--d:160ms">
        <div class="sec-hdr">Meter Readings</div>
        <div class="mb-12"><label class="field-lbl">Reading Date (DD/MM/YYYY)</label>${dateInputHtml('w-date', f.reading_date, 'water')}</div>
        <div class="grid-2 mb-12">
          <div><label class="field-lbl">Previous Reading</label><input type="number" step="0.01" class="input" value="${f.prev_reading}" oninput="state.waterForm.prev_reading=parseFloat(this.value)||0;updateWaterNums()" /></div>
          <div><label class="field-lbl">Present Reading</label><input type="number" step="0.01" class="input" value="${f.pres_reading}" oninput="state.waterForm.pres_reading=parseFloat(this.value)||0;updateWaterNums()" /></div>
        </div>
        <div class="mb-14"><label class="field-lbl">Rate per Unit (₹)</label><input type="number" step="0.01" class="input" value="${f.rate_elec}" oninput="state.waterForm.rate_elec=parseFloat(this.value)||0;updateWaterNums()" /></div>
        <div class="metric-strip mb-14">
          <div class="metric-chip"><span class="k">Net Units</span><span class="v" style="color:var(--blue-fg)" id="w-sum-units">${c.units.toFixed(1)}</span></div>
          <div class="metric-chip"><span class="k">Campus Total</span><span class="v" style="color:var(--amber-fg)" id="w-sum-total">${fmt(c.total)}</span></div>
          <div class="metric-chip"><span class="k">Per Head</span><span class="v" style="color:var(--green-fg)" id="w-sum-ph">${fmt(c.perHead)}</span></div>
        </div>
        <div class="pin-bottom">
          <button type="button" class="btn btn-primary btn-full" onclick="saveWater()">${ic('check',14)} Save &amp; Update Excel</button>
        </div>
      </div>
    </div>`;
}
function openExtraPersonModal() {
  openModal('Extra Occupant (One-Off)', `
    <div class="mb-12"><label class="field-lbl">Label / Name</label><input id="ep-name" class="input" placeholder="e.g. Renovation Crew" /></div>
    <div class="mb-14"><label class="field-lbl">Headcount</label><input id="ep-cnt" type="number" min="1" class="input" value="1" /></div>
    <div class="row" style="justify-content:flex-end">
      <button type="button" class="btn btn-secondary" onclick="closeModal()">Cancel</button>
      <button type="button" class="btn btn-primary" onclick="addExtraPerson()">Add</button>
    </div>`, { icon: 'water', sm: true });
}
function addExtraPerson() {
  state.waterForm.extra_persons.push({
    name: document.getElementById('ep-name').value.trim() || 'Extra Occupant',
    headcount: parseInt(document.getElementById('ep-cnt').value, 10) || 1,
  });
  closeModal(); renderView();
}
async function saveWater() {
  const f = state.waterForm;
  try {
    await invoke('save_water_record', {
      input: {
        user_id: state.user.id, billing_month: state.waterMonth, reading_date: f.reading_date,
        prev_reading: Number(f.prev_reading)||0, pres_reading: Number(f.pres_reading)||0, rate_elec: Number(f.rate_elec)||0,
        owner_family: parseInt(f.owner_family, 10)||0, tenant_families: f.tenant_families,
        extra_persons: f.extra_persons, remarks: f.remarks,
      }
    });
    toast('Water record saved & Master Excel updated');
    await loadWater(state.waterMonth); renderView();
  } catch (e) { toast(String(e), 'var(--red)'); }
}

// =============================================================================
// Billing Terminal (Balanced 2-Column + Live Invoice Summary)
// =============================================================================
function calcBillLive() {
  const f = state.billForm, ctx = state.billCtx;
  if (!f || !ctx) return { eUnits:0, eTot:0, wTot:0, disc:0, cur:0, prevDue:0, grand:0, isCommon:true };
  const isCommon = ctx.tenant.water_meter_type === 'Common';
  const eUnits = Math.max(0, (Number(f.elec_pres)||0) - (Number(f.elec_prev)||0));
  const eTot = eUnits * (Number(f.elec_rate)||0);
  let wTot = 0;
  if (isCommon) {
    const rpp = ctx.water_record ? ctx.water_record.rate_per_person : 0;
    wTot = ((ctx.tenant_family||1) + (Number(f.guests)||0)) * rpp;
  } else {
    wTot = Math.max(0, (Number(f.water_pres)||0) - (Number(f.water_prev)||0)) * (Number(f.water_rate)||0);
  }
  const disc = (Number(f.disc_rent)||0) + (Number(f.disc_elec)||0) + (Number(f.disc_water)||0) + (Number(f.disc_misc)||0);
  const cur = Math.max(0, (Number(f.base_rent)||0) + eTot + wTot - disc);
  const prevDue = ctx.running_balance || 0;
  return { eUnits, eTot, wTot, disc, cur, prevDue, grand: Math.max(0, cur + prevDue), isCommon };
}
function updateBillNums() {
  const c = calcBillLive();
  const s = (id, v) => { const e = document.getElementById(id); if (e) e.textContent = v; };
  s('b-sum-rent', fmt(state.billForm.base_rent));
  s('b-sum-elbl', `Electricity (${c.eUnits.toFixed(0)} u)`);
  s('b-sum-elec', fmt(c.eTot));
  s('b-sum-water', fmt(c.wTot));
  s('b-sum-disc', '−' + fmt(c.disc));
  s('b-sum-cur', fmt(c.cur));
  s('b-sum-grand', fmt(c.grand));
  s('b-guests-val', state.billForm.guests);
}
function renderBilling() {
  const ctx = state.billCtx, f = state.billForm;
  const c = calcBillLive();
  const tenantItems = state.tenants.map((t) => ({ value: String(t.id), label: `${t.name} · ${t.property_name}` }));
  return `
    <div class="page-hdr fade-up">
      <div>
        <h1 class="page-title">Billing</h1>
        <p class="page-sub">Generate invoice, update Excel ledger, and export dual A4 Glass Pill PDFs</p>
      </div>
      <div class="hdr-right">
        ${dropdown('b-tenant', String(state.billTenantId || ''), tenantItems, (v)=>{ state.billTenantId=parseInt(v,10); loadBillingCtx().then(renderView); })}
        ${dropdown('b-month', state.billMonth, monthOptions(), (v)=>{ state.billMonth=v; loadBillingCtx().then(renderView); })}
      </div>
    </div>

    ${!ctx ? `<div class="card card-pad page-sub">Select an active tenant to generate a bill.</div>` : `
      ${c.isCommon && !ctx.water_record ? `
        <div class="banner banner-amber fade-up" style="--d:25ms">
          <span>No shared Water Record saved for <b>${esc(state.billMonth)}</b> yet. Save it first to auto-pull per-head share.</span>
          <button type="button" class="btn btn-secondary btn-sm" onclick="state.waterMonth='${esc(state.billMonth)}';navigate('water')">Open Water Record →</button>
        </div>` : ''}

      <div class="split-main grow">
        <div class="card card-pad fill-card fade-up" style="--d:60ms">
          <div class="sec-hdr">Rent &amp; Electricity Sub-Meter</div>
          <div class="grid-3 mb-14">
            <div><label class="field-lbl">Bill Date (DD/MM/YYYY)</label>${dateInputHtml('b-date', f.bill_date, 'bill')}</div>
            <div><label class="field-lbl">Base Rent (₹)</label><input type="number" step="0.01" class="input" value="${f.base_rent}" oninput="state.billForm.base_rent=parseFloat(this.value)||0;updateBillNums()" /></div>
            <div><label class="field-lbl">Previous Due</label><input class="input" value="${fmt(c.prevDue)}" disabled /></div>
          </div>
          <div class="grid-3 mb-14">
            <div><label class="field-lbl">Prev Reading</label><input type="number" step="0.01" class="input" value="${f.elec_prev}" oninput="state.billForm.elec_prev=parseFloat(this.value)||0;updateBillNums()" /></div>
            <div><label class="field-lbl">Current Reading</label><input type="number" step="0.01" class="input" value="${f.elec_pres}" oninput="state.billForm.elec_pres=parseFloat(this.value)||0;updateBillNums()" /></div>
            <div><label class="field-lbl">Rate / Unit (₹)</label><input type="number" step="0.01" class="input" value="${f.elec_rate}" oninput="state.billForm.elec_rate=parseFloat(this.value)||0;updateBillNums()" /></div>
          </div>

          <div class="sec-hdr sec-divider">${c.isCommon ? 'Shared Campus Water' : 'Individual Water Meter'}</div>
          ${c.isCommon ? `
            <div class="grid-3 mb-14">
              <div><label class="field-lbl">Family Members</label><input class="input" value="${ctx.tenant_family}" disabled /></div>
              <div><label class="field-lbl">Rate / Head (₹)</label><input class="input" value="${ctx.water_record ? ctx.water_record.rate_per_person.toFixed(2) : '0.00'}" disabled /></div>
              <div><label class="field-lbl">Guests This Month</label><div class="stepper" style="width:100%;justify-content:space-between;height:36px"><button type="button" onclick="state.billForm.guests=Math.max(0,(state.billForm.guests||0)-1);updateBillNums()">−</button><span id="b-guests-val">${f.guests}</span><button type="button" onclick="state.billForm.guests=(state.billForm.guests||0)+1;updateBillNums()">+</button></div></div>
            </div>
          ` : `
            <div class="grid-3 mb-14">
              <div><label class="field-lbl">Water Prev</label><input type="number" step="0.01" class="input" value="${f.water_prev}" oninput="state.billForm.water_prev=parseFloat(this.value)||0;updateBillNums()" /></div>
              <div><label class="field-lbl">Water Pres</label><input type="number" step="0.01" class="input" value="${f.water_pres}" oninput="state.billForm.water_pres=parseFloat(this.value)||0;updateBillNums()" /></div>
              <div><label class="field-lbl">Rate / Unit (₹)</label><input type="number" step="0.01" class="input" value="${f.water_rate}" oninput="state.billForm.water_rate=parseFloat(this.value)||0;updateBillNums()" /></div>
            </div>`}

          <div class="sec-hdr sec-divider">Concessions &amp; Notes</div>
          <div class="grid-4 mb-12">
            <div><label class="field-lbl">Rent Conc.</label><input type="number" step="0.01" class="input" value="${f.disc_rent}" oninput="state.billForm.disc_rent=parseFloat(this.value)||0;updateBillNums()" /></div>
            <div><label class="field-lbl">Elec. Disc.</label><input type="number" step="0.01" class="input" value="${f.disc_elec}" oninput="state.billForm.disc_elec=parseFloat(this.value)||0;updateBillNums()" /></div>
            <div><label class="field-lbl">Water Disc.</label><input type="number" step="0.01" class="input" value="${f.disc_water}" oninput="state.billForm.disc_water=parseFloat(this.value)||0;updateBillNums()" /></div>
            <div><label class="field-lbl">Other Misc</label><input type="number" step="0.01" class="input" value="${f.disc_misc}" oninput="state.billForm.disc_misc=parseFloat(this.value)||0;updateBillNums()" /></div>
          </div>
          <div class="grid-2 mb-8">
            <div><label class="field-lbl">Discount Reason</label><input class="input" value="${esc(f.disc_reason)}" oninput="state.billForm.disc_reason=this.value" /></div>
            <div><label class="field-lbl">General Bill Note</label><input class="input" value="${esc(f.common_note)}" oninput="state.billForm.common_note=this.value" /></div>
          </div>
          <div class="mb-8"><label class="field-lbl">Water Note</label><input class="input" value="${esc(f.water_note)}" oninput="state.billForm.water_note=this.value" /></div>
          <div class="switch-row pin-bottom" style="padding-top:12px;border-top:1px solid var(--divider)" onclick="state.billForm.render_discount_customer=!state.billForm.render_discount_customer;this.querySelector('.switch').classList.toggle('on',state.billForm.render_discount_customer)">
            <span>Show discount breakdown on Customer PDF copy</span>
            <div class="switch ${f.render_discount_customer?'on':''}"></div>
          </div>
        </div>

        <div class="card card-pad fill-card fade-up" style="--d:100ms">
          <div class="sec-hdr">Invoice Summary</div>
          <div class="metric-strip mb-14">
            <div class="metric-chip"><span class="k">Tenant</span><span class="v">${esc(ctx.tenant.name)}</span></div>
            <div class="metric-chip"><span class="k">Unit</span><span class="v">${esc(ctx.tenant.property_name)}</span></div>
            <div class="metric-chip"><span class="k">Cycle</span><span class="v">${esc(state.billMonth)}</span></div>
          </div>
          <div class="summary-row"><span>Base Rent</span><span class="num" id="b-sum-rent">${fmt(f.base_rent)}</span></div>
          <div class="summary-row"><span id="b-sum-elbl">Electricity (${c.eUnits.toFixed(0)} u)</span><span class="num" id="b-sum-elec">${fmt(c.eTot)}</span></div>
          <div class="summary-row"><span>Water Charge</span><span class="num" id="b-sum-water">${fmt(c.wTot)}</span></div>
          <div class="summary-row"><span>Concessions</span><span class="num" id="b-sum-disc" style="color:var(--amber-fg)">−${fmt(c.disc)}</span></div>
          <div class="summary-row"><span>Own Charges</span><span class="num" id="b-sum-cur" style="font-weight:600">${fmt(c.cur)}</span></div>
          <div class="summary-row"><span>Previous Due</span><span class="num" style="color:var(--red-fg)">${fmt(c.prevDue)}</span></div>
          <div class="pin-bottom" style="padding-top:12px">
            <div class="summary-total">
              <span style="font-size:13px;font-weight:600;color:var(--text-2)">Total Payable</span>
              <span class="big" id="b-sum-grand">${fmt(c.grand)}</span>
            </div>
            <button type="button" class="btn btn-primary btn-full" onclick="doGenerateBill()">${ic('billing',14)} Generate Bill &amp; PDFs</button>
          </div>
        </div>
      </div>`}`;
}
async function doGenerateBill() {
  const f = state.billForm;
  try {
    const paths = await invoke('generate_bill', {
      input: {
        user_id: state.user.id, tenant_id: state.billTenantId,
        billing_month: state.billMonth, bill_date: f.bill_date,
        base_rent: Number(f.base_rent)||0, elec_prev: Number(f.elec_prev)||0, elec_pres: Number(f.elec_pres)||0, elec_rate: Number(f.elec_rate)||0,
        water_prev: Number(f.water_prev)||0, water_pres: Number(f.water_pres)||0, water_rate: Number(f.water_rate)||0,
        guests: parseInt(f.guests, 10)||0,
        disc_rent: Number(f.disc_rent)||0, disc_elec: Number(f.disc_elec)||0, disc_water: Number(f.disc_water)||0, disc_misc: Number(f.disc_misc)||0,
        disc_reason: f.disc_reason, render_discount_customer: !!f.render_discount_customer,
        common_note: f.common_note, water_note: f.water_note,
      }
    });
    toast(`Bill generated (${paths.length} files saved)`);
    await loadBillingCtx(); renderView();
  } catch (e) { toast(String(e), 'var(--red)'); }
}

// =============================================================================
// Records & Ledger View
// =============================================================================
function renderRecords() {
  const d = state.recData;
  const tenantItems = state.tenants.map((t) => ({ value: String(t.id), label: `${t.name}${t.is_active ? '' : ' (Inactive)'}` }));
  return `
    <div class="page-hdr fade-up">
      <div>
        <h1 class="page-title">Records</h1>
        <p class="page-sub">Audit ledger, FIFO payments, deposits held, and 3-step settlement wizard</p>
      </div>
      <div class="hdr-right">
        ${dropdown('r-tenant', String(state.recTenantId || ''), tenantItems, (v)=>{ state.recTenantId=parseInt(v,10); loadPageData('records').then(renderView); })}
        <button type="button" class="btn btn-secondary" onclick="openDepositsModal()">${ic('dollar',13)} Deposits</button>
        <button type="button" class="btn btn-secondary" onclick="openFilesModal()">${ic('folder',13)} Files</button>
      </div>
    </div>

    ${!d ? `<div class="card card-pad page-sub">Select a tenant to inspect their ledger.</div>` : `
      <div class="kpi-grid-4 mb-14">
        <div class="card kpi fade-up" style="--d:25ms"><span class="kpi-label">Total Billed</span><div class="kpi-val">${fmt(d.total_billed)}</div></div>
        <div class="card kpi fade-up" style="--d:50ms"><span class="kpi-label">Total Paid</span><div class="kpi-val" style="color:var(--green-fg)">${fmt(d.total_paid)}</div></div>
        <div class="card kpi fade-up" style="--d:75ms"><span class="kpi-label">Net Balance Due</span><div class="kpi-val" style="color:${d.balance>0.01?'var(--red-fg)':'var(--green-fg)'}">${fmt(d.balance)}</div></div>
        <div class="card kpi fade-up" style="--d:100ms"><div class="kpi-top"><span class="kpi-label">Held Reserve</span><span class="kpi-ico" style="color:var(--indigo-fg);background:var(--indigo-soft)">${ic('lock',12)}</span></div><div class="kpi-val" style="color:var(--indigo-fg)">${fmt(d.held_reserve || 0)}</div></div>
      </div>

      <div class="card card-pad fill-card fade-up" style="--d:110ms">
        <div class="row-between mb-14" style="flex-shrink:0">
          <div class="tabs">
            <button type="button" class="tab-btn ${state.recTab==='bills'?'active':''}" onclick="state.recTab='bills';renderView()">Bills (${d.bills.length})</button>
            <button type="button" class="tab-btn ${state.recTab==='txns'?'active':''}" onclick="state.recTab='txns';renderView()">Transactions (${d.transactions.length})</button>
          </div>
          <div class="row">
            <button type="button" class="btn btn-tint-green btn-sm" onclick="openPaymentModal(false)">${ic('plus',13)} Payment</button>
            <button type="button" class="btn btn-tint-indigo btn-sm" onclick="openPaymentModal(true)">Advance</button>
            ${(d.held_reserve || 0) > 0.009 ? `
              <button type="button" class="btn btn-tint-indigo btn-sm" onclick="openApplyReserveModal()">${ic('lock',12)} Apply Reserve</button>
              <button type="button" class="btn btn-tint-amber btn-sm" onclick="openRefundReserveModal()">${ic('refund',12)} Return Reserve</button>` : ''}
            ${d.balance < -0.009 ? `<button type="button" class="btn btn-tint-amber btn-sm" onclick="openCreditRefundModal()">${ic('refund',13)} Return Credit (${fmt(-d.balance)})</button>` : ''}
            <button type="button" class="btn btn-secondary btn-sm" onclick="openAdjustmentModal()">Adjustment</button>
            ${d.tenant.is_active ? `<button type="button" class="btn btn-tint-red btn-sm" onclick="openSettleWizard(1)">${ic('logout',13)} Settle &amp; Exit</button>` : ''}
          </div>
        </div>

        ${state.recTab === 'bills' ? `
          <div class="tbl-scroll">
            <table>
              <thead><tr><th>ID</th><th>Month</th><th>Date</th><th class="num">Total</th><th class="num">Paid</th><th class="num">Balance</th><th>Status</th><th class="num">Actions</th></tr></thead>
              <tbody>
                ${d.bills.length === 0 ? `<tr><td colspan="8" style="text-align:center;color:var(--text-3)">No bills recorded yet.</td></tr>` : d.bills.map((b) => `
                  <tr>
                    <td style="color:var(--text-3)">#${b.id}</td>
                    <td style="font-weight:600">${esc(b.billing_month)}</td>
                    <td>${esc(fmtDate(b.bill_date))}</td>
                    <td class="num">${fmt(b.total_payable)}</td>
                    <td class="num" style="color:var(--green-fg)">${fmt(b.amount_paid)}</td>
                    <td class="num" style="font-weight:600;color:${b.balance_remaining>0.01?'var(--red-fg)':'var(--green-fg)'}">${fmt(b.balance_remaining)}</td>
                    <td><span class="badge ${b.balance_remaining<=0.01?'b-green':b.amount_paid>0?'b-amber':'b-red'}">${esc(b.payment_status)}</span></td>
                    <td class="num" style="white-space:nowrap">
                      <button type="button" class="ico-act" title="View" onclick="openBillDetailById(${b.id})">${ic('file',12)}</button>
                      <button type="button" class="ico-act" title="Edit" onclick="openEditBillById(${b.id})">${ic('edit',12)}</button>
                      <button type="button" class="ico-act red" title="Delete" onclick="confirmDeleteBill(${b.id})">${ic('trash',12)}</button>
                    </td>
                  </tr>`).join('')}
              </tbody>
            </table>
          </div>
        ` : `
          <div class="tbl-scroll">
            <table>
              <thead><tr><th>ID</th><th>Date</th><th>Type</th><th>Description</th><th>Method</th><th class="num">Debit</th><th class="num">Credit</th><th class="num">Balance</th><th class="num">Actions</th></tr></thead>
              <tbody>
                ${(() => {
                  if (d.transactions.length === 0) {
                    return `<tr><td colspan="9" style="text-align:center;color:var(--text-3)">No transactions yet.</td></tr>`;
                  }
                  let running = 0;
                  return d.transactions.map((t) => {
                    const isDr = DEBIT_TYPES.has(t.txn_type);
                    const isCr = CREDIT_TYPES.has(t.txn_type);
                    const dr = isDr ? Number(t.amount || 0) : 0;
                    const cr = isCr ? Number(t.amount || 0) : 0;
                    running += dr - cr;
                    const balColor = running > 0.01 ? 'var(--red-fg)' : 'var(--green-fg)';
                    const isHeldMeta = t.txn_type === 'held_reserve' || t.txn_type === 'held_refund';
                    const badgeCls = (t.txn_type==='payment'||t.txn_type==='advance'||t.txn_type==='held_applied')
                      ? 'b-green'
                      : t.txn_type==='held_reserve' ? 'b-indigo'
                      : t.txn_type==='bill' ? 'b-gray'
                      : t.txn_type==='credit_refund' ? 'b-blue'
                      : 'b-amber';
                    const descExtra = t.txn_type==='held_reserve'
                      ? ` <span class="badge b-indigo" style="margin-left:6px">+${fmt(t.amount)} Reserve</span>`
                      : t.txn_type==='held_refund'
                      ? ` <span class="badge b-amber" style="margin-left:6px">−${fmt(t.amount)} Reserve</span>`
                      : '';
                    return `
                      <tr>
                        <td style="color:var(--text-3)">#${t.id}</td>
                        <td>${esc(fmtDate(t.txn_date))}</td>
                        <td><span class="badge ${badgeCls}">${esc(t.txn_type.replace(/_/g,' '))}</span></td>
                        <td>${esc(t.description)}${descExtra}</td>
                        <td style="color:var(--text-2)">${esc(t.payment_method || '—')}</td>
                        <td class="num" style="color:${dr>0?'var(--red-fg)':'var(--text-3)'};font-weight:${dr>0?600:400}">${dr > 0 ? fmt(dr) : '—'}</td>
                        <td class="num" style="color:${cr>0?'var(--green-fg)':'var(--text-3)'};font-weight:${cr>0?600:400}">${cr > 0 ? fmt(cr) : '—'}</td>
                        <td class="num" style="font-weight:700;color:${balColor}">${isHeldMeta ? `<span style="color:var(--text-3);font-weight:500">${fmt(running)}</span>` : fmt(running)}</td>
                        <td class="num" style="white-space:nowrap">
                          ${(t.txn_type==='payment'||t.txn_type==='advance') ? `
                            <button type="button" class="ico-act" title="Edit" onclick="openEditPaymentById(${t.id})">${ic('edit',12)}</button>
                            <button type="button" class="ico-act red" title="Delete" onclick="confirmDeleteTxn(${t.id})">${ic('trash',12)}</button>
                          ` : t.txn_type==='credit_refund' ? `
                            <button type="button" class="ico-act" title="Edit Refund" onclick="openEditCreditRefundById(${t.id})">${ic('edit',12)}</button>
                            <button type="button" class="ico-act red" title="Delete Refund" onclick="confirmDeleteCreditRefund(${t.id})">${ic('trash',12)}</button>
                          ` : (t.txn_type==='held_reserve'||t.txn_type==='held_applied'||t.txn_type==='held_refund') ? `
                            <button type="button" class="ico-act red" title="Delete Reserve Entry" onclick="confirmDeleteHeldTxn(${t.id})">${ic('trash',12)}</button>
                          ` : '<span style="color:var(--text-3)">—</span>'}
                        </td>
                      </tr>`;
                  }).join('');
                })()}
              </tbody>
            </table>
          </div>`}
      </div>`}`;
}

function openBillDetailById(id) {
  const b = (state.recData?.bills || []).find((x) => x.id === id);
  if (!b) return;
  const t = state.recData?.tenant;
  const meta = t ? { tenant_name: t.name, tenant_uid: t.tenant_uid, property_name: t.property_name } : null;
  showBillDetailModal(b, meta);
}
function openEditBillById(id) { const b = (state.recData?.bills || []).find((x) => x.id === id); if (b) openEditBillModal(b); }
function openEditPaymentById(id) { const t = (state.recData?.transactions || []).find((x) => x.id === id); if (t) openEditPaymentModal(t); }

function showBillDetailModal(b, meta = null) {
  state.modalBill = b;
  const tName = meta?.tenant_name || (state.recData?.tenant?.id === b.tenant_id ? state.recData.tenant.name : '');
  const tUid = meta?.tenant_uid || (state.recData?.tenant?.id === b.tenant_id ? state.recData.tenant.tenant_uid : '');
  const pName = meta?.property_name || (state.recData?.tenant?.id === b.tenant_id ? state.recData.tenant.property_name : '—');
  const tenantDisplay = tName ? (tUid ? `${tName} (${tUid})` : tName) : `Tenant #${b.tenant_id}`;
  const notesJoined = [b.remarks, b.common_note, b.water_note].filter((x) => x && String(x).trim()).join(' · ');
  const alreadyClosed = b.balance_remaining <= 0.001 || ['closed', 'closed_manual', 'settled', 'settled_deposit'].includes(b.settled_status);
  const statusLabel = b.settled_status === 'closed_manual' ? 'Closed (Manual)' : (b.payment_status || 'Unpaid');
  const balColor = b.balance_remaining > 0.01 ? 'var(--red-fg)' : 'var(--green-fg)';
  openModal(`Bill Statement — ${b.billing_month}`, `
    <div class="bs-group">
      <div class="bs-sec-title">Bill Overview</div>
      <div class="bs-row"><span class="k">Tenant</span><span class="v">${esc(tenantDisplay)}</span></div>
      <div class="bs-row"><span class="k">Property</span><span class="v">${esc(pName)}</span></div>
      <div class="bs-row"><span class="k">Billing Cycle</span><span class="v">${esc(b.billing_month)}</span></div>
      <div class="bs-row"><span class="k">Bill Date</span><span class="v">${esc(fmtDate(b.bill_date))}</span></div>
      <div class="bs-row"><span class="k">Status</span><span class="v"><span class="badge ${alreadyClosed?'b-green':b.amount_paid>0?'b-amber':'b-red'}">${esc(statusLabel)}</span></span></div>
    </div>

    <div class="bs-group">
      <div class="bs-sec-title">Line Charges</div>
      <div class="bs-row"><span class="k">Base Rent</span><span class="v">${fmt(b.base_rent)}</span></div>
      <div class="bs-row"><span class="k">Electricity</span><span class="v">${fmt(b.elec_total)}</span></div>
      <div class="bs-row"><span class="k">Water</span><span class="v">${fmt(b.water_total)}</span></div>
      <div class="bs-row"><span class="k">Discount</span><span class="v">- ${fmt(b.discount_total)}</span></div>
      <div class="bs-row"><span class="k">Previous Balance</span><span class="v">${fmt(b.prev_due)}</span></div>
    </div>

    <div class="bs-group">
      <div class="bs-sec-title">Reconciliation</div>
      <div class="bs-row"><span class="k">Total Payable</span><span class="v strong">${fmt(b.total_payable)}</span></div>
      <div class="bs-row"><span class="k">Amount Paid</span><span class="v strong" style="color:var(--green-fg)">${fmt(b.amount_paid)}</span></div>
      <div class="bs-row"><span class="k">Balance Remaining</span><span class="v strong" style="color:${balColor}">${fmt(b.balance_remaining)}</span></div>
      <div class="bs-row"><span class="k">Remarks</span><span class="v">${esc(notesJoined || '—')}</span></div>
    </div>

    <div class="bs-actions">
      <button type="button" class="btn btn-secondary" onclick="if(state.modalBill) openEditBillModal(state.modalBill)">${ic('edit',13)} Edit Bill</button>
      <button type="button" class="btn btn-tint-red" onclick="confirmDeleteBill(${b.id})">${ic('trash',13)} Delete Bill</button>
      <button type="button" class="btn btn-outline-amber" ${alreadyClosed?'disabled':''} onclick="confirmMarkBillClosed(${b.id})">${ic('check',13)} ${alreadyClosed?'Already Closed':'Mark Bill as Closed'}</button>
    </div>`, { icon: 'file' });
}

function confirmMarkBillClosed(bid) {
  openModal('Mark Bill as Closed', `
    <p class="page-sub mb-14">Mark Bill #${bid} as manually closed? Its remaining balance will be set to ₹0.00 and status set to Paid in SQLite and Excel.</p>
    <div class="row" style="justify-content:flex-end">
      <button type="button" class="btn btn-secondary" onclick="closeModal()">Cancel</button>
      <button type="button" class="btn btn-outline-amber" onclick="doMarkBillClosed(${bid})">${ic('check',13)} Confirm Close</button>
    </div>`, { icon: 'check', sm: true });
}
async function doMarkBillClosed(bid) {
  try {
    await invoke('mark_bill_closed', { user_id: state.user.id, bill_id: bid });
    closeModal();
    toast('Bill marked as closed');
    await refreshAfterBillMutation();
  } catch (e) { toast(String(e), 'var(--red)'); }
}
async function refreshAfterBillMutation() {
  if (state.page === 'dashboard') {
    await navigate('dashboard');
  } else {
    await loadPageData(state.page);
    renderView();
  }
}

function getPaymentDueTarget() {
  const bills = state.recData?.bills || [];
  if (state.pm?.linked_bill_id) {
    const b = bills.find((x) => String(x.id) === String(state.pm.linked_bill_id));
    return Math.max(0, Number(b?.balance_remaining || 0));
  }
  return Math.max(0, Number(state.recData?.balance || 0));
}
function setOverpayMode(mode) {
  state.pm.overpay_mode = mode;
  document.getElementById('op-opt-adjust')?.classList.toggle('active', mode === 'adjust');
  document.getElementById('op-opt-reserve')?.classList.toggle('active', mode === 'reserve');
  document.getElementById('op-opt-return')?.classList.toggle('active', mode === 'return');
  updatePaymentOverpay();
}
function setAdvanceHoldMode(hold) {
  state.pm.hold_in_reserve = !!hold;
  document.getElementById('adv-opt-fifo')?.classList.toggle('active', !hold);
  document.getElementById('adv-opt-hold')?.classList.toggle('active', !!hold);
  const btn = document.getElementById('pm-submit-btn');
  if (btn) btn.textContent = hold ? 'Lock in Held Reserve' : 'Record & Receipt';
}
function updatePaymentOverpay() {
  if (state.pm?.is_advance) return;
  const amtEl = document.getElementById('pm-amt');
  const box = document.getElementById('pm-overpay-box');
  if (!amtEl || !box) return;
  const tendered = parseFloat(amtEl.value) || 0;
  const due = getPaymentDueTarget();
  const excess = (due > 0.009 && tendered > due + 0.009) ? (Math.round((tendered - due) * 100) / 100) : 0;
  if (excess <= 0.009) {
    box.style.display = 'none';
    const btn = document.getElementById('pm-submit-btn');
    if (btn) btn.textContent = 'Record & Receipt';
    return;
  }
  box.style.display = '';
  const s = (id, v) => { const e = document.getElementById(id); if (e) e.textContent = v; };
  s('op-due', fmt(due));
  s('op-extra', fmt(excess));
  s('op-adj-sub', `Auto-deduct ${fmt(excess)} next bill`);
  s('op-res-sub', `Lock ${fmt(excess)} until you apply it`);
  s('op-ret-sub', `Return ${fmt(excess)} change now`);
  const btn = document.getElementById('pm-submit-btn');
  if (btn) {
    btn.textContent = state.pm.overpay_mode === 'return'
      ? `Apply ${fmt(due)} & Return ${fmt(excess)}`
      : state.pm.overpay_mode === 'reserve'
      ? `Apply ${fmt(due)} & Hold ${fmt(excess)}`
      : `Record ${fmt(tendered)} (+${fmt(excess)} Credit)`;
  }
}
function openPaymentModal(isAdvance) {
  const bills = (state.recData?.bills || []).filter((b) => b.balance_remaining > 0.001);
  state.pm = { method: 'Cash', linked_bill_id: '', overpay_mode: 'adjust', is_advance: !!isAdvance, hold_in_reserve: false };
  const billItems = [{ value: '', label: 'Unlinked (FIFO oldest first)' }].concat(bills.map((b) => ({ value: String(b.id), label: `#${b.id} — ${b.billing_month} (${fmt(b.balance_remaining)})` })));
  openModal(isAdvance ? 'Record Advance' : 'Record Payment', `
    <form onsubmit="submitPayment(event, ${isAdvance})">
      <div class="grid-2 mb-12">
        <div><label class="field-lbl">Amount Received (₹) *</label><input id="pm-amt" type="number" step="0.01" min="0.01" class="input" oninput="updatePaymentOverpay()" required autofocus /></div>
        <div><label class="field-lbl">Date (DD/MM/YYYY)</label>${dateInputHtml('pm-date', todayISO())}</div>
      </div>
      <div class="grid-2 mb-12">
        <div><label class="field-lbl">Method</label>${dropdown('pm-method', 'Cash', PAYMENT_METHODS, (v)=>{ state.pm.method=v; }, { block:true, left:true })}</div>
        <div><label class="field-lbl">Reference No</label><input id="pm-ref" class="input" placeholder="UTR / Cheque #" /></div>
      </div>
      ${isAdvance ? `
        <div class="overpay-box" style="background:var(--indigo-soft);border-color:rgba(94,92,230,0.32)">
          <div class="overpay-hdr" style="color:var(--indigo-fg)"><span>How should this advance be handled?</span></div>
          <div class="overpay-grid">
            <button type="button" id="adv-opt-fifo" class="overpay-opt active" onclick="setAdvanceHoldMode(false)">
              <div class="t">Auto-Apply to Next Bill</div>
              <div class="s">Deducted automatically on the next cycle</div>
            </button>
            <button type="button" id="adv-opt-hold" class="overpay-opt" onclick="setAdvanceHoldMode(true)">
              <div class="t">Hold in Reserve (Locked)</div>
              <div class="s">Bills print normally until you apply it</div>
            </button>
          </div>
        </div>
      ` : `
        <div class="mb-12"><label class="field-lbl">Link to Bill</label>${dropdown('pm-bill', '', billItems, (v)=>{ state.pm.linked_bill_id=v; updatePaymentOverpay(); }, { block:true, left:true })}</div>
        <div id="pm-overpay-box" class="overpay-box" style="display:none">
          <div class="overpay-hdr">
            <span>Extra Amount Paid: <span id="op-extra">₹0.00</span></span>
            <span style="font-weight:500;color:var(--text-2)">Due: <span id="op-due">₹0.00</span></span>
          </div>
          <div class="overpay-grid cols-3">
            <button type="button" id="op-opt-adjust" class="overpay-opt active" onclick="setOverpayMode('adjust')">
              <div class="t">Auto Next Bill</div>
              <div class="s" id="op-adj-sub">Auto-deduct next bill</div>
            </button>
            <button type="button" id="op-opt-reserve" class="overpay-opt" onclick="setOverpayMode('reserve')">
              <div class="t">Hold in Reserve</div>
              <div class="s" id="op-res-sub">Lock until manual apply</div>
            </button>
            <button type="button" id="op-opt-return" class="overpay-opt" onclick="setOverpayMode('return')">
              <div class="t">Return Change</div>
              <div class="s" id="op-ret-sub">Return extra cash now</div>
            </button>
          </div>
        </div>`}
      <div class="mb-14"><label class="field-lbl">Notes</label><input id="pm-notes" class="input" placeholder="Optional note (reserve/refund details logged automatically)" /></div>
      <div class="row" style="justify-content:flex-end">
        <button type="button" class="btn btn-secondary" onclick="closeModal()">Cancel</button>
        <button type="submit" id="pm-submit-btn" class="btn btn-primary">Record &amp; Receipt</button>
      </div>
    </form>`, { icon: 'dollar' });
}
async function submitPayment(e, isAdvance) {
  e.preventDefault();
  const mode = isAdvance ? 'adjust' : (state.pm.overpay_mode || 'adjust');
  const holdRes = isAdvance && !!state.pm.hold_in_reserve;
  const tendered = parseFloat(document.getElementById('pm-amt').value) || 0;
  const due = isAdvance ? 0 : getPaymentDueTarget();
  const returned = (!isAdvance && mode === 'return' && due > 0.009 && tendered > due + 0.009);
  const splitRes = (!isAdvance && mode === 'reserve' && due > 0.009 && tendered > due + 0.009);
  try {
    const pDate = readDateISO('pm-date');
    await invoke('record_payment', {
      input: {
        user_id: state.user.id, tenant_id: state.recTenantId, is_advance: isAdvance,
        amount: tendered,
        date: pDate,
        method: state.pm.method || 'Cash',
        reference: document.getElementById('pm-ref').value.trim(),
        linked_bill_id: (!isAdvance && state.pm.linked_bill_id) ? parseInt(state.pm.linked_bill_id, 10) : null,
        notes: document.getElementById('pm-notes').value.trim(),
        overpay_mode: mode,
        hold_in_reserve: holdRes,
      }
    });
    closeModal();
    toast(
      holdRes ? `Held ${fmt(tendered)} in Reserve`
        : splitRes ? `Bill paid & ${fmt(tendered - due)} locked in Reserve`
        : returned ? `Payment recorded (${fmt(tendered - due)} change returned)`
        : isAdvance ? 'Advance recorded & receipt generated'
        : 'Payment recorded & receipt generated'
    );
    await loadPageData('records'); renderView();
  } catch (err) { toast(String(err), 'var(--red)'); }
}

function openEditPaymentModal(t) {
  const bills = state.recData?.bills || [];
  state.epm = { method: t.payment_method || 'Cash', linked_bill_id: t.linked_bill_id ? String(t.linked_bill_id) : '' };
  const billItems = [{ value: '', label: 'Unlinked (FIFO)' }].concat(bills.map((b) => ({ value: String(b.id), label: `#${b.id} — ${b.billing_month}` })));
  openModal('Edit / Relink Payment', `
    <form onsubmit="submitEditPayment(event, ${t.id})">
      <div class="grid-2 mb-12">
        <div><label class="field-lbl">Amount (₹)</label><input id="epm-amt" type="number" step="0.01" class="input" value="${t.amount}" required /></div>
        <div><label class="field-lbl">Date (DD/MM/YYYY)</label>${dateInputHtml('epm-date', t.txn_date)}</div>
      </div>
      <div class="grid-2 mb-12">
        <div><label class="field-lbl">Method</label>${dropdown('epm-method', state.epm.method, PAYMENT_METHODS, (v)=>{ state.epm.method=v; }, { block:true, left:true })}</div>
        <div><label class="field-lbl">Reference</label><input id="epm-ref" class="input" value="${esc(t.reference_no)}" /></div>
      </div>
      <div class="mb-12"><label class="field-lbl">Linked Bill</label>${dropdown('epm-bill', state.epm.linked_bill_id, billItems, (v)=>{ state.epm.linked_bill_id=v; }, { block:true, left:true })}</div>
      <div class="mb-14"><label class="field-lbl">Notes</label><input id="epm-notes" class="input" value="${esc(t.notes)}" /></div>
      <div class="row" style="justify-content:flex-end">
        <button type="button" class="btn btn-secondary" onclick="closeModal()">Cancel</button>
        <button type="submit" class="btn btn-primary">Save &amp; Rebuild</button>
      </div>
    </form>`, { icon: 'edit', sm: true });
}
async function submitEditPayment(e, txnId) {
  e.preventDefault();
  try {
    const pDate = readDateISO('epm-date');
    await invoke('edit_payment', {
      input: {
        user_id: state.user.id, txn_id: txnId,
        amount: parseFloat(document.getElementById('epm-amt').value)||0,
        date: pDate,
        method: state.epm.method || 'Cash',
        reference: document.getElementById('epm-ref').value.trim(),
        linked_bill_id: state.epm.linked_bill_id ? parseInt(state.epm.linked_bill_id, 10) : null,
        notes: document.getElementById('epm-notes').value.trim(),
      }
    });
    closeModal(); toast('Payment updated & receipts rebuilt');
    await loadPageData('records'); renderView();
  } catch (err) { toast(String(err), 'var(--red)'); }
}

function openEditBillModal(b) {
  openModal(`Edit Bill #${b.id}`, `
    <form onsubmit="submitEditBill(event, ${b.id})">
      <div class="grid-3 mb-12">
        <div><label class="field-lbl">Month</label><input id="eb-month" class="input" value="${esc(b.billing_month)}" /></div>
        <div><label class="field-lbl">Date (DD/MM/YYYY)</label>${dateInputHtml('eb-date', b.bill_date)}</div>
        <div><label class="field-lbl">Base Rent</label><input id="eb-rent" type="number" step="0.01" class="input" value="${b.base_rent}" /></div>
      </div>
      <div class="grid-3 mb-12">
        <div><label class="field-lbl">Elec Prev</label><input id="eb-ep" type="number" step="0.01" class="input" value="${b.elec_prev}" /></div>
        <div><label class="field-lbl">Elec Pres</label><input id="eb-er" type="number" step="0.01" class="input" value="${b.elec_pres}" /></div>
        <div><label class="field-lbl">Elec Rate</label><input id="eb-ert" type="number" step="0.01" class="input" value="${b.elec_rate}" /></div>
      </div>
      <div class="grid-3 mb-12">
        <div><label class="field-lbl">Water Prev</label><input id="eb-wp" type="number" step="0.01" class="input" value="${b.water_prev}" /></div>
        <div><label class="field-lbl">Water Pres</label><input id="eb-wr" type="number" step="0.01" class="input" value="${b.water_pres}" /></div>
        <div><label class="field-lbl">Water Rate / RPP</label><input id="eb-wrt" type="number" step="0.01" class="input" value="${b.water_rate}" /></div>
      </div>
      <div class="grid-3 mb-12">
        <div><label class="field-lbl">Guests</label><input id="eb-guests" type="number" min="0" class="input" value="${b.guests_count}" /></div>
        <div><label class="field-lbl">Discount</label><input id="eb-disc" type="number" step="0.01" class="input" value="${b.discount_total}" /></div>
        <div><label class="field-lbl">Prev Due</label><input id="eb-pdue" type="number" step="0.01" class="input" value="${b.prev_due}" /></div>
      </div>
      <div class="mb-12"><label class="field-lbl">Remarks</label><input id="eb-rem" class="input" value="${esc(b.remarks)}" /></div>
      <div class="grid-2 mb-14">
        <div><label class="field-lbl">Common Note</label><input id="eb-cnote" class="input" value="${esc(b.common_note)}" /></div>
        <div><label class="field-lbl">Water Note</label><input id="eb-wnote" class="input" value="${esc(b.water_note)}" /></div>
      </div>
      <div class="row" style="justify-content:flex-end">
        <button type="button" class="btn btn-secondary" onclick="closeModal()">Cancel</button>
        <button type="submit" class="btn btn-primary">Save &amp; Rebuild</button>
      </div>
    </form>`, { icon: 'edit' });
}
async function submitEditBill(e, bid) {
  e.preventDefault();
  try {
    await invoke('edit_bill', {
      input: {
        user_id: state.user.id, bill_id: bid,
        billing_month: document.getElementById('eb-month').value.trim(),
        bill_date: readDateISO('eb-date'),
        base_rent: parseFloat(document.getElementById('eb-rent').value)||0,
        elec_prev: parseFloat(document.getElementById('eb-ep').value)||0,
        elec_pres: parseFloat(document.getElementById('eb-er').value)||0,
        elec_rate: parseFloat(document.getElementById('eb-ert').value)||0,
        water_prev: parseFloat(document.getElementById('eb-wp').value)||0,
        water_pres: parseFloat(document.getElementById('eb-wr').value)||0,
        water_rate: parseFloat(document.getElementById('eb-wrt').value)||0,
        guests: parseInt(document.getElementById('eb-guests').value, 10)||0,
        discount_total: parseFloat(document.getElementById('eb-disc').value)||0,
        prev_due: parseFloat(document.getElementById('eb-pdue').value)||0,
        remarks: document.getElementById('eb-rem').value.trim(),
        common_note: document.getElementById('eb-cnote').value.trim(),
        water_note: document.getElementById('eb-wnote').value.trim(),
      }
    });
    closeModal(); toast('Bill updated & PDFs rebuilt');
    await refreshAfterBillMutation();
  } catch (err) { toast(String(err), 'var(--red)'); }
}

function confirmDeleteBill(bid) {
  openModal('Delete Bill', `
    <p class="page-sub mb-14">Delete Bill #${bid}? Linked payments will be unlinked and ledgers rebuilt.</p>
    <div class="row" style="justify-content:flex-end">
      <button type="button" class="btn btn-secondary" onclick="closeModal()">Cancel</button>
      <button type="button" class="btn btn-danger" onclick="doDeleteBill(${bid})">Delete Bill</button>
    </div>`, { icon: 'trash', sm: true });
}
async function doDeleteBill(bid) {
  try {
    const msg = await invoke('delete_bill', { user_id: state.user.id, bill_id: bid });
    closeModal(); toast(msg || 'Bill deleted', 'var(--amber)');
    await refreshAfterBillMutation();
  } catch (e) { toast(String(e), 'var(--red)'); }
}
function confirmDeleteTxn(tid) {
  openModal('Delete Payment', `
    <p class="page-sub mb-14">Delete Payment #${tid}? Tenant balance and receipts will be recalculated.</p>
    <div class="row" style="justify-content:flex-end">
      <button type="button" class="btn btn-secondary" onclick="closeModal()">Cancel</button>
      <button type="button" class="btn btn-danger" onclick="doDeleteTxn(${tid})">Delete Payment</button>
    </div>`, { icon: 'trash', sm: true });
}
async function doDeleteTxn(tid) {
  try {
    await invoke('delete_payment', { user_id: state.user.id, txn_id: tid });
    closeModal(); toast('Payment deleted', 'var(--amber)');
    await loadPageData('records'); renderView();
  } catch (e) { toast(String(e), 'var(--red)'); }
}

function openAdjustmentModal() {
  state.adj = { txn_type: 'other_debit' };
  openModal('Record Adjustment', `
    <form onsubmit="submitAdjustment(event)">
      <div class="mb-12"><label class="field-lbl">Adjustment Type</label>${dropdown('adj-type', 'other_debit', ADJ_TYPES, (v)=>{ state.adj.txn_type=v; }, { block:true, left:true })}</div>
      <div class="grid-2 mb-12">
        <div><label class="field-lbl">Amount (₹)</label><input id="adj-amt" type="number" step="0.01" min="0.01" class="input" required /></div>
        <div><label class="field-lbl">Date (DD/MM/YYYY)</label>${dateInputHtml('adj-date', todayISO())}</div>
      </div>
      <div class="mb-12"><label class="field-lbl">Description</label><input id="adj-desc" class="input" required /></div>
      <div class="mb-14"><label class="field-lbl">Notes</label><input id="adj-notes" class="input" /></div>
      <div class="row" style="justify-content:flex-end">
        <button type="button" class="btn btn-secondary" onclick="closeModal()">Cancel</button>
        <button type="submit" class="btn btn-primary">Record</button>
      </div>
    </form>`, { icon: 'billing', sm: true });
}
function openCreditRefundModal() {
  const avail = Math.max(0, -(state.recData?.balance || 0));
  if (avail <= 0.009) return toast('No advance credit balance available to return.', 'var(--amber)');
  state.cr = { method: 'Cash', max: Math.round(avail * 100) / 100 };
  openModal('Return Advance Credit to Tenant', `
    <form onsubmit="submitCreditRefund(event)">
      <div class="banner banner-amber" style="margin-bottom:12px">
        <span>Available credit balance: <b>${fmt(avail)}</b>. Original payment history stays intact and Excel ledger updates automatically.</span>
        <button type="button" class="btn btn-secondary btn-sm" onclick="document.getElementById('cr-amt').value='${avail.toFixed(2)}'">Full</button>
      </div>
      <div class="grid-2 mb-12">
        <div><label class="field-lbl">Refund Amount (₹) *</label><input id="cr-amt" type="number" step="0.01" min="0.01" max="${avail.toFixed(2)}" class="input" value="${avail.toFixed(2)}" required autofocus /></div>
        <div><label class="field-lbl">Return Date (DD/MM/YYYY)</label>${dateInputHtml('cr-date', todayISO())}</div>
      </div>
      <div class="grid-2 mb-12">
        <div><label class="field-lbl">Method</label>${dropdown('cr-method', 'Cash', PAYMENT_METHODS, (v)=>{ state.cr.method=v; }, { block:true, left:true })}</div>
        <div><label class="field-lbl">Reference No</label><input id="cr-ref" class="input" placeholder="UPI / UTR / Cash note" /></div>
      </div>
      <div class="mb-14"><label class="field-lbl">Notes</label><input id="cr-notes" class="input" placeholder="Reason or note (logged in Excel & ledger)" /></div>
      <div class="row" style="justify-content:flex-end">
        <button type="button" class="btn btn-secondary" onclick="closeModal()">Cancel</button>
        <button type="submit" class="btn btn-primary">${ic('refund',13)} Return Credit</button>
      </div>
    </form>`, { icon: 'refund' });
}
async function submitCreditRefund(e) {
  e.preventDefault();
  try {
    const rDate = readDateISO('cr-date');
    const amt = parseFloat(document.getElementById('cr-amt').value) || 0;
    await invoke('record_credit_refund', {
      input: {
        user_id: state.user.id, tenant_id: state.recTenantId,
        amount: amt, date: rDate,
        method: state.cr.method || 'Cash',
        reference: document.getElementById('cr-ref').value.trim(),
        notes: document.getElementById('cr-notes').value.trim(),
      }
    });
    closeModal();
    toast(`Returned ${fmt(amt)} & updated Excel ledger`);
    await loadPageData('records'); renderView();
  } catch (err) { toast(String(err), 'var(--red)'); }
}
function openEditCreditRefundById(id) {
  const t = (state.recData?.transactions || []).find((x) => x.id === id);
  if (!t) return;
  const maxAvail = Math.round((Math.max(0, -(state.recData?.balance || 0)) + Number(t.amount || 0)) * 100) / 100;
  state.ecr = { method: t.payment_method || 'Cash' };
  openModal('Edit Credit Refund', `
    <form onsubmit="submitEditCreditRefund(event, ${t.id})">
      <div class="grid-2 mb-12">
        <div><label class="field-lbl">Refund Amount (₹) *</label><input id="ecr-amt" type="number" step="0.01" min="0.01" max="${maxAvail.toFixed(2)}" class="input" value="${t.amount}" required /></div>
        <div><label class="field-lbl">Return Date (DD/MM/YYYY)</label>${dateInputHtml('ecr-date', t.txn_date)}</div>
      </div>
      <div class="grid-2 mb-12">
        <div><label class="field-lbl">Method</label>${dropdown('ecr-method', state.ecr.method, PAYMENT_METHODS, (v)=>{ state.ecr.method=v; }, { block:true, left:true })}</div>
        <div><label class="field-lbl">Reference No</label><input id="ecr-ref" class="input" value="${esc(t.reference_no)}" /></div>
      </div>
      <div class="mb-14"><label class="field-lbl">Notes</label><input id="ecr-notes" class="input" value="${esc(t.notes)}" /></div>
      <div class="row" style="justify-content:flex-end">
        <button type="button" class="btn btn-secondary" onclick="closeModal()">Cancel</button>
        <button type="submit" class="btn btn-primary">Save &amp; Update Excel</button>
      </div>
    </form>`, { icon: 'edit' });
}
async function submitEditCreditRefund(e, txnId) {
  e.preventDefault();
  try {
    const rDate = readDateISO('ecr-date');
    await invoke('edit_credit_refund', {
      input: {
        user_id: state.user.id, txn_id: txnId,
        amount: parseFloat(document.getElementById('ecr-amt').value) || 0,
        date: rDate,
        method: state.ecr.method || 'Cash',
        reference: document.getElementById('ecr-ref').value.trim(),
        notes: document.getElementById('ecr-notes').value.trim(),
      }
    });
    closeModal(); toast('Credit refund updated & Excel rebuilt');
    await loadPageData('records'); renderView();
  } catch (err) { toast(String(err), 'var(--red)'); }
}
function confirmDeleteCreditRefund(tid) {
  openModal('Delete Credit Refund', `
    <p class="page-sub mb-14">Delete Credit Refund #${tid}? The returned amount will restore as tenant advance credit and rebuild the Excel ledger.</p>
    <div class="row" style="justify-content:flex-end">
      <button type="button" class="btn btn-secondary" onclick="closeModal()">Cancel</button>
      <button type="button" class="btn btn-danger" onclick="doDeleteCreditRefund(${tid})">Delete Refund</button>
    </div>`, { icon: 'trash', sm: true });
}
async function doDeleteCreditRefund(tid) {
  try {
    await invoke('delete_credit_refund', { user_id: state.user.id, txn_id: tid });
    closeModal(); toast('Credit refund deleted', 'var(--amber)');
    await loadPageData('records'); renderView();
  } catch (e) { toast(String(e), 'var(--red)'); }
}

// Held Advance Reserve Modals (Apply to chosen bill / Return / Delete)
function openApplyReserveModal() {
  const avail = Math.max(0, Number(state.recData?.held_reserve || 0));
  const unpaid = (state.recData?.bills || []).filter((b) => b.balance_remaining > 0.009);
  if (avail <= 0.009) return toast('No Held Reserve available.', 'var(--amber)');
  if (!unpaid.length) return toast('No unpaid bills to apply reserve to.', 'var(--amber)');
  const first = unpaid[unpaid.length - 1];
  const defAmt = Math.min(avail, first.balance_remaining);
  state.hr = { bill_id: String(first.id), method: 'Cash' };
  const billItems = unpaid.map((b) => ({ value: String(b.id), label: `#${b.id} — ${b.billing_month} (${fmt(b.balance_remaining)} due)` }));
  openModal('Apply Held Reserve to Bill', `
    <form onsubmit="submitApplyReserve(event)">
      <div class="banner banner-indigo" style="margin-bottom:12px">
        <span>Held Reserve available: <b>${fmt(avail)}</b>. Applying moves funds straight to the chosen bill without double-counting cash collected.</span>
      </div>
      <div class="mb-12"><label class="field-lbl">Select Unpaid Bill *</label>${dropdown('hr-bill', state.hr.bill_id, billItems, (v)=>{
        state.hr.bill_id = v;
        const b = unpaid.find((x) => String(x.id) === v);
        if (b) document.getElementById('hr-amt').value = Math.min(avail, b.balance_remaining).toFixed(2);
      }, { block:true, left:true })}</div>
      <div class="grid-2 mb-12">
        <div><label class="field-lbl">Amount to Apply (₹) *</label><input id="hr-amt" type="number" step="0.01" min="0.01" class="input" value="${defAmt.toFixed(2)}" required /></div>
        <div><label class="field-lbl">Date (DD/MM/YYYY)</label>${dateInputHtml('hr-date', todayISO())}</div>
      </div>
      <div class="mb-14"><label class="field-lbl">Notes</label><input id="hr-notes" class="input" placeholder="e.g. Tenant requested reserve applied to January" /></div>
      <div class="row" style="justify-content:flex-end">
        <button type="button" class="btn btn-secondary" onclick="closeModal()">Cancel</button>
        <button type="submit" class="btn btn-primary">${ic('lock',13)} Apply to Bill</button>
      </div>
    </form>`, { icon: 'lock' });
}
async function submitApplyReserve(e) {
  e.preventDefault();
  try {
    const aDate = readDateISO('hr-date');
    const amt = parseFloat(document.getElementById('hr-amt').value) || 0;
    await invoke('apply_held_reserve', {
      input: {
        user_id: state.user.id, tenant_id: state.recTenantId,
        bill_id: parseInt(state.hr.bill_id, 10),
        amount: amt, date: aDate,
        notes: document.getElementById('hr-notes').value.trim(),
      }
    });
    closeModal(); toast(`Applied ${fmt(amt)} from Held Reserve`);
    await loadPageData('records'); renderView();
  } catch (err) { toast(String(err), 'var(--red)'); }
}
function openRefundReserveModal() {
  const avail = Math.max(0, Number(state.recData?.held_reserve || 0));
  if (avail <= 0.009) return toast('No Held Reserve to return.', 'var(--amber)');
  state.hr = { method: 'Cash' };
  openModal('Return Held Reserve to Tenant', `
    <form onsubmit="submitRefundReserve(event)">
      <div class="banner banner-amber" style="margin-bottom:12px">
        <span>Held Reserve available: <b>${fmt(avail)}</b>. Returning subtracts from Reserve and net collected without touching any bill or Security Deposit.</span>
        <button type="button" class="btn btn-secondary btn-sm" onclick="document.getElementById('hrr-amt').value='${avail.toFixed(2)}'">Full</button>
      </div>
      <div class="grid-2 mb-12">
        <div><label class="field-lbl">Refund Amount (₹) *</label><input id="hrr-amt" type="number" step="0.01" min="0.01" max="${avail.toFixed(2)}" class="input" value="${avail.toFixed(2)}" required autofocus /></div>
        <div><label class="field-lbl">Return Date (DD/MM/YYYY)</label>${dateInputHtml('hrr-date', todayISO())}</div>
      </div>
      <div class="grid-2 mb-12">
        <div><label class="field-lbl">Method</label>${dropdown('hrr-method', 'Cash', PAYMENT_METHODS, (v)=>{ state.hr.method=v; }, { block:true, left:true })}</div>
        <div><label class="field-lbl">Reference No</label><input id="hrr-ref" class="input" placeholder="UPI / UTR / Cash note" /></div>
      </div>
      <div class="mb-14"><label class="field-lbl">Notes</label><input id="hrr-notes" class="input" placeholder="Reason or note (logged in Excel ledger)" /></div>
      <div class="row" style="justify-content:flex-end">
        <button type="button" class="btn btn-secondary" onclick="closeModal()">Cancel</button>
        <button type="submit" class="btn btn-primary">${ic('refund',13)} Return Reserve</button>
      </div>
    </form>`, { icon: 'refund' });
}
async function submitRefundReserve(e) {
  e.preventDefault();
  try {
    const rDate = readDateISO('hrr-date');
    const amt = parseFloat(document.getElementById('hrr-amt').value) || 0;
    await invoke('refund_held_reserve', {
      input: {
        user_id: state.user.id, tenant_id: state.recTenantId,
        amount: amt, date: rDate,
        method: state.hr.method || 'Cash',
        reference: document.getElementById('hrr-ref').value.trim(),
        notes: document.getElementById('hrr-notes').value.trim(),
      }
    });
    closeModal(); toast(`Returned ${fmt(amt)} from Held Reserve`);
    await loadPageData('records'); renderView();
  } catch (err) { toast(String(err), 'var(--red)'); }
}
function confirmDeleteHeldTxn(tid) {
  openModal('Delete Reserve Entry', `
    <p class="page-sub mb-14">Delete Held Reserve transaction #${tid}? Balances, bills, and the Excel ledger will recalculate automatically.</p>
    <div class="row" style="justify-content:flex-end">
      <button type="button" class="btn btn-secondary" onclick="closeModal()">Cancel</button>
      <button type="button" class="btn btn-danger" onclick="doDeleteHeldTxn(${tid})">Delete Entry</button>
    </div>`, { icon: 'trash', sm: true });
}
async function doDeleteHeldTxn(tid) {
  try {
    await invoke('delete_held_txn', { user_id: state.user.id, txn_id: tid });
    closeModal(); toast('Reserve entry deleted', 'var(--amber)');
    await loadPageData('records'); renderView();
  } catch (e) { toast(String(e), 'var(--red)'); }
}

async function submitAdjustment(e) {
  e.preventDefault();
  try {
    const aDate = readDateISO('adj-date');
    await invoke('record_adjustment', {
      input: {
        user_id: state.user.id, tenant_id: state.recTenantId,
        txn_type: state.adj.txn_type || 'other_debit',
        amount: parseFloat(document.getElementById('adj-amt').value)||0,
        date: aDate,
        description: document.getElementById('adj-desc').value.trim(),
        notes: document.getElementById('adj-notes').value.trim(),
      }
    });
    closeModal(); toast('Adjustment recorded');
    await loadPageData('records'); renderView();
  } catch (err) { toast(String(err), 'var(--red)'); }
}

async function openDepositsModal() {
  const rows = await invoke('get_deposits_cmd', { user_id: state.user.id });
  openModal('Security Deposits Held', `
    <div class="tbl-wrap">
      <table>
        <thead><tr><th>Tenant</th><th>Property</th><th class="num">Held</th><th class="num">Adjusted</th><th class="num">Net</th><th>Status</th></tr></thead>
        <tbody>
          ${rows.length===0 ? `<tr><td colspan="6" style="text-align:center;color:var(--text-3)">No deposits recorded.</td></tr>` : rows.map((r) => `
            <tr>
              <td style="font-weight:600">${esc(r.tenant_name)}</td>
              <td>${esc(r.property_name)}</td>
              <td class="num">${fmt(r.deposit_held)}</td>
              <td class="num" style="color:var(--amber-fg)">${fmt(r.adjusted)}</td>
              <td class="num" style="font-weight:700;color:var(--violet-fg)">${fmt(r.net_held)}</td>
              <td><span class="badge ${r.is_active?'b-green':'b-gray'}">${r.is_active?'Active':'Exited'}</span></td>
            </tr>`).join('')}
        </tbody>
      </table>
    </div>`, { icon: 'dollar', wide: true });
}
const ftreeState = {
  files: [],
  expanded: new Set(),
  selected: null,
  initialized: false,
  nodeMap: {},
};

function closeTreeCtx() {
  const el = document.getElementById('ftree-ctx');
  if (el) el.remove();
}
document.addEventListener('click', closeTreeCtx);

function ftreeKindForSegment(seg, depth, isLeafFolder) {
  const low = seg.toLowerCase();
  if (low === 'campus-wide' || low === 'shared assets' || low.startsWith('location_') || low.startsWith('property_')) return 'loc';
  if (low === 'root' || low.startsWith('tenant_')) return 'person';
  if (isLeafFolder || low.includes('ledger') || low.includes('summar') || low.includes('bill') || low.includes('receipt') || low.includes('export') || low.includes('settlement')) return 'folder';
  return depth <= 1 ? 'loc' : 'folder';
}

function ftreeNormalizeParts(relPath) {
  const parts = String(relPath || '').replace(/\\/g, '/').split('/').filter(Boolean);
  if (!parts.length) return parts;
  const firstLow = parts[0].toLowerCase();
  // Mirror Campus-Wide / Shared Assets / Root hierarchy for non-Location shared files
  if (!firstLow.startsWith('location_')) {
    if (firstLow === 'campus-wide') return parts;
    if (parts.length === 1) {
      const fLow = parts[0].toLowerCase();
      if (fLow.includes('water')) return ['Campus-Wide', 'Shared Assets', 'Root', 'Master Water Ledger', parts[0]];
      if (fLow.includes('summary') || fLow.includes('monthly')) return ['Campus-Wide', 'Shared Assets', 'Root', 'Monthly Summaries', parts[0]];
      return ['Campus-Wide', 'Shared Assets', 'Root', 'Exports', parts[0]];
    }
    const folder = parts[0].replace(/_/g, ' ');
    return ['Campus-Wide', 'Shared Assets', 'Root', folder, ...parts.slice(1)];
  }
  return parts;
}

function buildFileTree(files) {
  const root = { key: '__root__', name: 'Root', kind: 'folder', isDir: true, children: new Map(), files: [] };
  for (const f of files) {
    const parts = ftreeNormalizeParts(f.rel_path || f.name);
    if (!parts.length) continue;
    let cur = root;
    let pathKey = '';
    for (let i = 0; i < parts.length - 1; i++) {
      const seg = parts[i];
      pathKey = pathKey ? `${pathKey}/${seg}` : seg;
      if (!cur.children.has(seg)) {
        cur.children.set(seg, { key: pathKey, name: seg, depth: i, isDir: true, children: new Map(), files: [] });
      }
      cur = cur.children.get(seg);
    }
    cur.files.push(f);
  }
  const finalize = (node) => {
    let count = node.files.length;
    for (const ch of node.children.values()) {
      count += finalize(ch);
    }
    node.count = count;
    const hasSubDirs = node.children.size > 0;
    node.kind = ftreeKindForSegment(node.name, node.depth || 0, !hasSubDirs && node.files.length > 0);
    return count;
  };
  finalize(root);
  return root;
}

function ftreeRenderRowsHtml() {
  ftreeState.nodeMap = {};
  let seq = 0;
  const rows = [];
  const tree = buildFileTree(ftreeState.files);

  const renderDir = (node, depth) => {
    const sortedDirs = Array.from(node.children.values()).sort((a, b) => a.name.localeCompare(b.name));
    for (const dir of sortedDirs) {
      const nid = `ft${seq++}`;
      ftreeState.nodeMap[nid] = { isDir: true, key: dir.key, name: dir.name };
      const isOpen = ftreeState.expanded.has(dir.key);
      const isSel = ftreeState.selected === dir.key;
      const showCount = dir.kind === 'folder';
      const iconName = dir.kind === 'loc' ? 'properties' : dir.kind === 'person' ? 'owner' : 'folder';
      const pad = 12 + depth * 22;
      rows.push(`
        <tr class="ftree-row ${isSel ? 'selected' : ''}" onclick="ftreeClickDir('${nid}')">
          <td title="${esc(dir.name)}">
            <div class="ftree-name" style="padding-left:${pad}px">
              <span class="ftree-chev ${isOpen ? 'open' : ''}">▸</span>
              <span class="ftree-ico ${dir.kind}">${ic(iconName, 14)}</span>
              <span class="ftree-label">${esc(dir.name)}${showCount ? `<span class="ftree-cnt"> (${dir.count})</span>` : ''}</span>
            </div>
          </td>
          <td style="color:var(--text-3)"></td>
          <td class="num" style="color:var(--text-3)"></td>
        </tr>`);
      if (isOpen) renderDir(dir, depth + 1);
    }

    const sortedFiles = [...node.files].sort((a, b) => a.name.localeCompare(b.name));
    for (const f of sortedFiles) {
      const nid = `ft${seq++}`;
      const fKey = `file:${f.path}`;
      ftreeState.nodeMap[nid] = { isDir: false, key: fKey, path: f.path, name: f.name };
      const isSel = ftreeState.selected === fKey;
      const icoCls = f.ext === 'pdf' ? 'pdf' : 'sheet';
      const pad = 12 + depth * 22 + 23;
      rows.push(`
        <tr class="ftree-row ${isSel ? 'selected' : ''}" onclick="ftreeSelectFile('${nid}')" ondblclick="ftreeOpenFile('${nid}')" oncontextmenu="ftreeContextMenu(event, '${nid}')">
          <td title="${esc(f.rel_path || f.name)}">
            <div class="ftree-name" style="padding-left:${pad}px">
              <span class="ftree-ico ${icoCls}">${ic('file', 14)}</span>
              <span class="ftree-label">${esc(f.name)}</span>
            </div>
          </td>
          <td style="color:var(--text-2);font-variant-numeric:tabular-nums;font-size:12px">${esc(f.modified || '—')}</td>
          <td class="num" style="color:var(--text-2);font-size:12px">${fmtSize(f.size_bytes)}</td>
        </tr>`);
    }
  };

  renderDir(tree, 0);
  if (!rows.length) {
    return `<tr><td colspan="3" style="text-align:center;color:var(--text-3);padding:34px 16px">No generated documents found yet.</td></tr>`;
  }
  return rows.join('');
}

function ftreeSeedDefaults() {
  ftreeState.expanded.clear();
  const tree = buildFileTree(ftreeState.files);
  const seed = (node) => {
    for (const dir of node.children.values()) {
      // Expand top structural containers (Campus-Wide, Shared Assets, Root, Location_*, Property_*, Tenant_*),
      // keep leaf file folders collapsed with (count) just like the native tree browser
      if (dir.kind === 'loc' || dir.kind === 'person') {
        ftreeState.expanded.add(dir.key);
      }
      seed(dir);
    }
  };
  seed(tree);
  ftreeState.initialized = true;
}

function ftreeRefreshBody() {
  const tb = document.getElementById('ftree-tbody');
  if (tb) tb.innerHTML = ftreeRenderRowsHtml();
}
function ftreeClickDir(nid) {
  const n = ftreeState.nodeMap[nid];
  if (!n) return;
  ftreeState.selected = n.key;
  if (ftreeState.expanded.has(n.key)) ftreeState.expanded.delete(n.key);
  else ftreeState.expanded.add(n.key);
  ftreeRefreshBody();
}
function ftreeSelectFile(nid) {
  const n = ftreeState.nodeMap[nid];
  if (!n) return;
  ftreeState.selected = n.key;
  ftreeRefreshBody();
}
function ftreeOpenFile(nid) {
  const n = ftreeState.nodeMap[nid];
  if (!n || !n.path) return;
  closeTreeCtx();
  openExternal(n.path);
}
async function ftreeRevealFile(nid) {
  const n = ftreeState.nodeMap[nid];
  if (!n || !n.path) return;
  closeTreeCtx();
  try { await invoke('reveal_in_folder_cmd', { path: n.path }); }
  catch (e) { toast(String(e), 'var(--red)'); }
}
async function ftreeCopyPath(nid) {
  const n = ftreeState.nodeMap[nid];
  if (!n || !n.path) return;
  closeTreeCtx();
  try {
    if (navigator.clipboard?.writeText) await navigator.clipboard.writeText(n.path);
    toast('Path copied to clipboard');
  } catch (_) {
    toast(n.path);
  }
}
function ftreeContextMenu(e, nid) {
  e.preventDefault();
  e.stopPropagation();
  const n = ftreeState.nodeMap[nid];
  if (!n || n.isDir) return;
  ftreeState.selected = n.key;
  ftreeRefreshBody();
  closeTreeCtx();
  const menu = document.createElement('div');
  menu.id = 'ftree-ctx';
  menu.className = 'ftree-ctx';
  const maxX = Math.max(12, window.innerWidth - 196);
  const maxY = Math.max(12, window.innerHeight - 130);
  menu.style.left = Math.min(e.clientX, maxX) + 'px';
  menu.style.top = Math.min(e.clientY, maxY) + 'px';
  menu.innerHTML = `
    <button type="button" onclick="ftreeOpenFile('${nid}')">${ic('play', 13)} Open File</button>
    <button type="button" onclick="ftreeRevealFile('${nid}')">${ic('folder', 13)} Show in Folder</button>
    <button type="button" onclick="ftreeCopyPath('${nid}')">${ic('copy', 13)} Copy Path</button>`;
  document.body.appendChild(menu);
}
async function refreshFilesModal() {
  try {
    ftreeState.files = await invoke('list_generated_files', { user_id: state.user.id });
    if (!ftreeState.initialized) ftreeSeedDefaults();
    ftreeRefreshBody();
    toast(`Refreshed (${ftreeState.files.length} files)`);
  } catch (e) { toast(String(e), 'var(--red)'); }
}
async function openFilesModal() {
  try {
    ftreeState.files = await invoke('list_generated_files', { user_id: state.user.id });
    ftreeState.initialized = false;
    ftreeState.selected = null;
    ftreeSeedDefaults();
    openModal('GENERATED FINANCIAL DOCUMENTS', `
      <div class="ftree-banner">Showing all portfolio documents. Double-click a file to launch.</div>
      <div class="ftree-toolbar">
        <button type="button" class="btn btn-secondary btn-sm" onclick="refreshFilesModal()">${ic('refresh', 13)} Refresh</button>
      </div>
      <div class="ftree-wrap" onscroll="closeTreeCtx()">
        <table class="ftree-table">
          <thead>
            <tr>
              <th>File Name</th>
              <th class="col-mod">Modified</th>
              <th class="col-size">Size</th>
            </tr>
          </thead>
          <tbody id="ftree-tbody">${ftreeRenderRowsHtml()}</tbody>
        </table>
      </div>
      <div class="ftree-hint">Double-click a file to open. Right-click for options.</div>`, { icon: 'folder', xl: true });
  } catch (e) {
    toast(String(e), 'var(--red)');
  }
}

let settleState = { step: 1, damages: 0, desc: '', remarks: '' };
function openSettleWizard(step) {
  const d = state.recData;
  if (!d) return;
  if (step === 1) settleState = { step: 1, damages: 0, desc: '', remarks: '' };
  else settleState.step = step;
  const out = Math.max(0, d.balance), dep = Math.max(0, d.tenant.security_deposit);
  const totalOwed = out + (Number(settleState.damages)||0);
  const refund = Math.max(0, dep - totalOwed), shortfall = Math.max(0, totalOwed - dep);
  const titles = { 1: 'Step 1/3 · Outstanding Dues', 2: 'Step 2/3 · Damages & Repairs', 3: 'Step 3/3 · Final Reconciliation' };
  let body = `<div class="step-bar"><div style="width:${step*33.33}%"></div></div>`;
  if (step === 1) {
    const heldRes = Math.max(0, Number(d.held_reserve || 0));
    body += `<div class="${heldRes > 0.009 ? 'grid-3' : 'grid-2'} mb-14">
      <div class="card kpi"><span class="kpi-label">Outstanding Dues</span><div class="kpi-val" style="color:var(--red-fg)">${fmt(out)}</div></div>
      <div class="card kpi"><span class="kpi-label">Deposit Held</span><div class="kpi-val" style="color:var(--violet-fg)">${fmt(dep)}</div></div>
      ${heldRes > 0.009 ? `<div class="card kpi"><span class="kpi-label">Held Reserve</span><div class="kpi-val" style="color:var(--indigo-fg)">${fmt(heldRes)}</div></div>` : ''}
    </div>
    ${heldRes > 0.009 ? `<div class="banner banner-indigo mb-12">Note: <b>${fmt(heldRes)}</b> is still locked in Held Reserve — apply or return it before finalizing exit.</div>` : ''}
    <div class="row" style="justify-content:flex-end"><button type="button" class="btn btn-secondary" onclick="closeModal()">Cancel</button><button type="button" class="btn btn-primary" onclick="openSettleWizard(2)">Next: Damages →</button></div>`;
  } else if (step === 2) {
    body += `<div class="mb-12"><label class="field-lbl">Damage / Repair Charge (₹)</label><input type="number" step="0.01" min="0" class="input" value="${settleState.damages}" oninput="settleState.damages=parseFloat(this.value)||0" /></div>
    <div class="mb-14"><label class="field-lbl">Description</label><input class="input" value="${esc(settleState.desc)}" placeholder="e.g. Repainting & key replacement" oninput="settleState.desc=this.value" /></div>
    <div class="row" style="justify-content:space-between"><button type="button" class="btn btn-secondary" onclick="openSettleWizard(1)">← Back</button><button type="button" class="btn btn-primary" onclick="openSettleWizard(3)">Next: Reconcile →</button></div>`;
  } else {
    body += `<div class="grid-2 mb-12">
      <div class="card kpi"><span class="kpi-label">Total Owed</span><div class="kpi-val" style="color:var(--red-fg)">${fmt(totalOwed)}</div></div>
      <div class="card kpi"><span class="kpi-label">${refund>0?'Cash Refund':'Shortfall Owed'}</span><div class="kpi-val" style="color:${refund>0?'var(--green-fg)':'var(--amber-fg)'}">${fmt(refund>0?refund:shortfall)}</div></div>
    </div>
    <div class="mb-12"><label class="field-lbl">Final Remarks</label><input class="input" value="${esc(settleState.remarks)}" oninput="settleState.remarks=this.value" /></div>
    <div class="banner banner-amber">Marks <b>${esc(d.tenant.name)}</b> inactive, updates Excel ledgers, and exports dual A4 Final Settlement PDFs.</div>
    <div class="row" style="justify-content:space-between"><button type="button" class="btn btn-secondary" onclick="openSettleWizard(2)">← Back</button><button type="button" class="btn btn-danger" onclick="doSettleTenant()">Confirm Exit &amp; Settle</button></div>`;
  }
  openModal(titles[step], body, { icon: 'logout' });
}
async function doSettleTenant() {
  try {
    await invoke('settle_tenant', {
      input: {
        user_id: state.user.id, tenant_id: state.recTenantId,
        damages: Number(settleState.damages)||0, damage_desc: settleState.desc, remarks: settleState.remarks,
      }
    });
    closeModal(); await refreshGates(); await loadPageData('records'); updateSidebar(); renderView();
    toast('Tenant settled & dual A4 PDFs generated');
  } catch (e) { toast(String(e), 'var(--red)'); }
}

// =============================================================================
// Reports View (Balanced A4 Preview Cards + Custom Glass Dropdowns)
// =============================================================================
function renderReports() {
  const tenantItems = state.tenants.map((t) => ({ value: String(t.id), label: t.name }));
  return `
    <div class="page-hdr fade-up">
      <div>
        <h1 class="page-title">Reports</h1>
        <p class="page-sub">Export print-ready ISO A4 Glass Pill + Midnight Slate PDFs and raw CSV audits</p>
      </div>
    </div>
    <div class="grid-3 grow">
      <div class="card report-card fade-up" style="--d:30ms">
        <div class="doc-thumb">
          <div class="mini-a4">
            <div class="hd"></div>
            <div class="ln"></div>
            <div class="ln short"></div>
            <div class="tbl-mini"><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span></div>
            <div class="ln"></div>
            <div class="ln short"></div>
            <div class="pill"></div>
          </div>
        </div>
        <div class="report-copy">
          <div style="font-size:16px;font-weight:700">Monthly Summary PDF</div>
          <div class="page-sub">Portfolio totals, collection progress bar, and tenant balances on ISO A4.</div>
        </div>
        <div class="pin-bottom stack" style="gap:10px">
          ${dropdown('rp-m', reportMonthOptions().includes(state.reportMonth) ? state.reportMonth : currentMonthStr(), reportMonthOptions(), (v)=>{ state.reportMonth=v; }, { block:true, left:true })}
          <button type="button" class="btn btn-primary btn-full" onclick="doMonthlyReport()">${ic('dl',14)} Generate PDF</button>
        </div>
      </div>

      <div class="card report-card fade-up" style="--d:70ms">
        <div class="doc-thumb">
          <div class="mini-a4">
            <div class="hd" style="background:#0F766E"></div>
            <div class="ln"></div>
            <div class="ln short"></div>
            <div class="tbl-mini"><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span></div>
            <div class="ln"></div>
            <div class="pill" style="background:#0F766E"></div>
          </div>
        </div>
        <div class="report-copy">
          <div style="font-size:16px;font-weight:700">Tenant Statement PDF</div>
          <div class="page-sub">Chronological debit/credit running balance history on ISO A4.</div>
        </div>
        <div class="pin-bottom stack" style="gap:10px">
          ${dropdown('rp-t', String(state.reportTenantId || ''), tenantItems, (v)=>{ state.reportTenantId=parseInt(v,10); }, { block:true, left:true })}
          <button type="button" class="btn btn-primary btn-full" onclick="doStatementReport()">${ic('dl',14)} Generate Statement</button>
        </div>
      </div>

      <div class="card report-card fade-up" style="--d:110ms">
        <div class="doc-thumb">
          <div class="mini-a4 csv">
            <div class="hd" style="width:100%;background:#15803D"></div>
            <div class="tbl-mini" style="grid-template-columns:repeat(4,1fr);gap:5px"><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span><span></span></div>
            <div class="ln" style="margin-top:auto"></div>
            <div class="ln short"></div>
          </div>
        </div>
        <div class="report-copy">
          <div style="font-size:16px;font-weight:700">All Transactions CSV</div>
          <div class="page-sub">Complete accounting spreadsheet compatible with Excel &amp; LibreOffice.</div>
        </div>
        <div class="pin-bottom stack" style="gap:10px">
          <div style="height:36px;display:flex;align-items:center;justify-content:center;font-size:12px;color:var(--text-3);background:var(--surface-inset);border:1px solid var(--border);border-radius:10px">Includes bills, payments, advances &amp; exits</div>
          <button type="button" class="btn btn-secondary btn-full" onclick="doCsvExport()">${ic('dl',14)} Export CSV</button>
        </div>
      </div>
    </div>`;
}
async function doMonthlyReport() {
  const valid = reportMonthOptions();
  if (!valid.includes(state.reportMonth)) state.reportMonth = currentMonthStr();
  try {
    const p = await invoke('export_monthly_summary_pdf', { user_id: state.user.id, month_str: state.reportMonth });
    toast('Monthly Summary PDF saved'); openExternal(p);
  } catch (e) { toast(String(e), 'var(--red)'); }
}
async function doStatementReport() {
  if (!state.reportTenantId) return toast('Select a tenant first', 'var(--amber)');
  try {
    const p = await invoke('export_tenant_statement_pdf', { user_id: state.user.id, tenant_id: state.reportTenantId });
    toast('Tenant Statement PDF saved'); openExternal(p);
  } catch (e) { toast(String(e), 'var(--red)'); }
}
async function doCsvExport() {
  try {
    const p = await invoke('export_transactions_csv_cmd', { user_id: state.user.id });
    toast('Transactions CSV exported'); openExternal(p);
  } catch (e) { toast(String(e), 'var(--red)'); }
}
async function openExternal(path) {
  try { await invoke('open_path_cmd', { path }); }
  catch (e) { toast(String(e), 'var(--red)'); }
}

// =============================================================================
// Persistent Shell & View Renderer
// =============================================================================
function renderView() {
  const wrap = document.getElementById('view-root');
  if (!wrap) return renderRoot();
  const map = {
    dashboard: renderDashboard, owner: renderOwner, properties: renderProperties,
    tenants: renderTenants, water: renderWater, billing: renderBilling,
    records: renderRecords, reports: renderReports,
  };
  wrap.innerHTML = (map[state.page] || renderDashboard)();
}

function renderRoot() {
  const root = document.getElementById('app-root');
  if (!state.user) {
    root.innerHTML = renderAuth();
    applyTheme();
    return;
  }
  const activeIdx = Math.max(0, NAV_ITEMS.findIndex((n) => n.id === state.page));
  root.innerHTML = `
    <div class="shell">
      <aside class="sidebar">
        <div class="brand">
          <div class="brand-icon">A</div>
          <div>
            <div class="brand-name">Apex Ledger</div>
            <div class="brand-sub">Portfolio Suite · v${esc(state.status?.version || '1.4.0')}</div>
          </div>
        </div>
        <div class="nav-label">Workspace</div>
        <div class="nav-list">
          <div id="nav-pill" class="nav-pill" style="transform:translate3d(0, ${activeIdx * 39}px, 0)"></div>
          ${NAV_ITEMS.map((n) => `
            <button type="button" class="nav-btn ${state.page===n.id?'active':''}" data-nav="${n.id}" ${n.enabled()?'':'disabled'} onclick="navigate('${n.id}')">
              ${ic(n.icon, 16)}<span>${n.label}</span>
            </button>`).join('')}
        </div>
        <div class="sidebar-bottom">
          <div class="appearance-lbl"><span>Appearance</span><span id="theme-status" style="font-weight:500">System</span></div>
          ${themeSegmentedHtml()}
          <div class="version-line">${esc(state.ownerName || state.user.fullname)} · Offline</div>
        </div>
      </aside>
      <main class="main"><div class="content-wrap" id="view-root"></div></main>
    </div>`;
  applyTheme();
  renderView();
}

// =============================================================================
// Bootstrap
// =============================================================================
(async () => {
  applyTheme();
  try {
    state.status = await invoke('app_status');
    state.authTab = state.status.has_users ? 'login' : 'signup';
  } catch (err) {
    console.error('app_status error:', err);
  }
  renderRoot();
})();
