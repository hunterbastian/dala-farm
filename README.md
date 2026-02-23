# Farm Game (Rust / macroquad)

A simple top-down farm game — till soil, plant crops, water them, harvest at full growth.

## Requirements

- Rust (stable) — https://rustup.rs

## Run

```bash
cargo run --release
```

First build will download and compile `macroquad` (~30 s). Subsequent runs start instantly.

## Controls

| Key | Action |
|-----|--------|
| WASD / Arrow keys | Move |
| E | Use current tool on target tile |
| 1–6 | Select tool |
| Q / Z | Cycle tool up / down |

## Tools

1. **Hoe** — Till grass → soil
2. **Watering Can** — Water soil → wet soil (crops grow only when watered)
3. **Wheat Seeds** — Plant on tilled soil
4. **Carrot Seeds** — Plant on tilled soil
5. **Tomato Seeds** — Plant on tilled soil
6. **Scythe** — Harvest fully grown crops (+5 gold each)

## Game Loop

- Crops grow in **3 stages** over ~12 seconds (only while watered)
- Each **day** is 90 seconds; soil dries out overnight — re-water each morning
- Harvest with the Scythe when crops sparkle ✨
- Yellow square = your target tile
