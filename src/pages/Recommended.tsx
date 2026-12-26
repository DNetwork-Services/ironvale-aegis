import { useState } from "react";
import type { Run } from "../lib/types";
import Login from "./Login";

export default function Recommended({ run, unlocked, rules }: { run: Run; unlocked: boolean; rules: string[] }) {
  const [message, setMessage] = useState("");
  const [busy, setBusy] = useState(false);
  const apply = async () => {
    setBusy(true);
    setMessage("Applying…");
    const usb = await run<null>("set_block", { password: "", block: true });
    const ports = usb !== undefined ? await run<null>("set_rules", { password: "", rules: [...new Set([...rules, "tcp/23", "tcp/21"])] }) : undefined;
    setMessage(ports !== undefined ? "Recommended settings applied." : "Not everything was applied. Check the error above.");
    setBusy(false);
  };
  if (!unlocked) return <Login run={run} />;
  return (
    <section>
      <h2>Recommended office settings</h2>
      <p>Blocks USB storage and the old, unencrypted Telnet (23) and FTP (21) ports. Your other rules stay as they are.</p>
      <p>If anyone here still uses FTP, do not apply this.</p>
      <button disabled={busy} onClick={apply}>Apply recommended settings</button>
      <p role="status">{message}</p>
    </section>
  );
}
