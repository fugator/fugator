# Tangency Labs: Prüfung für die Engine

Stand: 25.11.2026. Geprüft per Klon (`--depth 1`): SolidCraft, solidcore, FieldCraft. PCBCraft steht unter GPL-3.0 und wurde nach unserer Lizenzregel nicht angesehen. Ein Repository „FusionCraft“ gibt es in der öffentlichen Organisation nicht; dort liegen fünf Repositories.

## Überblick

| Repo | Inhalt | Lizenz | Umfang |
| --- | --- | --- | --- |
| SolidCraft | parametrisches 3D-CAD mit Desktop, Web, CLI und MCP | MIT OR Apache-2.0 (plus Markenlizenz) | ca. 3,9 Mio Zeilen inkl. vendortem egui und winit, 6.700 Zeilen WGSL |
| solidcore | Rust-Port des B-Rep-Kerns SMLib von NVIDIA, deterministisch, WASM-fähig | Apache-2.0 | ca. 2 Mio Zeilen |
| FieldCraft | Modellierer für Strukturen, Wärme, Strömung (FEM, Lattice Boltzmann) | MIT OR Apache-2.0 | ca. 300.000 Zeilen, 3.400 Zeilen WGSL |
| PCBCraft | EDA mit KiCad-Kompatibilität | GPL-3.0 | nicht angesehen |

Der Stack ist derselbe wie bei Storytold: wgpu 30, egui 0.37, eigene Forks von egui und winit (bei SolidCraft unter `vendor/`), dasselbe Craft-Prinzip mit `AGENTS.md`, `cargo xtask ci`, Schichtregeln, Command-Registry für GUI, CLI und MCP.

## Was für uns interessant ist

### 1. Agenten-Skills (größter Fund für unseren Entwicklungsprozess)

SolidCraft hat zwei getrennte Skill-Sätze im Format Agent Skills:

- **`.agents/skills/`: 20 Skills für die Arbeit am Code.** `.claude/skills` ist ein Symlink darauf, `AGENTS.md` verweist auf sie, und `cargo xtask skills` prüft, dass Tabelle, Ordner und READMEs übereinstimmen. Beispiele:
  - `full-stop`: eine Änderung unbeaufsichtigt bis zum prüfbereiten PR bringen; beweisen, selbst reviewen, einreichen, bis grün beobachten, aufhören; nie mergen.
  - `babysit-pr`: lokale Prüfung vor jedem Push, auf CI und Review-Bot warten ohne die API zu fluten, echte Befunde beheben.
  - `takeover`: fremde PRs oder verwaiste Reservierungen übernehmen, Urheberschaft erhalten.
  - `repro-first`: Fehler, die nur auf manchen Rechnern, Treibern oder Displays auftreten; Beleg aus einem Release-Build, Fix auf diese Bedingung begrenzt.
  - `crash-safety`, `layers`, `tests`, `performance`, `ground-rules` (Abhängigkeiten, Lizenzen, Attribution), `kernel-rules` (eine Implementierung, keine Fix-Flags, Teständerungen nur mit Herleitung).

  Ein Teil basiert auf „tstack“ (MIT).
- **`skills/`: 6 Skills für Agenten, die SolidCraft über MCP benutzen** (modellieren, ändern, prüfen, Mechanismen, Fehler melden). Sie lehren das Planen in Zahlen, das Bauen in wenigen `batch`-Aufrufen, das Prüfen jedes Schritts mit `measure` und listen bekannte Fallen. Der MCP-Server liefert sie über ein Tool `skill_reference` aus, damit auch Agenten ohne Dateizugriff sie lesen können.

**Für uns:**
- Die Code-Skills sind eine fertige Vorlage für unsere Prozess-Skills und passen zu unseren Regeln: Klasse A bis C, nie selbst mergen, Treiberfehler nur mit Beleg.
- Die Produkt-Skills sind ein Muster für unsere LLM-Schnittstelle: Skills für das Patchen, das Programmieren von Cues und das Debuggen einer Show, ausgeliefert über unseren MCP-Server.

### 2. Orakel mit Referenzfällen

`cargo xtask oracle` spielt 90 Referenzteile über die Command-Engine ab und vergleicht mit erwarteten Werten. Diese kommen entweder analytisch aus Formeln oder aus FreeCAD als unabhängigem Kern, der nur als externes Programm läuft. Daraus entsteht `docs/oracle.md` als Tabelle mit Quelle, Ergebnis und Methode pro Fall.

**Für uns:** eine Vorlage für den Bericht unserer Konformitätssuite und der CPU-Referenzen.

### 3. Eigenständige Crates (wenige Abhängigkeiten)

| Crate | Inhalt | Abhängigkeiten | Für uns |
| --- | --- | --- | --- |
| `panel-layout` | Docking-Kern ohne UI-Bindung: Panels nach ID mit Zone und Größen, Dock, Floating, eigene Fenster, gespeichertes Layout als Wert | serde, serde_json, schemars, thiserror | Docking für unseren Editor ohne den egui-Fork; ersetzt die Lücke, die `craft-ui` hinterlässt |
| `space-mouse` | 3D-Maus unabhängig vom Lesen des Geräts: HID-Report-Deskriptor parsen, Reports dekodieren | serde | 6DoF-Controller für Kamera und Previz, live |
| `control` | Kontrollkanal mit Token pro Start über Loopback | serde, serde_json | Vorlage für das lokale Steuern des Editors durch Agenten |
| `ui-registry` | benennt Widgets und merkt sich, wo sie gezeichnet wurden; UI-Tests und Szenarien finden Widgets über Namen statt Pixel | egui | direkt für unsere egui_kittest-Tests und das Steuern der GUI durch Agenten |
| `mcp-server` | JSON-RPC 2.0 über stdio, MCP-Lebenszyklus, Tool-Schemas mit Prüfung der Argumente | serde_json | klein, Vorlage oder direkt nutzbar |
| `craft-plugin-wasm` | Komponenten-Sandbox auf wasmtime 48 mit Component Model und cap-std; nur ausdrücklich gebundene Imports existieren | wasmtime, cap-std | Vorlage für unsere WASM-Plugins Dritter |

### 4. 3D-Viewport auf wgpu

`viewport` und `viewport-gpu` (ca. 21.000 Zeilen, 2.200 Zeilen WGSL) bilden den gemeinsamen Viewport der Craft-Apps:
- Orbit-Kamera mit Perspektive oder Orthografie, Picking-Strahlen;
- ein kleiner CPU-Rasterizer als Referenz;
- GPU-Pipelines, die im Fenster über einen egui-`PaintCallback` zeichnen und headless dieselben Bilder erzeugen.

Die Crates hängen an Datentypen von solidcore (`solidcore-record`, `solidcore-tess`), sind also nicht direkt einbindbar.

**Für uns:**
- Vorlage für die Previz der Venue und den 3D-Blick im Editor.
- Bestätigung unseres Plans, große Zeichnungen im Graph-Editor über `PaintCallback` zu lösen.
- Bestätigung des Musters, dass headless dieselben Pipelines zeichnen wie das Fenster, für Golden Images und `capture_viewport`.

### 5. STEP- und IGES-Import

Über solidcore liest SolidCraft STEP und IGES und tesselliert sie. Architekten liefern Venues oft als CAD-Daten.

**Für uns:** später ein separates Konverter-Werkzeug von STEP nach glTF für Previz und Projection Mapping, nicht in der Engine, weil der Kern rund 2 Millionen Zeilen hat.

### 6. FieldCraft: Lattice Boltzmann auf der GPU

`lbm-gpu` (ca. 8.900 Zeilen Rust, 3.100 Zeilen WGSL) führt die Strömungsrechnung als Compute-Shader aus, mit Wärme und dem CPU-Schema als Referenz.

**Für uns:** eine mögliche Vorlage für einen GPU-Fluid-Operator (Farbe, Rauch, Strömung). Das Schema ist allerdings auf Ingenieursgenauigkeit ausgelegt (schwach kompressibel, offene Ränder) und damit schwerer als für Visuals nötig.

### 7. Path Tracer

Das Crate `gpu` von SolidCraft enthält einen Path Tracer in Compute-Shadern (ca. 4.000 Zeilen WGSL), also ohne Raytracing-Pipelines. Nicht im Detail geprüft. Mögliche Vorlage für `Bake :enhanced` oder für den Ausweichpfad ohne Ray Queries.

## Nicht relevant

B-Rep-Modellierung, Skizzen mit Constraints, Blech, FEM, Mehrkörperdynamik, Montage.

## Kandidaten für Entscheidungen

1. **Prozess-Skills nach dem Vorbild von SolidCraft:** `.agents/skills/` mit Symlink `.claude/skills`, geprüft von `xtask skills`, angepasst an unsere Regeln; Superpowers bleibt für Aufgaben-Specs und Pläne.
2. **Produkt-Skills über MCP:** Skills für das Patchen, das Programmieren von Cues und das Debuggen einer Show, im Repository und über ein MCP-Tool ausgeliefert.
3. **Einbinden bzw. vendoren:**
   - `panel-layout` (Docking) und `space-mouse` vendoren;
   - `ui-registry` und `mcp-server` als Vorlage;
   - Viewport, Plugin-Sandbox und Kontrollkanal als Vorlagen zum Portieren.

## Nachtrag: Path Tracer und Strömungslöser im Detail

### Path Tracer (SolidCraft, `crates/gpu/src/path`)

ca. 4.000 Zeilen WGSL und 17.000 Zeilen Rust (davon gut die Hälfte Tests). Ein progressiver Produkt-Renderer, kein Echtzeit-Renderer.

- **Strahlverfolgung:**
  - BVH in Software: auf der CPU gebaut, Median-Split mit binned SAH (16 Bins, Tiefe höchstens 30), im Compute-Shader traversiert;
  - braucht keine Ray-Query-Features und läuft damit auf allen wgpu-Backends;
  - bis 8 Mio. Dreiecke; die Welt wird für f32 um das Kameraziel neu verankert.
- **Licht und Material:**
  - unidirektionales Monte Carlo, GGX/Smith passend zu einer CPU-Referenz (`render::surface`);
  - Flächen-, Punkt- und Richtungslichter, Environment-Map mit Importance Sampling über eine Alias-Tabelle;
  - Glas mit exakter Fresnel-Rechnung, verschachtelte Medien (bis 16), spektrales Glas, Volumen, optional Kaustiken über Photonen.
- **Ausgabe:**
  - optionaler Denoiser mit Albedo- und Normal-Guides; er filtert nur die Ausgabe, nie die Akkumulation;
  - adaptives Sampling, gekachelte Bilder für große Formate.
- **Robustheit:**
  - Arbeit in kleinen, gemessenen Häppchen mit Abbruch und Timeouts gegen Treiber-Hänger, eigene Zeitgrenze für Software-Vulkan;
  - Fehlerzähler pro Pfad; ein Job scheitert erst ab einem Anteil von 10⁻⁶ fehlerhafter Pfade.
- **Numerik:** Addition und Subtraktion von f32 werden teils ganzzahlig über die Bits definiert, weil WGSL dem Compiler Umordnung erlaubt. Der Grund ist Reproduzierbarkeit an Grenzfällen der Geometrie.
- **Abhängigkeiten:** Das Crate hängt an Viewport, Render-Jobs, Geometrie und Datentypen von solidcore. Also portieren, nicht einbinden.

**Für uns:**
1. **Ausweichpfad für Ray Queries.** BVH-Traversal in Compute-Shadern gibt uns Strahlen auf Metal, DX12 und Vulkan ohne experimentelle Features. Das ist besser als der bisher geplante Ausweichpfad über SDF oder Screen Space. Einschränkung: Die BVH wird auf der CPU gebaut. Das passt für statische Geometrie (Venue, BLAS mit Rate OnChange). Dynamische Geometrie bräuchte einen BVH-Bau auf der GPU, etwa LBVH, und den gibt es dort nicht.
2. **`Bake :enhanced`.** Eine aufgezeichnete Show offline in Produktqualität neu rendern. Der Path Tracer ist dafür eine Vorlage.
3. **Bausteine:** Denoiser mit Guides, Importance Sampling der Environment-Map, BRDF-Code mit CPU-Referenz.
4. **Nicht für 60 fps live gedacht:** Er rechnet progressiv, und seine Robustheit ist auf lange Offline-Jobs ausgelegt.

### Strömungslöser (FieldCraft, `lbm` und `lbm-gpu`)

CPU-Löser ca. 32.600 Zeilen, GPU-Teil 8.900 Zeilen Rust und 3.100 Zeilen WGSL.

- **Schema:**
  - D3Q19 mit Two-Relaxation-Time und Guo-Forcing, dazu MRT und regularisierte Varianten;
  - Turbulenz über Vreman-LES und Spalart-Allmaras;
  - ein zweites Gitter für Wärme.
- **Ränder:** Halfway-Bounce-Back, Einlässe, Auslässe, Lüfter mit Kennlinie, poröse Zonen. Hindernisse werden mit exakten Prädikaten voxelisiert.
- **GPU-Ausführung:**
  - zwei Populationspuffer im A-B-Muster, f32;
  - auf demselben Gerät deterministisch, innerhalb der Toleranzen der Verifikationstests gleich zur CPU-Referenz;
  - mehrere Schritte pro Submit, die Populationen bleiben auf der GPU, zurück kommen nur Bilder, Historien und die Stabilitätsprüfung.
- **Nur 3D:** Es gibt kein D2Q9.
- **Speicher:** zwei Puffer mit je 19 f32 pro Zelle, also etwa 152 Byte pro Zelle. Ein Gitter mit 128³ Zellen braucht etwa 320 MB, eines mit 256³ etwa 2,5 GB.
- **Abhängigkeiten:** Die Crates hängen an `fieldcraft-model`, `fieldcraft-mesh` und `fieldcraft-gpu`. Also portieren, nicht einbinden.

**Für uns:**
1. **3D-Strömung für Installationen:** Nebel, Rauch, Luft um Körper. Interessant ist die Kombination mit Tracking: Körper der Zuschauer werden voxelisiert und als Hindernisse in die Strömung gestellt. Machbar bei mittleren Gittern (etwa 128³).
2. **Für Julias 2D-Leinwand** braucht es eine D2Q9-Variante. Die Kernel ließen sich übertragen, das wäre aber Eigenarbeit. Alternativ ein einfacheres Stable-Fluids-Verfahren.
3. **Was der Löser bietet:** ein stabiles Schema mit sauberen Rändern und CPU-Referenz, passend zu unserem Orakel-Prinzip (Massenerhaltung als Invariante, CPU-Vergleich).
4. **Was er zu viel hat:** Ingenieursgenauigkeit und Funktionen wie Lüfterkennlinien, poröse Zonen und Wärme. Für Visuals reicht ein Bruchteil davon.

**Wichtig:** Weder Tracer noch Löser brauchen Features jenseits von Compute und Storage-Buffern. Beide laufen auf allen unseren Backends.
