import { useState } from "react";
import type { Run } from "../lib/types";

type Result = { folder: string; minutes: number; last: number; groups: string[][] };

export default function AutoScan({ run, password }: { run: Run; password: string }) {
  const [folder, setFolder] = useState("");
  const [minutes, setMinutes] = useState(60);
  const [result, setResult] = useState<Result>();
  const show = async () => setResult(await run<Result>("auto_scan_result", { password }));
  return (
    <section>
      <h2>Automatic duplicate detection</h2>
      <p>Rescans a folder while the app is running and records when the number of duplicate sets changes.</p>
      <input placeholder="Full folder path (empty turns it off)" value={folder} onChange={(e) => setFolder(e.target.value)} />
      <select value={minutes} onChange={(e) => setMinutes(Number(e.target.value))}>
        <option value={15}>Every 15 minutes</option>
        <option value={60}>Every hour</option>
        <option value={1440}>Once a day</option>
      </select>
      <button onClick={async () => { await run("set_auto_scan", { password, folder, minutes }); await show(); }}>Save schedule</button>
      <button onClick={show}>Show latest results</button>
      {result && <p role="status">{!result.folder ? "Automatic scan is off." : !result.last ? "First scan is pending. Check again shortly." : `${result.groups.length} duplicate sets in ${result.folder}, last scanned ${new Date(result.last * 1000).toLocaleString()}`}</p>}
      {result?.groups.map((g, i) => <div key={g[0]}><b>Set {i + 1}: {g.length} copies</b><ul>{g.map((f) => <li key={f}>{f}</li>)}</ul></div>)}
    </section>
  );
}
