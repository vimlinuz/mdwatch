function renderLatex(root = document) {
  if (typeof katex === "undefined") return;

  root
    .querySelectorAll(".math.math-inline, .math.math-display")
    .forEach((el) => {
      if (el.querySelector(".katex")) return;
      katex.render(el.textContent, el, {
        throwOnError: false,
        displayMode: el.classList.contains("math-display"),
      });
    });
}

const content = document.getElementById("content");
const diagrams = new WeakMap();
let renderId = 0;

async function renderMermaid() {
  const current = ++renderId;
  const dark = document.documentElement.dataset.theme === "dark";
  mermaid.initialize({ startOnLoad: false, theme: dark ? "dark" : "default" });
  for (const [index, element] of content
    .querySelectorAll("pre.mermaid")
    .entries()) {
    if (!diagrams.has(element)) diagrams.set(element, element.textContent);
    const source = diagrams.get(element);
    try {
      const { svg } = await mermaid.render(`graph-${current}-${index}`, source);
      if (current !== renderId) return;
      element.innerHTML = svg;
    } catch {
      if (current !== renderId) return;
      element.textContent = source;
    }
  }
}

function formatContent() {
  for (const table of content.querySelectorAll("table")) {
    const wrapper = document.createElement("div");
    wrapper.className = "table-scroll";
    table.replaceWith(wrapper);
    wrapper.append(table);
  }
  for (const kind of ["note", "tip", "important", "warning", "caution"]) {
    for (const quote of content.querySelectorAll(
      `blockquote.markdown-alert-${kind}`,
    )) {
      const label = document.createElement("strong");
      label.className = "alert-title";
      label.textContent = kind[0].toUpperCase() + kind.slice(1);
      quote.prepend(label);
    }
  }
  for (const box of content.querySelectorAll('input[type="checkbox"]')) {
    box.setAttribute("aria-label", box.checked ? "Completed" : "Incomplete");
  }
  renderLatex(content);
  hljs.highlightAll();
  renderMermaid();
}

function setThemeIcon(theme) {
  const button = document.querySelector(".theme-toggle");
  if (!button) return;

  button.innerHTML =
    theme === "light"
      ? `
        <svg xmlns="http://www.w3.org/2000/svg" fill="currentColor" viewBox="0 0 24 24" stroke-width="1" stroke="currentColor" class="size-6">
          <path stroke-linecap="round" stroke-linejoin="round" d="M12 3v2.25m6.364.386-1.591 1.591M21 12h-2.25m-.386 6.364-1.591-1.591M12 18.75V21m-4.773-4.227-1.591 1.591M5.25 12H3m4.227-4.773L5.636 5.636M15.75 12a3.75 3.75 0 1 1-7.5 0 3.75 3.75 0 0 1 7.5 0Z" />
        </svg>
        `
      : `
        <svg xmlns="http://www.w3.org/2000/svg" fill="currentColor" viewBox="0 0 24 24" stroke-width="1" stroke="currentColor" class="size-6">
          <path stroke-linecap="round" stroke-linejoin="round" d="M21.752 15.002A9.72 9.72 0 0 1 18 15.75c-5.385 0-9.75-4.365-9.75-9.75 0-1.33.266-2.597.748-3.752A9.753 9.753 0 0 0 3 11.25C3 16.635 7.365 21 12.75 21a9.753 9.753 0 0 0 9.002-5.998Z" />
        </svg>
    `;
}

function syncHighlightTheme(theme) {
  const dark = document.getElementById("hljs-theme-dark");
  const light = document.getElementById("hljs-theme-light");
  if (!dark || !light) return;
  if (theme === "light") {
    dark.disabled = true;
    light.disabled = false;
  } else {
    dark.disabled = false;
    light.disabled = true;
  }
}

function toggleTheme() {
  const dark = document.documentElement.dataset.theme !== "dark";
  localStorage.setItem("theme", dark ? "dark" : "light");
  applyTheme(dark);
  renderMermaid();
}

function applyTheme(dark) {
  const theme = dark ? "dark" : "light";
  document.documentElement.dataset.theme = theme;
  setThemeIcon(theme);
  syncHighlightTheme(theme);
  document
    .querySelector(".theme-toggle")
    .setAttribute(
      "aria-label",
      dark ? "Switch to light theme" : "Switch to dark theme",
    );
}

function getPreferredTheme(mediaQuery) {
  const savedTheme = localStorage.getItem("theme");
  if (savedTheme === "dark") return true;
  if (savedTheme === "light") return false;
  return mediaQuery.matches;
}

const mediaQuery = window.matchMedia("(prefers-color-scheme: dark)");
applyTheme(getPreferredTheme(mediaQuery));
document.addEventListener("DOMContentLoaded", formatContent);
mediaQuery.addEventListener("change", (event) => {
  if (!localStorage.getItem("theme")) {
    applyTheme(event.matches);
    renderMermaid();
  }
});

const proto = location.protocol === "https:" ? "wss" : "ws";
const notice = document.querySelector(".connection-status");
const statusText = notice.querySelector("span");
const retryButton = notice.querySelector("button");
let socket;
let retryTimer;
let timeoutTimer;
let noticeTimer;
let failures = 0;
let lastHtml = content.innerHTML;

function showStatus(state, text) {
  clearTimeout(noticeTimer);
  notice.dataset.state = state;
  notice.hidden = false;
  statusText.textContent = text;
  retryButton.hidden = state !== "disconnected";
}

function disconnect() {
  clearTimeout(retryTimer);
  clearTimeout(timeoutTimer);
  const previous = socket;
  socket = null;
  previous?.close();
}

function scheduleRetry() {
  disconnect();
  const delay = Math.min(1000 * 2 ** failures, 30000);
  failures++;
  if (failures >= 3) {
    showStatus("disconnected", "Disconnected. Retrying…");
  } else {
    showStatus("reconnecting", "Reconnecting…");
  }
  retryTimer = setTimeout(connect, delay);
}

function connect() {
  if (socket) return;
  clearTimeout(retryTimer);
  const current = new WebSocket(`${proto}://${location.host}/ws`);
  socket = current;
  timeoutTimer = setTimeout(scheduleRetry, 15000);

  current.onclose = () => {
    if (socket === current) scheduleRetry();
  };

  current.onmessage = (event) => {
    if (socket !== current) return;
    clearTimeout(timeoutTimer);
    timeoutTimer = setTimeout(scheduleRetry, 65000);
    // Binary frames are heartbeats. Text frames are complete Markdown snapshots.
    if (typeof event.data !== "string") return;
    if (failures) {
      failures = 0;
      showStatus("connected", "Reconnected");
      noticeTimer = setTimeout(() => {
        notice.hidden = true;
      }, 2000);
    }
    if (event.data === lastHtml) return;
    lastHtml = event.data;
    const top = window.scrollY;
    content.innerHTML = lastHtml;
    formatContent();
    window.scrollTo({ top, behavior: "instant" });
  };
}

retryButton.addEventListener("click", connect);
window.addEventListener("offline", () => {
  if (socket) scheduleRetry();
});
window.addEventListener("online", connect);
window.addEventListener("pagehide", disconnect);
document.addEventListener("DOMContentLoaded", connect);
window.addEventListener("pageshow", (event) => {
  if (event.persisted) connect();
});
