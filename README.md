<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.png">
    <img alt="opezdolsense" src="assets/banner-dark.png" height="72">
  </picture>

  <p>Internal mod for Risk of Rain 2 written in Rust with an in-game ImGui menu.</p>

  <p>
    <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-1f2328?style=flat&labelColor=0d1117">
    <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/License-MIT-1f2328?style=flat&labelColor=0d1117"></a>
  </p>

  <img alt="opezdolsense preview" src="assets/preview.jpg" width="800">
</div>

## Features

- **Combat**: Silent Aim (bullets & projectiles), Wallbang, Damage Multiplier, full Engineer & turret support.
- **Player**: God Mode, Infinite Jump, No Cooldowns, Speed Multiplier, Noclip.
- **ESP**: Boxes, tracers, custom colors, and distance limit for Enemies, Chests, Printers/Shops, Scrappers, Barrels, Drones, Shrines, Lunar pods/altars, Items, and Teleporter.
- **Misc**: No Spread, No Recoil, Rapid Fire, Watermark, Save/Load configs, clean DLL unload.

## Controls

| Key | Action |
| --- | --- |
| `DELETE` | Toggle menu |
| `END` | Unload DLL |

## Build

Requires `rustup`, `x86_64-pc-windows-msvc`, and [`cargo-xwin`](https://github.com/rust-cross/cargo-xwin) on Linux.

```sh
rustup target add x86_64-pc-windows-msvc
cargo install cargo-xwin
cargo xwin build --release --target x86_64-pc-windows-msvc
```

Output: `target/x86_64-pc-windows-msvc/release/ror2_internal.dll`.

## Usage (Linux / Proton)

Put the [`lancet`](https://github.com/theremila/Lancet) binary in the project root, start the game, and run:

```sh
./inject.sh
```

## License

[MIT License](LICENSE)
