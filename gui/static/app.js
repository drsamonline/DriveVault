(() => {
  const state = {
    planItems: [],
    bucketBytes: {},
    dupeGroups: [],
    bloatFiles: [],
    volumes: [],
    bucket: "All",
    search: "",
    ledgers: [],
    lastFocusedEl: null,
  };

  const BUCKET_COLORS = {
    Installers: "#0078d7",
    Documents: "#107c10",
    Media: "#744da9",
    Archives: "#008272",
    Code_And_Scripts: "#4c4a48",
    _REVIEW_QUEUE: "#ca5010",
  };

  const els = {
    volsStrip: document.getElementById("volumes-strip"),
    quickLibs: document.getElementById("quick-lib-btns"),
    inputRoot: document.getElementById("input-root"),
    inputDest: document.getElementById("input-dest"),
    inputExclude: document.getElementById("input-exclude"),
    dryRunToggle: document.getElementById("toggle-dry-run"),
    applyHint: document.getElementById("apply-mode-hint"),
    planHint: document.getElementById("plan-count-hint"),
    ledgerLabel: document.getElementById("ledger-count-label"),
    breakdownBar: document.getElementById("breakdown-bar"),
    tbody: document.getElementById("plan-tbody"),
    searchInput: document.getElementById("search-input"),
    activityLog: document.getElementById("activity-log"),
    modal: document.getElementById("action-modal"),
    modalBox: document.querySelector(".modal-box"),
    modalTitle: document.getElementById("modal-title"),
    modalContent: document.getElementById("modal-content"),
    modalFoot: document.getElementById("modal-foot"),
  };

  function escapeHtml(raw) {
    return String(raw ?? "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&#39;");
  }

  function appendLog(line) {
    const stamp = new Date().toLocaleTimeString();
    els.activityLog.textContent = `[${stamp}] ${line}\n${els.activityLog.textContent}`;
  }

  async function apiJson(url, options = {}) {
    const res = await fetch(url, {
      headers: { "Content-Type": "application/json" },
      ...options,
    });
    const data = await res.json();
    return { ok: res.ok, data };
  }

  function formatBytes(b) {
    if (b >= 1073741824) return `${(b / 1073741824).toFixed(2)} GB`;
    if (b >= 1048576) return `${(b / 1048576).toFixed(1)} MB`;
    if (b >= 1024) return `${(b / 1024).toFixed(1)} KB`;
    return `${b} B`;
  }

  function setTab(bucket) {
    state.bucket = bucket;
    document.querySelectorAll(".tab-btn").forEach((b) => {
      const act = b.getAttribute("data-bucket") === bucket;
      b.classList.toggle("active", act);
      b.setAttribute("aria-selected", String(act));
    });
    renderRows();
  }

  async function refreshVolumes() {
    const { data } = await apiJson("/api/volumes");
    state.volumes = data.volumes || [];
    if (!state.volumes.length) {
      els.volsStrip.innerHTML = '<div class="metric-chip chip-warn">No mounted drives detected</div>';
      return;
    }
    els.volsStrip.innerHTML = state.volumes
      .map((v) => {
        const cls = v.health_status === "Healthy" && v.read_errors === 0 ? "chip-safe" : "chip-warn";
        return `<button type="button" class="metric-chip num ${cls} btn-pick-drive" data-drive="${escapeHtml(v.drive_letter)}" title="${escapeHtml(v.label)} (${escapeHtml(v.media_type)})">${escapeHtml(v.drive_letter)}:\\ ${escapeHtml(v.free_gb)}/${escapeHtml(v.size_gb)} GB (${escapeHtml(v.media_type)})</button>`;
      })
      .join("");
    if (!els.inputRoot.value.trim()) {
      const nonOs = state.volumes.find((v) => v.drive_letter.toUpperCase() !== "C") || state.volumes[0];
      els.inputRoot.value = `${nonOs.drive_letter}:\\Downloads`;
    }
  }

  async function refreshQuickPaths() {
    const { data } = await apiJson("/api/quick-paths");
    const paths = data.paths || [];
    els.quickLibs.innerHTML = paths
      .map((p) => {
        const name = p.split("\\").pop() || p;
        return `<button type="button" class="link-btn btn-quick-path" data-path="${escapeHtml(p)}">${escapeHtml(name)}</button>`;
      })
      .join(" ");
  }

  async function refreshLedgers() {
    const { data } = await apiJson("/api/ledgers");
    state.ledgers = data.ledgers || [];
    els.ledgerLabel.textContent = `${state.ledgers.length} Ledger(s) saved`;
  }

  function renderBreakdownBar() {
    const entries = Object.entries(state.bucketBytes);
    const total = entries.reduce((acc, [, v]) => acc + Number(v || 0), 0);
    if (!total) {
      els.breakdownBar.hidden = true;
      return;
    }
    els.breakdownBar.hidden = false;
    els.breakdownBar.innerHTML = entries
      .map(([k, v]) => {
        const pct = Math.max(2, (Number(v) / total) * 100).toFixed(1);
        const col = BUCKET_COLORS[k] || "#607085";
        return `<div class="seg" style="width:${pct}%;background:${col}" title="${escapeHtml(k)}: ${formatBytes(v)} (${pct}%)"></div>`;
      })
      .join("");
  }

  function isArchivePath(p) {
    return /\.(zip|7z|rar|tar|gz|xz)$/i.test(p);
  }

  function renderRows() {
    const q = state.search.trim().toLowerCase();
    if (state.bucket === "DUPES") {
      if (!state.dupeGroups.length) {
        els.tbody.innerHTML = '<tr><td colspan="4" class="empty-cell">Click <strong>Find SHA-256 Dupes</strong> to compare files safely (zero auto-deletes).</td></tr>';
        return;
      }
      els.tbody.innerHTML = state.dupeGroups
        .map((g) => `
          <tr>
            <td><div class="path-main">${escapeHtml(g.files.join(" | "))}</div><div class="path-sub">SHA-256: ${escapeHtml(g.sha256)}</div></td>
            <td><span class="bucket-pill bucket-warn">${g.files.length} Copies</span></td>
            <td>Exact byte-identical SHA-256 match (read-only)</td>
            <td class="num">${formatBytes(g.size_bytes)}</td>
          </tr>`)
        .join("");
      return;
    }
    if (state.bucket === "BLOAT") {
      if (!state.bloatFiles.length) {
        els.tbody.innerHTML = '<tr><td colspan="4" class="empty-cell">No files above threshold, or click <strong>Large File Bloat</strong>.</td></tr>';
        return;
      }
      els.tbody.innerHTML = state.bloatFiles
        .filter((f) => !q || f.path.toLowerCase().includes(q))
        .map((f) => `
          <tr>
            <td><div class="path-main">${escapeHtml(f.path)}</div></td>
            <td><span class="bucket-pill bucket-warn">Large File</span></td>
            <td>Top consumer ranked descending</td>
            <td class="num"><strong>${formatBytes(f.size_bytes)}</strong></td>
          </tr>`)
        .join("");
      return;
    }

    const rows = state.planItems.filter((item) => {
      const bMatch = state.bucket === "All" || item.bucket === state.bucket;
      const tMatch = !q || item.src.toLowerCase().includes(q) || item.dst.toLowerCase().includes(q) || item.reason.toLowerCase().includes(q);
      return bMatch && tMatch;
    });
    if (!rows.length) {
      els.tbody.innerHTML = '<tr><td colspan="4" class="empty-cell">No planned items in this view. Click <strong>Dry-Run Plan</strong> above.</td></tr>';
      return;
    }
    els.tbody.innerHTML = rows
      .map((item) => {
        const cls = item.bucket === "_REVIEW_QUEUE" ? "bucket-pill bucket-warn" : "bucket-pill";
        const peekBtn = isArchivePath(item.src)
          ? ` <button type="button" class="link-btn btn-peek" data-path="${escapeHtml(item.src)}">Peek</button>`
          : "";
        return `
          <tr>
            <td><div class="path-main">${escapeHtml(item.src)}</div><div class="path-sub">&rarr; ${escapeHtml(item.dst)}</div></td>
            <td><span class="${cls}">${escapeHtml(item.bucket)}</span></td>
            <td>${escapeHtml(item.reason)}${peekBtn}</td>
            <td class="num">${formatBytes(item.size_bytes)}</td>
          </tr>`;
      })
      .join("");
  }

  function closeModal() {
    els.modal.hidden = true;
    els.modalContent.innerHTML = "";
    els.modalFoot.innerHTML = "";
    if (state.lastFocusedEl && typeof state.lastFocusedEl.focus === "function") state.lastFocusedEl.focus();
  }

  function openModal(title, htmlBody, buttons = []) {
    state.lastFocusedEl = document.activeElement;
    els.modalTitle.textContent = title;
    els.modalContent.innerHTML = htmlBody;
    els.modalFoot.innerHTML = "";
    buttons.forEach((btn) => {
      const b = document.createElement("button");
      b.type = "button";
      b.className = btn.primary ? "btn-primary" : "mini-btn";
      b.textContent = btn.label;
      b.addEventListener("click", btn.onClick);
      els.modalFoot.appendChild(b);
    });
    const close = document.createElement("button");
    close.type = "button";
    close.className = "mini-btn";
    close.textContent = "Close";
    close.addEventListener("click", closeModal);
    els.modalFoot.appendChild(close);
    els.modal.hidden = false;
    els.modalBox.focus();
  }

  async function runScan() {
    const root = els.inputRoot.value.trim();
    if (!root) { appendLog("Enter a target root folder first."); return; }
    const { ok, data } = await apiJson("/api/scan", {
      method: "POST",
      body: JSON.stringify({ root, dest: els.inputDest.value.trim(), exclude: els.inputExclude.value.trim() }),
    });
    if (!ok) { appendLog(data.error || "Scan failed."); return; }
    const plan = data.plan || {};
    state.planItems = plan.items || [];
    state.bucketBytes = plan.bucket_bytes || {};
    els.planHint.textContent = `${plan.total_files || 0} files (${formatBytes(plan.total_bytes || 0)})`;
    renderBreakdownBar();
    appendLog(`Dry-run scan: ${plan.total_files || 0} file(s) under ${root}`);
    renderRows();
  }

  async function runOrganize(apply) {
    const root = els.inputRoot.value.trim();
    if (!root) { appendLog("Enter a target root folder first."); return; }
    const buckets = !["All", "DUPES", "BLOAT"].includes(state.bucket) ? [state.bucket] : [];
    const { data } = await apiJson("/api/organize", {
      method: "POST",
      body: JSON.stringify({ root, dest: els.inputDest.value.trim(), exclude: els.inputExclude.value.trim(), buckets, apply }),
    });
    appendLog(data.output || data.error || "Organize finished.");
    await refreshLedgers();
    if (apply) await runScan();
  }

  els.volsStrip.addEventListener("click", (ev) => {
    const btn = ev.target.closest(".btn-pick-drive");
    if (btn) els.inputRoot.value = `${btn.getAttribute("data-drive")}:\\Downloads`;
  });
  els.quickLibs.addEventListener("click", (ev) => {
    const btn = ev.target.closest(".btn-quick-path");
    if (btn) els.inputRoot.value = btn.getAttribute("data-path") || "";
  });
  document.getElementById("btn-browse").addEventListener("click", async () => {
    const { data } = await apiJson("/api/browse", { method: "POST" });
    if (data.path) { els.inputRoot.value = data.path; appendLog(`Selected folder: ${data.path}`); }
  });
  els.dryRunToggle.addEventListener("change", () => {
    els.applyHint.textContent = els.dryRunToggle.checked ? "Dry-Run mode active" : "LIVE move + Undo Ledger";
  });

  document.getElementById("btn-scan").addEventListener("click", runScan);
  document.getElementById("btn-organize").addEventListener("click", () => {
    const apply = !els.dryRunToggle.checked;
    if (!apply) { runOrganize(false); return; }
    const scopeNote = !["All", "DUPES", "BLOAT"].includes(state.bucket) ? ` (Bucket: ${state.bucket})` : "";
    openModal(
      "Confirm File Organization Move",
      `<p>DriveVault will organize <strong>${escapeHtml(els.inputRoot.value)}</strong>${escapeHtml(scopeNote)} and save an exact <strong>undo_ledger.json</strong> backup ledger first.</p>`,
      [{ label: "Execute Move + Save Ledger", primary: true, onClick: () => { closeModal(); runOrganize(true); } }]
    );
  });

  document.getElementById("btn-dupes").addEventListener("click", async () => {
    const root = els.inputRoot.value.trim();
    if (!root) { appendLog("Enter a target root folder first."); return; }
    const { ok, data } = await apiJson("/api/dupes", { method: "POST", body: JSON.stringify({ root }) });
    if (!ok) { appendLog(data.error || "Dupes scan failed."); return; }
    state.dupeGroups = data.groups || [];
    setTab("DUPES");
    appendLog(`SHA-256 scan found ${state.dupeGroups.length} exact duplicate group(s). Zero files deleted.`);
  });

  document.getElementById("btn-bloat").addEventListener("click", async () => {
    const root = els.inputRoot.value.trim();
    if (!root) { appendLog("Enter a target root folder first."); return; }
    const { ok, data } = await apiJson("/api/bloat", { method: "POST", body: JSON.stringify({ root, min_mb: 25 }) });
    if (!ok) { appendLog(data.error || "Bloat scan failed."); return; }
    state.bloatFiles = data.files || [];
    setTab("BLOAT");
    appendLog(`Bloat scan found ${state.bloatFiles.length} file(s) >= 25 MB.`);
  });

  document.getElementById("btn-report-html").addEventListener("click", async () => {
    const res = await fetch("/api/report/download", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ root: els.inputRoot.value.trim() }),
    });
    const blob = await res.blob();
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = "DriveVault_Storage_Report.html";
    a.click();
    URL.revokeObjectURL(url);
    appendLog("Exported standalone DriveVault_Storage_Report.html");
  });

  document.getElementById("btn-doctor").addEventListener("click", async () => {
    const { data } = await apiJson("/api/doctor");
    const d = data.data || {};
    const rows = state.volumes.map((v) =>
      `<div class="snap-item"><strong>${escapeHtml(v.drive_letter)}:\\ (${escapeHtml(v.media_type)})</strong><span>${escapeHtml(v.health_status)} | Free ${escapeHtml(v.free_gb)}/${escapeHtml(v.size_gb)} GB | Errors ${escapeHtml(v.read_errors)}</span></div>`
    ).join("");
    openModal(
      "DriveVault Doctor & SMART Telemetry",
      `<p><strong>Version:</strong> ${escapeHtml(d.version || "1.1.0")} &bull; <strong>PowerShell:</strong> ${d.powershell ? "OK" : "Missing"} &bull; <strong>7-Zip:</strong> ${d.seven_zip ? "OK" : "Optional (ZipFile + tar active)"}</p>${rows || "<p>No drives listed.</p>"}`
    );
  });

  document.getElementById("btn-undo-open").addEventListener("click", async () => {
    await refreshLedgers();
    if (!state.ledgers.length) {
      openModal("Undo Ledger Manager", "<p>No move ledgers recorded yet. Execute an organize run to generate one.</p>");
      return;
    }
    const html = state.ledgers.map((l) => `
      <div class="snap-item">
        <div><strong>${escapeHtml(l.name)}</strong><div class="path-sub">${escapeHtml(l.path)}</div></div>
        <div>
          <button type="button" class="mini-btn btn-inspect-ledger" data-path="${escapeHtml(l.path)}">Inspect</button>
          <button type="button" class="mini-btn btn-do-undo" data-path="${escapeHtml(l.path)}">Restore</button>
        </div>
      </div>`).join("");
    openModal("Undo Ledger Manager", html);
    els.modalContent.querySelectorAll(".btn-inspect-ledger").forEach((btn) => {
      btn.addEventListener("click", async () => {
        const { data } = await apiJson("/api/ledgers/inspect", { method: "POST", body: JSON.stringify({ ledger_path: btn.getAttribute("data-path") }) });
        const lines = (data.entries || []).slice(0, 15).map((e) => `<div class="path-sub">${escapeHtml(e.src)} &rarr; ${escapeHtml(e.dst)}</div>`).join("");
        els.modalContent.insertAdjacentHTML("beforeend", `<div style="margin-top:8px">${lines || "Empty ledger"}</div>`);
      });
    });
    els.modalContent.querySelectorAll(".btn-do-undo").forEach((btn) => {
      btn.addEventListener("click", async () => {
        const path = btn.getAttribute("data-path");
        closeModal();
        const { data } = await apiJson("/api/undo", { method: "POST", body: JSON.stringify({ ledger_path: path }) });
        appendLog(data.output || data.error || "Undo completed.");
      });
    });
  });

  els.tbody.addEventListener("click", async (ev) => {
    const peek = ev.target.closest(".btn-peek");
    if (!peek) return;
    const { ok, data } = await apiJson("/api/peek", { method: "POST", body: JSON.stringify({ path: peek.getAttribute("data-path") }) });
    if (!ok) { appendLog("Peek failed."); return; }
    const arc = data.archive || {};
    const list = (arc.entries || []).map((e) => `<div class="path-sub">${escapeHtml(e)}</div>`).join("");
    openModal("Archive Contents Preview", `<p><strong>Category:</strong> ${escapeHtml(arc.bucket)} (${escapeHtml(arc.reason)})</p>${list || "<p>No entries listed.</p>"}`);
  });

  document.querySelectorAll(".tab-btn").forEach((btn) => {
    btn.addEventListener("click", () => setTab(btn.getAttribute("data-bucket") || "All"));
  });
  els.searchInput.addEventListener("input", () => { state.search = els.searchInput.value; renderRows(); });
  document.getElementById("btn-clear-log").addEventListener("click", () => { els.activityLog.textContent = "Log cleared."; });
  document.getElementById("modal-close").addEventListener("click", closeModal);
  document.addEventListener("keydown", (ev) => {
    if (ev.key === "Escape" && !els.modal.hidden) { closeModal(); return; }
    if (ev.key === "/" && document.activeElement !== els.searchInput && document.activeElement.tagName !== "INPUT" && els.modal.hidden) {
      ev.preventDefault();
      els.searchInput.focus();
    }
  });

  refreshVolumes();
  refreshQuickPaths();
  refreshLedgers();
})();
