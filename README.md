# Veyra Vice

A Miami-inspired open-world 3D sandbox game built with WebGL2.

## Play in a browser

Keep `veyra_vice_miami_open_world (1).html` and `download.jpg` in the same folder, then open the HTML file in a modern Chromium-based browser with WebGL2 enabled.

`download.jpg` is the supplied icon sheet used by the in-game phone and HUD.

## Windows desktop build

Open **Releases → Latest** and download either:

- **Veyra Vice-1.0.0-x64.exe** — Windows installer.
- **Veyra Vice-1.0.0-Portable.exe** — portable executable; no installation step.

The Windows app bundles the game and its icon sheet. It does not need a separate browser installation.

## Build locally

Requires Node.js 24 and an internet connection to download the desktop packaging tools.

```bash
npm install
npm start
npm run dist
```

The Windows release workflow builds both `.exe` files and updates the GitHub **Latest** release whenever `main` is updated.

## Main controls

- `WASD` — move / drive
- Mouse — look around
- `Shift` — sprint / nitro
- `Space` — jump / handbrake
- `C` — crouch
- `LMB` / `Alt` — fire; `RMB` — aim
- `R` — reload; mouse wheel / `1–9` — change weapon
- `E` — interact / enter; `F` — enter / exit vehicle
- `P` — phone; `M` — map; `Esc` — pause

Multiplayer remains available from the main menu.
