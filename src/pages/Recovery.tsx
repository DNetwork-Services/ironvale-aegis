import { useState } from "react";
import type { Run } from "../lib/types";

export default function Recovery({ run }: { run: Run }) {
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
      <p>IRONVALE AEGIS 0.13.0. Developed by Deepak Nemade. Folder keywords also accept <code>re:</code> patterns without commas.</p>
    </section>
  );
}
