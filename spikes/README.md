# spikes

Programs that measure on real hardware whether an assumption of the architecture holds: the spikes
S1 to S3 of [ADR-0084](../docs/decisions/ADR-0084.md). They are not the engine, they read no program
of the language, and nothing here is judged by the model. What a measurement means stands in its
report under `docs/research/`, not here.

The spikes are one Cargo workspace. Each is a program of its own, and they share no code: what two
of them need stands there twice. Every crate in `Cargo.lock` must carry a licence of the list in
[ADR-0083](../docs/decisions/ADR-0083.md); `deny.toml` holds that list.

## Checks in the cloud

There is no GPU and no Windows linker there, so the code is checked, not run:

    cd spikes
    cargo check  --target x86_64-pc-windows-msvc --all-targets
    cargo clippy --target x86_64-pc-windows-msvc --all-targets -- -D warnings
    cargo deny check licenses

## Measuring on Johannes' machine

Everything that is measured runs there: Windows, the RTX 3070, the displays and the Huion Kamvas
Pro 24. It runs in a folder of its own beside the folder Obsidian has open, never in that folder
(AGENTS.md rule 21), for example:

    git clone https://github.com/fugator/fugator D:\_KOFA_DEV\fugator-spikes
    cd D:\_KOFA_DEV\fugator-spikes
    git switch <branch of the spike>
    cd spikes
    cargo build --release -p <spike>

This needs Rust (stable, through rustup) with the MSVC toolchain, that is the Visual Studio Build
Tools with "Desktop development with C++". The measured data (CSV) stays on that machine; only its
evaluation goes into the report.

## s1-pen

Which Rust path delivers every point the Huion Kamvas Pro 24 reports, each with pressure: winit
(`PointerSource::TabletTool`), Windows Ink (`WM_POINTERUPDATE` with `GetPointerPenInfoHistory`) or WinTab
(`wintab_lite`, `Wintab32.dll` loaded at run time)? One window draws the points as they arrive, each a small
quad sized by pressure. All three paths listen at the same time, so one stroke is counted by each of them.
Windows Ink and WinTab exist in the Windows build only; elsewhere the program has the winit path alone.

Build, on Windows (see above):

    cargo build --release -p s1-pen

Options (`s1-pen --help` prints them):

    --list              print the monitors and exit
    --monitor N         borderless fullscreen on monitor N (the Huion is a display of its own)
    --windowed          a normal window (the default)
    --paths winit,ink,wintab   the paths that listen (default: all three)
    --draw PATH         the path whose points are drawn (default: the first that delivers a point)
    --duration SECS     exit by itself after SECS seconds
    --out DIR           output folder (default: a folder under the temp dir, printed at start)

Keys in the window: `C` clears the picture, `Esc` quits.

### Run

Two runs, each with the same strokes, with the Huion driver set differently. In the driver's pen settings
(Huion Tablet), switch "Windows Ink" on for the first run and off for the second. Restart the program after
changing it.

1. `s1-pen --list`, note the number of the Huion display.
2. `s1-pen --monitor N --out D:\s1-ink-on` (first run, "Windows Ink" on in the driver).
3. Draw a few slow strokes and a few fast ones, each with the tip lifted at the end. Press `Esc`.
4. Switch "Windows Ink" off in the driver and repeat with `--out D:\s1-ink-off`.

If one path shows no points while all three listen, run that path alone (`--paths wintab`) and compare.

At start the program prints what `WTInfo` says about the device (name, packet rate, pressure range, tilt),
or that `Wintab32.dll` is missing and that it goes on with the other paths. At the end of each stroke it
prints, per path, the points, duration, points per second, pressure range, whether tilt came, the serial
gaps (WinTab) and the messages and history entries (Windows Ink).

### Output

`points.csv`, one line per point, oldest first within a message:

| column | meaning |
| --- | --- |
| `path` | `winit`, `ink` or `wintab` |
| `stroke` | stroke number of that path (0: the tip is not on the surface) |
| `seq` | running number of the point within the path |
| `own_time` | the path's own time: QPC ticks (`PerformanceCount`) for Ink, milliseconds for WinTab, empty for winit |
| `serial` | WinTab serial number, Ink `frameId`, empty for winit |
| `arrival_s` | arrival (`Instant`) in seconds since the program started |
| `arrival_qpc` | arrival as `QueryPerformanceCounter` ticks (Windows) |
| `x`, `y` | pixels of the window |
| `pressure_raw`, `pressure` | the path's value (Ink 0..1024, WinTab as the driver reports it) and 0..1 |
| `tilt_1`, `tilt_2` | raw: winit tilt x and y, Ink `tiltX` and `tiltY` (degrees), WinTab azimuth and altitude (tenths of a degree) |
| `flags` | buttons or contact flags as the path gives them |

`summary.csv`, one line per path and stroke and one per path with `stroke` = `all`: points, duration, points
per second, pressure range, tilt, serial gaps, messages, history entries and entries dropped as already seen.
