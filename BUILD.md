# Building PINKPEEK

Use Windows x64 with the stable MSVC Rust toolchain, Visual Studio C++ Build Tools, a Windows SDK with the resource compiler, and the WebView2 Runtime. All commands below run in the PINKPEEK directory.

```powershell
.\build.cmd
```

The script isolates Cargo downloads and temporary files under .build for its process, runs tests, builds the release executable, runs its hidden WebView2 smoke test, then assembles PINKPEEK.exe and PINKPEEK-portable.zip. The first compilation needs access to crates.io. The executable loads its logo, fonts, presets and web interface from resources compiled into the binary. The original source PNG must remain at `ui design stuff/newlogo.png` for recompilation.

For direct Cargo use, run `cargo test --locked` and `cargo build --release --locked`. The output is `target/release/PINKPEEK.exe`.

## Diagnostics

- Run the executable with `--smoke` to open a hidden WebView2 with default preferences, exercise the four views and dialogs, load the embedded logo and fonts and exit. It writes the result in data/session.log.
- Run with `--diagnose` for a local data/diagnostics.json next to the executable. It lists screen and device information and performs a test-only request for 1440 × 1080 if available. A driverTest result of 0 means the driver accepted that request. The diagnostic does not apply the mode. Device identifiers can be personal, so review before sharing.
- The Rust tests include a real invisible Win32 window that starts oversized, moves out of alignment again after a repair and must finally fit the requested rectangle. They also cover transaction sequencing, rollback, restore ownership, preset tables and configuration.
- For UI regression tests, install Node.js and Edge. The following browser checks use the debug diagnostic snapshot and a simulated command bridge. They cannot change devices, focus a game or switch the desktop.

```powershell
cargo build --locked
Start-Process -FilePath .\target\debug\PINKPEEK.exe -ArgumentList '--diagnose' -WindowStyle Hidden -Wait
npm.cmd install --prefix .build playwright-core@1.66.1
node tests\ui.cjs
```

Inspect the PNGs in .build for the compact layouts in all four languages. The included motion preview was recorded from this browser test interface.

The local translation table is `ui/strings.json`. Its columns are English, Hungarian, Japanese and Russian, in that order. The Rust host and desktop UI use the same file. The packaged fonts live in `assets` as WOFF2 subsets. If you add Japanese text, include any new kanji in the font subset too.

## Live validation

Use the practice range at native resolution in Windowed Fullscreen with Fill. Start F6 and alternate stretched and native modes between rounds. Verify that the center of the HUD, both screen edges, and the game focus are correct. Check data/session.log for the two mode calls, focus results and measured client rectangles. A 1440 × 1080 primary display should report a client at (0, 0) with dimensions 1440 × 1080. On another screen the origin may differ. The app cannot detect a crop inside a correctly sized render surface.
