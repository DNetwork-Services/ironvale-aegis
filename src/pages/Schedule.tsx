import { useState } from "react";
import type { Run } from "../lib/types";

const minutes = (t: string) => { const [h, m] = t.split(":").map(Number); return h * 60 + m; };

export default function Schedule({ run }: { run: Run }) {
  const [password, setPassword] = useState("");
  const [from, setFrom] = useState("09:00");
  const [to, setTo] = useState("18:00");
  const [message, setMessage] = useState("");
  const save = async (start: number, end: number, done: string) => {
    if ((await run<null>("set_schedule", { password, start, end })) !== undefined) setMessage(done);
  };
  return (
    <section>
      <h2>Blocking hours</h2>
      <p>Applies to blocked websites and applications, every day, using this computer’s clock. USB and port rules are not affected.</p>
      <input type="password" placeholder="Admin password" value={password} onChange={(e) => setPassword(e.target.value)} />
      <label>From <input type="time" value={from} onChange={(e) => setFrom(e.target.value)} /></label>
      <label>To <input type="time" value={to} onChange={(e) => setTo(e.target.value)} /></label>
      <button disabled={!from || !to || from === to} onClick={() => save(minutes(from), minutes(to), `Blocking from ${from} to ${to}`)}>Save hours</button>
      <button onClick={() => save(0, 0, "Blocking at all times")}>Block at all times</button>
      <p role="status">{message}</p>
    </section>
  );
}
