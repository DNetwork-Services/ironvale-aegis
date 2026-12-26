import { useState } from "react";
import type { Run } from "../lib/types";

export default function Quit({ run }: { run: Run }) {
  const password = ""; // uses the signed-in session
  return (
    <section>
      <h2>Quit application</h2>
      <p>Application blocking and timed re-locking stop until the app starts again.</p>
      <button onClick={() => run("quit", { password })}>Quit</button>
    </section>
  );
}
