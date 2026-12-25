import pathlib
p = pathlib.Path('engine/window/src/shell.rs'); s = p.read_text(encoding='utf-8')
def put(old, new):
    global s
    assert s.count(old) == 1, (s.count(old), old)
    s = s.replace(old, new)
put("        let input = drawing.input.take_egui_input(&window);\n", """        let tp = Instant::now();
        let polls = std::env::var_os("FUGATOR_PROBE_POLL").is_some();
        if polls { let _ = drawing.device.poll(wgpu::PollType::wait_indefinitely()); }
        let input = drawing.input.take_egui_input(&window);
        let t0 = Instant::now();
        let events = input.events.len();
""")
put("        let pixels_per_point = output.pixels_per_point;\n", "        let t1 = Instant::now();\n        let pixels_per_point = output.pixels_per_point;\n")
triangles = """        let triangles: usize = primitives.iter().map(|of| match &of.primitive { egui::epaint::Primitive::Mesh(mesh) => mesh.indices.len() / 3, _ => 0 }).sum();
"""
if 'let Some(frame) = drawing.frame() else' in s:
    put("        let Some(frame) = drawing.frame() else {\n", """        let ta = Instant::now();
        let got = drawing.frame();
        let tb = Instant::now();
        if got.is_none() { log(format!("frame none wait {} ", (tb - ta).as_millis())); }
        let Some(frame) = got else {
""")
    put("        let view = frame.texture.create_view(&Default::default());\n", """        let view = frame.texture.create_view(&Default::default());
        let t2 = Instant::now();
        let size = [frame.texture.width(), frame.texture.height()];
        let t3 = t2;
        let waited = (tb - ta).as_millis();
""" + triangles)
else:
    put("        if let Some(frame) = drawing.frame() {\n", """        let t2 = Instant::now();
        let mut t3 = t2;
        let mut size = [0; 2];
""" + triangles + """        if let Some(frame) = drawing.frame() {
            t3 = Instant::now();
            size = [frame.texture.width(), frame.texture.height()];
""")
put("        drawing.painter.let_go(&mut output.textures_delta);\n", """        let t4 = Instant::now();
        if polls { let _ = drawing.device.poll(wgpu::PollType::wait_indefinitely()); }
        let t5 = Instant::now();
        let ms = |a: Instant, b: Instant| (b - a).as_millis();
        log(format!("frame {size:?} events {events} ui {} tess {} wait {} paint {} triangles {triangles} meshes {} light {} drawn {}", ms(t0, t1), ms(t1, t2), WAITED, ms(t3, t4), primitives.len(), ms(tp, t0), ms(t4, t5)));
        drawing.painter.let_go(&mut output.textures_delta);
""")
put("        let drawing = self.drawing.as_mut();\n        let answer", """        if !matches!(event, WindowEvent::RedrawRequested) { log(format!("event {event:?}").chars().take(150).collect()); }
        let drawing = self.drawing.as_mut();
        let answer""")
s += """
fn log(line: String) {
    use std::io::Write;
    static FILE: std::sync::OnceLock<std::sync::Mutex<(std::fs::File, Instant)>> = std::sync::OnceLock::new();
    let file = FILE.get_or_init(|| {
        let path = std::env::temp_dir().join(format!("probe-{}.txt", std::process::id()));
        std::sync::Mutex::new((std::fs::File::create(path).unwrap(), Instant::now()))
    });
    let mut file = file.lock().unwrap();
    let at = file.1.elapsed().as_millis();
    let _ = writeln!(file.0, "{at:>7} {line}");
}
"""
s = s.replace('WAITED', 'waited' if 'let waited' in s else 'ms(t2, t3)')
p.write_text(s, encoding='utf-8')
