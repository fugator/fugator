//! S1: which path delivers every point of the pen, each with pressure?
//! Three paths listen at the same time: winit, Windows Ink and WinTab. Run with --help.

mod draw;
#[cfg(windows)]
mod ink;
mod record;
#[cfg(windows)]
mod wintab;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{ButtonSource, ElementState, PointerSource, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::monitor::Fullscreen;
use winit::window::{Window, WindowAttributes, WindowId};

use draw::{Gfx, Instance};
use record::{Path, Recorder, Sample, qpc};

const HELP: &str = "\
s1-pen: which path delivers every point of the pen, each with pressure

USAGE: s1-pen [OPTIONS]

  --paths LIST      paths that listen, comma separated: winit,ink,wintab (default: all three;
                    ink and wintab exist on Windows only)
  --draw PATH       the path whose points are drawn (default: the first that delivers a point
                    with the tip on the surface)
  --monitor N       borderless fullscreen on monitor N (see --list); WinTab maps the whole tablet
                    to the window, so --draw wintab fits only with --monitor on the tablet's display
  --windowed        a normal window (default when --monitor is not given)
  --list            print the monitors and exit
  --duration SECS   exit after SECS seconds (default: run until Esc)
  --out DIR         folder for points.csv and summary.csv (default: a folder under the temp dir)
  --help            this text

Keys: C clears the picture, Esc quits.
";

struct Args {
    paths: Vec<Path>,
    draw: Option<Path>,
    monitor: Option<usize>,
    list: bool,
    duration: Option<Duration>,
    out: PathBuf,
}

fn parse_args() -> Result<Args, String> {
    let mut a = Args {
        paths: vec![Path::Winit, Path::Ink, Path::Wintab],
        draw: None,
        monitor: None,
        list: false,
        duration: None,
        out: std::env::temp_dir().join(format!(
            "s1-pen-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs())
        )),
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        let mut value = |name: &str| it.next().ok_or(format!("{name} needs a value"));
        match arg.as_str() {
            "--help" | "-h" => {
                print!("{HELP}");
                std::process::exit(0);
            }
            "--paths" => {
                a.paths = value("--paths")?
                    .split(',')
                    .map(|s| Path::parse(s.trim()).ok_or(format!("unknown path {s:?}")))
                    .collect::<Result<_, _>>()?;
            }
            "--draw" => {
                let v = value("--draw")?;
                a.draw = Some(Path::parse(&v).ok_or(format!("unknown path {v:?}"))?);
            }
            "--monitor" => {
                a.monitor = Some(
                    value("--monitor")?
                        .parse()
                        .map_err(|_| "--monitor needs a number")?,
                );
            }
            "--windowed" => a.monitor = None,
            "--list" => a.list = true,
            "--duration" => {
                let s: f64 = value("--duration")?
                    .parse()
                    .map_err(|_| "--duration needs seconds")?;
                a.duration = Some(Duration::from_secs_f64(s));
            }
            "--out" => a.out = PathBuf::from(value("--out")?),
            other => return Err(format!("unknown option {other:?}; try --help")),
        }
    }
    Ok(a)
}

struct App {
    args: Args,
    start: Instant,
    recorder: Recorder,
    window: Option<Arc<dyn Window>>,
    gfx: Option<Gfx>,
    draw_path: Option<Path>,
    winit_contact: bool,
    #[cfg(windows)]
    wintab: Option<wintab::Wintab>,
}

impl App {
    fn listens(&self, p: Path) -> bool {
        self.args.paths.contains(&p)
    }

    fn deliver(&mut self, path: Path, samples: &[Sample], msg: Option<(u64, u64)>) {
        let touching = self.recorder.batch(path, samples, msg);
        if self.draw_path.is_none() && !touching.is_empty() {
            self.draw_path = Some(path);
            println!("drawing the points of {}", path.name());
        }
        if self.draw_path == Some(path) {
            let points: Vec<Instance> = touching
                .iter()
                .map(|s| Instance {
                    x: s.x,
                    y: s.y,
                    size: 3.0 + 22.0 * s.pressure.unwrap_or(0.0),
                })
                .collect();
            if let Some(g) = &mut self.gfx {
                g.add(&points);
            }
        }
    }

    fn winit_message_number(&self) -> Option<u64> {
        #[cfg(windows)]
        if self.listens(Path::Ink) {
            return Some(ink::message_number());
        }
        None
    }

    fn winit_sample(
        &self,
        position: (f64, f64),
        data: &winit::event::TabletToolData,
        contact: bool,
        flags: String,
    ) -> Sample {
        let pressure = data.force.map(|f| f.normalized(None) as f32);
        Sample {
            path: Path::Winit,
            own_time: None,
            // The number of the pointer message this event came from (Windows Ink path on).
            serial: self.winit_message_number(),
            arrival: Instant::now(),
            arrival_qpc: qpc(),
            x: position.0 as f32,
            y: position.1 as f32,
            pressure_raw: None,
            pressure,
            tilt: data.tilt.map(|t| (t.x as i64, t.y as i64)),
            flags,
            contact,
        }
    }

    fn quit(&mut self, event_loop: &dyn ActiveEventLoop) {
        if let Err(e) = self.recorder.finish() {
            eprintln!("writing the summary failed: {e}");
        }
        #[cfg(windows)]
        println!(
            "ink: pointer messages of pointers that are not a pen: {}",
            ink::NON_PEN_MESSAGES.load(std::sync::atomic::Ordering::Relaxed)
        );
        #[cfg(windows)]
        if let Some(w) = &self.wintab {
            println!(
                "wintab: queue overflows seen in packet status: {}",
                w.queue_overflows
            );
            println!(
                "wintab: packets with pressure but no tip button: {}, tip button without pressure: {}",
                w.pressure_without_tip, w.tip_without_pressure
            );
        }
        event_loop.exit();
    }
}

impl ApplicationHandler for App {
    fn can_create_surfaces(&mut self, event_loop: &dyn ActiveEventLoop) {
        let monitors: Vec<_> = event_loop.available_monitors().collect();
        if self.args.list {
            for (i, m) in monitors.iter().enumerate() {
                let size = m.current_video_mode().map(|v| v.size());
                println!(
                    "monitor {i}: {:?} at {:?}, size {:?}, scale {}",
                    m.name(),
                    m.position(),
                    size,
                    m.scale_factor()
                );
            }
            event_loop.exit();
            return;
        }
        let mut attrs = WindowAttributes::default().with_title("s1-pen");
        match self.args.monitor {
            Some(n) => match monitors.get(n) {
                Some(m) => {
                    attrs = attrs.with_fullscreen(Some(Fullscreen::Borderless(Some(m.clone()))))
                }
                None => {
                    eprintln!("no monitor {n}; --list shows them");
                    event_loop.exit();
                    return;
                }
            },
            None => attrs = attrs.with_surface_size(PhysicalSize::new(1280, 800)),
        }
        let window: Arc<dyn Window> = match event_loop.create_window(attrs) {
            Ok(w) => Arc::from(w),
            Err(e) => {
                eprintln!("window: {e}");
                event_loop.exit();
                return;
            }
        };

        #[cfg(windows)]
        {
            use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
            let raw = window.window_handle().ok().map(|h| h.as_raw());
            if let Some(RawWindowHandle::Win32(h)) = raw {
                if self.listens(Path::Ink) {
                    if ink::install(ink::hwnd_from_raw(h.hwnd.get())) {
                        println!("ink: window procedure replaced, the old one is called after us");
                    } else {
                        println!("ink: SetWindowLongPtrW failed");
                    }
                }
                if self.listens(Path::Wintab) {
                    match wintab::Wintab::open(h.hwnd.get()) {
                        Ok(w) => self.wintab = Some(w),
                        Err(e) => println!("wintab: {e}; going on without it"),
                    }
                }
            }
        }
        #[cfg(not(windows))]
        for p in [Path::Ink, Path::Wintab] {
            if self.listens(p) {
                println!("{}: exists on Windows only, not listening", p.name());
            }
        }

        match Gfx::new(window.clone()) {
            Ok(g) => self.gfx = Some(g),
            Err(e) => {
                eprintln!("graphics: {e}");
                event_loop.exit();
                return;
            }
        }
        window.request_redraw();
        self.window = Some(window);
        event_loop.set_control_flow(ControlFlow::Poll);
        self.start = Instant::now();
    }

    fn window_event(&mut self, event_loop: &dyn ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => self.quit(event_loop),
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                match event.physical_key {
                    PhysicalKey::Code(KeyCode::Escape) => self.quit(event_loop),
                    PhysicalKey::Code(KeyCode::KeyC) => {
                        if let Some(g) = &mut self.gfx {
                            g.clear();
                        }
                    }
                    _ => {}
                }
            }
            WindowEvent::SurfaceResized(size) => {
                if let Some(g) = &mut self.gfx {
                    g.resize(size.width, size.height);
                }
            }
            WindowEvent::RedrawRequested => {
                if let Some(g) = &mut self.gfx {
                    g.render();
                }
            }
            WindowEvent::PointerMoved {
                position,
                source: PointerSource::TabletTool { data, .. },
                ..
            } if self.listens(Path::Winit) => {
                let s = self.winit_sample(
                    (position.x, position.y),
                    &data,
                    self.winit_contact,
                    format!("moved;contact={}", self.winit_contact),
                );
                self.deliver(Path::Winit, &[s], None);
            }
            WindowEvent::PointerButton {
                state,
                position,
                button: ButtonSource::TabletTool { data, button, .. },
                ..
            } if self.listens(Path::Winit) => {
                self.winit_contact = state == ElementState::Pressed;
                let s = self.winit_sample(
                    (position.x, position.y),
                    &data,
                    self.winit_contact,
                    format!("{state:?};button={button:?}"),
                );
                self.deliver(Path::Winit, &[s], None);
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &dyn ActiveEventLoop) {
        if self.window.is_none() {
            return;
        }
        #[cfg(windows)]
        {
            for b in ink::take() {
                self.deliver(Path::Ink, &b.samples, Some((b.entries, b.duplicates)));
            }
            let size = self.gfx.as_ref().map_or((1.0, 1.0), |g| g.size());
            if let Some(w) = &mut self.wintab {
                let samples = w.poll(size);
                if !samples.is_empty() {
                    self.deliver(Path::Wintab, &samples, None);
                }
            }
        }
        if let Some(d) = self.args.duration
            && self.start.elapsed() >= d
        {
            self.quit(event_loop);
            return;
        }
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }
}

fn main() {
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };
    let start = Instant::now();
    if !args.list {
        println!("output folder: {}", args.out.display());
        match record::qpc_frequency() {
            Some(f) => println!("QueryPerformanceFrequency: {f} ticks per second"),
            None => println!("QueryPerformanceFrequency: not available (not Windows)"),
        }
    }
    let recorder = match Recorder::new(&args.out, start) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("cannot write to {}: {e}", args.out.display());
            std::process::exit(1);
        }
    };
    let draw_path = args.draw;
    let app = App {
        args,
        start,
        recorder,
        window: None,
        gfx: None,
        draw_path,
        winit_contact: false,
        #[cfg(windows)]
        wintab: None,
    };
    let event_loop = match EventLoop::new() {
        Ok(e) => e,
        Err(e) => {
            eprintln!("event loop: {e}");
            std::process::exit(1);
        }
    };
    if let Err(e) = event_loop.run_app(Box::new(app)) {
        eprintln!("event loop: {e}");
        std::process::exit(1);
    }
}
