const DYNASTIES = [
  { name: "House of Habsburg", mono: "HA", group: "Europe", span: "1273 – 1918", count: 27 },
  { name: "House of Tudor", mono: "TU", group: "Europe", span: "1485 – 1603", count: 17 },
  { name: "House of Bourbon", mono: "BO", group: "Europe", span: "1589 – Present", count: 18 },
  { name: "House of Romanov", mono: "RO", group: "Europe", span: "1613 – 1918", count: 18 },
  { name: "British Monarchy", mono: "BR", group: "Europe", span: "1603 – Present", count: 19 },
  { name: "Mughal Empire", mono: "MU", group: "Asia", span: "1526 – 1857", count: 15 },
  { name: "Ming Dynasty", mono: "MI", group: "Asia", span: "1368 – 1644", count: 15 },
  { name: "Tokugawa Shogunate", mono: "TO", group: "Asia", span: "1603 – 1868", count: 13 },
  { name: "Julio-Claudian Dynasty", mono: "JC", group: "Ancient", span: "100 BCE – 68 CE", count: 16 },
  { name: "Ptolemaic Dynasty", mono: "PT", group: "Ancient", span: "305 – 30 BCE", count: 13 },
  { name: "Achaemenid Empire", mono: "AC", group: "Ancient", span: "550 – 330 BCE", count: 10 },
  { name: "House of Medici", mono: "ME", group: "Power", span: "1360 – 1743", count: 15 },
  { name: "House of Osman (Ottoman)", mono: "OT", group: "Power", span: "1299 – 1922", count: 13 },
  { name: "Greek Olympians", mono: "OL", group: "Mythology", span: "Mythic Era", count: 20 },
  { name: "Norse Aesir & Vanir", mono: "NA", group: "Mythology", span: "Mythic Era", count: 15 }
];

// Theme toggle (persisted)
const root = document.documentElement;
const savedTheme = localStorage.getItem("la-theme");
if (savedTheme === "light" || savedTheme === "dark") {
  root.setAttribute("data-theme", savedTheme);
}
document.getElementById("themeToggle")?.addEventListener("click", () => {
  const next = root.getAttribute("data-theme") === "dark" ? "light" : "dark";
  root.setAttribute("data-theme", next);
  localStorage.setItem("la-theme", next);
});

// Interactive Hero Showcase Tabs
const showcaseImg = document.getElementById("showcaseImg");
const showcaseCaption = document.getElementById("showcaseCaption");
const tabs = document.querySelectorAll(".showcase-tabs .tab");
tabs.forEach((tab) => {
  tab.addEventListener("click", () => {
    tabs.forEach((t) => t.classList.remove("active"));
    tab.classList.add("active");
    if (showcaseImg && showcaseCaption) {
      showcaseImg.style.opacity = "0.25";
      setTimeout(() => {
        showcaseImg.src = tab.dataset.src;
        showcaseImg.alt = tab.dataset.caption;
        showcaseCaption.textContent = tab.dataset.caption;
        showcaseImg.style.opacity = "1";
      }, 110);
    }
  });
});

// Lightbox modal
const lb = document.getElementById("lightbox");
const lbImg = document.getElementById("lbImg");
const lbCap = document.getElementById("lbCaption");
function openLightbox(src, caption) {
  if (!lb || !lbImg || !lbCap) return;
  lbImg.src = src;
  lbImg.alt = caption || "";
  lbCap.textContent = caption || "";
  lb.classList.add("open");
  lb.setAttribute("aria-hidden", "false");
}
function closeLightbox() {
  if (!lb) return;
  lb.classList.remove("open");
  lb.setAttribute("aria-hidden", "true");
}
document.getElementById("showcaseFrame")?.addEventListener("click", () => {
  openLightbox(showcaseImg.src, showcaseCaption.textContent);
});
document.querySelectorAll(".gallery-grid .shot").forEach((el) => {
  el.addEventListener("click", () => openLightbox(el.dataset.src, el.dataset.caption));
});
document.getElementById("lbClose")?.addEventListener("click", closeLightbox);
lb?.addEventListener("click", (e) => {
  if (e.target === lb) closeLightbox();
});
document.addEventListener("keydown", (e) => {
  if (e.key === "Escape") closeLightbox();
});

// Filterable Dynasty Browser
const dynastyGrid = document.getElementById("dynastyGrid");
function renderDynasties(group) {
  if (!dynastyGrid) return;
  const list = group === "All" ? DYNASTIES : DYNASTIES.filter((d) => d.group === group);
  dynastyGrid.innerHTML = list
    .map(
      (d) => `
      <div class="dyn-card">
        <div class="dyn-left">
          <div class="dyn-mono">${d.mono}</div>
          <div style="min-width:0">
            <div class="dyn-name">${d.name}</div>
            <div class="dyn-meta">${d.span}</div>
          </div>
        </div>
        <div class="dyn-count">${d.count} figures</div>
      </div>`
    )
    .join("");
}
renderDynasties("All");
document.querySelectorAll("#dynastyFilters .chip").forEach((chip) => {
  chip.addEventListener("click", () => {
    document.querySelectorAll("#dynastyFilters .chip").forEach((c) => c.classList.remove("active"));
    chip.classList.add("active");
    renderDynasties(chip.dataset.group);
  });
});

// Copy build snippet
document.getElementById("copyBuildBtn")?.addEventListener("click", async (e) => {
  const code = document.getElementById("buildCode")?.textContent || "";
  try {
    await navigator.clipboard.writeText(code);
    e.currentTarget.textContent = "Copied";
    setTimeout(() => (e.currentTarget.textContent = "Copy"), 1600);
  } catch {}
});

// Auto-update latest GitHub Release download URLs
fetch("https://api.github.com/repos/arianuri/LineageAtlas/releases/latest")
  .then((r) => (r.ok ? r.json() : null))
  .then((rel) => {
    if (!rel || !rel.tag_name) return;
    const lbl = document.getElementById("releaseLabel");
    if (lbl) lbl.textContent = `${rel.tag_name} · Native Rust + GPUI · Windows 11 Mica`;
    const setup = rel.assets?.find((a) => a.name.toLowerCase().includes("setup"));
    const portable = rel.assets?.find((a) => a.name.toLowerCase().includes("portable"));
    if (setup?.browser_download_url) {
      ["navDownloadBtn", "heroInstallerBtn", "dlInstallerBtn"].forEach((id) => {
        const el = document.getElementById(id);
        if (el) el.href = setup.browser_download_url;
      });
    }
    if (portable?.browser_download_url) {
      ["heroPortableBtn", "dlPortableBtn"].forEach((id) => {
        const el = document.getElementById(id);
        if (el) el.href = portable.browser_download_url;
      });
    }
  })
  .catch(() => {});
