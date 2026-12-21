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

## s3-outputs

S3 of ADR-0084: several outputs on one GPU. Two programs, `s3-outputs.exe` and `s3-fallback.exe`. `--help` of each
lists all flags. Both exist in two ways: the .exe built in the cloud (`cargo build --release --target
x86_64-pc-windows-gnu`, copied to the machine, no Rust needed there), and a local `cargo build --release -p
s3-outputs` in `spikes` (then the files are in `target\release`). The command lines below are for PowerShell,
started in the folder that holds the two .exe files (`cd` there, or write the full path in front of each name).
A bare name is not found by PowerShell: it must be `.\s3-outputs.exe`.

- `s3-outputs`: one process, one `wgpu::Device`, one borderless fullscreen window per chosen monitor, each
  with its own surface. Per window a CSV (`window<N>.csv`: frame number and the CPU time before
  `get_current_texture`, after it, after submit and after present, in nanoseconds), and at the end a summary
  (which `--threads`, `--present` and `--backend` ran; per window the monitor rate from winit, the achieved present
  rate, the refreshes without a new frame, mean and percentile intervals, acquire and present call times, frames
  late by the CPU clock). Output goes to a folder under the temporary folder that is printed at start; `--out DIR`
  sets it. Escape in a window ends the run early. A setup error is printed and ends the program with exit code 1.
  On Windows it prints the performance counter value of time 0 of the CSVs, and for each window its swap chain
  address at start and after each rebuild.
- `--threads` has three values. `per-window`: one render thread per window. `one`: one thread for all windows; it
  presents a window when that window is due by its own refresh period and forces the present mode of every window to
  Mailbox (Immediate if Mailbox is not offered), so that no present blocks it. `one-naive`: one thread that steps
  the windows in turn, each step blocking in its present with the present mode given by `--present`; this makes every
  window run at the rate of the slowest one.
- `s3-fallback`: one borderless fullscreen window per chosen monitor with a still picture and the word
  FALLBACK, redrawn only when the system asks for it. Bad flag values end it with exit code 2, a setup error with 1.

First look at the monitors; the indices of `--monitors` are those of this list:

    .\s3-outputs.exe --list

### Runs on the machine, one command line each

Name the backend in every line. `--backend vulkan` and `--backend dx12` run the same line once per graphics API;
`auto` lets wgpu choose, and it tries Vulkan before DX12.

Ten minutes, one render thread per window, a pipeline compiled in the background every 5 seconds (per backend):

    .\s3-outputs.exe --backend dx12 --monitors all --threads per-window --present fifo --latency 2 --duration 600 --compile-every 5 --out D:\s3\per-window-dx12
    .\s3-outputs.exe --backend vulkan --monitors all --threads per-window --present fifo --latency 2 --duration 600 --compile-every 5 --out D:\s3\per-window-vulkan

Ten minutes, one thread for all windows, paced by each window's own period:

    .\s3-outputs.exe --backend dx12 --monitors all --threads one --duration 600 --compile-every 5 --out D:\s3\one-dx12

And the naive round robin as a separate data point:

    .\s3-outputs.exe --backend dx12 --monitors all --threads one-naive --present fifo --duration 600 --compile-every 5 --out D:\s3\one-naive-dx12

Without the compile, for comparison: the same lines without `--compile-every`. Other present modes and one frame of
latency: `--present mailbox`, `--present immediate`, `--latency 1` (with `--threads per-window` or `one-naive`).

Present feedback, once per graphics API, for every window (written to `present-feedback.txt` in the output folder):

    .\s3-outputs.exe --monitors all --backend vulkan --probe-present --duration 30 --out D:\s3\probe-vulkan
    .\s3-outputs.exe --monitors all --backend dx12 --probe-present --duration 30 --out D:\s3\probe-dx12

Staged loss of the device (`Device::destroy` after 20 seconds; the program builds adapter, device, pipeline and
surfaces again in the same process). The events (`events.txt`) say when the loss was noticed, how long the rebuild
took and, per window, the time from its last present before the loss to its first present after it, and the time
since the destroy call:

    .\s3-outputs.exe --backend dx12 --monitors all --duration 120 --destroy-after 20 --out D:\s3\destroy

Real GPU reset. In an elevated PowerShell (as administrator) type the next line first, and press Enter before the
program is started in a second shell: the always-on-top windows will cover every display, so the shell cannot be
used afterwards. `dxcap` is part of the Graphics Tools of Windows (an optional feature). It resets the whole GPU:
close every other program that uses the GPU first, a browser and a game too.

    Start-Sleep 25; dxcap -forcetdr

In a second shell, within 25 seconds:

    .\s3-outputs.exe --backend dx12 --monitors all --duration 120 --out D:\s3\tdr

The program prints the same loss and recovery lines as for the staged loss.

Fallback picture: start the fallback without blocking the shell, then the main program on top of it, and let
`taskkill` run after a pause that is typed in the same line. Film the displays with the slow-motion camera
(ADR-0084, "Werkzeuge"); a single frame of desktop between the kill and the fallback cannot be seen by eye.

    Start-Process .\s3-fallback.exe -ArgumentList '--monitors','all'
    Start-Process .\s3-outputs.exe -ArgumentList '--backend','dx12','--monitors','all','--duration','600'
    Start-Sleep 20; taskkill /F /IM s3-outputs.exe

### PresentMon beside it

PresentMon 2.x (console application, separate download, not built from this repository). It needs an elevated
shell or membership in the group "Performance Log Users". The run time of PresentMon has to cover the run of
`s3-outputs`. Start it with `Start-Process` (or in a second shell), then the program:

    Start-Process .\PresentMon.exe -ArgumentList '--process_name','s3-outputs.exe','--output_file','D:\s3\presentmon-per-window.csv','--qpc_time','--timed','650','--terminate_after_timed'

These flags are from README-ConsoleApplication.md of PresentMon (fetched while this was written; not run here);
`.\PresentMon.exe --help` shows the flags of the installed version. All windows are in one process, so the CSV has one
row per present of all windows together. The windows are told apart by the column `SwapChainAddress`, which
`s3-outputs` prints for each window at start (line "window N: ... swap chain address 0x...", also in `events.txt`)
and after each rebuild. The display-side columns are `MsBetweenDisplayChange`, `DisplayedTime`, `DisplayLatency`
and `PresentMode`. With `--qpc_time` the column `CPUStartQPC` is a performance counter value; `s3-outputs` prints
the counter value of time 0 of its CSVs and the counter frequency at start ("QPC at process time 0"), so that
`compile.csv` and `window<N>.csv` can be put beside the rows of PresentMon.

Without displays (a machine with a virtual X server and a software Vulkan driver) the windows can be tried with
`s3-outputs --windowed --windows 2 --duration 20`; the times from there say nothing.
