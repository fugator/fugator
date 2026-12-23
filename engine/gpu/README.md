# engine/gpu

The part of the engine that computes on the GPU, and the only one that depends on wgpu
([ADR-0117](../../docs/decisions/ADR-0117.md)). It grows beside the part for the CPU and computes
only what that part already computes ([ADR-0119](../../docs/decisions/ADR-0119.md)). It opens no
window and draws nothing.

It is a workspace of its own with its own `Cargo.lock`, so the engine in the folder above builds
without a crate from outside; a test here reads the lock file of that folder and says so.

So far it computes the eight operators over many values at once. No program reaches it yet: that
begins with the delegate of `generate` (#391).

```
Cargo.toml         wgpu with Vulkan, Direct3D 12 and Metal; no other crate from outside
src/kernel.rs      a kernel: the steps every lane goes through, each with its type
src/wgsl.rs        a kernel as WGSL
src/gpu.rs         the devices wgpu finds, and one kernel run on one of them and read back
src/lanes.rs       values of one type, one for each lane
tests/operators.rs the same computations on the GPU and on the CPU, compared bit by bit
../deny.toml       the licences a crate may carry (ADR-0083)
```

## One step after the other

WGSL lets the compiler of a shader reorder steps over `Float` and draw them together, and the
compilers of Mesa and Windows do: `(+ (- a b) b)` came out as `a`, with other bits than the CPU gives,
which rounds after each step. So the shader hides the value of every step that rounds from its
compiler (`rounded` in `src/wgsl.rs`). What that costs on a graphics card is not measured.

## The comparison with the CPU

Each computation goes to the GPU as a kernel over some 8 000 lanes, and to the engine as a program
for each lane. Both have to give the same bits. Two kinds of lanes are counted and set aside:

- a number leaves the finite ones: the engine stops there (box `non-finite` of `20-expressions`);
- a subnormal number occurs, also between two steps: WGSL lets a GPU take it as zero, some do, and
  what that means at a comparison is an open question (NR-100).

Where no step rounds a `Float`, every GPU has to agree: over `Int` and `Bool`, and at `<`, `=` and a
change of the sign on the inputs themselves. Where a step rounds, also before a comparison, only a
GPU made of software has to agree to the bit; a graphics card may round otherwise, and there the test
says how many lanes differ and does not fail. How a card is judged is still to be decided (AN-03,
NR-100).

Without any GPU the tests fail, because then nothing was compared.

## Checks

In this folder; Cargo builds into `../target/gpu/`, which git and `risk` leave out:

```
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --release --locked -- --nocapture
cargo deny check licenses
```

`--nocapture` shows how many lanes each computation compared and set aside. With `--release` the
shaders are compiled as in use; without it, wgpu asks the compiler of Windows for no optimisation.
A computer without a graphics card needs a GPU made of software: under Debian and Ubuntu the
package `mesa-vulkan-drivers`; Windows brings one. The last line needs
[cargo-deny](https://github.com/EmbarkStudios/cargo-deny), a tool and no crate of the engine.

At GitHub, `.github/workflows/engine-gpu.yml` runs the first three on Linux and Windows, and the
licences on Linux, for every pull request that changes something here or in the engine it is
compared with. The check of the licences sees every crate some system builds, not those that only
stand in `Cargo.lock` because a crate could ask for them.
