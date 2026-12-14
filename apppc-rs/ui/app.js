import { icon } from "./icons.js";

const invoke = (cmd, args = {}) => window.__TAURI__.core.invoke(cmd, args);
const listen = (ev, cb) => window.__TAURI__.event.listen(ev, cb);

const state = {
  activeTab: "home",
  theme: localStorage.getItem("nihongo_theme") || "light",
  stats: null,
  lessons: [],
  dictMode: "vocab", // "vocab" | "confusables" | "assistant"
  searchQuery: "",
  lessonFilter: -1,
  statusFilter: 0,
  vocabResults: [],
  selectedVocab: null,
  practiceMode: "flashcard", // "flashcard" | "quiz" | "typing" | "writing"
  fcQueue: [],
  fcIndex: 0,
  fcFlipped: false,
  fcPreview: null,
  quizQuestions: [],
  quizIndex: 0,
  quizScore: 0,
  quizAnswered: false,
  typingQueue: [],
  typingIndex: 0,
  writingKanjiList: [],
  writingIndex: 0,
  writingStrokeIdx: 0,
  courseSubTab: "lessons", // "lessons" | "kanji"
  kanjiList: [],
  selectedKanji: null,
  hwStrokes: [],
  syncServerAddr: null,
  update: {
    currentVersion: "2.4.0",
    phase: "idle", // "idle" | "checking" | "up_to_date" | "available" | "downloading" | "verifying" | "testing" | "installing" | "error"
    latestVersion: "",
    sizeBytes: 0,
    releaseNotes: "",
    verified: false,
    percent: 0,
    downloaded: 0,
    total: 0,
    message: "",
  },
};

const TABS = [
  { id: "home", label: "Hôm nay", ico: "home" },
  { id: "dictionary", label: "Tra cứu", ico: "search" },
  { id: "practice", label: "Luyện tập", ico: "layers" },
  { id: "courses", label: "Khóa học", ico: "book" },
  { id: "stats", label: "Thống kê", ico: "bar-chart" },
];

function esc(s) {
  return String(s ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function speakJp(text, rate = 1.0) {
  if (!text) return;
  if ("speechSynthesis" in window) {
    window.speechSynthesis.cancel();
    const u = new SpeechSynthesisUtterance(text);
    u.lang = "ja-JP";
    u.rate = rate;
    const voices = window.speechSynthesis.getVoices();
    const jp = voices.find((v) => v.lang && v.lang.toLowerCase().startsWith("ja"));
    if (jp) u.voice = jp;
    if (jp) {
      window.speechSynthesis.speak(u);
      return;
    }
  }
  invoke("speak_japanese", { text, rate }).catch(() => {});
}

function applyTheme() {
  document.documentElement.setAttribute("data-theme", state.theme);
  localStorage.setItem("nihongo_theme", state.theme);
  document.getElementById("icoTheme").innerHTML = icon(state.theme === "dark" ? "sun" : "moon");
  document.getElementById("lblTheme").textContent = state.theme === "dark" ? "Chế độ sáng" : "Chế độ tối";
}

function renderNav() {
  const due = state.stats?.due_count ?? 0;
  document.getElementById("navList").innerHTML = TABS.map(
    (t) => `
    <button class="nav-btn ${state.activeTab === t.id ? "active" : ""}" data-tab="${t.id}">
      ${icon(t.ico)}
      <span>${t.label}</span>
      ${t.id === "home" && due > 0 ? `<span class="badge">${due}</span>` : ""}
    </button>
  `
  ).join("");

  document.querySelectorAll(".nav-btn").forEach((btn) => {
    btn.onclick = () => switchTab(btn.dataset.tab);
  });

  const cur = TABS.find((t) => t.id === state.activeTab);
  document.getElementById("topbarTitle").textContent = cur ? cur.label : "KotoJP";
}

function renderTopbarPills() {
  const s = state.stats;
  if (!s) return;
  document.getElementById("topbarPills").innerHTML = `
    <span class="stat-pill accent">${icon("flame")} ${s.streak_days} ngày streak</span>
    <span class="stat-pill primary">${s.mastered_count}/${s.total_vocab} đã thuộc</span>
    <span class="stat-pill">${s.total_kanji} Kanji N3</span>
  `;
}

async function refreshStats() {
  state.stats = await invoke("get_dashboard_stats");
  state.lessons = await invoke("get_lesson_summaries");
  renderNav();
  renderTopbarPills();
}

async function switchTab(tabId) {
  state.activeTab = tabId;
  document.querySelectorAll(".tab-pane").forEach((p) => p.classList.remove("active"));
  document.getElementById(`tab-${tabId}`).classList.add("active");
  renderNav();
  if (tabId === "home") await renderHome();
  if (tabId === "dictionary") await renderDictionary();
  if (tabId === "practice") await renderPractice();
  if (tabId === "courses") await renderCourses();
  if (tabId === "stats") await renderStats();
}

/* ==================== TAB 1: HOME ==================== */
async function renderHome() {
  await refreshStats();
  const s = state.stats;
  const heatHtml = s.heatmap_30d
    .map((d) => {
      const lvl = d.count === 0 ? 0 : d.count < 5 ? 1 : d.count < 15 ? 2 : d.count < 30 ? 3 : 4;
      return `<div class="heat-cell heat-${lvl}" title="${d.date}: ${d.count} lượt ôn"></div>`;
    })
    .join("");

  document.getElementById("tab-home").innerHTML = `
    <div class="hero">
      <div>
        <h2>${s.due_count > 0 ? `Có ${s.due_count} thẻ đến hạn ôn tập` : "Tuyệt vời! Bạn đã hoàn thành thẻ đến hạn"}</h2>
        <p>Thuật toán FSRS v5 tự động lên lịch đúng thời điểm vàng trước khi bạn quên. Hãy giữ chuỗi Streak mỗi ngày!</p>
      </div>
      <div style="display:flex;gap:10px;flex-shrink:0;">
        <button class="btn" style="background:#fff;color:#3730A3;border:none;padding:12px 20px;font-size:14px;" id="btnQuick5Min">
          ${icon("play")} Ôn nhanh 5 phút
        </button>
      </div>
    </div>

    <div class="grid-4" style="margin-bottom:20px;">
      <div class="card">
        <div style="color:var(--text-muted);font-size:12px;font-weight:600;">THẺ ĐẾN HẠN</div>
        <div style="font-size:28px;font-weight:800;color:var(--accent);margin-top:4px;">${s.due_count}</div>
        <div style="font-size:12px;color:var(--text-sec);margin-top:2px;">+ ${s.new_count} thẻ mới sẵn sàng</div>
      </div>
      <div class="card">
        <div style="color:var(--text-muted);font-size:12px;font-weight:600;">CHUỖI STREAK</div>
        <div style="font-size:28px;font-weight:800;color:var(--primary);margin-top:4px;">${s.streak_days} ngày</div>
        <div style="font-size:12px;color:var(--text-sec);margin-top:2px;">Hôm nay: ${s.reviewed_today} lượt</div>
      </div>
      <div class="card">
        <div style="color:var(--text-muted);font-size:12px;font-weight:600;">TỶ LỆ GHI NHỚ</div>
        <div style="font-size:28px;font-weight:800;color:var(--good);margin-top:4px;">${s.retention_rate.toFixed(1)}%</div>
        <div style="font-size:12px;color:var(--text-sec);margin-top:2px;">FSRS mục tiêu 90%</div>
      </div>
      <div class="card">
        <div style="color:var(--text-muted);font-size:12px;font-weight:600;">ĐÃ THUỘC / TỔNG</div>
        <div style="font-size:28px;font-weight:800;margin-top:4px;">${s.mastered_count}<span style="font-size:15px;color:var(--text-muted);">/${s.total_vocab}</span></div>
        <div style="font-size:12px;color:var(--text-sec);margin-top:2px;">${s.favorite_count} yêu thích · ${s.leech_count} từ hay quên</div>
      </div>
    </div>

    <div class="card">
      <div style="display:flex;justify-content:space-between;align-items:center;">
        <div>
          <h3 style="font-size:15px;font-weight:700;">Biểu đồ chuyên cần 30 ngày gần nhất</h3>
          <p style="font-size:12px;color:var(--text-muted);">Mỗi ô đại diện cho 1 ngày học tập</p>
        </div>
        <div style="display:flex;gap:10px;">
          <button class="btn btn-sm" id="btnHomeQuiz">${icon("layers")} Làm Quiz nhanh</button>
          <button class="btn btn-sm" id="btnHomeTyping">${icon("keyboard")} Luyện gõ Kana</button>
        </div>
      </div>
      <div class="heatmap">${heatHtml}</div>
    </div>
  `;

  document.getElementById("btnQuick5Min").onclick = () => {
    state.practiceMode = "flashcard";
    switchTab("practice");
  };
  document.getElementById("btnHomeQuiz").onclick = () => {
    state.practiceMode = "quiz";
    switchTab("practice");
  };
  document.getElementById("btnHomeTyping").onclick = () => {
    state.practiceMode = "typing";
    switchTab("practice");
  };
}

/* ==================== TAB 2: DICTIONARY & CONFUSABLES ==================== */
async function renderDictionary() {
  const lessonOpts = [
    `<option value="-1">Tất cả bài (${state.stats?.total_vocab ?? 601} từ)</option>`,
    ...state.lessons.map((l) => `<option value="${l.lesson}" ${state.lessonFilter === l.lesson ? "selected" : ""}>Bài ${l.lesson} (${l.total})</option>`),
  ].join("");

  document.getElementById("tab-dictionary").innerHTML = `
    <div style="display:flex;gap:8px;margin-bottom:12px;align-items:center;">
      <button class="chip ${state.dictMode === "vocab" ? "active" : ""}" data-dmode="vocab">${icon("search")} Từ điển FTS5</button>
      <button class="chip ${state.dictMode === "confusables" ? "active" : ""}" data-dmode="confusables">${icon("compare")} Cặp từ dễ nhầm (26+ bộ)</button>
      <button class="chip ${state.dictMode === "assistant" ? "active" : ""}" data-dmode="assistant">${icon("book")} Tra cứu ngữ cảnh Offline</button>
      <button class="btn btn-sm" style="margin-left:auto;" id="btnOpenHw">${icon("pen")} Vẽ tay Kanji</button>
    </div>
    <div id="dictContainer"></div>
  `;

  document.querySelectorAll("[data-dmode]").forEach((b) => {
    b.onclick = () => {
      state.dictMode = b.dataset.dmode;
      renderDictionary();
    };
  });
  document.getElementById("btnOpenHw").onclick = openHandwritingModal;

  if (state.dictMode === "vocab") {
    document.getElementById("dictContainer").innerHTML = `
      <div class="split-pane">
        <div class="pane-left">
          <div class="pane-header">
            <input class="input" id="dictSearchInput" value="${esc(state.searchQuery)}" placeholder="Tìm Kanji, Hiragana, Romaji, Hán Việt, Nghĩa..." />
            <select class="select" id="dictLessonSelect">${lessonOpts}</select>
            <div class="chip-row">
              <button class="chip ${state.statusFilter === 0 ? "active" : ""}" data-sf="0">Tất cả</button>
              <button class="chip ${state.statusFilter === 1 ? "active" : ""}" data-sf="1">Yêu thích</button>
              <button class="chip ${state.statusFilter === 2 ? "active" : ""}" data-sf="2">Đến hạn</button>
              <button class="chip ${state.statusFilter === 3 ? "active" : ""}" data-sf="3">Đã thuộc</button>
            </div>
          </div>
          <div class="pane-body" id="dictList"></div>
        </div>
        <div class="pane-right">
          <div class="pane-body" id="dictDetail">
            <div style="color:var(--text-muted);text-align:center;margin-top:80px;">Chọn một từ vựng để xem Furigana, Pitch Accent và bảng chia thể động từ</div>
          </div>
        </div>
      </div>
    `;

    const input = document.getElementById("dictSearchInput");
    input.oninput = () => {
      state.searchQuery = input.value;
      loadVocabList();
    };
    document.getElementById("dictLessonSelect").onchange = (e) => {
      state.lessonFilter = parseInt(e.target.value, 10);
      loadVocabList();
    };
    document.querySelectorAll("[data-sf]").forEach((c) => {
      c.onclick = () => {
        state.statusFilter = parseInt(c.dataset.sf, 10);
        renderDictionary();
      };
    });
    await loadVocabList();
  } else if (state.dictMode === "confusables") {
    await renderConfusablesView();
  } else {
    renderOfflineAssistantView();
  }
}

async function loadVocabList() {
  state.vocabResults = await invoke("search_vocab", {
    query: state.searchQuery,
    lessonFilter: state.lessonFilter,
    statusFilter: state.statusFilter,
    limit: 120,
  });
  const listEl = document.getElementById("dictList");
  if (!listEl) return;
  if (state.vocabResults.length === 0) {
    listEl.innerHTML = `<div style="padding:24px;text-align:center;color:var(--text-muted);">Không tìm thấy từ phù hợp</div>`;
    return;
  }
  listEl.innerHTML = state.vocabResults
    .map(
      (v) => `
      <div class="vocab-item ${state.selectedVocab?.id === v.id ? "selected" : ""}" data-vid="${v.id}">
        <div class="vocab-item-top">
          <span class="vocab-kanji jp">${esc(v.kanji)}</span>
          <span class="vocab-hira jp">${esc(v.hiragana)}</span>
        </div>
        <div class="vocab-mean">${v.is_favorite ? "★ " : ""}${v.is_mastered ? "✓ " : ""}${esc(v.meaning)}</div>
      </div>
    `
    )
    .join("");

  listEl.querySelectorAll(".vocab-item").forEach((el) => {
    el.onclick = () => {
      const found = state.vocabResults.find((x) => x.id === el.dataset.vid);
      if (found) selectVocabDetail(found);
    };
  });

  if (!state.selectedVocab && state.vocabResults.length > 0) {
    selectVocabDetail(state.vocabResults[0]);
  } else if (state.selectedVocab) {
    const refreshed = state.vocabResults.find((x) => x.id === state.selectedVocab.id);
    if (refreshed) selectVocabDetail(refreshed);
  }
}

function renderPitchSvg(morae) {
  if (!morae || morae.length === 0) return "";
  const step = 34;
  const w = morae.length * step + 16;
  const h = 44;
  const pts = morae.map((m, i) => [16 + i * step, m.high ? 10 : 28]);
  const poly = pts.map((p) => p.join(",")).join(" ");
  const circles = pts
    .map(
      ([x, y], i) =>
        `<circle cx="${x}" cy="${y}" r="4" fill="${morae[i].drop_after ? "var(--accent)" : "var(--primary)"}" />` +
        `<text x="${x}" y="42" text-anchor="middle" font-size="11" fill="var(--text-sec)">${esc(morae[i].mora)}</text>`
    )
    .join("");
  return `<svg width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"><polyline fill="none" stroke="var(--primary)" stroke-width="2.2" points="${poly}"/>${circles}</svg>`;
}

async function selectVocabDetail(v) {
  state.selectedVocab = v;
  document.querySelectorAll(".vocab-item").forEach((el) => {
    el.classList.toggle("selected", el.dataset.vid === v.id);
  });
  const detailEl = document.getElementById("dictDetail");
  if (!detailEl) return;

  const [rubies, pitch, conj] = await Promise.all([
    invoke("parse_furigana", { surface: v.kanji, reading: v.hiragana }),
    invoke("compute_pitch_accent", { reading: v.hiragana, pitchStr: v.pitch_accent || "" }),
    invoke("conjugate_word", { kanji: v.kanji, hiragana: v.hiragana, wordType: v.word_type }),
  ]);

  const rubyHtml = rubies
    .map((r) => (r.ruby ? `<ruby>${esc(r.base)}<rt>${esc(r.ruby)}</rt></ruby>` : esc(r.base)))
    .join("");

  const conjHtml =
    conj.length > 0
      ? `
      <div style="margin-top:20px;">
        <h4 style="font-size:14px;font-weight:700;margin-bottom:6px;">Bảng chia ${conj.length} thể ngữ pháp</h4>
        <table class="conj-table">
          <thead><tr><th>Thể</th><th>Tiếng Nhật</th><th>Cách đọc</th><th>Ghi chú</th></tr></thead>
          <tbody>
            ${conj
              .map(
                (c) => `<tr><td><strong>${esc(c.name)}</strong> <span style="color:var(--text-muted)">(${esc(c.label_jp)})</span></td><td class="jp" style="font-weight:700;">${esc(c.form)}</td><td class="jp">${esc(c.reading)}</td><td style="color:var(--text-sec);font-size:12px;">${esc(c.note)}</td></tr>`
              )
              .join("")}
          </tbody>
        </table>
      </div>
    `
      : "";

  detailEl.innerHTML = `
    <div style="display:flex;justify-content:space-between;align-items:flex-start;gap:12px;flex-wrap:wrap;">
      <div>
        <div style="display:flex;gap:6px;margin-bottom:8px;">
          <span class="tag">Bài ${v.lesson}</span>
          <span class="tag">${esc(v.level)}</span>
          <span class="tag tag-accent">${esc(v.word_type)}</span>
        </div>
        <div class="jp" style="font-size:38px;font-weight:800;line-height:1.3;">${rubyHtml}</div>
        <div style="font-size:14px;color:var(--text-muted);margin-top:4px;">${esc(v.romaji)} · <strong>${esc(v.hanviet)}</strong></div>
      </div>
      <div style="display:flex;gap:8px;flex-wrap:wrap;">
        <button class="btn btn-sm" id="btnSpeak1">${icon("speaker")} 1.0x</button>
        <button class="btn btn-sm" id="btnSpeakSlow">${icon("speaker")} 0.7x</button>
        <button class="btn btn-sm" id="btnDetailFav">${icon(v.is_favorite ? "star-filled" : "star")} ${v.is_favorite ? "Đã thích" : "Yêu thích"}</button>
        <button class="btn btn-sm ${v.is_mastered ? "btn-primary" : ""}" id="btnDetailMaster">${icon("check")} ${v.is_mastered ? "Đã thuộc" : "Đánh dấu thuộc"}</button>
      </div>
    </div>

    <div style="margin-top:16px;font-size:18px;font-weight:700;color:var(--text);">${esc(v.meaning)}</div>

    <div style="margin-top:12px;">
      <div class="pitch-box">
        <span style="font-size:12px;font-weight:600;color:var(--text-muted);">Pitch Accent:</span>
        ${renderPitchSvg(pitch)}
      </div>
    </div>

    ${
      v.example_jp
        ? `<div class="card" style="margin-top:16px;background:var(--surface-var);border:none;">
            <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:6px;">
              <span style="font-size:12px;font-weight:700;color:var(--primary);">VÍ DỤ MINH HỌA</span>
              <button class="btn btn-sm" id="btnSpeakEx">${icon("speaker")} Đọc câu</button>
            </div>
            <div class="jp" style="font-size:16px;font-weight:600;">${esc(v.example_jp)}</div>
            <div style="font-size:12.5px;color:var(--text-muted);margin-top:2px;">${esc(v.example_romaji)}</div>
            <div style="font-size:13.5px;margin-top:4px;">${esc(v.example_vi)}</div>
          </div>`
        : ""
    }

    ${v.note ? `<div style="margin-top:12px;padding:12px;border-left:3px solid var(--primary);background:var(--primary-soft);color:var(--on-primary-soft);border-radius:0 8px 8px 0;"><strong>Lưu ý:</strong> ${esc(v.note)}</div>` : ""}
    ${conjHtml}
  `;

  document.getElementById("btnSpeak1").onclick = () => speakJp(v.hiragana || v.kanji, 1.0);
  document.getElementById("btnSpeakSlow").onclick = () => speakJp(v.hiragana || v.kanji, 0.7);
  const exBtn = document.getElementById("btnSpeakEx");
  if (exBtn) exBtn.onclick = () => speakJp(v.example_jp, 0.95);
  document.getElementById("btnDetailFav").onclick = async () => {
    await invoke("toggle_favorite", { vocabId: v.id });
    await loadVocabList();
    await refreshStats();
  };
  document.getElementById("btnDetailMaster").onclick = async () => {
    await invoke("toggle_mastered", { vocabId: v.id });
    await loadVocabList();
    await refreshStats();
  };
}

async function renderConfusablesView() {
  const pairs = await invoke("list_confusable_pairs", { query: "" });
  document.getElementById("dictContainer").innerHTML = `
    <div style="margin-bottom:12px;">
      <input class="input" id="pairFilterInput" placeholder="Lọc cặp từ dễ nhầm (vd: 教師, 建設, tự động từ, đồng âm...)" />
    </div>
    <div id="pairGrid" class="grid-2"></div>
  `;
  const drawPairs = (list) => {
    document.getElementById("pairGrid").innerHTML = list
      .map(
        (p) => `
        <div class="card">
          <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:10px;">
            <strong style="font-size:15px;">${esc(p.title)}</strong>
            <span class="tag">${esc(p.category)}</span>
          </div>
          <div class="grid-2" style="gap:10px;">
            <div style="padding:10px;border-radius:10px;background:var(--surface-var);">
              <div class="jp" style="font-weight:700;font-size:16px;color:var(--primary);">${esc(p.word_a_kanji)}</div>
              <div class="jp" style="font-size:12px;color:var(--text-muted);">${esc(p.word_a_reading)} · ${esc(p.word_a_hanviet)}</div>
              <div style="font-size:12.5px;margin-top:6px;">${esc(p.word_a_summary)}</div>
              <div class="jp" style="font-size:12px;color:var(--text-sec);margin-top:4px;">${esc(p.word_a_example)}</div>
            </div>
            <div style="padding:10px;border-radius:10px;background:var(--surface-var);">
              <div class="jp" style="font-weight:700;font-size:16px;color:var(--accent);">${esc(p.word_b_kanji)}</div>
              <div class="jp" style="font-size:12px;color:var(--text-muted);">${esc(p.word_b_reading)} · ${esc(p.word_b_hanviet)}</div>
              <div style="font-size:12.5px;margin-top:6px;">${esc(p.word_b_summary)}</div>
              <div class="jp" style="font-size:12px;color:var(--text-sec);margin-top:4px;">${esc(p.word_b_example)}</div>
            </div>
          </div>
          <div style="margin-top:10px;font-size:12.5px;color:var(--on-primary-soft);background:var(--primary-soft);padding:8px 10px;border-radius:8px;">
            <strong>Mẹo phân biệt:</strong> ${esc(p.tip)}
          </div>
        </div>
      `
      )
      .join("");
  };
  drawPairs(pairs);
  document.getElementById("pairFilterInput").oninput = async (e) => {
    const filtered = await invoke("list_confusable_pairs", { query: e.target.value });
    drawPairs(filtered);
  };
}

function renderOfflineAssistantView() {
  const suggestions = [
    "Phân biệt 教師 và 先生",
    "Phân biệt 建設 và 建築",
    "Phân biệt 原料 và 材料",
    "Phân biệt 郊外 và 公害",
    "Bài 18 có từ gì?",
    "Từ 選挙 nghĩa là gì?",
  ];
  document.getElementById("dictContainer").innerHTML = `
    <div class="card" style="max-width:840px;margin:0 auto;">
      <h3 style="font-size:16px;margin-bottom:8px;">Tra cứu ngữ cảnh & So sánh cục bộ (100% Offline)</h3>
      <div class="chip-row" style="margin-bottom:12px;">
        ${suggestions.map((s) => `<button class="chip" data-ask="${esc(s)}">${esc(s)}</button>`).join("")}
      </div>
      <div style="display:flex;gap:8px;margin-bottom:14px;">
        <input class="input" id="assistInput" placeholder="Nhập câu hỏi tra cứu..." />
        <button class="btn btn-primary" id="btnAskAssist">Tra cứu</button>
      </div>
      <pre id="assistReply" style="white-space:pre-wrap;font-family:var(--font-ui);background:var(--surface-var);padding:14px;border-radius:12px;min-height:140px;"></pre>
    </div>
  `;
  const runAsk = async (q) => {
    document.getElementById("assistInput").value = q;
    const res = await invoke("ask_offline_assistant", { query: q });
    document.getElementById("assistReply").textContent = res.answer;
  };
  document.querySelectorAll("[data-ask]").forEach((b) => (b.onclick = () => runAsk(b.dataset.ask)));
  document.getElementById("btnAskAssist").onclick = () => runAsk(document.getElementById("assistInput").value);
  document.getElementById("assistInput").onkeydown = (e) => {
    if (e.key === "Enter") runAsk(e.target.value);
  };
}

/* ==================== TAB 3: PRACTICE (4 MODES) ==================== */
async function renderPractice() {
  document.getElementById("tab-practice").innerHTML = `
    <div style="display:flex;gap:8px;margin-bottom:16px;flex-wrap:wrap;">
      <button class="chip ${state.practiceMode === "flashcard" ? "active" : ""}" data-pm="flashcard">${icon("layers")} SRS Flashcard (FSRS v5)</button>
      <button class="chip ${state.practiceMode === "quiz" ? "active" : ""}" data-pm="quiz">${icon("check")} Quiz đa dạng</button>
      <button class="chip ${state.practiceMode === "typing" ? "active" : ""}" data-pm="typing">${icon("keyboard")} Active Typing (Romaji → Kana)</button>
      <button class="chip ${state.practiceMode === "writing" ? "active" : ""}" data-pm="writing">${icon("pen")} Luyện viết Kanji</button>
    </div>
    <div id="practiceContainer"></div>
  `;
  document.querySelectorAll("[data-pm]").forEach((b) => {
    b.onclick = () => {
      state.practiceMode = b.dataset.pm;
      renderPractice();
    };
  });

  if (state.practiceMode === "flashcard") await startFlashcardMode();
  else if (state.practiceMode === "quiz") await startQuizMode("meaning");
  else if (state.practiceMode === "typing") await startTypingMode();
  else await startWritingMode();
}

async function startFlashcardMode() {
  state.fcQueue = await invoke("get_due_cards", { lessonFilter: -1, newLimit: 20, totalLimit: 40 });
  state.fcIndex = 0;
  state.fcFlipped = false;
  await renderFlashcardCard();
}

async function renderFlashcardCard() {
  const el = document.getElementById("practiceContainer");
  if (!el) return;
  if (state.fcIndex >= state.fcQueue.length) {
    el.innerHTML = `<div class="card" style="max-width:540px;margin:40px auto;text-align:center;">
      <h2>Hoàn thành phiên ôn tập!</h2>
      <p style="color:var(--text-sec);margin:10px 0 18px;">Bạn đã ôn hết thẻ trong hàng đợi hiện tại.</p>
      <button class="btn btn-primary" id="btnReloadFc">Tải thêm thẻ mới</button>
    </div>`;
    document.getElementById("btnReloadFc").onclick = startFlashcardMode;
    return;
  }

  const card = state.fcQueue[state.fcIndex];
  const prev = await invoke("preview_card_schedule", { vocabId: card.id });

  el.innerHTML = `
    <div style="display:flex;justify-content:space-between;align-items:center;max-width:660px;margin:0 auto;">
      <span class="stat-pill">Thẻ ${state.fcIndex + 1} / ${state.fcQueue.length} · Bài ${card.lesson}</span>
      <div style="display:flex;gap:8px;">
        <button class="btn btn-sm" id="btnFcSpeak">${icon("speaker")} Nghe</button>
        <button class="btn btn-sm" id="btnFcShuffle">${icon("shuffle")} Trộn (R)</button>
        <button class="btn btn-sm" id="btnFcFav">${icon(card.is_favorite ? "star-filled" : "star")} (S)</button>
      </div>
    </div>

    <div class="fc-stage">
      <div class="fc-card ${state.fcFlipped ? "flipped" : ""}" id="fcCardEl">
        <div class="fc-face">
          <div class="tag" style="margin-bottom:14px;">${esc(card.word_type)} · ${esc(card.level)}</div>
          <div class="jp" style="font-size:54px;font-weight:800;">${esc(card.kanji)}</div>
          <div style="color:var(--text-muted);margin-top:16px;font-size:13px;">Nhấn Space hoặc click vào thẻ để lật</div>
        </div>
        <div class="fc-face fc-back">
          <div class="jp" style="font-size:28px;font-weight:800;color:var(--primary);">${esc(card.hiragana)}</div>
          <div style="font-size:14px;color:var(--text-muted);margin-bottom:10px;">${esc(card.romaji)} · <strong>${esc(card.hanviet)}</strong></div>
          <div style="font-size:22px;font-weight:700;margin-bottom:12px;">${esc(card.meaning)}</div>
          ${card.example_jp ? `<div class="jp" style="font-size:14px;color:var(--text-sec);">${esc(card.example_jp)}</div><div style="font-size:13px;color:var(--text-muted);">${esc(card.example_vi)}</div>` : ""}
        </div>
      </div>
    </div>

    <div class="fsrs-bar">
      <button class="fsrs-btn fsrs-again" data-rate="1"><span>1 · Quên</span><small>${esc(prev.again_label)}</small></button>
      <button class="fsrs-btn fsrs-hard"  data-rate="2"><span>2 · Khó</span><small>${esc(prev.hard_label)}</small></button>
      <button class="fsrs-btn fsrs-good"  data-rate="3"><span>3 · Tốt</span><small>${esc(prev.good_label)}</small></button>
      <button class="fsrs-btn fsrs-easy"  data-rate="4"><span>4 · Dễ</span><small>${esc(prev.easy_label)}</small></button>
    </div>
  `;

  document.getElementById("fcCardEl").onclick = () => {
    state.fcFlipped = !state.fcFlipped;
    document.getElementById("fcCardEl").classList.toggle("flipped", state.fcFlipped);
    if (state.fcFlipped) speakJp(card.hiragana || card.kanji, 1.0);
  };
  document.getElementById("btnFcSpeak").onclick = () => speakJp(card.hiragana || card.kanji, 1.0);
  document.getElementById("btnFcShuffle").onclick = () => {
    state.fcQueue.sort(() => Math.random() - 0.5);
    state.fcIndex = 0;
    state.fcFlipped = false;
    renderFlashcardCard();
  };
  document.getElementById("btnFcFav").onclick = async () => {
    card.is_favorite = await invoke("toggle_favorite", { vocabId: card.id });
    renderFlashcardCard();
  };
  document.querySelectorAll("[data-rate]").forEach((b) => {
    b.onclick = () => rateCurrentFlashcard(parseInt(b.dataset.rate, 10));
  });
}

async function rateCurrentFlashcard(rating) {
  const card = state.fcQueue[state.fcIndex];
  if (!card) return;
  await invoke("submit_review", { vocabId: card.id, rating, durationMs: 2500 });
  state.fcIndex += 1;
  state.fcFlipped = false;
  await refreshStats();
  await renderFlashcardCard();
}

async function startQuizMode(mode) {
  state.quizQuestions = await invoke("generate_quiz", { lessonFilter: -1, mode, count: 10 });
  state.quizIndex = 0;
  state.quizScore = 0;
  state.quizAnswered = false;
  renderQuizQuestion(mode);
}

function renderQuizQuestion(mode) {
  const el = document.getElementById("practiceContainer");
  if (!el) return;
  const q = state.quizQuestions[state.quizIndex];
  if (!q) {
    el.innerHTML = `<div class="card" style="max-width:540px;margin:30px auto;text-align:center;">
      <h2>Kết quả Quiz: ${state.quizScore} / ${state.quizQuestions.length}</h2>
      <button class="btn btn-primary" style="margin-top:16px;" id="btnQuizAgain">Làm bộ mới</button>
    </div>`;
    document.getElementById("btnQuizAgain").onclick = () => startQuizMode(mode);
    return;
  }

  el.innerHTML = `
    <div style="max-width:660px;margin:0 auto;">
      <div style="display:flex;gap:8px;margin-bottom:14px;align-items:center;">
        <button class="chip ${mode === "meaning" ? "active" : ""}" data-qm="meaning">Chọn nghĩa</button>
        <button class="chip ${mode === "reading" ? "active" : ""}" data-qm="reading">Chọn cách đọc</button>
        <button class="chip ${mode === "listening" ? "active" : ""}" data-qm="listening">Nghe chọn nghĩa</button>
        <button class="chip ${mode === "fill_blank" ? "active" : ""}" data-qm="fill_blank">Điền vào câu</button>
        <span class="stat-pill" style="margin-left:auto;">Câu ${state.quizIndex + 1}/${state.quizQuestions.length} · Điểm ${state.quizScore}</span>
      </div>
      <div class="card">
        <div class="jp" style="font-size:28px;font-weight:800;margin-bottom:6px;">${mode === "listening" ? "Nghe phát âm và chọn nghĩa đúng" : esc(q.prompt)}</div>
        <div style="color:var(--text-muted);margin-bottom:14px;">${mode === "listening" ? `<button class="btn btn-sm btn-primary" id="btnQuizSpeak">${icon("speaker")} Phát âm</button>` : esc(q.sub_prompt)}</div>
        <div class="grid-2" id="quizOpts">
          ${q.options.map((o, idx) => `<button class="btn" style="padding:14px;justify-content:flex-start;text-align:left;" data-opt="${idx}">${esc(o)}</button>`).join("")}
        </div>
        <div id="quizFeedback" style="margin-top:14px;"></div>
      </div>
    </div>
  `;

  if (mode === "listening") {
    speakJp(q.prompt, 1.0);
    document.getElementById("btnQuizSpeak").onclick = () => speakJp(q.prompt, 1.0);
  }
  document.querySelectorAll("[data-qm]").forEach((b) => (b.onclick = () => startQuizMode(b.dataset.qm)));
  document.querySelectorAll("[data-opt]").forEach((b) => {
    b.onclick = () => {
      if (state.quizAnswered) return;
      state.quizAnswered = true;
      const chosen = parseInt(b.dataset.opt, 10);
      const ok = chosen === q.correct_index;
      if (ok) state.quizScore += 1;
      b.style.background = ok ? "var(--good-bg)" : "var(--again-bg)";
      b.style.color = ok ? "var(--good-fg)" : "var(--again-fg)";
      document.getElementById("quizFeedback").innerHTML = `
        <div style="display:flex;justify-content:space-between;align-items:center;">
          <span>${ok ? "Chính xác!" : `Đáp án đúng: ${esc(q.correct_answer)}`}</span>
          <button class="btn btn-primary btn-sm" id="btnQuizNext">Câu tiếp theo</button>
        </div>`;
      document.getElementById("btnQuizNext").onclick = () => {
        state.quizIndex += 1;
        state.quizAnswered = false;
        renderQuizQuestion(mode);
      };
    };
  });
}

async function startTypingMode() {
  state.typingQueue = (await invoke("search_vocab", { query: "", lessonFilter: -1, statusFilter: 0, limit: 25 })).sort(() => Math.random() - 0.5);
  state.typingIndex = 0;
  renderTypingCard();
}

function renderTypingCard() {
  const el = document.getElementById("practiceContainer");
  const v = state.typingQueue[state.typingIndex];
  if (!v) return;
  el.innerHTML = `
    <div class="card" style="max-width:600px;margin:20px auto;text-align:center;">
      <span class="tag">Active Recall Typing · ${state.typingIndex + 1}/${state.typingQueue.length}</span>
      <div class="jp" style="font-size:42px;font-weight:800;margin:14px 0 4px;">${esc(v.kanji)}</div>
      <div style="font-size:16px;font-weight:600;color:var(--text-sec);margin-bottom:18px;">${esc(v.meaning)}</div>
      <input class="input jp" id="typingInput" style="font-size:22px;text-align:center;" placeholder="Gõ Romaji (vd: senkyo -> せんきょ)..." autofocus />
      <div id="typingFeedback" style="margin-top:12px;min-height:24px;font-weight:600;"></div>
      <div style="display:flex;gap:10px;justify-content:center;margin-top:14px;">
        <button class="btn" id="btnTypeHint">Xem gợi ý</button>
        <button class="btn btn-primary" id="btnTypeNext">Từ tiếp theo</button>
      </div>
    </div>
  `;
  const inp = document.getElementById("typingInput");
  inp.oninput = async () => {
    const kana = await invoke("romaji_to_kana", { input: inp.value, katakana: false });
    if (kana !== inp.value && /^[a-z\-']+$/i.test(inp.value.slice(-1))) {
      // live IME conversion when valid kana syllable completes
      const expected = v.hiragana.split("/")[0].trim();
      document.getElementById("typingFeedback").innerHTML = `<span class="jp" style="color:var(--primary);">IME: ${esc(kana)}</span>`;
      if (kana === expected) {
        document.getElementById("typingFeedback").innerHTML = `<span style="color:var(--good);">Chính xác: ${esc(kana)}!</span>`;
        speakJp(expected, 1.0);
      }
    }
  };
  document.getElementById("btnTypeHint").onclick = () => {
    document.getElementById("typingFeedback").textContent = `${v.hiragana} (${v.romaji})`;
  };
  document.getElementById("btnTypeNext").onclick = () => {
    state.typingIndex = (state.typingIndex + 1) % state.typingQueue.length;
    renderTypingCard();
  };
}

async function startWritingMode() {
  state.writingKanjiList = await invoke("list_kanji", { query: "", pageFilter: -1, limit: 80 });
  state.writingIndex = 0;
  renderWritingPractice();
}

function renderWritingPractice() {
  const el = document.getElementById("practiceContainer");
  const k = state.writingKanjiList[state.writingIndex];
  if (!k) return;
  const strokeGuideSvg = k.strokes_svg
    .map((d, idx) => `<path d="${esc(d)}" fill="none" stroke="${idx === state.writingStrokeIdx ? "var(--accent)" : "var(--border-strong)"}" stroke-width="4" stroke-linecap="round" opacity="${idx === state.writingStrokeIdx ? 0.85 : 0.35}"/>`)
    .join("");

  el.innerHTML = `
    <div class="card" style="max-width:680px;margin:10px auto;display:flex;gap:24px;align-items:center;">
      <div style="position:relative;width:260px;height:260px;">
        <svg viewBox="0 0 109 109" style="position:absolute;inset:0;width:260px;height:260px;pointer-events:none;">${strokeGuideSvg}</svg>
        <canvas id="writeCanvas" class="kanji-canvas" width="260" height="260" style="position:relative;background:transparent;"></canvas>
      </div>
      <div style="flex:1;">
        <span class="tag">Soumatome N3 · ${k.stroke_count} nét</span>
        <div class="jp" style="font-size:48px;font-weight:800;margin:8px 0 4px;">${esc(k.kanji)} <span style="font-size:18px;color:var(--primary);">${esc(k.hanviet)}</span></div>
        <div style="font-size:13px;color:var(--text-sec);">Âm On: ${esc(k.onyomi)} | Âm Kun: ${esc(k.kunyomi)}</div>
        <div style="font-size:13px;margin-top:6px;">${esc(k.meaning_vi)}</div>
        <div style="margin-top:14px;font-size:13px;font-weight:600;color:var(--primary);">Nét hiện tại: ${state.writingStrokeIdx + 1} / ${k.strokes_svg.length}</div>
        <div style="display:flex;gap:8px;margin-top:14px;flex-wrap:wrap;">
          <button class="btn btn-sm" id="btnWriteClear">Xóa nét</button>
          <button class="btn btn-sm" id="btnWriteNextStroke">Nét kế</button>
          <button class="btn btn-sm btn-primary" id="btnWriteNextKanji">Chữ tiếp theo</button>
        </div>
      </div>
    </div>
  `;
  const canvas = document.getElementById("writeCanvas");
  const ctx = canvas.getContext("2d");
  ctx.lineWidth = 6;
  ctx.lineCap = "round";
  ctx.strokeStyle = "#4F46E5";
  let drawing = false;
  canvas.onpointerdown = (e) => {
    drawing = true;
    ctx.beginPath();
    ctx.moveTo(e.offsetX, e.offsetY);
  };
  canvas.onpointermove = (e) => {
    if (!drawing) return;
    ctx.lineTo(e.offsetX, e.offsetY);
    ctx.stroke();
  };
  canvas.onpointerup = () => {
    drawing = false;
    if (state.writingStrokeIdx + 1 < k.strokes_svg.length) {
      state.writingStrokeIdx += 1;
    }
  };
  document.getElementById("btnWriteClear").onclick = () => {
    state.writingStrokeIdx = 0;
    renderWritingPractice();
  };
  document.getElementById("btnWriteNextStroke").onclick = () => {
    state.writingStrokeIdx = (state.writingStrokeIdx + 1) % Math.max(1, k.strokes_svg.length);
    renderWritingPractice();
  };
  document.getElementById("btnWriteNextKanji").onclick = () => {
    state.writingIndex = (state.writingIndex + 1) % state.writingKanjiList.length;
    state.writingStrokeIdx = 0;
    renderWritingPractice();
  };
}

/* ==================== TAB 4: COURSES & KANJI HUB ==================== */
async function renderCourses() {
  document.getElementById("tab-courses").innerHTML = `
    <div style="display:flex;gap:8px;margin-bottom:14px;">
      <button class="chip ${state.courseSubTab === "lessons" ? "active" : ""}" data-ctab="lessons">${icon("book")} 14 Bài từ vựng (${state.stats?.total_vocab ?? 601})</button>
      <button class="chip ${state.courseSubTab === "kanji" ? "active" : ""}" data-ctab="kanji">${icon("pen")} Kanji N3 Soumatome (${state.stats?.total_kanji ?? 741})</button>
    </div>
    <div id="coursesBody"></div>
  `;
  document.querySelectorAll("[data-ctab]").forEach((b) => {
    b.onclick = () => {
      state.courseSubTab = b.dataset.ctab;
      renderCourses();
    };
  });

  if (state.courseSubTab === "lessons") {
    document.getElementById("coursesBody").innerHTML = `
      <div class="grid-3">
        ${state.lessons
          .map((l) => {
            const pct = l.total ? Math.round((l.mastered / l.total) * 100) : 0;
            return `
            <div class="card">
              <div style="display:flex;justify-content:space-between;align-items:center;">
                <span class="tag">Bài ${l.lesson}</span>
                <span style="font-size:12px;color:var(--text-muted);">${l.mastered}/${l.total} (${pct}%)</span>
              </div>
              <h3 style="font-size:15px;margin:8px 0;">${esc(l.title)}</h3>
              <div style="height:6px;background:var(--surface-var);border-radius:999px;overflow:hidden;margin-bottom:12px;">
                <div style="width:${pct}%;height:100%;background:var(--primary);"></div>
              </div>
              <div style="display:flex;gap:8px;">
                <button class="btn btn-sm" data-open-lesson="${l.lesson}">Xem từ</button>
                <button class="btn btn-sm btn-primary" data-study-lesson="${l.lesson}">Ôn thẻ (${l.due || l.total})</button>
              </div>
            </div>`;
          })
          .join("")}
      </div>
    `;
    document.querySelectorAll("[data-open-lesson]").forEach((b) => {
      b.onclick = () => {
        state.lessonFilter = parseInt(b.dataset.openLesson, 10);
        state.dictMode = "vocab";
        switchTab("dictionary");
      };
    });
    document.querySelectorAll("[data-study-lesson]").forEach((b) => {
      b.onclick = async () => {
        state.practiceMode = "flashcard";
        state.fcQueue = await invoke("get_due_cards", {
          lessonFilter: parseInt(b.dataset.studyLesson, 10),
          newLimit: 30,
          totalLimit: 50,
        });
        state.fcIndex = 0;
        switchTab("practice");
      };
    });
  } else {
    const kanjis = await invoke("list_kanji", { query: "", pageFilter: -1, limit: 350 });
    document.getElementById("coursesBody").innerHTML = `
      <div style="display:flex;gap:10px;margin-bottom:12px;">
        <input class="input" id="kanjiSearch" placeholder="Tìm Kanji, âm Hán Việt, On/Kun..." style="max-width:340px;" />
      </div>
      <div style="display:grid;grid-template-columns:repeat(auto-fill,minmax(92px,1fr));gap:10px;" id="kanjiGrid"></div>
    `;
    const draw = (list) => {
      document.getElementById("kanjiGrid").innerHTML = list
        .map(
          (k) => `
          <div class="card" style="padding:12px;text-align:center;cursor:pointer;" data-kchar="${esc(k.kanji)}">
            ${k.soumatome_index ? `<div style="font-size:10px;color:var(--text-muted);">#${k.soumatome_index}</div>` : ""}
            <div class="jp" style="font-size:30px;font-weight:800;">${esc(k.kanji)}</div>
            <div style="font-size:11px;color:var(--primary);font-weight:700;">${esc(k.hanviet || k.level)}</div>
          </div>`
        )
        .join("");
      document.querySelectorAll("[data-kchar]").forEach((el) => {
        el.onclick = () => {
          state.searchQuery = el.dataset.kchar;
          state.dictMode = "vocab";
          switchTab("dictionary");
        };
      });
    };
    draw(kanjis);
    document.getElementById("kanjiSearch").oninput = async (e) => {
      draw(await invoke("list_kanji", { query: e.target.value, pageFilter: -1, limit: 350 }));
    };
  }
}

/* ==================== TAB 5: STATS & LAN SYNC ==================== */
function formatBytesMb(bytes) {
  if (!bytes || bytes <= 0) return "0.0 MB";
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

function isUpdateBusy() {
  return ["checking", "downloading", "verifying", "testing", "installing"].includes(state.update.phase);
}

async function triggerCheckUpdate() {
  if (isUpdateBusy()) return;
  state.update.phase = "checking";
  state.update.message = "Đang kiểm tra phiên bản mới trên GitHub...";
  if (state.activeTab === "stats") renderUpdateCardInPlace();
  try {
    const res = await invoke("check_app_update");
    state.update.currentVersion = res.current_version || state.update.currentVersion;
    state.update.latestVersion = res.latest_version || "";
    state.update.sizeBytes = res.size_bytes || 0;
    state.update.releaseNotes = res.release_notes || "";
    state.update.verified = !!res.verified;
    if (res.status === "available") {
      state.update.phase = "available";
      state.update.message = "";
    } else {
      state.update.phase = "up_to_date";
      state.update.message = `Bạn đang dùng phiên bản mới nhất (v${state.update.currentVersion}).`;
    }
  } catch (e) {
    state.update.phase = "error";
    state.update.message = String(e);
  }
  if (state.activeTab === "stats") renderUpdateCardInPlace();
}

async function triggerInstallUpdate() {
  if (isUpdateBusy()) return;
  state.update.phase = "downloading";
  state.update.percent = 0;
  state.update.downloaded = 0;
  state.update.total = state.update.sizeBytes;
  state.update.message = `Đang tải phiên bản v${state.update.latestVersion}...`;
  if (state.activeTab === "stats") renderUpdateCardInPlace();
  try {
    await invoke("install_app_update");
  } catch (e) {
    state.update.phase = "error";
    state.update.message = String(e);
    if (state.activeTab === "stats") renderUpdateCardInPlace();
  }
}

function renderUpdateCardBody() {
  const u = state.update;
  let body = "";

  if (u.phase === "idle") {
    body = `
      <button class="btn btn-primary" id="btnCheckUpdate" style="width:100%;">
        ${icon("sync")} Kiểm tra cập nhật
      </button>`;
  } else if (u.phase === "checking") {
    body = `
      <button class="btn btn-primary" disabled style="width:100%;">
        ${icon("sync")} Đang kiểm tra...
      </button>`;
  } else if (u.phase === "up_to_date") {
    body = `
      <div style="display:flex;align-items:center;justify-content:space-between;gap:10px;flex-wrap:wrap;">
        <span class="update-badge-verified">${icon("check")} Đang ở bản mới nhất (v${esc(u.currentVersion)})</span>
        <button class="btn btn-sm" id="btnCheckUpdate">Kiểm tra lại</button>
      </div>`;
  } else if (u.phase === "available") {
    body = `
      <div style="display:flex;flex-direction:column;gap:10px;">
        <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;flex-wrap:wrap;">
          <strong style="font-size:14px;color:var(--primary);">Có bản mới v${esc(u.latestVersion)} · ${formatBytesMb(u.sizeBytes)}</strong>
          ${u.verified ? `<span class="update-badge-verified">${icon("check")} Đã xác thực chữ ký</span>` : ""}
        </div>
        ${u.releaseNotes ? `<div class="update-notes">${esc(u.releaseNotes)}</div>` : ""}
        <button class="btn btn-primary" id="btnInstallUpdate" style="width:100%;">
          ${icon("download")} Cập nhật ngay
        </button>
      </div>`;
  } else if (["downloading", "verifying", "testing", "installing"].includes(u.phase)) {
    const progressText =
      u.phase === "downloading" && u.total > 0
        ? `${u.percent}% (${formatBytesMb(u.downloaded)} / ${formatBytesMb(u.total)})`
        : u.message || "Đang xử lý...";
    const barPercent = u.phase === "downloading" ? u.percent : 100;
    body = `
      <div>
        <div style="display:flex;justify-content:space-between;font-size:12.5px;color:var(--text-sec);font-weight:600;">
          <span>${esc(u.message || "Đang cập nhật...")}</span>
          <span>${esc(progressText)}</span>
        </div>
        <div class="update-progress-track">
          <div class="update-progress-fill" style="width:${barPercent}%;"></div>
        </div>
      </div>`;
  } else {
    body = `
      <div style="display:flex;flex-direction:column;gap:10px;">
        <div style="font-size:13px;color:var(--again);font-weight:600;">${esc(u.message || "Không thể kiểm tra cập nhật.")}</div>
        <button class="btn btn-primary" id="btnCheckUpdate" style="width:100%;">
          ${icon("sync")} Thử lại
        </button>
      </div>`;
  }

  return `
    <div class="update-header">
      <h3 style="font-size:16px;">Cập nhật ứng dụng</h3>
      <span class="tag">v${esc(u.currentVersion)}</span>
    </div>
    ${body}
  `;
}

function wireUpdateCardEvents() {
  const btnCheck = document.getElementById("btnCheckUpdate");
  if (btnCheck) btnCheck.onclick = triggerCheckUpdate;
  const btnInstall = document.getElementById("btnInstallUpdate");
  if (btnInstall) btnInstall.onclick = triggerInstallUpdate;
}

function renderUpdateCardInPlace() {
  const card = document.getElementById("appUpdateCard");
  if (!card) return;
  card.innerHTML = renderUpdateCardBody();
  wireUpdateCardEvents();
}

async function renderStats() {
  const leeches = await invoke("get_leech_words", { limit: 15 });

  document.getElementById("tab-stats").innerHTML = `
    <div class="grid-2">
      <div style="display:flex;flex-direction:column;gap:16px;">
        <div class="card" id="appUpdateCard">
          ${renderUpdateCardBody()}
        </div>

        <div class="card">
          <h3 style="font-size:16px;margin-bottom:6px;">Đồng bộ LAN Wi-Fi (PC ↔ Android)</h3>
          <p style="font-size:13px;color:var(--text-sec);margin-bottom:14px;">Đồng bộ trực tiếp qua mạng Wi-Fi nội bộ, không qua Internet, gộp lịch sử ôn tập FSRS không mất thẻ.</p>
          <div style="display:flex;gap:8px;margin-bottom:12px;">
            <button class="btn btn-primary" id="btnStartLan">${icon("sync")} ${state.syncServerAddr ? "Đang mở: " + state.syncServerAddr : "Mở cổng nhận đồng bộ"}</button>
            <button class="btn" id="btnStopLan">Tắt cổng</button>
          </div>
          <div style="display:flex;gap:8px;margin-bottom:12px;">
            <input class="input" id="peerAddrInput" placeholder="Nhập IP:Port của điện thoại (vd: 192.168.1.15:47890)" />
            <button class="btn btn-accent" id="btnSyncPeer">Đồng bộ ngay</button>
          </div>
          <div id="syncStatus" style="font-size:13px;color:var(--primary);font-weight:600;"></div>
          <hr style="border:none;border-top:1px solid var(--border);margin:16px 0;" />
          <div style="display:flex;gap:8px;flex-wrap:wrap;">
            <button class="btn btn-sm" id="btnExportBackup">${icon("download")} Xuất backup .nihongo</button>
            <button class="btn btn-sm" id="btnImportLegacy">${icon("upload")} Nhập user_progress.json cũ</button>
          </div>
        </div>
      </div>

      <div class="card">
        <h3 style="font-size:16px;margin-bottom:8px;">Leech Words (Từ hay quên)</h3>
        ${
          leeches.length === 0
            ? `<div style="color:var(--text-muted);padding:24px 0;">Chưa có từ hay quên nào (lapses >= 2).</div>`
            : leeches
                .map(
                  (w) => `<div style="display:flex;justify-content:space-between;padding:8px 0;border-bottom:1px solid var(--border);">
                    <div><strong class="jp">${esc(w.kanji)}</strong> <span class="jp" style="color:var(--text-muted);">(${esc(w.hiragana)})</span> — ${esc(w.meaning)}</div>
                    <span class="tag tag-accent">${w.lapses} lần quên</span>
                  </div>`
                )
                .join("")
        }
      </div>
    </div>
  `;

  wireUpdateCardEvents();

  document.getElementById("btnStartLan").onclick = async () => {
    state.syncServerAddr = await invoke("start_lan_sync_server", { port: 47890 });
    renderStats();
  };
  document.getElementById("btnStopLan").onclick = async () => {
    await invoke("stop_lan_sync_server");
    state.syncServerAddr = null;
    renderStats();
  };
  document.getElementById("btnSyncPeer").onclick = async () => {
    const addr = document.getElementById("peerAddrInput").value.trim();
    if (!addr) return;
    try {
      const res = await invoke("sync_with_peer", { peerAddr: addr });
      document.getElementById("syncStatus").textContent = `Đồng bộ thành công: cập nhật ${res.cards_updated} thẻ, thêm ${res.logs_added} lượt ôn!`;
      await refreshStats();
    } catch (e) {
      document.getElementById("syncStatus").textContent = `Lỗi đồng bộ: ${e}`;
    }
  };
  document.getElementById("btnExportBackup").onclick = async () => {
    const json = await invoke("export_backup_json");
    const blob = new Blob([json], { type: "application/json" });
    const a = document.createElement("a");
    a.href = URL.createObjectURL(blob);
    a.download = "nihongo_backup.nihongo";
    a.click();
  };
  document.getElementById("btnImportLegacy").onclick = () => {
    const inp = document.createElement("input");
    inp.type = "file";
    inp.accept = ".json,.nihongo";
    inp.onchange = async () => {
      const txt = await inp.files[0].text();
      if (inp.files[0].name.endsWith(".nihongo")) {
        await invoke("import_backup_json", { jsonStr: txt });
      } else {
        await invoke("import_legacy_progress_json", { jsonStr: txt });
      }
      await refreshStats();
      renderStats();
    };
    inp.click();
  };
}

/* ==================== SPOTLIGHT & HANDWRITING ==================== */
function openSpotlight() {
  const modal = document.getElementById("spotlightModal");
  modal.classList.add("open");
  const inp = document.getElementById("spotlightInput");
  inp.value = "";
  inp.focus();
  inp.oninput = async () => {
    const list = await invoke("search_vocab", { query: inp.value, lessonFilter: -1, statusFilter: 0, limit: 10 });
    document.getElementById("spotlightResults").innerHTML = list
      .map(
        (v) => `<div class="vocab-item" data-spid="${v.id}">
          <div class="vocab-item-top"><span class="vocab-kanji jp">${esc(v.kanji)}</span><span class="vocab-hira jp">${esc(v.hiragana)}</span></div>
          <div class="vocab-mean">${esc(v.meaning)}</div>
        </div>`
      )
      .join("");
    document.querySelectorAll("[data-spid]").forEach((el) => {
      el.onclick = () => {
        modal.classList.remove("open");
        state.selectedVocab = list.find((x) => x.id === el.dataset.spid);
        state.dictMode = "vocab";
        switchTab("dictionary");
      };
    });
  };
}

function openHandwritingModal() {
  const modal = document.getElementById("handwritingModal");
  modal.classList.add("open");
  state.hwStrokes = [];
  const canvas = document.getElementById("hwCanvas");
  const ctx = canvas.getContext("2d");
  const redraw = () => {
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    ctx.lineWidth = 6;
    ctx.lineCap = "round";
    ctx.strokeStyle = "#4F46E5";
    for (const s of state.hwStrokes) {
      if (s.length === 0) continue;
      ctx.beginPath();
      ctx.moveTo(s[0].x, s[0].y);
      for (let i = 1; i < s.length; i++) ctx.lineTo(s[i].x, s[i].y);
      ctx.stroke();
    }
  };
  const recognize = async () => {
    if (state.hwStrokes.length === 0) {
      document.getElementById("hwCandidates").innerHTML = "";
      return;
    }
    const cands = await invoke("recognize_handwriting", { strokes: state.hwStrokes, limit: 6 });
    document.getElementById("hwCandidates").innerHTML = cands
      .map(
        (c) => `<button class="btn" style="justify-content:space-between;" data-hwpick="${esc(c.kanji)}">
          <span class="jp" style="font-size:20px;font-weight:800;">${esc(c.kanji)}</span>
          <span>${esc(c.hanviet)} · ${(c.score * 100).toFixed(0)}%</span>
        </button>`
      )
      .join("");
    document.querySelectorAll("[data-hwpick]").forEach((b) => {
      b.onclick = () => {
        modal.classList.remove("open");
        state.searchQuery = b.dataset.hwpick;
        state.dictMode = "vocab";
        switchTab("dictionary");
      };
    });
  };
  let cur = null;
  canvas.onpointerdown = (e) => {
    cur = [{ x: e.offsetX, y: e.offsetY }];
    state.hwStrokes.push(cur);
  };
  canvas.onpointermove = (e) => {
    if (!cur) return;
    cur.push({ x: e.offsetX, y: e.offsetY });
    redraw();
  };
  canvas.onpointerup = () => {
    cur = null;
    recognize();
  };
  document.getElementById("btnHwUndo").onclick = () => {
    state.hwStrokes.pop();
    redraw();
    recognize();
  };
  document.getElementById("btnHwClear").onclick = () => {
    state.hwStrokes = [];
    redraw();
    recognize();
  };
  redraw();
}

/* ==================== INIT & SHORTCUTS ==================== */
async function bootstrap() {
  document.getElementById("icoSearchQuick").innerHTML = icon("search");
  applyTheme();
  document.getElementById("btnThemeToggle").onclick = () => {
    state.theme = state.theme === "dark" ? "light" : "dark";
    applyTheme();
  };
  document.getElementById("btnSpotlight").onclick = openSpotlight;
  document.getElementById("btnCloseSpotlight").onclick = () =>
    document.getElementById("spotlightModal").classList.remove("open");
  document.getElementById("btnCloseHw").onclick = () =>
    document.getElementById("handwritingModal").classList.remove("open");

  await listen("open-spotlight", openSpotlight);
  await listen("update-progress", (event) => {
    const p = event.payload || {};
    state.update.phase = p.stage || state.update.phase;
    state.update.downloaded = p.downloaded ?? state.update.downloaded;
    state.update.total = p.total ?? state.update.total;
    state.update.percent = p.percent ?? state.update.percent;
    state.update.message = p.message || state.update.message;
    if (state.activeTab === "stats") renderUpdateCardInPlace();
  });

  try {
    const vInfo = await invoke("get_app_version_info");
    if (vInfo?.version) {
      state.update.currentVersion = vInfo.version;
      const btnVer = document.getElementById("btnSidebarVersion");
      if (btnVer) btnVer.textContent = `v${vInfo.version}`;
    }
  } catch (_) {}

  const btnVer = document.getElementById("btnSidebarVersion");
  if (btnVer) {
    btnVer.onclick = async () => {
      await switchTab("stats");
      triggerCheckUpdate();
    };
  }

  window.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      document.getElementById("spotlightModal").classList.remove("open");
      document.getElementById("handwritingModal").classList.remove("open");
      return;
    }
    if (e.target.tagName === "INPUT" || e.target.tagName === "TEXTAREA") return;
    if (state.activeTab === "practice" && state.practiceMode === "flashcard") {
      if (e.code === "Space" || e.key === "Enter") {
        e.preventDefault();
        document.getElementById("fcCardEl")?.click();
      } else if (["1", "2", "3", "4"].includes(e.key)) {
        rateCurrentFlashcard(parseInt(e.key, 10));
      } else if (e.key.toLowerCase() === "r") {
        document.getElementById("btnFcShuffle")?.click();
      } else if (e.key.toLowerCase() === "s") {
        document.getElementById("btnFcFav")?.click();
      }
    }
  });

  await renderHome();
}

bootstrap();
