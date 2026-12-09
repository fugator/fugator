# Review: Rust-Crates für Grafik, GPU, Video und UI – halten die Architektur-Annahmen?

Stand: 24.11.2026

## Methodik

Geprüft wurde am Primärmaterial:

- **wgpu/naga**: Quellcode am Git-Tag `v30.0.2` (Release-Commit „Release v30.0.2“, 12.11.2026), als Worktree unter `/home/claude/ext/wgpu/v30`. Zusätzlich `trunk` (Commit `1edb79d`, 23.11.2026) für unveröffentlichte Änderungen, unter `/home/claude/ext/wgpu/wgpu` (sparse: `naga/src`, `wgpu-hal/src`, dazu `git grep` auf HEAD).
- **WebGPU- und WGSL-Spec**: gpuweb-Repo HEAD (21.11.2026), unter `/home/claude/ext/wgsl/gpuweb`.
- **Bevy** am Tag `v0.20.1`, **wesl-rs** HEAD (21.11.2026) und Tag `v0.6.0`, **egui** am Tag `0.37.0`, **gpu-video** (smelter-Repo HEAD 23.11.2026 und Tag `gpu-video/v0.5.0`), **grafton-ndi** HEAD (19.11.2026), **egui-snarl**, **glyphon**, **wgpu-profiler**, **winit** und **Lygia**. Alles als Clone unter `/home/claude/ext/crates/`.
- **GitHub-Issues**: über die Such-API sowie per Fetch einzelner Issues.
- **Apple-Doku**: `MTLCompileOptions`.
- **docs.rs**: wesl, fdsm, ocio, egui_graph, egui_xyflow.
- crates.io war aus der Sandbox **nicht erreichbar** (Proxy 403). Versionsangaben stammen daher aus Git-Tags bzw. `Cargo.toml` im Repo. Sie sind nicht vom crates.io-Index gelesen, außer wo docs.rs zitiert ist.

Markierungen:

| Marke | Bedeutung |
|---|---|
| **[V]** | verifiziert im Code/Doku (Datei und Zeile bzw. offizielle Doku gelesen) |
| **[S]** | Sekundärquelle (Blog, Issue-Diskussion, Vorrecherche, News) |
| **[U]** | unsicher (Ableitung oder Vorwissen, nicht am Primärmaterial bestätigt) |

Pfadangaben wie `wgpu-hal/src/dx12/adapter.rs:617` beziehen sich auf den Tag v30.0.2, sofern nicht „trunk“ dabeisteht.

**Korrekturen an der Vorrecherche** (`rust-landscape.md`):

- **wesl** ist nicht 0.4.4, sondern **0.6.0** (Tag `v0.6.0` vom 04.10.2026, docs.rs „published 04 Oct 2026“). Dazwischen lag 0.5.0 (13.09.2026). Das Repo ist nach `github.com/webgpu-tools/wesl-rs` umgezogen. [V]
- **grafton-ndi** ist nicht 1.0.0, sondern **3.0.0** (CHANGELOG „[3.0.0] - 2026-11-19“, Tags v2.1.0 und v3.0.0). [V]
- **gpu-video** ist nicht 0.4.0, sondern **0.5.0** (Tag `gpu-video/v0.5.0`, Commit vom 10.11.2026). Es läuft jetzt auch auf macOS (VideoToolbox), ist also nicht mehr Vulkan-only. [V]
- **wgpu 30.0.2** vom 12.11.2026 stimmt. [V]

---

## 1. Übersichtstabelle

| # | Annahme | Ergebnis | Beleg | Konsequenz / Alternative |
|---|---|---|---|---|
| 1a | Compute, `dispatch_workgroups_indirect`, `draw_indirect` auf Vulkan/DX12/Metal | **hält** | Core-API. In v30 wurde `dispatch` in `dispatch_workgroups` umbenannt (CHANGELOG v30.0.0) [V] | – |
| 1b | `multi_draw_indirect` auf allen drei Backends | **hält teilweise** | Metal emuliert es in v30.0.2 mit einer CPU-Schleife über `drawPrimitives_indirectBuffer` (`wgpu-hal/src/metal/command.rs:1589-1601`) [V]. Auf trunk laufen ab 512 Draws GPU-generierte Indirect Command Buffers (unreleased) [V]. Im Web ist es ebenfalls eine Schleife (`wgpu/src/backend/webgpu.rs:3725-3737`) [V] | Auf Metal Draw-Anzahl klein halten oder Mesh-Shader-/Compute-Raster-Pfad nutzen |
| 1c | `multi_draw_indirect_count` überall | **hält nicht** | `MULTI_DRAW_INDIRECT_COUNT` gibt es nur auf Vulkan 1.2+ und DX12 (`wgpu-types/src/features.rs:870-887`, `vulkan/adapter.rs:811`, `dx12/adapter.rs:465`), auf Metal und Web nicht, auch nicht auf trunk [V] | Für Metal: GPU-Culling schreibt Draw-Args mit `instance_count = 0` für leere Slots (Fixed-Count-MDI) oder nutzt `draw_mesh_tasks_indirect` |
| 2a | Inline Ray Queries auf Vulkan/DX12/Metal | **hält, experimentell** | Feature `EXPERIMENTAL_RAY_QUERY` wird gesetzt auf Vulkan, DX12 (Tier 1.1 + SM 6.5, `dx12/adapter.rs:611-619`) und Metal (macOS 15 / iOS 18, `supportsRaytracing` und `supportsRaytracingFromRender`, `metal/adapter.rs:1157-1168`, `:1326`) [V]. Der Doc-Kommentar des Features nennt fälschlich nur Vulkan (`features.rs:1049-1060`) [V]. Ray Queries erfordern `enable wgpu_ray_query;` [V] | Nutzbar, aber API-Brüche einplanen. Auf Metal macOS 15 voraussetzen |
| 2b | Ray-Tracing-Pipelines (raygen/hit/miss) | **hält nicht** (in v30.0.2) | Es gibt Feature-Bit und naga WGSL-in/SPIR-V-out, aber **keine öffentliche wgpu-API** (kein `create_ray_tracing_pipeline`/`trace_rays` in `wgpu/src/api/`). In der HAL ist es nur für Vulkan implementiert, DX12 und Metal antworten mit `unreachable!("Ray tracing pipelines not supported")` (`dx12/command.rs:1859-1867`, `metal/command.rs:1934-1942`) [V]. Auf trunk existiert `wgpu-core/src/command/ray_tracing_pass.rs` (unreleased) [V] | RT-Pipelines frühestens mit wgpu 31 und nur Vulkan. Bis dahin Inline Ray Queries in Compute |
| 3a | Mesh/Task-Shader auf Vulkan/DX12/Metal | **hält, experimentell** | `EXPERIMENTAL_MESH_SHADER` auf Vulkan (`VK_EXT_mesh_shader`), DX12 (MeshShaderTier + SM 6.5, `dx12/adapter.rs:690-702`) und Metal (`metal/adapter.rs:1307-1310`) [V]. naga hat HLSL- und MSL-Mesh-Backends (`naga/src/back/hlsl/mesh_shader.rs`, `naga/src/back/msl/mesh_shader.rs`) [V]. CHANGELOG v30: „completing DX12 support“ bzw. Metal „full support … including in WGSL“ [V]. `draw_mesh_tasks(_indirect)` und `multi_draw_mesh_tasks_indirect(_count)` existieren (`wgpu/src/api/render_pass.rs:279-508`) [V] | Nutzbar. Die Docs widersprechen sich (siehe Details), daher das Verhalten pro Backend selbst testen |
| 3b | WGSL-Syntax für Mesh-Shader | **hält** (wgpu-Erweiterung, kein WebGPU-Standard) | `enable wgpu_mesh_shader;`, `@task @payload(var) … -> @builtin(mesh_task_size) vec3<u32>`, `@mesh(output_var) @payload(var)`, `var<task_payload>` (`docs/api-specs/mesh_shading.md:129-260`) [V]. wesl-rs parst `@mesh` (`wgsl-parse/src/parser_support.rs:306`) [V] | Der Generator muss die wgpu-eigenen Attribute erzeugen. Im Web gibt es keine Mesh-Shader |
| 4 | Bindless / Binding Arrays (Texturen + Buffer, non-uniform) | **hält teilweise** | Texture-Arrays plus non-uniform Indexing gibt es auf Vulkan, DX12 (RBT3, SM 5.1) und Metal (MSL 3.0, Argument Buffers Tier 2). **Buffer**-Binding-Arrays gibt es nur auf Vulkan und Metal (`metal/adapter.rs:1245-1252`), **nicht auf DX12**, auch nicht auf trunk. Uniform-Buffer-Arrays unterstützt **kein** Backend (`features.rs:1259-1275`, Issue #7149) [V]. Limits: DX12 1 000 000 bzw. 2^20 (`dx12/adapter.rs:773-778`), Metal 1 000 000 bei Tier 2, sonst 96 (`metal/adapter.rs:856-860`), Vulkan aus den `descriptor_indexing`-Limits [V]. Im WebGPU-Standard ist Bindless noch ein Proposal [S] | Ein Bindless-Design mit Storage-Buffer-Arrays schließt DX12 aus. Alternative: ein großer Storage-Buffer mit Offsets (Slab/Megabuffer) und Texture-Arrays. Das funktioniert auf allen drei Backends |
| 5 | Pipeline Cache auf allen Backends | **hält nicht** | `PIPELINE_CACHE` gibt es nur auf Vulkan. DX12 und Metal sind „Unimplemented“ (`features.rs:1164-1172`), Issue #8526 ist offen [V] | Unter DX12/Metal verlässt man sich auf die Treiber-Caches. Für Hot-Swap einen eigenen Cache auf Ebene von naga-IR bzw. Pipeline-Objekten führen |
| 6a | `override`-Konstanten für Spezialisierung | **hält, aber teuer** | `PipelineCompilationOptions::constants` (`wgpu/src/api/common_pipeline.rs:7-23`) [V]. Die Overrides werden **pro Pipeline in naga aufgelöst** (`process_overrides`), danach wird der Backend-Code (SPIR-V/HLSL/MSL) **komplett neu geschrieben** und der Treiber kompiliert ihn (`vulkan/device.rs:770-785`, `metal/device.rs:173`, `dx12/device.rs:349`). Es gibt **keine** Vulkan-Specialization-Constants [V] | `override` ist kein billiger Spezialisierungsmechanismus. Häufig geänderte Parameter gehören in Uniforms oder Immediates |
| 6b | Asynchrone Pipeline-Erzeugung | **hält nicht** als API, **hält** über Threads | wgpu hat keine `create_*_pipeline_async`. Issue #3794 ist seit 2023 offen [V]. Die JS-Bindings im webgpu_sys enthalten sie, werden aber nicht exponiert [V]. Bevy erzeugt Pipelines in `bevy_tasks` (`pipeline_cache.rs:52`, `Creating(Task<…>)`) [V] | Pipelines auf einem Worker-Thread bauen und erst bei Fertigstellung atomar tauschen. Im Web blockiert das, weil es keine Threads gibt |
| 7a | Timestamp Queries | **hält** | `TIMESTAMP_QUERY` ist ein WebGPU-Feature. Innerhalb von Encodern/Passes zusätzlich nativ: `TIMESTAMP_QUERY_INSIDE_PASSES` auf Vulkan, DX12 und Metal (je nach Gerät) sowie GL (`metal/adapter.rs:1205-1217`) [V] | wgpu-profiler 0.28 (wgpu 30) [V] |
| 7b | Subgroups | **hält** nativ | `SUBGROUP` auf Vulkan, DX12 und Metal (`dx12/adapter.rs:595`, `metal/adapter.rs:1303-1305`). In wgpu 30 noch „native-only“ (`features.rs:1130-1142`) [V]. Auf trunk meldet das WebGPU-Backend Subgroups, falls der Browser sie meldet (unreleased) [V] | – |
| 7c | f16 | **hält** | `SHADER_F16` ist WebGPU-Feature. Nativ auf Vulkan, DX12 (DXC) und Metal [V]. Ableitungen auf f16 lehnt naga ab (CHANGELOG v30) [V] | – |
| 7d | Storage-Texture `rgba16float` mit `read_write` | **hält teilweise** | Nach WebGPU-Basis nur RO/WO (`wgpu-types/src/texture/format.rs:991`). RW erfordert nativ `TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES` plus HAL-Support (Metal: ReadWriteTextureTier2, `metal/adapter.rs:140-145`) [V]. Die WebGPU-Spec kennt RW für rgba16float über `"texture-formats-tier2"` (gpuweb `spec/index.bs:17527-17549`), wgpu implementiert das **nicht** (in `features.rs:626-627` nur auskommentiert) [V] | Nativ per Format-Abfrage, im Web Ping-Pong mit zwei Texturen. Alternativ `r32float`/`r32uint` RW (Core) |
| 8 | Readback per `map_async`, nicht blockierend | **hält** | Der Callback läuft erst bei `queue.submit`, `device.poll` oder `instance.poll_all` nach Abschluss der GPU-Arbeit (`wgpu/src/api/buffer.rs:362-371`). Dazu kommen `map_buffer_on_submit` und `StagingBelt::finish_and_recall_on_submit` (v30) [V]. Latenz typischerweise ≥ 1 Frame [U] | Ring aus N Staging-Buffern. `device.poll(PollType::Poll)` pro Frame, nicht `wait` |
| 9 | Geteilte Texturen zwischen Prozessen | **hält teilweise** (nur über `as_hal`/Raw-API, Import ja, Export selbst bauen) | Import-Helfer: `vulkan::Device::texture_from_d3d11_shared_handle` (Windows), `texture_from_dmabuf_fd` (nur Single-Plane, `vulkan/device.rs:446-560`, Issue #9801), generisch `texture_from_raw` für Vulkan, DX12 und Metal. Dazu `Device::create_texture_from_hal(…, initial_state)` [V]. **Export gibt es nirgends**, Issue #2320 „Texture memory import API“ ist seit 2021 offen [V]. Sync: `vulkan::Queue::add_wait/signal_semaphore`, `dx12::Queue::add_wait/signal_fence`, `metal::Queue::add_wait/signal_event` (v30) [V] | Machbar, aber pro Backend eigener Unsafe-Code mit ash, windows-rs und objc2. Alternative: Output-Fenster im Render-Prozess (Thread statt Prozess) |
| 10a | Present-Zeitpunkte steuern, Present-Statistiken | **hält kaum** | Vulkan: nur `set_next_present_time` (VK_GOOGLE_display_timing, Doku: „generally only available on Android“, `features.rs:1194-1208`, `vulkan/mod.rs:268`). Keine API für Past-Presentation-Timing, `present_wait` oder `VK_EXT_present_timing` (auch auf trunk nicht) [V]. DX12: `SetMaximumFrameLatency` und Waitable Object (`dx12/mod.rs:1678-1685`). `GetFrameStatistics` nur selbst über `dx12::Surface::swap_chain()` [V]. Metal: `presentDrawable` ohne `atTime`, kein CAMetalDisplayLink (`metal/mod.rs:814-815`), Issue #9856 offen [V]. Trunk: `vulkan::Surface::set_next_present_chain` bzw. `set_next_swapchain_create_chain` für beliebige pNext-Ketten (unreleased) [V] | Der feste Presentation Delay muss in eigener Logik über eine gemeinsame Uhr laufen. Präzises Pacing nur mit Backend-spezifischem Code oder wgpu-Fork |
| 10b | Exklusives Fullscreen | **hält nicht** in wgpu | Vulkan nutzt kein `VK_EXT_full_screen_exclusive` (Kommentar in `vulkan/swapchain/native.rs:494`). DX12 setzt `FLIP_DISCARD` ohne `SetFullscreenState` (`dx12/mod.rs:1538`) [V]. winit 0.30.x/0.31-beta kennt `Fullscreen::Exclusive(MonitorHandle, VideoMode)`, das ist aber ein Videomodus-Wechsel. Auf Wayland ein No-op (`winit-core/src/window.rs:1251-1270`) [V]. Linux-Alternative: DRM Direct Display über `RawWindowHandle::Drm` und `VK_EXT_acquire_drm_display` (`vulkan/drm.rs`, v30) [V] | Windows: Borderless Fullscreen plus Flip-Model, das gibt Independent Flip [U]. Linux: Kiosk über DRM/KMS ohne Compositor |
| 10c | Mehrere Monitore mit verschiedenen Refresh-Raten aus einem Prozess | **hält mit eigener Architektur** | wgpu kann mehrere Surfaces pro Device verwalten. `Queue::present(surface_texture)` gibt es seit v30 [V]. Fifo blockiert pro Surface in Acquire/Present [U] | Ein Present-Thread pro Ausgang. Bevy präsentiert dagegen alle Fenster in einer Schleife pro Frame (`bevy_render/src/renderer/mod.rs:111-123`) [V], also eine gemeinsame Bildrate |
| 10d | Framelock/Genlock (Quadro Sync) | **hält nicht** out-of-the-box | Vulkan: `VK_NV_present_barrier` braucht pNext in `VkSwapchainCreateInfoKHR`, das geht erst auf trunk via `set_next_swapchain_create_chain` und `open_with_callback` [V]/[S]. DX12: NvAPI Present Barrier (`NvAPI_D3D12_CreatePresentBarrierClient` …), braucht `IDXGISwapChain` plus Backbuffer-Registrierung. Funktioniert **nur im randlosen Fullscreen** [S: NVIDIA-Blog]. `dx12::Surface::swap_chain()` existiert [V] | Eigener Backend-Hook oder wgpu-Fork. Vor jeder Show auf der Zielhardware validieren |
| 11 | Bitgleichheit erzwingen, Fast-Math abschalten | **hält nicht** | WGSL-Spec erlaubt Reassoziation und Fusion („An implementation may reassociate operations“, „may fuse“, gpuweb `wgsl/index.bs:14721-14738`) [V]. naga emittiert kein `NoContraction`, HLSL `precise` nur für invariant position (`naga/src/back/hlsl/writer.rs:579-582`) [V]. **Metal**: wgpu setzt nur LanguageVersion und `preserveInvariance` (`metal/device.rs:272-278`), Apples Default ist `fastMathEnabled = true` [V: Apple-Doku]. Issue #10867 ist offen, kein PR [V]. **DX12/DXC**: ohne `-Gis` (`dx12/shader_compilation.rs:388-396`), Issue #10633 offen [V] | Bitgleichheit nur für Integer/Fixed-Point-Pfade oder auf der CPU. Metal-Fast-Math nur über Passthrough-MSL/metallib (`PASSTHROUGH_SHADERS`) oder gepatchte wgpu-hal |
| 12 | Zero-Copy HW-Video-Decode → wgpu | **hält teilweise** | Hooks gibt es: `create_texture_from_hal(…, initial_state)` (v30, ausdrücklich für „zero-copy hardware-decoded video imports“), NV12/P010-Formate, Plane-Copy, `dx12::Texture::with_plane_slice`, `EXTERNAL_TEXTURE` nur DX12/Metal [V]. **gpu-video 0.5.0**: Vulkan Video (Windows/Linux) plus VideoToolbox (macOS), **Decode nur H.264**. Encode H.264/H.265, AV1 in Arbeit (README) [V]. Kein D3D12 Video [V] | HEVC/ProRes/HAP-Decode braucht einen anderen Weg (ffmpeg/GStreamer + Interop, für HAP CPU-Snappy + BC-Upload) |
| 13 | Features im Browser (WebGPU/WASM) | **hält teilweise** | Web-fähig: Compute, Indirect, Timestamps (pass-level), f16, map_async, HDR-Surface (teilweise, siehe Tabelle CHANGELOG v30) [V]. **Nicht im Web**: Mesh Shader, Ray Query/RT, Binding Arrays, Pipeline Cache, MDI-count, Subgroups (wgpu 30), externe Speicher und Present-Timing [V: „native only“-Doku pro Feature]. egui Multi-Viewport geht nicht im Web (`egui/src/viewport.rs:3-4`) [V] | Web nur als Editor bzw. Preview mit reduziertem Feature-Set. Capability-Flags im Graph-Compiler |
| W1 | WESL: Imports, `@if`, eigener Resolver/Router für virtuelle Module | **hält** | wesl 0.6.0. README: WESL 0.2 bietet „Import statements“, „Conditional compilation with `@if`, `@elif`, `@else`“ und „Cargo shader packages“ [V]. `trait Resolver { fn resolve_source(&self, &ModulePath) -> Result<Cow<str>,_> }`, `VirtualResolver::add_module` / `add_translation_unit` (AST direkt), `Router::mount_resolver`, `PackageResolver`, `StandardResolver` (`crates/wesl/src/resolver.rs:26-517`) [V]. **`Router` ist nicht Send/Sync** [V] | Patch-Module als `VirtualResolver` mit TranslationUnits, gemountet im `Router` |
| W2 | WESL: Generics | **hält nicht** stabil | Feature `generics` laut docs.rs „experimental“, die README listet „Generic functions“ als **geplant** [V] | Monomorphisierung im eigenen Compiler, WESL nur als Modul- und Linker-Schicht |
| W3 | WESL: Stabilität der Spec | **hält teilweise** | Kern (Imports, `@if`, Packages) ist WESL 0.2 „released“. Eval, Validation, Packages-als-Crates, `naga-ext` und Generics sind experimentell [V]. Drei Minor-Releases in vier Wochen (0.4.4 → 0.5.0 → 0.6.0) [V] | wesl-Version pinnen. Bevy gibt den Takt vor |
| W4 | Bevy 0.20 nutzt WESL, Lygia hat WESL | **hält** | `bevy_shader/Cargo.toml:22`: `wesl = { version = "0.6.0", features = ["naga-ext"] }`. `ShaderResolver` implementiert `wesl::Resolver`, Ergebnis ist ein WGSL-String (`bevy_shader/src/shader_cache.rs:283-330`, `:479`) [V]. Bevy-Blog: „old ‚Custom Bevy Extended WGSL‘ … removed“ [V]. Lygia: 412 `.wesl`-Dateien und `wesl.toml` (HEAD 24.10.2026) [V] | Gemeinsamer Modulraum mit Bevy möglich. Unklar ist, ob Lygia als Cargo-Shader-Package veröffentlicht ist [U] |
| B1 | Bevy: Rendering über ECS-Schedules (`Core3d`) statt Render Graph | **hält** | `Core3d::base_schedule()` mit Sets `Prepass → MainPass → EarlyPostProcess → PostProcess` (`bevy_core_pipeline/src/schedule.rs:50-73`). In `bevy_render/src` gibt es kein `render_graph`-Modul mehr [V] | Eigene Passes als Systeme in diese Sets einhängen |
| B2 | Eigener wgpu-Kern teilt `RenderDevice` mit Bevy | **hält** | `RenderCreation::Manual(RenderResources)` / `RenderCreation::manual(device, queue, adapter_info, adapter, instance)` (`bevy_render/src/settings.rs:222-250`), `impl From<wgpu::Device> for RenderDevice`, `RenderDevice::wgpu_device()` (`renderer/render_device.rs:24-31`, `:273`) [V] | Device außerhalb von Bevy erzeugen (nötig, damit gpu-video seine Extensions einschalten kann) und an Bevy übergeben |
| B3 | Meshlets | **hält teilweise** | Weiterhin experimentell. Laut Doku „works only on the Vulkan and Metal backends“, kein MSAA, „Much greater base overhead“. Benötigt `TEXTURE_INT64_ATOMIC`, `SHADER_INT64`, `SUBGROUP` und weitere (`bevy_pbr/src/meshlet/mod.rs:94-126`) [V] | Kein DX12. Für eigene Meshlet-Nodes wgpu-Mesh-Shader direkt |
| B4 | Solari | **hält teilweise** | Benötigt `EXPERIMENTAL_RAY_QUERY`, **`BUFFER_BINDING_ARRAY`**, `TEXTURE_BINDING_ARRAY` und weitere (`bevy_solari/src/lib.rs:51-56`). `BUFFER_BINDING_ARRAY` gibt es auf DX12 nicht, **also kein Solari auf DX12** [V, abgeleitet aus zwei Codestellen]. macOS ja, aber ohne Denoiser (Bevy-Blog 0.20) [V] | Windows-Viewer brauchen das Vulkan-Backend |
| B5 | Bevy Mesh-Shader-Support | **hält teilweise** | `MeshPipelineDescriptor` im Pipeline-Cache, `draw_mesh_tasks` in `draw_state.rs:287-302` [V]. Blog: „not supported on web“, StandardMaterial-Integration „left to future work“ [V] | Nur Low-Level-Nutzung |
| B6 | HotPatchPlugin / subsecond | **hält** (dev-time) | `bevy_app/src/hotpatch.rs`: `HotPatchPlugin` verbindet sich über `dioxus_devtools::connect_subsecond()` mit der Dioxus-CLI, nicht im Web [V] | Nur Entwicklungs-Workflow, nicht Showbetrieb |
| B7 | Häufigkeit von Breaking Changes | **hoch** | Tags: 0.16.0 (21.04.2025), 0.17.0 (30.09.2025), 0.18.0 (13.01.2026), 0.19.0 (17.06.2026), 0.20.0 (08.10.2026) [V]. Das sind etwa 3 bis 5 Monate pro Major, jeweils mit wgpu-Major-Sprung | Adapter-Schicht dünn halten. Bevy-Version an die wgpu-Version des Kerns koppeln |
| V1 | gpu-video: Plattformen, Codecs, wgpu-Interop, Reife | **hält teilweise** | 0.5.0: Linux/Windows (Vulkan Video) und macOS (VideoToolbox, IOSurface → `create_texture_from_hal::<metal::Api>`, `backends/video_toolbox/wgpu_api.rs:239`). Decode H.264, Encode H.264/H.265, dependency wgpu 30 [V]. Device muss über `request_device_with_video_support` erzeugt werden [V]. Pre-1.0 mit großen Breaks pro Release (0.5: Async-API, Umbenennungen) [V] | Für H.264-Zuspieler gut. Für Show-Codecs (HAP, ProRes, HEVC 10-bit) unzureichend |
| V2 | grafton-ndi: NDI 6, Senden/Empfangen, GPU-Pfad | **hält teilweise** | 3.0.0: NDI SDK 6.1.1 bzw. 6.3.2/6.4.0.2 (Standard + Advanced), Finder/Receiver/Sender/FrameSync, Linux, Windows, macOS und mobile Plattformen [V]. **Kein GPU-Pfad**: Frames liegen im CPU-Speicher, im Repo gibt es keinerlei wgpu-, Vulkan- oder D3D-Bezug [V] | Upload per `queue.write_texture` und UYVY→RGB im Shader. CPU-Bandbreite einplanen |
| V3 | gstreamer-rs / ffmpeg-Bindings ↔ wgpu-Texturen | **hält nur über eigenen Interop-Code** | Beide Crates kennen kein wgpu [U]. Auf wgpu-Seite verfügbar: dma-buf-Import (Single-Plane), D3D11-Shared-Handle-Import (nur Vulkan-Backend), `texture_from_raw` und Plane-Slices [V] | VAAPI/D3D11VA/VideoToolbox-Frames exportieren und per `as_hal` importieren. NV12 als Multi-Plane-dma-buf geht noch nicht (#9801) |
| E1 | egui/eframe: WASM, wgpu-Backend, Multi-Viewport, Touch | **hält teilweise** | egui 0.37.0 (Tag 15.10.2026) mit `wgpu = "30.0"` (Workspace `Cargo.toml:171`) [V]. Multi-Viewport: „eframe native does (but not on web)“ [V]. Touch: `MultiTouchInfo` (Pinch/Zoom/Rotate), Pointer-Modell mit einem Pointer [V/U] | Passt zum wgpu-30-Kern. Mehrere Editorfenster nur nativ |
| E2 | egui-snarl als Basis für VL-Regions | **hält nicht** | 0.12.0 hängt an **egui 0.36** (`Cargo.toml:14`), egui ist bei 0.37 [V]. Im Code kein Konzept für Groups, Regions oder Subgraphs (grep über `src/`) [V]. Skalierung „works with some artefacts“ [V] | Eigene Canvas (egui `Painter` + eigenes Hit-Testing) oder Fork. Siehe Abschnitt Alternativen |
| T1 | MSDF-Crates | **hält** | fdsm 0.8.0 (02.10.2025, pure-Rust-Port von msdfgen, gitlab.com/Kyarei/fdsm) [V: docs.rs]. msdfgen-Bindings existieren [S] | fdsm offline/zur Laufzeit für Atlas, eigener WGSL-MSDF-Shader |
| T2 | glyphon / cosmic-text | **hält** | glyphon 0.12.0 mit wgpu 30.0.0 und cosmic-text 0.19 (`glyphon/Cargo.toml`) [V]. Bitmap-Atlas, kein SDF [U] | Für Editor/HUD-Text. Für skalierbaren Show-Text MSDF |

---

## 2. Details

### 2.1 wgpu / naga 30.0.2

**Allgemein.** wgpu hat einen Major-Release pro Quartal bis Halbjahr: v28.0.0 (17.12.2025), v29.0.0 (18.03.2026), v30.0.0 (01.07.2026), v30.0.2 (12.11.2026) (CHANGELOG) [V]. Jeder Major bricht API, in v30 etwa `Option<VertexBufferLayout>`, `dispatch` → `dispatch_workgroups`, `SurfaceTexture::present()` → `Queue::present()`, `WriteOnly<[u8]>` und Integer-I/O ohne implizites `flat` [V]. Für den Kern sollte man daher eine eigene schmale Abstraktionsschicht über wgpu bauen und das Upgrade-Fenster pro Major einplanen.

**naga-IR als Compiler-Ziel.** `ShaderSource::Naga(Cow<'static, naga::Module>)` gibt es mit dem Feature `naga-ir` (`wgpu/src/api/shader_module.rs:210`, `wgpu/Cargo.toml:123`) [V]. Damit spart man den WGSL-Parse-Roundtrip. Den teureren Teil spart man nicht: Pro Pipeline schreibt naga das Backend-Shaderformat neu, und der Treiber kompiliert (siehe 6a). Mit `create_shader_module_trusted` und `ShaderRuntimeChecks::unchecked()` lassen sich Bounds-Checks und Workgroup-Zero-Init abschalten. Für Mesh-Shader wird das ausdrücklich empfohlen, weil die Zero-Initialisierung „single-threaded“ ist (`features.rs:1279-1302`) [V].

**Widersprüchliche Doku zu Mesh-Shadern.** Der Feature-Doc-Kommentar in v30.0.2 sagt noch „Naga is only supported on vulkan. On other platforms you will have to use passthrough shaders.“ (`features.rs:1284-1287`). `docs/api-specs/mesh_shading.md:113-119` listet MSL als „❌ Planned“. Der Code (`naga/src/back/msl/mesh_shader.rs`, `naga/src/back/hlsl/mesh_shader.rs`) und das CHANGELOG v30.0.0 sagen dagegen: DX12 „completing DX12 support“ (PR #8752), Metal „Added full support for mesh shaders, including in WGSL shaders“ (PR #8739) [V]. Die Doku ist also veraltet, der Code ist maßgeblich. Ich würde trotzdem pro Backend einen Smoke-Test in die CI aufnehmen. Bekanntes Treiberproblem: Mesa/llvmpipe (nicht RADV) führt naga-Mesh-Code fehlerhaft aus (#8727) [V].

**Ray Tracing.** Acceleration Structures werden über `EXPERIMENTAL_RAY_QUERY` freigeschaltet, `create_blas` und `create_tlas` gibt es [V]. Seit v30 gibt es BLAS mit prozeduraler AABB-Geometrie (PR #9290), TLAS-Binding-Arrays (`ACCELERATION_STRUCTURE_BINDING_ARRAY`, Vulkan und DX12) und Metal-AS seit v29 [V]. Auf trunk kommen `hit_object`/Invocation Reorder (`wgpu_ray_tracing_invocation_reorder`) und `@builtin(hit_barycentrics)` dazu, nur SPIR-V, unreleased [V]. **RT-Pipelines** sind in v30.0.2 nicht öffentlich nutzbar (Tabelle 2b).

**Bindless.** WGSL braucht `enable wgpu_binding_array;` (naga, v30) [V]. Der Kern hängt an **DX12 ohne Buffer-Arrays**. Das betrifft nicht nur eigene Designs, sondern auch Bevy Solari (B4). `PARTIALLY_BOUND_BINDING_ARRAY` hatte auf DX12 bis v30 einen Bug, bei dem Garbage gelesen wurde (gefixt in #9653) [V]. Die Metal-Limits für Sampler-Arrays wurden auf trunk von 1024 auf 996 gesenkt [V].

**Hot-Reload: was kostet was** [V für Codepfad, U für Zeiten]:

1. `create_shader_module` (WGSL): naga parst und validiert. Billig, etwa im Millisekundenbereich [U].
2. `create_*_pipeline`: Overrides einsetzen, Backend-Code schreiben (SPIR-V/HLSL/MSL), Treiberkompilat. Auf DX12 kommt der DXC-Aufruf hinzu, auf Metal `newLibraryWithSource` (`metal/device.rs:280-290`). Das kann 10 bis 100+ ms dauern [U].
3. Weil es synchron ist, gehören Pipelines auf Worker-Threads. Bevy macht es genauso [V]. Der Swap erfolgt atomar an einer Frame-Grenze.
4. Einen Pipeline Cache gibt es nur auf Vulkan. Einen Persistent Cache über Prozessgrenzen bekommt man auf DX12/Metal nur über den Treiber [V für Feature, U für Treiberverhalten].

**Readback.** Seit v30 werden Writes aus `queue.write_buffer` von `map_async` desselben Buffers geflusht (PR #9307) [V]. Die Neuerung „`BufferView`s will block unmapping“ betrifft trunk (unreleased): Views dürfen nicht über `poll`/`submit` gehalten werden [V].

**HDR-Ausgabe (neu in v30).** `SurfaceConfiguration::color_space` mit `Srgb`, `ExtendedSrgbLinear` (scRGB), `DisplayP3`, `Bt2100Pq`, `Bt2100Hlg` usw. Die Backend-Matrix aus dem CHANGELOG: DX12 nur Srgb, scRGB und PQ, Metal alles, Vulkan treiberabhängig, WebGPU ohne PQ/HLG. Dazu kommt `Surface::display_hdr_info()` [V]. v30.0.2 fixt einen Crash/Hang auf Metal mit PQ/HLG/ExtendedDisplayP3 [V]. Auf trunk gibt es `SurfaceColorSpace::PassThrough` (Vulkan/Metal) für eigenes Farbmanagement [V]. Das ist für LED-Wände und Projektoren mit eigener Kalibrierung relevant.

### 2.2 Geteilte Texturen zwischen Prozessen (Annahme 9)

Realistischer Pfad pro Plattform. Die API-Existenz ist jeweils [V], die Machbarkeit des Gesamtwegs [U], weil er nicht getestet wurde:

| Plattform | Producer (Render-Prozess) | Consumer (Output-Prozess) | Sync |
|---|---|---|---|
| Windows / DX12 | `dx12::Device::raw_device()` → `CreateCommittedResource` mit `D3D12_HEAP_FLAG_SHARED` → `CreateSharedHandle` → `DuplicateHandle` an den Consumer. Dann `dx12::Device::texture_from_raw` + `wgpu::Device::create_texture_from_hal` | `OpenSharedHandle` → `texture_from_raw` → `create_texture_from_hal` | Geteilter `ID3D12Fence` (`D3D12_FENCE_FLAG_SHARED`) mit `dx12::Queue::add_signal_fence` / `add_wait_fence` |
| Windows / Vulkan | `VkExportMemoryAllocateInfo` per ash selbst allozieren → `vulkan::Device::texture_from_raw(…, TextureMemory::External)` | `texture_from_d3d11_shared_handle` (nur D3D11-Texture-Handles) oder Raw-Import | Exportierte Timeline-Semaphore mit `add_signal_semaphore` / `add_wait_semaphore` |
| Linux / Vulkan | Wie oben, Export als dma-buf (`VK_EXT_external_memory_dma_buf` + DRM-Modifier) | `texture_from_dmabuf_fd` (Single-Plane, Ownership geht an Vulkan) | Semaphore als Sync-FD |
| macOS / Metal | IOSurface-backed `MTLTexture` über `metal::Device::raw_device()` → `metal::Device::texture_from_raw` | `IOSurfaceLookupFromMachPort` → MTLTexture → `texture_from_raw` | `MTLSharedEvent` + `MTLSharedEventHandle` (XPC) mit `metal::Queue::add_signal_event` / `add_wait_event` |

Wichtig: Bei Fremdtexturen muss man `initial_state` korrekt angeben (v30), sonst verwirft der Tracker den Inhalt. Ein Beispiel ist `UNINITIALIZED`, was einem Discard entspricht [V]. Auf trunk gibt es `Texture::mark_externally_initialized()` gegen Lazy-Clear sowie Queue-Family-Ownership-Transfers in `hal::TextureBarrier` [V]. Auf trunk entfallen außerdem die Features `VULKAN_EXTERNAL_MEMORY_*` (Breaking, „wgpu enables the corresponding Vulkan extensions whenever the adapter supports them“) [V]. Code, der in v30 darauf prüft, bricht in v31.

**Bewertung.** Machbar, aber das sind vier unsafe Backend-Pfade mit eigener Synchronisation und ohne offizielle Export-API. Es lohnt sich zu prüfen, ob die Isolation des Output-Prozesses den Aufwand rechtfertigt. Die Alternative: ein Output-*Thread* im selben Prozess mit eigenem Surface und eigener Present-Schleife, der über `wgpu::Texture`-Handles mit dem Render-Thread kommuniziert. wgpu-Objekte sind Send+Sync [U].

### 2.3 Präsentation, Timing, Genlock (Annahme 10)

- **Was wgpu bietet** [V]: `PresentMode` (Fifo, FifoRelaxed, Mailbox, Immediate), `maximum_frame_latency` (DX12 `SetMaximumFrameLatency`, Metal `maximumDrawableCount`, `metal/surface.rs:331`), `Dx12UseFrameLatencyWaitableObject`, `set_next_present_time` (VK_GOOGLE, Vulkan HAL) und `present_with_damage` (trunk).
- **Was fehlt** [V]: Feedback, wann ein Frame tatsächlich auf dem Display war (Past Presentation Timing, `vkWaitForPresentKHR`, DXGI `GetFrameStatistics`, Metal `addPresentedHandler`). Das „Extended Presentation API Investigation“-Issue #2869 ist seit 2022 offen, das Metal-Feedback-Issue #9856 seit 07/2026 [V].
- **VK_EXT_present_timing** (Vulkan 1.4.335, Ende November 2025) ist laut Phoronix (11.12.2025) in Mesa für RADV, ANV, Turnip und NVK in Arbeit. Den NVIDIA-Proprietärtreiber erwähnt der Artikel nicht [S]. wgpu unterstützt die Extension nicht, auch nicht auf trunk [V].
- **Workarounds ohne Fork:** DX12: `dx12::Surface::swap_chain()` → `IDXGISwapChain3::GetFrameStatistics` [V für Accessor]. Vulkan: `raw_native_swapchain()` + `vkGetPastPresentationTimingGOOGLE` per ash, nur wo die Extension existiert, auf Desktop meist nicht [U]. Present-IDs für `present_wait` müssen in `VkPresentInfoKHR`, das geht erst auf trunk über `set_next_present_chain` [V].
- **Framelock/Genlock** [S: NVIDIA-Blog „Synchronizing Present Calls …“]: Unter DX12 gibt es die NvAPI Present Barrier (sechs Funktionen: Query, CreateClient, RegisterResources, Join, Leave, QueryFrameStatistics). Sie funktioniert nur im randlosen Fullscreen, mit gleichen Timings und mit Quadro Sync oder Mosaic. Nach jedem `Surface::configure` müssen die Backbuffer neu registriert werden. Ob das mit dem Flip-Model-Swapchain von wgpu zuverlässig zusammenarbeitet, ist [U]. Unter Vulkan gibt es `VK_NV_present_barrier` (Swapchain-pNext). Mit wgpu 30.0.2 ist das nicht möglich, auf trunk über `set_next_swapchain_create_chain` und `Adapter::open_with_callback` zum Aktivieren der Extension schon [V für Hooks]. Im NVIDIA-Forum gibt es Berichte, dass sich mit `VK_NV_present_barrier` nicht mehr als eine Swapchain erzeugen lässt [S].
- **Projection Warping auf Treiberebene:** NVIDIA Warp & Blend (NvAPI, Quadro/RTX Pro) [S]. Das ist eine Alternative zum eigenen Warp-Pass, aber nur unter Windows.
- **Konsequenz für die Architektur:** Die gemeinsame Uhr und der feste Presentation Delay müssen *app-seitig* geplant werden: Frame-Zeitstempel und Ziel-Vsync aus der eigenen Uhr, `Fifo` plus Latenz 1, dazu Messen und Nachregeln. Ohne Present-Feedback ist echte Phasenkopplung zwischen Rechnern nur mit Genlock-Hardware und Backend-Hooks erreichbar.

### 2.4 FMA, Fast-Math, Determinismus (Annahme 11)

- WGSL erlaubt Reassoziation und Fusion ausdrücklich (gpuweb `wgsl/index.bs:14721-14738`). `fma()` darf als Multiply plus Add ohne Fusion implementiert werden (`:16855-16868`) [V].
- naga: Der SPIR-V-Writer setzt kein `NoContraction`, der HLSL-Writer schreibt `fma` als `mad` (`naga/src/back/hlsl/writer.rs:3168`) [V]. `mad` muss nicht fusionieren [S: Issue #10633].
- Metal: `fastMathEnabled` steht per Default auf `true`. „true“ setzt laut Apple `mathMode = .fast` und `mathFloatingPointFunctions = .fast`. `mathMode` gibt es ab macOS 15 / iOS 18 [V: Apple-Doku]. wgpu setzt keins von beiden [V]. Issue #10867: Ein Maintainer will eine Option pro Pipeline statt global, bisher ohne PR [V].
- DX12: DXC läuft ohne `-Gis` (IEEE strictness). Dawn setzt `/Gis` laut Issue-Diskussion [S]. Das Issue ist offen, die Default-Frage ungeklärt [V].
- **Konsequenz:** Bitgleichheit zwischen Rechnern bzw. GPUs ist mit wgpu nicht erzwingbar. Für verteilte Simulation braucht man deterministische Integer- oder Fixed-Point-Kernels oder einen autoritativen Rechner mit Zustands-Streaming. Floats auf der GPU sind nur visuell konsistent. Auf Metal kann man präzise Mathematik nur per Passthrough-metallib (`PASSTHROUGH_SHADERS`, seit v30 nicht mehr experimentell) oder mit einem Patch in `wgpu-hal/src/metal/device.rs` erzwingen [V].

### 2.5 Video (Annahme 12, gpu-video, NDI, GStreamer/FFmpeg)

- **gpu-video 0.5.0** [V]: MIT-Lizenz. Ein Encode-/Decode-Callback läuft auf einem gemeinsamen Thread („all callbacks run on one shared thread“). Frames sind `VideoTexture` (NV12-Planes als wgpu-Texturen). Auf Vulkan wird ein eigenes Device mit Video-Queues erzeugt (`request_device_with_video_support`). Das bedeutet: Bevy und der eigene Kern müssen dieses Device übernehmen (geht über B2). Unter Windows erzwingt das das **Vulkan**-Backend, nicht DX12.
- **Codec-Lücke**: Decode ist nur H.264. Show-typische Formate (HAP/HAP-Q, ProRes, HEVC 10-bit, NotchLC) deckt es nicht ab. HAP ist Snappy auf der CPU plus BC1/BC3/BC7 auf der GPU, und BC-Formate unterstützt wgpu (`TEXTURE_COMPRESSION_BC`) [V]. Das ist ohne HW-Decoder machbar und für Shows der robustere Weg [U].
- **grafton-ndi 3.0.0** [V]: kein GPU-Interop. Ein Desktop-Build lädt die NDI-Runtime dynamisch (Breaking in 3.0). Lizenz Apache-2.0, das NDI-SDK ist proprietär [S: Vorrecherche].
- **GStreamer/FFmpeg**: Eine Brücke zu wgpu muss man selbst schreiben (siehe Tabelle V3). Konkret: VAAPI-Surface → dma-buf → `texture_from_dmabuf_fd`. NV12 als Multi-Plane-dma-buf ist nicht unterstützt (#9801, offen). Ein Workaround sind zwei Single-Plane-Imports mit Offsets [U]. Unter Windows: D3D11VA/D3D12-Decode → Shared Handle → `texture_from_raw` + `with_plane_slice` [V für API].

### 2.6 WebGPU / WASM (Annahme 13)

Web-fähig sind der Core-Satz plus die WebGPU-Optional-Features, die wgpu kennt: `timestamp-query`, `shader-f16`, `indirect-first-instance`, `float32-filterable/blendable`, `dual-source-blending`, `clip-distances`, `primitive-index`, BC/ETC2/ASTC und `subgroups` (dieser Name existiert, wird im Web aber erst auf trunk gemeldet) (`features.rs:1141-1829`) [V]. Alles mit „This is a native only feature“ fehlt im Web: Mesh, RT, Binding Arrays, Pipeline Cache, MDI-count, Timestamps in Passes, externe Speicher und Display Timing [V]. `texture-formats-tier1/2` steht in der Spec, nicht aber in wgpu [V]. Auf trunk kommen hinzu: `Device::import_external_texture` (Video ohne Kopie, Web) und `create_texture_from_webgpu_handle` (v30) [V]. Im Web gibt es keine Threads für asynchrone Pipeline-Erzeugung. Pipeline-Erzeugung blockiert dort [U].

### 2.7 WESL / wesl-rs

- Die Version ist 0.6.0, nicht 0.4.4 [V]. Die Crate-Familie: `wesl`, `wesl-core`, `wesl-macros`, `wesl-quote` (`quote_module!`), `wgsl-parse`, `wgsl-types`, `wesl-cli`, `wesl-c` (C-API) und `wesl-rs-web` [V].
- **Virtuelle Module**: `VirtualResolver::add_translation_unit(path, TranslationUnit)` nimmt einen AST direkt entgegen. Der Graph-Compiler kann also `wgsl_parse::syntax`-Bäume erzeugen, ohne Text zu rendern [V]. `Router::mount_resolver(prefix, resolver)` hängt Patch-, Slot- und Paket-Namespaces nebeneinander [V]. `Router` ist nicht Send/Sync, darum pro Compile-Thread eine Instanz [V].
- **Mangling**: über `Mangler`-Trait und `ManglerKind` konfigurierbar [V: docs.rs]. Wichtig für stabile Symbolnamen beim Hot-Swap.
- **naga-Erweiterungen** (`naga-ext`): i64/f64, Subgroup-Builtins, `immediate`-Address-Space, Ray-Query-API, `atomic<f32>` u. a. (`crates/wesl/Cargo.toml:16-34`) [V]. **Mesh-Shader und `enable wgpu_binding_array` stehen nicht in der Liste**, `@mesh` wird aber geparst [V]. Für `@task`, `@payload` und `var<task_payload>` habe ich die Unterstützung nicht geprüft [U]. Vor der Festlegung testen.
- **Output** ist WGSL-Text (Bevy nutzt `compiled.to_string()`) [V]. Wer naga-IR direkt will, muss den String wieder parsen. Der WESL-Pfad bringt also den Parse-Roundtrip zurück.

### 2.8 Bevy 0.20 als Adapter oder schlanker eigener Host?

**Pro Bevy** [V]: Schedules statt Render Graph (Passes als Systeme), `RenderCreation::Manual` für ein geteiltes Device, WESL im gleichen Modulsystem, Reflect, Szenen (BSN), Assets, glTF-Import, Meshlets und Solari als fertige Nodes, und der Pipeline-Cache erzeugt Pipelines bereits asynchron.

**Contra Bevy** [V/U]:

1. Major-Releases alle 3 bis 5 Monate, gekoppelt an wgpu-Majors [V]. Der eigene Kern kann dadurch nicht unabhängig wgpu-Fixes ziehen.
2. Alle Fenster werden in einer gemeinsamen Render-Schleife präsentiert (`renderer/mod.rs:111-123`) [V]. Das passt nicht zu „mehrere Ausgänge mit verschiedenen Bildraten und festem Presentation Delay“.
3. Solari ist nur auf Vulkan/Metal verfügbar, Meshlets nur auf Vulkan/Metal [V].
4. Den Frame-Takt und das Pipelining bestimmt Bevy (Pipelined Rendering) [U].

**Empfehlung**: Die Viewer (Ausgabe) sollten auf einem **schlanken eigenen Host** laufen: winit + wgpu + eigener Present-Thread pro Ausgang. Bevy taugt **optional als Content-Adapter**: Bevy-Welt in eine Offscreen-Textur auf demselben Device rendern, als Node im Graph. Für den Editor genügt egui + eframe/egui-wgpu, ohne Bevy. Diese Aufteilung ist eine Ableitung aus den verifizierten Punkten 2 und 3 [U].

### 2.9 Editor: egui und Node-Graph mit Regions

- egui 0.37 + egui-wgpu nutzen wgpu 30 und passen damit zum Kern [V].
- egui-snarl 0.12.0 hängt an egui 0.36 und kennt keine Regions [V].
- Weitere Kandidaten auf docs.rs: egui_graph 0.13 (Teil von nannou-org/gantz, modell-agnostisch, Auto-Layout über `layout-rs`, keine dokumentierte Verschachtelung) [V: docs.rs], egui_xyflow 0.4.1 (egui 0.31, keine Subflows) [V: docs.rs], egui-graph-edit 0.8 [S]. Keiner davon kann verschachtelte Regions.
- **Bessere Basis?** Für VL-artige Regions (Rahmen mit Border-Pins, die Nodes enthalten, Auto-Resize, Splicer/Accumulator-Pins) braucht man eigenes Layout und Hit-Testing. Optionen:
  - **(a)** Eigene Canvas auf egui `Painter` mit eigenem Scene-Graph. Der pragmatischste Weg, gleiche Toolchain, WASM inklusive [U].
  - **(b)** Vello 0.12 (GPU-2D auf wgpu) für die Graph-Darstellung, eingebettet als egui-Paint-Callback [U]. Die wgpu-Version von Vello habe ich nicht geprüft [U].
  - **(c)** Xilem 0.4 [V Tag], Makepad (Release-Tags 2026-11) [V Tag] oder Slint 1.19.1 [V Tag]. Das wäre ein UI-Toolkit-Wechsel ohne Vorteil für Node-Graphen, eigenes Rendering bzw. eigene Ökosysteme. Nicht empfohlen [U].

### 2.10 Text auf der GPU

- **glyphon 0.12** (wgpu 30, cosmic-text 0.19) für UI- und HUD-Text [V]. Rasterisiert in einen Atlas, skaliert also nicht verlustfrei [U].
- **fdsm 0.8.0** (pure Rust, MSDF) für skalierbaren Show-Text: Atlas per fdsm erzeugen, Layout mit cosmic-text oder parley (Tags bis v0.13.0 [V]), eigener WGSL-Shader (median(r,g,b)) [V für Crate, U für Integration].

---

## 3. Neue hilfreiche Crates (bisher nicht genannt)

Versionen aus Git-Tags bzw. Repo-`Cargo.toml` [V], sofern nicht anders markiert.

| Bereich | Crate | Stand | Nutzen |
|---|---|---|---|
| GPU-Profiling | **wgpu-profiler** | 0.28.0, wgpu 30 [V] | Verschachtelte Timer-Scopes ohne Stall, Chrome-Trace, Tracy- und Puffin-Integration [V] |
| Profiling | tracy-client / puffin | [U] | CPU-Timeline neben GPU-Scopes |
| Raw-API-Interop | **ash**, **windows** (windows-rs), **objc2-metal / objc2-io-surface** | werden von wgpu-hal bzw. gpu-video genutzt [V] | Pflicht für Shared Textures, Present-Statistiken und NvAPI-Hooks |
| DXC | hassle-rs | 0.12.0 [V Tag] | Eigene HLSL-Kompilierung mit `-Gis` für Passthrough-Shader [U] |
| Frame-Pacing | **spin_sleep** | Tags spin-sleep-util-0.1.1 [V] | Präzises Warten auf Ziel-Zeitpunkte. Wichtig, weil wgpu kein Present-at-time bietet |
| Display-Kontrolle Linux | wgpu `drm`-Feature (`RawWindowHandle::Drm`) | v30 [V] | Kiosk-Viewer ohne Compositor, Direct Display |
| Farbmanagement | **ocio** (pure-Rust-Port von OpenColorIO) | 0.3.1 vom 11.11.2026, meldet OCIO 2.5.2, **erzeugt WGSL** [V: docs.rs] | ACES/OCIO-Configs direkt als WGSL-Node. Reife unklar [U] |
| Farbmanagement | lcms2 (LittleCMS) | v6.3.0 [V Tag] | ICC-Profile für Projektor- und LED-Kalibrierung |
| Farbmathematik | palette | 0.7.7 [V Tag] | Farbräume auf der CPU |
| Bildformate | image 0.25.10, **exr** 1.74.1 (pure Rust OpenEXR) | [V Tag] | HDR-Plates, LUTs, Render-Outputs |
| Texturkompression | **ktx2** 0.5.0, basis-universal 0.3.0, intel_tex_2 0.5.0 (BC6H/BC7-Encoder) | [V Tag] | GPU-komprimierte Assets, HAP-ähnlicher Videopfad |
| Previz / Szenen | **gltf** 1.0.0 | [V Tag] | glTF-Import ohne Bevy |
| Meshlets | **meshopt** 0.7.0 (meshoptimizer) | [V Tag] | Meshlet-Erzeugung für eigene Mesh-Shader-Nodes |
| 2D-Geometrie | kurbo 0.13.1, lyon (Tessellation) | [V Tag] | Vektor-Nodes, Masken, Warp-Gitter |
| 2D-GPU-Rendering | vello 0.12.0 | [V Tag] | Vektorgrafik auf wgpu, Node-Graph-Canvas |
| Editor-Layout | egui_tiles 0.18.0 (rerun), egui_dock | [V Tag] bzw. [U] | Docking-Layout im Editor |
| 3D-Gizmos | transform-gizmo (egui) | Tag egui-gizmo-0.16.2 [V] | Previz-Manipulation |
| MSDF | fdsm 0.8.0 | [V: docs.rs] | siehe 2.10 |

**Lücken ohne brauchbares Crate** (Websuche ohne Treffer, also [U]):

- **Projection Mapping und Warping** (Mesh-Warp, Bézier-Warp, Soft-Edge-Blending, MPCDI-Import). Selbst bauen. Als Referenzformate dienen MPCDI (VESA) und die Exporte von Kalibrier-Tools. Unter Windows ist NVIDIA Warp & Blend eine Option [S].
- **Present-Feedback und Genlock**: nur Backend-Hooks (siehe 2.3).
- **HAP-Decoder**: kein reines Rust-Crate gefunden [U]. Mit `snap` (Snappy) + BC-Upload in wenigen hundert Zeilen machbar [U].

---

## 4. Die größten Risiken für die Architektur

1. **Zeitsteuerung der Präsentation (kritisch).** wgpu bietet weder Present-at-time (außer VK_GOOGLE, praktisch nur Android) noch Present-Feedback noch Framelock-Anbindung. Exklusives Fullscreen gibt es ebenfalls nicht. Ein „fester Presentation Delay über eine gemeinsame Uhr“ bleibt damit eine app-seitige Schätzung. Für Genlock braucht man NvAPI bzw. `VK_NV_present_barrier` über unsafe Hooks, und die Vulkan-Hooks gibt es erst auf trunk. **Mitigation:** früh einen Prototyp auf der Zielhardware bauen (zwei Rechner, Quadro Sync, LED-Prozessor). Einen wgpu-Fork bzw. ein „present backend“-Modul pro OS einplanen.

2. **Backend-Fragmentierung verhindert ein einheitliches Feature-Set.** DX12 hat keine Buffer-Binding-Arrays, kein Solari, keine Meshlets, keine RT-Pipelines und keinen Pipeline Cache. Metal hat kein MDI-count, MDI läuft auf der CPU, und Fast-Math ist erzwungen. Das Web hat kaum etwas davon. gpu-video erzwingt Vulkan unter Windows. **Mitigation:** Unter Windows und Linux **Vulkan als primäres Backend** wählen, macOS als Sekundär- und Previz-Plattform, das Web nur für den Editor. Im Graph-Compiler eine Capability-Matrix mit Fallback-Lowering (z. B. Mesh → Compute + Indirect, Bindless → Megabuffer).

3. **Hot-Swap-Kosten.** `override` und jede Pipeline-Variante bedeuten eine vollständige Backend-Neukompilierung. Es gibt kein Async-API und nur auf Vulkan einen Pipeline Cache. Bei Kernel-Fusion explodiert die Variantenzahl. **Mitigation:** Variantenzahl begrenzen, Parameter in Uniforms/Immediates statt in Overrides. Pipelines auf Worker-Threads erzeugen und den Swap an Frame-Grenzen. Eigener Content-Hash-Cache über naga-IR plus Vulkan-Pipeline-Cache.

4. **Keine Bitgleichheit.** Spec, naga, Metal (fastMath default) und DXC (ohne `-Gis`) erlauben bzw. erzeugen Abweichungen. Verteilte Viewer, die dieselbe Simulation lokal rechnen, laufen auseinander. **Mitigation:** Simulationszustand autoritativ auf einem Rechner berechnen bzw. deterministisch in Integer/Fixed-Point. Viewer rechnen nur „visuelle“ Floats.

5. **Inter-Prozess-Texturen ohne offizielle API.** Vier verschiedene unsafe Pfade mit eigener Synchronisation. Die wgpu-Interop-API ändert sich gerade (trunk entfernt `VULKAN_EXTERNAL_MEMORY_*`). **Mitigation:** Output als Thread im Render-Prozess starten. Einen getrennten Prozess erst bauen, wenn Isolation nachweislich nötig ist.

6. **Upgrade-Takt.** wgpu-Majors etwa vierteljährlich bis halbjährlich, Bevy-Majors alle 3 bis 5 Monate, WESL drei Minors in vier Wochen, gpu-video, egui und egui-snarl hängen unterschiedlich hinterher (snarl noch auf egui 0.36). **Mitigation:** Bevy entkoppeln (nur Adapter, ggf. später). Eine eigene dünne GPU-Abstraktion pflegen. Versionen workspace-weit pinnen, Upgrades gebündelt pro wgpu-Major.

7. **Video-Codecs.** Der einzige zero-copy-HW-Decoder mit wgpu-Integration (gpu-video) dekodiert nur H.264. **Mitigation:** HAP/HAP-Q (CPU-Snappy + BC) als Show-Standardformat, NDI über die CPU, HW-Decode nur für H.264-Livequellen.

8. **Experimentelle Features im Kernpfad.** Mesh-Shader, Ray Queries und Cooperative Matrix sind „EXPERIMENTAL“ mit angekündigten Breaking Changes. Die Doku widerspricht dem Code (Mesh-Backends, RT-Plattformen). **Mitigation:** pro Backend CI-Smoke-Tests auf echter Hardware. Kein Show-kritischer Pfad ohne Fallback.
