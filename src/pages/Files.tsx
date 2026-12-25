import { useState } from "react";
import type { Run } from "../lib/types";
import AutoScan from "./AutoScan";

export default function Files({ run, folder }: { run: Run; folder: string }) {
  const [password, setPassword] = useState("");
  const [watch, setWatch] = useState("");
  const [words, setWords] = useState("CONFIDENTIAL,KLPD,TENDER,PROPRIETARY");
  const [scan, setScan] = useState("");
  const [groups, setGroups] = useState<string[][]>();
  const [busy, setBusy] = useState(false);
  const [saved, setSaved] = useState("");
  return (
    <>
      <section>
        <h2>Admin password</h2>
        <input type="password" placeholder="Needed for every action here" value={password} onChange={(e) => setPassword(e.target.value)} />
      </section>
      <AutoScan run={run} password={password} />
      <section>
        <h2>Find duplicate files</h2>
        <p>Lists files with identical content, even if their names differ. Nothing is deleted.</p>
        <input placeholder="Full folder path" value={scan} onChange={(e) => setScan(e.target.value)} />
        <button disabled={busy} onClick={async () => {
          setBusy(true); setGroups(undefined);
          setGroups(await run<string[][]>("find_duplicates", { password, folder: scan }));
          setBusy(false);
        }}>{busy ? "Scanning…" : "Scan folder"}</button>
        {groups && <p role="status">{groups.length ? `${groups.length} sets of identical files found` : "No duplicates found"}</p>}
        {groups?.map((g, i) => <div key={g[0]}><b>Set {i + 1}: {g.length} copies</b><ul>{g.map((f) => <li key={f}>{f}</li>)}</ul></div>)}
      </section>
      <section>
        <h2>Alert on sensitive files</h2>
        <p>Records an alert when a new or changed file contains one of these words. Watching now: <code>{folder || "none"}</code></p>
        <input placeholder="Full folder path" value={watch} onChange={(e) => setWatch(e.target.value)} />
        <input aria-label="Keywords" value={words} onChange={(e) => setWords(e.target.value)} />
        <button onClick={() => run("set_dlp", { password, folder: watch, words })}>Start watching</button>
      </section>
      <section>
        <h2>Audit report</h2>
        <button onClick={async () => setSaved((await run<string>("export", { password })) ?? "")}>Export report</button>
        {saved && <p role="status">Saved to {saved}</p>}
      </section>
    </>
  );
}
