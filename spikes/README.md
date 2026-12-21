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

S3 of ADR-0084: several outputs on one GPU. Two programs, built with `cargo build --release -p s3-outputs`
(`target\release\s3-outputs.exe` and `target\release\s3-fallback.exe`). `--help` of each lists all flags.

- `s3-outputs`: one process, one `wgpu::Device`, one borderless fullscreen window per chosen monitor, each
  with its own surface. Per window a CSV (`window<N>.csv`: frame number and the CPU time before
  `get_current_texture`, after it, after submit and after present, in nanoseconds), and at the end a summary
  (monitor rate from winit, mean and percentile intervals, frames late by the CPU clock: interval above 1.5 times
  the period). Output goes to a folder under the temporary folder that is printed at start; `--out DIR` sets it.
  Escape in a window ends the run early.
- `s3-fallback`: one borderless fullscreen window per chosen monitor with a still picture and the word
  FALLBACK, redrawn only when the system asks for it.

First look at the monitors; the indices of `--monitors` are those of this list:

    s3-outputs --list

### Runs on the machine, one command line each

Ten minutes, one render thread per window, a pipeline compiled in the background every 5 seconds:

    s3-outputs --monitors all --threads per-window --present fifo --latency 2 --duration 600 --compile-every 5 --out D:\s3\per-window

Ten minutes, one thread for all windows:

    s3-outputs --monitors all --threads one --present fifo --latency 2 --duration 600 --compile-every 5 --out D:\s3\one

Without the compile, for comparison: the same lines without `--compile-every`. Other present modes and one frame of
latency: `--present mailbox`, `--present immediate`, `--latency 1`.

Present feedback, once per graphics API (written to `present-feedback.txt` in the output folder):

    s3-outputs --monitors all --backend vulkan --probe-present --duration 30 --out D:\s3\probe-vulkan
    s3-outputs --monitors all --backend dx12 --probe-present --duration 30 --out D:\s3\probe-dx12

Staged loss of the device (`Device::destroy` after 20 seconds; the program builds adapter, device, pipeline and
surfaces again in the same process and prints, per window, the time from the loss to the first presented frame):

    s3-outputs --monitors all --duration 120 --destroy-after 20 --out D:\s3\destroy

Real GPU reset: start `s3-outputs --monitors all --duration 120 --out D:\s3\tdr`, and in a second shell, started
as administrator, run `dxcap -forcetdr` (part of the Graphics Tools of Windows, an optional feature). It resets the
whole GPU: close every other program that uses the GPU first, a browser and a game too. The program prints the
same loss and recovery lines as for the staged loss.

Fallback picture: start the fallback first, then the main program on top of it, then end the main program hard
and look at the displays:

    s3-fallback --monitors all
    s3-outputs --monitors all --duration 600
    taskkill /F /IM s3-outputs.exe

### PresentMon beside it

PresentMon 2.x (console application, separate download, not built from this repository). One CSV per process,
started in a second shell while `s3-outputs` runs:

    PresentMon.exe --process_name s3-outputs.exe --output_file D:\s3\presentmon-per-window.csv

`PresentMon.exe --help` shows the flags of the installed version; this is the generic form. The run time of PresentMon has to cover the run of `s3-outputs`; the CSV has one
row per present with the process and the window, so the windows can be told apart.

Without displays (a machine with a virtual X server and a software Vulkan driver) the windows can be tried with
`s3-outputs --windowed --windows 2 --duration 20`; the times from there say nothing.
