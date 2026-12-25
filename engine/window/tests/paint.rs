//! The window drawn into a texture, by each GPU of this computer: the texels of a picture are there, and what the desk
//! shows stands beside them. It needs a GPU, as the tests of `../gpu` do.

use std::sync::mpsc::channel;

use egui::{Pos2, RawInput, Rect, Vec2};
use fugator::Size;
use fugator::command::{Shown, Told};
use fugator::picture::Picture;
use fugator::{Texels, Value};
use fugator_gpu::wait;
use fugator_window::areas::Areas;
use fugator_window::desk::Desk;
use fugator_window::paint::{Painter, Target};
use fugator_window::performer::{Latest, News};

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
        painter
            .picture(picture.size().into(), &picture.rgba())
            .unwrap();
    }
    desk.takes(&Latest {
        number: 1,
        shown: Shown {
            value: Some("a value".to_string()),
            effects: Vec::new(),
            picture: None,
            no_picture: None,
            is_dark: false,
        },
        picture: of,
        late: 0,
    });
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: extent(),
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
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
        painter.paint(target, &primitives);
        painter.let_go(&mut output.textures_delta);
    }
    gpu.read(&texture)
}

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

fn extent() -> wgpu::Extent3d {
    wgpu::Extent3d {
        width: SIZE[0],
        height: SIZE[1],
        depth_or_array_layers: 1,
    }
}

struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
}

impl Gpu {
    /// Every GPU of this computer; without one nothing was drawn, so the tests fail.
    fn all() -> Vec<Gpu> {
        let adapters = wgpu::Instance::default().enumerate_adapters(wgpu::Backends::PRIMARY);
        let gpus = wait(adapters).into_iter().map(|adapter| {
            let (device, queue) = wait(adapter.request_device(&Default::default())).unwrap();
            Gpu { device, queue }
        });
        let gpus: Vec<Gpu> = gpus.collect();
        assert!(!gpus.is_empty(), "wgpu finds no GPU, so nothing was drawn");
        gpus
    }

    fn painter(&self) -> Painter {
        Painter::new(self.device.clone(), self.queue.clone(), FORMAT)
    }

    /// The bytes of a texture of [`SIZE`]: its rows are a multiple of 256 bytes long, as wgpu wants them.
    fn read(&self, texture: &wgpu::Texture) -> Vec<u8> {
        let row = 4 * SIZE[0];
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(row * SIZE[1]),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: None,
                },
            },
            extent(),
        );
        self.queue.submit([encoder.finish()]);
        let (send, mapped) = channel();
        let tell = move |result| send.send(result).unwrap();
        buffer.slice(..).map_async(wgpu::MapMode::Read, tell);
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .unwrap();
        mapped.recv().unwrap().unwrap();
        buffer.slice(..).get_mapped_range().unwrap().to_vec()
    }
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
            let window = drawn(&mut gpu.painter(), &gpu, &mut desk, Some(of.clone()), scale);
            assert!(lies_at(&window, &of, [156, 0]), "at {scale}");
            let black = [0, 0, 0, 255];
            let pixel = |x: usize| &window[4 * x..4 * x + 4];
            assert!((0..156).chain(356..512).all(|x| pixel(x) == black));
        }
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
        let mut painter = gpu.painter();
        let mut desk = Desk::new("a.fuga".to_string(), Size::Unknown);
        let program = "(Control speed :default 1.0 :range [0 4])\n(control speed)";
        desk.hears(News::Begins(program.to_string()));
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

/// A picture that no texture holds is refused, and the one before stays.
#[test]
fn a_picture_that_is_too_large_is_refused() {
    for gpu in Gpu::all() {
        let most = gpu.device.limits().max_texture_dimension_2d;
        let mut painter = gpu.painter();
        assert!(painter.picture([1, 1], &[0; 4]).is_ok());
        assert!(painter.picture([most + 1, 1], &[]).is_err());
    }
}
