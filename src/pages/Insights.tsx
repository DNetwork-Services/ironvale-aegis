import { useState } from "react";
import type { Run } from "../lib/types";

export default function Insights({ run }: { run: Run }) {
  const [password, setPassword] = useState("");
  const [folder, setFolder] = useState("");
  const [title, setTitle] = useState("");
  const [rows, setRows] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);
  const load = async (cmd: string, args: Record<string, unknown>, label: string) => {
    setBusy(true); setRows([]); setTitle("Working…");
    const r = await run<string[]>(cmd, { password, ...args });
    setRows(r ?? []); setTitle(r ? `${label}: ${r.length}` : ""); setBusy(false);
  };
  return (
    <section>
      <h2>Insights</h2>
      <input type="password" placeholder="Admin password" value={password} onChange={(e) => setPassword(e.target.value)} />
      <h3>Sensitive data discovery</h3>
      <p>Checks text and CSV files up to 2 MB. Word, Excel and PDF files are not read.</p>
      <input placeholder="Full folder path" value={folder} onChange={(e) => setFolder(e.target.value)} />
      <button disabled={busy} onClick={() => load("discover", { folder }, "Files with matches")}>Scan</button>
      <h3>Hardware and software inventory</h3>
      <button disabled={busy} onClick={() => load("inventory", {}, "Inventory lines")}>Collect inventory</button>
      <p role="status">{title}</p>
      <ul>{rows.map((r, i) => <li key={i}>{r}</li>)}</ul>
    </section>
  );
}
