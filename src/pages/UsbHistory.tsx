import { useState } from "react";
import type { Run } from "../lib/types";

export default function UsbHistory({ run }: { run: Run }) {
  const [rows, setRows] = useState<string[]>();
  return (
    <section>
      <h2>USB activity history</h2>
      <p>Storage drives connected or removed while the app was running. Times use this computer’s clock.</p>
      <button onClick={async () => setRows(await run<string[]>("usb_history", { password: "" }))}>Show history</button>
      {rows && (rows.length ? <ul>{rows.map((r, i) => <li key={i}>{r}</li>)}</ul> : <p role="status">No USB storage activity recorded yet.</p>)}
    </section>
  );
}
