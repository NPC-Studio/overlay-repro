# Repro of Steam Overlay issue on macOS

When this simple program is ran through steam with something drawing on the overlay, the FPS decreases
overtime. In testing, it bottoms out at something like ~20 FPS, though it varies. This bug affects
the game Fields of Mistria.

## Build

This repro includes an already built macOS app at `./OverlayRepro.app`. You build it from source yourself
by doing:

```sh
cargo run --release;
mv ./target/release/overlay-repro ./OverlayRepro.app/macOS
```

And then you can run the app.

## Run

It opens a 1280×720 window and runs until the window is closed.

**Without the overlay** FPS stays normal, but **with the overlay** time decreases.
To get the overlay in the app, add the app to Steam (Games → Add a Non-Steam Game) and launch it from there. The log will indicate if `gameoverlayrenderer` was
attached.
