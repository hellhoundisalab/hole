"use strict";
// hole — client. No build step, no dependencies.

const ICONS = {
  copy: '<path d="M16 1H4c-1.1 0-2 .9-2 2v14h2V3h12V1zm3 4H8c-1.1 0-2 .9-2 2v14c0 1.1.9 2 2 2h11c1.1 0 2-.9 2-2V7c0-1.1-.9-2-2-2zm0 16H8V7h11v14z"/>',
  download: '<path d="M19 9h-4V3H9v6H5l7 7 7-7zM5 18v2h14v-2H5z"/>',
  del: '<path d="M6 19c0 1.1.9 2 2 2h8c1.1 0 2-.9 2-2V7H6v12zM19 4h-3.5l-1-1h-5l-1 1H5v2h14V4z"/>',
  purge: '<path d="M6 19c0 1.1.9 2 2 2h8c1.1 0 2-.9 2-2V7H6v12zm2.46-7.12l1.41-1.41L12 12.59l2.12-2.12 1.41 1.41L13.41 14l2.12 2.12-1.41 1.41L12 15.41l-2.12 2.12-1.41-1.41L10.59 14l-2.13-2.12zM15.5 4l-1-1h-5l-1 1H5v2h14V4z"/>',
  qr: '<path d="M3 11h8V3H3v8zm2-6h4v4H5V5zM3 21h8v-8H3v8zm2-6h4v4H5v-4zM13 3v8h8V3h-8zm6 6h-4V5h4v4zM19 19h2v2h-2zM13 13h2v2h-2zM15 15h2v2h-2zM13 17h2v2h-2zM15 19h2v2h-2zM17 17h2v2h-2zM17 13h2v2h-2zM19 15h2v2h-2z"/>',
  send: '<path d="M2.01 21L23 12 2.01 3 2 10l15 2-15 2z"/>',
  share: '<path d="M18 16.08c-.76 0-1.44.3-1.96.77L8.91 12.7c.05-.23.09-.46.09-.7s-.04-.47-.09-.7l7.05-4.11c.54.5 1.25.81 2.04.81 1.66 0 3-1.34 3-3s-1.34-3-3-3-3 1.34-3 3c0 .24.04.47.09.7L8.04 9.81C7.5 9.31 6.79 9 6 9c-1.66 0-3 1.34-3 3s1.34 3 3 3c.79 0 1.5-.31 2.04-.81l7.12 4.16c-.05.21-.08.43-.08.65 0 1.61 1.31 2.92 2.92 2.92s2.92-1.31 2.92-2.92-1.31-2.92-2.92-2.92z"/>',
  plus: '<path d="M19 13h-6v6h-2v-6H5v-2h6V5h2v6h6v2z"/>',
  left: '<path d="M20 11H7.83l5.59-5.59L12 4l-8 8 8 8 1.41-1.41L7.83 13H20v-2z"/>',
  right: '<path d="M12 4l-1.41 1.41L16.17 11H4v2h12.17l-5.58 5.59L12 20l8-8z"/>',
  globe: '<path d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm-1 17.93c-3.95-.49-7-3.85-7-7.93 0-.62.08-1.21.21-1.79L9 15v1c0 1.1.9 2 2 2v1.93zm6.9-2.54c-.26-.81-1-1.39-1.9-1.39h-1v-3c0-.55-.45-1-1-1H8v-2h2c.55 0 1-.45 1-1V7h2c1.1 0 2-.9 2-2v-.41c2.93 1.19 5 4.06 5 7.41 0 2.08-.8 3.97-2.1 5.39z"/>',
  person: '<path d="M12 12c2.21 0 4-1.79 4-4s-1.79-4-4-4-4 1.79-4 4 1.79 4 4 4zm0 2c-2.67 0-8 1.34-8 4v2h16v-2c0-2.66-5.33-4-8-4z"/>',
  login: '<path d="M11 7L9.6 8.4l2.6 2.6H2v2h10.2l-2.6 2.6L11 17l5-5-5-5zm9 12h-8v2h8c1.1 0 2-.9 2-2V5c0-1.1-.9-2-2-2h-8v2h8v14z"/>',
  logout: '<path d="M17 7l-1.41 1.41L18.17 11H8v2h10.17l-2.58 2.58L17 17l5-5zM4 5h8V3H4c-1.1 0-2 .9-2 2v14c0 1.1.9 2 2 2h8v-2H4V5z"/>',
  close: '<path d="M19 6.41L17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z"/>',
  check: '<path d="M9 16.17L4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z"/>',
  warn: '<path d="M1 21h22L12 2 1 21zm12-3h-2v-2h2v2zm0-4h-2v-4h2v4z"/>',
  text: '<path d="M3 18h12v-2H3v2zM3 6v2h18V6H3zm0 7h18v-2H3v2z"/>',
  file: '<path d="M14 2H6c-1.1 0-1.99.9-1.99 2L4 20c0 1.1.89 2 1.99 2H18c1.1 0 2-.9 2-2V8l-6-6zm2 16H8v-2h8v2zm0-4H8v-2h8v2zm-3-5V3.5L18.5 9H13z"/>',
  image: '<path d="M21 19V5c0-1.1-.9-2-2-2H5c-1.1 0-2 .9-2 2v14c0 1.1.9 2 2 2h14c1.1 0 2-.9 2-2zM8.5 13.5l2.5 3.01L14.5 12l4.5 6H5l3.5-4.5z"/>',
  video: '<path d="M18 4l2 4h-3l-2-4h-2l2 4h-3l-2-4H8l2 4H7L5 4H4c-1.1 0-1.99.9-1.99 2L2 18c0 1.1.9 2 2 2h16c1.1 0 2-.9 2-2V4h-4z"/>',
  audio: '<path d="M12 3v10.55c-.59-.34-1.27-.55-2-.55-2.21 0-4 1.79-4 4s1.79 4 4 4 4-1.79 4-4V7h4V3h-6z"/>',
  archive: '<path d="M20 6h-8l-2-2H4c-1.1 0-1.99.9-1.99 2L2 18c0 1.1.9 2 2 2h16c1.1 0 2-.9 2-2V8c0-1.1-.9-2-2-2zm-2 6h-2v2h2v2h-2v2h-2v-2h2v-2h-2v-2h2v-2h-2V8h2v2h2v2z"/>',
  code: '<path d="M9.4 16.6L4.8 12l4.6-4.6L8 6l-6 6 6 6 1.4-1.4zm5.2 0l4.6-4.6-4.6-4.6L16 6l6 6-6 6-1.4-1.4z"/>',
  binary: '<path d="M14 2H6c-1.1 0-2 .9-2 2v16c0 1.1.9 2 2 2h12c1.1 0 2-.9 2-2V8l-6-6zM9 18H7v-5h2v5zm4 0h-2v-7h2v7zm4 0h-2v-3h2v3zm-4-9V3.5L18.5 9H13z"/>',
  link: '<path d="M3.9 12c0-1.71 1.39-3.1 3.1-3.1h4V7H7c-2.76 0-5 2.24-5 5s2.24 5 5 5h4v-1.9H7c-1.71 0-3.1-1.39-3.1-3.1zM8 13h8v-2H8v2zm9-6h-4v1.9h4c1.71 0 3.1 1.39 3.1 3.1s-1.39 3.1-3.1 3.1h-4V17h4c2.76 0 5-2.24 5-5s-2.24-5-5-5z"/>',
  open: '<path d="M19 19H5V5h7V3H5c-1.11 0-2 .9-2 2v14c0 1.1.89 2 2 2h14c1.1 0 2-.9 2-2v-7h-2v7zM14 3v2h3.59l-9.83 9.83 1.41 1.41L19 6.41V10h2V3h-7z"/>',
  term: '<path d="M4 4h16a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zm0 4v10h16V8H4zm2.3 2.2l1.4-1.4 3.7 3.7-3.7 3.7-1.4-1.4 2.3-2.3-2.3-2.3zM12 15h6v2h-6v-2z"/>',
  keys: '<path d="M20 5H4c-1.1 0-1.99.9-1.99 2L2 17c0 1.1.9 2 2 2h16c1.1 0 2-.9 2-2V7c0-1.1-.9-2-2-2zm-9 3h2v2h-2V8zm0 3h2v2h-2v-2zM8 8h2v2H8V8zm0 3h2v2H8v-2zm-1 2H5v-2h2v2zm0-3H5V8h2v2zm9 7H8v-2h8v2zm0-4h-2v-2h2v2zm0-3h-2V8h2v2zm3 3h-2v-2h2v2zm0-3h-2V8h2v2z"/>',
  reset: '<path d="M12 5V1L7 6l5 5V7c3.31 0 6 2.69 6 6s-2.69 6-6 6-6-2.69-6-6H4c0 4.42 3.58 8 8 8s8-3.58 8-8-3.58-8-8-8z"/>',
  incognito: '<path d="M12 7c2.76 0 5 2.24 5 5 0 .65-.13 1.26-.36 1.83l2.92 2.92c1.51-1.26 2.7-2.89 3.43-4.75-1.73-4.39-6-7.5-11-7.5-1.4 0-2.74.25-3.98.7l2.16 2.16C10.74 7.13 11.35 7 12 7zM2 4.27l2.28 2.28.46.46C3.08 8.3 1.78 10.02 1 12c1.73 4.39 6 7.5 11 7.5 1.55 0 3.03-.3 4.38-.84l.42.42L19.73 22 21 20.73 3.27 3 2 4.27zM7.53 9.8l1.55 1.55c-.05.21-.08.43-.08.65 0 1.66 1.34 3 3 3 .22 0 .44-.03.65-.08l1.55 1.55c-.67.33-1.41.53-2.2.53-2.76 0-5-2.24-5-5 0-.79.2-1.53.53-2.2zm4.31-.78l3.15 3.15.02-.16c0-1.66-1.34-3-3-3l-.17.01z"/>',
  mcp: '<path d="M7 2v5H4v4a6 6 0 0 0 5 5.91V22h6v-5.09A6 6 0 0 0 20 11V7h-3V2h-2v5H9V2H7zm-1 7h12v2a4 4 0 0 1-4 4h-4a4 4 0 0 1-4-4V9z"/>',
  lock: '<path d="M18 8h-1V6c0-2.76-2.24-5-5-5S7 3.24 7 6v2H6c-1.1 0-2 .9-2 2v10c0 1.1.9 2 2 2h12c1.1 0 2-.9 2-2V10c0-1.1-.9-2-2-2zm-6 9c-1.1 0-2-.9-2-2s.9-2 2-2 2 .9 2 2-.9 2-2 2zm3.1-9H8.9V6c0-1.71 1.39-3.1 3.1-3.1 1.71 0 3.1 1.39 3.1 3.1v2z"/>',
  bell: '<path d="M12 22c1.1 0 2-.9 2-2h-4c0 1.1.89 2 2 2zm6-6v-5c0-3.07-1.64-5.64-4.5-6.32V4c0-.83-.67-1.5-1.5-1.5s-1.5.67-1.5 1.5v.68C7.63 5.36 6 7.92 6 11v5l-2 2v1h16v-1l-2-2z"/>',
  bellOff: '<path d="M20 18.69L7.84 6.14 5.27 3.49 4 4.76l2.8 2.8v.01c-.52.99-.8 2.16-.8 3.42v5l-2 2v1h13.73l2 2L21 19.72l-1-1.03zM12 22c1.11 0 2-.89 2-2h-4c0 1.11.89 2 2 2zm6-7.32V11c0-3.08-1.64-5.64-4.5-6.32V4c0-.83-.67-1.5-1.5-1.5s-1.5.67-1.5 1.5v.68c-.15.03-.29.08-.42.12-.1.03-.2.07-.3.11h-.01c-.01 0-.01 0-.02.01-.23.09-.46.2-.68.31 0 0-.01 0-.01.01L18 14.68z"/>',
  storage: '<path d="M12 3C7.58 3 4 4.79 4 7v10c0 2.21 3.58 4 8 4s8-1.79 8-4V7c0-2.21-3.58-4-8-4zm0 2c3.87 0 6 1.5 6 2s-2.13 2-6 2-6-1.5-6-2 2.13-2 6-2zm6 12c0 .5-2.13 2-6 2s-6-1.5-6-2v-2.23c1.61.78 3.72 1.23 6 1.23s4.39-.45 6-1.23V17zm0-4.5c0 .5-2.13 2-6 2s-6-1.5-6-2v-2.23c1.61.78 3.72 1.23 6 1.23s4.39-.45 6-1.23v2.23z"/>',
  down: '<path d="M20 12l-1.41-1.41L13 16.17V4h-2v12.17l-5.58-5.59L4 12l8 8 8-8z"/>',
  up: '<path d="M4 12l1.41 1.41L11 7.83V20h2V7.83l5.58 5.59L20 12l-8-8-8 8z"/>',
  eye: '<path d="M12 4.5C7 4.5 2.73 7.61 1 12c1.73 4.39 6 7.5 11 7.5s9.27-3.11 11-7.5c-1.73-4.39-6-7.5-11-7.5zM12 17c-2.76 0-5-2.24-5-5s2.24-5 5-5 5 2.24 5 5-2.24 5-5 5zm0-8c-1.66 0-3 1.34-3 3s1.34 3 3 3 3-1.34 3-3-1.34-3-3-3z"/>',
  auto: '<path d="M12 22c5.52 0 10-4.48 10-10S17.52 2 12 2 2 6.48 2 12s4.48 10 10 10zm1-17.93c3.94.49 7 3.85 7 7.93s-3.05 7.44-7 7.93V4.07z"/>',
  light: '<circle cx="12" cy="12" r="4.5"/><path d="M11 1h2v3h-2zM11 20h2v3h-2zM1 11h3v2H1zM20 11h3v2h-3zM4.22 5.64l1.42-1.42 2.12 2.12-1.42 1.42zM16.24 17.66l1.42-1.42 2.12 2.12-1.42 1.42zM4.22 18.36l2.12-2.12 1.42 1.42-2.12 2.12zM16.24 6.34l2.12-2.12 1.42 1.42-2.12 2.12z"/>',
  dark: '<path d="M12 3c-4.97 0-9 4.03-9 9s4.03 9 9 9 9-4.03 9-9c0-.46-.04-.92-.1-1.36-.98 1.37-2.58 2.26-4.4 2.26-2.98 0-5.4-2.42-5.4-5.4 0-1.81.89-3.42 2.26-4.4-.44-.06-.9-.1-1.36-.1z"/>',
};

const svg = (name, extra = "") => `<svg viewBox="0 0 24 24" aria-hidden="true" ${extra}>${ICONS[name] || ""}</svg>`;
const $ = (id) => document.getElementById(id);
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);

/** A wedge that grows with the lifetime: a tiny clock face, no words. */
function pie(frac) {
  if (frac >= 0.999) return `<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9"/></svg>`;
  const a = frac * 2 * Math.PI;
  const x = (12 + 9 * Math.sin(a)).toFixed(2), y = (12 - 9 * Math.cos(a)).toFixed(2);
  return `<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" stroke-width="2" opacity=".45"/><path d="M12 12V3A9 9 0 ${frac > 0.5 ? 1 : 0} 1 ${x} ${y}Z"/></svg>`;
}

function fmtSize(n) {
  if (n < 1024) return `${n} B`;
  const u = ["KB", "MB", "GB", "TB"];
  let i = -1;
  do { n /= 1024; i++; } while (n >= 1024 && i < u.length - 1);
  return `${n < 10 ? n.toFixed(1) : Math.round(n)} ${u[i]}`;
}

function fmtLeft(ms) {
  const s = Math.max(0, Math.ceil(ms / 1000));
  if (s > 3540) return `${Math.round(s / 3600)}h`;
  if (s >= 60) return `${Math.ceil(s / 60)}′`;
  return `${s}″`;
}

function fmtTtl(s) {
  if (s % 3600 === 0) return `${s / 3600}h`;
  if (s % 60 === 0) return `${s / 60}′`;
  return `${s}″`;
}

// ---------- theme ----------

const THEMES = ["auto", "light", "dark"];
function currentTheme() {
  try { return localStorage.getItem("hole.theme") || "auto"; } catch (e) { return "auto"; }
}
function applyTheme(t) {
  if (t === "auto") delete document.documentElement.dataset.theme;
  else document.documentElement.dataset.theme = t;
  try { t === "auto" ? localStorage.removeItem("hole.theme") : localStorage.setItem("hole.theme", t); } catch (e) {}
  const b = $("theme");
  if (b) {
    b.innerHTML = svg(t);
    b.dataset.tip = `theme: ${t}`;
    b.dataset.key = "T";
    b.setAttribute("aria-label", `theme: ${t}`);
    if (typeof tipFor !== "undefined" && tipFor === b) showTip(b);
  }
}
const nextTheme = () => applyTheme(THEMES[(THEMES.indexOf(currentTheme()) + 1) % THEMES.length]);

// ---------- snackbar + clipboard ----------

let snackTimer;
function snack(icon, text = "", err = false) {
  const el = $("snack");
  if (!el) return;
  el.innerHTML = svg(icon) + (text ? `<span>${esc(text)}</span>` : "");
  el.classList.toggle("err", err);
  el.classList.add("show");
  clearTimeout(snackTimer);
  snackTimer = setTimeout(() => el.classList.remove("show"), err ? 3200 : 1600);
}

async function copyText(text) {
  try {
    if (navigator.clipboard && window.isSecureContext) {
      await navigator.clipboard.writeText(text);
      return true;
    }
  } catch (e) { /* fall through */ }
  const ta = document.createElement("textarea");
  ta.value = text;
  ta.setAttribute("readonly", "");
  ta.style.cssText = "position:fixed;left:-9999px;top:0;opacity:0";
  document.body.appendChild(ta);
  ta.select();
  let ok = false;
  try { ok = document.execCommand("copy"); } catch (e) {}
  ta.remove();
  return ok;
}

// ---------- countdown rings ----------

const R = 17, C = 2 * Math.PI * R;
function ringSvg() {
  return `<svg viewBox="0 0 40 40"><circle class="track" cx="20" cy="20" r="${R}"/><circle class="arc" cx="20" cy="20" r="${R}" stroke-dasharray="${C}" stroke-dashoffset="0"/></svg><span class="left"></span>`;
}
function updateRing(el, left, total) {
  const frac = Math.max(0, Math.min(1, left / total));
  el.querySelector(".arc").style.strokeDashoffset = String(C * (1 - frac));
  el.querySelector(".left").textContent = fmtLeft(left);
  el.classList.toggle("low", left < 20000);
}

// ======================================================================
// text page (/i/<id> for a text item)

function textPage() {
  const t = currentTheme();
  if (t !== "auto") document.documentElement.dataset.theme = t;
  const body = document.body;
  const skew = Number(body.dataset.now) - Date.now();
  const expires = Number(body.dataset.expires);
  const ring = $("ring");
  ring.classList.add("ring");
  ring.innerHTML = ringSvg();
  const total = Math.max(60000, expires - (Date.now() + skew));
  const tick = () => {
    const left = expires - (Date.now() + skew);
    updateRing(ring, left, total);
    if (left <= 0) location.reload();
  };
  tick();
  setInterval(tick, 1000);
  $("copy").addEventListener("click", async () => {
    snack((await copyText($("text").textContent)) ? "check" : "warn");
  });
  const pre = $("text");
  if (pre.hasAttribute("data-reveal")) {
    const toggle = () => pre.classList.toggle("revealed");
    pre.addEventListener("click", toggle);
    document.addEventListener("keydown", (e) => { if (e.key === "h" && !e.ctrlKey && !e.metaKey) toggle(); });
  }
}

// ======================================================================
// board page: personal pane on the left, public on the right

const WIDE = window.matchMedia("(min-width: 860px) and (min-aspect-ratio: 1/1)");

const S = {
  state: null,
  boards: {},          // "me" | "public" -> { key, items: Map(id -> {item, el, total}), list, pane, count }
  avail: [],           // boards this viewer can use, left to right
  active: location.pathname.replace(/\/+$/, "") === "/me" ? "me" : "public",   // shown on narrow screens
  skew: 0,
  ttl: null,
  choosing: null,      // payload waiting in the chooser
  dragItem: null,      // item being dragged between panes
  lastD: 0,            // time of the last "d" (d d deletes)
  sel: new Set(),      // selected item ids (Ctrl/Shift click, Shift+arrows, Ctrl+A, long-press)
  secret: false,       // typing hidden, new items read-once
  notify: false,       // sound + notification when something lands on the personal board
  mine: new Set(),     // ids put in from this tab (no notification for those)
  loadedMe: false,
  touchSel: false,     // selection started by a long-press: taps toggle
  customTtl: null,     // an account's own lifetime (seconds), from the dial
  lastDigit: 0, lastDigitAt: 0,
  dial: null,
  fallen: [],          // the black hole: removed / expired items, purged after `grace`
  grace: 15000,
  fallSel: 0,
  risen: new Set(),    // just brought back: leaves the hole panel without falling in
  holeReturn: null,
  deleting: new Set(), // deletes in flight: whichever removes the card sends it into the hole
  lastDown: 0,         // ↓ ↓ jumps to the black hole
  anchor: null,        // where a Shift range starts
  returnFocus: null,
};

const now = () => Date.now() + S.skew;
const STILL = window.matchMedia("(prefers-reduced-motion: reduce)");
const easing = (name) => getComputedStyle(document.documentElement).getPropertyValue(name).trim() || "ease-out";

/** FLIP: change the list, then let every item that moved glide from where it was. */
function flip(container, mutate) {
  if (!container || STILL.matches) { mutate(); return; }
  const before = new Map();
  for (const el of container.children) before.set(el, el.getBoundingClientRect().top);
  mutate();
  const ease = easing("--glide");
  for (const el of container.children) {
    const top = before.get(el);
    if (top === undefined || el.classList.contains("leaving") || !el.animate) continue;
    const dy = top - el.getBoundingClientRect().top;
    if (Math.abs(dy) > 1) el.animate([{ transform: `translateY(${dy}px)` }, { transform: "none" }], { duration: 320, easing: ease });
  }
}
const typing = () => { const a = document.activeElement; return a && (a.tagName === "TEXTAREA" || a.tagName === "INPUT"); };
/** Both panes side by side (wide screen and both boards usable). */
const dual = () => WIDE.matches && S.avail.length === 2;
const other = (b) => (b === "me" ? "public" : "me");
const COARSE = window.matchMedia("(pointer: coarse)");
/** Personal board: its owner may delete anything; public: only whoever put it in. */
const canDelete = (item, board) => board === "me" || own(item);
const lifetime = (item) => (item.ttl ? item.ttl * 1000 : Math.max(1000, item.expires - item.created));
const boardName = (b) => (b === "me" ? "personal" : "public");
/** Put in by this viewer: as the account, or as this browser without login. */
const own = (item) => (S.state.me ? item.from === S.state.me : !!(S.state.tag && !item.from && item.from_anon === S.state.tag));
/** Hover hint with its shortcut, also the accessible name. */
const tipAttrs = (label, key) => `data-tip="${esc(label)}"${key ? ` data-key="${esc(key)}"` : ""} aria-label="${esc(label)}"`;

async function api(path, opts = {}) {
  const res = await fetch(path, { credentials: "same-origin", ...opts });
  if (res.status === 204) return null;
  let data = null;
  try { data = await res.json(); } catch (e) {}
  if (!res.ok) throw new Error((data && data.error) || String(res.status));
  return data;
}

// ---------- layout ----------

function boardGlyph(key, cls = "") {
  if (key === "public") return svg("globe");
  return S.state.me ? `<span class="avatar ${cls}">${esc(S.state.me[0])}</span>` : svg("incognito");
}

function buildLayout() {
  const st = S.state;
  S.avail = ["me"];
  if (st.public) S.avail.push("public");
  if (!S.avail.includes(S.active)) S.active = S.avail[0];

  const panes = $("panes");
  panes.innerHTML = S.avail.map((k) => {
    const head = k === "me"
      ? (st.me ? `<span class="avatar">${esc(st.me[0])}</span><span class="pane-name">${esc(st.me)}</span>` : svg("incognito"))
      : svg("globe");
    return `<section class="pane" data-board="${k}">
      <header class="pane-head">${head}<span class="count"></span></header>
      <button class="add-box" data-board="${k}" ${tipAttrs(`add files to ${boardName(k)}`, k === "me" ? "[" : "]")}>${svg("plus")}</button>
      <div class="list"></div></section>`;
  }).join("");
  for (const k of S.avail) {
    const pane = panes.querySelector(`.pane[data-board="${k}"]`);
    S.boards[k] = { key: k, items: new Map(), pane, list: pane.querySelector(".list"), count: pane.querySelector(".count"), add: pane.querySelector(".add-box") };
  }

  // narrow-screen switch
  const sw = $("boards");
  sw.hidden = S.avail.length < 2;
  sw.innerHTML = S.avail.map((k) =>
    `<a class="seg" data-board="${k}" href="${k === "me" ? "/me" : "/"}" ${tipAttrs(boardName(k), k === "me" ? "←" : "→")}>${boardGlyph(k)}</a>`).join("");
  sw.onclick = (e) => {
    const a = e.target.closest(".seg");
    if (!a) return;
    e.preventDefault();
    setActive(a.dataset.board);
  };

  // tools, centred: help, curl, theme, incognito, log in/out
  const tools = [
    `<button class="icon-btn" id="keys" ${tipAttrs("shortcuts", "?")}>${svg("keys")}</button>`,
    `<button class="icon-btn" id="curl" ${tipAttrs(st.mcp ? "curl · MCP" : "curl")}>${svg("term")}</button>`,
    `<button class="icon-btn" id="theme"></button>`,
    `<button class="icon-btn" id="secret"></button>`,
    `<button class="icon-btn" id="bell"></button>`,
  ];
  if (st.account) {
    tools.push(`<button class="icon-btn ${st.incognito ? "on" : ""}" id="incognito" ${tipAttrs(st.incognito ? `incognito off · back to ${st.account}` : "incognito", "A")}>${svg("incognito")}</button>`);
    tools.push(`<a class="icon-btn" href="/auth/logout" ${tipAttrs(`log out · ${st.account}`)}>${svg("logout")}</a>`);
  } else if (st.auth === "oidc") {
    tools.push(`<a class="icon-btn" href="/auth/login?ret=${encodeURIComponent(location.pathname)}" ${tipAttrs("log in")}>${svg("login")}</a>`);
  }
  $("tools").innerHTML = tools.join("");
  paintToggles();
  $("send").outerHTML = `<button class="send-btn" id="send" disabled ${tipAttrs("drop it", "⏎")}>${svg("send")}</button>`;
  applyTheme(currentTheme());
  setActive(S.active, true);
  layoutMode();
}

/** Secret mode and the bell: button looks + what they change. */
function paintToggles() {
  const sec = $("secret"), bell = $("bell");
  if (sec) {
    sec.innerHTML = svg("lock");
    sec.classList.toggle("on", S.secret);
    sec.dataset.tip = S.secret ? "secret on: hidden typing, read-once items" : "secret: hidden typing, read-once items";
    sec.dataset.key = "H";
    sec.setAttribute("aria-label", "secret mode");
    sec.setAttribute("aria-pressed", String(S.secret));
  }
  if (bell) {
    bell.innerHTML = svg(S.notify ? "bell" : "bellOff");
    bell.classList.toggle("on", S.notify);
    bell.dataset.tip = S.notify ? "notifications on" : "notifications off";
    bell.dataset.key = "N";
    bell.setAttribute("aria-label", "notifications");
    bell.setAttribute("aria-pressed", String(S.notify));
  }
  document.body.classList.toggle("secret", S.secret);
  $("front").classList.toggle("secret", S.secret);
  const send = $("send");
  if (send) send.dataset.tip = S.secret ? "drop it · read once" : "drop it";
}

function toggleSecret() {
  S.secret = !S.secret;
  paintToggles();
  snack("lock", S.secret ? "read once" : "");
}

let audio = null;
async function toggleNotify() {
  if (!S.notify) {
    if ("Notification" in window && Notification.permission === "default") {
      try { await Notification.requestPermission(); } catch (e) {}
    }
    try { audio = audio || new (window.AudioContext || window.webkitAudioContext)(); } catch (e) {}
  }
  S.notify = !S.notify;
  try { localStorage.setItem("hole.notify", S.notify ? "1" : "0"); } catch (e) {}
  paintToggles();
  if (S.notify && "Notification" in window && Notification.permission === "denied") snack("warn", "sound only", true);
}

/** Two soft notes, like something dropping in. */
function chime() {
  if (!audio) return;
  try {
    const t = audio.currentTime;
    [660, 880].forEach((f, i) => {
      const o = audio.createOscillator(), g = audio.createGain();
      o.type = "sine";
      o.frequency.value = f;
      g.gain.setValueAtTime(0, t + i * 0.12);
      g.gain.linearRampToValueAtTime(0.12, t + i * 0.12 + 0.02);
      g.gain.exponentialRampToValueAtTime(0.0001, t + i * 0.12 + 0.35);
      o.connect(g).connect(audio.destination);
      o.start(t + i * 0.12);
      o.stop(t + i * 0.12 + 0.4);
    });
  } catch (e) {}
}

function arrived(items) {
  if (!S.notify || !items.length || (!document.hidden && document.hasFocus())) return;
  chime();
  if ("Notification" in window && Notification.permission === "granted") {
    const first = items[0];
    const body = items.length > 1 ? `${items.length} items` : first.once ? "🔒" : (first.kind === "text" ? first.text || "text" : first.name);
    try { new Notification(S.state.name, { body, icon: "/assets/icon-192.png", tag: "hole" }); } catch (e) {}
  }
}

function setActive(key, quiet) {
  S.active = key;
  document.body.dataset.active = key;
  $("boards").querySelectorAll(".seg").forEach((s) => s.toggleAttribute("aria-current", s.dataset.board === key));
  if (!quiet) history.replaceState(null, "", key === "me" ? "/me" : "/");
}

function layoutMode() {
  document.body.classList.toggle("dual", dual());
  placeDivider();
}

/** The line between the panes runs down to just above the black hole; while the hole is
 * selected or shows its items it pulls back up, clear of them. */
function placeDivider() {
  const line = $("divider"), wrap = $("hole-wrap"), right = document.querySelector('.pane[data-board="public"]');
  if (!line || !wrap || !right || !dual()) return;
  const bar = document.querySelector(".bar").getBoundingClientRect();
  const panes = $("panes").getBoundingClientRect();
  const top = wrap.getBoundingClientRect().top;
  const hole = $("hole").getBoundingClientRect();
  const lit = wrap.classList.contains("lit"), items = wrap.classList.contains("has-items");
  const open = items && (lit || wrap.matches(":hover"));
  // asleep it is only the small orb in the middle of its box (see drawHole): come closer to that
  const orb = hole.top + hole.height * 0.56 - hole.width * 0.47 * 0.12 * 1.6;
  const end = open ? top + $("hole-panel").offsetTop - 18
    : lit ? hole.top - 40
    : items || wrap.matches(":hover") ? hole.top - 16
    : orb - 18;
  line.style.left = `${Math.round(right.getBoundingClientRect().left)}px`;
  line.style.top = `${Math.max(bar.bottom, panes.top)}px`;
  line.style.bottom = `${Math.max(0, window.innerHeight - end)}px`;
}

function ttlButtons() {
  const ttls = ttlList();
  const max = Math.max(...ttls);
  return ttls.map((t, i) =>
    `<button class="ttl" role="radio" data-ttl="${t}" aria-checked="${t === S.ttl}" ${tipAttrs(`lifetime ${fmtTtl(t)}`, String(i + 1))}>${pie(t / max)}<span>${fmtTtl(t).replace(/[′″]$/, "")}</span></button>`
  ).join("");
}
function renderTtls() {
  if (S.ttl === null) {
    try { S.customTtl = Number(localStorage.getItem("hole.customTtl")) || null; } catch (e) {}
    if (S.customTtl && S.customTtl > S.state.ttls[S.state.ttls.length - 1]) S.customTtl = null;
  }
  const ttls = ttlList();
  if (S.ttl === null) {
    let saved = null;
    try { saved = Number(localStorage.getItem("hole.ttl")); } catch (e) {}
    const usual = ttls.filter((t) => t <= 300);
    S.ttl = ttls.includes(saved) ? saved : (usual.length ? usual[usual.length - 1] : ttls[0]);
  }
  $("ttls").innerHTML = ttlButtons();
  const ft = $("front").querySelector(".ttls");
  if (ft) ft.innerHTML = ttlButtons();
}
function setTtl(t) {
  S.ttl = t;
  try { localStorage.setItem("hole.ttl", String(t)); } catch (e) {}
  renderTtls();
}

// ---------- items ----------

const TEXT_EXT = /\.(txt|md|log|json|ya?ml|toml|ini|conf|cfg|env|csv|tsv|xml|html?|css|js|mjs|ts|tsx|jsx|rs|py|go|c|h|cpp|hpp|cs|java|kt|swift|rb|php|sh|bash|ps1|bat|sql|lua|dockerfile|gitignore)$/i;
function kindGlyph(item) {
  if (item.kind === "text") return "text";
  const m = item.mime || "";
  if (m.startsWith("image/")) return "image";
  if (m.startsWith("video/")) return "video";
  if (m.startsWith("audio/")) return "audio";
  if (/zip|tar|7z|rar|gzip|compressed/.test(m)) return "archive";
  if (m.startsWith("text/") || /json|xml|javascript|yaml|toml|x-sh/.test(m) || TEXT_EXT.test(item.name)) return "code";
  return "file";
}

function leadHtml(item) {
  const m = item.mime || "";
  if (item.once) return `<button class="lead once" data-act="preview" ${tipAttrs("preview · read once", "Space")}>${svg("lock")}</button>`;
  const inner = m.startsWith("image/") && item.size < 25 * 1024 * 1024
    ? `<img src="/i/${item.id}?raw=1" alt="" loading="lazy" draggable="false">`
    : svg(kindGlyph(item));
  return `<button class="lead ${item.kind === "text" ? "text" : ""}" data-act="preview" ${tipAttrs("preview", "Space")}>${inner}</button>`;
}

function itemHtml(item, board) {
  const st = S.state;
  const text = item.kind === "text";
  const main = text
    ? (item.once
      ? (item.title ? `<div class="title secret-name">${esc(item.title)}</div>` : `<div class="snippet masked">• • •</div>`)
      : `<div class="snippet">${esc(item.text || "")}${item.size > (item.text || "").length + 8 ? "…" : ""}</div>`)
    : `<div class="title">${esc(item.once && item.title ? item.title : item.name)}</div>`;
  const from = item.from && item.from !== st.me ? `<span class="avatar sm" ${tipAttrs(`from ${item.from}`)}>${esc(item.from[0])}</span>` : "";
  const primary = text
    ? `<button class="icon-btn tonal" data-act="copy" ${tipAttrs("copy text", "⏎")}>${svg("copy")}</button>`
    : `<a class="icon-btn tonal" href="/i/${item.id}" download data-act="dl" ${tipAttrs("download", "⏎")}>${svg("download")}</a>`;
  const target = other(board);
  const mine = own(item);
  const move = S.avail.includes(target)
    ? `<button class="icon-btn" data-act="${mine ? "move" : "copyto"}" ${tipAttrs(`${mine ? "move" : "copy"} to ${boardName(target)}`, mine ? "M" : "C")}>${svg(target === "me" ? "left" : "right")}</button>` : "";
  const share = st.me && st.users.length
    ? `<button class="icon-btn" data-act="send" ${tipAttrs("send to someone", "S")}>${svg("share")}</button>` : "";
  const mcp = st.me && st.mcp && board === "me"
    ? `<button class="icon-btn ${item.mcp ? "on" : ""}" data-act="mcp" aria-pressed="${!!item.mcp}" ${tipAttrs(item.mcp ? "visible to MCP" : "hidden from MCP", "V")}>${svg("mcp")}</button>` : "";
  const del = canDelete(item, board)
    ? `<button class="icon-btn danger" data-act="del" ${tipAttrs("delete", "D D")}>${svg("del")}</button>` : "";
  return `
    ${leadHtml(item)}
    <div class="body">${main}<div class="meta">${from}<span>${fmtSize(item.size)}</span></div></div>
    <div class="actions">
      ${move}${share}${mcp}
      <button class="icon-btn" data-act="qr" ${tipAttrs("QR code", "Q")}>${svg("qr")}</button>
      ${del}
      ${primary}
    </div>
    <button class="ring" data-act="reset" ${tipAttrs("restart timer", "R")}>${ringSvg()}</button>`;
}

function render(key, items) {
  const B = S.boards[key];
  if (!B) return;
  const seen = new Set();
  for (const item of items) {
    seen.add(item.id);
    let entry = B.items.get(item.id);
    if (!entry) {
      const el = document.createElement("article");
      el.className = "item";
      el.tabIndex = 0;
      el.draggable = !COARSE.matches;
      el.dataset.id = item.id;
      el.dataset.board = key;
      el.innerHTML = itemHtml(item, key);
      entry = { item, el, total: lifetime(item) };
      B.items.set(item.id, entry);
    } else {
      // flags shown on the card changed (MCP visibility): redraw its insides, keep the element
      if (entry.item.mcp !== item.mcp) entry.el.innerHTML = itemHtml(item, key);
      entry.item = item;
      entry.total = lifetime(item);
    }
  }
  // gone from the server list: expired ones fall into the hole, moved or deleted elsewhere just fade
  for (const [id, entry] of B.items) if (!seen.has(id)) removeEntry(B, id, entry, S.deleting.delete(id) || entry.item.expires <= now() + 1500);
  // newest first, below uploads in flight; only move what is out of place (moving restarts animations)
  flip(B.list, () => {
    let cursor = B.list.firstChild;
    const skip = () => {
      while (cursor && (cursor.classList.contains("pending") || cursor.classList.contains("leaving"))) cursor = cursor.nextSibling;
    };
    for (const item of items) {
      const el = B.items.get(item.id).el;
      skip();
      if (el === cursor) cursor = cursor.nextSibling;
      else B.list.insertBefore(el, cursor);
    }
  });
  tick();
}

function removeEntry(B, id, entry, toHole = false) {
  B.items.delete(id);
  if (S.sel.delete(id)) paintSel();
  if (document.activeElement === entry.el) {
    const list = navList(B.key);
    const i = list.indexOf(entry.el);
    const next = list[i + 1] || list[i - 1];
    if (next) next.focus();
  }
  if (toHole && !STILL.matches) {
    flyToHole(entry.el);
    entry.el.style.visibility = "hidden";
    flip(entry.el.parentNode, () => entry.el.remove());
    refreshHoleSoon();
    return;
  }
  entry.el.classList.add("leaving");
  setTimeout(() => flip(entry.el.parentNode, () => entry.el.remove()), 180);
}

function tick() {
  const t = now();
  for (const B of Object.values(S.boards)) {
    for (const [id, e] of B.items) {
      const left = e.item.expires - t;
      if (left <= 0) { removeEntry(B, id, e, true); continue; }
      updateRing(e.el.querySelector(".ring"), left, e.total);
    }
    B.count.textContent = B.items.size ? String(B.items.size) : "";
  }
}

const refreshTimers = {};
function refreshSoon(key) {
  clearTimeout(refreshTimers[key]);
  refreshTimers[key] = setTimeout(() => refresh(key), 80);
}
async function refresh(key) {
  try {
    const t0 = Date.now();
    const data = await api(`/api/items?board=${key}`);
    S.skew = data.now - Math.round((t0 + Date.now()) / 2);
    const before = new Set(S.boards[key] ? S.boards[key].items.keys() : []);
    render(key, data.items);
    if (key === "me") {
      if (S.loadedMe) arrived(data.items.filter((i) => !before.has(i.id) && !S.mine.has(i.id)));
      S.loadedMe = true;
    }
  } catch (e) { /* the next change event retries */ }
}

function connect() {
  const es = new EventSource(`/api/events?boards=${S.avail.join(",")}`);
  es.addEventListener("hello", () => { S.avail.forEach(refreshSoon); refreshHoleSoon(); });
  es.addEventListener("change", (e) => {
    String(e.data).split(",").forEach((k) => S.avail.includes(k) && refreshSoon(k));
    refreshHoleSoon();
  });
}

function findEntry(id) {
  for (const B of Object.values(S.boards)) {
    const e = B.items.get(id);
    if (e) return { B, entry: e };
  }
  return null;
}

// ---------- selection ----------

function itemEls(board) {
  const B = S.boards[board];
  return B ? [...B.list.querySelectorAll(".item:not(.pending):not(.leaving)")] : [];
}
/** Selected ids in screen order (personal pane first). */
function selected() {
  return S.avail.flatMap((b) => itemEls(b).map((el) => el.dataset.id)).filter((id) => S.sel.has(id));
}
function setSel(ids) {
  S.sel = new Set(ids);
  paintSel();
}
function paintSel() {
  for (const B of Object.values(S.boards)) for (const [id, e] of B.items) e.el.classList.toggle("selected", S.sel.has(id));
  const bar = $("selbar");
  const n = S.sel.size;
  bar.classList.toggle("show", n > 1);
  bar.querySelector(".sel-count").textContent = String(n);
}
function toggleSel(id) {
  if (S.sel.has(id)) S.sel.delete(id); else S.sel.add(id);
  S.anchor = id;
  paintSel();
}
function selectRange(toId) {
  const found = findEntry(toId);
  if (!found) return;
  const els = itemEls(found.B.key).map((el) => el.dataset.id);
  const a = els.indexOf(S.anchor), b = els.indexOf(toId);
  if (a < 0) { setSel([toId]); S.anchor = toId; return; }
  setSel(els.slice(Math.min(a, b), Math.max(a, b) + 1));
}
/** The selection when this item is part of it, else just the item. */
function targets(id) {
  return S.sel.has(id) && S.sel.size > 1 ? selected() : [id];
}

const BATCH = new Set(["del", "purge", "reset", "move", "copyto", "dl", "copy", "mcp"]);

async function batch(what, ids) {
  const items = ids.map(findEntry).filter(Boolean);
  if (what === "del" || what === "purge") {
    const ok = items.filter(({ B, entry }) => canDelete(entry.item, B.key));
    ok.forEach(({ entry }) => S.deleting.add(entry.item.id));
    await Promise.all(ok.map(({ B, entry }) => api(`/api/items/${entry.item.id}${what === "purge" ? "?purge=1" : ""}`, { method: "DELETE" })
      .then(() => B.items.has(entry.item.id) && removeEntry(B, entry.item.id, entry, true)).catch(() => {})));
    if (ok.length < items.length) snack("warn", `${items.length - ok.length} not yours`, true);
    setSel([]);
  } else if (what === "mcp") {
    const mine = items.filter(({ B }) => B.key === "me");
    const on = mine.some(({ entry }) => !entry.item.mcp);
    await Promise.all(mine.map(({ entry }) => setMcp(entry.item.id, on)));
    snack("mcp", on ? "visible" : "hidden");
  } else if (what === "reset") {
    await Promise.all(items.map(({ entry }) => act("reset", entry.item.id)));
  } else if (what === "move" || what === "copyto") {
    let skipped = 0;
    for (const { B, entry } of items) {
      if (what === "move" && !own(entry.item)) { skipped++; continue; }
      await sendTo(entry.item, other(B.key), what === "move" ? "move" : "copy", true);
    }
    snack(skipped ? "warn" : what === "move" ? "right" : "copy", skipped ? `${skipped} not yours` : String(items.length - skipped), !!skipped);
    setSel([]);
  } else if (what === "dl" || what === "copy") {
    const texts = items.filter(({ entry }) => entry.item.kind === "text");
    const files = items.filter(({ entry }) => entry.item.kind === "file");
    files.forEach(({ entry }, i) => setTimeout(() => {
      const a = document.createElement("a");
      a.href = `/i/${entry.item.id}`;
      a.download = entry.item.name;
      a.click();
    }, i * 250));
    if (texts.length) {
      const all = await Promise.all(texts.map(async ({ entry }) => {
        const it = entry.item;
        if (it.size <= (it.text || "").length) return it.text;
        try { return await (await fetch(`/i/${it.id}?raw=1`)).text(); } catch (e) { return it.text || ""; }
      }));
      snack((await copyText(all.join("\n\n"))) ? "check" : "warn", files.length ? `${texts.length} + ${files.length}` : String(texts.length));
    }
  }
}

/** Selection bar: send the whole selection to a pane (own items move, others' are copied). */
async function batchTo(to) {
  const ids = selected();
  for (const id of ids) {
    const f = findEntry(id);
    if (f && f.B.key !== to) await sendTo(f.entry.item, to, "auto", true);
  }
  snack(to === "me" ? "left" : "right", String(ids.length));
  setSel([]);
}

function buildSelbar() {
  const bar = document.createElement("div");
  bar.className = "selbar";
  bar.id = "selbar";
  bar.innerHTML = `<span class="sel-count"></span>
    ${S.avail.includes("me") ? `<button class="icon-btn" data-sel="me" ${tipAttrs("to personal (own move, others copy)")}>${svg("left")}</button>` : ""}
    ${S.avail.includes("public") ? `<button class="icon-btn" data-sel="public" ${tipAttrs("to public (own move, others copy)")}>${svg("right")}</button>` : ""}
    <button class="icon-btn" data-sel="dl" ${tipAttrs("download files · copy texts", "⏎")}>${svg("download")}</button>
    <button class="icon-btn" data-sel="reset" ${tipAttrs("restart timers", "R")}>${svg("reset")}</button>
    <button class="icon-btn danger" data-sel="del" ${tipAttrs("delete", "D D")}>${svg("del")}</button>
    <button class="icon-btn" data-sel="clear" ${tipAttrs("clear selection", "Esc")}>${svg("close")}</button>`;
  document.body.appendChild(bar);
  bar.onclick = (e) => {
    const b = e.target.closest("[data-sel]");
    if (!b) return;
    const what = b.dataset.sel;
    if (what === "clear") setSel([]);
    else if (what === "me" || what === "public") batchTo(what);
    else batch(what, selected());
  };
}

// ---------- item actions ----------

async function act(what, id, el) {
  if (what === "cancel") {
    const art = el && el.closest(".item");
    if (art && art._xhr) art._xhr.abort();
    return;
  }
  if (BATCH.has(what)) {
    const ids = targets(id);
    if (ids.length > 1) return batch(what, ids);
  }
  const found = findEntry(id);
  if (!found) return;
  const { B, entry } = found;
  const item = entry.item;
  switch (what) {
    case "copy": {
      let text = item.text || "";
      if (item.size > text.length) {
        try { text = await (await fetch(`/i/${id}?raw=1`)).text(); } catch (err) {}
      }
      snack((await copyText(text)) ? "check" : "warn");
      break;
    }
    case "dl": {
      if (item.kind === "text") return act("copy", id);
      const a = document.createElement("a");
      a.href = `/i/${id}`;
      a.download = item.name;
      a.click();
      break;
    }
    case "link":
      snack((await copyText(`${location.origin}/i/${id}`)) ? "link" : "warn");
      break;
    case "del":
    case "purge":
      if (!canDelete(item, B.key)) { snack("warn", "not yours", true); break; }
      S.deleting.add(id);
      try {
        await api(`/api/items/${id}${what === "purge" ? "?purge=1" : ""}`, { method: "DELETE" });
        if (B.items.has(id)) removeEntry(B, id, entry, true);
      }
      catch (err) { snack("warn", err.message, true); }
      break;
    case "mcp":
      if (B.key !== "me" || !S.state.me || !S.state.mcp) break;
      await setMcp(id, !item.mcp);
      break;
    case "reset":
      try {
        const it = await api(`/api/items/${id}/touch`, { method: "POST" });
        entry.item = it;
        entry.total = lifetime(it);
        const ring = entry.el.querySelector(".ring");
        ring.classList.remove("spin");
        void ring.offsetWidth;
        ring.classList.add("spin");
        tick();
      } catch (err) { snack("warn", err.message, true); }
      break;
    case "move":
      if (!own(item)) { snack("warn", "not yours", true); break; }
      await sendTo(item, other(B.key), "move");
      break;
    case "copyto":
      await sendTo(item, other(B.key), "copy");
      break;
    case "qr": showQr(item); break;
    case "send": if (S.state.me && S.state.users.length) showSend(item); break;
    case "preview": showPreview(item); break;
  }
}

async function setMcp(id, on) {
  try {
    const it = await api(`/api/items/${id}/mcp`, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ on }) });
    const f = findEntry(id);
    if (f) { f.entry.el.innerHTML = itemHtml(it, f.B.key); f.entry.item = it; tick(); }
  } catch (e) { snack("warn", e.message, true); }
}

async function sendTo(item, to, mode = "auto", quiet = false, place = {}) {
  if (to !== "me" && to !== "public" && !S.state.me) return null;
  try {
    const r = await api(`/api/items/${item.id}/send`, {
      method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ to, mode, ...place }),
    });
    if (!quiet) snack(r.copied ? "copy" : (to === "me" ? "left" : to === "public" ? "right" : "check"));
    return r.item;
  } catch (err) {
    snack("warn", err.message, true);
    return null;
  }
}

function onListClick(e) {
  const btn = e.target.closest("[data-act]");
  const art = e.target.closest(".item");
  if (!art) return;
  const id = art.dataset.id;
  if ((e.ctrlKey || e.metaKey || e.shiftKey) && !e.target.closest(".actions, .ring") && !art.classList.contains("pending")) {
    e.preventDefault();
    if (e.shiftKey && S.anchor) selectRange(id);
    else toggleSel(id);
    art.focus();
    return;
  }
  if (!btn) {
    if (S.sel.size) setSel([]);
    S.anchor = id;
    const snip = e.target.closest(".snippet");
    if (snip && !window.getSelection().toString()) snip.classList.toggle("open");
    return;
  }
  if (btn.dataset.act === "dl") return;   // the link downloads by itself
  e.preventDefault();
  act(btn.dataset.act, art.dataset.id, btn);
}

// ---------- dialogs ----------

function openDialog(html, cls = "", kind = "") {
  const dlg = $("dlg");
  if (!dlg.open) S.returnFocus = document.activeElement;
  dlg.className = cls;
  dlg.dataset.kind = kind;
  $("dlg-body").innerHTML = html;
  if (!dlg.open) dlg.showModal();
  return dlg;
}

function showQr(item) {
  const url = `${location.origin}/i/${item.id}`;
  const dlg = openDialog(`
    <img class="qr" src="/i/${item.id}/qr.svg" alt="QR">
    <div class="url-row"><code>${esc(url)}</code>
      <button class="icon-btn" data-copy ${tipAttrs("copy link", "L")}>${svg("link")}</button>
      <a class="icon-btn" href="${esc(url)}" target="_blank" rel="noopener" ${tipAttrs("open")}>${svg("open")}</a></div>`, "", "qr");
  dlg.querySelector("[data-copy]").onclick = async () => snack((await copyText(url)) ? "check" : "warn");
}

function showSend(item) {
  const st = S.state;
  const chips = st.users.map((u) => `<button class="chip" data-to="${esc(u)}"><span class="avatar">${esc(u[0])}</span><span>${esc(u)}</span></button>`);
  const dlg = openDialog(`<div class="dlg-head">${svg("share")}</div><div class="chips">${chips.join("")}</div>`, "", "send");
  dlg.querySelector(".chips").onclick = (e) => {
    const c = e.target.closest("[data-to]");
    if (!c) return;
    dlg.close();
    sendTo(item, c.dataset.to);
  };
  const first = dlg.querySelector(".chip");
  if (first) first.focus();
}

const cmdRow = (line, icon, tip = "copy") =>
  `<div class="url-row">${svg(icon, 'style="width:18px;height:18px;opacity:.6"')}<pre class="cmd">${esc(line)}</pre><button class="icon-btn" data-cmd="${esc(line)}" ${tipAttrs(tip)}>${svg("copy")}</button></div>`;

/** Console: curl one-liners and, when enabled, the MCP endpoint with this account's token. */
async function showCurl(fresh) {
  const o = location.origin;
  const st = S.state;
  let html = `<div class="dlg-head">${svg("term")}<span class="dlg-title">curl</span></div>`
    + cmdRow(`curl -T file.zip ${o}/`, "plus")
    + cmdRow(`echo hello | curl --data-binary @- ${o}/`, "text")
    + cmdRow(`curl -OJ ${o}/i/<id>`, "download");
  if (st.mcp) {
    const add = `claude mcp add --transport http hole ${o}/mcp`;
    html += `<div class="dlg-head">${svg("mcp")}<span class="dlg-title">MCP</span></div>`;
    if (!st.me) {
      html += cmdRow(add, "globe", "copy · public board only")
        + `<p class="dlg-note">${svg("login")} log in for a token that adds your personal board</p>`;
    } else {
      let created = null;
      try { created = (await api("/api/token")).created; } catch (e) {}
      if (fresh) {
        html += cmdRow(`${add} --header "Authorization: Bearer ${fresh}"`, "person", "copy · with your token")
          + cmdRow(fresh, "keys", "copy token")
          + `<p class="dlg-note">${svg("warn")} shown once: copy it now</p>`;
      } else {
        html += cmdRow(add, "globe", "copy · public board only");
      }
      html += `<div class="token-row">${svg("keys")}<span>${created ? new Date(created).toLocaleString() : "no token"}</span><span class="spacer"></span>
        <button class="icon-btn" data-token="new" ${tipAttrs(created ? "new token (the old one stops working)" : "create a token")}>${svg(created ? "reset" : "plus")}</button>
        ${created ? `<button class="icon-btn danger" data-token="revoke" ${tipAttrs("revoke the token")}>${svg("del")}</button>` : ""}</div>`;
    }
  }
  const dlg = openDialog(html, "wide-dlg", "curl");
  dlg.querySelectorAll("[data-cmd]").forEach((b) => b.onclick = async () => snack((await copyText(b.dataset.cmd)) ? "check" : "warn"));
  dlg.querySelectorAll("[data-token]").forEach((b) => b.onclick = async () => {
    try {
      if (b.dataset.token === "new") showCurl((await api("/api/token", { method: "POST" })).token);
      else { await api("/api/token", { method: "DELETE" }); showCurl(); snack("check"); }
    } catch (e) { snack("warn", e.message, true); }
  });
}

const KEYS = [
  ["text box", [
    ["⏎", "drop it", "send"], ["⏎ ⏎", "to personal", "left"], ["⇧ ⏎", "new line", "text"],
    ["↓", "to the items (last line)", "file"], ["Esc", "leave", "close"],
  ]],
  ["dropping", [
    ["←  →", "personal · public", "send"], ["1 2 3", "lifetime (twice: dial)", "reset"], ["/", "edit text (Esc ⏎ end)", "text"],
    ["Esc", "back", "close"],
  ]],
  ["items", [
    ["↑ ↓", "pick", "file"], ["←  →", "other pane", "right"], ["⏎", "copy text · download", "copy"],
    ["Space", "preview on / off", "eye"], ["H", "show a secret (in preview)", "lock"], ["C", "copy to the other pane", "copy"], ["M", "move there (own only)", "right"],
    ["D D  ⌫", "delete (into the black hole)", "del"], ["D D D", "purge now", "purge"], ["R", "restart timer", "reset"], ["Q", "QR code", "qr"], ["L", "copy link", "link"],
    ["S", "send to someone", "share"], ["V", "MCP: show / hide (personal)", "mcp"],
    ["Ctrl / ⇧ click", "select several", "check"], ["⇧ ↑ ↓", "extend selection", "check"],
    ["Ctrl A", "select the pane", "check"], ["Esc", "clear selection", "close"],
    ["drag", "reorder · other pane · desktop", "open"],
  ]],
  ["black hole", [
    ["↓ ↓", "jump in (or ↓ past the last item)", "down"], ["←  →", "pick", "file"], ["Space", "preview", "eye"],
    ["⏎", "bring back", "up"], ["D D D  ⌫", "purge now", "purge"], ["↑  Esc", "back out", "close"],
  ]],
  ["lifetime dial", [
    ["1 1", "open (accounts; or double-click)", "reset"], ["← → ↑ ↓", "minus / plus", "reset"], ["0-9", "type minutes", "text"],
    ["⏎", "use it", "check"], ["Esc", "leave unchanged", "close"],
  ]],
  ["anywhere", [
    ["/", "type", "text"], ["O", "add files", "plus"], ["[  ]", "add files: personal · public", "plus"],
    ["1 2 3", "lifetime", "reset"], ["T", "theme", "auto"], ["H", "secret: hidden, read once", "lock"],
    ["N", "notifications", "bell"], ["A", "incognito", "incognito"], ["?", "this sheet", "keys"],
  ]],
];
function showKeys() {
  openDialog(`<div class="dlg-head">${svg("keys")}</div><div class="keys-cols">${KEYS.map(([title, rows]) =>
    `<section><h3>${esc(title)}</h3><div class="keys-grid">${rows.map(([k, label, ic]) =>
      `<kbd>${esc(k)}</kbd>${svg(ic)}<span>${esc(label)}</span>`).join("")}</div></section>`).join("")}</div>`, "wide-dlg", "keys");
}

/** Text, image, audio or video preview. Files of unknown type are sniffed for text. */
async function showPreview(item) {
  const raw = `/i/${item.id}?raw=1`;
  const name = item.once ? (item.title || (item.kind === "text" ? "" : item.name)) : (item.kind === "text" ? "" : item.name);
  const head = `<div class="dlg-head preview-head">${svg(item.once ? "lock" : kindGlyph(item))}<span class="title">${esc(name)}</span><span class="spacer"></span>
    <a class="icon-btn" href="/i/${item.id}" download ${tipAttrs("download")}>${svg("download")}</a>
    <button class="icon-btn" data-close ${tipAttrs("close", "Space")}>${svg("close")}</button></div>`;
  const m = item.mime || "";
  let dlg;
  if (item.kind === "file" && m.startsWith("image/")) {
    dlg = openDialog(head + `<img class="preview-img${item.once ? " masked" : ""}" src="${raw}" alt="">`, "wide-dlg", "preview");
  } else if (item.kind === "file" && m.startsWith("video/")) {
    dlg = openDialog(head + `<video class="preview-img" src="${raw}" controls autoplay></video>`, "wide-dlg", "preview");
  } else if (item.kind === "file" && m.startsWith("audio/")) {
    dlg = openDialog(head + `<audio src="${raw}" controls autoplay style="width:100%"></audio>`, "wide-dlg", "preview");
  } else {
    dlg = openDialog(head + `<pre class="preview-text">…</pre>`, "wide-dlg", "preview");
    const LIMIT = 512 * 1024;
    let text = null;
    let more = false;
    try {
      // a read-once item is read whole: a partial read would not count, and it is gone afterwards
      const res = await fetch(raw, item.once ? {} : { headers: { Range: `bytes=0-${LIMIT - 1}` } });
      const buf = new Uint8Array(await res.arrayBuffer());
      more = item.size > buf.length;
      if (!buf.subarray(0, 8192).includes(0)) {
        text = new TextDecoder("utf-8").decode(buf);
        if ((text.slice(0, 8192).match(/�/g) || []).length > 8) text = null;
      }
    } catch (e) {}
    if (!dlg.open) return;
    const pre = dlg.querySelector(".preview-text");
    if (!pre) return;
    if (text === null) {
      pre.outerHTML = `<div class="preview-binary">${svg("binary")}<span>${fmtSize(item.size)}</span></div>`;
    } else {
      pre.textContent = text + (more ? "\n…" : "");
      if (item.once) pre.classList.add("masked");
      const cb = document.createElement("button");
      cb.className = "icon-btn";
      cb.setAttribute("data-tip", "copy text");
      cb.setAttribute("aria-label", "copy text");
      cb.innerHTML = svg("copy");
      cb.onclick = async () => snack((await copyText(text)) ? "check" : "warn");
      dlg.querySelector(".preview-head .spacer").after(cb);
    }
  }
  dlg.querySelector("[data-close]").onclick = () => dlg.close();
  if (item.once) {
    dlg.dataset.secret = "1";
    dlg.querySelector(".dlg-body").addEventListener("click", (e) => { if (e.target.closest(".masked, .revealed")) revealSecret(); });
  } else delete dlg.dataset.secret;
}

/** Tap or h: show / hide a secret in the preview. */
function revealSecret() {
  $("dlg").querySelectorAll(".masked, .revealed").forEach((el) => {
    el.classList.toggle("revealed");
    el.classList.toggle("masked");
  });
}

// ---------- the chooser: left = personal, right = public ----------

function payloadHtml(p) {
  const title = p.title ? `<div class="front-title">${svg("lock")}<span>${esc(p.title)}</span></div>` : "";
  if (p.text !== undefined) return `${title}<textarea class="front-text" rows="1" readonly ${tipAttrs("edit text", "/")}>${esc(p.text)}</textarea>`;
  const files = p.files.slice(0, 6).map((f) => `<div class="front-file">${svg("file")}<span>${esc(f.name)}</span><small>${fmtSize(f.size)}</small></div>`).join("");
  return files + (p.files.length > 6 ? `<div class="front-file more">+${p.files.length - 6}</div>` : "");
}

/** Shows the two halves. With a payload it waits for a side; without one it is the file drop target. */
function openChooser(payload) {
  S.choosing = payload || null;
  hideTip();
  // keys now pick the side and lifetime instead of typing
  if (payload && document.activeElement) document.activeElement.blur();
  const ch = $("chooser");
  const sides = payload || dual() ? S.avail : [S.active];
  $("halves").innerHTML = sides.map((k) => {
    const key = sides.length > 1 ? `<kbd>${k === "me" ? "←" : "→"}</kbd>` : "";
    return `<div class="half" data-board="${k}">${k === "me" ? key + boardGlyph(k, "big") : boardGlyph(k, "big") + key}</div>`;
  }).join("");
  const front = $("front");
  front.hidden = !payload;
  ch.classList.toggle("dropping", !payload);
  ch.hidden = false;
  if (payload) {
    front.innerHTML = `<div class="front-card">${payloadHtml(payload)}</div><div class="ttls">${ttlButtons()}</div>`;
    const ft = front.querySelector(".front-text");
    if (ft) sizeFront(ft);
    // jump from the text box to the front
    const from = $("bubble").getBoundingClientRect();
    const card = front.querySelector(".front-card");
    const to = card.getBoundingClientRect();
    if (card.animate && from.width && !STILL.matches) {
      const dx = from.left + from.width / 2 - (to.left + to.width / 2);
      const dy = from.top + from.height / 2 - (to.top + to.height / 2);
      card.animate([
        { transform: `translate(${dx}px, ${dy}px) scale(.85)`, opacity: .4 },
        { opacity: 1, offset: .35 },
        { transform: "none", opacity: 1 },
      ], { duration: 240, easing: easing("--spring") });
    }
  }
  requestAnimationFrame(() => ch.classList.add("show"));
}

function sizeFront(t) {
  t.style.height = "auto";
  t.style.height = `${Math.min(t.scrollHeight, window.innerHeight * 0.45)}px`;
}
const editingFront = () => $("front").classList.contains("editing");
/** `/` while primed: edit the text in place (`/` is then just a character); Esc or Enter ends it, Shift+Enter: new line. */
function editFront(on) {
  const t = $("front").querySelector(".front-text");
  if (!t || !S.choosing) return;
  hideTip();
  if (on) {
    t.readOnly = false;
    $("front").classList.add("editing");
    t.focus();
    t.setSelectionRange(t.value.length, t.value.length);
  } else {
    t.readOnly = true;
    $("front").classList.remove("editing");
    S.choosing.text = t.value;
    if (S.choosing.fromComposer) { $("text").value = t.value; growText(); }
    t.blur();
  }
}

function closeChooser() {
  const ch = $("chooser");
  $("front").classList.remove("editing");
  ch.classList.remove("show");
  ch.hidden = true;
  S.choosing = null;
  $("halves").querySelectorAll(".half").forEach((h) => h.classList.remove("hot"));
}

async function choose(board) {
  const p = S.choosing;
  closeChooser();
  if (p) await deliverTo(p, board);
}

/** Text or files from the composer, a paste or the file picker: ask for the side when both panes show. */
function deliver(p) {
  if (dual()) openChooser(p);
  else deliverTo(p, S.active);
}

async function deliverTo(p, board) {
  if (p.text !== undefined) {
    if (await uploadText(p.text, board, p.title) && p.fromComposer) {
      $("text").value = "";
      $("title").value = "";
      growText();
    }
  } else {
    p.files.forEach((f) => uploadFile(f, board));
  }
  if (!dual() && board !== S.active) setActive(board);
}

// ---------- uploads ----------

function uploadFile(file, board) {
  const st = S.state;
  const B = S.boards[board];
  if (!B) return;
  if (file.size > st.max_size) { snack("warn", `> ${fmtSize(st.max_size)}`, true); return; }
  if (file.size === 0) { snack("warn", "0 B", true); return; }
  const el = document.createElement("article");
  el.className = "item pending";
  el.innerHTML = `<div class="lead">${svg("download")}</div>
    <div class="body"><div class="title">${esc(file.name)}</div><div class="progress"><i></i></div><div class="meta"><span class="pct">0%</span><span>${fmtSize(file.size)}</span></div></div>
    <div class="actions"><button class="icon-btn" data-act="cancel" ${tipAttrs("cancel")}>${svg("close")}</button></div>`;
  flip(B.list, () => B.list.prepend(el));
  const xhr = new XMLHttpRequest();
  el._xhr = xhr;
  const q = new URLSearchParams({ board, kind: "file", name: file.name, ttl: String(S.ttl), once: S.secret ? "1" : "0" });
  if (secretTitle()) q.set("title", secretTitle());
  xhr.open("POST", `/api/items?${q}`);
  if (file.type) xhr.setRequestHeader("Content-Type", file.type);
  xhr.upload.onprogress = (e) => {
    if (!e.lengthComputable) return;
    const p = Math.floor((e.loaded / e.total) * 100);
    el.querySelector(".progress > i").style.width = `${p}%`;
    el.querySelector(".pct").textContent = `${p}%`;
  };
  const done = () => { flip(el.parentNode, () => el.remove()); tick(); };
  xhr.onload = () => {
    done();
    if (xhr.status >= 200 && xhr.status < 300) {
      try { S.mine.add(JSON.parse(xhr.responseText).id); } catch (e) {}
      refreshSoon(board);
      return;
    }
    let msg = String(xhr.status);
    try { msg = JSON.parse(xhr.responseText).error || msg; } catch (e) {}
    snack("warn", msg, true);
  };
  xhr.onerror = () => { done(); snack("warn", "network", true); };
  xhr.onabort = done;
  xhr.send(file);
}

/** The secret's optional title, from the field above the text (secret mode only). */
function secretTitle() {
  return S.secret ? $("title").value.trim() : "";
}

async function uploadText(text, board, title = secretTitle()) {
  if (!text.trim()) return false;
  const q = new URLSearchParams({ board, kind: "text", ttl: String(S.ttl), once: S.secret ? "1" : "0" });
  if (S.secret && title) q.set("title", title);
  try {
    const it = await api(`/api/items?${q}`, { method: "POST", headers: { "Content-Type": "text/plain; charset=utf-8" }, body: text });
    if (it) S.mine.add(it.id);
    refreshSoon(board);
    return true;
  } catch (e) {
    snack("warn", e.message, true);
    return false;
  }
}

function growText() {
  const ta = $("text");
  ta.style.height = "auto";
  ta.style.height = `${Math.min(ta.scrollHeight, window.innerHeight * 0.4)}px`;
  $("send").disabled = !ta.value.trim();
  $("bubble").classList.toggle("has-text", ta.value.length > 0);
}

let pickTarget = null;   // null: ask with the chooser
function pickFiles(board) {
  pickTarget = board || null;
  $("file").click();
}

function pastedName(f, i) {
  if (f.name && f.name !== "image.png") return f.name;
  const ext = (f.type.split("/")[1] || "bin").replace("jpeg", "jpg");
  return `paste-${new Date().toISOString().replace(/[:.]/g, "-")}${i ? "-" + i : ""}.${ext}`;
}

function setupInput() {
  const ta = $("text");
  ta.addEventListener("input", growText);
  // the title field (secret mode): Enter goes on to the text
  $("title").addEventListener("keydown", (e) => {
    const t = $("title");
    const atEnd = t.selectionStart === t.value.length && t.selectionEnd === t.value.length;
    if (e.key === "Enter" || e.key === "ArrowDown" || (e.key === "ArrowRight" && atEnd)) {
      // on to the secret itself, at its start
      e.preventDefault();
      e.stopPropagation();
      ta.focus();
      ta.setSelectionRange(0, 0);
    } else if (e.key === "Escape") t.blur();
  });
  const submit = () => {
    if (!ta.value.trim()) return;
    deliver({ text: ta.value, fromComposer: true, title: secretTitle() });
  };
  $("send").onclick = submit;
  ta.addEventListener("keydown", (e) => {
    if (e.key === "Enter" && !e.shiftKey && !e.isComposing) { e.preventDefault(); e.stopPropagation(); submit(); }
    else if (e.key === "Escape") ta.blur();
    else if (S.secret && !e.shiftKey && ta.selectionStart === ta.selectionEnd
      && ((e.key === "ArrowUp" && !ta.value.slice(0, ta.selectionStart).includes("\n")) || (e.key === "ArrowLeft" && ta.selectionStart === 0))) {
      // first line (or very start) of the secret: up to its title
      e.preventDefault();
      e.stopPropagation();
      const t = $("title");
      t.focus();
      t.setSelectionRange(t.value.length, t.value.length);
    }
    else if (e.key === "ArrowDown" && !e.shiftKey && ta.selectionStart === ta.selectionEnd && !ta.value.includes("\n", ta.selectionEnd)) {
      // caret on the last line: on to the personal items
      e.preventDefault();
      e.stopPropagation();
      focusAt(dual() ? "me" : S.active, 1);
    }
  });
  const ttlClick = (e) => {
    const b = e.target.closest(".ttl");
    if (b) setTtl(Number(b.dataset.ttl));
  };
  $("ttls").onclick = ttlClick;
  // double click / double tap on a lifetime: the dial (accounts)
  const dial = (e) => { if (e.target.closest(".ttl") && S.state.me) { e.preventDefault(); openDial(); } };
  $("ttls").addEventListener("dblclick", dial);
  $("front").addEventListener("dblclick", dial);
  $("front").onclick = (e) => {
    if (e.target.classList.contains("front-text") && !editingFront()) { editFront(true); return; }
    ttlClick(e);
  };
  $("front").addEventListener("input", (e) => { if (e.target.classList.contains("front-text")) sizeFront(e.target); });
  $("file").onchange = (e) => {
    const files = [...e.target.files];
    e.target.value = "";
    if (!files.length) return;
    if (pickTarget) files.forEach((f) => uploadFile(f, pickTarget));
    else deliver({ files });
  };
  $("panes").addEventListener("click", (e) => {
    const add = e.target.closest("button.add-box");
    if (add) { pickFiles(add.dataset.board); return; }
    onListClick(e);
  });

  // paste anywhere: files and (when not typing) text go up through the chooser
  document.addEventListener("paste", (e) => {
    const cd = e.clipboardData;
    if (!cd || !$("chooser").hidden) return;
    const files = [...cd.files];
    if (files.length) {
      e.preventDefault();
      deliver({ files: files.map((f, i) => new File([f], pastedName(f, i), { type: f.type })) });
      return;
    }
    if (typing()) return;
    const text = cd.getData("text");
    if (text) { e.preventDefault(); deliver({ text }); }
  });

  $("halves").addEventListener("click", (e) => {
    const h = e.target.closest(".half");
    if (h && S.choosing) choose(h.dataset.board);
  });

  // files dragged in from outside: split drop target
  let depth = 0;
  const hasFiles = (e) => e.dataTransfer && [...e.dataTransfer.types].includes("Files");
  window.addEventListener("dragenter", (e) => {
    if (!hasFiles(e) || S.dragItem) return;
    if (depth++ === 0) openChooser(null);
  });
  window.addEventListener("dragleave", (e) => {
    if (!hasFiles(e) || S.dragItem) return;
    if (--depth <= 0) { depth = 0; closeChooser(); }
  });
  window.addEventListener("dragover", (e) => {
    if (!hasFiles(e) || S.dragItem) return;
    e.preventDefault();
    const h = e.target.closest && e.target.closest(".half");
    $("halves").querySelectorAll(".half").forEach((x) => x.classList.toggle("hot", x === h));
  });
  window.addEventListener("drop", (e) => {
    if (!hasFiles(e) || S.dragItem) return;
    e.preventDefault();
    depth = 0;
    const h = e.target.closest && e.target.closest(".half");
    const board = h ? h.dataset.board : S.active;
    closeChooser();
    [...e.dataTransfer.files].forEach((f) => uploadFile(f, board));
  });

  setupItemDrag();
}

/** Items: drag within a pane to reorder, to the other pane to move (own) or copy (others'),
 *  out of the browser to save (Chrome/Edge: Explorer, Finder, desktop). Drags the selection. */
function setupItemDrag() {
  const panes = $("panes");
  const gap = document.createElement("div");
  gap.className = "drop-gap";
  let target = null;   // { board, above, below }

  const clear = () => {
    gap.remove();
    target = null;
    panes.querySelectorAll(".pane").forEach((p) => p.classList.remove("drop-ok"));
  };

  panes.addEventListener("mousedown", (e) => {
    // Shift-click selects items, not text
    if (e.shiftKey && e.target.closest(".item")) e.preventDefault();
  });

  panes.addEventListener("dragstart", (e) => {
    const art = e.target.closest && e.target.closest(".item:not(.pending)");
    if (!art) return;
    const found = findEntry(art.dataset.id);
    if (!found) return;
    const it = found.entry.item;
    const ids = targets(it.id);
    S.dragItem = { ids, board: art.dataset.board };
    hideTip();
    const url = `${location.origin}/i/${it.id}`;
    e.dataTransfer.effectAllowed = "copyMove";
    e.dataTransfer.setData("application/x-hole", ids.join(","));
    e.dataTransfer.setData("text/uri-list", url);
    e.dataTransfer.setData("text/plain", it.kind === "text" ? (it.text || url) : url);
    // Chrome/Edge: dropping on Explorer/Finder/the desktop saves the file
    const safe = (n) => n.replace(/[:\\/]/g, "_");
    if (it.kind === "file") e.dataTransfer.setData("DownloadURL", `${(it.mime || "application/octet-stream").split(";")[0]}:${safe(it.name)}:${url}`);
    else e.dataTransfer.setData("DownloadURL", `text/plain:hole-${it.id}.txt:${url}?raw=1`);
    if (ids.length > 1) {
      const badge = document.createElement("div");
      badge.className = "drag-badge";
      badge.textContent = String(ids.length);
      document.body.appendChild(badge);
      e.dataTransfer.setDragImage(badge, 16, 16);
      setTimeout(() => badge.remove(), 0);
    }
    requestAnimationFrame(() => ids.forEach((id) => { const f = findEntry(id); if (f) f.entry.el.classList.add("dragging"); }));
  });

  panes.addEventListener("dragend", () => {
    panes.querySelectorAll(".item.dragging").forEach((el) => el.classList.remove("dragging"));
    S.dragItem = null;
    clear();
  });

  panes.addEventListener("dragover", (e) => {
    if (!S.dragItem) return;
    const pane = e.target.closest(".pane");
    if (!pane || !S.avail.includes(pane.dataset.board)) { clear(); return; }
    e.preventDefault();
    const board = pane.dataset.board;
    const list = S.boards[board].list;
    const els = itemEls(board).filter((el) => !S.dragItem.ids.includes(el.dataset.id));
    let i = els.findIndex((el) => { const r = el.getBoundingClientRect(); return e.clientY < r.top + r.height / 2; });
    if (i < 0) i = els.length;
    const before = els[i] || null;
    if (gap.parentNode !== list || gap.nextElementSibling !== before) {
      if (before) list.insertBefore(gap, before); else list.appendChild(gap);
    }
    target = { board, above: els[i - 1] ? els[i - 1].dataset.id : null, below: before ? before.dataset.id : null };
    const across = board !== S.dragItem.board;
    panes.querySelectorAll(".pane").forEach((p) => p.classList.toggle("drop-ok", across && p === pane));
    const allOwn = S.dragItem.ids.every((id) => { const f = findEntry(id); return f && own(f.entry.item); });
    e.dataTransfer.dropEffect = across && !allOwn ? "copy" : "move";
  });

  panes.addEventListener("dragleave", (e) => {
    if (S.dragItem && !panes.contains(e.relatedTarget)) clear();
  });

  panes.addEventListener("drop", async (e) => {
    if (!S.dragItem || !target) return;
    e.preventDefault();
    const { ids, board: from } = S.dragItem;
    const t = target;
    clear();
    let above = t.above;
    if (t.board === from) {
      for (const id of ids) {
        try { await api(`/api/items/${id}/place`, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ above, below: t.below }) }); } catch (err) {}
        above = id;
      }
      refreshSoon(from);
    } else {
      let copied = 0;
      for (const id of ids) {
        const f = findEntry(id);
        if (!f) continue;
        const wasOwn = own(f.entry.item);
        const it = await sendTo(f.entry.item, t.board, "auto", true, { above, below: t.below });
        if (it) { above = it.id; if (!wasOwn) copied++; }
      }
      snack(copied === ids.length ? "copy" : (t.board === "me" ? "left" : "right"), ids.length > 1 ? String(ids.length) : "");
      setSel([]);
      refreshSoon(t.board);
    }
  });
}

// ---------- keyboard ----------

/** The "+" box, then the items: what ↑ ↓ ← → walk through. */
function navList(board) {
  const B = S.boards[board];
  return B ? [B.add, ...B.list.querySelectorAll(".item:not(.pending):not(.leaving)")] : [];
}
function focusAt(board, i) {
  const list = navList(board);
  if (!list.length) return;
  list[Math.max(0, Math.min(i, list.length - 1))].focus();
}
function navPos() {
  const a = document.activeElement;
  if (!a || !a.closest) return null;
  const pane = a.closest(".pane");
  if (!pane || !(a.classList.contains("item") || a.classList.contains("add-box"))) return null;
  const board = pane.dataset.board;
  return { board, i: navList(board).indexOf(a), el: a };
}
/** Same row in the other pane; on narrow screens this switches the board. */
function toPane(board, i) {
  if (!S.avail.includes(board)) return;
  if (!dual()) setActive(board);
  focusAt(board, i);
}

function onKey(e) {
  const k = e.key;
  if ((e.ctrlKey || e.metaKey) && (k === "a" || k === "A") && !typing() && navPos() && $("chooser").hidden && !$("dlg").open) {
    e.preventDefault();
    const pos = navPos();
    setSel(itemEls(pos.board).map((el) => el.dataset.id));
    return;
  }
  if (e.ctrlKey || e.metaKey || e.altKey) return;
  hideTip();
  if (!$("dial").hidden) return;   // the dial handles its own keys

  // the chooser waits for a side (Enter twice from the text box = personal)
  if (!$("chooser").hidden) {
    if (editingFront()) {
      if (k === "Escape" || (k === "Enter" && !e.shiftKey && !e.isComposing)) { e.preventDefault(); editFront(false); }
      return;
    }
    const n = Number(k);
    if (k === "Escape") { e.preventDefault(); closeChooser(); $("text").focus(); }
    else if (!S.choosing) return;
    else if (k === "/" && S.choosing.text !== undefined) { e.preventDefault(); editFront(true); }
    else if (k === "ArrowLeft" || k === "Enter") { e.preventDefault(); choose("me"); }
    else if (k === "ArrowRight" && S.avail.includes("public")) { e.preventDefault(); choose("public"); }
    else if (n >= 1 && ttlKey(n)) { e.preventDefault(); }
    return;
  }
  const dlg = $("dlg");
  if (dlg.open) {
    if (k === " " && dlg.dataset.kind === "preview" && !(document.activeElement && document.activeElement.tagName === "VIDEO")) {
      e.preventDefault();
      dlg.close();
    } else if (k === "h" && dlg.dataset.secret) {
      e.preventDefault();
      revealSecret();
    }
    return;
  }
  if (typing()) return;
  if ($("hole-wrap").contains(document.activeElement)) { holeKey(e); return; }
  if (k === "ArrowDown" && !e.shiftKey) {
    const t = Date.now();
    if (t - S.lastDown < 350) { S.lastDown = 0; e.preventDefault(); focusHole(); return; }
    S.lastDown = t;
  }

  const pos = navPos();
  if (pos && e.shiftKey && (k === "ArrowDown" || k === "ArrowUp") && isItem(pos.el)) {
    // extend the selection
    e.preventDefault();
    const { board, i, el } = pos;
    if (!S.sel.size) { S.sel.add(el.dataset.id); S.anchor = el.dataset.id; }
    const next = navList(board)[k === "ArrowDown" ? i + 1 : i - 1];
    if (next && isItem(next)) { selectRange(next.dataset.id); next.focus(); }
    return;
  }
  if (k === "Escape" && S.sel.size) { e.preventDefault(); setSel([]); return; }
  if (pos) {
    const { board, i, el } = pos;
    const nav = {
      ArrowDown: () => (i + 1 < navList(board).length ? focusAt(board, i + 1) : focusHole()),
      j: () => focusAt(board, i + 1),
      ArrowUp: () => (i > 0 ? focusAt(board, i - 1) : $("text").focus()), k: () => (i > 0 ? focusAt(board, i - 1) : $("text").focus()),
      ArrowLeft: () => toPane("me", i), ArrowRight: () => toPane("public", i),
      Escape: () => el.blur(),
    };
    if (nav[k]) { e.preventDefault(); nav[k](); return; }
    if (el.classList.contains("item")) {
      const id = el.dataset.id;
      if (k === "d") {
        e.preventDefault();
        dKey(() => act("del", id), () => act("purge", id));
        return;
      }
      const map = {
        Enter: "dl", " ": "preview", c: "copyto", m: "move", r: "reset", q: "qr", l: "link", s: "send", v: "mcp",
        Delete: "del", Backspace: "del",
      };
      if (map[k]) { e.preventDefault(); act(map[k], id, el); return; }
    }
  }

  const n = Number(k);
  if (n >= 1 && ttlKey(n)) return;
  switch (k) {
    case "/": case "i": e.preventDefault(); $("text").focus(); break;
    case "o": case "+": e.preventDefault(); pickFiles(dual() ? null : S.active); break;
    case "[": pickFiles("me"); break;
    case "]": if (S.avail.includes("public")) pickFiles("public"); break;
    case "t": nextTheme(); break;
    case "a": if (S.state.account) toggleIncognito(); break;
    case "h": toggleSecret(); break;
    case "n": toggleNotify(); break;
    case "?": showKeys(); break;
    case "ArrowLeft": e.preventDefault(); toPane("me", 1); break;
    case "ArrowRight": e.preventDefault(); toPane("public", 1); break;
    case "ArrowDown": case "j": e.preventDefault(); focusAt(dual() ? "me" : S.active, 1); break;
  }
}

function isItem(el) {
  return !!(el && el.classList && el.classList.contains("item"));
}

async function toggleIncognito() {
  try {
    await api("/api/incognito", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ on: !S.state.incognito }) });
    location.reload();
  } catch (e) { snack("warn", e.message, true); }
}

// ---------- hover hints: what it does + its key ----------

let tipTimer = null, tipFor = null;
function hideTip() {
  clearTimeout(tipTimer);
  tipFor = null;
  const t = $("tip");
  if (t) t.classList.remove("show");
}
function showTip(el) {
  const t = $("tip");
  const key = el.dataset.key;
  t.innerHTML = `<span>${esc(el.dataset.tip)}</span>${key ? `<kbd>${esc(key)}</kbd>` : ""}`;
  t.classList.add("show");
  const r = el.getBoundingClientRect();
  const w = t.offsetWidth, h = t.offsetHeight;
  let x = r.left + r.width / 2 - w / 2;
  x = Math.max(8, Math.min(x, window.innerWidth - w - 8));
  let y = r.bottom + 8;
  if (y + h > window.innerHeight - 8) y = r.top - h - 8;
  t.style.left = `${x}px`;
  t.style.top = `${y}px`;
}
function setupTips() {
  document.addEventListener("pointerover", (e) => {
    const el = e.target.closest && e.target.closest("[data-tip]");
    if (el === tipFor) return;
    hideTip();
    if (!el || e.pointerType === "touch" || S.dragItem) return;
    tipFor = el;
    tipTimer = setTimeout(() => showTip(el), 2000);
  });
  document.addEventListener("pointerdown", hideTip);
  window.addEventListener("scroll", hideTip, true);
}

// ---------- custom lifetime dial (accounts) ----------

/** Lifetimes on offer: the configured ones, plus this account's own (custom) one. */
function ttlList() {
  const base = S.state.ttls;
  return S.state.me && S.customTtl && !base.includes(S.customTtl) ? [...base, S.customTtl].sort((a, b) => a - b) : base;
}

/** A lifetime key: once picks it, twice quickly opens the dial (accounts). */
function ttlKey(n) {
  const list = ttlList();
  if (!(n >= 1 && n <= list.length)) return false;
  const t = Date.now();
  if (S.state.me && S.lastDigit === n && t - S.lastDigitAt < 400) {
    S.lastDigit = 0;
    openDial();
    return true;
  }
  S.lastDigit = n;
  S.lastDigitAt = t;
  setTtl(list[n - 1]);
  return true;
}

const DIAL_R = 74, DIAL_C = 2 * Math.PI * DIAL_R;

function buildDial() {
  const d = document.createElement("div");
  d.className = "dial";
  d.id = "dial";
  d.hidden = true;
  d.setAttribute("role", "dialog");
  d.setAttribute("aria-label", "lifetime in minutes");
  d.innerHTML = `
    <svg class="dial-face" viewBox="0 0 200 200" aria-hidden="true">
      <circle class="dial-track" cx="100" cy="100" r="${DIAL_R}"/>
      <circle class="dial-arc" cx="100" cy="100" r="${DIAL_R}" stroke-dasharray="${DIAL_C}" stroke-dashoffset="${DIAL_C}"/>
      <g class="dial-ticks"></g>
      <circle class="dial-knob" cx="100" cy="${100 - DIAL_R}" r="11"/>
    </svg>
    <label class="dial-center"><input class="dial-num" type="number" inputmode="numeric" min="1" step="1" aria-label="minutes"><span class="dial-unit">′</span></label>
    <div class="dial-keys"><kbd>← →</kbd><kbd>↑ ↓</kbd><kbd>⏎</kbd><kbd>Esc</kbd></div>`;
  document.body.appendChild(d);
  const ticks = d.querySelector(".dial-ticks");
  for (let i = 0; i < 12; i++) {
    const a = (i / 12) * 2 * Math.PI;
    const r1 = DIAL_R + 12, r2 = DIAL_R + (i % 3 ? 15 : 19);
    ticks.insertAdjacentHTML("beforeend", `<line x1="${100 + r1 * Math.sin(a)}" y1="${100 - r1 * Math.cos(a)}" x2="${100 + r2 * Math.sin(a)}" y2="${100 - r2 * Math.cos(a)}"/>`);
  }
  const input = d.querySelector(".dial-num");
  const face = d.querySelector(".dial-face");
  const max = () => Math.max(1, Math.round(S.state.ttls[S.state.ttls.length - 1] / 60));
  const clamp = (v) => Math.max(1, Math.min(max(), Math.round(v) || 1));

  S.dial = {
    value: 5,
    set(v, fromInput) {
      this.value = clamp(v);
      const frac = this.value / max();
      d.querySelector(".dial-arc").style.strokeDashoffset = String(DIAL_C * (1 - frac));
      const a = frac * 2 * Math.PI;
      const knob = d.querySelector(".dial-knob");
      knob.setAttribute("cx", String(100 + DIAL_R * Math.sin(a)));
      knob.setAttribute("cy", String(100 - DIAL_R * Math.cos(a)));
      if (!fromInput) input.value = String(this.value);
    },
  };

  input.addEventListener("input", () => { if (input.value !== "") S.dial.set(Number(input.value), true); });
  d.addEventListener("keydown", (e) => {
    const step = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1, PageUp: 5, PageDown: -5 }[e.key];
    if (step) { e.preventDefault(); S.dial.set(S.dial.value + step); }
    else if (e.key === "Home") { e.preventDefault(); S.dial.set(1); }
    else if (e.key === "End") { e.preventDefault(); S.dial.set(max()); }
    else if (e.key === "Enter") { e.preventDefault(); closeDial(true); }
    else if (e.key === "Escape") { e.preventDefault(); closeDial(false); }
    e.stopPropagation();   // the page's own keys stay out while the dial is open
  });
  d.addEventListener("wheel", (e) => {
    e.preventDefault();
    S.dial.set(S.dial.value + (e.deltaY < 0 ? 1 : -1));
  }, { passive: false });
  // thumb or mouse: drag around the ring
  const fromPoint = (e) => {
    const r = face.getBoundingClientRect();
    const x = e.clientX - (r.left + r.width / 2), y = e.clientY - (r.top + r.height / 2);
    let a = Math.atan2(x, -y);
    if (a < 0) a += 2 * Math.PI;
    S.dial.set(Math.max(1, (a / (2 * Math.PI)) * max()));
  };
  face.addEventListener("pointerdown", (e) => {
    e.preventDefault();
    face.setPointerCapture(e.pointerId);
    fromPoint(e);
    const move = (ev) => fromPoint(ev);
    const up = () => { face.removeEventListener("pointermove", move); face.removeEventListener("pointerup", up); input.focus(); };
    face.addEventListener("pointermove", move);
    face.addEventListener("pointerup", up);
  });
  document.addEventListener("pointerdown", (e) => {
    if (!d.hidden && !d.contains(e.target) && !e.target.closest(".ttl")) closeDial(false);
  });
}

function openDial() {
  if (!S.state.me) return;
  const d = $("dial");
  hideTip();
  S.dial.returnFocus = document.activeElement;
  S.dial.set(Math.round(S.ttl / 60));
  d.hidden = false;
  requestAnimationFrame(() => d.classList.add("show"));
  const input = d.querySelector(".dial-num");
  input.focus();
  input.select();
}

function closeDial(commit) {
  const d = $("dial");
  if (d.hidden) return;
  if (commit) {
    const secs = S.dial.value * 60;
    if (!S.state.ttls.includes(secs)) {
      S.customTtl = secs;
      try { localStorage.setItem("hole.customTtl", String(secs)); } catch (e) {}
    }
    setTtl(secs);
    snack("reset", fmtTtl(secs));
  }
  d.classList.remove("show");
  d.hidden = true;
  const f = S.dial.returnFocus;
  if (f && f.isConnected && f.focus && f !== document.body) f.focus();
}

// ---------- the black hole: removed and expired items fall in, a few seconds to bring them back ----------

const BH = { stars: [], level: 0, flash: 0, raf: 0, last: 0, phase: 0, motes: new Map(), w: 0, h: 0, dpr: 1, ctx: null, focus: false, lit: false, sel: 0 };

function buildHole() {
  const wrap = document.createElement("div");
  wrap.className = "hole-wrap";
  wrap.id = "hole-wrap";
  wrap.innerHTML = `
    <div class="hole-panel" id="hole-panel" role="listbox" aria-label="fallen items"></div>
    <div class="hole" id="hole" tabindex="0" role="button" ${tipAttrs(holeTip(), "↓ ↓")}>
      <canvas id="hole-canvas" aria-hidden="true"></canvas>
      <span class="hole-count" id="hole-count"></span>
    </div>`;
  document.body.appendChild(wrap);
  const canvas = $("hole-canvas");
  BH.ctx = canvas.getContext("2d");
  const size = () => {
    const r = canvas.getBoundingClientRect();
    BH.dpr = Math.min(2, window.devicePixelRatio || 1);
    BH.w = r.width; BH.h = r.height;
    canvas.width = Math.round(r.width * BH.dpr);
    canvas.height = Math.round(r.height * BH.dpr);
    wakeHole();
  };
  // a two-armed spiral galaxy, seen from above at a slant
  for (let i = 0; i < 220; i++) {
    const arm = i % 2;
    const r = 0.1 + Math.pow(Math.random(), 0.7) * 0.9;
    BH.stars.push({
      r,
      a: arm * Math.PI + r * 5.4 + (Math.random() - 0.5) * (0.5 + r * 0.6),
      w: 0.22 / Math.pow(r, 1.5),                       // inner stars orbit faster
      size: Math.random() < 0.08 ? 1.6 : 0.6 + Math.random() * 0.7,
      b: 0.35 + Math.random() * 0.65,
      tw: 1 + Math.random() * 3, ph: Math.random() * 6.3,
      warm: r < 0.35 ? 1 - r / 0.35 : 0,
    });
  }
  size();
  window.addEventListener("resize", size);
  const hole = $("hole");
  // selected (focus anywhere in it, also while cycling through its items): lit up and glowing
  const lit = (on) => { wrap.classList.toggle("lit", on); BH.lit = on; BH.focus = on || wrap.matches(":hover"); wakeHole(); placeDivider(); };
  wrap.addEventListener("focusin", () => { lit(true); renderFallen(); });
  wrap.addEventListener("focusout", (e) => { if (!wrap.contains(e.relatedTarget)) lit(false); });
  wrap.addEventListener("pointerenter", () => { BH.focus = true; wakeHole(); placeDivider(); });
  wrap.addEventListener("pointerleave", () => {
    if (!wrap.contains(document.activeElement)) { BH.focus = false; wakeHole(); }
    placeDivider();
  });
  // the line between the panes follows the layout
  const line = document.createElement("div");
  line.className = "divider";
  line.id = "divider";
  document.body.appendChild(line);
  window.addEventListener("scroll", placeDivider, { passive: true });
  window.addEventListener("resize", placeDivider);
  new ResizeObserver(placeDivider).observe(document.body);
  hole.addEventListener("click", () => hole.focus());
  $("hole-panel").addEventListener("click", (e) => {
    const b = e.target.closest("[data-fall]");
    if (!b) return;
    const i = Number(b.dataset.fall);
    S.fallSel = i;
    hole.focus();   // keys keep working on the hole, it stays selected
    if (e.target.closest("[data-restore]")) restoreFallen(i);
    else if (e.target.closest("[data-purge]")) purgeFallen(i);
    else if (e.target.closest("[data-peek]")) peekFallen(i);
    renderFallen();
  });
  $("hole-panel").addEventListener("dblclick", (e) => {
    const b = e.target.closest("[data-fall]");
    if (b) restoreFallen(Number(b.dataset.fall));
  });
}

const holeLeft = (f) => f.gone_at + S.grace - now();
const holeTip = () => `black hole · removed items, ${Math.round(S.grace / 1000)} s to bring back`;
/** Fallen items keep their board's rules: whatever could be deleted there can be purged here. */
const canPurge = (f) => canDelete(f, f.board === "public" ? "public" : "me");

function renderFallen() {
  const panel = $("hole-panel");
  const list = S.fallen;
  if (S.fallSel >= list.length) S.fallSel = list.length - 1;
  if (S.fallSel < 0) S.fallSel = 0;
  // while the panel is open, what is purged visibly falls the last bit of the way in
  const ids = new Set(list.map((f) => f.id));
  if (getComputedStyle(panel).visibility === "visible") {
    panel.querySelectorAll(".fall[data-id]").forEach((el) => {
      if (!ids.has(el.dataset.id) && !S.risen.delete(el.dataset.id)) flyToHole(el);
    });
  }
  S.risen.clear();
  $("hole-wrap").classList.toggle("has-items", list.length > 0);
  placeDivider();
  $("hole-count").textContent = list.length ? String(list.length) : "";
  panel.innerHTML = list.map((f, i) => {
    // a secret shows its title (or dots), never its content
    const label = f.once ? (f.title || "• • •") : f.kind === "text" ? (f.text || "text") : f.name;
    const frac = Math.max(0, Math.min(1, holeLeft(f) / S.grace));
    return `<div class="fall ${i === S.fallSel ? "sel" : ""}" data-fall="${i}" data-id="${f.id}" role="option" aria-selected="${i === S.fallSel}">
      ${svg(f.once ? "lock" : kindGlyph(f))}<span class="fall-label">${esc(label.slice(0, 60))}</span>
      <button class="icon-btn" data-peek ${tipAttrs("preview", "Space")}>${svg("eye")}</button>
      <button class="icon-btn" data-restore ${tipAttrs("bring back", "⏎")}>${svg("up")}</button>
      ${canPurge(f) ? `<button class="icon-btn danger" data-purge ${tipAttrs("purge now", "D D D")}>${svg("purge")}</button>` : ""}
      <i class="fall-bar" style="transform: scaleX(${frac})"></i></div>`;
  }).join("");
  wakeHole();
}

/** The hole's own clock: drop what has been purged, shrink the bars. */
function tickHole() {
  const before = S.fallen.length;
  S.fallen = S.fallen.filter((f) => holeLeft(f) > 0);
  if (S.fallen.length !== before) renderFallen();
  else $("hole-panel").querySelectorAll(".fall-bar").forEach((bar, i) => {
    const f = S.fallen[i];
    if (f) bar.style.transform = `scaleX(${Math.max(0, Math.min(1, holeLeft(f) / S.grace))})`;
  });
}

let holeTimer = null;
function refreshHoleSoon() {
  clearTimeout(holeTimer);
  holeTimer = setTimeout(refreshHole, 120);
}
async function refreshHole() {
  try {
    const d = await api("/api/hole");
    if (d.grace !== S.grace) {
      S.grace = d.grace;
      $("hole").dataset.tip = holeTip();
      $("hole").setAttribute("aria-label", holeTip());
    }
    const had = S.fallen.length;
    S.fallen = d.items;
    if (S.fallen.length > had) BH.flash = 1;
    renderFallen();
  } catch (e) {}
}

function focusHole() {
  S.holeReturn = document.activeElement;
  hideTip();
  $("hole").focus();
}

function leaveHole() {
  const f = S.holeReturn;
  S.holeReturn = null;
  if (f && f.isConnected && f !== $("hole") && f.focus) f.focus();
  else focusAt(dual() ? "me" : S.active, navList(dual() ? "me" : S.active).length - 1);
}

async function restoreFallen(i) {
  const f = S.fallen[i];
  if (!f) return;
  try {
    await api(`/api/items/${f.id}/restore`, { method: "POST" });
    S.risen.add(f.id);   // back out: no fall
    S.fallen.splice(i, 1);
    renderFallen();
    snack("up");
  } catch (e) { snack("warn", e.message, true); }
}

function peekFallen(i) {
  const f = S.fallen[i];
  if (f) showPreview(f);
}

/** d d: the first action (after a short wait for a third d); d d d: the second. */
function dKey(two, three) {
  const t = Date.now();
  S.dCount = t - S.lastD < 600 ? (S.dCount || 0) + 1 : 1;
  S.lastD = t;
  clearTimeout(S.dTimer);
  if (S.dCount >= 3) { S.dCount = 0; three(); }
  else if (S.dCount === 2 && two) S.dTimer = setTimeout(() => { S.dCount = 0; two(); }, 350);
}

async function purgeFallen(i) {
  const f = S.fallen[i];
  if (!f) return;
  if (!canPurge(f)) { snack("warn", "not yours", true); return; }
  try {
    await api(`/api/items/${f.id}?purge=1`, { method: "DELETE" });
    S.fallen.splice(i, 1);
    BH.flash = 1;
    renderFallen();
  } catch (e) { snack("warn", e.message, true); }
}

/** Keys while the black hole has focus. */
function holeKey(e) {
  const k = e.key;
  if (k === "d") { e.preventDefault(); dKey(null, () => purgeFallen(S.fallSel)); return true; }
  if (k === "Delete" || k === "Backspace") { e.preventDefault(); purgeFallen(S.fallSel); return true; }
  const n = S.fallen.length;
  const map = {
    ArrowLeft: () => { S.fallSel = Math.max(0, S.fallSel - 1); renderFallen(); },
    ArrowRight: () => { S.fallSel = Math.min(n - 1, S.fallSel + 1); renderFallen(); },
    " ": () => peekFallen(S.fallSel),
    Enter: () => restoreFallen(S.fallSel),
    ArrowUp: leaveHole,
    Escape: leaveHole,
  };
  if (map[k]) { e.preventDefault(); map[k](); return true; }
  return false;
}

/** An item leaving its board flies into the hole: pulled in, spun, swallowed. */
function flyToHole(el) {
  const hole = $("hole");
  if (!hole || STILL.matches || !el.animate) return;
  const from = el.getBoundingClientRect();
  const to = hole.getBoundingClientRect();
  const ghost = el.cloneNode(true);
  ghost.classList.add("ghost");
  ghost.removeAttribute("tabindex");
  Object.assign(ghost.style, { left: `${from.left}px`, top: `${from.top}px`, width: `${from.width}px`, height: `${from.height}px` });
  document.body.appendChild(ghost);
  const dx = to.left + to.width / 2 - (from.left + from.width / 2);
  const dy = to.top + to.height * 0.56 - (from.top + from.height / 2);
  const side = dx > 0 ? -1 : 1;
  ghost.animate([
    { transform: "none", opacity: 1, filter: "blur(0)" },
    { transform: `translate(${dx * 0.55 + side * 60}px, ${dy * 0.6}px) scale(.45) rotate(${side * -120}deg)`, opacity: 0.9, offset: 0.55 },
    { transform: `translate(${dx}px, ${dy}px) scale(.02) rotate(${side * -400}deg)`, opacity: 0, filter: "blur(3px)" },
  ], { duration: 720, easing: "cubic-bezier(.55, 0, .75, .1)" }).finished.finally(() => {
    ghost.remove();
    BH.flash = 1;
    wakeHole();
  });
}

// ---- drawing ----

function wakeHole() {
  if (!BH.raf) BH.raf = requestAnimationFrame(drawHole);
}

function drawHole(t) {
  BH.raf = 0;
  const { ctx, w, h, dpr } = BH;
  if (!ctx || !w) return;
  const target = S.fallen.length || BH.focus ? 1 : 0;
  BH.level += (target - BH.level) * 0.08;
  if (Math.abs(target - BH.level) < 0.01) BH.level = target;
  BH.flash *= 0.94;
  if (BH.flash < 0.01) BH.flash = 0;
  const still = STILL.matches;
  const time = still ? 0 : t / 1000;
  BH.sel += ((BH.lit ? 1 : 0) - BH.sel) * 0.12;
  if (BH.sel < 0.01) BH.sel = 0;
  const L = BH.level, F = BH.flash + 0.35 * BH.sel;

  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.clearRect(0, 0, w, h);
  const cx = w / 2, cy = h * 0.56, R = w * 0.47, tilt = 0.34, rs = R * 0.12;

  // deep space behind the galaxy
  ctx.save();
  ctx.translate(cx, cy);
  ctx.scale(1, tilt + 0.06);
  let g = ctx.createRadialGradient(0, 0, 0, 0, 0, R * 1.02);
  g.addColorStop(0, `rgba(4,3,12,${0.75 + 0.2 * L})`);
  g.addColorStop(0.6, `rgba(10,8,30,${0.45 + 0.25 * L})`);
  g.addColorStop(1, "rgba(10,8,30,0)");
  ctx.fillStyle = g;
  ctx.beginPath(); ctx.arc(0, 0, R * 1.02, 0, Math.PI * 2); ctx.fill();
  ctx.restore();

  // stars: bent outward near the hole (lensing), twinkling when awake
  // angles advance by elapsed time × current speed: the speed may change, the angle never jumps
  // (multiplying the clock by a changing speed made it whirl faster the longer the page was open)
  const dt = still || !BH.last ? 0 : Math.min(0.1, (t - BH.last) / 1000);
  BH.last = t;
  BH.phase += dt * (0.25 + 0.75 * L);
  for (const s of BH.stars) {
    const a = s.a + BH.phase * s.w;
    const lens = s.r + (rs / R) * (rs / R) * 1.6 / s.r;
    const x = cx + Math.cos(a) * lens * R;
    const y = cy + Math.sin(a) * lens * R * tilt;
    const tw = 0.7 + 0.3 * Math.sin(time * s.tw + s.ph);
    const alpha = s.b * (0.18 + 0.82 * L * tw) * (0.6 + 0.4 * (Math.sin(a) > 0 ? 1 : 0.8));
    const warm = s.warm * L;
    const grey = 200 + 40 * L;
    ctx.fillStyle = `rgba(${Math.round(grey + 15 * warm)},${Math.round(grey - 25 * warm)},${Math.round(grey + 30 * (1 - warm) * L - 60 * warm)},${alpha})`;
    const sz = s.size * (1 + 0.3 * L);
    ctx.fillRect(x - sz / 2, y - sz / 2, sz, sz);
  }

  // what is falling: bright motes spiralling in as their seconds run out
  const motes = new Map();
  S.fallen.forEach((f, i) => {
    const k = Math.max(0, Math.min(1, holeLeft(f) / S.grace));
    const r = rs * 1.3 + k * R * 0.75;
    const a = (BH.motes.get(f.id) ?? i * 2.1) + dt * (1.2 + (1 - k) * 3);
    motes.set(f.id, a);
    const x = cx + Math.cos(a) * r, y = cy + Math.sin(a) * r * tilt;
    const rg = ctx.createRadialGradient(x, y, 0, x, y, 6);
    rg.addColorStop(0, i === S.fallSel && BH.focus ? "rgba(255,255,255,1)" : "rgba(255,240,220,.95)");
    rg.addColorStop(1, "rgba(255,200,140,0)");
    ctx.fillStyle = rg;
    ctx.beginPath(); ctx.arc(x, y, 6, 0, Math.PI * 2); ctx.fill();
  });
  BH.motes = motes;

  // accretion disk, hot and bright when awake
  ctx.save();
  ctx.translate(cx, cy);
  ctx.scale(1, tilt);
  g = ctx.createRadialGradient(0, 0, rs * 0.9, 0, 0, rs * 3.4);
  const glow = 0.15 + 0.6 * L + 0.4 * F;
  g.addColorStop(0, `rgba(255,236,200,${glow})`);
  g.addColorStop(0.25, `rgba(255,170,90,${glow * 0.75})`);
  g.addColorStop(0.6, `rgba(160,90,200,${glow * 0.3})`);
  g.addColorStop(1, "rgba(80,60,160,0)");
  ctx.fillStyle = g;
  ctx.beginPath(); ctx.arc(0, 0, rs * 3.4, 0, Math.PI * 2); ctx.fill();
  ctx.restore();

  // the shadow and its photon ring
  ctx.fillStyle = "#000";
  ctx.beginPath(); ctx.ellipse(cx, cy, rs, rs * 0.92, 0, 0, Math.PI * 2); ctx.fill();
  ctx.strokeStyle = `rgba(255,240,220,${0.25 + 0.6 * L + 0.3 * F})`;
  ctx.lineWidth = 1;
  ctx.beginPath(); ctx.ellipse(cx, cy, rs * 1.07, rs * 0.99, 0, 0, Math.PI * 2); ctx.stroke();

  // keep moving while awake or settling; asleep it is one quiet frame
  if (!still && (L > 0 || F > 0 || target > 0)) BH.raf = requestAnimationFrame(drawHole);
}

// ---------- start ----------

async function boardPage() {
  try {
    S.state = await api("/api/state");
  } catch (e) {
    snack("warn", e.message, true);
    return;
  }
  S.skew = S.state.now - Date.now();
  try { S.notify = localStorage.getItem("hole.notify") === "1"; } catch (e) {}
  if (S.notify) {
    // sound needs one gesture after a reload
    window.addEventListener("pointerdown", () => { try { audio = audio || new (window.AudioContext || window.webkitAudioContext)(); } catch (e) {} }, { once: true });
  }
  buildLayout();
  buildSelbar();
  buildDial();
  buildHole();
  renderTtls();
  setupInput();
  growText();
  setupTips();
  $("theme").onclick = nextTheme;
  $("secret").onclick = toggleSecret;
  $("bell").onclick = toggleNotify;
  $("curl").onclick = () => showCurl();
  $("keys").onclick = showKeys;
  if ($("incognito")) $("incognito").onclick = toggleIncognito;
  const dlg = $("dlg");
  dlg.addEventListener("click", (e) => { if (e.target === dlg) dlg.close(); });
  dlg.addEventListener("close", () => {
    $("dlg-body").innerHTML = "";   // stops audio/video
    const f = S.returnFocus;
    S.returnFocus = null;
    if (f && f.isConnected && f.focus) f.focus();
  });
  document.addEventListener("keydown", onKey);
  WIDE.addEventListener("change", layoutMode);
  await Promise.all(S.avail.map(refresh));
  connect();
  setInterval(tick, 1000);
  document.addEventListener("visibilitychange", () => { if (!document.hidden) { S.avail.forEach(refreshSoon); checkHealth(); } });
  setupTouch();
  refreshHole();
  setInterval(tickHole, 1000);
  checkHealth();
  setInterval(checkHealth, 30000);
  if ("serviceWorker" in navigator && window.isSecureContext) navigator.serviceWorker.register("/sw.js").catch(() => {});
}

// ---------- footer: storage and MCP health, version ----------

async function checkHealth() {
  let h = null;
  try { h = await api("/api/health"); } catch (e) {}
  let mcp = "off";
  if (h && h.mcp) {
    try {
      const r = await fetch("/mcp", { method: "POST", headers: { "Content-Type": "application/json" }, body: '{"jsonrpc":"2.0","id":1,"method":"ping"}' });
      mcp = r.ok && (await r.json()).result ? "ok" : "bad";
    } catch (e) { mcp = "bad"; }
  }
  const storage = !h ? "bad" : h.storage ? "ok" : "bad";
  const quota = h && h.quota ? ` · ${fmtSize(h.used)} of ${fmtSize(h.quota)}${h.shared ? " (shared without login)" : ""}` : "";
  const when = (t) => (t ? new Date(t).toLocaleString() : "never");
  let mcpTip = "MCP off";
  if (mcp !== "off") {
    mcpTip = mcp === "ok" ? "MCP on" : "MCP not answering";
    if (S.state.me) mcpTip += h.token ? ` · token used ${when(h.token.used)}` : " · no token (console)";
  }
  $("status").innerHTML = `
    <span class="ind ${storage}" ${tipAttrs(storage === "ok" ? `storage ok${quota}` : "storage unreachable")}>${svg("storage")}</span>
    <span class="ind ${mcp}" ${tipAttrs(mcpTip)}>${svg("mcp")}</span>
    <span class="ver">${h ? `v${esc(h.version)}` : "offline"}</span>`;
}

// ---------- touch: long-press selects, swipe left deletes, swipe right sends over ----------

function setupTouch() {
  const panes = $("panes");
  let g = null;   // gesture in progress
  let swallow = 0;   // until when the browser's click after a gesture is ignored
  let lastTouch = 0;
  // a long-press is ours: no context menu or text selection on items
  panes.addEventListener("contextmenu", (e) => {
    if (Date.now() - lastTouch < 1000 && e.target.closest(".item")) e.preventDefault();
  });

  panes.addEventListener("pointerdown", (e) => {
    if (e.pointerType !== "touch") return;
    lastTouch = Date.now();
    swallow = 0;
    const art = e.target.closest(".item:not(.pending)");
    if (!art || e.target.closest(".actions, .ring")) return;
    g = { art, x: e.clientX, y: e.clientY, dx: 0, swiping: false, timer: 0 };
    g.timer = setTimeout(() => {
      if (!g || g.swiping) return;
      S.touchSel = true;
      toggleSel(art.dataset.id);
      if (navigator.vibrate) navigator.vibrate(12);
      swallow = Date.now() + 800;
      g = null;
    }, 450);
  });

  panes.addEventListener("pointermove", (e) => {
    if (!g || e.pointerType !== "touch") return;
    const dx = e.clientX - g.x, dy = e.clientY - g.y;
    if (!g.swiping) {
      if (Math.abs(dy) > 10) { clearTimeout(g.timer); g = null; return; }   // scrolling
      if (Math.abs(dx) < 12) return;
      g.swiping = true;
      clearTimeout(g.timer);
      g.art.classList.add("swiping");
    }
    g.dx = dx;
    const w = g.art.offsetWidth;
    const f = findEntry(g.art.dataset.id);
    const allowed = dx < 0 ? f && canDelete(f.entry.item, f.B.key) : S.avail.length > 1;
    const shown = allowed ? dx : dx * 0.25;   // resistance when there is nothing to do
    g.art.style.transform = `translateX(${shown}px)`;
    g.art.classList.toggle("swipe-del", allowed && dx < -w * 0.3);
    g.art.classList.toggle("swipe-send", allowed && dx > w * 0.3);
  });

  const end = async (e) => {
    if (!g || e.pointerType !== "touch") return;
    clearTimeout(g.timer);
    const { art, dx, swiping } = g;
    g = null;
    if (!swiping) return;
    swallow = Date.now() + 500;
    const w = art.offsetWidth;
    const f = findEntry(art.dataset.id);
    const doDel = dx < -w * 0.3 && f && canDelete(f.entry.item, f.B.key);
    const doSend = dx > w * 0.3 && f && S.avail.length > 1;
    art.classList.remove("swiping", "swipe-del", "swipe-send");
    if (doDel || doSend) {
      art.style.transform = `translateX(${doDel ? -w : w}px)`;
      art.style.opacity = "0";
      if (doDel) await act("del", f.entry.item.id);
      else await sendTo(f.entry.item, other(f.B.key));
      setTimeout(() => { art.style.transform = ""; art.style.opacity = ""; }, 400);
    } else {
      art.style.transform = "";
    }
  };
  panes.addEventListener("pointerup", end);
  panes.addEventListener("pointercancel", end);

  // after a swipe or long-press, the browser's click must not also act; while selecting, taps toggle
  panes.addEventListener("click", (e) => {
    if (Date.now() < swallow) { swallow = 0; e.stopPropagation(); e.preventDefault(); return; }
    const art = e.target.closest(".item:not(.pending)");
    if (art && S.touchSel && S.sel.size && !e.target.closest(".actions, .ring")) {
      e.stopPropagation();
      e.preventDefault();
      toggleSel(art.dataset.id);
      if (!S.sel.size) S.touchSel = false;
    }
  }, true);
}

if (document.body.classList.contains("app")) boardPage();
else if (document.body.classList.contains("text-page")) textPage();
