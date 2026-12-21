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
the repository). Kernel `i` updates only its own slice of the buffer, so the work is the same for every
N. A thread polls the modification times of that folder. Files that changed together are read, parsed,
validated and written as SPIR-V with naga (timed), then `create_shader_module` and
`create_compute_pipeline` run on that thread; the new pipelines go through a channel to the render loop
and replace the old ones at the start of the next frame, all of one batch at once. A file that does not
compile is reported and the old kernel keeps running. You can edit the files by hand while it runs.
`--auto-edit-every` rewrites `--auto-edit-count` files with a changed constant, so no one needs the
keyboard.

Everything is a command line flag; `s2-swap --help` lists them. Output goes to `--out` (default
`<temp>/s2-swap/out`, printed at start): `frames.csv` (per frame: start, interval to the previous
frame start, CPU time, `get_current_texture`, encode and submit, `present`), `swaps.csv` (per swap: the
files, time from save to detection, read, parse, validate, SPIR-V, `create_shader_module`,
`create_compute_pipeline`, the frame of the swap, time from save to the end of `present()` of the first
frame with the new kernel), `verify.csv` and `summary.txt` (frame period, the largest frame time, frames
above 1.5 times the period overall and within a window from detection to the swap's present plus
`--window-ms`; the first `--skip-frames` frames are left out). The time of the save is the file's
modification time. The frame period comes from the monitor's refresh rate as winit reports it, or from
`--period-ms`.

### Build

    cd spikes
    cargo build --release -p s2-swap

The program is `<target dir>\release\s2-swap.exe`. From the cloud, `cargo build --release --target
x86_64-pc-windows-gnu -p s2-swap` makes an `.exe` that runs without Rust.

### CPU part without a GPU

    s2-swap --cpu-only --kernels 10 --repeat 20

Runs naga (read, parse, validate, SPIR-V) over the kernels `M` times and prints the times.

### Runs on the machine with the GPU

Close other programs that draw. Every run is one command line and needs no one at the keyboard; each
ends itself after `--duration`. Use a folder of your own per run (`--kernel-dir`, `--out`) so that cache
files and CSV files do not mix. `--cold` deletes the cache file of the kernel folder first.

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

    # DX12 for comparison (no pipeline cache there; --cache on is ignored with a warning)
    .\s2-swap.exe --backend dx12 --kernels 10 --auto-edit-every 5 --auto-edit-count 1 --duration 60 --kernel-dir D:\s2\d-1  --out D:\s2\out\dx12-1
    .\s2-swap.exe --backend dx12 --kernels 10 --auto-edit-every 5 --auto-edit-count 10 --duration 60 --kernel-dir D:\s2\d-10 --out D:\s2\out\dx12-10

    # the state check: its own run, frame times of this run do not count
    .\s2-swap.exe --backend vulkan --kernels 10 --auto-edit-every 5 --auto-edit-count 10 --verify-state --duration 60 --kernel-dir D:\s2\v-verify --out D:\s2\out\vulkan-verify

    # present modes: add --present mailbox or --present immediate to any of the lines above

`--verify-state` copies the buffer to staging buffers right before and right after a swap (before the
new kernel runs) and compares checksums; it prints one line per swap and writes `verify.csv`. It stalls
frames.

The NVIDIA driver keeps a shader cache of its own, beside the pipeline cache of this program. For a
cold run it can be switched off in the NVIDIA Control Panel under "Manage 3D settings", setting
"Shader Cache Size" to "Disabled"; this setting and where the driver keeps its files were not checked
in the cloud. A run with the driver cache on and one with it off are different runs.

### PresentMon beside it

PresentMon 2.x console version, started in a second window before the program (generic form; the
options other than the two named here are listed by `PresentMon --help`, and were not checked in the
cloud):

    PresentMon.exe --process_name s2-swap.exe --output_file D:\s2\out\vulkan-cache-warm-1\presentmon.csv

Stop it (Ctrl+C) after the program has ended.
