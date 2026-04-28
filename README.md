# Boustro

Boustro is a deterministic Rust CLI for planning human room-cleaning coverage routes. It reads a simple JSON room grid, obstacles, soil zones, tasks, staging points, and constraints, then emits a printable route card with a boustrophedon lane plan, dead-zone checklist, dry/wet sequencing, staging advice, ergonomic scoring, partial time-box plans, and an ASCII coverage map.

It is intentionally local-first: no account, camera, cloud service, robot vacuum, product catalog, or Python runtime is required.

## Install / build

```bash
cd ~/builds/boustro
export PATH="$HOME/.cargo/bin:$PATH"
cargo build --release
```

Run the binary from `target/release/boustro` or with `cargo run -- ...`.

## Usage

Print a sample input file:

```bash
boustro sample > kitchen.json
# or
cargo run -- sample > kitchen.json
```

Analyze a room and print a route card:

```bash
boustro analyze kitchen.json
```

Analyze and append a JSON summary suitable for another local tool:

```bash
boustro analyze kitchen.json --json
```

If no subcommand is provided, Boustro prints the sample JSON to make first use easy.

## JSON input example

```json
{
  "name": "Sample kitchen",
  "room_type": "kitchen",
  "width": 12,
  "height": 8,
  "entrance": { "x": 0, "y": 7 },
  "exit": { "x": 0, "y": 7 },
  "obstacles": [
    { "id": "island", "kind": "counter", "rect": { "x": 4, "y": 2, "w": 3, "h": 2 } },
    { "id": "table", "kind": "table", "rect": { "x": 8, "y": 4, "w": 2, "h": 2 }, "movable": true, "under_edge": true, "move_cost": 3 }
  ],
  "soil_zones": [
    { "id": "crumbs", "kind": "crumbs", "severity": 5, "rect": { "x": 1, "y": 5, "w": 4, "h": 2 } },
    { "id": "spill", "kind": "wet_spill", "severity": 4, "rect": { "x": 9, "y": 1, "w": 2, "h": 1 } },
    { "id": "counter_touch", "kind": "contact_soil", "severity": 3, "contamination": true, "height_layer": 2, "rect": { "x": 0, "y": 0, "w": 3, "h": 1 } }
  ],
  "tasks": ["trash", "wipe", "sweep", "mop", "inspect"],
  "staging_points": [
    { "id": "door", "kind": "trash+supplies", "position": { "x": 0, "y": 7 }, "capacity": 4 }
  ],
  "constraints": {
    "time_box_minutes": 15,
    "energy_budget": 7,
    "avoid_bending": false,
    "no_heavy_lift": true,
    "keep_exit_clear": true,
    "low_noise": false
  }
}
```

## Domain model

- **RoomInput**: rectangular grid with `width`, `height`, optional `entrance`/`exit`, room type, obstacles, soil zones, task list, staging points, and constraints.
- **Obstacle**: blocked rectangular footprint for furniture, counters, fixtures, rugs, or other non-cleanable cells. `under_edge` marks likely missed under-furniture edges; `movable` and `move_cost` affect fatigue.
- **SoilZone**: rectangular dirty region with type, severity, height layer, and contamination flag. Wet spills contribute wet-barrier crossing warnings/scoring.
- **TaskMode**: cleanup actions such as pickup, dust, wipe, sweep, vacuum, mop, disinfect, trash, reset, and inspect. Boustro sorts them into clean-to-dirty and dry-before-wet order.
- **CoverageCell**: a contiguous lane segment produced by sweep-line decomposition around obstacles.
- **RouteReport**: generated route, cells, missed cells, dead zones, staging recommendations, route steps, ergonomic score, partial plans, and ASCII map.

## Planning behavior

Boustro chooses horizontal lanes for wide rooms and vertical lanes for tall or obstacle-dense rooms. It sweeps in a boustrophedon (lawnmower) order, decomposes lanes around blocked rectangles, detects common dead zones (corners, threshold/door arcs, base/under-obstacle edges), sequences dry pickup before wet work, recommends staging near exits without blocking them, and scores turns, backtracking, wet crossings, fatigue, and estimated duration.

This is household workflow guidance only. It is not professional biohazard remediation, pest treatment, medical/allergy advice, electrical safety guidance, or robot control.

## Tests

```bash
cd ~/builds/boustro
export PATH="$HOME/.cargo/bin:$PATH"
cargo fmt
cargo test
cargo build --release
```
