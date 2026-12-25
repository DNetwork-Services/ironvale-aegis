import { useState } from "react";
import type { Run } from "../lib/types";

const PORTS = [
  ["tcp/445", "Windows file sharing (SMB)", "Stops shared folders and some network printers"],
  ["tcp/3389", "Remote Desktop (RDP)", "Stops remote desktop connections"],
  ["tcp/23", "Telnet", "Old, unencrypted remote access"],
  ["tcp/21", "FTP", "Old, unencrypted file transfer"],
];

export default function Network({ run, rules }: { run: Run; rules: string[] }) {
  const [password, setPassword] = useState("");
  const [custom, setCustom] = useState("");
  const save = (next: string[]) => run("set_rules", { password, rules: [...new Set(next)] });
  const toggle = (r: string) => save(rules.includes(r) ? rules.filter((x) => x !== r) : [...rules, r]);
  return (
    <section>
      <h2>Network ports</h2>
      <p>A port is a doorway used by a network service. Block the ones this computer does not need.</p>
      <input type="password" placeholder="Admin password" value={password} onChange={(e) => setPassword(e.target.value)} />
      <table>
        <tbody>
          {PORTS.map(([rule, name, effect]) => (
            <tr key={rule}>
              <td><b>{name}</b><br /><small>{rule}. {effect}</small></td>
              <td>{rules.includes(rule) ? "Blocked" : "Open"}</td>
              <td><button onClick={() => toggle(rule)}>{rules.includes(rule) ? "Unblock" : "Block"}</button></td>
            </tr>
          ))}
        </tbody>
      </table>
      <h3>Other ports</h3>
      <input placeholder="udp/69" value={custom} onChange={(e) => setCustom(e.target.value)} />
      <button onClick={() => save([...rules, custom.trim().toLowerCase()])}>Block this port</button>
      <p>{rules.filter((r) => !PORTS.some((p) => p[0] === r)).map((r) => <button key={r} onClick={() => toggle(r)}>Unblock {r}</button>)}</p>
    </section>
  );
}
