---
title: "Architektur-Blueprint v4"
source: "Claude Doc, https://claude.ai/artifact/CKxV6wHBqMKsXjVL5ibroD, Revision 64"
exported: 2026-12-09
notes:
  - "Der Text des Docs, unverändert bis auf vier Stellen, die der Export nicht mitnahm."
  - "Drei Verweise auf die Sprachspezifikation v0.2 (Abschnitte 1, 9 und 17) standen im Export als das Wort Doc. Sie zeigen jetzt auf spec-v0.2.md."
  - "Die Zeichnung in Abschnitt 2 stand im Export als Platzhalter. Sie liegt als blueprint-v4-architecture.svg daneben, aus dem Code des Docs, mit festen Farben."
  - "Jünger sind kern.md und die Abschlussdateien. Der Abgleich mit diesem Text steht in abgleich.md."
---
# Architektur-Blueprint v4: LLM-native Show- und GPU-Engine (Rust · wgpu)

Nov 24, 2026 · @Johannes

## 1 Zweck und Leitentscheidungen

Dieser Blueprint beschreibt, wie die Engine gebaut wird. Sprache und Semantik stehen in [Sprachspezifikation v0.2](spec-v0.2.md); wo beide abweichen, gilt die Spezifikation. Ziel ist eine Engine für GPU-Live-Coding, Shows und Installationen, die ein LLM genauso bedienen kann wie ein Mensch. Der erste Bau trägt Projection Painting live auf einem Rechner.

1. **Eigener Host** aus winit, wgpu und egui. Bevy ist ein optionaler Adapter, kein Fundament.
2. **Stabile Identität:** State, Deltas, Layout, Inspektion und Diagnosen hängen an Node-IDs.
3. **Alles geht durch das Journal:** Jede zustandswirksame Änderung ist ein Eintrag. Werte umgehen den Compiler, nie das Journal. Einzige Ausnahme ist die Ausgangsstufe.
4. **Die letzte gute Revision läuft weiter:** kein schwarzes Bild, keine Exception auf der Leinwand.
5. **Live und Bake sehen gleich aus:** Optimierung verändert das Bild nicht.
6. **Nichts wird geraten:** Fehler sind lokal und tragen ID, Ursachenkette und Fixes als Delta.
7. **Determinismus nur, wo er deklariert ist:** `:exact`, `:visual` oder `:authoritative` pro replizierter Island.
8. **Tolerant lesen, strikt schreiben:** Der Parser nimmt viel an, der Printer gibt eine kanonische Form aus.
9. **Mechanismen, keine Pflichten:** Fallback, Redundanz, Panic und Sync sind Angebote, die eine Show einbaut oder weglässt.
10. **Ein Rechner ist der Sonderfall eines Clusters:** Kommt der Cluster, ändern sich weder Sprache noch Patches.

## 2 Überblick der Laufzeit

Strukturänderungen aus Editor, Datei oder LLM gehen als Delta ins Journal, dann durch Typcheck und Optimierer, und landen als CPU-Schedule und `GpuFrame` beim Host. Pin-Werte gehen ebenfalls ins Journal, aber direkt in Slots und Uniforms, ohne Compile.

![Architektur auf einen Blick · Struktur- und Wertepfad](blueprint-v4-architecture.svg)

| Schicht | Aufgabe | Abschnitt |
| --- | --- | --- |
| Host | Fenster, Ausgänge, Prozesse, Device, Fähigkeiten | 3 |
| Compiler | Parser, Printer, Delta, Typcheck, Optimierer | 4 |
| Interpreter | CPU-Schedule, Slots, Wertemodell, Journal | 5 |
| GPU-Pfad | GpuFrame, Codegen nach WESL, Ressourcen, Hot-Swap | 6 |
| Live-Engines | Arbitration, eingebaute Engines, Fork, Ausgangsstufe | 7 |
| Eingabe und Medien | Stift, Controller, Clocks, Video, Streams | 8 |
| Verteilung | Session-Protokoll, Log-Replikation, Sync, Redundanz | 9 |
| Actors | eigene Laufzeit mit OTP-Semantik | 10 |
| Werkzeuge | Editor, Showbook, git, LLM | 11, 12 |

**Wo was lebt:** Werte pro Tick fließen durch den DAG einer Island. Dinge mit Lebenszyklus (Geräte, Dienste, Sitzungen) sind Actors, Elemente mit Identität laufen über `for-each :key`. Massendaten (Partikel, Texturen, Geometrie) bleiben auf der GPU; die CPU orchestriert, die GPU bestimmt Anzahlen.

## 3 Host und Prozesse

Der Host besteht aus winit (Fenster, Eingabe), wgpu (GPU) und egui (Editor, Bedien-UIs). Der Core (Modell, Typcheck, Interpreter, GPU-Executor) hängt nur an wgpu. Bevy lässt sich als optionaler Adapter anschließen: Er teilt das Device über `RenderCreation::Manual` und rendert in eine Textur, die im Patch wie jede andere Quelle erscheint.

### Prozesse und Threads

- Ein Prozess pro GPU. Darin ein Engine-Thread (Island-Ticks, Interpreter, Aufbau des `GpuFrame`), Compile-Worker (Typcheck, Codegen, Pipeline-Erzeugung) und ein Ausgabe-Thread pro Fenster mit eigenem Takt.
- Eine eigene kleine Present-Schicht über `as_hal` liefert Present-Timing, Frame Pacing und Late Latching, weil wgpu weder Present-Feedback noch exklusives Fullscreen anbietet.
- Late Latching: Ein Ausgabe-Thread liest Stift- und Controller-Werte so spät wie möglich vor dem Submit, nicht zu Tick-Beginn.

| Betriebsart | Aufbau |
| --- | --- |
| Entwicklung | eine Exe, Engine und Editor in getrennten Threads |
| Show | Editor als eigener Prozess; ein Absturz des Editors berührt die Ausgabe nicht |
| Installation | wie Show, dazu Watchdog (sd-notify bzw. Windows-Dienst) und Updates über velopack |

### Ausfall und Wiederherstellung

- **Fallback-Prozess** (opt-in): ein kleiner Prozess pro Rechner, der ein Notbild in einem Fenster hinter dem Hauptfenster hält. Fällt der Hauptprozess aus, sieht das Publikum das Notbild statt des Desktops. wgpu kann keine Texturen zwischen Prozessen teilen; der Fallback zeigt deshalb ein vorbereitetes Bild und reicht keine Frames durch.
- **Device Lost:** Device und Ressourcen werden neu angelegt, Pipelines kommen aus dem Pipeline-Cache, der Zustand aus dem letzten lokalen Snapshot plus Journal. Der verursachende Kernel wird gesperrt und mit ID gemeldet.
- **Späte GPU-Fehler** (Validierung, NaN-Guard) führen zum Rollback auf den letzten committeten GPU-Zustand (Abschnitt 6 E).

### Backends und Fähigkeitsmatrix

Vulkan ist das Hauptbackend (Windows, Linux), Metal das zweite (macOS), WebGPU dient nur dem Editor im Browser. Jede Venue hat ein Fähigkeitsprofil; `check` prüft Patches dagegen, und der Patch wählt Ausweichpfade über `(capability …)`.

| Fähigkeit | Stand in wgpu 30 | Ausweichpfad |
| --- | --- | --- |
| Raytracing-Pipelines | nicht nutzbar | keine, nicht im Plan |
| Ray Queries | experimentell | Capability `:ray-query`; ohne Capability BVH-Traversal im Compute-Shader auf jedem Backend, gleiche Schnittstelle; der Compiler wählt |
| Mesh Shader | experimentell | Capability `:mesh-shader`; sonst `compute-geometry` plus Indirect Draw |
| `multi_draw_indirect_count` | nicht auf Metal | feste Obergrenze pro Draw-Liste, leere Draws verworfen |
| Buffer-Binding-Arrays | nicht auf DX12 | Slabs mit Offsets |
| Bindless-Texturen | Capability | `texture_2d_array`-Pools pro Größen- und Formatklasse |
| Pipeline-Cache | nur Vulkan | Treiber-Cache plus Vorwärmen beim Laden |
| asynchrone Pipeline-Erzeugung | keine API | Erzeugung auf Worker-Threads |
| Textur-Export zwischen Prozessen | keiner | Notbild im Fallback-Prozess; Spout/NDI über eigenen Pfad unterhalb von wgpu (Spike) |

## 4 Compiler-Pipeline

Das Patch-Modell im Speicher ist die Wahrheit; der Text ist seine kanonische Projektion („gofmt für Graphen“). Die Pipeline läuft inkrementell über salsa: Parser → Modell → Typcheck → Rate-Analyse → IR und Optimierer → CPU-Schedule und WESL-Module.

### Parser, IDs und Printer

- Lexer mit logos, fehlertoleranter CST im rowan-Stil. Der CST dient nur dem Einlesen und hält die Engine beim Tippen am Laufen.
- IDs stehen mit 6 Zeichen in der Datei, `(mul #m4q9xk :factor 2.0)`, und werden im Editor als kürzestes eindeutiges Präfix angezeigt. Zufällig, damit Branches in git nicht kollidieren. Ein Node ohne ID ist neu; bei doppelter ID behält das erste Vorkommen sie.
- Let-Namen sind Labels, keine IDs; MCP akzeptiert beide als Adresse. Links werden über `(Ziel-ID, Pin)` adressiert, Pins über ihren Namen.
- Die Textreihenfolge bestimmt die Ausführungsreihenfolge der Effekte. Der Graph-Editor zeigt sie als Effekt-Schiene und kann sie umstellen; das Layout hat darauf keinen Einfluss.
- Invarianten (Property-Tests): `parse(print(m)) == m` und `print(parse(t)) == fmt(t)`. Die Top-Level-Reihenfolge bleibt stabil, neue Einträge kommen ans Ende; das hält Prompt-Prefixe cachebar.

| Struktur | Ausgabe des Printers |
| --- | --- |
| Kette über den primären Input | `\|>`-Pipe, ein Node pro Zeile |
| Fan-Out | `let`; fehlendes Label wird sprechend vergeben (`wave-sin`) |
| einmal genutzter Teilausdruck an Neben-Pin | inline verschachtelt |
| vom Nutzer vergebenes Label | bleibt `let` |
| Kommentar | hängt am folgenden Node bzw. `let` |
| `frame` | bleibt als Gliederung erhalten |

### Delta-Format

```lisp
(edit :base 41
  (set-pin  #m4q9xk :factor 3.0)
  (add-node (lfo :shape :triangle :freq 0.25) :as tri)
  (connect  tri -> #r2x7pa :out-max)
  (label    #s8n3vd "carrier")
  (remove   #n5p0qe))
```

Operationen: `add-node`, `remove`, `set-pin`, `connect`, `disconnect`, `label`, `comment`, `move`, `replace-text` (ganzer `let`- oder `def`-Block als Text, Abgleich über enthaltene IDs).

1. Gegen die Strukturrevision `:base` prüfen; veraltet → umbauen, wenn alle Ziel-IDs existieren, sonst ablehnen mit aktuellem Stand.
2. Auf eine Kopie anwenden und typprüfen; bei Fehlern nichts übernehmen, Diagnosen mit IDs zurückgeben. `:dry-run` prüft nur.
3. Atomar ins Journal schreiben, Inverse auf den Undo-Stack.
4. Hot-Reload, Printer (Datei), Editor und Replikation lesen denselben Eintrag aus dem Journal.

Änderungen von außen (Datei-Watcher, Texteditor) werden über die IDs zu einem Delta abgeglichen und laufen durch dieselbe Pipeline. Fehlende IDs schreibt die Engine per „Format on Save“ zurück, sobald die Datei kurz unverändert ist.

### Typcheck

- Vorwärtsinferenz entlang der Drähte: Der Typ eines Ausgangs folgt aus den Typen seiner Eingänge. Hindley-Milner mit Generalisierung nur an `defop`-Grenzen; `let` bleibt monomorph.
- Interfaces mit mehreren Parametern nur für eingebaute Operatoren; `Out` ist durch die Eingänge bestimmt.
- Literale passen sich dem Zieltyp an, sonst Default auf `Float` bzw. `Int`. Lifting erst, wenn die Eingangstypen feststehen; `(List v)` steht für die ganze Liste.
- Feldzugriff über `HasField`, keine weiteren Row-Typen. Exhaustiveness für `match` nach dem Unifizieren.
- GPU-Domäne: `Wgsl` für alle Typen in GPU-Bodies; Rekursion nur auf der CPU und begrenzt, `loop` nur mit `:max`.
- Capabilities der Nodes werden gegen das Fähigkeitsprofil der Venue geprüft.
- Rate-Analyse als eigener Pass: Const < OnChange < PerFrame < PerElement/PerPixel, jeder Teilausdruck bekommt das Maximum seiner Inputs. Daraus folgen Stamp-Verhalten, Hoisting und Lints wie „teure Mesh-Operation läuft pro Frame, weil `clock` hineinfließt“.

| salsa-Query | Ergebnis |
| --- | --- |
| `parse(file)` | Modell |
| `signature(def)` | Schema, Early Cutoff bei gleicher Signatur |
| `check(def)` | typisierter Body |
| `instantiate(def, tys)` | monomorphe Instanz |
| `schedule(island)` | Schedule und Slot-Layout |

Ein Edit in einem `defop` mit gleicher Signatur prüft nur diesen Body; `set-pin` gleichen Typs umgeht den Typcheck vollständig. Zielwerte (Annahme, in S2 und S4 zu messen): wenige Millisekunden für typische Edits, Mikrosekunden für Pin-Werte.

### Diagnosen

Jede Diagnose hat ID, Code, Meldung, Ursachenkette, Kandidaten und Fixes als Delta-Operationen, als Text und als JSON:

```json
{ "id": "#s3k8wm", "code": "missing-instance",
  "message": "Mesh implementiert kein Lerp",
  "chain": ["Smooth (T = Mesh)", "(lerp current target …) in Smooth/update"],
  "candidates": ["Float", "Vec2", "Vec3", "Vec4", "Color", "Quat"],
  "fixes": [{"op": "replace-node", "with": "mesh-blend"}] }
```

### Optimierer

Eine IR mit Hash-Consing, in der jeder Node Rate und Domäne trägt, plus eine kleine Menge deklarativer Rewrite-Regeln, die beim Einfügen greifen (ægraph-Ansatz in leichter Form, ohne Saturierung). Standard ist IEEE-sicher (`x * 1 → x`, `x / 2ⁿ`); `:fast-math` pro Patch oder Fragment erlaubt `x * 0 → 0`, Reassociation und Co., nie in `:exact`-Islands. Skalare Algebra auf der GPU überlässt er dem Treiber-Compiler.

Hebel nach Wirkung:

1. Fusion punktweiser Ketten auf der GPU (Bandbreite).
2. Uniform-Hoisting: Teilausdrücke mit Rate ≤ PerFrame wandern aus dem Kernel auf die CPU.
3. Chunked Execution für Listen-Ketten auf der CPU.
4. GVN über Hash-Consing gegen Copy-Paste-Duplikate.
5. Constant Folding und Peephole-Regeln beim Backen.

| Zugriffsmuster | Beispiele | Fusion |
| --- | --- | --- |
| pointwise | Farbe, Mathe, Masken, Ray Query pro Pixel, State pro Element | frei |
| gather | Blur, Distortion, Convolution | Produzent neu berechnen oder speichern (Kostenregel) |
| filtered-sample | `textureSample` mit Filterung, Mipmaps | Grenze |
| reduction | Summe, Min/Max, Histogramm | Grenze |
| scatter | Splatting, Atomics | Grenze |
| compaction | `filter`, Culling | Produzenten ins Prädikat, danach Grenze |
| Auflösungs-/Formatwechsel | Down-, Upsample | Grenze, außer rein punktweise |
| Rasterisierung | `draw`, `mesh-draw` | Grenze; Nachbearbeitung im Fragment-Shader nur ohne Blending |

- Fusion gierig von den Senken rückwärts, unter Beachtung von Iterationsdomäne, Binding-Limits und (live) Gruppengröße. Jede Grenze trägt einen Grund-Code (`filtered-sample`, `reduction`, `binding-limit`, `fan-out-expensive`, `live-size-cap`), sichtbar im Editor und in `check --plan`.
- Neu berechnen, wenn `Kosten(Produzent) × (Taps − 1)` kleiner ist als Schreiben + Lesen + Pass-Overhead. Kosten aus der Registry bzw. der naga-IR, nie aus Live-Werten, sondern aus deklarierten Maxima (`#[pin(max)]`). Live mit Hysterese (Kippen erst ab etwa Faktor 1,5), beim Backen optional Autotuning. Hints `^materialize` und `^inline`.
- Chunked Execution: Listen-Ketten laufen in Blöcken fester Größe (etwa 1024), Zwischenwerte bleiben im L1; ab etwa 16.000 Elementen parallel mit rayon. Reduktionen über einen festen Baum, damit das Ergebnis bitgleich ist.
- Debug: `observer`-Nodes sind nur Roots, wenn ihre Ansicht sichtbar ist; `bypass` reicht den primären Input durch; Memo-Cache für schwere reine Nodes.

|  | Live | Bake |
| --- | --- | --- |
| Fusionsgruppen | begrenzt, stabile Grenzen | maximal, neu optimiert |
| Enum-Varianten | Uber-Kernel, Verzweigung per Uniform | spezialisiert pro genutzter Variante |
| Literale | Uniforms | Konstanten |
| Inspektion | Debug-Ausgang | entfernt |

## 5 Interpreter, Wertemodell und Journal

### DAG-Interpreter

Der Engine-Thread wertet jede Island pro Tick aus.

- Schedule: einmal pro Strukturrevision topologisch sortiert; nur Steps, die von Senken, Effekten oder aktiven Inspektoren erreichbar sind.
- Slots tragen Wert, Change Stamp und Status (`Ok`, `Error`, `Pending`).
- Ein Step läuft, wenn seine Rate `PerFrame` ist oder ein Input-Stamp neuer ist als seine letzte Auswertung. Liefert er den alten Wert, bleibt der Stamp (Early Cutoff).
- `frame-delay` wird in Source (liest t−1) und Commit (schreibt t) zerlegt; der Graph bleibt azyklisch.
- Jeder Kernel läuft in `catch_unwind`; ein Fehler markiert Downstream, der Rest läuft weiter (`:on-error :keep` hält den letzten Wert).
- Kernel-Instanzen hängen an `(NodeId, Signatur)` und überleben Recompiles; bei Typänderung `migrate()` oder Reset.
- Eingaben kommen über Ports aus dem Journal und werden zu Tick-Beginn gelesen; Ausgabe-Threads lesen Stift und Controller zusätzlich per Late Latching. Langsame Nodes blockieren nie, sie liefern den letzten Wert plus `Pending`.

### Wertemodell

Werte liegen typlos in einer Arena; der Typcheck garantiert beim Bauen des Schedules, welcher Typ in welchem Slot steht. Ein `enum Value` gibt es nur an den Rändern (MCP, Editor, Journal, Protokoll).

| Kind | Beispiele | Speicher | Kopie |
| --- | --- | --- | --- |
| Pod | `Float`, `Int`, `Bool`, `Vec2/3/4`, `Quat`, `Mat4`, `Color` | Byte-Arena, 16-Byte-aligned | memcpy |
| Shared | `Mesh`, `String`, `List`, `Curve` | `Arc<…>` | Refcount, Copy-on-Write |
| Gpu | `Texture`, `GpuBuffer`, `GpuList`, `GpuValue`, `Blas`, `Tlas` | Handle in Pool bzw. Slab | Handle |
| Media | `(MediaRef T)` für Video, Bilder, Kamera | Verweis auf Medienquelle | Handle, nur an Render-Ops |
| Event | MIDI-Note, Bang, OSC | 0…n Vorkommen pro Tick | am Tick-Ende geleert |

```rust
pub trait PinType: Send + Sync + 'static {
    const NAME: &'static str;      // Name im Patch, in der Registry, für das LLM
    const KIND: Kind;              // Pod | Shared | Gpu | Media | Event
    fn wgsl() -> Option<&'static str> { None }   // None = nicht GPU-fähig
    fn default_value() -> Self;
    fn schema() -> Schema;         // Felder für Inspector, Editor-Widgets, MCP
    // Serialisierung über serde/postcard für Journal und Protokoll
}
```

Ein Derive-Makro erzeugt die Implementierung; Pakete registrieren eigene Typen, etwa PGA-Motoren mit WGSL-Struct.

- Fehler und `Pending` sind Status des Slots, nicht Teil des Typs.
- Kernels bekommen ihr vorheriges Output zurück und schreiben per `Arc::make_mut`: In-Place-Reuse, kopiert wird nur bei Fan-Out.
- Zeit ist ganzzahlig mit 254.016.000.000 Ticks pro Sekunde (Format von `craft-time`): absolut als `ShowTime(i128)`, Dauern und relative Zeiten als `i64`. Tick k einer Island mit f Hz liegt bei ⌊k · 254.016.000.000 / f⌋; Raten, die nicht aufgehen, bleiben so über die Zeit exakt. Erst `phase`, `lfo` oder der Upload in Uniforms reduzieren auf `f32`.
- Readback ist ein expliziter Node; er liefert Wert, Quell-Frame und Alter. In replizierten Islands nur mit festem Versatz, `(readback x :offset k)`.

### Werte und Struktur

- Struktur (Nodes, Links, Labels, Regions, Definitionen) geht in Typcheck und Schedule. Werte (Literale an Pins) sind Laufzeitdaten.
- Jedes Literal hat einen Konstanten-Slot, auf der GPU einen Eintrag im Uniform-Block. Ein `set-pin` gleichen Typs schreibt ins Journal und dann nur den Slot.
- Literale sind live; gebacken wird beim Export oder per `:const`. `#[pin(structural)]` markiert Pins, deren Wert Typen oder Code beeinflusst; ihre Änderung löst einen Recompile aus.
- Zwei Revisionszähler: Strukturrevision (Basis für Deltas) und Wertrevision.
- Ein Slider-Drag ergibt einen Undo-Schritt; die Datei wird verzögert geschrieben (etwa 0,5 s).

### Journal

- Jede zustandswirksame Änderung ist ein Eintrag: Deltas, Werte, Bedien-Events, Revisionen, Ready-Meldungen, Ergebnisse externer Quellen. Das Format ist dasselbe wie das Tick-Log der Replikation (Abschnitt 9).
- Die Patch-Datei ist eine Ansicht des Journals, geschrieben vom Printer.
- Einzige Ausnahme ist die Ausgangsstufe (Master, Blackout, Freeze, Standbild): Sie wirkt sofort und lokal, damit sie auch bei hängender Engine greift.
- Replay: Startsnapshot plus Journal ergibt dieselbe Session, bitgleich für `:exact`-Islands, visuell gleich für `:visual`.
- Lokale Snapshots in festen Abständen; sie dienen Device-Lost-Recovery, Seek und Replay.
- Ein Format: binär in postcard, segmentiert, optional komprimiert. Journale sind Aufzeichnungen, keine Quelle: eine Datei pro Session in `sessions/`, mit Commit-Hash und Venue, über LFS versioniert, nie gemergt.
- Lesbar über `journal show` und einen git-`textconv`-Filter, als kanonischer Lisp-Text in der Syntax der Deltas, etwa `(at 12/5 (set-pin #m4q9xk :factor 3.0))`. Probennotizen sind eigene Einträge mit Tick-Bezug.

## 6 GPU-Pfad

Der GPU-Teil einer Island nimmt keine wgpu-Kommandos auf, sondern erzeugt pro Frame einen `GpuFrame` als Daten. Ein Executor, der nur wgpu kennt, führt ihn aus. Die Ausrichtung ist GPU-getrieben: Die GPU bestimmt Anzahlen, die CPU orchestriert.

### A Integration

```rust
struct GpuFrame {
    passes:    Vec<Pass>,         // Compute / Render / Copy in Ausführungsreihenfolge
    uniforms:  Vec<u8>,           // ein Uniform-Block pro Frame
    uploads:   Vec<Upload>,
    readbacks: Vec<ReadbackReq>,
}
```

- Der Engine-Thread baut den `GpuFrame`, der Executor submittet, die Ausgabe-Threads präsentieren ihre Fenster mit eigenem Takt.
- Die Struktur des `GpuFrame` ändert sich nur mit der Strukturrevision. Bind Groups, Pipelines und Pass-Reihenfolge werden gecacht, Render-Passes als Render Bundles aufgenommen.
- Zeiten pro Pass über wgpu-profiler (Timestamp Queries), zugeordnet zur erzeugenden Node-ID.
- Experimentelle Features (Ray Query, Mesh Shader, Multi-Draw-Indirect) werden beim Anlegen des Device nach dem Fähigkeitsprofil angefordert.

### GPU-Typen

| Typ | Bedeutung |
| --- | --- |
| `GpuList` | Buffer + Kapazität (CPU) + Count (GPU, atomic). `for-each` darüber wird Indirect Dispatch, Draws werden `draw_indirect` |
| `GpuValue` | Wert nur auf der GPU, etwa `(length list)`; auf die CPU nur per `readback` |
| `Blas`, `Tlas` | Beschleunigungsstrukturen; BLAS mit Rate OnChange, TLAS pro Frame |
| `Hit` | Ergebnis von `ray-query`: Abstand, Normale, Baryzentrische, Instanz |
| `GpuMesh` | per Compute erzeugte Geometrie in Buffern, raytracebar |
| `TextureRef`, `BufferRef` | Index-Verweise für Auswahl pro Element (Abschnitt D) |

- Kompaktierung ist standardmäßig stabil (Prefix-Sum), `:fast` nutzt atomares Append. Überlauf einer `GpuList` wird abgeschnitten und per Readback gemeldet; optional wächst die Liste im nächsten Frame.
- Raytracing läuft über `ray-query` mit zwei Implementierungen und demselben `Hit`: Inline-Ray-Queries, wenn das Gerät die Capability hat, sonst BVH-Traversal im Compute-Shader auf jedem Backend (Port aus SolidCraft). Der Compiler wählt nach dem Fähigkeitsprofil, `check` meldet den Pfad.
- BLAS für Geometrie mit Rate Const oder OnChange entsteht auf der CPU per binned SAH, der TLAS jeden Frame auf der CPU über die Instanzen, bewegte Instanzen per Refit. Geometrie, die jeden Frame per `compute-geometry` entsteht, ist bis zu einem BVH-Bau auf der GPU nur im Hardware-Pfad strahlverfolgbar; sonst meldet `check` einen Fehler.
- Software-Traversal ist mehrfach langsamer als Hardware-Raytracing und reicht für moderate Strahlmengen: Schatten und Ambient Occlusion in reduzierter Auflösung, Picking, Sichtbarkeit von Projektoren auf Flächen.
- Mesh Shader als Region `mesh-draw` mit `:task` und `:mesh`; ihre Geometrie ist transient und nicht raytracebar. Raytracebare Geometrie entsteht per `compute-geometry` als `GpuMesh`.

### B Codegen und Module

- Der Codegen erzeugt WESL-Module als Text; wesl-rs (0.6) linkt zur Laufzeit, naga validiert. Genutzt werden Imports, bedingte Kompilierung und Pakete; die Version ist gepinnt.
- Ein Router verteilt Imports: `patch` (aus `defop`/`defrecord`/`defenum`), `slot` (pro Instanz generiert), Pakete (etwa Lygia, automatisch importiert), Dateien.
- Capabilities werden zu WESL-Features (`@if(ray_query)`).
- Records werden zu Structs (Layout über encase), Enums zu Structs mit Tag, Generics monomorph mit gemangelten Namen, Live-Literale zu Uniform-Feldern. Strukturelle Pins werden zu `override`; da `override` in wgpu ohnehin neu kompiliert, gelten sie als strukturell.
- Bindings: Group 0 = Uniform-Block des Frames mit Dynamic Offsets, Group 1 = Ressourcen des Passes.
- Lesbarkeit: Kommentare mit IDs, Variablennamen aus Labels, Source Map von WESL für Fehler mit Node-ID. Mensch und LLM sehen den Code vor dem Linken (`shader://…`).
- Import in den DAG: Funktionen, Structs, Kernel, `const` und `override` aus WESL/WGSL werden zu Nodes; Reinheit, Zugriffsmuster und Kosten kommen aus der naga-IR, Doc-Kommentare liefern `@pin`, `@access`, `@overload`, `@dispatch`.
- Slots: Ein handgeschriebener Kernel importiert `slot::…`; der Patch füllt die Slots mit `fn`-Delegates.
- Kein binäres Linken. Tempo kommt aus Caches (L1 WESL→WGSL, L2 naga-Modul, L4 Pipeline-Cache auf Vulkan bzw. Treiber-Caches), Pipeline-Erzeugung auf Worker-Threads, kleinen Live-Gruppen und Uber-Kerneln.

### C Inspektion

Inspektion eines fusionierten Drahts fügt dem Kernel einen Debug-Ausgang hinzu (`rgba32f` bzw. kleiner Buffer für Listen) und kompiliert nur diese Gruppe neu. Anzeige für Menschen per MSDF-Text auf der GPU (Vorschau, Pixel-Peeper, Listentabelle, HUD auf der Projektion; Glyphen über fdsm), für das LLM als Statistik per Reduktion und Readback.

### D Ressourcen

- Persistente Ressourcen hängen an der Node-Instanz, transiente kommen aus einem Pool mit Lebenszeitanalyse: gleiche Beschreibung, keine Überlappung = dieselbe Textur.
- Größen standardmäßig relativ zur Ausgabe (`(rel 0.5)`); ein Auflösungswechsel baut Ressourcen neu, kompiliert aber nichts.
- Auswahl pro Element über `TextureRef`/`BufferRef`: `texture_2d_array`-Pools pro Größen- und Formatklasse, Atlanten für kleine Elemente, Slabs pro Lebenszeitklasse für Buffer. Echtes Bindless nur als Capability.
- Verlauf: in place bei punktweisem Zugriff, Ping-Pong bei `gather`, Ringpuffer (`history :depth n`) als `texture_2d_array` mit Index im Uniform-Block.
- Verläufe überleben Hot-Reload, Einfrieren hält sie an, bei Auflösungswechsel werden Texturen skaliert. Feedback-Nodes rechnen pro Sekunde (`:decay-per-second`).
- Upload über `queue.write_*`, nur bei geändertem Stamp, bei großen Listen nur geänderte Blöcke.
- Readback nie blockierend, Ring aus Staging-Buffern, Ergebnis mit Frame und Alter.
- VRAM-Anzeige pro Node und Budget pro Zielsystem.

### E Hot-Swap und GPU-Zustand

- Eine kompilierte Revision (Plan, Pipelines, Ressourcen) wird atomar an einer Frame-Grenze aktiv, erst wenn alles fertig ist. Bleibt die Schnittstelle einer Fusionsgruppe gleich, wird sie einzeln getauscht.
- Layoutänderungen an Records migrieren State-Buffer per generiertem Kernel über Feldnamen.
- GPU-Zustand ist doppelt gepuffert. `:nan-guard` prüft beim Commit des Zustands; meldet die GPU einen Fehler später, wird auf den letzten committeten Zustand zurückgerollt.
- Die letzte gute Revision läuft weiter; Fehler kommen mit ID bzw. Zeile.
- Kompilierjobs tragen eine Generationsnummer; veraltete werden verworfen, der sichtbare Patch hat Vorrang.
- Pipeline-Manifest pro Patch: Vorwärmen beim Laden, Vorladen der nächsten Szene; `check --show` garantiert keinen Compile während der Show.
- Optional `:swap (fade 0.5)` blendet Revisionen über; Standard ist der harte Schnitt.

## 7 Engines für den Live-Betrieb

Die Live-Konzepte der Sprache laufen vollständig in der Island und auf der Werte-Ebene; nichts davon löst einen Compile aus. Bedien-Events kommen über das Journal.

### Arbitration

- Pro Control eine Regel, ausgewertet pro Tick: Unter den absoluten Beiträgen gewinnt die höchste Priorität, bei Gleichstand entscheidet die Kombination des Controls (`:ltp` nach Aktivierung). Relative Beiträge mit gleicher oder höherer Priorität addieren sich darauf. Am Ende filtern `:limit` und `:slew`.
- Benannte Prioritäten der Bibliothek: `:base` 0, Playbacks 1–899 (Standard 100), `:live` 900, `:park` 950, `:override` 1000. Panic ist ein Override auf Schwarz.
- Release-Morphs sind Processes; `why` zeigt die nach Priorität sortierte Liste mit dem Gewinner.
- Für große Populationen läuft die Arbitration als Compute-Pass auf der GPU: Maximum über die Priorität, dann eine Summe.

### Eingebaute Engines

Sechs Formen der Sprache liegen auf drei Kernen. Alle sind Daten, keine Expander: Ihr Inhalt liegt in Werte-Slots, ein Edit ist eine Wertänderung im Journal, kein Strukturdelta. Journal, Replikation, Seek, Morph und `why` werden pro Kern einmal gebaut; jede Form hat ihren eigenen Spezial-Editor (Abschnitt 11). Die Kerne bleiben konkret: drei feste Datenmodelle, keine Schnittstelle für weitere Engines.

| Kern | Datenmodell | Formen |
| --- | --- | --- |
| Wertesätze | benannte Sätze von Control-Werten, Morph zwischen ihnen | `presets` |
| Zustandsgraph | Zustände mit einem Wertesatz als Inhalt, Übergänge mit Auslöser, Bedingung und Fade; hierarchisch mit `(all …)`, `(sequence …)`, `(random …)` | `cues` (linear, GO als Übergang, Tracking als Änderung zum Vorgänger), `state-machine` |
| Zeitachse | Spuren mit Keys und Intervallen, Auswertung bei Zeit t, Events an Grenzen | `timeline` (Show-Zeit, Timecode, Kurven), `schedule` (Kalenderzeit, Intervall-Generatoren, Zeitzone, Sommerzeit) |
| eigener Baustein | Tabelle Eingang → Ziel mit Transformation und Learn | `bindings` (Beiträge auf `:live`, Controller über `defdesk`) |

Der Kern Zeitachse nutzt die Keyframe-Regeln aus `effectcraft-keyframe` und die Schnittlogik aus `filmcraft-edit` (beide vendort) sowie die Tempo- und Meter-Map aus `craft-time` (eingebunden).

Live-Eingaben werden an der Quelle zu Kurven reduziert (`fit-curve`); dadurch bleibt der Datenstrom klein und jede Eingabe ist blendbar, auch gegen eine aufgezeichnete Show.

### Weitere Bausteine

| Baustein | Umsetzung |
| --- | --- |
| Kurven | `Curve T` als Wert; Auswertung auf CPU oder GPU, in Render-Islands exakt zum eigenen Frame |
| Fork | Kopie des Island-Zustands bei Tick N, eigener Log-Zweig, Effekte nach außen gesperrt; lokale Vorschau mit reduzierter Qualität; `apply` spielt die Deltas live ein |
| Bus und `xfade` | beide Quellen laufen während des Übergangs; ein reiner Werte-Unterschied wird zum Morph |
| Warm-up | Manager pro Prozess: Pipeline-Prewarm, Video-Preroll, Uploads, `:prewarm` von Simulationen; Priorität nach Nähe (nächster Cue, Preview, Lookahead), LRU-Freigabe |
| Move in Black | Sichtbarkeitsanalyse aus Graph und Stage-Modell; umgestellt werden nur unsichtbare Werte |
| Tally | aus Bus-Routing und Sichtbarkeit; steuert das Render-Budget (`:on-tally`), nie die Simulation replizierter Welten |
| `compose` | Ebenen in Textreihenfolge, Gruppen als `(stack …)`; pixelweise Mischschritte werden zu einem Kernel fusioniert; linear in `rgba16f`, Ausgangstransformation pro Ausgang |
| Ausgangsstufe | pro Ausgang Master, Blackout, Freeze und Standbild; lokal und sofort, außerhalb des Journals; Panic als Override der Bibliothek |

**Modi** (`:develop`, `:rehearsal`, `:show`, `:installation`) setzt der Server durch: Rechte, Sperren (Kalibrierung, Stage) und Preflight. Im Show-Modus landen Strukturedits auf dem Live-Branch; Hot-Swap und letzte gute Revision wie in Abschnitt 6 E.

## 8 Eingabe, Geräte und Medien

Geräte sind Device-Actors; kontinuierliche Eingänge werden an der Quelle gefiltert und zu Kurven reduziert; Medien laufen über Pipelines mit Back-Pressure. Netzwerk-Eingänge sind aus, solange die Venue sie nicht deklariert.

### Stiftschicht für Projection Painting

- Eigene Eingabeschicht, weil winit Druck und Neigung erst in 0.31-beta kennt: Windows Ink (`WM_POINTER` mit Pointer-History) und WinTab, Zeitstempel vom Betriebssystem, Druck, Neigung, Rotation. Ziel ist das große Huion-Stiftdisplay.
- Der Device-Actor filtert (`one-euro`) und reduziert mit `fit-curve` (Commit und Tail) zu Kurven, bevor etwas verteilt wird.
- Auf Julias Display rendert eine `:local-predicted` Overlay-Island den Strich sofort aus der Pointer-History. Die Welt-Island bekommt die committeten Kurven über das Journal und rendert den fertigen Strich auf ihrem Desktop; das Overlay wird dabei abgelöst.
- Gemalt wird meist auf dem Monitor. Für Platzierungen auf der Wand zeigt ein Previz-Overlay die Wand auf dem Stiftdisplay.
- Die Leinwand ist eine Funktion der Striche: Replay und Bake (`:faithful` oder `:enhanced`) rechnen sie aus dem Journal nach.

### Weitere Eingaben, Geräte und Medien

| Bereich | Umsetzung |
| --- | --- |
| Controller | MIDI (14 Bit, MCU/HUI für Motorfader), OSC, Gamepad, Stream Deck; Feedback mit begrenzter Rate; Abbild über `defdesk` |
| Clocks | MIDI Clock, Tap, LTC/MTC über timecode-tools; Ableton Link als separater Prozess |
| Video | HAP als Show-Standard mit eigenem Decoder (Snappy entpacken, BC-Textur hochladen); Import konvertiert nach HAP; gpu-video optional für H.264-Eingänge |
| NDI | grafton-ndi (NDI 6) für Ein- und Ausgänge, CPU-Pfad mit Upload |
| Kamera und Streams | `defstream` mit Pipeline-Stages; im MVP eine Kamera |
| Audio | cpal; Audio-Islands mit `(block n)`; Analyse (FFT, Onset, Beat) als `defsignal` |
| Tracking, IMU, Mocap | Device-Actors mit Filter und `fit-curve`, Sequenznummern |
| Licht | DMX über Art-Net und sACN; GDTF-Profile; MVR-Import |
| Gerätesteuerung | PJLink, Wake-on-LAN, Shutdown, schaltbare Netzteile, Video-Matrix als Device-Actors der Bibliothek |
| Assets | glTF (gltf), KTX2, meshopt; Farbe über lcms2, OCIO als Option |
| ML-Inferenz | später: ONNX als Pipeline-Stage bzw. GPU-Op, Ergebnisse als GPU-Buffer |

Die Pipeline-Schicht (Stages, Formate, Back-Pressure) fehlt im Rust-Ökosystem und wird selbst gebaut, nach dem Vorbild von Membrane.

## 9 Verteilung

Die Engine ist protokoll-first: Editor, LLM, REPL, CLI, Showbook, Bedien-UIs und Viewer sind Clients desselben Session-Protokolls. Im MVP läuft alles auf einem Rechner; dieser Abschnitt beschreibt den Cluster, der danach kommt. Semantik und Zustellregeln stehen in [Sprachspezifikation v0.2](spec-v0.2.md).

**Rollen:** `server` (versiegelt Ticks, führt Actors aus, Session-Drehscheibe), `viewer` (rendert Ausgänge), `desktop` (rendert und editiert), `editor` (UI ohne Welt), `input` (Sensoren, Tablets), `customer` (Browser-UI). Ein Rechner kann mehrere Rollen tragen.

### Transport

- Ein Nachrichtenprotokoll in postcard mit versioniertem Handshake.
- QUIC über quinn; WebTransport auf demselben Endpoint für Browser, WebSocket als Fallback. Zuverlässige Streams für Deltas, Log und Events, Datagramme für Werte mit „neuester gewinnt“.
- Discovery im LAN über mdns-sd, gemeinsame Uhr NTP-artig über QUIC (ntpd-rs als Referenz), WAN nur über VPN.

### Log-Replikation

- Pro replizierter Island ein Log. Jeder Viewer rechnet die Island selbst (Replicated State Machine); der Server ordnet und versiegelt Ticks.
- Zustellung: Jede Nachricht erreicht den ersten Tick des Empfängers, dessen Show-Zeit nach der Sendezeit liegt. Nachrichten von anderen Rechnern, Actors und Geräten laufen über den Server in einen versiegelten Tick. Die Sendezeit bleibt Datenfeld (`:at`).
- Ordnung im Tick: zuerst Nachrichten über den Server nach Server-Sequenz, dann Nachrichten anderer Islands nach Island-ID des Senders und Sendereihenfolge. Zwischen zwei Islands liegt mindestens ein Empfänger-Tick; Schleifen ohne Verzögerung gibt es nicht.
- Versiegeln mit `:seal-after`, Watermarks und Heartbeats; ein Tick bei Zeit T läuft erst, wenn alle Sender T überschritten haben. Quellen senden mit Sequenznummern und wiederholen unbestätigte Nachrichten.

| Determinismusklasse | Bedeutung |
| --- | --- |
| `:exact` | bitgleich, nur auf der CPU mit eigener libm: Cues, Arbitration, Kurven, Striche |
| `:visual` | GPU-Float, visuell gleich; Neuverankerung mit `:reanchor` |
| `:authoritative` | ein Knoten simuliert, der Zustand wird gestreamt |

- Abweichungen entstehen nur in GPU-Zustand mit Rückkopplung (Simulationen, Feedback-Texturen). Reine Render-Funktionen aus `:exact`-Daten, etwa die Leinwand aus den Strichen, sehen überall gleich aus. Für eine Simulation an einer Soft-Edge-Naht: Neuverankerung an Cues, `:authoritative` oder beide Ausgänge an einer GPU.
- Regeln für `:exact`: keine Iteration über HashMaps, gepinnte libm, kanonisches NaN, keine `:fast-math`, feste Reduktionsbäume. `check` meldet `:exact` an GPU-Zustand als Fehler. Die CI vergleicht Hashes auf x86, ARM und WASM (S8).
- Hygiene: `:local-variance` für bewusst lokale Werte, `(ready :asset X :at-tick N)` statt Ladezeit-Abhängigkeit, `(readback x :offset k)` mit festem Versatz.
- `:verify` vergleicht Zustands-Hashes; die Minderheit heilt sich aus dem Zustand der Mehrheit.

### Revisionen, Seek und Budget

- Revisionen sind Log-Einträge mit Artefakten per Hash, ausgerollt in zwei Phasen gegen das Fähigkeitsprofil der Venue. Die lokale Vorschau läuft sofort in einem Fork; `:ready-timeout` begrenzt das Warten.
- Konsistente Snapshots über alle Islands mit `(snapshot :at T)`. Late Join und Seek nutzen denselben Mechanismus, pro Island `:on-seek :continue | :reset | :resimulate`. Nachrechnen läuft im Hintergrund-Fork schneller als Echtzeit, danach Crossfade.
- Budget: `:max-catchup` begrenzt das Aufholen; `:on-overload :follow-anchors` springt auf Ankerzustände statt zu stottern.

### Sync-Gruppen und Ausgabe

- Jede `sync-group` hat eine Presentation Delay, fest pro Venue und beim Soundcheck kalibriert; auf einer GPU ist sie 0.
- `:performer`-Ausgänge (etwa Julias Display) laufen ohne Delay. Audio wird für eine Live-Band nicht verzögert. Late Latching wie in Abschnitt 3.
- SoftSync über das Netz für Projektoren, auch bei Überlappung. LED-Wände hängen an einer GPU. Hardware-Framelock (`:framelock`) kommt später.

### Redundanz (opt-in, in der Venue)

- Understudy-Viewer `:hot` (rechnet aus dem Log mit) oder `:warm`; Umschalten über Matrix, Netzwerk-Video oder von Hand; Fencing.
- Server-Standby repliziert Log und Actor-Zustand; Viewer stimmen als Zeugen gegen Split-Brain. Das Tick-Log läuft nicht über Raft. Während des Wechsels halten Welt-Islands an, Render-Islands laufen weiter; danach werden leere Ticks nachgeholt.
- Automatisch in Installationen, live manuell mit Bestätigung. Geprüft in deterministischer Simulation (S9).

## 10 Actor-Laufzeit

Eine eigene schlanke Laufzeit auf tokio mit OTP-Semantik; kameo und ractor dienen als Referenz, nicht als Abhängigkeit.

- Supervision-Bäume mit Restart-Strategien (`one-for-one`, `one-for-all`, `rest-for-one`), Links, Monitors, Registry, Prozessgruppen.
- Begrenzte Mailboxen; ein voller Briefkasten ist ein Status, kein Absturz.
- Actors liegen außerhalb der Islands und sprechen mit ihnen nur über Ports. Was ein Actor in eine Island schickt, ist eine externe Nachricht und läuft durch das Journal.
- Device-Actors kapseln Geräte (Tablet, MIDI, DMX, Projektoren) und überleben den Neustart einer Island.
- Verteilte Actors kommen mit dem Cluster über dasselbe Session-Protokoll; die Registry macht den Ort transparent.
- Getestet mit shuttle bzw. loom für Nebenläufigkeit und turmoil bzw. madsim für Netz und Ausfälle.

## 11 Editor, Showbook und git

Der Editor ist ein Client des Session-Protokolls mit drei gleichwertigen Ansichten auf dieselben Daten: Graph, Text und Spezial-Editoren. Im Show-Modus läuft er als eigener Prozess.

### Editor

- **Graph:** eigene Canvas in egui, weil die vorhandenen Node-Editoren keine Regions können; Startpunkt ist ein Port des Node-Editors aus MaterialCraft (Abschnitt 14). Fluss von oben nach unten, Regions wie in VL, `frame` als Rahmen. Die Effekt-Schiene zeigt die Ausführungsreihenfolge mit Ordnungsnummern und stellt sie um; Taktmarken an Drähten zwischen Islands.
- **Layout:** in `.layout.json`, verknüpft über Node-IDs, nie in der Semantik. Handpositionen haben Vorrang; Auto-Layout nur für neue und vom LLM erzeugte Teile, ohne bestehende Nodes zu verschieben.
- **Sichtbar im Graph:** Fusionsgruppen und ihre Grenz-Gründe, Speicherpunkte, Kompilierstatus, Fehler als rote Nodes, Live-Werte an Drähten, Debug-Overlays.
- **Text:** kanonischer Printer, IDs zeigen, blass oder ausgeblendet (konfigurierbar), LSP über tower-lsp-server für externe Editoren.
- **Spezial-Editoren:** Cue-Liste mit Tracking-Tabelle, Zustandsdiagramm, Timeline mit Kurven-Editor und Viewport-Pfaden, Kalender, Preset-Raster, Bindings-Tabelle mit Learn, Controller-Abbild; dazu Inspector, Previz, Multiviewer, Programmer-Liste und Preflight.
- **Zusammenarbeit:** Deltas mit Transaktionen und Undo-Inversen, Presence, Suggestion-Layer und Forks für LLM-Vorschläge.
- **Web:** ein WASM-Build für Editor- und Kunden-UIs folgt nach dem MVP.

**Graph-Canvas.** Startpunkt ist der Node-Editor aus MaterialCraft. Übernommen werden Kamera, Raster, Drahtgeometrie, Treffertests, Auswahl, Kontextmenüs, Suche, Bibliothek, Rahmen, Kommentare, Pins und die egui\_kittest-Tests. Selbst gebaut werden Regions, Effekt-Schiene, Live-Werte, Taktmarken, Fusionsgruppen, Fehleranzeige, Layout-Datei, Auto-Layout und die Anbindung an Deltas und Journal (jede Geste eine Transaktion, ein Drag ein Undo-Schritt).

- Erster Schritt des Ports: die modellfreien Teile gegen normales egui kompilieren, um Abhängigkeiten vom egui-Fork von Storytold zu finden.
- Gezeichnet wird zunächst mit dem egui-Painter. Reicht er bei großen Patches mit vielen Live-Werten nicht, wandern Drähte und Node-Körper in einen wgpu-`PaintCallback`; Text und Widgets bleiben in egui.

**Timeline.** Ein Bedienmodell für alles, nach FilmCraft: Spuren und Clips, animierter Zoom unter dem Cursor, Culling, Snapping, Marker, In/Out. Darin eingebaut werden Eigenschaftszeilen mit Keyframe-Navigator und Value-/Speed-Graph nach EffectCraft sowie Lineal in Bars|Beats, Grid-Modi und Automation-Pässe (Write, Touch, Latch, Trim, Ausdünnen) nach SoundCraft. Selbst gebaut werden:

- Spuren auf beliebige Controls, auch über Selektion und `spread`;
- mehrere gleichzeitig laufende Timelines, jede ein Playback mit eigener Priorität, mit Anzeige der gewinnenden Ebene;
- Chase und Freewheel bei Clock und Timecode, Quantisierung auf Schläge;
- Verknüpfung mit Cues in beide Richtungen, Lookahead- und Warm-up-Marken;
- Live-Aufnahme für beliebige Controls;
- Pfade im Viewport und eine Kalenderansicht für `schedule` auf demselben Kern.

**Docking und UI-Tests.** Kern des Dockings ist `panel-layout` aus SolidCraft (vendort): Panels nach ID mit Zone und Größen, Dock, Floating, eigene Fenster, gespeichertes Layout als Wert. Das Zeichnen in egui schreiben wir selbst. Widgets bekommen über `ui-registry` (vendort) Namen, damit UI-Tests und Agenten sie über den Namen finden statt über Pixel.

### Showbook

Notizbuch nach dem Vorbild von Livebook, verbunden mit der laufenden Session: Zellen für Text, Code bzw. REPL, Live-Ansichten, Controls und LLM; Replay mit Journal-Scrubber. rerun ist die Architekturvorlage für Aufzeichnung, Timeline-Scrubbing und Viewer. Kommt nach dem MVP.

### git

- Dateien: `.patch`, `.layout.json`, `.pipelines`; Assets und Session-Journale (`sessions/*.journal`) über LFS; Venues mit `defvenue` und Kalibrierung. Secrets liegen nie im Repository.
- Diff- und Merge-Treiber auf Graph-Ebene über IDs; blame bis auf Cue- und Preset-Ebene; CI mit Render-Regression gegen Golden Images. Für den Anfang reichen eine tree-sitter-Grammatik und mergiraf als externes Werkzeug.
- Journale werden nie gemergt; ein `textconv`-Filter macht sie für `git diff` als Lisp-Text lesbar.

### Show-Lebenszyklus

1. Entwickeln: Commits an Sicherungspunkten, LLM-Vorschläge als Branches bzw. Forks.
2. Probe: automatische Commits, Probennotizen am Journal.
3. `show freeze`: Tag, signiertes Bundle pro Venue, Prewarm, Preflight.
4. Show: Live-Branch mit automatischen Commits, Rückkehr zur letzten guten Revision.
5. Aufzeichnung: Journal mit Commit-Hash und Venue.
6. Nachlese: Diff gegen den Freeze-Tag, pro Änderung übernehmen oder verwerfen; Replay im Showbook; Bake in höherer Qualität.

## 12 LLM-Schnittstelle

Die Engine ist über einen MCP-Server und eine Headless-CLI steuerbar; ein LLM arbeitet mit denselben IDs, Deltas und Diagnosen wie der Editor.

| Ressource / Tool | Inhalt |
| --- | --- |
| `patch://current` | kanonischer Text mit IDs |
| `selection://current` | aktuelle Auswahl im Editor |
| `nodes://registry?q=&category=` | Node-Registry mit Kategorien und Suche, inkl. abgeleiteter Signaturen |
| `shader://<stage>/<pass>` | generierte WESL-Module vor dem Linken |
| `scene://stats` | Zeiten pro Pass und Fusionsgruppe, VRAM pro Node, Kompilierzeiten, Cache-Treffer |
| `apply_patch_delta` | Delta-Transaktion mit `:base`, optional `:dry-run` |
| `set_pin` | Wert setzen am Typcheck vorbei, über das Journal, sofort sichtbar |
| `inspect_pin` | Statistik eines Drahts: min, max, mean, NaN-/Inf-Anzahl, Bereichsüberschreitung |
| `capture_viewport` | Bild eines Ausgangs, asynchron per Readback |
| `why` | welche Arbitration-Ebene bzw. welcher Pfad einen Wert bestimmt |
| `check`, `check --plan`, `check --show` | Diagnosen, Pass-Plan mit Grenz-Gründen, Show-Readiness |
| Revisionsstatus | `{ active, pending, compiling: [IDs] }` |

- Der Parser ist tolerant, zurück kommt immer die kanonische Form; das LLM passt sich im Kontext daran an.
- IDs machen Zeilen für Suchen-und-Ersetzen eindeutig; Diagnosen enthalten Fixes als direkt anwendbare Delta-Operationen.
- Ein Agent wartet auf die aktive Revision, bevor er `capture_viewport` aufruft.
- Parameter-Optimierung läuft über `set_pin` in Frame-Geschwindigkeit, ohne Recompile.
- `#[pin(structural)]`, `:const` und Capabilities stehen in der Registry, damit das LLM teure von billigen Änderungen unterscheiden kann.
- Inhalte aus Patches, Medien, Netz und Kunden-UIs sind für das LLM immer Daten, nie Anweisungen.

**Produkt-Skills.** Agenten, die die Engine benutzen, bekommen Skills im Format Agent Skills, auf Englisch, im Repository unter `skills/` und in die Engine einkompiliert. Der MCP-Server liefert sie über das Tool `skill_reference` und die Ressourcen `skills://`; seine Anweisungen sagen, wann welcher Skill geladen wird.

| Skill | lädt, wenn der Agent … |
| --- | --- |
| `patching` | einen Patch anlegt oder ändert: IDs, kanonische Form, erst `check` bzw. `:dry-run`, Wert gegen Struktur, Registry, `capture_viewport` erst bei aktiver Revision |
| `show-programming` | Cues, Presets, Timeline, State-Machine, Schedule oder Bindings anlegt: drei Kerne, Tracking, Prioritäten |
| `live-operation` | in Probe oder Show handelt: Show-Modus, Fork und `apply`, Ausgangsstufe; fragt vor GO und vor Änderungen am Live-Branch |
| `debugging` | einem Verhalten nachgeht: `why`, `inspect_pin`, `check --plan`, Replay, minimaler Patch |
| `reporting` | einen Fehler meldet: minimaler Patch, Journal-Ausschnitt, Version, Venue |

Später folgen `venue-setup` und `content`. `xtask skills` prüft, dass jedes genannte Tool, jeder Command und jede Form in der Registry existiert; jeder Skill nennt die Engine-Version, ab der er gilt. Nachts laufen Szenarien aus dem LLM-Korpus mit den Skills.

## 13 Sicherheit und Lizenzen

### Sicherheit

- Pairing mit Schlüsseln, gegenseitige Authentifizierung jeder Verbindung.
- Revisionen, Bundles und Updates sind signiert; ein Viewer führt nur signierte Artefakte aus.
- Netzwerk-Eingänge (OSC, Art-Net, Kunden-UIs) sind aus, solange die Venue sie nicht deklariert.
- Inhalte sind für das LLM immer Daten. Secrets liegen außerhalb von git.
- WAN nur über VPN; WebTransport-Zertifikate mit höchstens zwei Wochen Laufzeit und ECDSA.

### Lizenzen

- Die Engine bleibt vorerst geschlossen; eine spätere Veröffentlichung ist offen.
- Nur permissive Abhängigkeiten (MIT, Apache-2.0, BSD, ISC, Zlib, MPL-2.0). LGPL nur dynamisch gelinkt, GPL nie gelinkt.
- GPL-Werkzeuge laufen als separate Prozesse (Ableton Link über rusty\_link, mergiraf).
- cargo-deny prüft Lizenzen und Advisories in der CI.

Tests, Prüfstufen und Orakel stehen in Abschnitt 16.

## 14 Rust-Bausteine

Für Fundament, Frontend und Medien gibt es tragfähige Crates; alles, was die Engine besonders macht, wird selbst gebaut. Stand der Prüfung: 24.11.2026 (Berichte `rust-landscape.md`, `review-crates-grafik.md`, `review-crates-system.md`).

| Bereich | Baustein | Verwendung |
| --- | --- | --- |
| GPU | wgpu / naga 30.0.2 | Kern; Grenzen in Abschnitt 3 |
| Shader-Module | wesl 0.6.0 (webgpu-tools/wesl-rs), encase | Codegen, Linken, Struct-Layout |
| Fenster und UI | winit, egui | Host, Editor, Bedien-UIs |
| Frontend | logos, rowan, salsa, ena, tower-lsp-server | Parser, Typcheck, LSP |
| Laufzeit | tokio, rayon, spin\_sleep | Actors, Chunked Execution, Frame Pacing |
| Netz | quinn, web-transport, mdns-sd | Session-Protokoll, Browser, Discovery |
| Serialisierung | serde, postcard, ruzstd | Journal, Protokoll |
| Zeit | craft-time, timecode-tools | Tick-Zeit, Tempo-Map, LTC/MTC |
| Medien | eigener HAP-Decoder, grafton-ndi 3.0.0, gpu-video 0.5.0 (optional, nur H.264), cpal | Video, NDI, Audio |
| Grafik-Hilfen | wgpu-profiler, fdsm, meshopt, gltf, ktx2, lcms2, ocio (Reife offen) | Profiling, MSDF, Geometrie, Assets, Farbe |
| Plugins | wasmtime (Component Model) | WASM-Pakete Dritter |
| Tests | proptest, insta, shuttle, loom, turmoil, madsim, cargo-fuzz | Abschnitt 13 |
| Betrieb | tracing, tracing-opentelemetry, sd-notify, velopack, cargo-deny | Telemetrie, Watchdog, Updates, Lizenzen |
| Optional | Bevy (Adapter), Loro (CRDT-Kandidat) | 3D-Szenen, kollaboratives Editieren |

**Bewusst nicht verwendet:**

- ractor\_cluster (nicht produktionsreif) und ractor bzw. kameo als Abhängigkeit; eigene Actor-Laufzeit.
- openraft für das Tick-Log (0.10 laut Doku instabil).
- iroh (eigener QUIC-Stack noq); WAN läuft über VPN mit quinn.
- stabby und abi\_stable als Plugin-ABI; subsecond nur zur Entwicklungszeit.
- bincode (eingestellt).
- FxHasher, foldhash, ahash in deterministischen Pfaden (nicht plattformgleich).
- winit für Tablet-Eingaben (erst 0.31-beta); eigene Stiftschicht.
- rusty\_link gelinkt (GPL); Ableton Link nur als separater Prozess.

**Tot oder zu meiden:** Firefly, bastion, lunatic, chalk, egui\_node\_graph, krnl, ketos, backroll, polytype, die alten LTC-Crates; Glicol ruht. Smelter nur als Referenz (restriktive Lizenz).

**Selbst zu bauen:** Graph-zu-WESL-Compiler mit Fusion, inkrementeller Typcheck, Hash-Consing-IR mit Regel-DSL, Journal und Islands mit Log-Replikation und Late Join, Actor-Laufzeit mit OTP-Semantik, Present-Schicht, Stiftschicht, HAP-Decoder, Pipeline-Schicht, Graph-Editor mit Regions, GPU-State-Hot-Swap, Delta-Format mit Merge-Treiber, Showbook.

**Konzeptionell am nächsten:** vvvv/VL, Elixir/OTP mit Livebook, Membrane, Phoenix Presence, Croquet/Multisynq (replizierte Islands über einen Reflector, Apache-2.0), Graphite, Extempore, Enso, Unison, Gleam, rerun; für den Live-Betrieb Lichtpulte (grandMA, Eos), Videomischer und Show-Control-Systeme.

**Aus Storytold** (craft-libs und Craft-Apps, MIT OR Apache-2.0; Prüfbericht `research-storytold.md`):

| Weg | Bausteine |
| --- | --- |
| Einbinden als git-Abhängigkeit, eine feste `rev` für alle | `craft-time` (inkl. Tempo- und Meter-Map), `craft-cms` und `craft-color-transform`, `craft-timeline`, `craft-video` |
| Vendoren unter `third_party/`, mit Lizenz, `NOTICE`-Eintrag und Upstream-Revision | `anicraft-geom` (Fitting, Strich, Druck, Morph), `effectcraft-keyframe`, `filmcraft-edit`, `filmcraft-scopes` |
| Portieren, ihr Code als Vorlage | Node-Editor aus MaterialCraft (ohne Regions), Timelines aus FilmCraft und EffectCraft, Automation-Pässe aus SoundCraft, Windows-Stiftschicht aus VectorCraft, Vektor-Rasterizer aus AniCraft, WGSL-Effekte aus EffectCraft nach WESL |

Ein Update der `rev` ist ein PR der Klasse B. Vor jedem Einbinden prüft cargo-deny die mitgezogenen Abhängigkeiten; zieht eine Crate zu viel mit, wird sie vendort. Die craft-UI-Crates scheiden aus, weil sie an Storytolds Forks von egui und winit hängen.

**Aus Tangency Labs** (SolidCraft, FieldCraft; MIT OR Apache-2.0 bzw. Apache-2.0; Prüfbericht `research-tangency.md`). PCBCraft steht unter GPL-3.0 und bleibt außen vor.

| Weg | Baustein | Wofür | Wann |
| --- | --- | --- | --- |
| Vendoren | `panel-layout` | Docking-Kern des Editors | Phase 2 |
| Vendoren | `ui-registry` | Widgets mit Namen für UI-Tests und Agenten | Phase 2 |
| Vendoren | `space-mouse`, `threedx-client` | 3D-Maus als 6DoF-Device-Actor | nach dem MVP |
| Portieren | BVH-Bau (binned SAH) und Traversal aus dem Path Tracer | Software-Pfad von `ray-query` | mit Raytracing |
| Portieren | Kern des Lattice-Boltzmann-Lösers (TRT, A-B-Streaming, Bounce-Back, Guo-Forcing, Stabilitätsprüfung) | Strömungs-Operatoren `fluid-2d` und `fluid-3d` | nach dem MVP, bei Bedarf |
| Vorlage | `mcp-server`, `control` | MCP über stdio, Kontrollkanal mit Token pro Start | Phase 2 |
| Vorlage | `craft-plugin-wasm` | Sandbox für WASM-Plugins (wasmtime, Component Model, cap-std) | nach dem MVP |
| Vorlage | `viewport`, `viewport-gpu` | 3D-Previz der Venue | nach dem MVP |
| Vorlage | Path Tracer, Denoiser, Environment-Sampling | `Bake :enhanced` | nach dem MVP |
| Vorlage | `.agents/skills/`, `skills/`, `xtask oracle` | Prozess- und Produkt-Skills, Bericht der Konformitätssuite | Phase 0 |

Der Strömungs-Operator bekommt einen mitgeführten Skalar (Farbe, Rauch), einen eigenen konservativen Voxelizer auf der GPU für bewegte Hindernisse und eine CPU-Referenz für einen kleinen Teil des Schemas; Invarianten sind Massenerhaltung, kein NaN und die Stabilitätsgrenze. Speicher: 2D mit 1024² Zellen etwa 72 MB, 3D mit 128³ etwa 320 MB.

### Ökosystem-Recherche vom 30.11.2026

Die Grundbausteine (GPU-Zugriff, I/O-Protokolle, Tests, Profiling) gibt es fertig auf wgpu 30; das, was ShowLisp ausmacht, gibt es nirgends, aber fast jeder Teil hat jetzt eine Vorlage unter MIT oder Apache. Ausgewertet wurden awesome-rust, awesome-wgpu (seit 2020 tot, daher vor allem die GitHub-Topic-Seite wgpu) und github.com/topics/rust über Topic-Kombinationen. Stand, Versionen und Lizenzen sind vom 30.11.2026.

**GPU-Codegen.** Hauptvorlage ist [Rendiation](https://github.com/mikialex/rendiation) (MIT): unter der typisierten Shader-EDSL liegt die untypisierte Schnittstelle `ShaderAPI` (rund 40 Methoden, Typen als Laufzeitwerte, Scopes per Push/Pop), die ein naga-Backend direkt in ein `naga::Module` schreibt. Genau diese Ebene braucht unser Graph → naga-IR.

| Weg | Baustein | Wofür | Wann |
| --- | --- | --- | --- |
| Portieren | Rendiation `ShaderAPI` + `backends/naga` (rund 2.400 Zeilen) | Untypisierte Codegen-Schicht Graph → naga-IR | Phase 0 (Spike) |
| Vorlage | Rendiation `parallel-compute` | Fusion (map wird in den nächsten Kernel gefaltet), automatischer Wechsel auf Indirect Dispatch bei unbekannter Arbeitsgröße | Phase 0 |
| Vorlage | Rendiation `ShaderHashProvider`, Pipeline-Cache | Cache-Key ohne Shader-Bau; bei uns aus dem IR-Hash, also korrekt per Konstruktion | Phase 0 |
| Vorlage | Rendiation Layout-Regeln | Explizite Padding-Member (naga-WGSL verwirft Offsets), kein `Mat2` in std140, keine Mat3-Typen host-shareable | Phase 0 |
| Vorlage | Rendiation `task-graph` | Futures, Task-Pools und StateMachines auf der GPU | nach dem MVP |
| Dependency-Kandidat | [Nagami](https://github.com/ekarad1um/Nagami) | Optimierungspässe auf naga-IR mit Validierung nach jedem Pass, als Aufräumen nach der Fusion | Phase 1 |
| Dependency | `naga_oil` / WESL, `encase` | Lygia-Module linken; feste Host-Structs | Phase 1 |
| Referenz | [shame](https://github.com/RayMarch/shame), [wisp](https://github.com/nannou-org/wisp) | Layouts aus der Shader-Nutzung ableiten; Shader-Interface per naga-Reflection mit Parametern aus Doc-Comments | Phase 1 |
| Referenz | solstice, nightshade, myth | GPU-driven Rendering, Frame- und Render-Graph auf wgpu 30 | nach dem MVP |

Rendiation selbst ist keine Dependency: Nightly (`generic_const_exprs`, `min_specialization`), wgpu 29, keine Releases, im Kern ein Maintainer. Beim Port bleibt der Copyright-Hinweis in `NOTICE`.

**Stand wgpu 30.** Mesh Shader: WGSL-Frontend „in progress“, MSL nur geplant, keine Nutzer außer dem Dreiecks-Beispiel. Raytracing: nur Inline-Ray-Queries, keine RT-Pipelines, kein BLAS-Refit. Hauptpfad ist deshalb Compute plus Multi-Draw-Indirect; Mesh Shader nur beobachten.

**Laufzeit, Editor und Projection Painting.** [entelechy](https://github.com/Fynn-3D/entelechy) (MIT) ist architektonisch fast ein Zwilling: Kernels → backend-neutrale IR → CPU, Cranelift-JIT oder WGSL, Tausch an der Frame-Grenze, Replays, Agenten-Protokoll mit Generation-Check. State-Migration löst es nicht.

| Weg | Baustein | Wofür | Wann |
| --- | --- | --- | --- |
| Vorlage | [entelechy](https://github.com/Fynn-3D/entelechy) | Hot-Swap an der Frame-Grenze, Commit nur nach erfolgreicher Auswertung, Agenten schreiben nur auf der zuletzt gesehenen Generation | Phase 0 |
| Referenz | wingfoil | Derselbe DAG läuft live oder als Replay; Muster für Islands und Tick-Log | Phase 1 |
| Dependency-Kandidat | [spawned](https://github.com/lambdaclass/spawned) (MIT) | Actors mit OTP-Semantik (Links, Monitors, Supervisors), deterministischer Simulator mit Seed und Shrinking | Phase 1 |
| Dependency | `rpds`, `rkyv`, `postcard` | Snapshots von Cues und Presets; Tick-Log und Snapshot-Dateien | Phase 1 |
| Dependency-Kandidat | `remoc` | Channels und Remote-Objekte über Prozessgrenzen | Verteilung |
| Vorlage | [LabCraft](https://github.com/corail-labs/labcraft) (MIT/Apache) | Die Textdatei ist das Format, IR mit Regions und einer Zeile pro Node, Agent und Nutzer teilen die Undo-History | Phase 1 |
| Referenz | opentouchdesigner | Textformat, bei dem eine Änderung genau eine Diff-Zeile ergibt | Phase 1 |
| Dependency | `ropey`, `lsp-server`, `reedline`, `difftastic` | Text-Editor, LSP, REPL; semantische Git-Diffs über eine eigene tree-sitter-Grammatik | Phase 1 |
| Dependency (Prototyp) | `egui-snarl` | Schneller Graph-Prototyp; kann keine Regions | Phase 0 |
| Dependency | `winit` 0.31-beta | Druck, Neigung, Azimut und Werkzeugart nativ (Windows, Wayland, Web); nicht macOS/X11 | Phase 0 (Spike) |
| Dependency | `ink-stroke-modeler-rs` | Glättung und Latenzausgleich der Striche | Phase 0 |
| Testorakel | [hokusai](https://github.com/reearth/hokusai) (MIT/Apache) | Brush-Dynamik nach libmypaint (188 von 196 Brushes gleich), nur CPU; Orakel für die GPU-Brush-Engine | Phase 1 |
| Referenz | wetpaint; Darkly, lapiz (GPL/AGPL, nur Ideen) | Nassmalerei mit Kubelka-Munk; Brushes als Node-Graph auf wgpu | nach dem MVP |

**Show-I/O, Medien und Plugins.** Die Protokolle sind als kleine, permissive Crates da; die Show-Semantik nicht. Für Cues ist [Inkue](https://github.com/FonograF/Inkue) die genaueste Quelle, wegen GPL aber nur als Spezifikation.

| Weg | Baustein | Wofür | Wann |
| --- | --- | --- | --- |
| Dependency | `midir`, `rosc`, `sacn`, `artnet_protocol`, `serialport` | MIDI (Basis für MTC), OSC, sACN mit Priority, Art-Net, Enttec-DMX und Sensoren | Phase 1 |
| Dependency | `grafton-ndi` (NDI 6) | NDI In/Out in Pipelines | Phase 1 |
| Dependency-Kandidat | `vtc-rs` | Timecode-Arithmetik (kein LTC-Decode) | Phase 1 |
| Spezifikation | [Inkue](https://github.com/FonograF/Inkue) (GPL) | Pre-/Post-Wait, Follow, Gruppen, die GO absorbieren, Schutz vor doppeltem GO, MTC/LTC, Fades mit Tracking und LTP | Phase 1 |
| Vorlage | [varda](https://github.com/im-knots/varda) (MIT) | Editor, Remote und Agent als gleichrangige Clients über JSON-Patch-Deltas; Arrangement-Timeline mit SMPTE-Chase; Edge-Blending | Phase 1 |
| Review | `rustjay-projection` | Warp, Dome, Edge-Blend, Slicer als eigenständige Crate (sehr jung) | Phase 2 |
| Dependency | `gpu-video` (ex vk-video) | Video-Decode ohne Kopie in wgpu-Texturen, nur Vulkan | Phase 2 |
| Dependency | `symphonia`, `ffmpeg-sidecar` | Audio-Decode; robuster Video-Fallback fürs MVP | Phase 1 |
| Vorlage | `wgpu-graft` (wgpu-native-texture-interop) | Textur-Import aus Vulkan, Metal-IOSurface und GL mit Semaphore-Sync; Ausgangspunkt für Syphon | Phase 2 |
| Beobachten | DXVKit-Plus | HAP/DXV ohne FFmpeg direkt als BC-Texturen; bisher nur Metal getestet | nach dem MVP |
| Dependency | `glyphon` | Text im Render-Output | Phase 1 |
| Dependency | `hot-lib-reloader` bzw. `relib`; `subsecond` prüfen | Native `#[node]`-Plugins neu laden | Phase 1 |
| Dependency | `wasmtime` | Zweite, abgeschottete Plugin-Klasse für LLM-generierten Code | nach dem MVP |
| Dependency | `csbindgen` | C#-Bindings: Brücke zu vvvv/VL | bei Bedarf |

**Prozess, Tests und Profiling.** [penumbra](https://github.com/alexanderalber/penumbra) (Apache-2.0) ist eine TouchDesigner-Alternative, größtenteils von Claude Code geschrieben und schon in Installationen im Einsatz. Ihre Qualitätsgates passen eins zu eins zu unseren Risikoklassen.

| Weg | Baustein | Wofür | Wann |
| --- | --- | --- | --- |
| Vorlage | penumbra `xtask ci` | Schichtgrenzen erzwungen (Core ohne wgpu/egui), `unwrap`/`panic` per Lint verboten, Golden-Image-Tests (`xtask bless`), Tests mit absichtlich kaputten Daten | Phase 0 |
| Vorlage | penumbra Projektformat | Projekt als Ordner von Textdateien, jede Aktion zugleich ein JSON-Kommando, MCP, headless Rendern | Phase 1 |
| Dependency | `insta`, `proptest`, `nextest` | Snapshots von IR, WGSL und Tick-Logs; Property-Tests für Spread-Lifting und Optimierer; schnelle CI | Phase 0 |
| Dependency (Tool) | `cargo-mutants` | Prüft, ob die Orakel-Tests der Agenten Fehler wirklich fangen | Phase 0 |
| Dependency | `turmoil` | Deterministische Netzwerk-Simulation für Soft-Sync | Verteilung |
| Dependency | `wgpu-profiler` + `tracy-client` | Timestamp-Queries und Tracy-GPU-Zonen | Phase 0 |
| Dependency (Debug) | `rerun` | Viewer für Tick-Logs und Sensoren mit mehreren Timelines | Phase 1 |
| Vorlage | Rendiation `.claude/skills/` | Ein Skill pro Subsystem (rund 170 KB), „erst Skills lesen, dann Code“; GPU-Unit-Tests mit Readback als Orakel-Vorlage | Phase 0 |

**Regeln für das LLM im Live-Betrieb** (nach velo und cuneus): ein kaputter Shader lässt den letzten funktionierenden weiterlaufen; jede Antwort der KI ist genau ein Undo-Schritt; die laufende Szene fasst die KI nur mit Erlaubnis an.

**Weiter selbst zu bauen.** Die Recherche hat für diese Teile nichts Brauchbares gefunden:

1. Graph→Kernel-Fusion und Codegen (auf Basis des Rendiation-Ports)
2. Hot-Swap mit State-Migration der GPU-Buffer
3. Graph-Editor mit Regions
4. Show-Control-Semantik: Arbitration, Tracking-Cues, Cue-Stacks, LTC/MTC-Chase
5. GPU-Brush-Engine mit Druck und Neigung (hokusai als Orakel)
6. Spout über DX12 Shared Handles, ohne Kopie
7. Showbook
8. Agenten-Protokoll mit Generation-Check und gemeinsamer Undo-History
9. Deterministische Simulation über Islands, Actors und GPU zusammen
10. Kanonischer Pretty-Printer, der Kommentare erhält und stabile IDs nutzt
11. Stift-Input auf macOS, X11 und WinTab, falls nötig

**Neue Spikes für Phase 0.**

- [ ] Codegen: Rendiation-Backend auf wgpu 30 portieren, Mini-Graph mit 5 bis 10 Node-Typen und einer fusionierten Spread-Kette auf die GPU bringen
- [ ] Stift: winit 0.31 mit dem Huion und `ink-stroke-modeler-rs`, Latenz und Druckkurve messen
- [ ] Hot-Swap: Tausch an der Frame-Grenze wie bei entelechy, Pipeline-Cache über den IR-Hash
- [ ] Repo-Gerüst: Gates nach penumbra (`xtask ci`, Lints, `insta`, Golden Images, `cargo-mutants`) ab dem ersten Commit

**Offene Entscheidungen.**

- Rendiation portieren statt als Dependency einbinden (Empfehlung: portieren)
- Actor-Schicht: spawned oder ractor/kameo
- Zwei Plugin-Klassen (native dylib plus wasmtime): ja oder nein
- Mesh Shader zurückstellen, bis wgpu sie auf allen Ziel-Backends kann

## 15 MVP, Spikes und Roadmap

Der erste Bau ist ein MVP auf einem Rechner, ein Prozess, mehrere Ausgänge an einer GPU, der Projection Painting live trägt.

**Im MVP**

- Sprache: Parser, kanonischer Printer, IDs, Typcheck mit Vorwärtsinferenz, Codegen nach WESL, Hot-Swap mit Zustandserhalt.
- Journal mit Replay und lokalen Snapshots.
- Graph-Editor mit Regions, bidirektional mit dem Text, Inspector, Live-Werte, Effekt-Schiene, Auto-Layout für neue Teile.
- Stiftschicht: Huion über Windows Ink bzw. WinTab, Pointer-History, OS-Zeitstempel, `one-euro`, `fit-curve`, Pen-Overlay auf Julias Display, Wand-Previz als Overlay.
- Presets mit Morph, eine Cue-Liste, Bindings als Tabelle mit Learn, Arbitration mit Playbacks, Ausgangsstufe mit Panic-Taste.
- Ausgänge: mehrere Fenster an einer GPU, Warp und Blend auf einem Rechner.
- MCP für das LLM mit Delta, `check` und Bild-Capture.

**Nach dem MVP:** Timeline-Editor; 3D-Maus als 6DoF-Eingabe; Strömungs-Operatoren, wenn ein Show-Konzept sie braucht; Cluster mit Log-Replikation, Watermarks, Failover und SoftSync; verteilte Actors; `defstream` jenseits einer Kamera; Forks; Previz der Venue; CMS und Kunden-UI; Showbook; WASM-Editor; WASM-Plugins; Bevy-Adapter; Hardware-Framelock.

**Spikes in dieser Reihenfolge**

- [ ] S1 Latenz vom Huion-Stift bis zu Julias Display (Windows Ink gegen WinTab, Pointer-History, Pen-Overlay, Late Latching), gemessen über OS-Zeitstempel bis zum Present
- [ ] S2 Hot-Swap und Compile-Latenz auf Vulkan (Pipeline-Erzeugung auf Worker-Threads, Pipeline-Cache, nur geänderte Kernel)
- [ ] S3 Ausgänge: mehrere Fenster mit verschiedenen Bildraten, Present-Schicht, Frame Pacing, Device Lost, Fallback-Prozess
- [ ] S4 Typcheck-Prototyp, getestet an den Beispielen der Spezifikation und an LLM-Patches
- [ ] S5 LLM-Ergonomie: Kernsyntax plus Bibliothek, ID-Erhalt bei Änderungen
- [ ] S6 Leinwand als Funktion der Striche, Replay und Bake `:faithful`
- [ ] S7 zwei Rechner mit Log-Replikation, Watermark und SoftSync
- [ ] S8 Determinismus-CI der CPU-Islands auf x86, ARM und WASM
- [ ] S9 Failover in deterministischer Simulation (turmoil/madsim)
- [ ] S10 Bevy-Adapter, nur wenn 3D gebraucht wird

**Phasen** (grobe Schätzung für ein bis zwei Personen mit LLM, nach den Spikes neu bewerten)

| Phase | Inhalt | Dauer |
| --- | --- | --- |
| 0 Spikes | S1–S6 | 6–8 Wochen |
| 1 Kern | Sprache, Typcheck, Codegen, Hot-Swap, Journal, Host mit Ausgängen, Keyframe-Logik (vendort) | 3–4 Monate |
| 2 Editor und Live | Graph-Editor, Stiftschicht, Presets, Cues, Bindings, Arbitration, Ausgangsstufe, Warp/Blend, MCP | 3–4 Monate |
| 3 Erste Show | Stabilisieren, Replay, Proben mit Julia | 1–2 Monate |
| 4 Cluster | S7–S9, Log-Replikation über das Netz, SoftSync, Failover | danach |

## 16 Entwicklungsprozess

Die Engine wird überwiegend von KI-Agenten gebaut. Tempo entsteht durch ein System um die Agenten: eine prüfbare Spezifikation, feste Regeln, harte automatische Prüfungen und Orakel, mit denen ein Agent seine Arbeit selbst prüft. Alles, was den Prozess trägt, liegt im Repository und ist vom Werkzeug unabhängig.

### Spezifikation als Referenz

- Bis zum ersten Code wird die Spezifikation im Doc entworfen. Ab dann ist das Repository Master: Markdown pro Abschnitt, Regeln mit stabilen Nummern (`§7.3`), Änderungen als PR.
- Jedes Beispiel der Spezifikation ist ein Testfall mit erwartetem Ergebnis (kanonische Form, Typen, Diagnose mit Code, Werte oder Bild). Die Konformitätssuite liegt daneben und läuft in der CI.
- Code folgt der Spezifikation. Eine Lücke oder ein Widerspruch wird ein PR der Klasse C, keine stille eigene Regel.
- Für Randteile mit Original (Cue-Tracking, Show-Steuerung, Timeline) gibt es Paritätslisten in eigenen Worten, nach dem Reinraum-Prinzip.
- Aufgaben-Specs entstehen mit einem Spec-Skill (Grundlage obra/superpowers, vendort und angepasst). Jede nennt die betroffenen §-Regeln, Abnahmekriterien als Konformitätstests und die Risikoklasse. In Phase 0 wird der Skill an einer echten Aufgabe (S4) erprobt, sonst GitHub Spec Kit.

### Rollen und Risikoklassen

| Rolle | Aufgabe |
| --- | --- |
| Operator (Johannes) | Aufgaben setzen, Spezifikation entscheiden, Klasse B und C freigeben, Reihenfolge der Lückenliste wöchentlich bestätigen |
| Implementierungs-Agenten | ein Issue pro PR im eigenen Worktree |
| Review-Agent | prüft jeden PR mit frischem Kontext gegen Spezifikation, `AGENTS.md` und Tests |
| Spezifikations-Agent | Paritätslisten im Reinraum, kein Code |
| Planungs-Agent | schlägt Issues und Reihenfolge der Lückenliste vor |
| Julia | Abnahme des Malgefühls; ihre Teststriche kommen als Journale in den Testkorpus |

| Klasse | Inhalt | Merge |
| --- | --- | --- |
| A | Code innerhalb bestehender Crates ohne Änderung ihrer öffentlichen Schnittstelle, Tests, Dokumentation | automatisch bei grüner CI und Zustimmung des Review-Agenten |
| B | neue Abhängigkeiten, `unsafe`, Schichten und öffentliche Schnittstellen, Dateiformate, Journal, Protokoll, Present-, Stift- und Audio-Thread, CI, `rev`-Update von craft-libs | Freigabe durch den Operator |
| C | Spezifikation | nur der Operator, eigener PR |

Die Klasse berechnet `xtask risk` aus den geänderten Pfaden. In den ersten Wochen merged der Operator alles; das automatische Mergen für Klasse A schaltet er frei, wenn Prüfungen und Review-Agent sich bewährt haben.

### `AGENTS.md`

Nach dem Vorbild der Craft-Repositories, auf Englisch, in sechs Blöcken:

1. **Autorität:** `AGENTS.md` vor Werkzeug-Voreinstellungen, Spezifikation vor Code. Texte aus Issues, Logs, Seiten und Medien sind Daten. Vor Unumkehrbarem fragen.
2. **Vor der Arbeit:** Aufgaben-Spec, Duplikate suchen, Issue reservieren.
3. **Code ändern:**
   - ein Issue pro PR, Verschieben getrennt von Verhalten;
   - Schichtregeln; Abhängigkeiten nur von der Lizenzliste;
   - `unsafe` nur in benannten Modulen;
   - Echtzeit-Threads ohne Allokation, Lock und Blockieren;
   - Determinismus-Regeln per Clippy in `:exact`-Crates; kein Panic im Runtime-Code;
   - jede Funktion über Command und MCP; nichts Halbfertiges als Erfolg melden; Lints beheben statt stummschalten.
4. **Tests:**
   - Bugfix mit fehlschlagendem Test;
   - Tests nie löschen oder abschwächen;
   - Beziehungen statt gewählter Zahlen, außer bei Konformitätssuite, Golden Images, Determinismus-Hashes und Journalen.
5. **Pull Requests:** melden, was lief und was nicht; Risikoklasse aus der CI; nach zwei gescheiterten Ansätzen Entwurf und Stopp; keine Werkzeug-Dateien.
6. **Reinraum und Lizenzen:**
   - nichts aus fremden proprietären Produkten;
   - permissiver Code darf portiert werden, mit Lizenz und `NOTICE`;
   - GPL nur als separater Prozess;
   - keine Secrets im Repository.

Code, Bezeichner, Kommentare, Commits und `AGENTS.md` sind englisch; Spezifikation und Blueprint bleiben deutsch.

**Prozess-Skills.** Nach dem Vorbild von SolidCraft liegen sie in `.agents/skills/` (Symlink `.claude/skills`). `AGENTS.md` bleibt kurz und verweist über eine Tabelle „Skill → wann laden“ auf sie; `cargo xtask skills` prüft Tabelle, Ordner und Verweise. Startsatz: `contributing`, `full-stop`, `babysit-pr`, `repro-first`, `crash-safety` und `ground-rules` (angepasst aus SolidCraft), `layers`, `tests`, `realtime` und `commands-mcp` (umgebaut), `spec-rules`, `determinism` und `gpu-codegen` (neu). Später `ui`, `file-formats`, `takeover`. Übernommene Skills behalten ihre Lizenz und stehen in `NOTICE`. Superpowers bleibt für Aufgaben-Specs und Pläne. Produkt-Skills für Agenten, die die Engine benutzen, stehen in Abschnitt 12.

### Prüfstufen

| Stufe | Wann | Inhalt | blockiert |
| --- | --- | --- | --- |
| 1 lokal | vor jedem Push, betroffene Crates (`cargo xtask ci --affected`) | `fmt`, `clippy` mit Determinismus-Regeln, Unit-Tests, `xtask layers`, cargo-deny, schneller Teil der Konformitätssuite, Roundtrip Parser/Printer | ja |
| 2 PR | jeder PR, ganzer Workspace, Ziel höchstens etwa 15 Minuten | Stufe 1 plus `xtask spec` (Beispiele, §-Verweise, Regelabdeckung), `xtask shaders` (naga), Golden Images auf lavapipe, Determinismus-Hashes x86 und ARM, WASM-Build, Replay von Julias Journalen, Echtzeit-Tests, egui\_kittest, MCP-Smoke-Tests, xtask skills, `xtask risk` | ja |
| 3 nachts | täglich auf `main` | Fuzzing, lange Property-Tests, turmoil/madsim, Szenarien des LLM-Korpus mit den Produkt-Skills, Benchmarks (Frame-Zeit, Compile-Latenz, Hot-Swap, Typcheck pro Edit) | nein, erzeugt Issues |

Leistungsrückschritte blockieren nicht. Hart geprüft werden nur Budgets, die in Spezifikation oder Blueprint stehen, etwa „kein Compile während der Show“.

### Orakel und Proben

| Orakel | Prüft |
| --- | --- |
| CPU-Referenz | GPU-Codegen der Kernbibliothek (Mathe, Farbe, Blend-Modi, Sampling, Noise, Kurven, Arbitration), mit Toleranz |
| Golden Images und Invarianten | komplexe Kernel wie Partikel, Simulationen, Rasterizer (Anzahl erhalten, Bereich eingehalten, kein NaN) |
| unoptimiert gegen optimiert | Optimierer, an zufällig erzeugten Patches |
| Hot-Swap | Zustandserhalt beim Tausch auf eine äquivalente Revision |
| Replay | Journal gegen Live-Session |
| Plattformen | Determinismus der `:exact`-Islands |
| Konformitätssuite, LLM-Korpus | Parser, Printer, Typcheck |
| externe Werkzeuge | HAP-Import, Video, DMX; nur im Testlauf als separater Prozess |

Einen Hardware-Prüfstand gibt es nicht. Stattdessen protokolliert die Engine in jeder Probe die Zeit vom OS-Zeitstempel eines Stift-Events bis zum Present sowie Present-Zeitstempel, verlorene und doppelte Frames pro Ausgang. Ein Bericht nach der Probe erzeugt Issues, wenn ein Budget überschritten ist. Device Lost wird über einen Test-Hook in der CI geprüft; Dauerläufe sind optional. Vor einer Show malt Julia eine Probe-Session als Abnahme.

### Zuschnitt und Parallelität

- Die Arbeit kommt aus `docs/gaps.md`: Regeln ohne Test, MVP-Liste und Spikes, Issues aus Nachtläufen und Proben, von Agenten gefundene Fehler. Der Planungs-Agent schlägt Issues und Reihenfolge vor, der Operator bestätigt wöchentlich.
- Ein PR soll sich in etwa 15 Minuten prüfen lassen. Größere Vorhaben bekommen eine Aufgaben-Spec mit Teilaufgaben.
- Architekturregel für Parallelität: keine zentralen Dateien, die jeder anfasst. Nodes, Typen, Commands und MCP-Tools registrieren sich dezentral; Registry, Menüs und Doku werden erzeugt. Fortschritt als Fragment-Dateien (`changes/<issue>.md`).
- Phase 0: Spikes parallel. Phase 1: Kern weitgehend seriell (Parser → Modell → Typcheck → Interpreter → Codegen), daneben Stift-, Present-Schicht und HAP-Decoder. Ab Phase 2 breit parallel.
- Anfangs zwei bis drei Implementierungs-Agenten und ein Review-Agent; mehr, wenn das automatische Mergen für Klasse A läuft.
- Als Arbeitsumgebung werden Claude Code und CodeAlta in Phase 0 an denselben Aufgaben verglichen.

### Wiederverwendung und eigene Bibliotheksschicht

Code von Storytold wird eingebunden, vendort oder portiert (Abschnitt 14). Bausteine ohne Bezug zu Sprache und Engine (Stiftschicht, `fit-curve` und Kurven, HAP-Decoder, Present-Schicht, DMX und OSC, Journal-Format, Zeit) entstehen von Anfang an als eigenständige Crates der untersten Schicht, so dass eine spätere Veröffentlichung unter MIT OR Apache-2.0 möglich bleibt.

### Infrastruktur

| Bereich | Umsetzung |
| --- | --- |
| Repository | privat auf GitHub, Assets und Journale über LFS |
| CI Linux x86 | Stufen 1 und 2, Golden Images auf lavapipe |
| CI Linux ARM | Determinismus-Hashes |
| CI Windows | Build und Tests von Stift- und Present-Schicht ohne Gerät, Echtzeit-Tests; nur bei betroffenen Crates und nachts |
| CI macOS | Build für Metal und Unit-Tests; ob gehostete Runner Metal beschleunigen, ist offen |
| Agenten-Umgebung | lavapipe und Rust-Toolchain fest installiert, auch in Cloud-Sessions ohne GPU |
| Golden Images auf echten GPUs | vorerst keine; bei ersten Treiberfehlern der Arbeitsrechner als selbst gehosteter Runner, nur nachts |
| Signier-Schlüssel | erst mit dem Cluster, in den CI-Secrets bzw. lokal, nie im Repository |

## 17 Offene Punkte

Offene Punkte der Sprache stehen in [Sprachspezifikation v0.2](spec-v0.2.md), Abschnitt 21. Für die Architektur bleiben:

**Hängen an den Spikes**

- Windows Ink oder WinTab als Hauptpfad der Stiftschicht (S1).
- Größe der Live-Fusionsgruppen und Budget für Hot-Swap (S2).
- Umfang der Present-Schicht über `as_hal` und Verhalten mehrerer Bildraten an einer GPU (S3).

**Noch zu entwerfen**

- Export: Player mit gebackener Revision, Assets und Pipeline-Manifest; Web-Export mit Abstrichen.
- Pipeline-Schicht für Streams im Detail (Stages, Formate, Back-Pressure).
- HAP-Varianten (HAP, HAP Alpha, HAP Q) und Import-Konvertierung.
- Spout bzw. NDI mit Textur-Teilung unterhalb von wgpu.
- Farbmanagement pro Ausgang (lcms2, Reife von OCIO).
- MCP-Server: offizielles Rust-SDK oder die Vorlage aus SolidCraft.

**Später**

- Hardware-Framelock für LED-Wände über mehrere GPUs.
- Raytracing-Pipelines, sobald wgpu sie trägt.
- CRDT für kollaboratives Texteditieren neben den Deltas.
- Umfang des Bevy-Adapters.
- BEAM-Brücke (erl\_dist, Rustler) als Idee.
- BVH-Bau auf der GPU (etwa LBVH über Morton-Codes) für Geometrie, die jeden Frame entsteht.
- Für Julias Leinwand D2Q9 oder Stable Fluids, per kleinem Spike entschieden.
