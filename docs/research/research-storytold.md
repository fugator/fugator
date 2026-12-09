# Storytold / ArtCraft: Prüfung für die Engine

Stand: 24.11.2026. Geprüft per Klon (`--depth 1`): craft-libs, EffectCraft, FilmCraft, AniCraft, VectorCraft.

## Überblick

| Repo | Inhalt | Umfang (Rust) |
| --- | --- | --- |
| craft-libs | 203 gemeinsame Crates der Craft-Apps | ca. 1,47 Mio Zeilen |
| EffectCraft | Motion Graphics und Compositing nach dem Vorbild von After Effects | ca. 580.000 Zeilen, 17.000 Zeilen WGSL |
| FilmCraft | Nonlinearer Videoschnitt, Farbe, Ton | ca. 360.000 Zeilen |
| AniCraft | 2D-Vektoranimation nach dem Vorbild von Animate | ca. 210.000 Zeilen |
| VectorCraft | Vektorillustration | ca. 1,47 Mio Zeilen |

- **Lizenz:** alles MIT OR Apache-2.0. Das passt zu unserer Lizenzregel; symphonia (MPL-2.0) ist ebenfalls erlaubt.
- **Stack:** Rust 1.95, wgpu 30, egui 0.37. EffectCraft, FilmCraft und VectorCraft nutzen eigene Forks von egui und winit; AniCraft nutzt das normale egui 0.36.
- **Reife:** Die Projekte sind laut eigenem Badge „young and moving fast“. Sie werden offensichtlich größtenteils von KI-Agenten in hohem Tempo geschrieben (AGENTS.md, CLAUDE.md, Pfade von Agent-Arbeitsverzeichnissen in der Doku).
- **Tests:** Getestet wird viel: CPU-Orakel als Referenz, GPU-Parität gegen CPU, Fuzzing, ffmpeg als externes Orakel.

## Wichtigster Befund

Timeline- und Graph-Editoren sind **keine wiederverwendbaren Bausteine**:
- Sie liegen in der jeweiligen `ui-egui`-Crate und hängen direkt am Projektmodell der App.
- Umfang: EffectCraft-Timeline ca. 7.300 Zeilen, Graph Editor ca. 1.250 Zeilen; FilmCraft-Timeline ca. 6.500 Zeilen.
- „Graph“ meint dort einen Kurven-Editor (Value und Speed Graph wie in After Effects), keinen Node-Graph. Einen Node-Editor gibt es in keinem Repo.

Sie taugen als Vorlage für unsere Spezial-Editoren, nicht als Abhängigkeit.

## Direkt nutzbar (eigenständig, wenige Abhängigkeiten)

| Crate | Inhalt | Nutzen für uns |
| --- | --- | --- |
| `craft-time` (craft-libs) | `Tick` = 1/254.016.000.000 s, rationale Frameraten inkl. NTSC, SMPTE-Timecode mit Drop-Frame | Kandidat für die Show-Zeit statt `num-rational`; Timecode-Anzeige |
| `effectcraft-keyframe` | Keyframes nach After-Effects-Semantik: Linear, Bezier, Hold, Ease als Speed und Influence, räumliche Bezier über Bogenlänge, Auto- und Continuous-Bezier, Roving | Grundlage der Interpolation im Kern „Zeitachse“ |
| `anicraft-geom` | `fit` (Schneider-Fitting für Freihandstriche mit Eckenerkennung), `brush` (Strich-Outline mit Druck, Taper, Dabs), `pressure` (monotone Druckkurven), `morph` (kompatible Pfade für Shape-Tweens); hängt nur an serde und i_overlay | sehr nah an Projection Painting: `fit-curve`, Strichgeometrie, Morph zwischen Strichen |
| `craft-cms`, `craft-color-transform` | ICC v2/v4 in reinem Rust, 3D-LUTs, OkLab, PQ und HLG | ersetzt lcms2 (C); OCIO bleibt offen |
| `craft-timeline` | neutrales Edit-Modell mit OTIO, FCPXML, FCP7 XML, EDL, ALE | Import von Schnittlisten in die Zeitachse (später) |
| `craft-video` | ProRes, H.264, DNxHR, VP8 in reinem Rust, dazu HEVC, VP9, AV1 im FilmCraft-Pfad | Import-Konvertierung nach HAP; keine Show-Wiedergabe, da CPU-Decode |
| `filmcraft-scopes` | Waveform, Parade, Histogramm, Vektorskop als reine Mathematik, Zusammenfassung als Zahlen | Messwerkzeuge im Multiviewer, für das LLM lesbar |
| `craft-lottie`, SVG, Text (harfrust) | Import vektorieller Inhalte | später, für Content |

## Als Vorlage (Code lesen, Muster übernehmen)

- **`anicraft-gpu`:** Compute-Rasterizer für Vektorgrafik (Kanten in 16×16-Kacheln, exakte Flächenabdeckung pro Pixel, ca. 1.300 Zeilen WGSL), mit CPU-Orakel als Referenz. Möglicher Render-Pfad für Julias Striche als Vektoren.
- **`effectcraft-gpu`:** ca. 17.000 Zeilen WGSL, jeweils gegen die CPU-Version geprüft:
  - 38 Blend-Modi, Blurs, Keyer, LUTs, Distort, Noise und Partikel;
  - ein Texturpool.

  Das ergäbe eine Startbibliothek für unsere WESL-Pakete. Ein Port ist nötig, weil Bind-Layouts und Dispatch eigene sind.
- **UI:** Timeline, Graph Editor und das Docking aus `craft-ui` als Vorlagen für Cue-Liste, Timeline mit Kurven-Editor und Dock-Layout.
- **Architekturmuster, die zu unserem Entwurf passen:**
  - Die Engine kennt keine UI.
  - GUI, CLI und MCP sitzen auf derselben Session und Command-Registry.
  - Ein CPU-Orakel dient als Referenz für GPU-Parität.
  - Schichtregeln werden per `cargo xtask` erzwungen.
- **Stiftschicht unter Windows:** `vectorcraft/apps/vectorcraft/src/windows_stylus.rs` liest `POINTER_PEN_INFO` (Druck, Neigung, Rotation, Radierer, Seitentaste) über einen winit-Message-Hook. Das ist eine gute Vorlage für unsere Stiftschicht, ohne Pointer-History und ohne WinTab.

## Nicht passend oder Vorsicht

- **egui-Fork:** `craft-ui` ist an den egui- und winit-Fork von Storytold gebunden (Patches auf egui, eframe, winit). Wer `craft-ui` übernimmt, übernimmt den Fork.
- **Eingeschränkte Crates:** `craft-midi` kann nur MIDI-Dateien, kein Live-I/O. `craft-mcp` ist minimal.
- **Fehlt:** HAP, NDI, Node-Editor, Replikation, Live-Show-Funktionen.
- **Tempo:** Millionen Zeilen in Monaten bedeuten, dass sich APIs laufend ändern. Wenn überhaupt, dann nur mit gepinnter `rev` einbinden, besser einzelne Crates vendoren oder portieren.
- **Patente:** Bei H.264- und HEVC-Decodern für ein geschlossenes kommerzielles Produkt sind die Codec-Patente zu prüfen; die Patentklausel von Apache-2.0 deckt keine Patentpools Dritter ab.

## Kandidaten für Entscheidungen

1. **Show-Zeit als ganzzahliger Tick** (254.016.000.000 pro Sekunde, Format von `craft-time`) statt `num-rational`.
   - Ganzzahl statt Bruch, exakt für alle Broadcast-Frameraten und Audioraten (24, 25, 30, 48, 50, 60, 90, 100, 120, 144, 240 Hz).
   - Nicht exakt sind etwa 165 Hz, weil 11 kein Faktor ist.
   - i64 reicht für etwa 420 Tage, u64 für etwa 840. Installationen brauchen deshalb Epochen.
2. **`anicraft-geom` als Basis** für `fit-curve`, Strichgeometrie und Morph, vendored.
3. **`craft-cms` statt lcms2** für Farbmanagement.
4. **`effectcraft-keyframe` als Basis** der Interpolation im Zeitachsen-Kern.
5. **WGSL-Effekte aus EffectCraft** als Startbibliothek, portiert nach WESL.

## Nachtrag: MaterialCraft (Node-Editor)

MaterialCraft ist ein Material-Designer nach dem Vorbild von Substance Designer, ca. 91.000 Zeilen Rust, MIT OR Apache-2.0, egui-Fork 0.37. Gerechnet wird auf der CPU (kein WGSL), mit inhaltsadressiertem Cache.

**Node-Editor** (`crates/ui-egui/src/graph`, `function`, `annotation`): 72 Dateien, ca. 4.700 Zeilen ohne Tests, dazu Interaktionstests mit egui_kittest.

- **Vorhanden:**
  - Navigation und Darstellung: Kamera (Pan, Zoom, Fit), Raster, Node-Karten mit Live-Vorschaubild, typisierte Ports mit Farbe.
  - Drähte: Bezier mit wählbarer Achse (also auch von oben nach unten), Treffertest und Auswahl, Tauschen und Löschen.
  - Gliederung: Rahmen, Kommentare, Pins.
  - Suche und Bibliothek: Node-Suche mit Leertaste, Drag and Drop aus der Bibliothek.
  - Hierarchie: Navigation in Untergraphen mit Brotkrumen, ein eigener Editor für Funktionsgraphen (verschachtelte Wertgraphen).
  - Bedienung: Kontextmenüs; jede Änderung läuft als Engine-Command (JSON).
- **Fehlt für uns:** Regions, die im Graph sichtbar verschachtelt sind (Untergraphen werden nur betreten, nicht eingebettet gezeichnet), Fluss von oben nach unten als Standard, Effekt-Schiene, Live-Werte an Drähten, Taktmarken.
- **Kopplung:** 49 von 72 Dateien greifen auf `MaterialCraftApp` bzw. die Engine zu (ca. 1.100 Zeilen). Ein Port heißt also, diese Stellen auf unser Modell und unsere Deltas umzustellen.

**Textformat** `craft-material-graph` (`.tcgraph`): eine Zeile pro Node, `node <id> <kind> key=@<id>`, Untergraphen als `subgraph … end`. Das ist flach und ohne Typen, bestätigt aber die Idee „IDs im Text, Verbindungen über IDs“. Auch die Determinismus-Regel deckt sich mit unserer: gleiche Bits auf jeder Plattform und jeder Thread-Zahl, eigene Transzendentalfunktionen, feste Aufteilung paralleler Schleifen.

**Einschätzung:** Das ist die beste vorhandene Vorlage für unsere eigene Canvas. Als Startpunkt eignen sich die modellunabhängigen Teile: Kamera, Raster, Drahtgeometrie, Treffertests, Auswahl, Suche, Rahmen, Kommentare, Kittest-Tests. Regions, Effekt-Schiene und Anbindung an Deltas und Journal bauen wir selbst.

## Nachtrag: Die drei Timelines im Vergleich

| | FilmCraft (Premiere) | EffectCraft (After Effects) | AniCraft (Animate) |
| --- | --- | --- | --- |
| Umfang UI | ca. 6.500 Zeilen | ca. 7.300 Zeilen + Graph Editor 1.250 | ca. 2.500 Zeilen |
| Paradigma | Spuren mit Clips über Zeit | Layer-Balken mit Eigenschaftsbaum und Keyframes | Raster aus Einzelbildern mit Tween-Spannen |
| Stärken | Edit-Algebra (`filmcraft-edit`, 5.100 Zeilen: Insert, Overwrite, Lift, Extract, Ripple, Roll, Slip, Slide, Rate Stretch, Sync-Lock), Snapping, Marker, In/Out, animierter Zoom unter dem Cursor, Geometrie als GPU-Meshes mit Culling, Waveforms, Thumbnails, Automation-Lanes mit Keyframes, Mixer-Automation mit Touch und Latch | Keyframes nach AE-Semantik, Stopwatch, Keyframe-Navigator, scrubbare Werte, Work Area, Cache-Balken, Value- und Speed-Graph | Motion Editor mit Retiming als reine Datenoperation |
| Für uns | Spuren mit Intervallen, Bedienung, Navigation, Automation | Keyframe-Zeilen und Kurven-Editor | kaum, da bildbasiert |

**Gemeinsam:** Jede Geste endet in genau einem Engine-Command. Damit ist sie rückgängig zu machen, steht im Journal und lässt sich über den Kontrollkanal fernsteuern. Die Zeit sind ganzzahlige Ticks. Die Timelines sind eng an das jeweilige Projektmodell gebunden (`FilmcraftApp`, `Sequence`, `Comp`, `Layer`).

**Was allen dreien für uns fehlt:**
- ein Lineal in Takten und Schlägen mit Tempo-Karte und Quantisierung;
- Folgen einer externen Clock oder eines Timecodes mit Anzeige von Chase und Freewheel;
- Spuren, die beliebige Controls statt Medien oder Layer-Eigenschaften steuern;
- mehrere gleichzeitig laufende Timelines;
- die Sicht der Arbitration, also welche Ebene gerade gewinnt;
- Verknüpfung mit Cues, Lookahead- und Warm-up-Marken;
- Live-Aufnahme in Spuren (`:touch`, `:latch`, `:write`) für beliebige Controls;
- Pfade im Viewport;
- Kalenderansicht für `schedule`.

**Einschätzung:** Für unseren Timeline-Editor ist FilmCraft die Vorlage für Spuren, Clips, Navigation, Snapping und Automation, EffectCraft die für Keyframe-Zeilen und den Kurven-Editor. `effectcraft-keyframe` und die Edit-Algebra aus `filmcraft-edit` lassen sich als Datenlogik portieren; die UI wird neu auf unser Modell geschrieben, mit beiden als Vorlage.

## Nachtrag: SoundCraft (DAW nach dem Vorbild von Pro Tools)

ca. 124.000 Zeilen Rust, MIT OR Apache-2.0, egui-Fork 0.37, cpal 0.18, midir. Edit-Fenster, Mix-Fenster, MIDI, Automation, Surround, Plugin-Hosts für CLAP, VST3 und Audio Units.

| Baustein | Inhalt | Nutzen für uns |
| --- | --- | --- |
| Tempo- und Meter-Map (`craft-time`, Modul `soundcraft::tempo`) | Takte und Schläge ↔ Samples, 960 Ticks pro Viertel, Tempo-Rampen linear, parabolisch, S-Kurve | schließt die Lücke „Lineal in Takten und Schlägen“ unserer Timeline; liegt in craft-libs |
| Automation-Pässe | Write, Touch, Latch, Trim live von Fadern; Thin, Glide, Coalesce | Vorlage für `:touch`, `:latch`, `:write` und für das Ausdünnen aufgenommener Kurven |
| Echtzeit-Audio (`playback`, `mix`) | Audio-Thread besitzt die Mix-Engine und einen `Arc<Session>`-Snapshot, der über einen Kanal getauscht wird; kein Blockieren, keine Allokation im eingeschwungenen Zustand; Plugins entstehen außerhalb des Audio-Threads und werden auf dem UI-Thread freigegeben; stille Clock als Ersatz ohne Gerät | Vorlage für unsere Audio-Islands, passt zum Snapshot-Modell |
| Surround | Formate bis 9.1.6 und Ambisonics, paarweiser Constant-Power-Panner, Downmix nach ITU-R BS.775 | Mehrkanal-Beschallung in Installationen |
| Edit-Fenster | Shuffle, Slip, Spot, Grid; Lineal in Bars|Beats, Min:Sec, Timecode, Samples | weitere Timeline-Vorlage, vor allem für das Raster in Takten |
| Plugin-Hosts | eigene FFI für CLAP, VST3, AU, `unsafe` nur dort | später, falls Audio-Plugins gebraucht werden; Lizenzen der SDKs prüfen |

**Schwächen für den Show-Betrieb:**
- Geräte-I/O nur über die Standard-Ein- und Ausgabe des Systems, als zwei getrennte cpal-Streams. Gerechnet wird in 512-Sample-Blöcken mit Resampling auf die Geräterate. Für Shows braucht es die Wahl des Interfaces, kleine Blöcke und viele Kanäle.
- Keine Control Surfaces: HUI, MCU und EUCON sind laut eigener Liste nicht umgesetzt.
- Beat-Analyse ist offline („Beat Analysis“, „Identify Beat“); ob sie live taugt, ist nicht geprüft.
