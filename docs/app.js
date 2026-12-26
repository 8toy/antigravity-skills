(() => {
  "use strict";

  /* ------------------------------------------------------------------------
     Theme toggle (Paper default / Ink dark)
     ------------------------------------------------------------------------ */
  const root = document.documentElement;
  const themeBtn = document.getElementById("theme-toggle");
  const savedTheme = localStorage.getItem("ag_theme");
  if (savedTheme === "ink" || savedTheme === "paper") {
    root.dataset.theme = savedTheme;
  }
  const syncThemeLabel = () => {
    themeBtn.textContent = root.dataset.theme === "ink" ? "Paper" : "Ink";
  };
  syncThemeLabel();
  themeBtn.addEventListener("click", () => {
    const next = root.dataset.theme === "ink" ? "paper" : "ink";
    root.dataset.theme = next;
    localStorage.setItem("ag_theme", next);
    syncThemeLabel();
  });

  /* ------------------------------------------------------------------------
     Mobile menu
     ------------------------------------------------------------------------ */
  const menuBtn = document.getElementById("menu-toggle");
  const siteNav = document.getElementById("site-nav");
  menuBtn.addEventListener("click", () => {
    const open = siteNav.classList.toggle("open");
    menuBtn.setAttribute("aria-expanded", String(open));
  });
  siteNav.querySelectorAll("a").forEach((a) => {
    a.addEventListener("click", () => {
      siteNav.classList.remove("open");
      menuBtn.setAttribute("aria-expanded", "false");
    });
  });

  /* ------------------------------------------------------------------------
     Clipboard helper
     ------------------------------------------------------------------------ */
  async function copyText(text, btn) {
    try {
      await navigator.clipboard.writeText(text);
    } catch {
      const ta = document.createElement("textarea");
      ta.value = text;
      ta.style.position = "fixed";
      ta.style.opacity = "0";
      document.body.appendChild(ta);
      ta.select();
      document.execCommand("copy");
      ta.remove();
    }
    const orig = btn.textContent;
    btn.textContent = "Copied";
    btn.classList.add("copied");
    window.setTimeout(() => {
      btn.textContent = orig;
      btn.classList.remove("copied");
    }, 1500);
  }

  document.addEventListener("click", (e) => {
    const copyBtn = e.target.closest("[data-copy]");
    if (copyBtn) {
      copyText(copyBtn.getAttribute("data-copy"), copyBtn);
      return;
    }
    const targetBtn = e.target.closest("[data-copy-target]");
    if (targetBtn) {
      const el = document.querySelector(targetBtn.getAttribute("data-copy-target"));
      if (el) copyText(el.textContent.trim(), targetBtn);
    }
  });

  /* ------------------------------------------------------------------------
     All 42 Real Skills
     ------------------------------------------------------------------------ */
  const SKILLS = [
    // YouTube (11)
    { cmd: "/yt-script", suite: "youtube", suiteLabel: "YouTube", desc: "Full spoken YouTube script with [ON SCREEN] beats and 21 hook formulas.", tool: "ag-yt hookscore" },
    { cmd: "/yt-package", suite: "youtube", suiteLabel: "YouTube", desc: "Title + thumbnail pairing linter checking desktop 60c, mobile 40c, and word overlap.", tool: "ag-yt title" },
    { cmd: "/yt-edit", suite: "youtube", suiteLabel: "YouTube", desc: "Turns a raw transcript into a dead-air and retake cut list (EDL).", tool: "deadair.py" },
    { cmd: "/yt-comment", suite: "youtube", suiteLabel: "YouTube", desc: "Comment triage and concise high-signal replies under videos.", tool: "—" },
    { cmd: "/yt-plan", suite: "youtube", suiteLabel: "YouTube", desc: "Weekly YouTube publishing and packaging calendar.", tool: "—" },
    { cmd: "/yt-viral", suite: "youtube", suiteLabel: "YouTube", desc: "Outlier ranking and niche swipe file for winning formats.", tool: "swipe.py" },
    { cmd: "/yt-retention", suite: "youtube", suiteLabel: "YouTube", desc: "Parses YouTube Studio retention CSVs to flag drop-off cliffs.", tool: "retention.py" },
    { cmd: "/yt-shorts", suite: "youtube", suiteLabel: "YouTube", desc: "Extracts standalone high-hook Shorts from long-form scripts.", tool: "—" },
    { cmd: "/yt-seo", suite: "youtube", suiteLabel: "YouTube", desc: "Copy-ready description, lean tag set, and target search queries.", tool: "—" },
    { cmd: "/yt-chapters", suite: "youtube", suiteLabel: "YouTube", desc: "Validates YouTube timestamp chapters starting at 00:00.", tool: "chapters.py" },
    { cmd: "/yt-audit", suite: "youtube", suiteLabel: "YouTube", desc: "Full channel diagnostic ending in one highest-leverage fix.", tool: "—" },

    // Instagram (13)
    { cmd: "/ig-reel", suite: "instagram", suiteLabel: "Instagram", desc: "Idea to Reel: 26 hook formulas, spoken script, on-screen text, and beat sheet.", tool: "ag-ig hookscore" },
    { cmd: "/ig-viral", suite: "instagram", suiteLabel: "Instagram", desc: "Niche outlier ranking and swipe file builder from TSV exports.", tool: "ag-ig swipe" },
    { cmd: "/ig-caption", suite: "instagram", suiteLabel: "Instagram", desc: "125-char truncation preview and 5-hashtag cap linter.", tool: "ag-ig caption" },
    { cmd: "/ig-carousel", suite: "instagram", suiteLabel: "Instagram", desc: "Cover, slide-by-slide copy, and 1080×1350 layout notes.", tool: "—" },
    { cmd: "/ig-story", suite: "instagram", suiteLabel: "Instagram", desc: "Daily Story sequence, stickers, and keyword DM funnel.", tool: "—" },
    { cmd: "/ig-profile", suite: "instagram", suiteLabel: "Instagram", desc: "100-point, 12-part rubric score with bio and pinned-grid rewrites.", tool: "rubric.json" },
    { cmd: "/ig-plan", suite: "instagram", suiteLabel: "Instagram", desc: "Weekly Reel/carousel calendar, cadence, and engagement list.", tool: "—" },
    { cmd: "/ig-human", suite: "instagram", suiteLabel: "Instagram", desc: "Strips invisible chars, smart quotes, and 154 AI-slop terms with scoring.", tool: "ag-ig humanize" },
    { cmd: "/ig-comment", suite: "instagram", suiteLabel: "Instagram", desc: "Thoughtful comments on other creators’ posts using 9 archetypes.", tool: "—" },
    { cmd: "/ig-reply", suite: "instagram", suiteLabel: "Instagram", desc: "Triage and replies for incoming comments on your own posts.", tool: "—" },
    { cmd: "/ig-dm", suite: "instagram", suiteLabel: "Instagram", desc: "Keyword delivery, warm intro messages, collab pitches, and follow-ups.", tool: "—" },
    { cmd: "/ig-repurpose", suite: "instagram", suiteLabel: "Instagram", desc: "Repurposes a long video, podcast, or newsletter into a week of Reels.", tool: "—" },
    { cmd: "/ig-audit", suite: "instagram", suiteLabel: "Instagram", desc: "Post-mortem ranked by outlier multiple and sends per reach.", tool: "—" },

    // Animations (16)
    { cmd: "/anthropic", suite: "animations", suiteLabel: "Animations", desc: "Locked-horizon match-cut launch film with procedural shader worlds.", tool: "Three.js" },
    { cmd: "/breakdown", suite: "animations", suiteLabel: "Animations", desc: "3D exploded-view device teardown with leader lines and part labels.", tool: "Three.js" },
    { cmd: "/dan-koe", suite: "animations", suiteLabel: "Animations", desc: "Minimal black-and-white branching line art with pulse ring and quiet caption.", tool: "Canvas/GSAP" },
    { cmd: "/graph", suite: "animations", suiteLabel: "Animations", desc: "Minimal line-graph drawing itself with a synced count-up figure.", tool: "GSAP" },
    { cmd: "/kurzgesagt", suite: "animations", suiteLabel: "Animations", desc: "Flat-vector science and space explainer with glowing planets and rounded labels.", tool: "SVG/GSAP" },
    { cmd: "/low-poly", suite: "animations", suiteLabel: "Animations", desc: "PS1/N64 retro low-poly 3D aesthetic with dithering and yellow captions.", tool: "Three.js" },
    { cmd: "/map-route", suite: "animations", suiteLabel: "Animations", desc: "Clean 3D white city with animated A-to-B route, pin drop, and ETA card.", tool: "Three.js" },
    { cmd: "/minecraft", suite: "animations", suiteLabel: "Animations", desc: "Blocky voxel build-it animation constructed block-by-block in 3D.", tool: "Three.js" },
    { cmd: "/minimalistic-graphics", suite: "animations", suiteLabel: "Animations", desc: "Minimal B&W outlined steps with hopping dot and orbiting motion.", tool: "Canvas/GSAP" },
    { cmd: "/ps2", suite: "animations", suiteLabel: "Animations", desc: "Early-2000s PS2 open-world scene with wet neon streets and HUD overlays.", tool: "Three.js" },
    { cmd: "/roblox", suite: "animations", suiteLabel: "Animations", desc: "Blocky rounded plastic character story with bright rooms and 1-word captions.", tool: "Three.js" },
    { cmd: "/sims", suite: "animations", suiteLabel: "Animations", desc: "2004 life-sim cutaway house, floating crystal, and glossy need bars.", tool: "Three.js" },
    { cmd: "/stick-figure", suite: "animations", suiteLabel: "Animations", desc: "9:16 cartoon stick-figure explainer timed word-by-word to voiceover.", tool: "Canvas/GSAP" },
    { cmd: "/vox", suite: "animations", suiteLabel: "Animations", desc: "Paper-collage map explainer with red yarn, push-pins, and highlighter sweep.", tool: "Playwright" },
    { cmd: "/zach-3d-films", suite: "animations", suiteLabel: "Animations", desc: "9:16 3D cartoon 'what if' explainer short (alias of zach-d-films).", tool: "Three.js" },
    { cmd: "/zach-d-films", suite: "animations", suiteLabel: "Animations", desc: "9:16 3D cartoon 'what if' explainer with slow-mo impacts and force ripple.", tool: "Three.js" },

    // Film & Documentary Suites (2)
    { cmd: "lemo-opuscar", suite: "studio", suiteLabel: "Film & Doc", desc: "Direct and render short films in 99 pure-code styles (oil, ukiyo-e, satellite, teardown).", tool: "ag-lemo" },
    { cmd: "docucast", suite: "studio", suiteLabel: "Film & Doc", desc: "Layered story documentaries with camera tracks keyed to spoken words + procedural audio.", tool: "Remotion" },
  ];

  /* ------------------------------------------------------------------------
     Catalog State & Rendering
     ------------------------------------------------------------------------ */
  let activeTab = "skills";
  let skillSuite = "all";
  let styleCat = "All";
  let query = "";
  let allStyles = [];

  const tabSkills = document.getElementById("tab-skills");
  const tabStyles = document.getElementById("tab-styles");
  const panelSkills = document.getElementById("panel-skills");
  const panelStyles = document.getElementById("panel-styles");
  const searchInput = document.getElementById("catalog-search");
  const searchClear = document.getElementById("search-clear");
  const skillFilters = document.getElementById("skill-filters");
  const skillsTbody = document.getElementById("skills-tbody");
  const skillsCount = document.getElementById("skills-count");
  const styleFilters = document.getElementById("style-filters");
  const stylesGrid = document.getElementById("styles-grid");
  const stylesCount = document.getElementById("styles-count");

  function setTab(next) {
    activeTab = next;
    const isSkills = next === "skills";
    tabSkills.setAttribute("aria-selected", String(isSkills));
    tabStyles.setAttribute("aria-selected", String(!isSkills));
    panelSkills.hidden = !isSkills;
    panelStyles.hidden = isSkills;
    searchInput.placeholder = isSkills
      ? "Search 42 skills, triggers, or tools…"
      : "Search 99 film styles (EN, 中文, slug, use)…";
    if (!isSkills && allStyles.length === 0) loadStyles();
    render();
  }

  tabSkills.addEventListener("click", () => setTab("skills"));
  tabStyles.addEventListener("click", () => setTab("styles"));

  searchInput.addEventListener("input", () => {
    query = searchInput.value.trim().toLowerCase();
    searchClear.classList.toggle("visible", query.length > 0);
    render();
  });

  searchClear.addEventListener("click", () => {
    searchInput.value = "";
    query = "";
    searchClear.classList.remove("visible");
    searchInput.focus();
    render();
  });

  const SUITE_BTNS = [
    { key: "all", label: "All · 42" },
    { key: "youtube", label: "YouTube · 11" },
    { key: "instagram", label: "Instagram · 13" },
    { key: "animations", label: "Animations · 16" },
    { key: "studio", label: "Film & Doc · 2" },
  ];

  function renderSkillFilters() {
    skillFilters.innerHTML = SUITE_BTNS.map(
      (b) => `<button class="filter-chip${skillSuite === b.key ? " active" : ""}" type="button" data-suite="${b.key}">${b.label}</button>`
    ).join("");
  }

  skillFilters.addEventListener("click", (e) => {
    const btn = e.target.closest("[data-suite]");
    if (!btn) return;
    skillSuite = btn.getAttribute("data-suite");
    renderSkillFilters();
    renderSkills();
  });

  function esc(str) {
    return String(str).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
  }

  function renderSkills() {
    const rows = SKILLS.filter((s) => {
      if (skillSuite !== "all" && s.suite !== skillSuite) return false;
      if (!query) return true;
      return `${s.cmd} ${s.suiteLabel} ${s.desc} ${s.tool}`.toLowerCase().includes(query);
    });
    skillsCount.textContent = `Showing ${rows.length} of ${SKILLS.length} skills`;
    if (rows.length === 0) {
      skillsTbody.innerHTML = `<tr><td colspan="5"><div class="empty-state">No skills match “${esc(query)}”. Try clearing the filter.</div></td></tr>`;
      return;
    }
    skillsTbody.innerHTML = rows
      .map(
        (s) => `<tr>
          <td><span class="skill-slug">${esc(s.cmd)}</span></td>
          <td><span class="suite-tag">${esc(s.suiteLabel)}</span></td>
          <td>${esc(s.desc)}</td>
          <td><span class="tool-tag">${esc(s.tool)}</span></td>
          <td style="text-align:right"><button class="copy-cmd-btn" type="button" data-copy="${esc(s.cmd)}">Copy</button></td>
        </tr>`
      )
      .join("");
  }

  async function loadStyles() {
    stylesCount.textContent = "Loading film styles from styles-data.json…";
    try {
      const res = await fetch("styles-data.json");
      if (!res.ok) throw new Error(res.statusText);
      allStyles = await res.json();
      renderStyleFilters();
      renderStyles();
    } catch {
      stylesCount.textContent = "Unable to load styles-data.json";
      stylesGrid.innerHTML = `<div class="empty-state" style="grid-column:1/-1">Open this site via GitHub Pages or a local HTTP server to browse the 99 Lemo-Opuscar film styles.</div>`;
    }
  }

  function renderStyleFilters() {
    const counts = {};
    allStyles.forEach((s) => {
      counts[s.category] = (counts[s.category] || 0) + 1;
    });
    const cats = ["All", ...Object.keys(counts).sort()];
    styleFilters.innerHTML = cats
      .map((c) => {
        const n = c === "All" ? allStyles.length : counts[c];
        return `<button class="filter-chip${styleCat === c ? " active" : ""}" type="button" data-cat="${esc(c)}">${esc(c)} · ${n}</button>`;
      })
      .join("");
  }

  styleFilters.addEventListener("click", (e) => {
    const btn = e.target.closest("[data-cat]");
    if (!btn) return;
    styleCat = btn.getAttribute("data-cat");
    renderStyleFilters();
    renderStyles();
  });

  function renderStyles() {
    if (!allStyles.length) return;
    const rows = allStyles.filter((s) => {
      if (styleCat !== "All" && s.category !== styleCat) return false;
      if (!query) return true;
      return `${s.slug} ${s.en} ${s.cn} ${s.category} ${s.film} ${s.line} ${(s.uses || []).join(" ")}`.toLowerCase().includes(query);
    });
    stylesCount.textContent = `Showing ${rows.length} of ${allStyles.length} film styles`;
    if (rows.length === 0) {
      stylesGrid.innerHTML = `<div class="empty-state" style="grid-column:1/-1">No film styles match “${esc(query)}”.</div>`;
      return;
    }
    stylesGrid.innerHTML = rows
      .map(
        (s) => `<article class="style-cell">
          <div>
            <div class="style-cat">${esc(s.category)}</div>
            <div class="style-head">
              <strong>${esc(s.en)}</strong>
              <span class="style-cn">${esc(s.cn)}</span>
            </div>
            <p class="style-line">${esc(s.line)}</p>
          </div>
          <div class="style-foot">
            <span>${esc(s.slug)}</span>
            <button class="copy-cmd-btn" type="button" data-copy="ag-lemo new ${esc(s.slug)} my-film">Copy CLI</button>
          </div>
        </article>`
      )
      .join("");
  }

  function render() {
    if (activeTab === "skills") renderSkills();
    else renderStyles();
  }

  // Ledger jump buttons
  document.querySelectorAll("[data-jump-suite]").forEach((btn) => {
    btn.addEventListener("click", () => {
      skillSuite = btn.getAttribute("data-jump-suite");
      setTab("skills");
      renderSkillFilters();
      renderSkills();
      document.getElementById("catalog").scrollIntoView({ behavior: "smooth" });
    });
  });

  document.querySelectorAll("[data-jump-tab='styles']").forEach((btn) => {
    btn.addEventListener("click", () => {
      setTab("styles");
      document.getElementById("catalog").scrollIntoView({ behavior: "smooth" });
    });
  });

  renderSkillFilters();
  renderSkills();

  /* ------------------------------------------------------------------------
     § 04 Benchmarks (Exact measured median timings, Linux x86_64)
     ------------------------------------------------------------------------ */
  const BENCH = [
    { name: "ag-lemo srt",      rust: 4.3,  py: 58.9, speedup: "13.7× faster" },
    { name: "ag-ig hookscore",  rust: 7.8,  py: 75.3, speedup: "9.6× faster" },
    { name: "ag-yt title",      rust: 5.1,  py: 49.3, speedup: "9.6× faster" },
    { name: "ag-ig caption",    rust: 9.9,  py: 64.7, speedup: "6.5× faster" },
    { name: "ag-ig beats",      rust: 12.4, py: 61.9, speedup: "5.0× faster" },
    { name: "ag-yt hookscore",  rust: 16.8, py: 53.6, speedup: "3.2× faster" },
    { name: "ag-ig detect",     rust: 54.2, py: 91.2, speedup: "1.7× faster" },
  ];

  const benchContainer = document.getElementById("bench-bars");
  const maxMs = 100;
  benchContainer.innerHTML = BENCH.map(
    (b) => `<div class="bench-row">
      <div class="bench-meta">
        <span class="bench-name">${b.name}</span>
        <span class="bench-speed">${b.speedup}</span>
      </div>
      <div class="bench-bars">
        <div class="bar-track">
          <div class="bar-fill rust" data-w="${(b.rust / maxMs * 100).toFixed(1)}%"></div>
          <span class="bar-val">${b.rust.toFixed(1)} ms</span>
        </div>
        <div class="bar-track">
          <div class="bar-fill py" data-w="${(b.py / maxMs * 100).toFixed(1)}%"></div>
          <span class="bar-val">${b.py.toFixed(1)} ms</span>
        </div>
      </div>
    </div>`
  ).join("");

  const animateBars = () => {
    benchContainer.querySelectorAll(".bar-fill").forEach((el) => {
      el.style.width = el.getAttribute("data-w");
    });
  };
  if ("IntersectionObserver" in window) {
    const io = new IntersectionObserver(
      (entries) => {
        if (entries.some((e) => e.isIntersecting)) {
          animateBars();
          io.disconnect();
        }
      },
      { threshold: 0.15 }
    );
    io.observe(benchContainer);
  } else {
    animateBars();
  }

  /* ------------------------------------------------------------------------
     § 04 Terminal Specimen Switcher (Verbatim verified runs)
     ------------------------------------------------------------------------ */
  const TERMS = {
    "yt-title": {
      cap: "5.1 ms vs Python 49.3 ms (9.6× faster · exact JSON)",
      out: `$ ag-yt title --title "The Panama Papers Split Verdict of 2026" \\
              --thumb "28 FREE. $83M."

  "The Panama Papers Split Verdict of 2026"
  39 chars   score 100/100
    ok   39 characters, inside the 60-character desktop cut
    ok   carries a concrete figure (2026)
    ok   thumbnail and title carry different words`,
    },
    "yt-hook": {
      cap: "16.8 ms vs Python 53.6 ms (21 embedded formulas)",
      out: `$ ag-yt hookscore --hook "Before you say the Panama Papers failed, why did 2026 cost two banks $83 million? Wait, in just 91 days, New York regulators hit them hard."

  ----------------------------------------------------------------
    SPECIFICITY  100  ####################
    ADDRESS       76  ###############
    STAKES        88  #################
    CURIOSITY     58  ###########
    BREVITY       86  #################
    VERDICT       72  STRONG
    formula      The Warning  (1 pattern matched)
    weakest      CURIOSITY - cut the half that answers itself`,
    },
    "lemo-check": {
      cap: "ag-lemo check · 1.1 MB binary · embedded 99-style index",
      out: `$ ag-lemo check
  PASS  node       v22.23.5       (needs >= 20)
  WARN  ffmpeg     6.x            (recommended >= 7)
  PASS  python3    Python 3.12.16 (needs >= 3.11)
  PASS  uv         uv 0.13.9      (optional fast venv)
  INDEX 100 styles embedded in ag-lemo`,
    },
    "lemo-search": {
      cap: "ag-lemo search · instant EN / 中文 / slug lookup",
      out: `$ ag-lemo search "paper"
  comic-history     Comic History Cartoon (搞笑历史卡通)
  marker-paper      Marker on Paper (马克笔白纸速写)
  paper-lantern     Paper-cut Lightbox (纸雕灯影)
  paper-popup       Paper Pop-up Book (纸片立体书)
  papercut-red      Red Paper-cut (红色窗花剪纸)  ... (7 matches)`,
    },
    "ig-hook": {
      cap: "ag-ig hookscore · 7.8 ms vs Python 75.3 ms (9.6× faster)",
      out: `$ ag-ig hookscore --hook "Stop using AI like a 2024 chatbot before 2027 starts."

  LENGTH       100.0  ####################
  SPECIFICITY  100.0  ####################
  STAKES       100.0  ####################
  FRONTLOAD    100.0  ####################
  ADDRESS       90.0  ##################
  VERDICT       94.8  STRONG  (7.8 ms)`,
    },
  };

  const termOut = document.getElementById("term-output");
  const termCap = document.getElementById("term-caption");
  const setTerm = (key) => {
    termOut.textContent = TERMS[key].out;
    termCap.textContent = TERMS[key].cap;
    document.querySelectorAll(".term-tab").forEach((t) => {
      t.classList.toggle("active", t.getAttribute("data-term") === key);
    });
  };
  document.querySelectorAll(".term-tab").forEach((t) => {
    t.addEventListener("click", () => setTerm(t.getAttribute("data-term")));
  });
  setTerm("yt-title");

  /* ------------------------------------------------------------------------
     § 05 Install Command Switchers
     ------------------------------------------------------------------------ */
  const INSTALL_MODES = {
    base: `git clone https://github.com/8toy/antigravity-skills.git ~/antigravity-skills
cd ~/antigravity-skills
bash install.sh`,
    rust: `git clone https://github.com/8toy/antigravity-skills.git ~/antigravity-skills
cd ~/antigravity-skills
bash install.sh --rust    # builds ag-ig, ag-yt & ag-lemo`,
    full: `git clone https://github.com/8toy/antigravity-skills.git ~/antigravity-skills
cd ~/antigravity-skills
bash install.sh --rust --lemo-deps --animation-setup --docucast-check`,
  };
  const installCmd = document.getElementById("install-cmd");
  document.querySelectorAll("[data-install-mode]").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll("[data-install-mode]").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      installCmd.textContent = INSTALL_MODES[btn.getAttribute("data-install-mode")];
    });
  });

  const AGENT_MODES = {
    claude: `bash install.sh
# Symlinks all 42 skills into ~/.claude/skills/`,
    custom: `SKILLS_DIR="/path/to/your/agent/skills" bash install.sh
# Works for Antigravity, Codex, Cursor, Windsurf`,
    voices: `cp ~/antigravity-skills/instagram-skills/templates/voice.md ~/.claude/instagram/voice.md
cp ~/antigravity-skills/youtube-skills/templates/voice.md ~/.claude/youtube/voice.md`,
  };
  const agentCmd = document.getElementById("agent-cmd");
  document.querySelectorAll("[data-agent]").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll("[data-agent]").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      agentCmd.textContent = AGENT_MODES[btn.getAttribute("data-agent")];
    });
  });

  /* ------------------------------------------------------------------------
     Lightbox Modal
     ------------------------------------------------------------------------ */
  const lb = document.getElementById("lightbox");
  const lbImg = document.getElementById("lightbox-img");
  const lbText = document.getElementById("lightbox-text");
  const lbClose = document.getElementById("lightbox-close");

  const closeLb = () => {
    lb.classList.remove("open");
    lbImg.src = "";
    document.body.style.overflow = "";
  };

  document.addEventListener("click", (e) => {
    const trigger = e.target.closest("[data-lightbox]");
    if (!trigger) return;
    lbImg.src = trigger.getAttribute("data-lightbox");
    lbImg.alt = trigger.getAttribute("data-caption") || "";
    lbText.textContent = trigger.getAttribute("data-caption") || "";
    lb.classList.add("open");
    document.body.style.overflow = "hidden";
  });

  lbClose.addEventListener("click", closeLb);
  lb.addEventListener("click", (e) => {
    if (e.target === lb) closeLb();
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && lb.classList.contains("open")) closeLb();
  });

  /* ------------------------------------------------------------------------
     Active nav indicator on scroll
     ------------------------------------------------------------------------ */
  const navLinks = Array.from(siteNav.querySelectorAll("a[href^='#']"));
  if ("IntersectionObserver" in window && navLinks.length) {
    const sections = navLinks.map((a) => document.querySelector(a.getAttribute("href"))).filter(Boolean);
    const navIo = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) {
            const id = "#" + entry.target.id;
            navLinks.forEach((l) => l.classList.toggle("active", l.getAttribute("href") === id));
          }
        });
      },
      { rootMargin: "-35% 0px -55% 0px" }
    );
    sections.forEach((s) => navIo.observe(s));
  }
})();
