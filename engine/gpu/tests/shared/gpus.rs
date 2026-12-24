//! The GPUs that the tests compare with the CPU.

use fugator_gpu::Gpu;

/// The GPUs of this computer. Without one nothing was compared, so the test fails.
pub fn gpus() -> Vec<Gpu> {
    let gpus = Gpu::all().into_iter();
    let gpus: Vec<Gpu> = gpus.map(|gpu| gpu.expect("a GPU gives a device")).collect();
    assert!(
        !gpus.is_empty(),
        "wgpu finds no GPU, so nothing was compared; under Linux, Mesa brings one made of software (README.md)"
    );
    gpus
}
