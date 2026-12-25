import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import AegisLogo from "./components/AegisLogo";

type Status = { setup: boolean; block: boolean; seconds_left: number; elevated: boolean; logs: string[]; rules: string[]; folder: string; sites: string[]; apps: string[] };

const PAGES = ["Overview", "USB", "Network and files", "Blocking", "Audit log", "Settings"];

export default function App() {
  const [page, setPage] = useState(PAGES[0]);
  const [s, setS] = useState<Status>();
  const [pw, setPw] = useState("");
  const [code, setCode] = useState("");
  const [qr, setQr] = useState<[string, string]>();
  const [error, setError] = useState("");
  const load = () => invoke<Status>("status").then(setS).catch((e) => setError(String(e)));
  useEffect(() => { load(); const t = setInterval(load, 1000); return () => clearInterval(t); }, []);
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
            <button onClick={async () => { const r = await run<[string, string]>("setup", { password: pw }); if (r) { setQr(r); setPw(""); } }}>Create password</button>
          </>)}
        </section>
      ) : (<>
        <nav>{PAGES.map((p) => <button key={p} aria-current={page === p ? "page" : undefined} onClick={() => setPage(p)}>{p}</button>)}</nav>
        {page === "Overview" && <div className="tiles">
          {([["USB storage", left ? "Temporary pass" : s.block ? "Blocked" : "Allowed"], ["Ports blocked", s.rules.length], ["Websites blocked", s.sites.length], ["Applications blocked", s.apps.length], ["Watched folder", s.folder ? "Active" : "Not set"], ["Enforcement", s.elevated ? "Live" : "Simulation"]] as const).map(([k, v]) =>
            <article key={k}><span>{k}</span><strong>{v}</strong></article>)}
        </div>}
        {page === "USB" && <>
          <section className={state}>
            <h2>USB storage is {left ? `temporarily allowed, ${Math.floor(left / 60)}:${String(left % 60).padStart(2, "0")} left` : s.block ? "blocked" : "allowed"}</h2>
            <input type="password" placeholder="Admin password" value={pw} onChange={(e) => setPw(e.target.value)} />
            <button onClick={async () => { await run("set_block", { password: pw, block: !s.block }); setPw(""); }}>{s.block ? "Allow USB storage" : "Block USB storage"}</button>
          </section>
          <section>
            <h2>Need USB for one hour?</h2>
            <input inputMode="numeric" maxLength={6} placeholder="6-digit code from IT" value={code} onChange={(e) => setCode(e.target.value)} />
            <button onClick={async () => { await run("exception", { code }); setCode(""); }}>Unlock for 1 hour</button>
          </section>
        </>}
        {page === "Network and files" && <Policies run={run} rules={s.rules} folder={s.folder} />}
        {page === "Blocking" && <Controls run={run} sites={s.sites} apps={s.apps} />}
        {page === "Audit log" && <section><h2>Audit log</h2><ul>{s.logs.map((l, i) => <li key={i}>{l}</li>)}</ul></section>}
        {page === "Settings" && <><Recovery run={run} /><Quit run={run} /><Decommission run={run} /></>}
      </>)}
      <footer>Developed by <strong>Deepak Nemade</strong>, DevOps Engineer. © 2026</footer>
    </main>
  );
}

function Decommission({ run }: { run: <T>(c: string, a: Record<string, unknown>) => Promise<T | undefined> }) {
  const [password, setPassword] = useState("");
  const [code, setCode] = useState("");
  const [done, setDone] = useState(false);
  return (
    <section className="danger">
      <h2>Prepare for clean uninstall</h2>
      <p>Restores normal USB access. Uninstall the app straight afterwards.</p>
      <input type="password" placeholder="Admin password" value={password} onChange={(e) => setPassword(e.target.value)} />
      <input inputMode="numeric" maxLength={6} placeholder="Authenticator code" value={code} onChange={(e) => setCode(e.target.value)} />
      <button onClick={async () => {
        const r = await run<null>("decommission", { password, code });
        setDone(r !== undefined); setPassword(""); setCode("");
      }}>Restore OS defaults</button>
      {done && <p role="status">Defaults restored. Close the app and uninstall it.</p>}
    </section>
  );
}

const PRESETS = [["SMB", "tcp/445"], ["RDP", "tcp/3389"], ["Telnet", "tcp/23"], ["FTP", "tcp/21"]];

function Policies({ run, rules, folder }: { run: <T>(c: string, a: Record<string, unknown>) => Promise<T | undefined>; rules: string[]; folder: string }) {
  const [password, setPassword] = useState("");
  const [custom, setCustom] = useState("");
  const [dir, setDir] = useState("");
  const [words, setWords] = useState("CONFIDENTIAL,KLPD,TENDER,PROPRIETARY");
  const [saved, setSaved] = useState("");
  const setRules = (next: string[]) => run("set_rules", { password, rules: next });
  return (
    <section>
      <h2>Ports, DLP and reports</h2>
      <input type="password" placeholder="Admin password" value={password} onChange={(e) => setPassword(e.target.value)} />
      <p>{PRESETS.map(([name, r]) => (
        <button key={r} aria-pressed={rules.includes(r)} onClick={() => setRules(rules.includes(r) ? rules.filter((x) => x !== r) : [...rules, r])}>
          {rules.includes(r) ? "Unblock" : "Block"} {name}
        </button>))}</p>
      <input placeholder="udp/69" value={custom} onChange={(e) => setCustom(e.target.value)} />
      <button onClick={() => setRules([...rules, custom.trim().toLowerCase()])}>Add port block</button>
      {rules.map((r) => <button key={r} onClick={() => setRules(rules.filter((x) => x !== r))}>Remove {r}</button>)}
      <p>Watched folder: <code>{folder || "none"}</code></p>
      <input placeholder="Full folder path" value={dir} onChange={(e) => setDir(e.target.value)} />
      <input aria-label="Keywords" value={words} onChange={(e) => setWords(e.target.value)} />
      <button onClick={() => run("set_dlp", { password, folder: dir, words })}>Watch folder</button>
      <button onClick={async () => { const d = await run<string>("export", { password }); if (d) setSaved(d); }}>Export audit report</button>
      {saved && <p role="status">Report saved to {saved}</p>}
    </section>
  );
}

function Recovery({ run }: { run: <T>(c: string, a: Record<string, unknown>) => Promise<T | undefined> }) {
  const [password, setPassword] = useState("");
  const [recovery, setRecovery] = useState("");
  const [codes, setCodes] = useState<string[]>([]);
  const [qr, setQr] = useState<[string, string]>();
  return (
    <section>
      <h2>Recovery codes</h2>
      <p>Create these now and keep them offline. Each one can replace a lost authenticator once.</p>
      <input type="password" placeholder="Admin password" value={password} onChange={(e) => setPassword(e.target.value)} />
      <button onClick={async () => setCodes((await run<string[]>("new_codes", { password })) ?? [])}>Create new codes</button>
      {codes.length > 0 && <><pre>{codes.join("\n")}</pre><button onClick={() => setCodes([])}>Hide codes</button></>}
      <p>Lost the authenticator?</p>
      <input placeholder="Recovery code" value={recovery} onChange={(e) => setRecovery(e.target.value)} />
      <button onClick={async () => { setQr(await run<[string, string]>("reset_totp", { password, recovery })); setRecovery(""); }}>Reset authenticator</button>
      {qr && <><img src={`data:image/png;base64,${qr[0]}`} alt="New authenticator QR code" width={200} /><p><code>{qr[1]}</code></p><button onClick={() => setQr(undefined)}>I have saved it</button></>}
      <h2>About</h2>
      <p>IRONVALE AEGIS 0.4.0. Developed by Deepak Nemade. Folder keywords also accept <code>re:</code> patterns without commas.</p>
    </section>
  );
}

function Controls({ run, sites, apps }: { run: <T>(c: string, a: Record<string, unknown>) => Promise<T | undefined>; sites: string[]; apps: string[] }) {
  const [password, setPassword] = useState("");
  const [site, setSite] = useState("");
  const [app, setApp] = useState("");
  const save = (s: string[], a: string[]) => run("set_controls", { password, sites: s, apps: a });
  return (
    <section>
      <h2>Website and application blocking</h2>
      <input type="password" placeholder="Admin password" value={password} onChange={(e) => setPassword(e.target.value)} />
      <p><input placeholder="example.com" value={site} onChange={(e) => setSite(e.target.value)} />
        <button onClick={() => save([...sites, site.trim().toLowerCase()], apps)}>Block website</button></p>
      {sites.map((x) => <button key={x} onClick={() => save(sites.filter((y) => y !== x), apps)}>Unblock {x}</button>)}
      <p><input placeholder="utorrent.exe" value={app} onChange={(e) => setApp(e.target.value)} />
        <button onClick={() => save(sites, [...apps, app.trim()])}>Block application</button></p>
      {apps.map((x) => <button key={x} onClick={() => save(sites, apps.filter((y) => y !== x))}>Allow {x}</button>)}
    </section>
  );
}

function Quit({ run }: { run: <T>(c: string, a: Record<string, unknown>) => Promise<T | undefined> }) {
  const [password, setPassword] = useState("");
  return (
    <section>
      <h2>Quit application</h2>
      <p>Application blocking and timed re-locking stop until the app starts again.</p>
      <input type="password" placeholder="Admin password" value={password} onChange={(e) => setPassword(e.target.value)} />
      <button onClick={() => run("quit", { password })}>Quit</button>
    </section>
  );
}
