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

Getting the program, in one of two ways. The build that is measured is the first one:

- The `.exe` built in the cloud, `cargo build --release --target x86_64-pc-windows-gnu -p s1-pen`
  (it lies at `<target dir>\x86_64-pc-windows-gnu\release\s1-pen.exe`). Copy that one file to the
  Windows machine, for example to `D:\s1\s1-pen.exe`. No Rust is needed there, and the "Measuring"
  section above about cloning and Rust does not apply. It imports only system DLLs (`Wintab32.dll` is
  loaded at run time and may be missing).
- Or build it there, with Rust and the MSVC toolchain as above: `cargo build --release -p s1-pen`; the
  program is then `target\release\s1-pen.exe` (under `spikes\`).

Every command line below is for Windows PowerShell, with the program as `.\s1-pen.exe` from its folder
(or its full path). Options (`.\s1-pen.exe --help` prints them):

    --list              print the monitors and exit
    --monitor N         borderless fullscreen on monitor N (the Huion is a display of its own)
    --windowed          a normal window (the default)
    --paths winit,ink,wintab   the paths that listen (default: all three)
    --draw PATH         the path whose points are drawn (default: the first that delivers a point)
    --duration SECS     exit by itself after SECS seconds
    --out DIR           output folder (default: a folder under the temp dir, printed at start)

Keys in the window: `C` clears the picture, `Esc` quits.

### Run

`--draw wintab` and the picture of WinTab points fit only with `--monitor N` on the display the tablet
maps to: WinTab maps the whole tablet to the window. Counts do not depend on it.

The Huion driver is set differently for two sessions: in the driver's pen settings (Huion Tablet), "Windows
Ink" on for the first, off for the second. Restart the program after changing it. In each session the same
strokes are drawn, a few slow and a few fast, each with the tip lifted at the end, and `Esc` ends a run.

1. `.\s1-pen.exe --list`, note the number N of the Huion display.
2. "Windows Ink" on, all paths at once: `.\s1-pen.exe --monitor N --out D:\s1-ink-on-all`.
3. Same setting, Windows Ink and winit alone: `.\s1-pen.exe --monitor N --paths winit,ink --out D:\s1-ink-on-ink`.
4. Same setting, WinTab alone: `.\s1-pen.exe --monitor N --paths wintab --out D:\s1-ink-on-wintab`.
5. "Windows Ink" off in the driver, and the same three runs with `--out D:\s1-ink-off-all`,
   `D:\s1-ink-off-ink`, `D:\s1-ink-off-wintab`.

An open WinTab context may change how many pointer messages the driver sends (or the reverse), so the runs
with one path alone are the ones to compare with the runs with all three. A path that shows no points in the
run with all three is also run alone.

At start the program prints the output folder, `QueryPerformanceFrequency` (the unit of the QPC columns),
and what `WTInfo` says about the device (name, packet rate, pressure range, orientation); it says if
`Wintab32.dll` is missing and goes on with the other paths. At the end of each stroke it prints, per path,
the points, the duration, points per second, the pressure range, the pressure repeats, whether tilt came (a
tilt value that is not zero), and the serial gaps (WinTab), the messages and history entries (Windows Ink)
or the points of the same message (winit). At the end it prints per path the totals, and for WinTab the
packets with pressure but no tip button and the other way round.

### Output

`points.csv`, one line per point, oldest first within a message:

| column | meaning |
| --- | --- |
| `path` | `winit`, `ink` or `wintab` |
| `stroke` | stroke number of that path (0: the tip is not on the surface) |
| `seq` | running number of the point within the path |
| `own_time` | the path's own time: QPC ticks (`PerformanceCount`; ticks per second is `qpc_hz` of `summary.csv`) for Ink, milliseconds (`pkTime`) for WinTab, empty for winit |
| `serial` | WinTab serial number, Ink `frameId`; for winit the number of the pointer message the event came from (only when `ink` listens), else empty |
| `arrival_s` | arrival (`Instant`) in seconds since the program started |
| `arrival_qpc` | arrival as `QueryPerformanceCounter` ticks (Windows), unit `qpc_hz` |
| `x`, `y` | pixels of the window |
| `pressure_raw`, `pressure` | the path's value (Ink 0..1024, WinTab as the driver reports it) and 0..1; winit gives no force at raw pressure 0, so its `pressure` is empty where Ink writes 0 |
| `tilt_1`, `tilt_2` | raw: winit tilt x and y, Ink `tiltX` and `tiltY` (degrees), WinTab azimuth and altitude (tenths of a degree) |
| `flags` | buttons or contact flags as the path gives them |

Contact (`stroke` above 0) is the tip: winit tip button, Ink `POINTER_FLAG_INCONTACT`, WinTab button 0 (`pkButtons` bit 0). WinTab pressure is not used for it, so strokes split alike on every path.

`summary.csv`, one line per path and stroke and one per path with `stroke` = `all`:

| column | meaning |
| --- | --- |
| `points` | points of the stroke, the tip-up point included |
| `duration_s` | span from the first to the last point of the stroke, on the path's own time (Ink QPC, WinTab ms) where it has one, on arrival (`Instant`) for winit. In the `all` row: the sum of these spans, the time the pen was drawing; pauses between strokes are not in it |
| `points_per_s` | (points - 1) / `duration_s`; in the `all` row the sum of (points - 1) over the sum of the spans |
| `pressure_raw_min`, `pressure_raw_max`, `pressure_min`, `pressure_max` | pressure range of the stroke |
| `pressure_repeats` | points whose `pressure` equals that of the point before in the stroke. winit 0.31.0-beta.5 gives every history entry of one pointer message the pressure of the newest state, so its repeats are on top of the natural repeats that Ink shows |
| `same_message` | winit only, with `ink` listening: points that came from the same pointer message as the point before |
| `tilt` | some tilt value of the stroke is not zero (from the points; a driver that fills zeros reads `false`) |
| `tilt_1_min`, `tilt_1_max`, `tilt_2_min`, `tilt_2_max` | range of the two raw tilt values |
| `serial_gaps` | WinTab: serial numbers missing between points of the stroke |
| `messages`, `history_entries`, `duplicates` | Ink: pointer messages that brought points of the stroke; the entries of them that became points of the stroke plus the entries dropped as already seen; the dropped ones. Hover entries before the tip touches or after it lifts are not counted |
| `qpc_hz` | `QueryPerformanceFrequency`, ticks per second of the QPC columns |
