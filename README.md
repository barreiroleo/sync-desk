![Sync Desk — a monitor and tablet showing the same landscape](docs/images/sync-desk.webp)

**Use an Android tablet as a second screen or pen display for Hyprland.** Pick a monitor to mirror, or drag a virtual display to the edge of your desktop. Sync Desk starts [Sunshine](https://github.com/SunshineStream/Sunshine) and maps the S Pen to the screen you chose. [Moonlight](https://moonlight-stream.org/) displays the stream on Android.

<p align="center">
  <img src="docs/images/extend.png" width="760" alt="Sync Desk in Extend mode with the virtual tablet placed to the right of three physical displays">
</p>

## Before you start

Sync Desk is an experimental Linux app built with Rust and [Rune](https://github.com/anomalyco/rune). Its current tablet profile targets the **Galaxy Tab S10 FE** in landscape orientation at 2304 × 1440.

- Use a Hyprland session with Lua configuration support. Sync Desk calls `hyprctl`, `pgrep` and `sunshine` from your `PATH`.
- Pair Moonlight on Android with Sunshine on the PC. Check that Sunshine can create virtual input devices through `/dev/uinput` and that **Desktop** is available in Moonlight.
- Stop any running Sunshine instance before starting a Sync Desk session. Sync Desk launches its own instance with temporary options.
- To build from source, install a recent stable Rust toolchain, Git and the [Rune build dependencies](https://github.com/anomalyco/rune/tree/3c76441d696fe65c5c92b9a8dbdfbb5045c83730#readme).

## Run

From the project directory, run:

```sh
cargo run --locked --release
```

1. Choose **Duplicar** to mirror a physical monitor. The full image stays visible at its original aspect ratio. A 16:9 monitor leaves a narrow band above and below the image on the 16:10 tablet.
2. Alternatively, choose **Extender** and drag the virtual display to an outside edge. Set its refresh rate and choose which input devices to enable.
3. Click **Iniciar sesión**, then open **Desktop** in Moonlight. Check that you see the intended screen before sending input.
4. Close the window to keep the session running in the system tray. Click the tray icon to reopen it. **Finalizar sesión** stops Sunshine and removes the temporary display. **Salir** also quits Sync Desk.

## Compatibility and limits

The test setup used Hyprland 0.57.2, Sunshine 2026.914 and Moonlight Android 12.2 over Wi-Fi.

- **Pen input.** GTK received clicks, pressure and tilt. Mean tap error was 0.44 mm in extended mode and 0.47 mm after mirror calibration. These measurements include manual aiming. Other tablet profiles and apps may behave differently.
- **Touch input.** Enable trackpad mode in Moonlight for relative pointer movement. Moonlight handles gestures.
- **USB.** Enable USB tethering on Android and connect Moonlight to the PC over that network. The network selector displays setup guidance. It does not configure routing. USB remains unverified.
- **Video.** Sync Desk uses CPU encoding. NVENC failed to import frames from the virtual display on the test machine.

See the test notes for [pen alignment](docs/research/001-mapeo-s-pen.md), [input events](docs/research/002-entrada-linux.md) and [video capture](docs/research/003-captura-hyprland.md).
