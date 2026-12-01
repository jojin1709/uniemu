(() => {
  // 1. Copy build command
  const copyBtn = document.getElementById("copy-command");
  const buildCmd = document.getElementById("build-command");
  if (copyBtn && buildCmd) {
    copyBtn.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(buildCmd.textContent || "");
        copyBtn.textContent = "Copied";
        setTimeout(() => { copyBtn.textContent = "Copy"; }, 1600);
      } catch {
        copyBtn.textContent = "Failed";
      }
    });
  }

  // 2. Interactive screen switcher (#demo)
  const screens = {
    home: {
      title: "UniEmu — Home Dashboard",
      webp: "./assets/screens/home.webp",
      png: "./assets/screens/home.png",
      alt: "UniEmu Home Dashboard screenshot",
      caption: "Controller-first dashboard with animated selected tile, blurred backdrop, real emulator status, and bottom dock."
    },
    library: {
      title: "UniEmu — Library",
      webp: "./assets/screens/library.webp",
      png: "./assets/screens/library.png",
      alt: "UniEmu Library view with console filters, sorting, and search",
      caption: "Filter your scanned library by console, sort by recently played, most played, or A–Z, and search in real time."
    },
    emulators: {
      title: "UniEmu — Emulators & Game Folders",
      webp: "./assets/screens/emulators.webp",
      png: "./assets/screens/emulators.png",
      alt: "UniEmu Emulators configuration screen",
      caption: "Point UniEmu to shadPS4, Xenia, or custom emulator executables and manage scanned ROM folders."
    },
    options: {
      title: "UniEmu — Game Options",
      webp: "./assets/screens/options.webp",
      png: "./assets/screens/options.png",
      alt: "UniEmu Game Options modal",
      caption: "Star favorites, set per-game launch arguments, change cover art, or remove titles from your library."
    },
    welcome: {
      title: "UniEmu — First-Run Welcome",
      webp: "./assets/screens/welcome.webp",
      png: "./assets/screens/welcome.png",
      alt: "UniEmu First-Run Welcome screen",
      caption: "Clean first-launch welcome screen with a live 3-step setup checklist—no fake demo clutter."
    }
  };

  const tabs = document.querySelectorAll(".screen-tab");
  const demoWebp = document.getElementById("demo-webp");
  const demoPng = document.getElementById("demo-png");
  const demoTitle = document.getElementById("demo-win-title");
  const demoCaption = document.getElementById("demo-caption");

  tabs.forEach((tab) => {
    tab.addEventListener("click", () => {
      const key = tab.dataset.screen;
      const item = screens[key];
      if (!item) return;

      tabs.forEach((t) => {
        const active = t === tab;
        t.classList.toggle("active", active);
        t.setAttribute("aria-selected", String(active));
      });
      if (demoWebp) demoWebp.srcset = item.webp;
      if (demoPng) {
        demoPng.src = item.png;
        demoPng.alt = item.alt;
      }
      if (demoTitle) demoTitle.textContent = item.title;
      if (demoCaption) demoCaption.textContent = item.caption;
    });
  });

  // 3. GitHub repo stats, releases, + live CHANGELOG.md renderer
  const releaseMeta = document.getElementById("release-meta");
  const releaseDetail = document.getElementById("release-detail");
  const assetList = document.getElementById("asset-list");
  const btnSetup = document.getElementById("btn-setup");
  const btnPortable = document.getElementById("btn-portable");
  const changelogList = document.getElementById("changelog-list");
  const navStars = document.getElementById("nav-stars");
  const repoStats = document.getElementById("repo-stats");
  const statDownloads = document.getElementById("stat-downloads");
  const statStars = document.getElementById("stat-stars");

  const fmtSize = (b) => `${(b / (1024 * 1024)).toFixed(1)} MB`;
  const fmtDate = (iso) => {
    const d = new Date(iso);
    return Number.isNaN(d.getTime())
      ? ""
      : d.toLocaleDateString("en-GB", { day: "numeric", month: "short", year: "numeric" });
  };

  const appendFormattedBullet = (li, rawText) => {
    const m = rawText.match(/^\*\*([^*]+)\*\*:\s*(.*)$/);
    if (m) {
      const strong = document.createElement("strong");
      strong.textContent = m[1];
      li.appendChild(strong);
      li.appendChild(document.createTextNode(`: ${m[2]}`));
    } else {
      li.textContent = rawText.replace(/\*\*([^*]+)\*\*/g, "$1");
    }
  };

  const parseChangelogMd = (mdText) => {
    const entries = [];
    let current = null;
    mdText.split(/\r?\n/).forEach((line) => {
      const hdr = line.match(/^##\s+\[([^\]]+)\](?:\s*-\s*(.+))?$/);
      if (hdr) {
        if (current) entries.push(current);
        current = { version: hdr[1].trim(), date: (hdr[2] || "").trim(), bullets: [] };
        return;
      }
      if (current && /^-\s+/.test(line.trim())) {
        current.bullets.push(line.trim().slice(2).trim());
      }
    });
    if (current) entries.push(current);
    return entries.filter((e) => e.version.toLowerCase() !== "unreleased" && e.bullets.length > 0);
  };

  const renderChangelogCards = (entries, latestTag) => {
    if (!changelogList || !Array.isArray(entries) || entries.length === 0) return;
    changelogList.textContent = "";
    entries.slice(0, 6).forEach((entry, idx) => {
      const tag = entry.version.startsWith("v") ? entry.version : `v${entry.version}`;
      const card = document.createElement("article");
      card.className = "changelog-card";

      const head = document.createElement("div");
      head.className = "changelog-head";

      const titleLink = document.createElement("a");
      titleLink.className = "changelog-tag";
      titleLink.href = `https://github.com/jojin1709/uniemu/releases/tag/${tag}`;
      titleLink.target = "_blank";
      titleLink.rel = "noopener";
      titleLink.textContent = `UniEmu ${tag}`;

      if (idx === 0 || (latestTag && tag === latestTag)) {
        const badge = document.createElement("span");
        badge.className = "changelog-badge";
        badge.textContent = "Latest";
        titleLink.appendChild(badge);
      }

      const dateSpan = document.createElement("span");
      dateSpan.className = "changelog-date";
      dateSpan.textContent = entry.date || "";

      head.appendChild(titleLink);
      head.appendChild(dateSpan);
      card.appendChild(head);

      const ul = document.createElement("ul");
      entry.bullets.slice(0, 8).forEach((b) => {
        const li = document.createElement("li");
        appendFormattedBullet(li, b);
        ul.appendChild(li);
      });
      card.appendChild(ul);
      changelogList.appendChild(card);
    });
  };

  let latestPublishedTag = "";

  fetch("https://api.github.com/repos/jojin1709/uniemu")
    .then((r) => (r.ok ? r.json() : Promise.reject(r.status)))
    .then((repo) => {
      const stars = typeof repo.stargazers_count === "number" ? repo.stargazers_count : 0;
      if (navStars) {
        navStars.textContent = `★ ${stars.toLocaleString()}`;
        navStars.hidden = false;
      }
      if (statStars) {
        statStars.textContent = `★ ${stars.toLocaleString()} ${stars === 1 ? "star" : "stars"}`;
      }
      if (repoStats) repoStats.hidden = false;
    })
    .catch(() => {});

  fetch("https://api.github.com/repos/jojin1709/uniemu/releases?per_page=20")
    .then((r) => (r.ok ? r.json() : Promise.reject(r.status)))
    .then((releases) => {
      if (!Array.isArray(releases) || releases.length === 0) return;

      const totalDownloads = releases.reduce((sum, rel) => {
        const a = Array.isArray(rel.assets) ? rel.assets : [];
        return sum + a.reduce((s, item) => s + (item.download_count || 0), 0);
      }, 0);

      if (statDownloads) {
        statDownloads.textContent = `↓ ${totalDownloads.toLocaleString()} downloads`;
      }
      if (repoStats) repoStats.hidden = false;

      const data = releases.find((rel) => !rel.draft && !rel.prerelease) || releases[0];
      if (!data) return;
      const tag = data.tag_name || "v0.2.0";
      latestPublishedTag = tag;
      const dateStr = data.published_at ? fmtDate(data.published_at) : "";
      const assets = Array.isArray(data.assets) ? data.assets : [];
      const setup = assets.find((a) => /setup.*\.exe$/i.test(a.name));
      const zip = assets.find((a) => /portable.*\.zip$/i.test(a.name));

      if (releaseMeta) {
        const sz = setup ? ` · ${fmtSize(setup.size)}` : "";
        releaseMeta.textContent = `${tag}${sz} · Windows 10/11 64-bit`;
      }
      if (releaseDetail) {
        releaseDetail.textContent = dateStr
          ? `${tag} · Released ${dateStr} · ${totalDownloads.toLocaleString()} total downloads`
          : tag;
      }
      if (btnSetup && setup) btnSetup.href = setup.browser_download_url;
      if (btnPortable && zip) btnPortable.href = zip.browser_download_url;

      if (assetList && assets.length > 0) {
        assetList.innerHTML = "";
        assets.forEach((a) => {
          const li = document.createElement("li");
          const dl = typeof a.download_count === "number" ? ` · ${a.download_count.toLocaleString()} downloads` : "";
          const sha = a.digest ? ` · ${a.digest}` : "";
          li.textContent = `${a.name} — ${fmtSize(a.size)}${dl}${sha}`;
          assetList.appendChild(li);
        });
        assetList.hidden = false;
      }
    })
    .catch(() => {
      if (releaseDetail) {
        releaseDetail.textContent = "Download the latest Windows build directly from GitHub Releases.";
      }
    });

  fetch("https://raw.githubusercontent.com/jojin1709/uniemu/main/CHANGELOG.md")
    .then((r) => (r.ok ? r.text() : Promise.reject(r.status)))
    .then((md) => {
      const entries = parseChangelogMd(md);
      if (entries.length > 0) {
        renderChangelogCards(entries, latestPublishedTag);
      }
    })
    .catch(() => {});

  const walkthroughVideo = document.getElementById("walkthrough-video");
  const walkthroughCaption = document.getElementById("walkthrough-caption");
  if (walkthroughVideo) {
    let soundUnlocked = false;
    let unlockedAt = 0;
    const unlockSound = () => {
      if (soundUnlocked) return;
      soundUnlocked = true;
      unlockedAt = Date.now();
      walkthroughVideo.muted = false;
      walkthroughVideo.volume = 1;
      walkthroughVideo.play().catch(() => {});
      if (walkthroughCaption) {
        walkthroughCaption.textContent = "Walkthrough playing with voiceover & ambient audio — click video to mute/unmute.";
      }
    };
    document.addEventListener("pointerdown", unlockSound, { once: true, capture: true });
    document.addEventListener("keydown", unlockSound, { once: true, capture: true });
    walkthroughVideo.addEventListener("click", () => {
      if (!soundUnlocked) {
        unlockSound();
        return;
      }
      if (Date.now() - unlockedAt < 400) return;
      walkthroughVideo.muted = !walkthroughVideo.muted;
      if (walkthroughCaption) {
        walkthroughCaption.textContent = walkthroughVideo.muted
          ? "Walkthrough muted — click video to turn sound back on."
          : "Walkthrough playing with voiceover & ambient audio — click video to mute/unmute.";
      }
    });
  }
})();
