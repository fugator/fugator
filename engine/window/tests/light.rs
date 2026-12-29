//! What each GPU of this computer makes of light, beside what the CPU makes of it.

mod gpus;

use std::sync::{Mutex, PoisonError};

use fugator::picture::{Picture, begins};
use fugator::{Outcome, Program, Recording, Size, Texels, Tick, Value, run, run_on};
use fugator_gpu::{Host, first};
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
        // Larger than the one before it, smaller, and as many texels in other rows.
        picture(256, vec![channel(9)]),
        picture(64, vec![vec![1.0; 64]]),
        picture(64, (1..5).map(|_| vec![0.25; 64]).collect()),
        picture(256, (1..5).map(channel).collect()),
        picture(128, (5..9).map(channel).collect()),
    ];
    for gpu in Gpu::all() {
        let mut light = Light::new(&gpu.device, &gpu.queue);
        for picture in &pictures {
            assert!(shown(&gpu, &mut light, picture) == picture.rgba());
        }
    }
}

/// What this GPU makes of a picture.
fn shown(gpu: &Gpu, light: &mut Light, picture: &Picture) -> Vec<u8> {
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
    gpu.read(&texture)
}

/// Programs whose value is a picture, or which give one to each of two outputs. What each kernel gives lies one behind the
/// other in one buffer.
const PROGRAMS: [&str; 4] = [
    "(generate (rel 1.0) (fn [p] (* p.uv.x (/ (float t) 4.0))))",
    "(generate (rel 1.0) (fn [p] (rgba p.uv.x (* 0.25 (float t)) p.uv.y 0.5)))",
    // A cell takes each of its channels on its own, as the first one is not finite in places (FINITE-05).
    "(let [colour (generate (rel 1.0) (fn [p] (rgb (/ p.uv.x (float (- p.px.y 30))) 0.5 (float t))))] (prev colour colour))",
    "(do (output links (generate (rel 1.0) (fn [p] (rgb p.uv.x p.uv.y (* 0.25 (float t))))))
         (output rechts (generate (rel 0.5) (fn [p] p.uv.y))))",
];

/// The pictures that a tick gives, those of the outputs before its value.
fn pictures(outcome: Outcome) -> Vec<Vec<Picture>> {
    let Outcome::Values { ticks, .. } = outcome else {
        panic!("{outcome:?}")
    };
    let of_a_tick = |Tick { value, effects, .. }: Tick| {
        let shown = effects.into_iter().filter(|of| of.is_shown);
        let values = shown.map(|of| of.value).chain(value);
        let pictures = values.filter(|of| *of != Value::Unit);
        let pictures = pictures.map(|of| Picture::try_from(of).expect("it is a picture"));
        pictures.collect()
    };
    ticks.into_iter().map(of_a_tick).collect()
}

/// Whoever uses the device that programs and windows have together has this, as one test destroys it.
static TOGETHER: Mutex<()> = Mutex::new(());

/// What no window shows from where it lies comes back as ever: no picture, one so small that a text says its texels, and
/// more than one, or one that goes elsewhere.
#[test]
fn whatever_else_a_gpu_computes_comes_back() {
    let _alone = TOGETHER.lock().unwrap_or_else(PoisonError::into_inner);
    let mut computes = fugator_gpu::Gpu::best_to_show(|_| {}).expect("this computer has a GPU");
    let number = "(generate (rel 1.0) (fn [p] p.uv.x))";
    for (body, size) in [
        ("(generate (rel 1.0) (fn [p] p.px.x))", Size::Of(32, 16)),
        ("(generate (rel 1.0) (fn [p] p.uv))", Size::Of(32, 16)),
        ("(generate (vox 8 8 8) (fn [p] p.uvw.x))", Size::Of(32, 16)),
        (number, Size::Of(8, 8)),
        (&format!("(vec2 1.0 (sum {number}))"), Size::Of(32, 16)),
        (&format!("[{number} {number}]"), Size::Of(32, 16)),
        // What goes to a port that no window shows.
        (&format!("(send {number} -> links)"), Size::Of(32, 16)),
    ] {
        let program = Program { text: body, size };
        let once = Recording::ticks(1);
        let expected = run(&program, &once);
        assert!(matches!(expected, Outcome::Values { .. }), "{expected:?}");
        assert_eq!(run_on(&program, &once, &mut computes), expected, "{body}");
    }
}

/// A picture that a program has computed on the GPU of a window stays there: the window shows it from where it lies, and
/// the CPU gets none of its texels until someone asks for them.
#[test]
fn a_picture_stays_on_the_gpu_of_the_window() {
    let _alone = TOGETHER.lock().unwrap_or_else(PoisonError::into_inner);
    let size = Size::Of(128, 70);
    let mut computes = fugator_gpu::Gpu::best_to_show(|_| {}).expect("this computer has a GPU");
    let host = Host::now();
    let shared = first(host.adapters(), |gpu| host.opens(gpu), |_| {});
    let shared = shared.expect("it is open already");
    let window = Gpu {
        device: shared.device.clone(),
        queue: shared.queue.clone(),
    };
    let mut light = Light::new(&window.device, &window.queue);
    let mut all = Vec::new();
    for body in PROGRAMS {
        let text = format!(
            "(Venue halle (Output links :display 1) (Output rechts :display 2)) (let [t (+ (prev t 0) 1)] {body})"
        );
        let program = Program { text: &text, size };
        let three = Recording::ticks(3);
        let expected = pictures(run(&program, &three));
        let before = computes.travelled().down;
        let given = pictures(run_on(&program, &three, &mut computes));
        let came = computes.travelled().down - before;
        assert!(came < 4 * 128, "{came} bytes came back of {text}");
        assert_eq!(given.len(), expected.len());
        for (given, expected) in given.iter().zip(expected) {
            assert_eq!(given.len(), expected.len());
            for (given, expected) in given.iter().zip(expected) {
                assert_eq!(given.size(), expected.size());
                assert!(
                    shown(&window, &mut light, given) == expected.rgba(),
                    "{text}"
                );
                all.push((given.clone(), expected));
            }
        }
    }
    // It lies there still, also after the program is gone. Whoever has another device gets it by way of the CPU.
    drop(computes);
    let others = Gpu::all();
    let last = all.split_off(all.len() - 2);
    for (given, expected) in &all {
        let other = &others[0];
        let mut light = Light::new(&other.device, &other.queue);
        assert!(shown(other, &mut light, given) == expected.rgba());
        assert!(given.light() == expected.light());
    }
    // Of these nobody has asked for the texels yet, so they go with the device.
    shared.device.destroy();
    for (given, expected) in &last {
        assert!(given.light().iter().flatten().all(|&light| light == 0.0));
        assert!(expected.light() != given.light());
    }
    assert!(shared.is_lost());
    let host = Host::now();
    let anew = first(host.adapters(), |gpu| host.opens(gpu), |_| {});
    assert!(!anew.expect("it opens anew").is_lost());
}
