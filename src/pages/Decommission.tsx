import { useState } from "react";
import type { Run } from "../lib/types";

export default function Decommission({ run }: { run: Run }) {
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
