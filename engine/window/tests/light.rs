//! What each GPU of this computer makes of light, beside what the CPU makes of it.

mod gpus;

use fugator::picture::{Picture, begins};
use fugator::{Texels, Value};
use fugator_window::light::Light;
use gpus::{Gpu, extent};

/// A picture of these channels, one of greys or four of colours, whose rows are so wide.
fn picture(width: usize, channels: Vec<Vec<f32>>) -> Picture {
    let height = channels[0].len() / width;
    let mut texels: Vec<Texels> = channels.into_iter().map(Texels::Float).collect();
    let texels = match texels.len() {
        1 => texels.remove(0),
        _ => Texels::Vector(texels),
    };
    let size = vec![width as u32, height as u32];
    Picture::of(&Value::Raster { size, texels }).unwrap()
}

/// Where a GPU could go wrong: just before each light with which another number begins, at it and behind it, and
/// what is no light at all.
fn edges() -> Vec<f32> {
    let beside = begins()
        .into_iter()
        .flat_map(|of| [of.next_down(), of, of.next_up()]);
    let others = [
        0.0,
        -0.0,
        f32::from_bits(1),
        -f32::from_bits(1),
        f32::MIN_POSITIVE,
        1.0,
        1.0_f32.next_up(),
        -1.0,
        f32::MAX,
        f32::MIN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
        -f32::NAN,
        f32::from_bits(0x7f80_0001),
    ];
    let mut edges: Vec<f32> = beside.chain(others).collect();
    edges.resize(832, 0.5);
    edges
}

/// So many numbers below `most`, always the same ones.
fn random(count: usize, most: usize, seed: u32) -> impl Iterator<Item = usize> {
    let mut state = seed;
    std::iter::repeat_with(move || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 8) as usize % most
    })
    .take(count)
}

/// To the bit, also one picture after the other with the same [`Light`].
#[test]
fn a_gpu_makes_the_numbers_of_the_cpu() {
    let edges = edges();
    let count = 256 * 64;
    // Mostly light as it is, so that not every colour is black.
    let channel = |seed| {
        let of = random(count, 20 * edges.len(), seed);
        let of = of.map(|k| edges.get(k).copied().unwrap_or(k as f32 / 16_000.0));
        of.collect::<Vec<f32>>()
    };
    let pictures = [
        picture(64, vec![edges.clone()]),
        picture(256, (1..5).map(channel).collect()),
        picture(128, (5..9).map(channel).collect()),
        picture(128, vec![channel(9)]),
        picture(64, vec![vec![1.0; 64]]),
    ];
    for gpu in Gpu::all() {
        let mut light = Light::new(&gpu.device);
        for picture in &pictures {
            let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: extent(picture.size().into()),
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: Light::FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            let view = texture.create_view(&Default::default());
            light.shows(&gpu.device, &gpu.queue, picture, &view);
            assert!(gpu.read(&texture) == picture.rgba());
        }
    }
}

/// How much light goes to a device in one piece, it says itself.
#[test]
fn a_device_says_how_much_light_it_takes() {
    for gpu in Gpu::all() {
        let most = gpu.device.limits().max_storage_buffer_binding_size;
        assert!(Light::takes(&gpu.device, 1920 * 1080));
        assert!(!Light::takes(&gpu.device, most / 4 + 1));
    }
}
