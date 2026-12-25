import { useState } from "react";
import type { Run } from "../lib/types";

export default function Policy({ run }: { run: Run }) {
  const [password, setPassword] = useState("");
  const [json, setJson] = useState("");
  const [usb, setUsb] = useState("");
  const [message, setMessage] = useState("");
  return (
    <section>
      <h2>Policy and approved USB drives</h2>
      <input type="password" placeholder="Admin password" value={password} onChange={(e) => setPassword(e.target.value)} />
      <h3>Copy settings to another computer</h3>
      <p>Export here, then paste the file’s contents on the other computer and import.</p>
      <button onClick={async () => { const p = await run<string>("export_policy", { password }); if (p) setMessage(`Saved to ${p}`); }}>Export policy</button>
      <textarea rows={5} placeholder="Paste a policy here" value={json} onChange={(e) => setJson(e.target.value)} />
      <button onClick={async () => { if ((await run<null>("import_policy", { password, json })) !== undefined) { setJson(""); setMessage("Policy applied"); } }}>Import policy</button>
      <h3>Approved USB drives (Linux only)</h3>
      <p>One vendor:product ID per line, as shown by <code>lsusb</code>. Saving replaces the list. Every drive of the same model is approved.</p>
      <textarea rows={3} placeholder="0781:5567" value={usb} onChange={(e) => setUsb(e.target.value)} />
      <button onClick={async () => { if ((await run<null>("set_approved", { password, ids: usb.split(/[\s,]+/).filter(Boolean) })) !== undefined) setMessage("Approved list saved. Reconnect the drive."); }}>Save list</button>
      <p role="status">{message}</p>
    </section>
  );
}
