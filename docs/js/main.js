(() => {
  const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  // 1. Navbar scroll blur & mobile menu
  const navbar = document.getElementById("navbar");
  const hamburger = document.getElementById("hamburger");
  const mobileMenu = document.getElementById("mobile-menu");

  window.addEventListener("scroll", () => {
    if (navbar) navbar.classList.toggle("scrolled", window.scrollY > 18);
  }, { passive: true });

  if (hamburger && mobileMenu) {
    hamburger.addEventListener("click", () => {
      const open = hamburger.getAttribute("aria-expanded") === "true";
      hamburger.setAttribute("aria-expanded", String(!open));
      mobileMenu.hidden = open;
    });
    mobileMenu.querySelectorAll("a").forEach((link) => {
      link.addEventListener("click", () => {
        hamburger.setAttribute("aria-expanded", "false");
        mobileMenu.hidden = true;
      });
    });
  }

  // 2. IntersectionObserver scroll reveal + stat count-up
  const revealEls = document.querySelectorAll(".reveal");
  const observer = new IntersectionObserver((entries) => {
    entries.forEach((entry, i) => {
      if (!entry.isIntersecting) return;
      entry.target.style.transitionDelay = reducedMotion ? "0ms" : `${Math.min(i * 45, 240)}ms`;
      entry.target.classList.add("visible");
      observer.unobserve(entry.target);
    });
  }, { threshold: 0.12 });
  revealEls.forEach((el) => observer.observe(el));

  const statObserver = new IntersectionObserver((entries) => {
    entries.forEach((entry) => {
      if (!entry.isIntersecting) return;
      const el = entry.target;
      const target = Number(el.dataset.target);
      const suffix = el.dataset.suffix || "";
      if (Number.isNaN(target)) return;
      if (reducedMotion || target === 0) {
        el.textContent = `${target}${suffix}`;
        statObserver.unobserve(el);
        return;
      }
      const start = performance.now();
      const duration = 900;
      const tick = (now) => {
        const t = Math.min((now - start) / duration, 1);
        el.textContent = `${Math.round(target * t)}${suffix}`;
        if (t < 1) requestAnimationFrame(tick);
      };
      requestAnimationFrame(tick);
      statObserver.unobserve(el);
    });
  }, { threshold: 0.4 });
  document.querySelectorAll(".stat-num[data-target]").forEach((el) => statObserver.observe(el));

  // 3. Mouse-follow glow on glass cards & 3D tilt on hero dashboard
  document.querySelectorAll(".glass-card").forEach((card) => {
    card.addEventListener("pointermove", (e) => {
      const rect = card.getBoundingClientRect();
      card.style.setProperty("--mx", `${e.clientX - rect.left}px`);
      card.style.setProperty("--my", `${e.clientY - rect.top}px`);
    });
  });

  const heroDash = document.getElementById("hero-dash");
  if (heroDash && !reducedMotion) {
    heroDash.addEventListener("pointermove", (e) => {
      const rect = heroDash.getBoundingClientRect();
      const rx = ((e.clientY - rect.top) / rect.height - 0.5) * -6;
      const ry = ((e.clientX - rect.left) / rect.width - 0.5) * 6;
      heroDash.style.transform = `rotateX(${rx.toFixed(2)}deg) rotateY(${ry.toFixed(2)}deg)`;
    });
    heroDash.addEventListener("pointerleave", () => {
      heroDash.style.transform = "rotateX(0deg) rotateY(0deg)";
    });
  }

  // 4. Auto-cycle hero dashboard tiles
  const tiles = Array.from(document.querySelectorAll("#dash-tiles .dash-tile[data-title]"));
  const dashTitle = document.getElementById("dash-title");
  const dashConsole = document.getElementById("dash-console");
  const dashMeta = document.getElementById("dash-meta");
  const dashBg = document.getElementById("dash-bg");
  let activeTile = 0;

  function selectTile(idx) {
    tiles.forEach((t, i) => t.classList.toggle("active", i === idx));
    const t = tiles[idx];
    if (!t) return;
    if (dashTitle) dashTitle.textContent = t.dataset.title || "";
    if (dashConsole) dashConsole.textContent = t.dataset.console || "";
    if (dashMeta) dashMeta.textContent = t.dataset.meta || "";
    if (dashBg && t.dataset.bg) dashBg.style.background = t.dataset.bg;
  }

  tiles.forEach((tile, idx) => {
    tile.addEventListener("click", () => {
      activeTile = idx;
      selectTile(idx);
    });
  });

  if (tiles.length > 0 && !reducedMotion) {
    setInterval(() => {
      activeTile = (activeTile + 1) % tiles.length;
      selectTile(activeTile);
    }, 3200);
  }

  // 5. Interactive preview tabs
  const previewTabs = document.querySelectorAll(".preview-tab");
  const previewPanes = document.querySelectorAll(".preview-pane");
  previewTabs.forEach((tab) => {
    tab.addEventListener("click", () => {
      const target = tab.dataset.screen;
      previewTabs.forEach((b) => {
        const active = b === tab;
        b.classList.toggle("active", active);
        b.setAttribute("aria-selected", String(active));
      });
      previewPanes.forEach((p) => p.classList.toggle("active", p.dataset.pane === target));
    });
  });

  // 6. Scroll-drawn SVG line in How It Works
  const stepsSection = document.getElementById("how-it-works");
  const stepsProgress = document.getElementById("steps-progress");
  if (stepsSection && stepsProgress && !reducedMotion) {
    window.addEventListener("scroll", () => {
      const rect = stepsSection.getBoundingClientRect();
      const progress = Math.min(Math.max((window.innerHeight - rect.top) / (rect.height + 160), 0), 1);
      stepsProgress.style.strokeDashoffset = String(Math.round(1000 * (1 - progress)));
    }, { passive: true });
  } else if (stepsProgress) {
    stepsProgress.style.strokeDashoffset = "0";
  }

  // 7. FAQ accordion
  document.querySelectorAll(".faq-q").forEach((btn) => {
    btn.addEventListener("click", () => {
      const expanded = btn.getAttribute("aria-expanded") === "true";
      btn.setAttribute("aria-expanded", String(!expanded));
      const answer = btn.nextElementSibling;
      if (answer) answer.hidden = expanded;
    });
  });

  // 8. Copy developer commands
  const copyBtn = document.getElementById("copy-cmds");
  const devCode = document.getElementById("dev-code");
  if (copyBtn && devCode) {
    copyBtn.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(devCode.textContent || "");
        copyBtn.textContent = "Copied!";
        setTimeout(() => { copyBtn.textContent = "Copy"; }, 1800);
      } catch {
        copyBtn.textContent = "Copy failed";
      }
    });
  }

  // 9. GitHub latest release fetch with graceful fallback
  const releaseMeta = document.getElementById("release-meta");
  const btnSetup = document.getElementById("btn-setup");
  const btnPortable = document.getElementById("btn-portable");

  fetch("https://api.github.com/repos/jojin1709/uniemu/releases/latest")
    .then((res) => (res.ok ? res.json() : Promise.reject(res.status)))
    .then((data) => {
      const assets = Array.isArray(data.assets) ? data.assets : [];
      const setup = assets.find((a) => /setup.*\.exe$/i.test(a.name));
      const zip = assets.find((a) => /portable.*\.zip$/i.test(a.name));
      const dateStr = data.published_at ? new Date(data.published_at).toLocaleDateString() : "";
      const fmtMb = (b) => `${(b / (1024 * 1024)).toFixed(1)} MB`;

      if (releaseMeta) {
        const sizeNote = setup ? ` · Setup ${fmtMb(setup.size)}` : "";
        releaseMeta.textContent = `${data.tag_name || "Latest"}${dateStr ? ` · Released ${dateStr}` : ""}${sizeNote}`;
      }
      if (btnSetup && setup) btnSetup.href = setup.browser_download_url;
      if (btnPortable && zip) btnPortable.href = zip.browser_download_url;
    })
    .catch(() => {
      if (releaseMeta) {
        releaseMeta.textContent = "Coming soon — download directly from GitHub Releases once published.";
      }
    });

  // 10. Lightweight hero particle canvas
  const canvas = document.getElementById("hero-particles");
  if (canvas && !reducedMotion) {
    const ctx = canvas.getContext("2d");
    const particles = Array.from({ length: 28 }, () => ({
      x: Math.random(),
      y: Math.random(),
      r: Math.random() * 1.6 + 0.6,
      vy: -(Math.random() * 0.0004 + 0.00015),
    }));
    const resize = () => {
      canvas.width = canvas.offsetWidth;
      canvas.height = canvas.offsetHeight;
    };
    resize();
    window.addEventListener("resize", resize, { passive: true });
    const draw = () => {
      if (!ctx) return;
      ctx.clearRect(0, 0, canvas.width, canvas.height);
      ctx.fillStyle = "rgba(90, 162, 255, 0.35)";
      for (const p of particles) {
        p.y += p.vy;
        if (p.y < 0) p.y = 1;
        ctx.beginPath();
        ctx.arc(p.x * canvas.width, p.y * canvas.height, p.r, 0, Math.PI * 2);
        ctx.fill();
      }
      requestAnimationFrame(draw);
    };
    requestAnimationFrame(draw);
  }

  // Footer year
  const yearEl = document.getElementById("year");
  if (yearEl) yearEl.textContent = String(new Date().getFullYear());
})();
