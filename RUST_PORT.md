# Veyra Vice — Native Rust Edition

The original WebGL2 game remains at the repository root. The independent `rust-port/` project is a native Rust game executable, not an Electron or browser wrapper.

Build on Windows with stable Rust:

```powershell
cargo build --manifest-path rust-port/Cargo.toml --release
```

The native port includes a procedural 3D city, traffic, NPCs and gang members, police pursuit and wanted levels, cars and aircraft, vehicle entry/exit, weapons and reloading, a delivery mission, phone apps, city map, day/night and weather, save data, and direct same-network LAN multiplayer.

Controls: WASD move/drive; mouse or arrow keys look; Shift sprint; Space jump/handbrake; E/F interact; P phone; M map; Esc pause; F5 LAN multiplayer; 1–6 weapons; R reload; V mask; C crouch.

Feature parity with every browser-only system is still being expanded. The native edition is not claimed to reproduce every browser feature in its first build.
