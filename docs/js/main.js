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

  // 3. GitHub releases + live changelog fetch
  const releaseMeta = document.getElementById("release-meta");
  const releaseDetail = document.getElementById("release-detail");
  const assetList = document.getElementById("asset-list");
  const btnSetup = document.getElementById("btn-setup");
  const btnPortable = document.getElementById("btn-portable");
  const changelogList = document.getElementById("changelog-list");

  const fmtSize = (b) => `${(b / (1024 * 1024)).toFixed(1)} MB`;
  const fmtDate = (iso) => {
    const d = new Date(iso);
    return Number.isNaN(d.getTime())
      ? ""
      : d.toLocaleDateString("en-GB", { day: "numeric", month: "short", year: "numeric" });
  };

  const renderReleaseChangelog = (releases) => {
    if (!changelogList || !Array.isArray(releases) || releases.length === 0) return;
    const published = releases.filter((rel) => !rel.draft);
    if (published.length === 0) return;

    changelogList.textContent = "";
    published.slice(0, 6).forEach((rel) => {
      const card = document.createElement("article");
      card.className = "changelog-card";

      const head = document.createElement("div");
      head.className = "changelog-head";

      const titleLink = document.createElement("a");
      titleLink.href = rel.html_url || "https://github.com/jojin1709/uniemu/releases";
      titleLink.target = "_blank";
      titleLink.rel = "noopener";
      const strong = document.createElement("strong");
      strong.textContent = rel.name || rel.tag_name || "Release";
      titleLink.appendChild(strong);

      const dateSpan = document.createElement("span");
      dateSpan.className = "changelog-date";
      const relDate = rel.published_at ? fmtDate(rel.published_at) : "";
      dateSpan.textContent = rel.prerelease ? `${relDate} · Pre-release` : relDate;

      head.appendChild(titleLink);
      head.appendChild(dateSpan);
      card.appendChild(head);

      const rawBody = (rel.body || "").trim();
      const lines = rawBody
        .split(/\r?\n/)
        .map((l) => l.trim())
        .filter((l) => l.startsWith("- ") || l.startsWith("* "))
        .map((l) => l.slice(2).replace(/\*\*([^*]+)\*\*/g, "$1").trim())
        .slice(0, 8);

      const ul = document.createElement("ul");
      if (lines.length > 0) {
        lines.forEach((txt) => {
          const li = document.createElement("li");
          li.textContent = txt;
          ul.appendChild(li);
        });
      } else {
        const li = document.createElement("li");
        li.textContent = rawBody
          ? rawBody.split(/\r?\n/)[0].slice(0, 220)
          : `Published ${rel.tag_name || "build"} via GitHub Actions.`;
        ul.appendChild(li);
      }
      card.appendChild(ul);
      changelogList.appendChild(card);
    });
  };

  fetch("https://api.github.com/repos/jojin1709/uniemu/releases?per_page=8")
    .then((r) => (r.ok ? r.json() : Promise.reject(r.status)))
    .then((releases) => {
      if (!Array.isArray(releases) || releases.length === 0) return;
      renderReleaseChangelog(releases);

      const data = releases.find((rel) => !rel.draft && !rel.prerelease) || releases[0];
      if (!data) return;
      const tag = data.tag_name || "v0.1.0";
      const dateStr = data.published_at ? fmtDate(data.published_at) : "";
      const assets = Array.isArray(data.assets) ? data.assets : [];
      const setup = assets.find((a) => /setup.*\.exe$/i.test(a.name));
      const zip = assets.find((a) => /portable.*\.zip$/i.test(a.name));

      if (releaseMeta) {
        const sz = setup ? ` · ${fmtSize(setup.size)}` : "";
        releaseMeta.textContent = `${tag}${sz} · Windows 10/11 64-bit`;
      }
      if (releaseDetail) {
        releaseDetail.textContent = dateStr ? `${tag} · Released ${dateStr}` : tag;
      }
      if (btnSetup && setup) btnSetup.href = setup.browser_download_url;
      if (btnPortable && zip) btnPortable.href = zip.browser_download_url;

      if (assetList && assets.length > 0) {
        assetList.innerHTML = "";
        assets.forEach((a) => {
          const li = document.createElement("li");
          const sha = a.digest ? ` · ${a.digest}` : "";
          li.textContent = `${a.name} — ${fmtSize(a.size)}${sha}`;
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
})();
