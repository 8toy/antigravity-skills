(() => {
  "use strict";

  /* ------------------------------------------------------------------------
     Theme toggle (Paper default / Ink dark)
     ------------------------------------------------------------------------ */
  const root = document.documentElement;
  const themeBtn = document.getElementById("theme-toggle");
  const metaTheme = document.getElementById("meta-theme-color");
  const savedTheme = localStorage.getItem("ag_theme");
  if (savedTheme === "ink" || savedTheme === "paper") {
    root.dataset.theme = savedTheme;
  } else if (window.matchMedia && window.matchMedia("(prefers-color-scheme: dark)").matches) {
    root.dataset.theme = "ink";
  }
  const syncThemeLabel = () => {
    const isInk = root.dataset.theme === "ink";
    themeBtn.textContent = isInk ? "Paper" : "Ink";
    if (metaTheme) metaTheme.setAttribute("content", isInk ? "#131210" : "#f4efe6");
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
  function esc(str) {
    return String(str).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
  }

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
      e.stopPropagation();
      copyText(copyBtn.getAttribute("data-copy"), copyBtn);
      return;
    }
    const targetBtn = e.target.closest("[data-copy-target]");
    if (targetBtn) {
      e.stopPropagation();
      const el = document.querySelector(targetBtn.getAttribute("data-copy-target"));
      if (el) copyText(el.textContent.trim(), targetBtn);
    }
  });

  /* ------------------------------------------------------------------------
     All 42 Real Skills — Verified Against Bundled SKILL.md Files
     ------------------------------------------------------------------------ */
  const SKILLS = [
    // YouTube (11)
    {
      cmd: "/yt-script", suite: "youtube", suiteLabel: "YouTube", tool: "ag-yt hookscore",
      desc: "Writes a full YouTube spoken script from a raw idea: scored hook options off 21 formulas plus retention beats marked [ON SCREEN].",
      input: "Topic, rough angle, target runtime",
      output: "Ranked hooks + full spoken script + visual beat cues",
      prompt: "/yt-script Panama Papers split verdict of 2026",
    },
    {
      cmd: "/yt-package", suite: "youtube", suiteLabel: "YouTube", tool: "ag-yt title",
      desc: "Writes and lints the title and thumbnail text as one pairing—checking desktop 60c cut, mobile 40c cut, vagueness, and word duplication.",
      input: "Topic or draft titles + thumbnail copy",
      output: "Scored pairings (0–100) + mobile feed truncation preview",
      prompt: "/yt-package lint title & thumbnail for my Panama Papers doc",
    },
    {
      cmd: "/yt-edit", suite: "youtube", suiteLabel: "YouTube", tool: "deadair.py",
      desc: "Turns a raw recording's transcript into an edit decision list (EDL)—flagging dead air, filler cues, and retakes with timecodes.",
      input: "Timestamped transcript (SRT / VTT / TXT)",
      output: "Cut list with exact timestamps to trim",
      prompt: "/yt-edit cut dead air and retakes from transcript.srt",
    },
    {
      cmd: "/yt-chapters", suite: "youtube", suiteLabel: "YouTube", tool: "chapters.py",
      desc: "Generates YouTube chapters from a transcript and validates them against YouTube's rules (starts at 00:00, ≥3 items, min spacing) so they render.",
      input: "Final transcript or beats timeline",
      output: "Validated copy-ready chapter block",
      prompt: "/yt-chapters build validated chapters from panama-papers.srt",
    },
    {
      cmd: "/yt-seo", suite: "youtube", suiteLabel: "YouTube", tool: "—",
      desc: "Writes the description, tags, and search-facing metadata aimed at the exact query a real viewer types.",
      input: "Final script or title + target keyword",
      output: "SEO description, lean tags, and 3 target search queries",
      prompt: "/yt-seo write description & tags for Panama Papers 2026 doc",
    },
    {
      cmd: "/yt-shorts", suite: "youtube", suiteLabel: "YouTube", tool: "—",
      desc: "Finds self-contained Shorts hiding inside a long-form video transcript and rewrites them with tight hooks.",
      input: "Long-form transcript or script",
      output: "Standalone 30–60s Shorts scripts with timestamps",
      prompt: "/yt-shorts pull 3 Shorts from this documentary script",
    },
    {
      cmd: "/yt-comment", suite: "youtube", suiteLabel: "YouTube", tool: "—",
      desc: "Drafts replies to YouTube comments in your voice, triaged by which comments are actually worth answering.",
      input: "Pasted batch of viewer comments",
      output: "Triaged list + voice-matched replies",
      prompt: "/yt-comment triage these comments and draft replies",
    },
    {
      cmd: "/yt-retention", suite: "youtube", suiteLabel: "YouTube", tool: "retention.py",
      desc: "Reads a YouTube Studio audience-retention CSV export, locates where viewers actually leave, and pinpoints what to change.",
      input: "YouTube Studio retention CSV export",
      output: "Drop-off cliff breakdown + script/pacing fixes",
      prompt: "/yt-retention analyze retention.csv and tell me why viewers left",
    },
    {
      cmd: "/yt-viral", suite: "youtube", suiteLabel: "YouTube", tool: "swipe.py",
      desc: "Ranks what is working right now in your niche by how far each video beat its own channel baseline, and names the formula.",
      input: "Niche video list / TSV metrics",
      output: "Outlier swipe file sorted by multiple + hook formulas",
      prompt: "/yt-viral rank this niche TSV by outlier multiple",
    },
    {
      cmd: "/yt-plan", suite: "youtube", suiteLabel: "YouTube", tool: "—",
      desc: "Plans a week or month of YouTube uploads—what to post, when, and in what order—sized to your actual capacity.",
      input: "Niche, upload capacity, goals",
      output: "Ordered upload calendar with packaging hooks",
      prompt: "/yt-plan plan 4 uploads this month for a history channel",
    },
    {
      cmd: "/yt-audit", suite: "youtube", suiteLabel: "YouTube", tool: "—",
      desc: "Audits a YouTube channel end to end—packaging, consistency, first 15 seconds—and finishes with the single highest-leverage fix.",
      input: "Channel URL/stats, recent titles & thumbs",
      output: "Full diagnostic ending in one priority fix",
      prompt: "/yt-audit audit my last 10 uploads and pick one fix",
    },

    // Instagram (13)
    {
      cmd: "/ig-reel", suite: "instagram", suiteLabel: "Instagram", tool: "ag-ig hookscore",
      desc: "Builds a Reel from a raw idea: hook options off 26 formulas, spoken script, on-screen text, and a timed beat sheet in your voice.",
      input: "Topic, target duration, voice notes",
      output: "Scored hooks + script + timed beat sheet (ag-ig beats)",
      prompt: "/ig-reel 45s Reel on AI agents in 2027",
    },
    {
      cmd: "/ig-caption", suite: "instagram", suiteLabel: "Instagram", tool: "ag-ig caption",
      desc: "Writes and lints the caption: first line surviving the 125-char '... more' cut, body, single CTA, search terms, and 5-hashtag cap.",
      input: "Reel/post summary + CTA keyword",
      output: "Truncation preview + READY/REVIEW lint report",
      prompt: "/ig-caption lint this caption with keyword 'PANAMA'",
    },
    {
      cmd: "/ig-human", suite: "instagram", suiteLabel: "Instagram", tool: "ag-ig humanize",
      desc: "Strips machine fingerprints—em dashes, 154 AI-slop terms, smart typography, invisible chars—and scores against a 5-check detector.",
      input: "Any draft script, caption, or post",
      output: "Cleaned text + diff report + 5-check human score",
      prompt: "/ig-human clean this draft and run detect",
    },
    {
      cmd: "/ig-carousel", suite: "instagram", suiteLabel: "Instagram", tool: "—",
      desc: "Builds an Instagram carousel: a cover that earns the swipe, slide-by-slide copy, and 1080×1350 layout guidance.",
      input: "Core lesson or listicle idea",
      output: "Slide-by-slide copy + visual specs (1080×1350)",
      prompt: "/ig-carousel turn this topic into an 8-slide carousel",
    },
    {
      cmd: "/ig-story", suite: "instagram", suiteLabel: "Instagram", tool: "—",
      desc: "Writes the day's frame-by-frame Instagram Stories sequence, sticker placement, and the CTA frame moving viewers into DMs.",
      input: "Daily goal, offer, or Reel promo",
      output: "Sequential story frames + sticker & DM funnel plan",
      prompt: "/ig-story write a 5-frame story funnel for my new Reel",
    },
    {
      cmd: "/ig-viral", suite: "instagram", suiteLabel: "Instagram", tool: "ag-ig swipe",
      desc: "Finds Reels outperforming their own accounts in your niche, ranks by outlier multiple, and names the hook formula.",
      input: "TSV export of niche reels & views",
      output: "Ranked outlier swipe file (Markdown / JSON)",
      prompt: "/ig-viral score this reels TSV and tag winning hooks",
    },
    {
      cmd: "/ig-profile", suite: "instagram", suiteLabel: "Instagram", tool: "rubric.json",
      desc: "Scores an Instagram profile out of 100 on a 12-part rubric and rewrites the parts losing points (name field, bio, link, highlights, pins).",
      input: "Current bio, handle, highlights, pinned grid",
      output: "100-pt scorecard + rewritten bio & pin strategy",
      prompt: "/ig-profile score my bio and rewrite weak sections",
    },
    {
      cmd: "/ig-plan", suite: "instagram", suiteLabel: "Instagram", tool: "—",
      desc: "Builds the weekly Instagram calendar: what to post, which format (Reel/carousel/Story), cadence, and who to engage with.",
      input: "Niche, posting days, audience goal",
      output: "Weekly schedule + daily engagement list",
      prompt: "/ig-plan build a 5-post weekly plan for a tech creator",
    },
    {
      cmd: "/ig-comment", suite: "instagram", suiteLabel: "Instagram", tool: "—",
      desc: "Writes thoughtful comments on other creators' posts and Reels (9 archetypes) that read like a person with an opinion, not a bot.",
      input: "Pasted post caption or transcript",
      output: "Natural comment options matching 9 archetypes",
      prompt: "/ig-comment draft 3 sharp comments on this creator's post",
    },
    {
      cmd: "/ig-reply", suite: "instagram", suiteLabel: "Instagram", tool: "—",
      desc: "Handles comments under your own Reels and posts—sorting which ones are worth answering and drafting voice-matched replies.",
      input: "Batch of comments under your post",
      output: "Priority triage + tailored reply drafts",
      prompt: "/ig-reply triage and reply to comments on my latest Reel",
    },
    {
      cmd: "/ig-dm", suite: "instagram", suiteLabel: "Instagram", tool: "—",
      desc: "Writes DMs designed for replies: keyword delivery, warm first messages to engaged viewers, collab pitches, and two follow-ups.",
      input: "Keyword/lead magnet or collab target",
      output: "Copy-ready DM + follow-up sequence",
      prompt: "/ig-dm write keyword delivery DM for 'PANAMA'",
    },
    {
      cmd: "/ig-repurpose", suite: "instagram", suiteLabel: "Instagram", tool: "—",
      desc: "Turns one long asset—YouTube video, podcast, livestream, newsletter, or blog—into a full week of Reels and carousels.",
      input: "Long transcript, article, or notes",
      output: "Week of Reel hooks + carousel outlines",
      prompt: "/ig-repurpose turn this 10-min YouTube script into 4 Reels",
    },
    {
      cmd: "/ig-audit", suite: "instagram", suiteLabel: "Instagram", tool: "—",
      desc: "Runs a post-mortem on published content—ranking which Reels worked by outlier multiple and sends/reach, and what to stop making.",
      input: "Recent post insights (reach, sends, saves)",
      output: "Performance ranking + keep/cut recommendations",
      prompt: "/ig-audit audit my last 12 Reels by sends per reach",
    },

    // Animations (16)
    {
      cmd: "/vox", suite: "animations", suiteLabel: "Animations", tool: "Playwright",
      desc: "Vox-style paper-collage explainer: desk with folded paper map, halftone B&W cut-outs, white scissor edges, red yarn, and highlighter.",
      input: "Topic, locations, or key facts",
      output: "Rendered 9:16 / 16:9 stop-motion collage MP4",
      prompt: "/vox map explainer: why planes avoid Tibet",
    },
    {
      cmd: "/breakdown", suite: "animations", suiteLabel: "Animations", tool: "Three.js",
      desc: "3D exploded-view device teardown on a dark studio backdrop—glass, screen, frame, board, and battery separate with leader lines.",
      input: "Device/product concept + callout labels",
      output: "Exploded 3D animated MP4",
      prompt: "/breakdown exploded teardown of a smartphone camera",
    },
    {
      cmd: "/anthropic", suite: "animations", suiteLabel: "Animations", tool: "Three.js",
      desc: "Quiet 'locked horizon' launch-film animation: one curved horizon stays locked in frame across procedural shader match-cuts.",
      input: "Launch line or conceptual arc",
      output: "Minimalist locked-horizon MP4",
      prompt: "/anthropic quiet horizon launch shot for an AI tool",
    },
    {
      cmd: "/dan-koe", suite: "animations", suiteLabel: "Animations", tool: "Canvas/GSAP",
      desc: "Minimal B&W branching line art: one white dot on pure black splits into a hairline tree with pulse ring and quiet caption.",
      input: "Short reflection or thesis statement",
      output: "High-contrast branching line-art MP4",
      prompt: "/dan-koe branching choices animation on consistency",
    },
    {
      cmd: "/graph", suite: "animations", suiteLabel: "Animations", tool: "GSAP",
      desc: "Minimal line-graph animation where a smooth line draws itself on clean white or black while one big statistic counts up in sync.",
      input: "Data series + headline figure",
      output: "Synced count-up chart MP4",
      prompt: "/graph animated line rising from 1.7 GB to 2.6 TB",
    },
    {
      cmd: "/kurzgesagt", suite: "animations", suiteLabel: "Animations", tool: "SVG/GSAP",
      desc: "Flat-vector space/science explainer: deep navy-purple cosmos, twinkling stars, side-lit flat planets, and clean rounded labels.",
      input: "Science/space concept + 2–4 labels",
      output: "Flat-vector explainer clip MP4",
      prompt: "/kurzgesagt orbital mechanics explainer shot",
    },
    {
      cmd: "/low-poly", suite: "animations", suiteLabel: "Animations", tool: "Three.js",
      desc: "PS1/N64-era retro low-poly 3D animation with chunky pixels, wobbly vertices, dithering, and classic yellow subtitles.",
      input: "Short retro story beat or dialogue",
      output: "Dithered low-poly 3D MP4",
      prompt: "/low-poly rainy bus stop at midnight with yellow caption",
    },
    {
      cmd: "/map-route", suite: "animations", suiteLabel: "Animations", tool: "Three.js",
      desc: "Clean 3D white city with parks and river where a colored route draws itself from A to B with pin drop and ETA card.",
      input: "Origin, destination, route label",
      output: "Isometric 3D route animation MP4",
      prompt: "/map-route animated commute across Munich center",
    },
    {
      cmd: "/minecraft", suite: "animations", suiteLabel: "Animations", tool: "Three.js",
      desc: "Blocky voxel build-it scene: roughly 165 blocks drop in with bounce to assemble a structure on a grassy hill.",
      input: "Voxel build concept",
      output: "Block-by-block 3D assembly MP4",
      prompt: "/minecraft cottage building itself on a sunrise hill",
    },
    {
      cmd: "/minimalistic-graphics", suite: "animations", suiteLabel: "Animations", tool: "Canvas/GSAP",
      desc: "Minimal B&W motion graphics: thin outlined steps rise one by one as a white dot hops upward into an orbiting payoff.",
      input: "Progress / milestone concept",
      output: "Stepping-dot motion graphic MP4",
      prompt: "/minimalistic-graphics 5 steps to shipping daily",
    },
    {
      cmd: "/ps2", suite: "animations", suiteLabel: "Animations", tool: "Three.js",
      desc: "Early-2000s PS2 open-world scene: soft low-res 3D, wet neon streets, HUD, wanted stars, and 'MISSION PASSED' overlay.",
      input: "Action/nostalgia beat + HUD text",
      output: "PS2-style street clip MP4",
      prompt: "/ps2 midnight neon mission passed sequence",
    },
    {
      cmd: "/roblox", suite: "animations", suiteLabel: "Animations", tool: "Three.js",
      desc: "Blocky rounded plastic character story with simple drawn faces, bright clean rooms, and punchy 1-word white captions.",
      input: "Short story/skit script",
      output: "3D blocky character reel MP4",
      prompt: "/roblox morning routine skit with 1-word captions",
    },
    {
      cmd: "/sims", suite: "animations", suiteLabel: "Animations", tool: "Three.js",
      desc: "2004 life-sim cutaway house seen from above with striped wallpaper, floating crystal plumbob, and glossy blue need bars.",
      input: "Relatable life/productivity scenario",
      output: "Cutaway life-sim MP4",
      prompt: "/sims burnout need bars dropping at 2am",
    },
    {
      cmd: "/stick-figure", suite: "animations", suiteLabel: "Animations", tool: "Canvas/GSAP",
      desc: "Bright 9:16 cartoon stick-figure explainer (30–45s) with thick outlines timed word-by-word to generated or supplied voiceover.",
      input: "Question or 30–45s spoken script",
      output: "Voice-synced stick-figure MP4",
      prompt: "/stick-figure explain how DNS works in 35 seconds",
    },
    {
      cmd: "/zach-d-films", suite: "animations", suiteLabel: "Animations", tool: "Three.js",
      desc: "9:16 3D cartoon 'what if' explainer short built entirely in Three.js with procedural characters, slow-mo impacts, and force ripples.",
      input: "Curious 'what if' question",
      output: "3D cartoon explainer short MP4",
      prompt: "/zach-d-films what happens if you stop blinking?",
    },
    {
      cmd: "/zach-3d-films", suite: "animations", suiteLabel: "Animations", tool: "Three.js",
      desc: "Direct alias of /zach-d-films for 9:16 3D cartoon 'what if' explainer shorts built in Three.js.",
      input: "Curious 'what if' question",
      output: "3D cartoon explainer short MP4",
      prompt: "/zach-3d-films what if Earth stopped spinning?",
    },

    // Film & Documentary Suites (2)
    {
      cmd: "lemo-opuscar", suite: "studio", suiteLabel: "Film & Doc", tool: "ag-lemo",
      desc: "Direct and produce short films entirely in code across 99 styles (oil painting, watercolor, ukiyo-e, satellite, archive edit). Also supports customizing or saving your own styles.",
      input: "Topic + named style (or let agent pick)",
      output: "TREATMENT.md, code frames, SRT, finished film MP4",
      prompt: "Make a 45s film in Watercolor Brush style about coffee",
    },
    {
      cmd: "docucast", suite: "studio", suiteLabel: "Film & Doc", tool: "Remotion",
      desc: "Layered story documentaries with decision gates at every step: painted plates, transparent cut-outs, blurred foregrounds, word-keyed camera tracks, and procedural SFX/music.",
      input: "Real event, founder, or history topic",
      output: "Data-driven Remotion project + synthesized audio + 4K/HD MP4",
      prompt: "Make a docucast documentary about the Panama Papers",
    },
  ];

  const SKILL_BY_CMD = Object.fromEntries(SKILLS.map((s) => [s.cmd, s]));

  /* ------------------------------------------------------------------------
     § 02 — Architectural Editorial Flowcharts (All 42 Skills Covered!)
     ------------------------------------------------------------------------ */
  const FLOW_DATA = {
    master: {
      vb: "0 0 1060 320",
      defaultNode: "m-yt",
      stages: [
        { x: 20,  text: "01 · Strategy" },
        { x: 215, text: "02 · Script & Hooks" },
        { x: 425, text: "03 · Visual Production" },
        { x: 660, text: "04 · Audio & Assembly" },
        { x: 865, text: "05 · Ship & Loop" },
      ],
      edges: [
        { d: "M 180 96 L 210 96" },
        { d: "M 180 198 L 210 198" },
        { d: "M 390 96 L 420 96" },
        { d: "M 390 198 L 405 198 L 405 96 L 420 96" },
        { d: "M 390 198 L 420 198" },
        { d: "M 625 96 L 655 96" },
        { d: "M 625 198 L 655 198" },
        { d: "M 830 96 L 860 96" },
        { d: "M 830 198 L 845 198 L 845 96 L 860 96" },
        { d: "M 830 198 L 860 198" },
        // Audit loop back to Strategy
        { d: "M 950 242 L 950 284 L 100 284 L 100 242", cls: "edge-loop" },
      ],
      labels: [
        { x: 525, y: 277, text: "AUDIT FEEDBACK LOOP  (yt-audit · yt-retention · ig-audit)" },
      ],
      nodes: [
        { id: "m-res-yt", x: 20, y: 58, w: 160, h: 76, kicker: "YouTube", title: "yt-viral / plan", sub: "Outliers & calendar",
          info: { title: "YouTube Strategy", tool: "swipe.py", input: "Niche TSV / capacity", output: "Outlier swipe file & upload plan", desc: "Start here before writing: rank videos beating their own channel baseline (yt-viral) and map a sustainable schedule (yt-plan).", copy: "/yt-viral" } },
        { id: "m-res-ig", x: 20, y: 160, w: 160, h: 76, kicker: "Instagram", title: "ig-profile / plan", sub: "100-pt bio & outliers", cli: true,
          info: { title: "Instagram Strategy", tool: "ag-ig swipe", input: "Handle, bio, niche TSV", output: "Profile rubric + weekly calendar", desc: "Audit bio conversion (ig-profile), rank niche outlier Reels (ig-viral), and plan formats + daily engagement (ig-plan).", copy: "/ig-viral" } },

        { id: "m-yt", x: 210, y: 58, w: 180, h: 76, kicker: "ag-yt · Rust", title: "yt-script + pkg", sub: "21 hooks · 100/100 lint", cli: true,
          info: { title: "YouTube Script & Package", tool: "ag-yt hookscore / title", input: "Topic + rough angle", output: "Scored hook, full script, title+thumb", desc: "Scores openings across 21 formulas (yt-script), then lints title & thumbnail copy together for desktop 60c, mobile 40c, and zero word overlap (yt-package).", copy: "/yt-script" } },
        { id: "m-ig", x: 210, y: 160, w: 180, h: 76, kicker: "ag-ig · Rust", title: "ig-reel + human", sub: "26 hooks · 154 slop", cli: true,
          info: { title: "Instagram Script & Clean", tool: "ag-ig hookscore / humanize", input: "Idea or raw draft", output: "Beat sheet + humanized script + caption", desc: "Drafts Reels/Carousels/Stories, strips AI fingerprints (ig-human), and checks the 125-char truncation cut & 5-hashtag cap (ig-caption).", copy: "/ig-reel" } },

        { id: "m-doc", x: 420, y: 58, w: 205, h: 76, kicker: "Suite · 16:9", title: "docucast / lemo", sub: "Plates, maps & 99 styles", cli: true,
          info: { title: "Documentary & Code Film", tool: "ag-lemo + Remotion", input: "Approved script & style choice", output: "Layered plates, real maps, style frames", desc: "Use docucast for layered archival documentaries with moving cameras, or lemo-opuscar for 99 pure-code film styles (oil, ukiyo-e, satellite, teardown).", copy: "lemo-opuscar" } },
        { id: "m-anim", x: 420, y: 160, w: 205, h: 76, kicker: "16 Skills · 9:16", title: "animation-skills", sub: "/vox · 3D · GSAP · stick",
          info: { title: "Code Animation Templates", tool: "Three.js · GSAP · Playwright", input: "Script beat or concept", output: "Code-rendered MP4 scenes (no video API)", desc: "Drop in /vox paper-collage maps, /breakdown teardowns, /graph count-ups, /kurzgesagt space shots, /stick-figure, or /zach-d-films 3D shorts.", copy: "/vox" } },

        { id: "m-post-yt", x: 655, y: 58, w: 175, h: 76, kicker: "Edit & SRT", title: "yt-edit + chapters", sub: "EDL · ag-lemo srt", cli: true,
          info: { title: "Edit, Subtitles & Chapters", tool: "deadair.py · ag-lemo srt", input: "Transcript SRT / voice beats", output: "Cut list, valid chapters, clean SRT", desc: "Cut dead air and retakes (yt-edit), generate validated 00:00 chapters (yt-chapters), and run 13.7× faster overlap/CPS SRT export (ag-lemo srt).", copy: "/yt-edit" } },
        { id: "m-post-ig", x: 655, y: 160, w: 175, h: 76, kicker: "Repurpose", title: "ig-repurpose + cap", sub: "Long → week of Reels", cli: true,
          info: { title: "Repurpose & Caption Lint", tool: "ag-ig caption", input: "Long YouTube script / podcast", output: "Shorts + Reels + linted captions", desc: "Cut long-form videos into standalone YouTube Shorts (yt-shorts) and a week of Reels/Carousels (ig-repurpose), linted with ag-ig caption.", copy: "/ig-repurpose" } },

        { id: "m-ship-yt", x: 860, y: 58, w: 175, h: 76, kicker: "Publish · YT", title: "yt-seo / retention", sub: "Tags · comments · audit",
          info: { title: "YouTube Publish & Audit", tool: "retention.py", input: "Final video + Studio CSV", output: "SEO pack, replies, cliff report", desc: "Publish with query-led descriptions & tags (yt-seo), triage replies (yt-comment), diagnose retention cliffs (yt-retention), and run yt-audit.", copy: "/yt-seo" } },
        { id: "m-ship-ig", x: 860, y: 160, w: 175, h: 76, kicker: "Publish · IG", title: "ig-dm / reply / audit", sub: "Comments · sends/reach",
          info: { title: "Instagram Engage & Audit", tool: "—", input: "Comments, keyword triggers, insights", output: "DM funnels, replies, keep/cut list", desc: "Engage peers (ig-comment), answer comments (ig-reply), run keyword DM delivery (ig-dm), and post-mortem by sends/reach (ig-audit).", copy: "/ig-dm" } },
      ],
    },

    youtube: {
      vb: "0 0 1060 330",
      defaultNode: "yt-script",
      stages: [
        { x: 20,  text: "01 · Research" },
        { x: 225, text: "02 · Script & Package" },
        { x: 445, text: "03 · Edit & Metadata" },
        { x: 665, text: "04 · Repurpose & Engage" },
        { x: 865, text: "05 · Analyze" },
      ],
      edges: [
        { d: "M 185 88 L 220 88" },
        { d: "M 185 186 L 202 186 L 202 88 L 220 88" },
        { d: "M 310 124 L 310 148" },
        { d: "M 400 88 L 440 88" },
        { d: "M 400 186 L 420 186 L 420 88 L 440 88" },
        { d: "M 530 124 L 530 144" },
        { d: "M 530 212 L 530 228" },
        { d: "M 620 88 L 660 88" },
        { d: "M 620 178 L 642 178 L 642 186 L 660 186" },
        { d: "M 830 88 L 860 88" },
        { d: "M 830 186 L 860 186" },
        { d: "M 947 124 L 947 148" },
        { d: "M 947 224 L 947 298 L 102 298 L 102 222", cls: "edge-loop" },
      ],
      labels: [
        { x: 525, y: 291, text: "ONE HIGHEST-LEVERAGE FIX FEEDS NEXT PLAN  (yt-audit → yt-plan)" },
      ],
      nodes: [
        { id: "yt-viral",    x: 20,  y: 52,  w: 165, h: 72, kicker: "swipe.py",     title: "/yt-viral",     sub: "Rank niche outliers" },
        { id: "yt-plan",     x: 20,  y: 150, w: 165, h: 72, kicker: "Calendar",     title: "/yt-plan",      sub: "Week/month upload order" },
        { id: "yt-script",   x: 220, y: 52,  w: 180, h: 72, kicker: "ag-yt · Rust", title: "/yt-script",    sub: "21 hooks + beat script", cli: true },
        { id: "yt-package",  x: 220, y: 148, w: 180, h: 72, kicker: "ag-yt · Rust", title: "/yt-package",   sub: "Title + thumb lint", cli: true },
        { id: "yt-edit",     x: 440, y: 52,  w: 180, h: 72, kicker: "deadair.py",   title: "/yt-edit",      sub: "EDL dead-air & retakes" },
        { id: "yt-chapters", x: 440, y: 144, w: 180, h: 68, kicker: "chapters.py",  title: "/yt-chapters",  sub: "Validated 00:00 rules" },
        { id: "yt-seo",      x: 440, y: 228, w: 180, h: 52, kicker: "Metadata",     title: "/yt-seo",       sub: "Desc, tags & 3 queries" },
        { id: "yt-shorts",   x: 660, y: 52,  w: 170, h: 72, kicker: "Vertical cut", title: "/yt-shorts",    sub: "Shorts from long video" },
        { id: "yt-comment",  x: 660, y: 150, w: 170, h: 72, kicker: "Community",    title: "/yt-comment",   sub: "Triage & reply drafts" },
        { id: "yt-retention",x: 860, y: 52,  w: 175, h: 72, kicker: "retention.py", title: "/yt-retention", sub: "CSV drop-off cliffs" },
        { id: "yt-audit",    x: 860, y: 148, w: 175, h: 76, kicker: "End-to-end",   title: "/yt-audit",     sub: "Single priority fix" },
      ],
    },

    instagram: {
      vb: "0 0 1060 355",
      defaultNode: "ig-reel",
      stages: [
        { x: 20,  text: "01 · Foundation" },
        { x: 215, text: "02 · Create Formats" },
        { x: 430, text: "03 · Lint & Humanize" },
        { x: 645, text: "04 · Engage & Funnel" },
        { x: 855, text: "05 · Scale & Audit" },
      ],
      edges: [
        { d: "M 180 78 L 210 78" },
        { d: "M 180 162 L 195 162 L 195 78 L 210 78" },
        { d: "M 180 246 L 195 246 L 195 162 L 210 162" },
        { d: "M 390 78 L 425 78" },
        { d: "M 390 162 L 408 162 L 408 78 L 425 78" },
        { d: "M 390 246 L 408 246 L 408 162 L 425 162" },
        { d: "M 512 114 L 512 128" },
        { d: "M 600 78 L 640 78" },
        { d: "M 600 164 L 620 164 L 620 162 L 640 162" },
        { d: "M 600 164 L 620 164 L 620 246 L 640 246" },
        { d: "M 815 78 L 850 78" },
        { d: "M 815 162 L 850 162" },
        { d: "M 940 198 L 940 318 L 100 318 L 100 282", cls: "edge-loop" },
      ],
      labels: [
        { x: 525, y: 311, text: "OUTLIER + SENDS/REACH LOOP  (ig-audit → ig-plan / ig-viral)" },
      ],
      nodes: [
        { id: "ig-profile",  x: 20,  y: 44,  w: 160, h: 68, kicker: "100-pt rubric", title: "/ig-profile",   sub: "Bio, pins & highlights" },
        { id: "ig-viral",    x: 20,  y: 128, w: 160, h: 68, kicker: "ag-ig · Rust",  title: "/ig-viral",     sub: "Outlier swipe TSV", cli: true },
        { id: "ig-plan",     x: 20,  y: 212, w: 160, h: 68, kicker: "Calendar",      title: "/ig-plan",      sub: "Weekly format cadence" },
        { id: "ig-reel",     x: 210, y: 44,  w: 180, h: 68, kicker: "ag-ig · Rust",  title: "/ig-reel",      sub: "26 hooks + beats", cli: true },
        { id: "ig-carousel", x: 210, y: 128, w: 180, h: 68, kicker: "1080×1350",     title: "/ig-carousel",  sub: "Cover + slide copy" },
        { id: "ig-story",    x: 210, y: 212, w: 180, h: 68, kicker: "DM Funnel",     title: "/ig-story",     sub: "Frames + stickers" },
        { id: "ig-human",    x: 425, y: 44,  w: 175, h: 70, kicker: "ag-ig · Rust",  title: "/ig-human",     sub: "154 slop + 5 checks", cli: true },
        { id: "ig-caption",  x: 425, y: 128, w: 175, h: 72, kicker: "ag-ig · Rust",  title: "/ig-caption",   sub: "125c cut + 5 tags", cli: true },
        { id: "ig-comment",  x: 640, y: 44,  w: 175, h: 68, kicker: "9 archetypes",  title: "/ig-comment",   sub: "On others' posts" },
        { id: "ig-reply",    x: 640, y: 128, w: 175, h: 68, kicker: "Own posts",     title: "/ig-reply",     sub: "Comment triage" },
        { id: "ig-dm",       x: 640, y: 212, w: 175, h: 68, kicker: "Outreach",      title: "/ig-dm",        sub: "Keyword & collab DMs" },
        { id: "ig-repurpose",x: 850, y: 44,  w: 180, h: 68, kicker: "Multiplier",    title: "/ig-repurpose", sub: "Long asset → week" },
        { id: "ig-audit",    x: 850, y: 128, w: 180, h: 70, kicker: "Post-mortem",   title: "/ig-audit",     sub: "Sends/reach ranking" },
      ],
    },

    animations: {
      vb: "0 0 1060 415",
      defaultNode: "/vox",
      stages: [
        { x: 20,  text: "Input" },
        { x: 195, text: "Track A · Editorial & Data" },
        { x: 405, text: "Track B · 3D & Product" },
        { x: 615, text: "Track C · Retro & Game Worlds" },
        { x: 845, text: "Output" },
      ],
      edges: [
        // Input fans cleanly into Track A, B, and C via top rail
        { d: "M 88 158 L 88 28 L 490 28 L 490 42" },
        { d: "M 490 28 L 700 28 L 700 42" },
        { d: "M 155 198 L 190 198" },
        // Track A, B, C drop cleanly into bottom collector rail -> MP4 Render
        { d: "M 280 370 L 280 392 L 940 392 L 940 238" },
        { d: "M 490 350 L 490 392", noArrow: true },
        { d: "M 700 350 L 700 392", noArrow: true },
      ],
      nodes: [
        { id: "a-in", x: 20, y: 158, w: 135, h: 80, kicker: "Concept", title: "Beat / Script", sub: "Topic, stats or VO", static: true },

        // Track A (6 skills)
        { id: "/vox",                   x: 190, y: 42,  w: 180, h: 48, kicker: "Collage",   title: "/vox",                   sub: "Paper map & yarn" },
        { id: "/graph",                 x: 190, y: 98,  w: 180, h: 48, kicker: "Data",      title: "/graph",                 sub: "Count-up line chart" },
        { id: "/kurzgesagt",            x: 190, y: 154, w: 180, h: 48, kicker: "Vector",    title: "/kurzgesagt",            sub: "Flat space explainer" },
        { id: "/dan-koe",               x: 190, y: 210, w: 180, h: 48, kicker: "Minimal",   title: "/dan-koe",               sub: "B&W branching tree" },
        { id: "/minimalistic-graphics", x: 190, y: 266, w: 180, h: 48, kicker: "Minimal",   title: "/minimalistic-graphics", sub: "Stepping dot orbit" },
        { id: "/stick-figure",          x: 190, y: 322, w: 180, h: 48, kicker: "2D + VO",   title: "/stick-figure",          sub: "Word-synced cartoon" },

        // Track B (5 skills)
        { id: "/breakdown",    x: 400, y: 42,  w: 180, h: 52, kicker: "Three.js", title: "/breakdown",    sub: "3D exploded teardown" },
        { id: "/anthropic",    x: 400, y: 106, w: 180, h: 52, kicker: "Shaders",  title: "/anthropic",    sub: "Locked-horizon film" },
        { id: "/map-route",    x: 400, y: 170, w: 180, h: 52, kicker: "3D Map",   title: "/map-route",    sub: "White city A→B ETA" },
        { id: "/zach-d-films", x: 400, y: 234, w: 180, h: 52, kicker: "3D Short", title: "/zach-d-films", sub: "'What if' slow-mo" },
        { id: "/zach-3d-films",x: 400, y: 298, w: 180, h: 52, kicker: "Alias",    title: "/zach-3d-films",sub: "Alias of zach-d-films" },

        // Track C (5 skills)
        { id: "/minecraft", x: 610, y: 42,  w: 180, h: 52, kicker: "Voxel",   title: "/minecraft", sub: "165-block build-it" },
        { id: "/low-poly",  x: 610, y: 106, w: 180, h: 52, kicker: "PS1/N64", title: "/low-poly",  sub: "Dithered retro 3D" },
        { id: "/ps2",       x: 610, y: 170, w: 180, h: 52, kicker: "2000s",   title: "/ps2",       sub: "Neon open-world HUD" },
        { id: "/roblox",    x: 610, y: 234, w: 180, h: 52, kicker: "Blocky",  title: "/roblox",    sub: "Character skit + 1-word" },
        { id: "/sims",      x: 610, y: 298, w: 180, h: 52, kicker: "2004",    title: "/sims",      sub: "Cutaway house + bars" },

        { id: "a-out", x: 845, y: 158, w: 190, h: 80, kicker: "Zero Video API", title: "MP4 Render", sub: "Playwright + ffmpeg", static: true },
      ],
    },

    studio: {
      vb: "0 0 1060 285",
      defaultNode: "lemo-opuscar",
      stages: [
        { x: 20,  text: "Track 1 · Lemo-Opuscar (99 Code-Directed Film Styles)" },
      ],
      edges: [
        { d: "M 190 82 L 220 82" },
        { d: "M 390 82 L 420 82" },
        { d: "M 605 82 L 635 82" },
        { d: "M 820 82 L 850 82" },
        { d: "M 190 212 L 220 212" },
        { d: "M 390 212 L 420 212" },
        { d: "M 605 212 L 635 212" },
        { d: "M 820 212 L 850 212" },
      ],
      labels: [
        { x: 20, y: 154, text: "TRACK 2 · DOCUCAST (LAYERED STORY DOCUMENTARIES · GATE AT EVERY DECISION)" },
      ],
      nodes: [
        // Lemo row
        { id: "lemo-opuscar", x: 20, y: 44, w: 170, h: 76, kicker: "Skill Trigger", title: "lemo-opuscar", sub: "Pick topic or style", cli: true },
        { id: "l-search", x: 220, y: 44, w: 170, h: 76, kicker: "ag-lemo · Rust", title: "ag-lemo search", sub: "99 styles (EN/中文)", cli: true,
          info: { title: "ag-lemo search", tool: "ag-lemo (1.1 MB)", input: "Keyword (e.g. 'paper', 'map')", output: "Matching style slugs & STYLE.md paths", desc: "Instant offline search over the embedded style index across English/Chinese names, slugs, uses, and taglines.", copy: 'ag-lemo search "paper"' } },
        { id: "l-new", x: 420, y: 44, w: 185, h: 76, kicker: "ag-lemo · Rust", title: "ag-lemo new", sub: "TREATMENT + build.sh", cli: true,
          info: { title: "ag-lemo new", tool: "ag-lemo new <slug> <dir>", input: "Style slug + output directory", output: "TREATMENT.md, index.html, build.sh", desc: "Scaffolds a complete runnable film project directory pre-wired to your chosen style spec.", copy: "ag-lemo new watercolor my-film" } },
        { id: "l-srt", x: 635, y: 44, w: 185, h: 76, kicker: "13.7× Faster", title: "ag-lemo srt", sub: "CPS & overlap check", cli: true,
          info: { title: "ag-lemo srt", tool: "ag-lemo srt --check", input: "cues.json timeline", output: "Byte-exact SRT + CPS/overlap warnings", desc: "Rust port of core/render/srt.py running in 4.3 ms vs Python 58.9 ms (13.7× speedup) with exact rounding parity.", copy: "ag-lemo srt cues.json out.srt --check" } },
        { id: "l-out", x: 850, y: 44, w: 185, h: 76, kicker: "Delivered", title: "Final Short Film", sub: "Pure-code MP4 + SRT", static: true },

        // Docucast row
        { id: "docucast", x: 20, y: 174, w: 170, h: 76, kicker: "Skill Trigger", title: "docucast", sub: "Topic → gate approvals" },
        { id: "d-assets", x: 220, y: 174, w: 170, h: 76, kicker: "Layers", title: "Plates & Cut-Outs", sub: "BG + FG + archival", static: true },
        { id: "d-audio", x: 420, y: 174, w: 185, h: 76, kicker: "Procedural Audio", title: "sfx.py + music.py", sub: "VO-keyed cues & bed", static: true },
        { id: "d-remotion", x: 635, y: 174, w: 185, h: 76, kicker: "Edit as Data", title: "Remotion Render", sub: "Camera tracks to words", static: true },
        { id: "d-out", x: 850, y: 174, w: 185, h: 76, kicker: "Delivered", title: "16:9 / 4K Doc", sub: "No flat slideshows", static: true },
      ],
    },
  };

  let activeFlow = "master";
  let selectedNodeId = FLOW_DATA.master.defaultNode;
  const flowBoard = document.getElementById("flow-board");
  const flowInspector = document.getElementById("flow-inspector");

  function resolveNodeInfo(node) {
    if (node.info) return node.info;
    const key = node.id.startsWith("/") ? node.id : (SKILL_BY_CMD["/" + node.id] ? "/" + node.id : node.id);
    const sk = SKILL_BY_CMD[key];
    if (sk) {
      return {
        title: sk.cmd,
        tool: sk.tool,
        input: sk.input,
        output: sk.output,
        desc: sk.desc,
        copy: sk.cmd,
      };
    }
    return { title: node.title, tool: node.kicker, input: "—", output: node.sub, desc: node.sub, copy: node.title };
  }

  function renderInspector(node) {
    const info = resolveNodeInfo(node);
    flowInspector.innerHTML = `
      <div class="flow-insp-col">
        <span class="lbl">Selected Node</span>
        <strong>${esc(info.title)}</strong>
        <div class="flow-insp-meta">Tool: ${esc(info.tool)}</div>
      </div>
      <div class="flow-insp-col">
        <span class="lbl">What It Does</span>
        <p>${esc(info.desc)}</p>
      </div>
      <div class="flow-insp-col">
        <span class="lbl">Input → Output</span>
        <p><strong>In:</strong> ${esc(info.input)}<br /><strong>Out:</strong> ${esc(info.output)}</p>
      </div>
      <div>
        <button class="copy-cmd-btn" type="button" data-copy="${esc(info.copy)}">Copy trigger</button>
      </div>`;
  }

  function renderFlow() {
    const spec = FLOW_DATA[activeFlow];
    if (!spec.nodes.some((n) => n.id === selectedNodeId && !n.static)) {
      selectedNodeId = spec.defaultNode;
    }

    const stagesSvg = (spec.stages || [])
      .map((s) => `<text x="${s.x}" y="16" class="stage-label">${esc(s.text)}</text>`)
      .join("");
    const labelsSvg = (spec.labels || [])
      .map((l) => `<text x="${l.x}" y="${l.y}" class="stage-label" ${l.x > 400 ? 'text-anchor="middle"' : ""}>${esc(l.text)}</text>`)
      .join("");
    const edgesSvg = (spec.edges || [])
      .map((e) => {
        const marker = e.noArrow ? "" : ` marker-end="url(#${e.cls === "edge-loop" ? "arrowLoop" : "arrow"})"`;
        return `<path d="${e.d}" class="${e.cls || "edge"}"${marker} />`;
      })
      .join("");
    const nodesSvg = spec.nodes
      .map((n) => {
        const cls = ["flow-node", n.cli ? "cli" : "", n.static ? "static" : "", n.id === selectedNodeId ? "selected" : ""]
          .filter(Boolean)
          .join(" ");
        const compact = n.h <= 56;
        return `<g class="${cls}" ${n.static ? "" : `data-node-id="${esc(n.id)}" role="button" tabindex="0"`}>
          <rect x="${n.x}" y="${n.y}" width="${n.w}" height="${n.h}" rx="3" />
          <text x="${n.x + 11}" y="${n.y + (compact ? 14 : 18)}" class="node-kicker">${esc(n.kicker)}</text>
          <text x="${n.x + 11}" y="${n.y + (compact ? 30 : 39)}" class="node-title">${esc(n.title)}</text>
          <text x="${n.x + 11}" y="${n.y + (compact ? 43 : 58)}" class="node-sub">${esc(n.sub)}</text>
        </g>`;
      })
      .join("");

    flowBoard.innerHTML = `<svg class="flow-svg" viewBox="${spec.vb}" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="${esc(activeFlow)} workflow flowchart">
      <defs>
        <marker id="arrow" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
          <path d="M 1 1 L 7 4 L 1 7" fill="none" stroke="var(--ink-muted)" stroke-width="1.3"/>
        </marker>
        <marker id="arrowLoop" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
          <path d="M 1 1 L 7 4 L 1 7" fill="none" stroke="var(--accent)" stroke-width="1.3"/>
        </marker>
      </defs>
      ${stagesSvg}
      ${labelsSvg}
      ${edgesSvg}
      ${nodesSvg}
    </svg>`;

    const activeNode = spec.nodes.find((n) => n.id === selectedNodeId) || spec.nodes[0];
    renderInspector(activeNode);
  }

  document.querySelectorAll(".flow-tab").forEach((tab) => {
    tab.addEventListener("click", () => {
      activeFlow = tab.getAttribute("data-flow");
      selectedNodeId = FLOW_DATA[activeFlow].defaultNode;
      document.querySelectorAll(".flow-tab").forEach((t) => {
        const isAct = t === tab;
        t.classList.toggle("active", isAct);
        t.setAttribute("aria-selected", String(isAct));
      });
      renderFlow();
    });
  });

  const selectFlowNode = (nodeEl) => {
    const id = nodeEl.getAttribute("data-node-id");
    if (!id) return;
    selectedNodeId = id;
    renderFlow();
  };
  flowBoard.addEventListener("click", (e) => {
    const node = e.target.closest("[data-node-id]");
    if (node) selectFlowNode(node);
  });
  flowBoard.addEventListener("keydown", (e) => {
    if (e.key === "Enter" || e.key === " ") {
      const node = e.target.closest("[data-node-id]");
      if (node) {
        e.preventDefault();
        selectFlowNode(node);
      }
    }
  });

  renderFlow();

  /* ------------------------------------------------------------------------
     § 03 — Catalog State & Expandable Skill Rows
     ------------------------------------------------------------------------ */
  let activeTab = "skills";
  let skillSuite = "all";
  let expandedCmd = null;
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

  function renderSkills() {
    const rows = SKILLS.filter((s) => {
      if (skillSuite !== "all" && s.suite !== skillSuite) return false;
      if (!query) return true;
      return `${s.cmd} ${s.suiteLabel} ${s.desc} ${s.tool} ${s.input} ${s.output}`.toLowerCase().includes(query);
    });
    skillsCount.textContent = `Showing ${rows.length} of ${SKILLS.length} skills · click any row for input, output & example prompt`;
    if (rows.length === 0) {
      skillsTbody.innerHTML = `<tr><td colspan="5"><div class="empty-state">No skills match “${esc(query)}”. Try clearing the filter.</div></td></tr>`;
      return;
    }
    skillsTbody.innerHTML = rows
      .map((s) => {
        const isOpen = expandedCmd === s.cmd;
        let html = `<tr class="skill-row${isOpen ? " expanded" : ""}" data-expand="${esc(s.cmd)}">
          <td><span class="skill-slug">${esc(s.cmd)}</span><span class="row-toggle">${isOpen ? "−" : "+"}</span></td>
          <td><span class="suite-tag">${esc(s.suiteLabel)}</span></td>
          <td>${esc(s.desc)}</td>
          <td><span class="tool-tag">${esc(s.tool)}</span></td>
          <td style="text-align:right"><button class="copy-cmd-btn" type="button" data-copy="${esc(s.cmd)}">Copy</button></td>
        </tr>`;
        if (isOpen) {
          html += `<tr class="detail-row"><td colspan="5">
            <div class="detail-grid">
              <div class="detail-cell"><span class="dt">Input</span><p>${esc(s.input)}</p></div>
              <div class="detail-cell"><span class="dt">Output</span><p>${esc(s.output)}</p></div>
              <div class="detail-cell"><span class="dt">Companion Tool</span><p class="mono">${esc(s.tool)}</p></div>
              <div class="detail-cell span-2"><span class="dt">Example Prompt</span><div class="detail-prompt"><span>${esc(s.prompt)}</span><button class="copy-cmd-btn" type="button" data-copy="${esc(s.prompt)}">Copy prompt</button></div></div>
            </div>
          </td></tr>`;
        }
        return html;
      })
      .join("");
  }

  skillsTbody.addEventListener("click", (e) => {
    if (e.target.closest("[data-copy]")) return;
    const row = e.target.closest("[data-expand]");
    if (!row) return;
    const cmd = row.getAttribute("data-expand");
    expandedCmd = expandedCmd === cmd ? null : cmd;
    renderSkills();
  });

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
     § 05 Benchmarks (Exact measured median timings, Linux x86_64)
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
     § 05 Terminal Specimen Switcher (Verbatim verified runs)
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
      cap: "1.1 MB binary · embedded style index",
      out: `$ ag-lemo check
  PASS  node       v22.23.5       (needs >= 20)
  WARN  ffmpeg     6.x            (recommended >= 7)
  PASS  python3    Python 3.12.16 (needs >= 3.11)
  PASS  uv         uv 0.13.9      (optional fast venv)
  INDEX 100 styles embedded in ag-lemo`,
    },
    "lemo-search": {
      cap: "instant EN / 中文 / slug lookup",
      out: `$ ag-lemo search "paper"
  comic-history     Comic History Cartoon (搞笑历史卡通)
  marker-paper      Marker on Paper (马克笔白纸速写)
  paper-lantern     Paper-cut Lightbox (纸雕灯影)
  paper-popup       Paper Pop-up Book (纸片立体书)
  papercut-red      Red Paper-cut (红色窗花剪纸)  ... (7 matches)`,
    },
    "ig-hook": {
      cap: "7.8 ms vs Python 75.3 ms (9.6× faster)",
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
     § 06 Install Command Switchers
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
     Fast Hero Media — Poster First, Optional/Idle Animated GIF Upgrade
     ------------------------------------------------------------------------ */
  const heroMedia = document.getElementById("hero-media");
  const gifToggle = document.getElementById("hero-gif-toggle");
  if (heroMedia && gifToggle) {
    let playingGif = false;
    const setHeroMode = (useGif) => {
      playingGif = useGif;
      heroMedia.src = useGif ? heroMedia.dataset.gif : heroMedia.dataset.poster;
      gifToggle.textContent = useGif ? "Still frame" : "Play GIF";
    };
    gifToggle.addEventListener("click", (e) => {
      e.stopPropagation();
      setHeroMode(!playingGif);
    });
    // Auto-upgrade to animated GIF only after initial paint on fast non-data-saver connections
    const conn = navigator.connection || navigator.mozConnection || navigator.webkitConnection;
    const slowConn = conn && (conn.saveData || ["slow-2g", "2g"].includes(conn.effectiveType));
    const reduced = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (!slowConn && !reduced) {
      window.addEventListener("load", () => {
        const upgrade = () => {
          if (playingGif) return;
          const pre = new Image();
          pre.onload = () => setHeroMode(true);
          pre.src = heroMedia.dataset.gif;
        };
        if ("requestIdleCallback" in window) {
          requestIdleCallback(upgrade, { timeout: 2500 });
        } else {
          setTimeout(upgrade, 1200);
        }
      }, { once: true });
    }
  }

  /* ------------------------------------------------------------------------
     Active Nav Sync, Desktop Floating Dock & Mobile Bottom Bar
     ------------------------------------------------------------------------ */
  const navLinks = Array.from(siteNav.querySelectorAll("a[href^='#']"));
  const mnavLinks = Array.from(document.querySelectorAll("[data-mnav]"));
  const allSections = Array.from(document.querySelectorAll("main section[id]"));
  const navDock = document.getElementById("nav-dock");
  const dockPrev = document.getElementById("dock-prev");
  const dockNext = document.getElementById("dock-next");
  const dockTop = document.getElementById("dock-top");
  const mnavTop = document.getElementById("mnav-top");
  let currentIdx = 0;

  const syncDockButtons = () => {
    if (!navDock) return;
    navDock.classList.toggle("visible", window.scrollY > 280);
    if (dockPrev) dockPrev.disabled = currentIdx <= 0;
    if (dockNext) dockNext.disabled = currentIdx >= allSections.length - 1;
  };

  const setActiveSection = (id) => {
    const hash = "#" + id;
    navLinks.forEach((l) => l.classList.toggle("active", l.getAttribute("href") === hash));
    mnavLinks.forEach((l) => l.classList.toggle("active", l.getAttribute("data-mnav") === hash));
    const idx = allSections.findIndex((s) => s.id === id);
    if (idx !== -1) currentIdx = idx;
    syncDockButtons();
  };

  if ("IntersectionObserver" in window && allSections.length) {
    const navIo = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) setActiveSection(entry.target.id);
        });
      },
      { rootMargin: "-30% 0px -60% 0px" }
    );
    allSections.forEach((s) => navIo.observe(s));
  }

  window.addEventListener("scroll", syncDockButtons, { passive: true });
  syncDockButtons();

  const jumpTo = (el) => el && el.scrollIntoView({ behavior: "smooth", block: "start" });
  if (dockPrev) dockPrev.addEventListener("click", () => jumpTo(allSections[Math.max(0, currentIdx - 1)]));
  if (dockNext) dockNext.addEventListener("click", () => jumpTo(allSections[Math.min(allSections.length - 1, currentIdx + 1)]));
  if (dockTop) dockTop.addEventListener("click", () => window.scrollTo({ top: 0, behavior: "smooth" }));
  if (mnavTop) mnavTop.addEventListener("click", () => window.scrollTo({ top: 0, behavior: "smooth" }));
})();

