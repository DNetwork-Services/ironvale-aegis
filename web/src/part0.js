const msg = document.getElementById("msg");
const want = { win: [/setup\.exe$/i, /\.msi$/i], linux: [/\.deb$/i, /\.AppImage$/i] };
const mine = /Windows/.test(navigator.userAgent) ? "win" : /Linux(?!.*Android)/.test(navigator.userAgent) ? "linux" : "";
let assets = [], state = "Checking for the latest version…";
document.querySelector(`[data-os="${mine}"]`)?.classList.add("mine");
fetch("https://api.github.com/repos/DNetwork-Services/ironvale-aegis/releases/latest")
  .then(r => { if (!r.ok) throw r.status; return r.json(); })
  .then(rel => { assets = rel.assets; state = "Latest version: " + rel.tag_name; })
  .catch(e => { state = e === 404 ? "No version has been released yet." : "Could not reach GitHub. Use the link below."; })
  .finally(() => { msg.textContent = state; });
document.querySelectorAll(".card").forEach(card => card.onclick = () => {
  const file = want[card.dataset.os].map(re => assets.find(a => re.test(a.name))).find(Boolean);
  if (!file) { msg.textContent = assets.length ? "No installer for this system yet." : state; return; }
  msg.textContent = "Downloading " + file.name;
  location.href = file.browser_download_url;
});
