import { useState } from "react";
import type { Run } from "../lib/types";

export default function Login({ run }: { run: Run }) {
  const [password, setPassword] = useState("");
  const submit = async () => { await run("login", { password }); setPassword(""); };
  return (
    <section>
      <h2>Admin sign in</h2>
      <p>Sign in once to manage settings. The session locks after 10 minutes without a change.</p>
      <input type="password" autoFocus placeholder="Admin password" value={password} onChange={(e) => setPassword(e.target.value)} onKeyDown={(e) => e.key === "Enter" && submit()} />
      <button onClick={submit}>Sign in</button>
    </section>
  );
}
