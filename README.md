# parcman

<img src="assets/logo.svg" width="128" align="right" alt="parcman logo: a pacman curled into a ring around a labyrinth arc">

**p**-**ARC**-**man** = **PACMAN** + **ARC**: a touch-first Pacman clone with a **circular labyrinth** — rings and spokes instead of a grid — built on the smearor ecosystem.

## Crates

| Crate | Purpose |
|---|---|
| `parcman-model` | Pure `std` domain model: circular `Maze` topology + generation, `Arena` pixel layout, strict NewTypes (`NodeId`, `EdgeId`, `RingIndex`, ...), `GameConfig`, `Phase`, `GameEvent`, `Score`. |
| `parcman-engine` | Pure `std` simulation: graph movement (`Mover`), ghost AI (scatter / chase / frightened / eaten with BFS routing), dot eating, lives/levels, `Snapshot` for renderers. |
| `parcman-gtk` | GTK4 front end (feature-gated): cairo raster worker for the static maze texture (`CachedScene`), GSK node overlay for dots, Pacman, ghosts and HUD, touch/tangible steering, floating-board menu card. |
| `parcman-tangibles` | GraphQL `tangibleEvents` bridge for steering with physical tangibles. |
| `parcman` | Binary: clap CLI → `parcman_gtk::run_gui`. |

## Controls

- **Touch** (primary): touch and drag — Pacman steers toward your finger; a first tap starts the run.
- **Tangibles**: place a registered tangible on the surface and Pacman chases its position.
- **Mouse**: fallback for touch.

## CLI

```sh
parcman [--layer top|overlay] [--input auto|touch|tangibles]
        [--pacman-speed-factor 1.0] [--ghost-speed-factor 1.0]
        [--background-opacity 0.9] [--endpoint ws://…]
        [--width 1080] [--height 1080]
```

## Build & verify

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets
```

## Rendering pipeline

The maze (walls, guides, portals, energizer glow) is rasterized once per `StaticKey` (maze spec + arena + opacity) on a worker thread into a cairo `ImageSurface`, uploaded as a `CachedScene` texture. Dynamic content — dots, Pacman's mouth wedge, ghosts with dome + zigzag hem, HUD — is painted as GSK render nodes (`gsk::Path`, `FillNode`, `TransformNode`) on the GPU every tick.
