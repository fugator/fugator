"""Scratch, never to be merged: a copy of wgpu-hal whose Direct3D 12 loses its device by request.

REMOVE_AT_SUBMIT=n    really removes the device before the n-th submit
REMOVE_AFTER_SUBMIT=n the same right after it
REMOVE_AT_PIPELINE=n  the same before the n-th compute pipeline
DROP_FROM=n           hands over no work from the n-th submit on, and says nothing
"""
import sys

folder = sys.argv[1]


def patch(name, old, new):
    path = f"{folder}/src/dx12/{name}"
    text = open(path, encoding="utf-8").read()
    assert text.count(old) == 1, (name, text.count(old), old)
    open(path, "w", encoding="utf-8", newline="\n").write(text.replace(old, new))


patch("mod.rs", """            unsafe { self.raw.ExecuteCommandLists(&temp_lists) }
""", """            let k = 1 + SUBMITS.fetch_add(1, core::sync::atomic::Ordering::SeqCst);
            let remove = || {
                let mut device: Option<Direct3D12::ID3D12Device5> = None;
                unsafe { self.raw.GetDevice(&mut device) }.unwrap();
                unsafe { device.unwrap().RemoveDevice() };
            };
            if at("REMOVE_AT_SUBMIT") == Some(k) {
                remove();
            }
            if at("DROP_FROM").is_none_or(|n| k < n) {
                unsafe { self.raw.ExecuteCommandLists(&temp_lists) }
            }
            if at("REMOVE_AFTER_SUBMIT") == Some(k) {
                remove();
            }
""")
path = f"{folder}/src/dx12/mod.rs"
with open(path, "a", encoding="utf-8", newline="\n") as f:
    f.write("""
static SUBMITS: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
static PIPELINES: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
fn at(name: &str) -> Option<usize> {
    std::env::var(name).ok()?.parse().ok()
}
""")
patch("device.rs", """    ) -> Result<super::ComputePipeline, crate::PipelineError> {
""", """    ) -> Result<super::ComputePipeline, crate::PipelineError> {
        let k = 1 + super::PIPELINES.fetch_add(1, core::sync::atomic::Ordering::SeqCst);
        if super::at("REMOVE_AT_PIPELINE") == Some(k) {
            unsafe { self.raw.cast::<Direct3D12::ID3D12Device5>().unwrap().RemoveDevice() };
        }
""")
