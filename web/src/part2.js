(() => {
  const cv = document.getElementById("defend"), g = cv.getContext("2d");
  const names = ["Unknown USB", "Port 445", "RDP 3389", "Blocked site", "Unwanted app", "Telnet 23"];
  const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const cx = 450, cy = 240, R = 130;
  const spawn = (i) => ({ a: Math.random() * Math.PI * 2, d: 300 + Math.random() * 260, name: names[i % names.length], hit: 0 });
  const threats = Array.from({ length: 6 }, (_, i) => spawn(i));
  const shield = new Path2D("M24 3 43 10v14c0 11-8 18-19 21C13 42 5 35 5 24V10z");
  const lock = new Path2D("M17 23h14v11H17z M20 23v-4a4 4 0 0 1 8 0v4");
  const ring = (r, color, width) => { g.strokeStyle = color; g.lineWidth = width; g.beginPath(); g.arc(cx, cy, r, 0, Math.PI * 2); g.stroke(); };
  let blocked = 0, time = 0;
  function frame() {
    time += .016;
    g.clearRect(0, 0, 900, 480);
    [70, R, 190].forEach(r => ring(r, "#22d3ee33", 1));
    const sweep = g.createConicGradient(time * 1.6, cx, cy);
    sweep.addColorStop(0, "#22d3ee55"); sweep.addColorStop(.18, "transparent"); sweep.addColorStop(1, "transparent");
    g.fillStyle = sweep; g.beginPath(); g.arc(cx, cy, 190, 0, Math.PI * 2); g.fill();
    g.setLineDash([14, 10]); g.lineDashOffset = -time * 40; ring(R, "#22d3ee", 2); g.setLineDash([]);
    threats.forEach((t, i) => {
      if (t.hit) {
        t.hit += .025;
        ring.call(null, R, `rgba(239,68,68,${Math.max(0, .5 - t.hit / 2)})`, 6);
      } else if ((t.d -= 1.5) <= R) { t.hit = .001; blocked++; }
      const x = cx + Math.cos(t.a) * t.d * 1.3, y = cy + Math.sin(t.a) * t.d * .8;
      const bx = cx + Math.cos(t.a) * R, by = cy + Math.sin(t.a) * R;
      g.font = "600 14px Sora, sans-serif"; g.textAlign = "center";
      if (t.hit) {
        g.strokeStyle = g.fillStyle = `rgba(239,68,68,${1 - t.hit})`;
        g.lineWidth = 2; g.beginPath(); g.arc(bx, by, t.hit * 34, 0, Math.PI * 2); g.stroke();
        g.fillText("Blocked", bx, by - 12);
        if (t.hit >= 1) threats[i] = spawn(i);
      } else {
        const px = cx + Math.cos(t.a) * t.d, py = cy + Math.sin(t.a) * t.d;
        g.fillStyle = "#ef4444"; g.shadowColor = "#ef4444"; g.shadowBlur = 14;
        g.beginPath(); g.arc(px, py, 5, 0, Math.PI * 2); g.fill(); g.shadowBlur = 0;
        g.fillStyle = "#fca5a5"; g.fillText(t.name, px, py - 12);
      }
    });
    g.save(); g.translate(cx - 60, cy - 60); g.scale(2.5, 2.5);
    g.fillStyle = "#0b1222"; g.shadowColor = "#22d3ee"; g.shadowBlur = 24 + Math.sin(time * 3) * 10;
    g.fill(shield); g.strokeStyle = "#22d3ee"; g.lineWidth = 2; g.stroke(shield);
    g.shadowBlur = 0; g.strokeStyle = "#67e8f9"; g.stroke(lock); g.restore();
    g.fillStyle = "#94a3b8"; g.textAlign = "left"; g.fillText("Demo: " + blocked + " threats blocked", 16, 464);
    if (!still) requestAnimationFrame(frame);
  }
  frame();
})();
