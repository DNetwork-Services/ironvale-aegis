import { useState } from "react";
import type { Run } from "../lib/types";

const PRESETS = [["SMB", "tcp/445"], ["RDP", "tcp/3389"], ["Telnet", "tcp/23"], ["FTP", "tcp/21"]];

export default function Policies({ run, rules, folder }: { run: Run; rules: string[]; folder: string }) {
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
