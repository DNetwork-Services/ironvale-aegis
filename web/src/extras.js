const icons = [
  "M12 3v12M8 11l4 4 4-4M5 21h14", "M12 7v5l3 2M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18",
  "M3 12h18M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18M12 3c-5 5-5 13 0 18 5-5 5-13 0-18", "M4 4h16v16H4zM9 9l6 6M15 9l-6 6",
  "M12 3l8 3v6c0 5-4 8-8 9-4-1-8-4-8-9V6z", "M8 8h12v12H8zM4 16V4h12",
  "M12 3l10 18H2zM12 10v5M12 18v.5", "M6 3h9l4 4v14H6zM9 12h6M9 16h6",
];
const cards = document.querySelectorAll("#features article");
cards.forEach((card, i) => {
  card.insertAdjacentHTML("afterbegin", `<div class="ico"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="${icons[i % icons.length]}"/></svg></div>`);
  card.addEventListener("pointermove", (e) => {
    const r = card.getBoundingClientRect();
    card.style.setProperty("--x", `${e.clientX - r.left}px`);
    card.style.setProperty("--y", `${e.clientY - r.top}px`);
  });
});

const words = ["USB control", "Website blocking", "App blocking", "Port shield", "Duplicate finder", "Audit logs", "Works offline"];
const row = words.map((w) => `<span>${w}</span>`).join("");
document.querySelector("header.hero").insertAdjacentHTML("afterend", `<div class="ticker" aria-hidden="true"><div>${row.repeat(4)}</div></div>`);
