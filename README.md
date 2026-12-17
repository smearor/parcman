# parcman

A touch-first Pacman clone with a **circular labyrinth** - rings and spokes instead of a grid.

<p align="center"><img src="assets/wordmark.svg" width="480" alt="the pARCman badge: the animated pacman logo centered, the PARCMAN wordmark orbiting it carousel-style - ARC in brand blue"></p>

<hr>

## Screenshot

<img src="assets/screenshot-2.png" alt="parcman on the smart desk: the circular labyrinth - rings and spokes in blue on a round board, pacman and two ghosts mid-game, the score riding the rim">

<hr>

## Controls

- **Touch** (primary): touch and drag - Pacman steers toward your finger; a first tap starts the run.
- **Tangibles**: place a registered tangible on the surface and Pacman chases its position.
- **Mouse**: fallback for touch.

## CLI

```sh
parcman [--layer top|overlay] [--input auto|touch|tangibles]
        [--pacman-speed-factor 1.0] [--ghost-speed-factor 1.0]
        [--background-opacity 0.9] [--endpoint ws://…]
        [--width 1080] [--height 1080]
```

## Crates

| Crate | Purpose |
|---|---|
| `parcman-model` | Pure `std` domain model: circular `Maze` topology + generation, `Arena` pixel layout, strict NewTypes (`NodeId`, `EdgeId`, `RingIndex`, ...), `GameConfig`, `Phase`, `GameEvent`, `Score`. |
| `parcman-engine` | Pure `std` simulation: graph movement (`Mover`), ghost AI (scatter / chase / frightened / eaten with BFS routing), dot eating, lives/levels, `Snapshot` for renderers. |
| `parcman-gtk` | GTK4 front end (feature-gated): cairo raster worker for the static maze texture (`CachedScene`), GSK node overlay for dots, Pacman, ghosts and HUD, touch/tangible steering, floating-board menu card. |
| `parcman-tangibles` | GraphQL `tangibleEvents` bridge for steering with physical tangibles. |
| `parcman` | Binary: clap CLI → `parcman_gtk::run_gui`. |

## Build & verify

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets
```
