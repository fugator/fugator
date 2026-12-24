"""timed.py BRANCH: writes clocks into the drawing of the window (scratch, on a checkout that is thrown away)."""
import pathlib, sys
shell = pathlib.Path(sys.argv[1], 'engine/window/src/shell.rs')
s = shell.read_text(encoding='utf-8')
def put(old, new):
    global s
    assert s.count(old) == 1, (s.count(old), old)
    s = s.replace(old, new)
put("        if let Some(Stage { desk, performer }) = &mut self.stage\n            && let Some(latest) = performer.latest()\n",
    "        let mut clock = vec![Instant::now()];\n        if let Some(Stage { desk, performer }) = &mut self.stage\n            && let Some(latest) = performer.latest()\n")
put("        let input = drawing.input.take_egui_input(&window);\n", "        clock.push(Instant::now());\n        let input = drawing.input.take_egui_input(&window);\n")
put("        drawing.painter.take(&mut output.textures_delta);\n        if let Some(frame) = drawing.frame() {\n",
    "        clock.push(Instant::now());\n        drawing.painter.take(&mut output.textures_delta);\n        clock.push(Instant::now());\n        let frame = drawing.frame();\n        clock.push(Instant::now());\n        let is_some = frame.is_some();\n        if let Some(frame) = frame {\n")
put("            window.pre_present_notify();\n", "            clock.push(Instant::now());\n            window.pre_present_notify();\n")
put("        drawing.painter.let_go(&mut output.textures_delta);\n",
    "        clock.push(Instant::now());\n        drawing.painter.let_go(&mut output.textures_delta);\n        let parts: Vec<String> = clock.windows(2).map(|of| format!(\"{:.1}\", (of[1] - of[0]).as_secs_f64() * 1000.0)).collect();\n        eprintln!(\"DRAW {is_some} {}\", parts.join(\" \"));\n")
put("present_mode: wgpu::PresentMode::AutoVsync", "present_mode: if std::env::var(\"FNOVSYNC\").is_ok() { wgpu::PresentMode::AutoNoVsync } else { wgpu::PresentMode::AutoVsync }")
put("desired_maximum_frame_latency: 1", "desired_maximum_frame_latency: std::env::var(\"FLATENCY\").map_or(1, |of| of.parse().unwrap())")
put("Performer::of(call, self.opens, ", "Performer::of(call, self.opens.filter(|_| std::env::var(\"FCPU\").is_err()), ")
shell.write_text(s, encoding='utf-8')
