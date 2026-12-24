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

## s2-swap

Swap a compute kernel while the picture runs ([ADR-0084](../docs/decisions/ADR-0084.md), spike S2). A
window runs compute kernels over a storage buffer of particles each frame and draws them. The buffer,
the bind groups and the pipeline layout are made once; a swap only replaces pipelines.

At start the program writes `--kernels N` WGSL files (`k000.wgsl` ...) into `--kernel-dir` (outside
the repository). Kernel `i` updates only its own slice of the buffer, so the number of particle updates is the same for
every N. The number of dispatches is not (it is N), and wgpu puts a barrier between dispatches that write the
same storage buffer, so the GPU time of a frame grows with N: a difference in frame time between 1 and 100
kernels is not compile cost. A thread polls the modification times of that folder. A batch ends when one scan (every `--poll-ms`) finds no new file; that wait is its own column
(`batch_wait_ms`) and part of save-to-picture. Then the files are read (timed) and `create_shader_module` and
`create_compute_pipeline` run on that thread (parse, validate and SPIR-V happen inside these two calls and are
not timed separately; `--cpu-only` times naga alone, so do not add its numbers to these); the new pipelines go through a channel to the render loop
and replace the old ones at the start of the next frame, all of one batch at once. A file that does not
compile is reported and the old kernel keeps running. You can edit the files by hand while it runs.
`--auto-edit-every` rewrites `--auto-edit-count` files with a changed constant, so no one needs the
keyboard. Every edited source also carries a salt made from a per-run nonce (printed at start and in the
summary) and a counter, so no edited source repeats within a run or in a later run; the start sources are
fixed, so a cold and a warm start compile the same set. `swaps.csv` has `source_seen_before`, the number of
files of the swap whose source text this run had compiled before (it should be 0). The driver's own shader
cache is not switched off by the program: it still makes later runs warmer than the first on the machine, see
below.

Everything is a command line flag; `.\s2-swap.exe --help` lists them. Output goes to `--out` (default
`<temp>/s2-swap/out`, printed at start): `frames.csv`, `swaps.csv`, `verify.csv` and `summary.txt`.

- `frames.csv`, per frame: `start_qpc`, `submitted_qpc` (after submit, before `present()`), `present_end_qpc`,
  `start_s`, interval to the previous presented frame start, CPU time, `get_current_texture`, encode and
  submit, `present`.
- `swaps.csv`, per swap: files, `source_seen_before`, `save_qpc`, `detected_qpc`, `applied_qpc`,
  `present_end_qpc`, `save_to_detect_ms`, `batch_wait_ms` (wait of the program for more files),
  `read_ms`, `create_shader_module_ms`, `create_compute_pipeline_ms`, `closed_to_sent_ms` (compile time, from
  the end of the batch), `sent_to_swap_ms`, `swap_frame`, `save_to_present_end_ms`.
- All `*_qpc` columns are QueryPerformanceCounter ticks (frequency in `summary.txt`), the clock of PresentMon's
  `--qpc_time`. The time of the save is the file's modification time.
- `save_to_present_end_ms` ends when `present()` returns on the CPU, not when the picture shows. It contains
  `batch_wait_ms`. The picture is read from PresentMon (below).
- `summary.txt`: header (adapter, backend, DX12 shader compiler, pipeline cache state, nonce), frame period, the
  largest frame time, the "CPU-side frame-start intervals above 1.5 times the period" overall and within a
  window from detection to the swap's present plus `--window-ms`, the first `--skip-frames` frames left out. That
  count is a CPU-side number of this program and not criterion 1 (with `--frame-latency 2` it is not what the
  display shows); criterion 1 is read from PresentMon. Also shown: compile errors, swaps compiled but not
  applied at the end, and the calls of `get_current_texture` that gave no image, by kind (such a frame is not
  drawn and the swaps stay queued for the next frame).

A swap is applied right after the frame's image is acquired and before anything of the frame is encoded. The
frame period comes from the monitor's refresh rate as winit reports it, or from `--period-ms`.

### Build

    cd spikes
    cargo build --release -p s2-swap

The program is `<target dir>\release\s2-swap.exe`. From the cloud, `cargo build --release --target
x86_64-pc-windows-gnu -p s2-swap` makes an `.exe` that runs without Rust.

### CPU part without a GPU

    .\s2-swap.exe --cpu-only --kernels 10 --repeat 20

Runs naga (read, parse, validate, SPIR-V) over the kernels `M` times and prints the times.

### Runs on the machine with the GPU

Close other programs that draw. Every run is one command line and needs no one at the keyboard; each
ends itself after `--duration`. Use a folder of your own per run (`--kernel-dir`, `--out`) so that cache
files and CSV files do not mix. `--cold` deletes the cache file of the kernel folder first. The display must stay on and
the Windows session unlocked during a run (no lock screen, screen saver or sleep): with the display off nothing
is shown, and the display columns of PresentMon say nothing about a picture.

PowerShell, from the folder with `s2-swap.exe` (add `--period-ms` only if winit cannot tell the refresh
rate; the program warns then):

    # swapping one kernel, 10 kernels, Vulkan, cache on; cold start, then warm start (the second run reads the file the first saved)
    .\s2-swap.exe --backend vulkan --cache on --cold --kernels 10 --auto-edit-every 5 --auto-edit-count 1 --duration 60 --kernel-dir D:\s2\v-c1 --out D:\s2\out\vulkan-cache-cold-1
    .\s2-swap.exe --backend vulkan --cache on        --kernels 10 --auto-edit-every 5 --auto-edit-count 1 --duration 60 --kernel-dir D:\s2\v-c1 --out D:\s2\out\vulkan-cache-warm-1

    # the same without cache
    .\s2-swap.exe --backend vulkan --cache off --kernels 10 --auto-edit-every 5 --auto-edit-count 1 --duration 60 --kernel-dir D:\s2\v-n1 --out D:\s2\out\vulkan-nocache-1

    # swapping ten kernels at once (cold and warm, cache on)
    .\s2-swap.exe --backend vulkan --cache on --cold --kernels 10 --auto-edit-every 5 --auto-edit-count 10 --duration 60 --kernel-dir D:\s2\v-c10 --out D:\s2\out\vulkan-cache-cold-10
    .\s2-swap.exe --backend vulkan --cache on        --kernels 10 --auto-edit-every 5 --auto-edit-count 10 --duration 60 --kernel-dir D:\s2\v-c10 --out D:\s2\out\vulkan-cache-warm-10

    # 1 and 100 kernels, one swapped
    .\s2-swap.exe --backend vulkan --cache on --kernels 1   --auto-edit-every 5 --auto-edit-count 1 --duration 60 --kernel-dir D:\s2\v-k1   --out D:\s2\out\vulkan-k1
    .\s2-swap.exe --backend vulkan --cache on --kernels 100 --auto-edit-every 5 --auto-edit-count 1 --duration 60 --kernel-dir D:\s2\v-k100 --out D:\s2\out\vulkan-k100

    # DX12 for comparison (no pipeline cache there; --cache on is ignored with a warning); the shader compiler is always named
    .\s2-swap.exe --backend dx12 --dx12-compiler fxc --kernels 10 --auto-edit-every 5 --auto-edit-count 1 --duration 60 --kernel-dir D:\s2\d-1  --out D:\s2\out\dx12-fxc-1
    .\s2-swap.exe --backend dx12 --dx12-compiler fxc --kernels 10 --auto-edit-every 5 --auto-edit-count 10 --duration 60 --kernel-dir D:\s2\d-10 --out D:\s2\out\dx12-fxc-10
    .\s2-swap.exe --backend dx12 --dx12-compiler dxc=D:\dxc\bin\x64\dxcompiler.dll --kernels 10 --auto-edit-every 5 --auto-edit-count 1 --duration 60 --kernel-dir D:\s2\d-x1 --out D:\s2\out\dx12-dxc-1

    # the state check: its own run, frame times of this run do not count
    .\s2-swap.exe --backend vulkan --kernels 10 --auto-edit-every 5 --auto-edit-count 10 --verify-state --duration 60 --kernel-dir D:\s2\v-verify --out D:\s2\out\vulkan-verify

    # present modes: add --present mailbox or --present immediate to any of the lines above

`--verify-state` copies the buffer to staging buffers right before and right after a swap (before the
new kernel runs) and compares checksums; it prints one line per swap and writes `verify.csv`. It stalls
frames. Between the two copies the program only replaces pipeline handles; it never recreates the buffer or
the bind groups. So "equal" shows that a swap touches neither, by construction, and nothing more.
`--verify-state-control` writes one value into the buffer between the two copies; every swap must then print
DIFFERENT, which shows that the check can see a lost or changed state.

`--dx12-compiler fxc` or `dxc[=PATH]` sets the shader compiler of the DX12 backend (default `fxc`); wgpu's own
default would take DXC whenever a `dxcompiler.dll` is found on the machine. The choice is printed at start and
in `summary.txt`. With `dxc` the run stops if the DLL cannot be loaded (it then reports that no adapter was
found). wgpu 31 documents `dxcompiler.dll` of DXC 1.8.2502 or newer (from the DirectXShaderCompiler releases);
`dxil.dll` of the same release probably has to lie beside it (not checked).

`--cache on` (Vulkan) says in the header of `summary.txt` and at start whether the pipeline cache file was
`accepted` (with its size), `REJECTED` by wgpu (the cache then starts empty), or absent. The file is saved
through a temporary file and a rename.

The NVIDIA driver keeps a shader cache of its own, beside the pipeline cache of this program. For a
cold run it can be switched off in the NVIDIA Control Panel under "Manage 3D settings", setting
"Shader Cache Size" to "Disabled"; this setting and where the driver keeps its files were not checked
in the cloud. A run with the driver cache on and one with it off are different runs. Because the driver keeps its own cache,
the second and later runs on the machine are warmer than the first, also with `--cache off` and `--cold`, even
though no edited source repeats.

### PresentMon beside it

PresentMon 2.x console version (the release binary is named like `PresentMon-2.x.y-x64.exe`). Its ETW session
needs an elevated PowerShell, or an account in the group "Performance Log Users" (added once, then sign in
again). Start it with `Start-Process` before the program; `--terminate_on_proc_exit` ends it when `s2-swap.exe`
has exited, so nobody presses Ctrl+C. The options below were read in PresentMon's `README-ConsoleApplication.md`
on GitHub; `PresentMon --help` of the version you use is the last word:

    Start-Process -FilePath D:\tools\PresentMon-2.x.y-x64.exe -ArgumentList '--process_name','s2-swap.exe','--qpc_time','--terminate_on_proc_exit','--no_console_stats','--output_file','D:\s2\out\vulkan-cache-warm-1\presentmon.csv'
    Start-Sleep -Seconds 2
    .\s2-swap.exe --backend vulkan --cache on --kernels 10 --auto-edit-every 5 --duration 60 --kernel-dir D:\s2\v-c1 --out D:\s2\out\vulkan-cache-warm-1

With `--qpc_time` the column `CPUStartQPC` of PresentMon is in the same ticks as the `*_qpc` columns here (both
are QueryPerformanceCounter). Match a row to a frame by `CPUStartQPC` near `submitted_qpc` of `frames.csv`.

- Criterion 1 (frame times on the display): `MsBetweenDisplayChange` (how long the previous frame was shown),
  rows near a swap against the other rows. `PresentMode` of the same rows says how the frame was presented;
  record it per run, since windowed Vulkan and DX12 can take different present paths. The NVIDIA Control Panel
  setting "Vulkan/OpenGL present method" belongs to the run too.
- Save to the first picture (criterion 3): the displayed time of the present of `swap_frame` minus
  `save_qpc` of the swap, that is the row of `swap_frame` with `MsUntilDisplayed` (time from `Present()` to
  display) added to its `CPUStartQPC`. Both are columns of PresentMon 2.x; `--no_track_display` would remove
  them.
