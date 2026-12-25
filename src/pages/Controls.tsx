import { useState } from "react";
import type { Run } from "../lib/types";

const split = (text: string, by: RegExp) => text.split(by).map((v) => v.trim()).filter(Boolean);

export default function Controls({ run, sites, apps }: { run: Run; sites: string[]; apps: string[] }) {
  const [password, setPassword] = useState("");
  const [site, setSite] = useState("");
  const [app, setApp] = useState("");
  const save = (s: string[], a: string[]) => run<null>("set_controls", { password, sites: [...new Set(s)], apps: [...new Set(a)] });
  // Accepts pasted addresses and keeps only the domain.
  const domains = () => split(site, /[\s,]+/).map((v) => v.toLowerCase().replace(/^https?:\/\//, "").replace(/^www\./, "").split("/")[0]);
  return (
    <>
      <section>
        <h2>Admin password</h2>
        <input type="password" placeholder="Needed to block or unblock" value={password} onChange={(e) => setPassword(e.target.value)} />
      </section>
      <section>
        <h2>Blocked websites ({sites.length})</h2>
        <p>Enter one or many, one per line.</p>
        <textarea rows={4} placeholder={"example.com\nexample.org"} value={site} onChange={(e) => setSite(e.target.value)} />
        <button onClick={async () => { if ((await save([...sites, ...domains()], apps)) !== undefined) setSite(""); }}>Block websites</button>
        <ul>{sites.map((x) => <li key={x}>{x} <button onClick={() => save(sites.filter((y) => y !== x), apps)}>Unblock</button></li>)}</ul>
      </section>
      <section>
        <h2>Blocked applications ({apps.length})</h2>
        <p>Enter process names, one per line. On Windows find them in Task Manager, Details tab.</p>
        <textarea rows={4} placeholder={"utorrent.exe\nsteam.exe"} value={app} onChange={(e) => setApp(e.target.value)} />
        <button onClick={async () => { if ((await save(sites, [...apps, ...split(app, /[\n,]+/)])) !== undefined) setApp(""); }}>Block applications</button>
        <ul>{apps.map((x) => <li key={x}>{x} <button onClick={() => save(sites, apps.filter((y) => y !== x))}>Allow</button></li>)}</ul>
      </section>
    </>
  );
}
