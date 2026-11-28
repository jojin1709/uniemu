(() => {
  // 1. Mobile navigation toggle
  const toggle = document.getElementById("menu-toggle");
  const mobileNav = document.getElementById("mobile-nav");
  if (toggle && mobileNav) {
    toggle.addEventListener("click", () => {
      const open = toggle.getAttribute("aria-expanded") === "true";
      toggle.setAttribute("aria-expanded", String(!open));
      mobileNav.hidden = open;
    });
    mobileNav.querySelectorAll("a").forEach((a) => {
      a.addEventListener("click", () => {
        toggle.setAttribute("aria-expanded", "false");
        mobileNav.hidden = true;
      });
    });
  }

  // 2. Subtle 200ms fade/translate-in for screenshots
  const shots = document.querySelectorAll(".shot-reveal");
  if ("IntersectionObserver" in window && !window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
    const io = new IntersectionObserver((entries) => {
      entries.forEach((entry) => {
        if (!entry.isIntersecting) return;
        entry.target.classList.add("visible");
        io.unobserve(entry.target);
      });
    }, { threshold: 0.1 });
    shots.forEach((el) => io.observe(el));
  } else {
    shots.forEach((el) => el.classList.add("visible"));
  }

  // 3. FAQ accordion
  document.querySelectorAll(".faq-q").forEach((btn) => {
    btn.addEventListener("click", () => {
      const open = btn.getAttribute("aria-expanded") === "true";
      btn.setAttribute("aria-expanded", String(!open));
      const panel = btn.nextElementSibling;
      if (panel) panel.hidden = open;
    });
  });

  // 4. Copy build commands
  const copyBtn = document.getElementById("copy-btn");
  const buildCmds = document.getElementById("build-cmds");
  if (copyBtn && buildCmds) {
    copyBtn.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(buildCmds.textContent || "");
        copyBtn.textContent = "Copied";
        setTimeout(() => { copyBtn.textContent = "Copy"; }, 1600);
      } catch {
        copyBtn.textContent = "Failed";
      }
    });
  }

  // 5. Latest GitHub Release fetch
  const heroMeta = document.getElementById("hero-release-meta");
  const releaseStatus = document.getElementById("release-status");
  const assetList = document.getElementById("asset-list");
  const btnSetup = document.getElementById("btn-setup");
  const btnPortable = document.getElementById("btn-portable");

  const fmtSize = (bytes) => `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  const fmtDate = (iso) => {
    const d = new Date(iso);
    return Number.isNaN(d.getTime())
      ? ""
      : d.toLocaleDateString("en-GB", { day: "numeric", month: "short", year: "numeric" });
  };

  fetch("https://api.github.com/repos/jojin1709/uniemu/releases/latest")
    .then((res) => (res.ok ? res.json() : Promise.reject(res.status)))
    .then((data) => {
      const tag = data.tag_name || "v0.1.0";
      const dateStr = data.published_at ? fmtDate(data.published_at) : "";
      const assets = Array.isArray(data.assets) ? data.assets : [];
      const setup = assets.find((a) => /setup.*\.exe$/i.test(a.name));
      const zip = assets.find((a) => /portable.*\.zip$/i.test(a.name));

      if (heroMeta) {
        const sz = setup ? ` · ${fmtSize(setup.size)}` : "";
        heroMeta.textContent = `${tag}${sz} · Windows 10/11`;
      }
      if (releaseStatus) {
        releaseStatus.textContent = dateStr ? `${tag} · Released ${dateStr}` : tag;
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
      if (releaseStatus) {
        releaseStatus.textContent = "Download the latest Windows build from GitHub Releases.";
      }
    });
})();
