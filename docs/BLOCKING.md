# Blocking and unblocking websites and applications

Applies to IRONVALE AEGIS 0.3.0 on Windows and Linux. Developed by Deepak Nemade.

## Before you start
- Start the app with administrator rights. On Windows, approve the prompt. On Linux, run `sudo -E ironvale-aegis`.
- If you see **Simulation Mode**, nothing is being blocked. Restart with the right permissions.
- Have the admin password ready, and complete first-time setup.
- Find the section **Website and application blocking**.

## Block a website
1. Enter the admin password.
2. Type the domain only, such as `example.com`. Do not add `https://` or a page path.
3. Click **Block website**. An **Unblock example.com** button appears.
4. Close and reopen the browser, then visit the site. It should not load.

This blocks `example.com` and `www.example.com`. Add other subdomains, such as `m.example.com`, one by one.

## Unblock a website
1. Enter the admin password.
2. Click **Unblock example.com**.
3. Restart the browser.

## Block an application
1. Find the process name while the program is open.

   | System | How to find it | Example |
   |---|---|---|
   | Windows | Task Manager → **Details** tab | `utorrent.exe` |
   | Linux | Run `ps -e -o comm=` in a terminal | `transmission-gt` |

2. Enter the admin password and the process name.
3. Click **Block application**. An **Allow** button with the name appears.
4. Open the program. It should close within a few seconds.

Blocking force-closes the program, so save your work first. System processes are refused.

## Allow an application again
1. Enter the admin password.
2. Click **Allow** next to the name.
3. Open the program. It should stay open.

## If something does not work

| Problem | What to do |
|---|---|
| Site still opens (Windows) | Run `ipconfig /flushdns`, turn off **Secure DNS** in the browser and restart it |
| Site still opens (Linux) | Turn off **Secure DNS** or **DNS over HTTPS** in the browser and restart it |
| Application stays open | Check the exact process name. It is case-sensitive on Linux |
| "Could not" or permission error | Restart with administrator or root rights. Check whether antivirus is protecting the hosts file |

## Remember
- Application blocking works only while IRONVALE AEGIS is running.
- Website blocks stay in the hosts file until you unblock them or use **Prepare for clean uninstall**. Do this before uninstalling.
- Renaming a program, or using a VPN or proxy, can get around these blocks.
