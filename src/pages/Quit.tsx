import { useState } from "react";
import type { Run } from "../lib/types";

export default function Quit({ run }: { run: Run }) {
  const [password, setPassword] = useState("");
  return (
    <section>
      <h2>Quit application</h2>
      <p>Application blocking and timed re-locking stop until the app starts again.</p>
      <input type="password" placeholder="Admin password" value={password} onChange={(e) => setPassword(e.target.value)} />
      <button onClick={() => run("quit", { password })}>Quit</button>
    </section>
  );
}
