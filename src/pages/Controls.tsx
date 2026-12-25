import { useState } from "react";
import type { Run } from "../lib/types";

export default function Controls({ run, sites, apps }: { run: Run; sites: string[]; apps: string[] }) {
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
