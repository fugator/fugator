//! The window drawn into a texture, by each GPU of this computer: the texels of a picture are there, and what the desk
//! shows stands beside them. It needs a GPU, as the tests of `../gpu` do.

mod gpus;

use std::sync::atomic::Ordering;
use std::time::Duration;

use egui::epaint::{ClippedPrimitive, Primitive};
use egui::{Pos2, RawInput, Rect, Vec2};
use fugator::Size;
use fugator::command::{Shown, Told};
use fugator::mapping::{Side, Surface};
use fugator::medium::Fit;
use fugator::picture::Picture;
use fugator::play::Seen;
use fugator::project::{File, Project};
use fugator::{Texels, Value};
use fugator_window::areas::Areas;
use fugator_window::desk::Desk;
use fugator_window::paint::{PICTURE, Painter, Target, is_lost};
use fugator_window::performer::{Latest, News};
use fugator_window::projector::{Slate, on_the_wall};
use fugator_window::thrown::Thrown;
use gpus::{Gpu, extent};

/// The window, in pixels.
const SIZE: [u32; 2] = [512, 256];

/// A picture of this size in which no two texels beside each other are alike.
fn picture([width, height]: [u32; 2]) -> Picture {
    let texels = (0..width * height).map(|k| ((k * 37) % 256) as f32 / 256.0);
    let value = Value::Raster {
        size: vec![width, height],
        texels: Texels::Float(texels.collect()),
    };
    Picture::of(&value).unwrap()
}

/// What a desk looks like that has taken this picture, as rows of pixels.
fn drawn(
    painter: &mut Painter,
    gpu: &Gpu,
    desk: &mut Desk,
    of: Option<Picture>,
    scale: f32,
) -> Vec<u8> {
    let context = egui::Context::default();
    context.set_fonts(fugator_window::of_this_computer().unwrap());
    context.set_pixels_per_point(scale);
    if let Some(picture) = &of {
        painter.picture(picture).unwrap();
    }
    desk.takes(&Latest {
        number: 1,
        shown: Shown {
            value: Some("a value".to_string()),
            effects: Vec::new(),
            picture: None,
            no_picture: None,
            is_dark: false,
            given: None,
        },
        sees: of.as_ref().map(Picture::format),
        picture: of,
        late: 0,
        seen: Seen::default().into(),
        version: 1,
    });
    let texture = target(gpu);
    let view = texture.create_view(&Default::default());
    let points = Vec2::from(SIZE.map(|side| side as f32 / scale));
    let mut areas = Areas::default();
    // The first frame finds out how much place everything takes.
    for _ in 0..3 {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, points)),
            ..RawInput::default()
        };
        let mut output = context.run_ui(input, |ui| assert!(desk.show(&mut areas, ui).is_empty()));
        let primitives = context.tessellate(output.shapes, output.pixels_per_point);
        painter.take(&mut output.textures_delta);
        let target = Target {
            view: &view,
            size: SIZE,
            pixels_per_point: output.pixels_per_point,
        };
        assert!(!painter.is_busy(Duration::ZERO));
        painter.paint(target, &primitives);
        assert!(!painter.is_busy(Duration::from_secs(60)));
        painter.let_go(&mut output.textures_delta);
    }
    gpu.read(&texture)
}

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// What a window is drawn into here.
fn target(gpu: &Gpu) -> wgpu::Texture {
    gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: extent(SIZE),
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

fn painter(gpu: &Gpu) -> Painter {
    Painter::new(gpu.device.clone(), gpu.queue.clone(), FORMAT)
}

/// Whether the picture lies in the window from this pixel on, each texel on a pixel of its own.
fn lies_at(window: &[u8], picture: &Picture, from: [usize; 2]) -> bool {
    let (width, height) = picture.size();
    let (width, height) = (width as usize, height as usize);
    let row = 4 * SIZE[0] as usize;
    let rgba = picture.rgba();
    // The filter of the texture may be off by one in the last place.
    let is_like = |(a, b): (&u8, &u8)| a.abs_diff(*b) <= 1;
    (0..height).all(|y| {
        let at = (from[1] + y) * row + 4 * from[0];
        let seen = &window[at..at + 4 * width];
        seen.iter().zip(&rgba[4 * width * y..]).all(is_like)
    })
}

/// Alone the picture takes as much of the window as it can, in its proportion and over black. A picture that fits just
/// so is there texel by texel.
#[test]
fn the_picture_is_there_texel_by_texel() {
    for gpu in Gpu::all() {
        for scale in [1.0, 1.25, 2.0] {
            // As high as the window, and in the middle of it.
            let of = picture([200, SIZE[1]]);
            let mut desk = alone();
            let window = drawn(&mut painter(&gpu), &gpu, &mut desk, Some(of.clone()), scale);
            assert!(lies_at(&window, &of, [156, 0]), "at {scale}");
            let black = [0, 0, 0, 255];
            let pixel = |x: usize| &window[4 * x..4 * x + 4];
            assert!((0..156).chain(356..512).all(|x| pixel(x) == black));
        }
    }
}

/// What a window of this size shows that has nothing but this picture.
fn alone_on_the_wall(painter: &mut Painter, gpu: &Gpu, of: Option<&Picture>) -> Vec<u8> {
    if let Some(of) = of {
        painter.picture(of).unwrap();
    }
    let texture = target(gpu);
    let target = Target {
        view: &texture.create_view(&Default::default()),
        size: SIZE,
        pixels_per_point: 1.0,
    };
    painter.paint(target, &on_the_wall(of.map(Picture::format), SIZE));
    gpu.read(&texture)
}

/// A projector gets the same: the picture as large as it fits, in the middle, over black, and black alone before the first
/// one (DEVICE-69).
#[test]
fn the_wall_shows_the_picture_and_nothing_else() {
    for gpu in Gpu::all() {
        let mut painter = painter(&gpu);
        let black = [0, 0, 0, 255];
        let is_black = |window: &[u8]| window.chunks(4).all(|pixel| pixel == black);
        assert!(is_black(&alone_on_the_wall(&mut painter, &gpu, None)));
        let of = picture([200, SIZE[1]]);
        let window = alone_on_the_wall(&mut painter, &gpu, Some(&of));
        assert!(lies_at(&window, &of, [156, 0]));
        for row in window.chunks(4 * SIZE[0] as usize) {
            assert!(is_black(&row[..4 * 156]) && is_black(&row[4 * 356..]));
        }
        let of = picture([SIZE[0], 100]);
        let window = alone_on_the_wall(&mut painter, &gpu, Some(&of));
        assert!(lies_at(&window, &of, [0, 78]));
        assert!(is_black(&window[..4 * SIZE[0] as usize * 78]));
        // Another program begins: nothing of this one is left.
        assert!(is_black(&alone_on_the_wall(&mut painter, &gpu, None)));
    }
}

/// RASTER-27, DEVICE-71: a picture of another size than the wall lies there as its output says: as a whole, over all of the
/// wall with its edge cut off, or drawn out in both directions. Alone in the window with the desk it lies in the same way.
#[test]
fn a_picture_lies_on_the_wall_as_its_output_says() {
    let grey = |size: [u32; 2]| {
        let texels = vec![0.5; (size[0] * size[1]) as usize];
        let texels = Texels::Float(texels);
        let size = size.to_vec();
        Picture::of(&Value::Raster { size, texels }).unwrap()
    };
    let wide = picture([SIZE[0] + 100, SIZE[1]]);
    for gpu in Gpu::all() {
        let mut painter = painter(&gpu);
        for fit in [Fit::Contain, Fit::Cover, Fit::Stretch] {
            for size in [[64, 8], [16, 64], [600, 300], [512, 256]] {
                let of = grey(size).lying(fit);
                let window = alone_on_the_wall(&mut painter, &gpu, Some(&of));
                let [left, top, width, height] = fit.lies(size, SIZE);
                let within = |at: f64, from: f64, sides: f64| from <= at && at <= from + sides;
                for (k, pixel) in window.chunks(4).enumerate() {
                    let x = (k % SIZE[0] as usize) as f64 + 0.5;
                    let y = (k / SIZE[0] as usize) as f64 + 0.5;
                    let is_there = within(x, left, width) && within(y, top, height);
                    assert_eq!(pixel[0] > 0, is_there, "{fit:?} {size:?} at {x} {y}");
                }
                let mut desk = alone();
                assert_eq!(drawn(&mut painter, &gpu, &mut desk, Some(of), 1.0), window);
            }
        }
        // As high as the wall and wider: the middle is there texel by texel.
        let of = wide.clone().lying(Fit::Cover);
        let window = alone_on_the_wall(&mut painter, &gpu, Some(&of));
        let [row, whole] = [SIZE[0], SIZE[0] + 100].map(|width| 4 * width as usize);
        let is_like = |(a, b): (&u8, &u8)| a.abs_diff(*b) <= 1;
        for (seen, texels) in window.chunks(row).zip(of.rgba().chunks(whole)) {
            assert!(seen.iter().zip(&texels[4 * 50..]).all(is_like));
        }
    }
}

/// On a projector the picture lies as the mapping says, as it does alone in the window with the desk, and its test grid is
/// to be seen there with letters.
#[test]
fn a_projector_shows_the_mapping() {
    let mut half = Surface::whole("a".to_string());
    for (k, y) in [(1, 0.0), (3, 1.0)] {
        assert!(half.puts(Side::Wall, k, [0.5, y]));
    }
    let of = picture(SIZE);
    for gpu in Gpu::all() {
        let shows = |thrown: &Thrown| {
            let mut painter = painter(&gpu);
            painter.picture(&of).unwrap();
            let texture = target(&gpu);
            let target = Target {
                view: &texture.create_view(&Default::default()),
                size: SIZE,
                pixels_per_point: 1.0,
            };
            Slate::new(egui::FontDefinitions::default()).draws(
                &mut painter,
                target,
                Some(of.format()),
                thrown,
            );
            gpu.read(&texture)
        };
        let surfaces = [half.clone()];
        assert!(lies_at(&shows(&Thrown::default()), &of, [0, 0]));
        assert_eq!(
            shows(&Thrown::of("wand", &surfaces, false, None)),
            thrown(&gpu, &of, &surfaces)
        );
        let grid = shows(&Thrown::of("wand", &surfaces, true, None));
        let lit = grid.chunks(4).enumerate().filter(|(_, of)| of[0] > 0);
        let (left, right): (Vec<_>, Vec<_>) =
            lit.partition(|(k, _)| k % (SIZE[0] as usize) < SIZE[0] as usize / 2 + 3);
        assert!(!left.is_empty() && right.is_empty());
    }
}

/// A desk that shows nothing but the picture.
fn alone() -> Desk {
    let mut desk = Desk::new("a.fuga".to_string(), Size::Unknown);
    let context = egui::Context::default();
    context.set_fonts(fugator_window::of_this_computer().unwrap());
    let input = RawInput {
        events: vec![egui::Event::Key {
            key: fugator_window::desk::ALONE,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
        ..RawInput::default()
    };
    let output = context.run_ui(input, |ui| {
        assert!(desk.show(&mut Areas::default(), ui).is_empty())
    });
    output.drop_without_applying_deltas();
    assert!(desk.is_alone());
    desk
}

/// Beside the Controls and above what the engine says there is less place for it, and those stand there in light on dark.
#[test]
fn the_desk_stands_beside_the_picture() {
    for gpu in Gpu::all() {
        let mut painter = painter(&gpu);
        let mut desk = Desk::new("a.fuga".to_string(), Size::Unknown);
        let program = "(Control speed :default 1.0 :range [0 4])\n(control speed)";
        let file = File {
            name: "a.fuga".to_string(),
            text: program.to_string(),
        };
        desk.hears(News::Begins(Project::new(file, Vec::new()).unwrap()));
        desk.hears(News::Told(Told::Findings(Vec::new())));
        let of = picture([200, SIZE[1]]);
        let window = drawn(&mut painter, &gpu, &mut desk, Some(of.clone()), 1.0);
        assert!(!lies_at(&window, &of, [156, 0]));
        let light = |[x, y]: [usize; 2], [width, height]: [usize; 2]| {
            let row = 4 * SIZE[0] as usize;
            let rows = (y..y + height).map(|y| &window[y * row + 4 * x..][..4 * width]);
            rows.flat_map(|row| row.chunks(4))
                .filter(|of| of[0] > 120)
                .count()
        };
        assert!(light([240, 0], [270, 60]) > 20, "no Control on the right");
        assert!(light([0, 230], [60, 26]) > 20, "no name at the bottom");
    }
}

/// What is thrown of a picture that lies over all of the target.
fn thrown(gpu: &Gpu, of: &Picture, surfaces: &[Surface]) -> Vec<u8> {
    let mut painter = painter(gpu);
    painter.picture(of).unwrap();
    let context = egui::Context::default();
    let texture = target(gpu);
    let view = texture.create_view(&Default::default());
    let everywhere = Rect::from_min_size(Pos2::ZERO, Vec2::from(SIZE.map(|side| side as f32)));
    let input = RawInput {
        screen_rect: Some(everywhere),
        ..RawInput::default()
    };
    let output = context.run_ui(input, |ui| {
        ui.painter()
            .rect_filled(everywhere, 0.0, egui::Color32::BLACK);
        Thrown::of("wand", surfaces, false, None).paint(ui.painter(), everywhere);
    });
    let mut output = output;
    let primitives = context.tessellate(output.shapes, output.pixels_per_point);
    painter.take(&mut output.textures_delta);
    let target = Target {
        view: &view,
        size: SIZE,
        pixels_per_point: output.pixels_per_point,
    };
    painter.paint(target, &primitives);
    painter.let_go(&mut output.textures_delta);
    gpu.read(&texture)
}

/// A surface that was not moved gives the picture texel by texel, also one with a finer grid. Where two meet, no seam is to
/// be seen: at the most the pixel beside the one in front is mixed with it. Beside a surface it is black.
#[test]
fn surfaces_give_the_picture_texel_by_texel() {
    let whole = Surface::whole("a".to_string());
    let mut fine = whole.clone();
    fine.is_divided([4, 3]);
    let mut halves = [whole.clone(), whole.clone()];
    for (half, corners) in halves.iter_mut().zip([[1, 2], [0, 3]]) {
        for k in corners {
            let y = if k < 2 { 0.0 } else { 1.0 };
            assert!(half.puts(Side::Picture, k, [0.5, y]));
        }
        for k in if corners == [1, 2] { [1, 3] } else { [0, 2] } {
            let y = if k < 2 { 0.0 } else { 1.0 };
            assert!(half.puts(Side::Wall, k, [0.5, y]));
        }
    }
    let of = picture(SIZE);
    for gpu in Gpu::all() {
        for surfaces in [
            &[][..],
            std::slice::from_ref(&whole),
            std::slice::from_ref(&fine),
        ] {
            let wall = thrown(&gpu, &of, surfaces);
            assert!(lies_at(&wall, &of, [0, 0]), "{surfaces:?}");
        }
        let grey = Texels::Float(vec![0.5; (SIZE[0] * SIZE[1]) as usize]);
        let grey = Value::Raster {
            size: SIZE.to_vec(),
            texels: grey,
        };
        let grey = Picture::of(&grey).unwrap();
        assert!(lies_at(&thrown(&gpu, &grey, &halves), &grey, [0, 0]));
        let both = thrown(&gpu, &of, &halves);
        let plain = thrown(&gpu, &of, &[]);
        let differs = both.chunks(4).zip(plain.chunks(4));
        let differs = differs
            .enumerate()
            .filter(|(_, (a, b))| a[0].abs_diff(b[0]) > 1);
        assert!(differs.map(|(k, _)| k % SIZE[0] as usize).all(|x| x == 255));
        let left = thrown(&gpu, &of, &halves[..1]);
        let pixel = |x: usize, y: usize| &left[4 * (y * SIZE[0] as usize + x)..][..4];
        let is_black = |y| (258..512).all(|x| pixel(x, y) == [0, 0, 0, 255]);
        assert!((0..256).all(is_black));
    }
}

/// A picture that is too large for a texture or for the light is refused, and the window goes on.
#[test]
fn a_picture_that_is_too_large_is_refused() {
    let limits = wgpu::Limits {
        max_storage_buffer_binding_size: 4 * 100,
        ..Default::default()
    };
    for gpu in Gpu::with(limits) {
        let mut painter = painter(&gpu);
        assert!(painter.picture(&picture([10, 10])).is_ok());
        assert!(painter.picture(&picture([101, 1])).is_err());
    }
    for gpu in Gpu::all() {
        let side = gpu.device.limits().max_texture_dimension_2d;
        for size in [[side + 1, 1], [1, side + 1]] {
            assert!(painter(&gpu).picture(&picture(size)).is_err());
        }
    }
}

/// The size of the picture may change from tick to tick.
#[test]
fn a_picture_follows_one_of_another_size() {
    for gpu in Gpu::all() {
        let mut painter = painter(&gpu);
        for width in [100, 200, 50] {
            let of = picture([width, SIZE[1]]);
            let window = drawn(&mut painter, &gpu, &mut alone(), Some(of.clone()), 1.0);
            let from = (SIZE[0] - width) as usize / 2;
            assert!(lies_at(&window, &of, [from, 0]), "{width} wide");
        }
    }
}

/// A GPU can go at any time, also while its painter is made or between a picture and the frame with it.
#[test]
fn a_gpu_that_is_gone_stops_nothing() {
    for gpu in Gpu::all() {
        let texture = target(&gpu);
        let view = texture.create_view(&Default::default());
        let mut before = painter(&gpu);
        assert!(before.picture(&picture([200, 100])).is_ok());
        let is_lost = is_lost(&gpu.device);
        gpu.device.destroy();
        gpu.device
            .poll(wgpu::PollType::wait_indefinitely())
            .unwrap();
        assert!(is_lost.load(Ordering::Relaxed));
        for mut painter in [before, painter(&gpu)] {
            for size in [[200, 100], [100, 100]] {
                assert!(painter.picture(&picture(size)).is_ok());
            }
            let target = Target {
                view: &view,
                size: SIZE,
                pixels_per_point: 1.0,
            };
            let everywhere = Rect::from_min_size(Pos2::ZERO, Vec2::splat(100.0));
            let mut mesh = egui::Mesh::with_texture(PICTURE);
            mesh.add_rect_with_uv(everywhere, everywhere, egui::Color32::WHITE);
            let primitives = [ClippedPrimitive {
                clip_rect: everywhere,
                primitive: Primitive::Mesh(mesh),
            }];
            painter.paint(target, &primitives);
            // The window does not wait for what never comes.
            assert!(!painter.is_busy(Duration::from_secs(5)));
        }
    }
}

/// Two projectors whose parts of a picture overlap: what each throws of it is as much darker there that both together give
/// the light of the picture, as far as 255 steps can say it, everywhere and with the curve that the projectors have.
#[test]
fn the_light_of_two_projectors_adds_up() {
    let grey = |light: f32| {
        let texels = Texels::Float(vec![light; (SIZE[0] * SIZE[1]) as usize]);
        let size = SIZE.to_vec();
        Picture::of(&Value::Raster { size, texels }).unwrap()
    };
    for gpu in Gpu::all() {
        for (light, curve) in [(1.0, 2.2), (0.3, 2.2), (0.6, 1.8)] {
            let mut parts = [[0.0, 0.6], [0.4, 1.0]].map(|[first, last]| {
                let mut part = Surface::whole("a".to_string());
                // In the picture the corners go around, and on the wall row by row.
                for (side, below) in [(Side::Picture, [3, 2]), (Side::Wall, [2, 3])] {
                    for (x, corners) in [(first, [0, below[0]]), (last, [1, below[1]])] {
                        assert!(part.puts(side, corners[0], [x, 0.0]));
                        assert!(part.puts(side, corners[1], [x, 1.0]));
                    }
                }
                part.is_curved(curve);
                part
            });
            let wide = 0.2 / 0.6;
            parts[0].is_soft([0.0, wide, 0.0, 0.0]);
            parts[1].is_soft([0.0, 0.0, 0.0, wide]);
            let of = grey(light);
            let whole = thrown(&gpu, &of, &[Surface::whole("a".to_string())]);
            let [left, right] = parts.map(|part| thrown(&gpu, &of, &[part]));
            let light = |signal: u8| (f64::from(signal) / 255.0).powf(curve);
            for (k, whole) in whole.iter().enumerate().filter(|(k, _)| k % 4 < 3) {
                let both = light(left[k]) + light(right[k]);
                let signal = 255.0 * both.powf(curve.recip());
                let off = (signal - f64::from(*whole)).abs();
                assert!(
                    off < 2.5,
                    "{}: {} and {}, not {whole}",
                    k / 4,
                    left[k],
                    right[k]
                );
            }
        }
    }
}
