const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
const add = (tag, cls) => { const el = document.createElement(tag); el.className = cls; el.setAttribute("aria-hidden", "true"); document.body.prepend(el); return el; };

if (!still) {
  // Warp-speed star field.
  const cv = add("canvas", "");
  cv.id = "net";
  const g = cv.getContext("2d");
  const size = () => { cv.width = innerWidth; cv.height = innerHeight; };
  size(); addEventListener("resize", size);
  const make = () => ({ x: Math.random() * 2 - 1, y: Math.random() * 2 - 1, z: 1 });
  const stars = Array.from({ length: 180 }, () => ({ ...make(), z: Math.random() }));
  (function draw() {
    g.clearRect(0, 0, cv.width, cv.height);
    for (const s of stars) {
      const old = s.z;
      s.z -= .004;
      if (s.z <= .05) Object.assign(s, make());
      else {
        const at = (z) => [cv.width / 2 + (s.x / z) * cv.width / 4, cv.height / 2 + (s.y / z) * cv.height / 4];
        g.strokeStyle = `rgba(103,232,249,${1 - s.z})`;
        g.beginPath(); g.moveTo(...at(old)); g.lineTo(...at(s.z)); g.stroke();
      }
    }
    requestAnimationFrame(draw);
  })();

  add("div", "floor");
  const orb = add("div", "orb");
  addEventListener("pointermove", (e) => { orb.style.transform = `translate(${e.clientX}px, ${e.clientY}px)`; });

  // Cards tilt towards the pointer.
  document.querySelectorAll("article, .app").forEach((el) => {
    el.addEventListener("pointermove", (e) => {
      const r = el.getBoundingClientRect();
      const x = (e.clientX - r.left) / r.width - .5, y = (e.clientY - r.top) / r.height - .5;
      const k = el.classList.contains("app") ? 6 : 12;
      el.style.transform = `perspective(900px) rotateX(${-y * k}deg) rotateY(${x * k}deg)`;
    });
    el.addEventListener("pointerleave", () => { el.style.transform = ""; });
  });

  // Section titles decrypt as they come into view.
  const io = new IntersectionObserver((entries) => entries.forEach((en) => {
    if (!en.isIntersecting) return;
    const el = en.target, text = el.textContent;
    io.unobserve(el);
    el.setAttribute("aria-label", text);
    let n = 0;
    const timer = setInterval(() => {
      el.textContent = [...text].map((c, i) => (i < n || c === " " ? c : "01#$%&<>"[Math.floor(Math.random() * 8)])).join("");
      if (n++ >= text.length) clearInterval(timer);
    }, 40);
  }));
  document.querySelectorAll("h2").forEach((h) => io.observe(h));
}
