import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import AegisLogo from "./components/AegisLogo";
import type { Status } from "./lib/types";
import Decommission from "./pages/Decommission";
import Network from "./pages/Network";
import Files from "./pages/Files";
import Insights from "./pages/Insights";
import Policy from "./pages/Policy";
import Schedule from "./pages/Schedule";
import UsbHistory from "./pages/UsbHistory";
import Recommended from "./pages/Recommended";
import Login from "./pages/Login";
import Recovery from "./pages/Recovery";
import Controls from "./pages/Controls";
import Quit from "./pages/Quit";


const PAGES = ["Overview", "USB", "Network", "Files", "Blocking", "Insights", "Audit log", "Settings"];

export default function App() {
  const [page, setPage] = useState(PAGES[0]);
  const [s, setS] = useState<Status>();
  const [pw, setPw] = useState("");
  const [pw2, setPw2] = useState("");
  const [code, setCode] = useState("");
  const [qr, setQr] = useState<[string, string]>();
  const [error, setError] = useState("");
  const load = () => invoke<Status>("status").then(setS).catch((e) => setError(String(e)));
  useEffect(() => { load(); const t = setInterval(() => { if (!document.hidden) load(); }, 2000); return () => clearInterval(t); }, []);
  const run = async <T,>(cmd: string, args: Record<string, unknown>) => {
    setError("");
    try { const r = await invoke<T>(cmd, args); await load(); return r; }
    catch (e) { setError(String(e)); }
  };
  if (!s) return <main>{error || "Loading…"}</main>;
  const left = s.seconds_left;
  const state = left ? "open" : s.block ? "blocked" : "open";
  return (
    <main>
      <header><AegisLogo /><div><h1>IRONVALE AEGIS</h1><p>Developed by Deepak Nemade</p></div></header>
      {!s.elevated && <p className="warn">Elevation required (simulation mode active)</p>}
      {error && <p className="warn" role="alert">{error}</p>}
      {!s.setup || qr ? (
        <section>
          <h2>First-time IT setup</h2>
          {qr ? (<>
            <img src={`data:image/png;base64,${qr[0]}`} alt="Authenticator QR code" width={200} />
            <p>Scan with the IT admin’s authenticator app, or enter <code>{qr[1]}</code>. This is shown only once.</p>
            <button onClick={() => setQr(undefined)}>I have saved it</button>
          </>) : (<>
            <input type="password" placeholder="New admin password (10+ characters)" value={pw} onChange={(e) => setPw(e.target.value)} />
            <input type="password" placeholder="Confirm password" value={pw2} onChange={(e) => setPw2(e.target.value)} />
            {pw2 && pw !== pw2 && <p role="alert">The passwords do not match.</p>}
            <button disabled={pw.length < 10 || pw !== pw2} onClick={async () => { const r = await run<[string, string]>("setup", { password: pw }); if (r) { setQr(r); setPw(""); setPw2(""); } }}>Create password</button>
          </>)}
        </section>
      ) : (<>
        <nav>{PAGES.map((p) => <button key={p} aria-current={page === p ? "page" : undefined} onClick={() => { setError(""); setPage(p); }}>{p}</button>)}</nav>
        {!s.unlocked && !["Overview", "USB"].includes(page) && <Login run={run} />}
        {s.unlocked && <button onClick={() => run("logout", {})}>Lock now</button>}
        {page === "Overview" && <Recommended run={run} unlocked={s.unlocked} rules={s.rules} />}
        {page === "Overview" && <div className="tiles">
          {([["USB storage", left ? "Temporary pass" : s.block ? "Blocked" : "Allowed"], ["Ports blocked", s.rules.length], ["Websites blocked", s.sites.length], ["Applications blocked", s.apps.length], ["Watched folder", s.folder ? "Active" : "Not set"], ["Enforcement", s.elevated ? "Live" : "Simulation"]] as const).map(([k, v]) =>
            <article key={k}><span>{k}</span><strong>{v}</strong></article>)}
        </div>}
        {page === "USB" && <>
          {!s.unlocked && <Login run={run} />}
          <section className={state}>
            <h2>USB storage is {left ? `temporarily allowed, ${Math.floor(left / 60)}:${String(left % 60).padStart(2, "0")} left` : s.block ? "blocked" : "allowed"}</h2>
            {s.unlocked ? <button onClick={() => run("set_block", { password: "", block: !s.block })}>{s.block ? "Allow USB storage" : "Block USB storage"}</button> : <p>Sign in above to change this.</p>}
          </section>
          <section>
            <h2>Need USB for one hour?</h2>
            <input inputMode="numeric" maxLength={6} placeholder="6-digit code from IT" value={code} onChange={(e) => setCode(e.target.value)} />
            <button onClick={async () => { await run("exception", { code }); setCode(""); }}>Unlock for 1 hour</button>
          </section>
        </>}
        {s.unlocked && page === "Network" && <Network run={run} rules={s.rules} />}
        {s.unlocked && page === "Files" && <Files run={run} folder={s.folder} />}
        {s.unlocked && page === "Blocking" && <><Schedule run={run} /><Controls run={run} sites={s.sites} apps={s.apps} /></>}
        {s.unlocked && page === "Insights" && <><UsbHistory run={run} /><Insights run={run} /></>}
        {s.unlocked && page === "Audit log" && <section><h2>Audit log</h2><ul>{s.logs.map((l, i) => <li key={i}>{l}</li>)}</ul></section>}
        {s.unlocked && page === "Settings" && <><Policy run={run} /><Recovery run={run} /><Quit run={run} /><Decommission run={run} /></>}
      </>)}
      <footer>Developed by <strong>Deepak Nemade</strong>, DevOps Engineer. © 2026</footer>
    </main>
  );
}
