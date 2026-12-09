---
title: "Sprachspezifikation v0.2"
source: "Claude Doc, https://claude.ai/artifact/6jkkabwuMMJu265GRcPmQo, Revision 68"
exported: 2026-12-09
notes:
  - "Der Text des Docs, unverändert."
  - "Jünger sind kern.md und die Abschlussdateien. Der Abgleich mit diesem Text steht in abgleich.md."
---
# Sprachspezifikation v0.2: LLM-native Show- und GPU-Sprache

Nov 24, 2026 · @Johannes

## Zweck und Leitprinzipien

Die Sprache ist eine Lisp-artige, LLM-native Sprache für GPU-Live-Coding, Live-Performance, Shows und Installationen, mit Tooling in Rust auf wgpu. Nebenläufigkeit, Verteilung, Bedienung und Inhalte sind Teil der Sprache. Laufzeit, Host, MVP und Roadmap beschreibt der Architektur-Blueprint.

1. **Graph und Text sind gleichwertig.** Der Graph (Regions wie in VL, Fluss von oben nach unten) und der Text (S-Expressions) zeigen dasselbe. Der Text ist die Wahrheit: kanonischer Printer, sichtbare IDs, Diffs über git.
2. **Vier Ebenen von Änderungen:** Struktur (Revision, Hot-Swap), Werte (ohne Compile), Inhalte (Publish), Bedienung (Events). Alle wirken nur über das Log bzw. Journal; einzige Ausnahme ist die Ausgangsstufe hinter allen Islands.
3. **Werte morphen, Struktur crossfadet.** Getypte Werte sind interpolierbar, Diskretes springt nach Regel, Strukturwechsel laufen über Crossfade.
4. **Reduktion statt Flut:** `fit-curve`, `reduce`, `defsignal`, Presets und die Defaults-Kaskade machen aus vielen rohen Dimensionen wenige bedeutungsvolle.
5. **Jeder Tick endet.** Über die Zeit ist die Sprache Turing-vollständig, innerhalb eines Ticks nicht.
6. **Replikation mit erklärter Genauigkeit.** Replizierte Islands deklarieren `:exact`, `:visual` oder `:authoritative`; lokale Abweichungen wirken nur als Log-Eintrag.
7. **Mechanismen, keine Pflichten.** Betriebliches (Fallback, Redundanz, Health, Panic) ist opt-in. Die Sprache misst und begrenzt keine Bildinhalte.
8. **Show ist logisch, Venue ist konkret.** Rollen, Flächen und Platzierung stehen in der Show; Rechner, Geräte, Kalibrierung und Fähigkeitsprofil in der Venue.
9. **Das LLM ist Mitarbeiter.** Es sieht dieselben IDs, Typen, Herkunft und Bilder wie Menschen, arbeitet über Generatoren, Deltas und Forks und schreibt nie direkt in die laufende Show. Inhalte von außen sind für das LLM immer Daten.
10. **Kleine Kernsyntax, Rest Bibliothek.** Etwa 25 Formen sind Syntax; alles andere sind Ops und Formen der Standardbibliothek in Namensräumen. Englische Schlüsselwörter, deutsche Dokumentation.

## Syntax, Kernsyntax, kanonische Form und IDs

Der Text besteht aus S-Expressions; der Parser ist tolerant, der Printer streng und erzeugt aus einem Graph immer denselben Text.

**Lexik**

| Element | Schreibweise | Beispiel |
| --- | --- | --- |
| Aufruf | `( … )` | `(mul x :factor 2.0)` |
| Vektor | `[ … ]` | `[0.0 0.2]` |
| Map | `{ … }` | `{:wind 0.2}` |
| Keyword (Wert) | `:name` | `:fade`, `:program` |
| Typ | großgeschriebenes Symbol | `Float`, `(Curve Color)` |
| Typvariable | kleingeschriebenes Symbol an Typposition | `v` |
| Node-ID | `#` + 6 Zeichen base32, Anzeige als kürzestes eindeutiges Präfix | `#m4qk7z` → `#m4q` |
| Abgeleitete ID | ID / Schlüssel | `#c7kq2a/storm` |
| Kette | `\|>` | `(\|> pts (offset …) (smooth …))` |
| Bidirektionale Bindung | `<->` | `(bind (fader Desk 1) <-> intensity)` |
| Kommentar | `;` | `; Grundlage` |

**Kernsyntax** (etwa 25 Formen): `module`, `use`, `defop`, `defprocess`, `defrecord`, `defenum`, `definterface`, `instance`, `defisland`, `defactor`, `defstream`, `defmessages`, `defbehaviour`, `defsupervisor`, `defgenerator`, `let`, `|>`, `fn`, die Regions (`for-each`, `if`, `when`, `match`, `xfade`, `switch`, `repeat`, `loop`), `frame` sowie Literale. Alles andere sind Formen und Ops der Standardbibliothek (siehe Glossar).

**Regeln des Printers**

| Regel | Inhalt |
| --- | --- |
| `let` | Node mit zwei oder mehr Verbrauchern oder mit Namen; einmal benannt, bleibt er `let` |
| Verschachtelt | genau ein Verbraucher, kein Name |
| `\|>` | lineare Kette von drei oder mehr Nodes über den ersten Eingang |
| ID | direkt hinter dem Op-Namen: `(mul #m4qk7z …)` |
| Pins | erster Eingang positionell, weitere mit Keyword; geerbte Werte und inferierte Typen werden nicht geschrieben |
| Reihenfolge | wird bewahrt, nicht berechnet; nur eine Verwendung vor der Definition verschiebt die Definition minimal nach oben |

**Reihenfolge der Effekte.** Die Textreihenfolge ist die semantische Reihenfolge der Effekte (Draws ins selbe Target, Sendungen an denselben Empfänger, Ausgaben auf dasselbe Gerät; Capability `:effect`). Ausgeführt wird nach der As-if-Regel. Reine Ops und der zweiphasige State von `defprocess` hängen nicht von der Reihenfolge ab. Der Graph zeigt Effekte mit Ordnungsnummer und Effekt-Schiene; Umordnen ist ein Struktur-Delta. Neue Nodes aus dem Graph-Editor: reine Nodes vor ihren ersten Verbraucher, Effekte ans Ende ihres Blocks.

**IDs.** In der Datei stehen IDs immer mit 6 Zeichen. Editor, Parser, Deltas und LLM akzeptieren eindeutige Präfixe (mindestens 3 Zeichen); bei Mehrdeutigkeit gibt es einen Fehler mit Kandidaten. Der Text-Editor zeigt IDs wahlweise, blass oder gar nicht. Definitionen haben IDs, damit *Rename* projektweit sicher ist. Der Merge-Treiber löst Kollisionen durch deterministisches Umbenennen.

```lisp
(defisland Painting :tick (hz 120)
  :in  [(strokes StrokeSegment :mode :all)]
  (let wave (mul #m4qk7z (sin #a2kp9w (time)) :factor 2.0))
  (draw-strokes #k9p3xe
    (|> strokes (offset #t3wb8n :by wave) (smooth #p8dr4m :radius 3))
    :color (hsv #c2mv6q wave :s 0.8)))
```

## Module, Pakete, Projekt und Plugins

Eine Datei ist ein Modul; Imports stehen explizit im Text und werden vom Editor beim Platzieren eines Nodes automatisch eingefügt.

```lisp
(module kopffarben.painting :owner :painter
  (use lygia.noise :only [snoise curl])
  (use kopffarben.brushes :as br)
  (use show)
  (defaults fit-curve {:tolerance {:pos (canvas-px 0.5)}}))

(defop :pub soft-dab [(p Vec2) (radius Float)] -> (out Float) …)   ; exportiert
(defop     falloff  [(d Float)] -> (out Float) …)                  ; privat
```

- Privat ist Standard, `:pub` exportiert. Referenzen zwischen Dateien über Namen (`br/soft-brush`).
- `:owner` auf Modulebene vergibt Ownership für alle Parameter des Moduls.
- Ein Manifest mit Lockfile (`show.toml`, `show.lock`); Abhängigkeiten über git und Pfade; semver.

**Pakete und Plugins**

| Art | Inhalt | Gebaut bzw. geladen |
| --- | --- | --- |
| Patch-Paket | Module in der Sprache | Compiler |
| Shader-Paket | WGSL/WESL-Module (z. B. Lygia), immer als Quelltext | wesl |
| Natives Paket | Rust-Crates mit `#[node]` | aus dem Quelltext mit derselben Toolchain wie die Engine; Hot-Reload nur in der Entwicklung (subsecond), in der Show nach Neustart |
| WASM-Komponente | CPU-Nodes von Nutzern oder Dritten mit festem WIT-Interface | wasmtime; isoliert, hot-ladbar, deterministisch konfigurierbar (NaN-Kanonisierung) |

Vorkompilierte native Binärplugins gibt es nicht. Abhängigkeiten sind nur permissiv lizenziert (MIT, Apache, BSD, ISC, Zlib, MPL); LGPL nur dynamisch, GPL nie gelinkt.

**Projekt**

```
projection-painting/
  show.toml  show.lock
  src/        *.patch (+ .layout.json)
  shaders/    *.wesl
  native/     Cargo-Crate mit #[node]
  wasm/       Komponenten
  books/      *.showbook
  venues/     <venue>.venue, <venue>/calibration/
  sessions/   <Datum>-<Venue>.journal (git LFS)
  assets/     (git LFS)
```

**Journale** sind Aufzeichnungen, keine Quelle: eine Datei pro Session, binär im Format des Logs, mit Commit-Hash und Venue, nie gemergt. `journal show` und ein git-`textconv`-Filter zeigen sie als kanonischen Text in der Syntax der Deltas, etwa `(at 12/5 (set-pin #m4q9xk :factor 3.0))`. Probennotizen sind eigene Einträge mit Tick-Bezug.

**Show und Venue.** Die Show enthält Logisches: Personen-Rollen, `:placement`, `defsurface`, `sync-group`. Die Venue (`defvenue`) enthält Konkretes: Rechner und ihre Art (`:kind`), Geräte, Ausgänge, Kalibrierung, deklarierte Netz-Eingänge, Redundanz und das Fähigkeitsprofil der GPUs. Geheimnisse stehen nie in git, die Venue verweist nur darauf.

**Bundle.** `show bundle venues/<venue>.venue` packt Quellen, Abhängigkeiten, für die Zielplattform gebaute native Pakete, WASM-Komponenten, Shader-Quellen, Pipeline-Cache und Assets für den Offline-Betrieb; signiert. `--no-source` liefert eine laufende Show ohne Patch-Quellen.

## Typen und Definitionen

Die Sprache trennt wie VL reine Operationen von Nodes mit State; es gibt keine Klassen, keine Vererbung und keine geteilten veränderlichen Referenzen. Typen sind großgeschriebene Symbole, Typvariablen kleingeschriebene, Keywords sind Werte.

| Form | Bedeutung |
| --- | --- |
| `defop` | reine Operation, liftbar |
| `defprocess` | Node mit State; zweiphasig (lesen im Tick, committen am Tick-Ende); nie geliftet |
| `defrecord` | Datensatz, optional `:derive [Lerp Eq Serialize …]` |
| `defenum` | Summentyp; `match` wird auf Vollständigkeit geprüft |
| `definterface` + `instance` | Polymorphie über Instanzen |

**Pins und Signaturen.** Ein Pin ist ein bloßer Name oder eine Liste `(name Typ Default? :option Wert …)`; Ausgänge stehen nach `->`.

```lisp
(defop :pub soft-dab
  [p (radius Float 1.0 :range [0 10] :unit :px) (falloff Curve)]
  -> (out Color) …)
(defop split-color [(c Color)] -> [(rgb Vec3) (alpha Float)] …)
(defop mix [(a v) (b v) (t Float)] -> (out v) :where [(Lerp v)] (lerp a b t))
(defrecord (Keyframe v) [(time Float) (value v)])
```

**Inferenz**

- Typen fließen vorwärts entlang der Drähte: Jeder Node bestimmt seinen Ausgangstyp aus seinen Eingangstypen. Hindley-Milner mit Generalisierung gibt es nur an der Grenze einer `defop`; jede Verwendung setzt neu ein. Aufgelöst wird durch Monomorphisierung.
- Eigene Interfaces haben genau einen Typparameter. Mehrere Typparameter gibt es nur für die eingebauten Operator-Interfaces (`Add`, `Sub`, `Mul`, `Div`); ihr `Out` ist durch die Eingänge bestimmt, nie wird rückwärts geschlossen (`Motor * Vec3 → Vec3`).
- Literale passen sich an einen bekannten erwarteten Typ an (`FromFloat`, `FromInt`), sonst sind sie `Float` bzw. `Int`; sie lösen nie eine Instanzsuche aus.
- Lifting: Ist ein Eingang `(List T)` und erwartet der Parameter ein Element, wird elementweise geliftet, modulo der Längen (Länge 0 gewinnt, Lint). Eine bloße Typvariable gilt als Element; wer die ganze Liste meint, schreibt `(List v)`. Entschieden wird nach Festlegung der Eingangstypen. Processes werden nie geliftet.
- Unbekannte Typen sind Fehler mit Vorschlag (`Flaot` → `Float`). Explizite Typen nur wo nötig: `(zero :as Vec3)`.
- Row-Types nur für Records und Populationen (`HasField`).

**Interfaces und Instanzen**

```lisp
(definterface (VectorSpace v) :extends [(Lerp v)]
  (add   [(a v) (b v)]     -> (out v))
  (scale [(a v) (s Float)] -> (out v))
  (lerp  [a b t] :default (add a (scale (sub b a) t))))
(instance (Lerp Color) (lerp [a b t] (from-oklab (lerp (to-oklab a) (to-oklab b) t))))
(instance (Mul Motor Motor) (type Out Motor) (mul [x y] (geometric-product x y)))
```

Kohärenz: genau eine Instanz pro Interface und Typ im Projekt, im Modul des Interfaces oder des Typs. Fehlende oder mehrdeutige Instanzen sind Fehler mit Fixes. Instanzen in der WGSL-fähigen Teilmenge laufen auf CPU und GPU. Native Pakete liefern Instanzen über Rust-Traits (`#[instance(Lerp)]`).

**Wert-Arten und Capabilities.** Wert-Arten: Pod, Shared, Gpu, Population, Event, `(MediaRef T)`. Capabilities am Node: `:effect` (Reihenfolge zählt), `:deterministic` (bitgleich überall), `:wgsl` (GPU-fähig), `:local-variance` (Ergebnis kann pro Replikat abweichen: Readback ohne Versatz, Bereitschaftsprüfung, Systemzeit, I/O).

**Interpolation nach Typ**

| Modus | Braucht | Gilt für |
| --- | --- | --- |
| `:step` | nichts | alles |
| `:linear`, `:ease` | `Lerp` | Float, Vec, Color, Motor, Records |
| `:smooth`, `:bezier` | `VectorSpace` oder `LieGroup` | Float, Vec, Color (OKLab), Rotoren und Motoren im Log-Raum |

Diskrete Felder springen nach `:snap :start | :mid | :end` (Standard `:mid`). `Curve T` ist der gemeinsame Typ von Timeline-Spuren, gefitteten Inputs, Automation, Clocks und Modulatoren.

**Defaults-Kaskade.** Ein Parameterwert kommt aus der ersten Quelle: explizit am Aufruf → umgebende Island bzw. Actor (`:defaults`) → Modul (`defaults`) → Instanz für den Typ → Standardbibliothek. Maps werden pro Schlüssel gemischt. Editor und LLM sehen die Herkunft jedes geerbten Werts.

## Regions und Terminierung

Regions sind Kontrollfluss als Graph-Kasten wie in VL; jeder Tick endet garantiert.

| Region | Bedeutung |
| --- | --- |
| `for-each` | über eine endliche Population; `:key` für stabile Identität, `:acc` für Akkumulatoren, `yield` für Ausgaben |
| `if`, `when`, `match` | Verzweigung; `match` ist auch die Behandlung von `Result` und Enums |
| `xfade`, `switch` | Branches mit Überblendung; Implementierung von Bus-Takes und Szenenwechseln |
| `repeat` | feste Anzahl |
| `loop` | mit Pflicht-Obergrenze `:max` |
| `fn` | reiner Delegate; Process-Typen als Parameter über `InstanceMap<K>` |
| `frame` | Gruppierung im Graph ohne eigene Semantik |

**Inaktive Branches** werden eingefroren: `:on-enter :resume | :reset`, `:on-exit :keep | :dispose`; dt ist die Frame-dt, die Branch-Zeit zählt nur während aktiv.

**Lifecycle.** Die Bibliotheksnode `lifecycle` mit `:linger` (Element bleibt nach dem Verschwinden noch sichtbar) und `:fade-in` ist die Grundlage für weiches Ein- und Ausblenden in dynamischen Selektionen.

**GPU.** Ein `for-each` über eine GPU-Population wird zu einem Compute-Kernel mit State als SoA.

**Terminierung.** Über die Zeit (State über Ticks, Actors) ist die Sprache Turing-vollständig, innerhalb eines Ticks nicht. Rekursion in `defop` ist nur auf der CPU erlaubt und nur begrenzt (strukturell über endliche Daten oder `:max-depth`); auf der GPU gibt es keine Rekursion. Eine erreichte Grenze ist ein Slot-Fehler. Daraus folgen garantierte Frame-Zeiten, obere Kostenschätzungen für Budget und Preflight und exaktes Nachrechnen. Lange Rechnungen laufen über mehrere Ticks oder in einem Actor-`task`.

## Ausführung: Islands, Actors, Streams, Ports, Platzierung

Die Sprache ist GALS (Globally Asynchronous, Locally Synchronous): synchrone Islands mit eigenem Takt, dazu Actors für Ereignisse und Streams für Medien.

| Art | Form | Semantik |
| --- | --- | --- |
| Island | `defisland` | synchron, getaktet, deterministisch; kann repliziert werden |
| Actor | `defactor` | asynchron, nachrichtengetrieben, überwacht (OTP-Semantik) |
| Stream | `defstream` | asynchron, nachfragegetrieben, Back-Pressure; Medien und I/O |

**Ticks**

| `:tick` | Bedeutung | Replizierbar |
| --- | --- | --- |
| `(hz n)` | fester Takt | ja |
| `(block n)` | Audio-Blöcke | ja |
| `:display` | Refresh des jeweiligen Ausgangs | nein, nur lokal |
| `(external …)` | Timecode, MIDI Clock | ja, wenn die Quelle über das Log kommt |

Eine replizierte Island braucht einen festen Tick.

**Ports.** Eine Island deklariert ihre Grenze einmal im Kopf, als Pin-Listen in `:in` und `:out`; im Körper sind Ports normale Werte. Aus `:in` ergibt sich das Schema des Logs.

```lisp
(defisland World :tick (hz 120) :placement :each-viewer :replicate :exact
  :in  [(strokes StrokeSegment :mode :all)
        (tail    StrokeTail    :mode :latest)
        (cam     (MediaRef Frame) :mode :latest)
        (pose    Pose          :mode :interpolate :init (pose-identity))]
  :out [(state    WorldState :export)
        (lighting DmxFrame   :to Lighting :rate :on-change :max-hz 44)]
  (let canvas (accumulate strokes tail)) …)

(defisland Render :tick :display :placement :local
  :in [(world (sample World :state) :mode :interpolate)] …)
```

| `:mode` | Typ im Körper | Bedeutung |
| --- | --- | --- |
| `:all` | `(List T)` | alle Ereignisse seit dem letzten Tick, geordnet |
| `:latest` | `(Option T)` | `some`, wenn in diesem Tick Neues kam |
| `:hold` | `T` | zuletzt empfangener Wert, braucht `:init` |
| `:interpolate` | `T` | zwischen den letzten beiden Quellwerten, braucht `Lerp` und `:init` |

- `:meta true` liefert `(List (Msg T))` mit `value`, `from`, `at`; `(age port)` gibt das Alter des letzten Werts.
- Raten: `:all`/`:latest` Ereignisse, `:hold` OnChange, `:interpolate` PerFrame. Reine Zeitfunktionen (Kurven, Clocks, Modulatoren) werden nicht interpoliert, sondern zum eigenen Frame ausgewertet.
- Gesendet wird an einen Port: `(send-to World :strokes seg)`. Mehrere Sender sind erlaubt; `:from` schränkt auf Sender oder Topics ein; Rechte gelten pro Port. `:export` macht einen Ausgang für `sample` sichtbar.

**Senden.** Ziele: Port einer Island, Actor (geprüft gegen `defmessages`), Topic, Device-Actor. Rate `:on-change`, `:every-tick`, `(every t)`, `:max-hz`. Kanal `:reliable` (Ereignisse) oder `:latest` (Werte). Aus replizierten Islands sendet nur der `:sender` (`:sender :auto`); Nachrichten tragen deterministische IDs, Duplikate beim Wechsel werden verworfen. Lokale Effekte sendet jede Kopie selbst. Mehrere Sendungen an denselben Empfänger folgen der Textreihenfolge.

**Platzierung auf Rechnern.** `:placement` mit `:server`, `:each-viewer`, `:local`, `:local-predicted` (lokale Overlay-Island für sofortiges Feedback, nie maßgeblich), `{:kind :sensor}` oder `{:node "…"}`. Die konkreten Rechner kommen aus der Venue. Ein Prozess pro GPU trägt alle Islands dieses Rechners.

**Platzierung auf CPU und GPU** pro Node bzw. Teilgraph, nicht pro Island. Regeln in dieser Reihenfolge: Fähigkeit des Nodes → Lage der Daten → Transferkosten (Readback kostet Frames und wird vermieden) → Rate und Größe (Uniform-Hoisting) → Hysterese. Manuell mit `:on :gpu | :cpu` an Node oder Region, `:compute :prefer-gpu | :prefer-cpu` an der Island. Die Platzierung ist Teil der Revision und auf allen Rechnern identisch; für `:exact` ist alles auf die CPU festgelegt. Der Compiler wählt pro Fähigkeitsprofil der Venue Ausweichpfade für fehlende Backend-Features.

## Replikation und Zeit

Alles, was auf den Zustand einer Island wirkt, ist ein Eintrag im Log; daraus folgen Replay, Aufzeichnung, Bake, Late Join und Failover. Auf einem einzelnen Rechner ist das Log ein lokales Journal im selben Format.

**Das Log**

| Ebene | Eintrag | Kompiliert neu |
| --- | --- | --- |
| Struktur | `(revision 43 :hash … :at-tick N)` | ja |
| Werte | Werteintrag (`set-pin`, Preset-, Cue-, Kalibrierwerte) | nein |
| Bedienung | Event (GO, Recall, Safe, Take) | nein |
| Inhalte | Aktivierung zu Tick N | nein |
| Bereitschaft | `(ready :asset X :at-tick N)` | nein |

Datagramme gibt es nur auf dem Weg zum Server; maßgeblich ist, was der Server ins Log schreibt. Kontinuierliche Werte laufen über `fit-curve`. Die Patch-Datei ist eine Ansicht des Logs. Die bedienende Person sieht eigene Werte sofort lokal. Einzige Ausnahme ist die Ausgangsstufe (siehe Raum und Ausgabe).

**Determinismus-Klassen**

| `:replicate` | Erlaubt | Garantie |
| --- | --- | --- |
| `:exact` | nur CPU, mit eigener deterministischer Mathematik | bitgleich; Cues, Presets, Arbitration, Kurven, Striche als Daten |
| `:visual` | GPU-Float | gleich aussehend, regelmäßig neu verankert (`:reanchor {:every t :from :sender}`) |
| `:authoritative` | ein Knoten simuliert, Zustand wird gestreamt | exakt |

Abweichungen zwischen Replikaten entstehen nur in GPU-Zustand mit Rückkopplung (Simulationen, Feedback-Texturen). Reine Render-Funktionen aus `:exact`-Daten, etwa die Leinwand als Funktion der Striche, sehen auf allen Rechnern gleich aus. `check` meldet `:exact` an einer Island mit GPU-Zustand als Fehler.

In Blend-Zonen aus Beamern verschiedener Viewer kann `:visual` als Doppelbild sichtbar werden; das Venue-Modell warnt. Abhilfe sind Neuverankerung an Cues, eine autoritative Island oder beide Ausgänge an einer GPU.

**Hygiene.** Was pro Replikat verschieden sein kann, wirkt nur als Log-Eintrag: Assets erst ab `(ready …)`, Readbacks nur mit festem Versatz `(readback x :offset k)`, Warm-up „mit dem, was bereit ist“ nur in lokalen Islands, Fehler nur auf einem Replikat führen in `:exact` zur Heilung statt zu lokalem Halten. Ops mit `:local-variance` sind in `:exact` verboten.

**Zeit.** Show-Zeit ist ganzzahlig: 254.016.000.000 Ticks pro Sekunde (2¹²·3⁴·5⁶·7²). Absolute Zeit ist `ShowTime` mit 128 Bit, Dauern und relative Zeiten haben 64 Bit. Exakt sind damit alle üblichen Videoraten einschließlich NTSC und alle Audioraten von 44,1 bis 192 kHz. Alle replizierten Islands teilen die Show-Zeit aus dem Log; Tick k einer Island mit f Hz liegt bei ⌊k · 254.016.000.000 / f⌋ Ticks. Geht f nicht auf, etwa bei 165 Hz, wechseln die Abstände ganzzahlig, und die Rate bleibt über die Zeit exakt und deterministisch. Auf `f32` reduzieren erst `phase`, `lfo` oder der Upload in Uniforms.

**Zustellung zwischen Islands**

Jede Nachricht erreicht den ersten Tick des Empfängers, dessen Show-Zeit nach der Sendezeit liegt. Nachrichten von anderen Rechnern, Actors und Geräten laufen dazu über den Server in einen versiegelten Tick. Die Sendezeit bleibt Datenfeld (`:at`), etwa um einen Beat innerhalb des Frames zu platzieren oder zu interpolieren; mehrere Nachrichten pro Empfänger-Tick kommen als geordnete Liste.

Ordnung innerhalb eines Ticks: zuerst Nachrichten über den Server nach Server-Sequenz, dann Nachrichten anderer Islands nach Island-ID des Senders und Sendereihenfolge. Zwischen zwei Islands liegt immer mindestens ein Empfänger-Tick, Schleifen ohne Verzögerung gibt es nicht. Logik, die unmittelbar aufeinander reagieren muss, gehört in eine Island; Islands trennen Raten und Rechner, keine Logikschritte.

**Versiegeln.** Der Server schließt Tick N nach `:seal-after`; spätere Inputs gehen in den nächsten Tick. Nachrichten tragen Watermarks („versiegelt bis N“), Heartbeats halten sie ohne Inhalt aktuell. Viewer rechnen nur versiegelte Ticks und halten sonst an; leere Ticks stehen nicht im Log.

**Revisionen** in zwei Phasen: Der Server kompiliert gegen das Fähigkeitsprofil der Venue und verteilt naga-Backend-Code per Hash; Viewer erzeugen Pipelines auf Worker-Threads und melden bereit; dann Wechsel am Tick N. State-Übernahme über IDs, Migrationen deterministisch. Strukturen in lokalen Islands kompilieren nur lokal; der eigene Desktop zeigt neue Revisionen sofort in einem Fork. `:ready-timeout`: im Show-Modus kein Wechsel ohne alle Viewer, in der Probe Wechsel und Late Join des Nachzüglers.

**Seek, Late Join, Snapshots**

| `:on-seek` | Verhalten |
| --- | --- |
| `:continue` | Simulation behält ihren Zustand |
| `:reset` | Neustart am Anfang der Section |
| `:resimulate` | exakt nachrechnen aus dem Log ab Snapshot, im Hintergrund, dann einblenden; über `:max` Fallback auf `:reset` |

Snapshots macht jeder Viewer lokal (`:snapshot {:at :sections :every t}`). `(snapshot :at T)` erzeugt einen konsistenten Schnitt aller Islands inklusive unterwegs befindlicher Nachrichten. Late Join holt Artefakte, Snapshot in geprüften Stücken und Log.

**Prüfen und heilen (`:exact`).** `:verify {:every t :heal :auto}`: inkrementeller Zustands-Hash pro Replikat; der Server rechnet `:exact`-Islands mit; maßgeblich ist die Mehrheit. Die Minderheit holt einen Snapshot und rechnet nach. Hash-Ringpuffer und binäre Suche finden den ersten abweichenden Tick, ein Diff zeigt den Node. `:visual` optional mit `:verify :coarse`.

**Rechenbudget.** Simulation geht vor Bildqualität; `:max-catchup` zum Aufholen; dauerhaft überlastete `:visual`-Viewer folgen nur den Verankerungen (`:on-overload :follow-anchors`). Preflight misst Kosten pro Viewer.

**Determinismus-Regeln für `:exact`:** deterministische Maps (keine HashMap-Iteration im Zustand), feste Reduktionsreihenfolge, feste SIMD-Breite, eigene libm mit fester Version, kanonische NaNs, Zeit und Zufall nur aus dem Log. Durchgesetzt über `:deterministic`, einen Lint und CI-Vergleich der Hashes auf x86, ARM und WASM.

## Fehlermodell

Ein Fehler hält nie den Frame an: Islands behalten den letzten guten Wert und machen den Fehler sichtbar, Actors stürzen ab und werden neu gestartet, erwartbare Fehler sind `Result`-Werte.

**Islands**

| Status | Ausgang | Anzeige |
| --- | --- | --- |
| Error | letzter guter Wert (`:on-error :keep`) | Node rot, Diagnose mit Fix |
| Pending | Platzhalter (Default oder `:pending-value`) | Ladeanzeige |
| Nachfolger | rechnen mit dem gehaltenen Wert weiter | gestrichelter Rand mit Herkunft |

- `:on-error :keep` (Standard), `:default`, `:propagate`; in Populationen pro Element, zusätzlich `:skip`.
- `defprocess`-State wird bei einem Fehler im Tick nicht committet. GPU-State ist dazu standardmäßig doppelt gepuffert (Ping-Pong, der Wechsel ist der Commit); `:in-place` nur ausdrücklich, dann setzt ein Fehler den Process über den letzten Snapshot zurück.
- GPU-Fehler bei der Pipeline-Erzeugung fallen vor dem Revisionswechsel auf. Laufzeitfehler der GPU sind späte Fehler: Die Island rollt auf ihren letzten guten Zustand zurück. Bounds-Checks lassen Zugriffe außerhalb von Buffern 0 bzw. geklemmte Werte lesen. *Device Lost* führt zur Wiederherstellung des Devices aus Pipeline-Cache und lokalem Snapshot.
- `:nan-guard` (Standard an) ersetzt beim Commit von State NaN und Inf durch den alten Wert; in `:develop` und `:rehearsal` zählt er mit und meldet die Quelle. `:nan-guard :off` pro Process.
- Panics in nativen Nodes werden abgefangen; bei Wiederholung wird der Node-State zurückgesetzt. Wiederholte Fehler sind eine Diagnose mit Zähler. Kompilierfehler lassen die letzte gute Revision laufen.
- Diagnosen erscheinen in Presence, auch aus der Ferne.

**Actors:** „let it crash“; Details im Abschnitt Actors.

**Result**

```lisp
(defenum LoadError [(not-found (path Text)) (bad-format (reason Text))])
(defop load-slide [(path Text)] -> (out (Result Image LoadError)) …)
(match (load-slide p)
  (ok img)            (show img)
  (err (not-found _)) (show placeholder)
  (err e)             (show-error e))
```

`(Result v e)` und `(Option v)` aus der Standardbibliothek; Fehlertypen als `defenum`; Vollständigkeit wird geprüft; `unwrap-or`, `try` (wie `?` in Rust), `map`, `and-then`. `(catch expr)` macht aus einem Slot-Fehler ein `Result`, `(raise e)` umgekehrt. Kein `Result` in Shader-Code in v0.

## Actors

Ein Handler bekommt Zustand und Nachricht und gibt den neuen Zustand zurück, wie bei GenServer in Elixir; es gibt keine Mutation. Die Laufzeit ist eine eigene, schlanke Umsetzung auf tokio mit OTP-Semantik, Aufzeichnung jeder Nachricht und Observer-Daten.

```lisp
(defmessages ContentMsgs
  (Publish (playlist Playlist))
  (Get -> Playlist)
  (Revert))

(defactor ContentStore :messages ContentMsgs
  :state [(current Playlist (empty-playlist)) (history (List Playlist) [])]
  (on :init        (state :current (load-from-store)))
  (on (Publish p)  (state :current p :history (cons current history)))
  (on (Get) :reply current)
  (on :every 60.0  (persist current)))

(defsupervisor Inputs :strategy :one-for-one :max-restarts 5 :within 10.0
  (child Tablet :restart :permanent :backoff [0.5 5.0]
                :on-exit (send-to Painting :strokes StrokeAbort)))
```

- `:state` wie Pins; `(state :feld wert …)` ändert nur die genannten Felder. Handler sind testbar und über ein Nachrichten-Log nachvollziehbar.
- `send` (ohne Warten) und `call` mit `:timeout` (liefert `Result`). Islands warten nie: `call` aus einer Island ist ein Typfehler; Antworten kommen über Ports.
- Die Mailbox nimmt genau die Nachrichten aus `defmessages` an; Handler und Sender werden auf Vollständigkeit geprüft. Timer `(on :every t …)`, `(after t …)`. `defbehaviour` legt Pflicht-Handler fest (z. B. `Device`: `:init`, `:device-lost`, `:shutdown`).
- Erlaubt: reine Ops (auf der CPU), asynchrones I/O, lange Rechnungen über `(task … :reply-to self)`. Nicht erlaubt: `defprocess` und direkte GPU-Arbeit (Auftrag an einen Stream). Handler über etwa 50 ms erzeugen eine Diagnose. Kein Determinismus verlangt; Wirkungen auf Islands kommen nur über das Log.
- **Supervision:** Strategien `:one-for-one`, `:one-for-all`, `:rest-for-one`; Neustart-Arten `:permanent`, `:transient`, `:temporary`; `:max-restarts` in `:within` mit Eskalation; `:backoff`. State geht beim Absturz verloren; wertvoller Zustand gehört in Content-Store oder Log. `:on-exit` benachrichtigt Abonnenten. An der Island-Grenze `:on-unavailable :drop` (Standard) oder `:buffer n`. Ganz oben eskaliert nichts in eine Island, sondern wird Diagnose bzw. Alarm. `dynamic-supervisor`, Registry, Topics und Presence ergänzen.
- **Platzierung:** standardmäßig auf dem Server, Device-Actors auf dem Rechner ihres Geräts.
- **Editor:** innen wie ein Process mit State-Pins oben und unten, jeder `on`-Handler als Region von (State, Nachricht) zu (neuer State, Effekte); `defmessages` mit Tabellen-Editor. Außen die System-Ansicht mit Islands, Actors, Streams und Supervisors nach Rechner, Nachrichtenwegen (intern durchgezogen, extern gestrichelt), Live-Observer und Sequenzdiagramm.

## Streams

Streams transportieren Ströme, die für Nachrichten zu groß oder zu kontinuierlich sind (Video, Kamera, Audio, NDI, Tiefenbilder, Aufzeichnung); sie sind nachfragegetrieben wie Membrane, Formate werden wie Caps in GStreamer ausgehandelt.

```lisp
(defstream StageCam
  (ndi-source "STAGE-CAM")
  |> (upload)
  |> (color-convert :to :linear-rec709)
  |> (tee
       [:buffer 2 :on-full :drop-oldest
        (scale [1920 1080]) |> (to-island World :port :cam :sync :nearest-pts :delay 0.040)]
       [:buffer 120 :on-full :block
        (encode :h265 :hw) |> (record "takes/cam-{date}.mp4")])
  :latency-budget 0.060
  :supervisor {:restart :permanent :backoff [0.5 5.0]})
```

**Stages und Formate**

- Quellen (NDI, Kamera, Datei, Audio, `tap`), Transformationen (Decode, Upload, Konvertierung, Skalierung, Shader, ML), Senken (Island-Port, NDI-Ausgang, Datei, Stream).
- `|>` verkettet, `tee` verzweigt, `merge` führt zusammen (`:mix`, `:switch`, `:interleave`).
- Stream-Typen wie `(Video :nv12 :gpu [3840 2160] 50)` oder `(Audio :f32 48000 2)`; unvollständige Angaben werden ausgehandelt; fehlende Zwischenschritte sind Fehler mit Fix.
- Eigene Stages als `#[stage]` in Rust, als WASM-Komponente oder aus reinen Ops pro Frame.

**Videoformate**

| Quelle | Weg |
| --- | --- |
| Clips für die Show | HAP (HAP, Alpha, Q, R): Snappy auf der CPU, BC-Texturen direkt auf die GPU; framegenau, deterministisch |
| Live-Streams, IP-Kameras | H.264 bzw. HEVC per Hardware-Decode, sonst ffmpeg bzw. GStreamer |
| NDI | CPU-Frames, einmal hochladen |
| Aufzeichnung | Hardware-Encode |

Beim Import in Projekt oder Content-Store werden Videos im Hintergrund nach HAP gewandelt.

**Back-Pressure und Timing**

- Jede Stage meldet Nachfrage stromaufwärts. Live-Quellen: `:on-full :drop-oldest` (Standard, Puffer 1–3), `:drop-newest`; Dateien und Aufzeichnung: `:block`. `tee` entkoppelt seine Zweige.
- Frames tragen Präsentationszeiten der Quelle, umgerechnet in Show-Zeit. Übergabe an Islands mit `:sync :latest` (Standard) oder `:nearest-pts`; `:delay` für Abgleich.
- `:latency-budget` erzeugt Diagnosen; der Observer zeigt Zeit, Füllstand und verworfene Frames pro Stage. Streams werden überwacht wie Actors.

**GPU, Platzierung, Aufzeichnung**

- Der Stream-Typ sagt, ob ein Frame auf CPU oder GPU liegt; Hochladen wird eingefügt, Zurückladen erzeugt eine Diagnose. Zero-Copy bei Hardware-Decode und Übergabe auf derselben GPU.
- In replizierten Islands sind Medien `(MediaRef T)`: Ins Log kommt nur der Verweis, und ein `MediaRef` darf nur an Render-Ops gehen, nie in Zahlen oder Zustand (außer mit `:accept-divergence`).
- Streams laufen bei Quelle oder Senke (`:placement`); über das Netz gehen komprimierte Ströme (NDI, SRT).
- `record` speichert die Zuordnung Tick ↔ Zeitstempel für synchrones Replay. Im Bake laufen Streams nicht in Echtzeit: Quellen aus Dateien, Uhr aus dem Log, `:drop` wird zu `:block`.

## Generatoren und eingebaute Engines

Es gibt keine Nutzer-Makros: Metaprogrammierung geschieht zur Edit-Zeit über Generatoren, Show-Werkzeuge sind Daten für feste Laufzeit-Engines.

**Generatoren und Gesten.** `defgenerator` erzeugt einmalig ein Delta; das Ergebnis gehört danach dem Menschen. Mit `:input (selection …)` wird daraus eine Geste bzw. ein Refactoring.

```lisp
(defgenerator wrap-in-for-each
  :doc     "Umschließt die Auswahl mit einer for-each-Region"
  :input   (selection :nodes)
  :gesture {:menu "Region/For-Each" :key "Ctrl+Shift+F"}
  [sel (key Keyword :index)]
  (edit (add-region (for-each :key key) :as loop :around sel)))
```

Jeder Generator ist automatisch Editor-Geste, MCP-Tool (Schema aus der Signatur) und REPL- bzw. Showbook-Befehl. Das Journal speichert Aufruf und resultierendes Delta; Undo ist ein Schritt.

**Eingebaute Engines.** Sechs Show-Werkzeuge sind Daten, die eingebaute Engines zur Laufzeit interpretieren. Cues, Presets, Keys oder Zustände anlegen ist eine Wertänderung im Log, kein Compile. Kompiliert wird nur neue Struktur, etwa eine Szene, die ein Cue zum ersten Mal referenziert.

Unter den sechs Formen liegen drei Kerne. Journal, Replikation, Seek, Morph und `why` gibt es pro Kern genau einmal; weitere Engines gibt es nicht.

- **Wertesätze:** benannte Sätze von Control-Werten mit Morph zwischen ihnen.
- **Zustandsgraph:** Zustände mit einem Wertesatz als Inhalt, Übergänge mit Auslöser, Bedingung und Fade; hierarchisch mit `(all …)`, `(sequence …)`, `(random …)`.
- **Zeitachse:** Spuren mit Keys und Intervallen, Auswertung bei Zeit t, Events an Grenzen; die Achse ist Show-Zeit bzw. Timecode oder Kalenderzeit mit Wiederholung, Zeitzone und Sommerzeit.

| Form | Kern | Editor | Bedienung |
| --- | --- | --- | --- |
| `cues` | Zustandsgraph, linear, GO als Übergang; Tracking speichert nur Änderungen zum Vorgänger | Cue-Liste mit Tracking-Tabelle | GO, Back, Jump, Skip, Undo GO, Pause/Resume, Rate |
| `state-machine` | Zustandsgraph mit beliebigen Übergängen | Zustandsdiagramm | Zustand erzwingen, Event auslösen |
| `presets` | Wertesätze | Raster mit Vorschaubildern, Werte-Diff | Store, Update, Recall, Blend |
| `timeline` | Zeitachse über Show-Zeit | Spuren, Keyframes, Kurven, Clips, Marker | Scrubben, Loop, Takt aus Clock oder Timecode |
| `schedule` | Zeitachse über Kalenderzeit mit Intervall-Generatoren | Kalender | Regeln, Ausnahmen, Wartungsfenster |
| `bindings` | eigene Tabelle Eingang → Ziel, Beiträge auf `:live` | Tabelle, Controller-Abbild (`defdesk`) | Learn, Seiten, Soft-Takeover |

Der Morph zwischen zwei Cues ist derselbe wie zwischen zwei Presets; ein Preset ist direkt als Cue-Inhalt nutzbar.

- Stabile IDs für Cues, Presets, Keys und Zustände; Diagnosen in Begriffen der Engine.
- Editoren bearbeiten die Daten über Deltas; Undo, Journal, git, Zusammenarbeit und LLM-Zugriff gelten automatisch.
- Engines verschachteln sich (ein Cue startet eine Timeline, ein Zustand enthält Cues).
- *Detach* ist ein Generator, der aus Engine-Daten normalen Graph macht.

## Werte im Live-Betrieb: Controls, Arbitration, Presets, Programmer

Jeder steuerbare Wert wird pro Tick aus Beiträgen mit Priorität bestimmt, deterministisch in `:exact`; `why` zeigt jederzeit, welche Quelle mit welchem Wert gewinnt.

**Controls und Signale**

```lisp
(defsignal crowd-energy
  :doc "Bewegungsenergie aller Besucher" :unit :normalized :range [0 1]
  :from (|> (port Tracking :bodies) (reduce :by :all :with (mean (speed)))
            (normalize :p95 30.0) (fit-curve)))

(defcontrol intensity :range [0 1] :combine :htp :release 1.0
  :automation {:source rec :mode :touch :takeover 1.5 :release 3.0})
```

`defsignal` ist eine benannte, reduzierte Eingangsgröße mit Einheit und Bereich (adaptive Normalisierung); `defcontrol` ein Makro-Control mit Bereich, Kombinationsregel, Release-Zeit und optionaler Automation.

**Arbitration.** Alle Quellen sind Beiträge mit einer Priorität und einer Art, absolut oder relativ: Cue-Stacks, Timelines, Modulatoren, Bindings, abgespielte Aufzeichnungen, Programmer. Pro Tick und Control gilt eine Regel:

1. Unter den absoluten Beiträgen gewinnt die höchste Priorität. Innerhalb dieser Priorität entscheidet die Kombination des Controls; bei `:ltp` gewinnt, was zuletzt aktiviert wurde.
2. Relative Beiträge mit gleicher oder höherer Priorität addieren sich darauf; niedrigere entfallen.
3. `:limit` und `:slew` filtern am Ende, hinter allem.

Ohne absoluten Beitrag gilt `:base`. Die Stufen sind benannte Prioritäten der Bibliothek; Zahlen sind erlaubt, ein Lint warnt, wenn ein Playback über `:live` liegt.

| `:level` | Priorität | Quelle |
| --- | --- | --- |
| `:base` | 0 | Patch-Werte und Defaults-Kaskade |
| Playbacks | 1–899, Standard 100 | Cue-Stacks, Timelines, Bindings von Sensoren, Aufzeichnungen |
| `:live` | 900 | Programmer und Hände, pro Person |
| `:park` | 950 | eingefrorene Werte |
| `:override` | 1000 | oberste Stufe, z. B. für einen Panic-Cue der Bibliothek |

- Kombination pro Control unter den absoluten Beiträgen der höchsten Priorität: `:ltp` (Standard), `:htp`, `:mul` (Master, VCA), `:or` (Mute-Gruppen), `:blend`.
- Eine Hand auf `:live` ersetzt Playbacks absolut; ein Modulator, der auch über der Hand wirken soll, bekommt eine Priorität ab 900.
- Release morpht mit `:release` zum Ergebnis darunter; es springt nie etwas.
- `safe` nimmt einen Parameter von diskreten Recalls aus (Cues, Presets, Schedule, Follow Actions); der verdeckte Wert wird weiter geschrieben, `unsafe` morpht zum aktuellen Stand. `park` setzt einen absoluten Beitrag auf `:park` mit dem aktuellen Wert; darunter rechnet alles weiter.
- **Ownership:** Parameter ohne Owner sind gemeinsam. Recalls anderer Personen lassen fremde Parameter aus, außer `:include-owned`. Auf `:live` gewinnt bei gleichzeitigem Zugriff der Owner. `(hand-over p :to role)` übergibt im Betrieb.

**Automation** gegen eine Aufzeichnung: `:read`, `:touch` (Hand gilt, solange berührt), `:latch` (bis Freigabe), `:write` (neuer Take). Aufgezeichnet werden Inputs; aufgezeichnete und Live-Inputs existieren nebeneinander.

**Presets**

```lisp
(presets Look :scope [wind palette grain camera]
  (preset :calm  {:palette Palettes/blue :wind 0.2})
  (preset :storm {:palette (warm-gradient (select stage/leds :order-by :x)) :wind 0.9}))
(recall Look :storm :only [:palette])
(blend Look {:calm 0.3 :storm 0.7})
(cook Look :storm)
```

- **Referenz ist Standard**, `:hard` für Kopien, *Relink* zurück. Der Editor zeigt die Verwendung; *Update* fragt bei Mehrfachverwendung. Live-Änderungen morphen mit `:update-fade`. Keine Zyklen.
- **Recipes:** Preset-Werte dürfen Ausdrücke sein; `cook` friert das Ergebnis sichtbar ein.
- **Scopes:** wirksam = Show-Scope ∩ Preset-Scope ∩ Aufruf-Scope − Safes − Parameter anderer Personen. Scopes sind Struktur, Safes Bedienung.
- **Morph:** Interpolation nach Typ, `:snap` für Diskretes, Attribut-Timing, Start aus dem aktuellen Zustand, Blend mehrerer Presets, Live-Eingriff hat Vorrang.

**Programmer** ist `:live` pro Person.

|  | gehalten | gesetzt |
| --- | --- | --- |
| Wie | Hand am Fader, Stift, Touch | Wert eingeben, Preset oder `spread` auf eine Auswahl |
| Bleibt | solange berührt bzw. bis Freigabe | bis *Clear* |

- *Clear* für alles, die Auswahl oder einen Parameter, immer mit Morph; *Freeze* hält einen Programmer fest.
- ***Update*** schreibt pro Wert in seine Herkunft (Palette, Cue, Timeline-Key); in der Probe ist die Herkunft Standard, im Show-Modus „nur hier“, bei Tracking-Cues also cue-only. ***Store*** legt Neues an. Beides sind Wertänderungen ohne Compile; im Show-Modus auf dem Live-Branch mit automatischem Commit und Nachlese. Der Programmer überlebt einen Failover.

## Selektion und spread

Eine Selektion ist ein Wert: eine geordnete Menge von Elementen einer Population (Kacheln, Beamer, Avatare, Emitter, Layer, Lautsprecher). `spread` verteilt darüber Werte, Zeiten oder Phasen.

```lisp
(defgroup leds-front
  (select stage/leds :where (= (wall) :front) :order-by :x))
(preset :wave {:hue (spread leds-front :from 0.55 :to 0.95)})
(cue :ripple (recall Look :wave) :fade 2.0
     :delay (spread leds-front 0.0 1.5 :from :center))
(spread visitors 0.0 1.5 :by (radial stage/center))
(let sel (|> leds-front (grid :block 2 :wings 2)))
```

- **Dynamisch ist Standard:** `select` wird jeden Tick neu ausgewertet. Elemente brauchen eine stabile ID (`:key`); ändert sich die Menge, morphen bekannte Elemente, neue blenden ein, gehende aus. `freeze-selection` erzeugt einen markierten Snapshot für ein festes Rig.
- **Gruppen und Live-Auswahl:** `defgroup` ist Struktur. Die Live-Auswahl entsteht durch Tippen, Lasso oder Rechteck in Previz, Desk oder Tablet, ist pro Person und ein Bedien-Event; `(selection :animator)` liefert sie, `store-group` macht daraus ein `defgroup`. Highlight zeigt die Auswahl als Overlay. Das LLM bekommt sie als `selection://current`.
- **Grid-Operationen:** `:block`, `:group`, `:wings`, `:shuffle` (mit Seed), X/Y/Z.
- **Verteilung** nach Reihenfolge (Standard) oder mit `:by` nach Raum: `(axis :x)`, `(radial p)`, `(field tex)`; Positionen aus der Venue bzw. dem Tracking. Gilt auch für Zeiten und Phasen.
- **GPU:** `spread` über Populationen ist ein Compute-Pass; in `:exact` auf der CPU.

## Zeit und Auslösung: Cues, Clocks, Modulatoren, Timecode

Alle Auslösungen sind Bedien-Events im Log, werden in Ticks ausgeführt und sind im Replay identisch.

**Cues**

```lisp
(cues Main :background true
  (cue :intro   (recall Look :calm) :fade 4.0 :pre-wait 1.0)
  (cue :rise    (start tl-rise)     :after-start 2.0)
  (cue :storm   (recall Look :storm) :fade 3.0 :after-end)
  (cue :hold    (start tl-wait :loop true))
  (cue :release (devamp tl-wait) (fade tl-wait :opacity 0 :over 2.0 :then :stop))
  (cue :finale  (all (scene-c) (start StageCam) (recall Light :warm))))
(cues Moods :owner :painter …)
(cues Hits  :priority 200 :on-override :release …)
```

- **Tracking ist Standard:** Ein Cue speichert Änderungen, alles andere läuft weiter; `:cue-only`, `:block`, `:assert`. Szenenwechsel setzen immer den ganzen Zustand. Jump berechnet den getrackten Zustand exakt. Der Editor zeigt eine Tracking-Tabelle.
- **Stacks** sind Playbacks: `:priority`, `:background`, `:on-override :persist | :release`, `(release Stack :fade t)`.
- **Verkettung:** `:pre-wait`, `:after-start n` (Auto-Continue), `:after-end` (Auto-Follow), `:at (before-end x t)`.
- **Aktionen:** `start`, `stop`, `pause`, `load`, `devamp`, `fade`, `send`, `arm` / `disarm`; Gruppen `(all …)`, `(sequence …)`, `(random :seed n …)`; `:retrigger`, `:exclusive`.
- **Bedienung:** aktueller und nächster Cue (`set-next`); GO startet vom aktuellen Zwischenzustand; Back mit `:back-fade`; Jump; Skip; Undo GO (Zustand vor dem letzten GO, ausgelöste Ketten stoppen); `pause` / `resume` des Stacks; Rate.
- `(cue :finale (scene-c) :fade 4.0)` ist ein `take` auf dem Standard-Bus.

**Clocks**

```lisp
(defclock Music
  :source (prefer (link) (midi-clock "DJM-900") (tap))
  :meter [4 4] :default-bpm 120 :on-loss :freewheel)
```

Die Taktposition ist eine Kurve; der Quell-Actor sendet nur Segmente bei Änderung. Quellen: intern, Tap, Ableton Link (über einen separaten Prozess), MIDI Clock, Beat-Tracking als `defsignal`. Fallback-Kette mit Freewheel; Tap, Nudge, Tempo-Fader; mehrere Clocks; Timelines laufen mit `:clock`.

**Quantisierung** für alle Auslöser: `:quantize :none | :beat | :bar | [n :bars] | :1/8`, Default aus der Kaskade. Im Log stehen Druck- und Ziel-Tick; wartende Auslöser blinken. `:grace` führt knapp zu späte Drücke sofort und phasenrichtig aus. Zeiten in Beats folgen dem Tempo. `:legato` übernimmt die Abspielposition. Tastenmodi `:trigger`, `:gate`, `:toggle`, `:repeat`.

**Modulatoren** sind geloopte Kurven auf einer Clock:

```lisp
(defmodulator pulse
  :shape (steps [0 1 0.3 1] :transition :smooth)
  :clock Music :period [1 :bar] :mode :relative :depth 0.2)
(modulate brightness pulse :on leds-front
  :phase (spread leds-front 0 1 :wings 2) :fade-in [2 :beats])
```

`:relative` addiert auf den absoluten Gewinner, wenn seine Priorität mindestens so hoch ist; `:absolute` konkurriert wie ein Playback. Tiefe, Rate und Form sind Werte und morphbar.

**Follow Actions:** `:follow {:after [8 :bars] :actions [[0.6 :next] [0.3 :again] [0.1 (jump :storm)]]}` mit Seed im Log; `:after-end` ist `[[1.0 :next]]`. `(follow-actions :off)` hält alle Automatiken an.

**Timecode**

```lisp
(deftimecode FOH
  :source (ltc "in-3") :fps 25 :offset "-00:59:30:00"
  :on-dropout {:freewheel 2.0 :then :pause}
  :on-relock  {:slew-below 1.0 :max-rate 0.05}
  :on-jump    :seek)
```

- Jitter wird an der Quelle geglättet; kleine Abweichungen holen sanft auf, große springen; `:seek` berechnet Cues und Timeline exakt, Simulationen folgen `:on-seek`.
- Stack-Modi `:manual`, `:timecode`, `:timecode-override`.
- Timeline-Zeit folgt dem Timecode, Weltzeit läuft weiter.
- 24, 25, 29,97 DF, 30 fps; Offset.

## Eingaben und Bedienoberflächen

Kontinuierliche Inputs werden an der Quelle zu Kurven reduziert, bevor sie ins Log gehen; Geräte laufen als Device-Actors, das eigene Feedback zeichnet eine lokale Overlay-Island sofort.

**fit-curve**

```lisp
(defactor Tablet :behaviour Device :placement {:kind :desktop :device "huion-julia"}
  (on (Samples batch)
      (|> batch
          (one-euro :min-cutoff 1.0 :beta 0.007)
          (fit-curve :tolerance {:pos (canvas-px 0.25) :pressure 0.02 :tilt 0.5}
                     :corners :detect)
          (send-to Painting :strokes))))
```

- **Commit und Tail:** fertige Segmente gehen mit `:all` ins Log, das offene letzte Stück mit `:latest`, jeden Tick ersetzt. Das Replay ist identisch.
- Zeit ist Kurvenparameter; Toleranz pro Dimension im Raum des Canvas; Ecken werden C0 getrennt; Glättung vor dem Fit; Stift auf/ab bleiben diskrete Events.
- Defaults pro Input-Typ über Instanzen (`FitCurve PenSample`, `FitCurve FaderSample`), überschreibbar über die Kaskade.
- Standard für Stifte, Touch, Fader, Encoder, IMU, Mocap, Gamepads; nicht für diskrete Events und dichte Medien. Lint bei ungefitteten hochratigen Inputs in replizierten Islands.
- Gefittete Inputs haben den Typ `Curve T` und werden ohne Umwandlung zu Timeline-Spuren.

**Geräte an Desktops.** Auf dem Rechner einer Performerin laufen zusammen: ein Device-Actor für das Gerät, eine Overlay-Island mit `:local-predicted`, die den eigenen Strich sofort zeichnet, die replizierte Welt und eine Render-Island für den eigenen Bildschirm (Ausgang `:performer`, ohne Delay, mit Late Latching). Sobald ein Segment in der Welt angekommen ist, nimmt das Overlay sein Stück zurück. Eine Wand-Previz als Overlay zeigt, wo der Strich auf der Wand landet.

**Stiftschicht.** Stifteingaben laufen über eine eigene, dünne Schicht pro Plattform, damit keine Zwischenpunkte verloren gehen: Windows Ink über `WM_POINTER` mit Pointer-History oder WinTab, macOS über NSEvent, Linux über libinput. Zeitstempel kommen vom Betriebssystem.

**Bindings und Controller**

```lisp
(defdesk Desk :device (mcu "X-Touch")
  (page :look (fader 1 intensity) (fader 2 wind) (encoder 1 (hue palette)))
  (page :cues (fader 1 (stack-level Main)) (button 1 (go Main)) (button 2 (back Main))))

(bindings
  (bind (fader Desk 1) <-> intensity :touch :live :feedback :effective)
  (bind (midi :cc 21)  -> (blend Look :calm :storm))
  (bind crowd-energy   -> intensity :curve :ease-in)
  (bind (fader Desk 9) -> (output-master :wall)))
```

- MIDI, OSC, Gamepad, Stream Deck; *Learn*; Kurve, Bereich, Soft-Takeover; pro Person bzw. UI. Netz-Eingänge müssen in der Venue deklariert sein.
- **Motorisierte Touch-Fader:** Berührung aktiviert `:live`; Bewegung während Berührung ist Live-Input; der Motor folgt sonst dem wirksamen Wert. Eingaben zählen nur bei Berührung; 14 Bit als Standard; Feedback mit begrenzter Rate, Slew, Deadband; Seitenwechsel fährt die Motoren.

**Schutz gegen Fehlbedienung**

- An der Quelle: `:debounce`, `:rearm :key-up`, `:min-interval`.
- `:guard` mit `:hold`, `:arm`, `:confirm` für folgenschwere Aktionen.
- Touch-Sperre pro UI (`:lock {:allow […]}`), `:deadband` für Fader, Farben pro Stack, nächster Cue auf dem Scribble-Strip.
- Schnelles Rückgängigmachen (Undo GO) vor Verhindern; Ausgangsstufe und `:override` werden nie geschützt.

## Vorschau, Übergänge und Komposition

Ein Fork verändert eine Kopie, ein Bus wählt eine Quelle aus, `compose` schichtet viele Quellen; alle drei lassen sich kombinieren.

**Fork**

```lisp
(fork World :as blind :mode :follow :placement :local
  :quality {:scale 0.5 :tick (hz 60)} :effects :blocked)
(in blind (go Main))
(apply blind :only [#p5kx2m #q2bn7d] :fade 2.0 :quantize :bar)
(discard blind)
```

- Start mit dem Zustand bei Tick N; Modi `:follow` (gleiche Live-Inputs), `:frozen` (Zeit steht), `:ahead` (Zustand nach dem nächsten GO).
- Effekte nach außen gesperrt und nur aufgezeichnet; Ausgabe auf Regie-Monitor, Editor, Showbook oder Previz, nie auf Bühnenausgänge; eigener Zweig im Log.
- `apply` übernimmt die Deltas (Werte morphen, Struktur per Hot-Swap), auch teilweise; Dreiwege-Merge über IDs; `discard` bleibt im Journal.
- LLM-Vorschläge und lokale Vorschauen neuer Revisionen laufen in Forks; Varianten nebeneinander im Multiviewer.

**Bus**

```lisp
(defbus Scenes :sources [painting stage-cam storm-scene black]
  :transition {:type :mix :dur [2 :beats]} :warm :preview)
(preview Scenes storm-scene)
(take Scenes)
(cut Scenes)
```

Übergänge `:mix`, `:dip`, `:wipe` (mit `:by` wie bei `spread`), `:stinger`, eigene als `defop`. Unterscheiden sich Program und Preview nur in Werten, morpht `take`. `take` und `cut` sind quantisierbare Bedien-Events; mehrere Busse; Multiviewer mit Tally-Rahmen.

**Vorbereiten**

- **Warm-up:** Pipelines auf Worker-Threads, HAP- und Video-Preroll, Uploads, `:prewarm` für Simulationen, CMS-Inhalte. Ausgelöst für den nächsten Cue jedes Stacks, die Preview-Quelle, `:lookahead` auf Timeline und Schedule, `load`. Zustand `:cold → :loading → :warm → :live`; Budget nach Nähe. GO wird immer ausgeführt (`:max-wait`, sonst mit dem, was bereit ist – in replizierten Islands erst ab dem Bereit-Ereignis).
- **Move in Black:** `:prepare-hidden :early | :upon-go | :late | :off`. Unsichtbar heißt: Opacity 0, nicht auf Program, Layer aus, Fläche auf keinem Ausgang. Werte morphen unauffällig, Simulationen werden zurückgesetzt und vorgelaufen, Videos positioniert; `:live` bleibt unberührt.

**Tally:** Status `:program`, `:preview`, `:warm`, `:blind`, `:idle`; `(tally x)` liefert eine Menge. Genutzt für Rückmeldung (Tablet-Rand, Desk-LEDs, Multiviewer), Render-Budget über `:on-tally` (nie die Simulation replizierter Welten) und Verhalten über `on-tally :enter` / `:exit`.

**compose**

```lisp
(defcompose Program :space :linear-rec709 :format :rgba16f
  (layer :bg    (paper-texture) :blend :normal)
  (layer :paint painting        :blend :over)
  (layer :scene Scenes          :blend :over)
  (stack :fx :blend :add (layer :sparks sparks-scene) (layer :glow (bloom painting) :opacity 0.4))
  (tap :clean)
  (downstream :logo (logo-overlay) :opacity 0))
```

Reihenfolge ist Textreihenfolge; Mischmodi inklusive Alpha- und Luma-Key und eigenen Shadern; Ebenen-Parameter sind Controls; Downstream liegt hinter allen Bussen; `tap` für Aufzeichnung, Stream und NDI; Farbraum explizit, Ausgangstransformation pro Ausgang; pixelweise Schritte werden zu einem Kernel fusioniert.

## Raum und Ausgabe

Die Kette Fläche → Abbildung → Feed → Ausgang teilt sich zwischen Show und Venue: Die Show kennt logische Flächen und Gruppen, die Venue den echten Raum.

```lisp
;; Show
(defsurface :canvas  :aspect 16/9 :nominal [3840 2160] :content Program)
(defsurface :ceiling :aspect 3/1  :nominal [6000 2000] :content Sky)
(sync-group :wall [:canvas :ceiling] :delay :calibrate)

;; venues/augustinerkloster.venue
(defvenue Augustinerkloster
  :room    (import "kloster-scan.glb")
  :nodes   [(node "viewer-1" :kind :viewer :gpu :rtx-4080) (node "desk-julia" :kind :desktop)]
  :devices [(projector :pj-1 :model "PT-RZ120" :pos […] :rot […] :lens 1.2)
            (led-wall  :led-l :tiles [8 4] :pitch 2.6 :processor "Novastar-1")
            (pen-display :julia :model "Huion Kamvas")]
  :map     {:canvas  {:onto (mesh-surface "apse")  :by :uv}
            :ceiling {:onto (mesh-surface "vault") :by :projection}}
  :outputs [(output :pj-1  :node "viewer-1" :port "DP-1" :hz 60)
            (output :led-l :node "viewer-1" :port "DP-2" :hz 50)
            (output :julia :node "desk-julia" :class :performer)]
  :inputs  [(osc :port 9000 :from ["10.0.0.21"] :role :operator)])
```

- Abbildung über UVs, Projektion aus einem Blickpunkt oder Pixel-Map; Feeds pro Gerät mit Warp und Blend. Aus den Ausgängen folgt, welcher Rechner welche Render-Islands mit welchem Takt trägt. Das Fähigkeitsprofil der GPUs bestimmt Ausweichpfade und Fusion.
- Positionen für `spread :by`, Sichtbarkeit für Move in Black und die Farbtransformation pro Ausgang kommen aus der Venue.

**Synchronität und Latenz**

- Ausgänge einer `sync-group` haben einen gemeinsamen Presentation Delay, beim Soundcheck kalibriert und nur zwischen Szenen angepasst. Liegt die Gruppe an einer GPU, ist der Delay null. Ausgänge `:performer` gehören zu keiner Gruppe und haben keinen Delay.
- Jeder Ausgang zeigt den Zustand zum Zeitpunkt seiner nächsten Anzeige; Striche und reine Zeitfunktionen werden zum Display-Zeitpunkt ausgewertet, mit Late Latching.
- **Soft-Sync** über das Netz (gemeinsame Uhr über PTP bzw. NTP-artig) reicht für Beamer, auch in Blend-Zonen. Zusammenhängende LED-Flächen gehören an eine GPU oder an einen Prozessor mit Referenzeingang; sonst warnt die Venue. `:framelock` ist eine spätere Capability.
- Ton: bei Live-Band unverzögert, bei Zuspielung mit dem Delay der Bildgruppe.

**Ausgangsstufe.** Jeder Ausgang hat hinter dem Rendering eine Stufe mit `output-master`, `output-blackout`, `output-freeze` und Standbild. Sie wird direkt angesteuert, nicht über das Log (einzige Ausnahme, weil sie keinen Zustand verändert), wirkt auch ohne Server und wird für die Nachlese protokolliert. `:fallback` pro Ausgang (z. B. `[:last-frame 2.0 (still "notbild.png") :black]`) greift nur bei technischem Ausfall; ein Fallback-Prozess zeigt das Notbild hinter dem Hauptfenster.

**Previz** zeigt die Show im virtuellen Raum aus beliebigen Blickpunkten, mit Quelle `:live`, `:blind` oder `:replay`; Highlight und Solo als Overlays, auch auf der echten Bühne. **Projektionsstudie:** `(study venue :metric [:lux :px-per-mm :overlap :shadow])` als Heatmaps.

**Kalibrierung** gehört zur Venue: Lage und Objektiv, Warp-Gitter, gammakorrekte Blend-Masken, Farb- und Helligkeitsangleich, LED-Layout. Sie liegt auf der Werte-Ebene, ist im Show-Modus gesperrt und wird im Showbook mit Testbildern eingestellt.

**Import:** glTF/GLB, OBJ, Punktwolken (E57, PLY), GDTF, MVR (auch Export), Beamer-Datenbank, LED-Pixel-Maps als CSV.

## Betrieb, Rollen, Inhalte und Sicherheit

Ein Modus bündelt Rechte, Sperren und Prüfungen; alles Weitere für den Betrieb ist opt-in.

**Rechner und Personen.** Rechner haben eine Art (`:kind :server | :viewer | :desktop | :editor | :input | :sensor`), Personen eine Rolle (`:role :painter`, `:animator`, `:operator`, `:customer`, `:llm`). Rechte als Capabilities, einschränkbar auf Inhalte, Cues, Controls und Ports: `:edit`, `:operate`, `:content`, `:view`. Der Server prüft jedes Delta und Event. UIs sind Patches pro Person (`defui`) und betten Editoren mit `:edit` oder `:operate` ein.

**Modi**

| Modus | Was gilt |
| --- | --- |
| `:develop` | alles erlaubt; *Update* schreibt in die Herkunft |
| `:rehearsal` | Strukturedits mit Auto-Commit; Probennotizen am Log; Cue-to-Cue; NaN-Zählung |
| `:show` | Struktur nur auf dem Live-Branch; *Update* cue-only; Kalibrierung und Venue gesperrt; LLM nur in Forks; `:edit` wird zu `:operate`, außer ausdrücklich erweitert; Editor als eigener Prozess |
| `:installation` | Kunden-Rechte, Schedule, automatischer Failover, Health aktiv |

Preflight beim Wechsel in `:show` und bei `show freeze`: Ausgänge, nächste Cues warm, nichts geparkt, Programmer leer, Versionen gleich, Timecode, Uhren, Kosten pro Viewer im Budget. Rot fragt nach, blockiert nie.

**Calling**

```lisp
(defcall :scene-3 :caller :animator
  :cues [(Main :storm) (Moods :ash) (HouseLight :q42)]
  :ack  {:painter :manual :light-op :manual :system :auto-when-warm}
  :fire :caller)
(standby :scene-3)
(go :scene-3)
```

Zustände `:loading → :ready → :warned → :standby → :acked → :go → :taken`; `:fire :caller` löst alles auf einem Tick aus, `:fire :operators` zeigt nur an. Performer setzen einen Call selbst auf `:ready`. Cue-Lights in Editor, Desk, Tablet und Browser.

**Show-Lebenszyklus.** Entwickeln → Probe → `show freeze` (Tag, signiertes Bundle, Prewarm, Preflight) → Show (Live-Branch, automatische Commits, letzte gute Revision) → Aufzeichnung (Log mit Commit und Venue) → Nachlese (Diff gegen den Freeze-Tag, übernehmen oder verwerfen; Replay; Bake `:faithful` oder `:enhanced`).

**Inhalte und Kunden**

```lisp
(defcontent Slide
  (field :title    Text    :max 60)
  (field :image    Image   :min-res [1920 1080])
  (field :duration Seconds :default 10.0 :range [3 60]))
(defui CustomerPanel :role :customer
  :rights {:content [Playlist] :operate [(cues Show :only [:open :closed])] :view [:health]}
  (column (status-panel) (content-editor Playlist) (schedule-editor Opening)))
```

CMS-Formulare aus dem Schema, Validierung durch den Typcheck, Vorschau in einer lokalen Island, Publish in zwei Phasen, Videos werden nach HAP gewandelt. Die Kunden-UI läuft im Browser.

**Sicherheit**

- Rechner und Personen haben Schlüsselpaare; neue Rechner werden einmalig gekoppelt; Verbindungen sind gegenseitig authentifiziert. Kunden melden sich mit Passkey bzw. Passwort an.
- Revisionen, Artefakte, Bundles und Updates sind signiert; Viewer akzeptieren nur signierten Code.
- Netz-Eingänge (OSC, MIDI über Netz, Art-Net) sind aus, bis sie in der Venue mit Interface, Absendern und Rolle deklariert sind.
- Inhalte aus CMS, Netz oder Dateien sind für das LLM immer Daten und als nicht vertrauenswürdig markiert; das LLM handelt im Recht einer Person, übernommen wird durch einen Menschen.
- Fernzugriff nur über VPN; Geheimnisse außerhalb von git.

**Optional (Mechanismen, keine Pflichten)**

| Mechanismus | Kern |
| --- | --- |
| Understudy | `:understudy-of` mit `:hot` oder `:warm`; Umschalten über Matrix, Netzwerk-Video oder von Hand; Fencing |
| Server-Standby | repliziert Log und Actor-Zustand; Viewer als Zeugen gegen Split-Brain; Welt hält an, Render läuft weiter, danach Aufholen |
| `defhealth` | Watch-Regeln auf Presence-Daten, Benachrichtigung, Ruhe im Wartungsfenster; Watchdog |
| Wartung | `maintenance` im `schedule` mit Neustart, Update auf Tag, Rollback, `:missed :skip` |
| Panic | Cue bzw. Stack auf `:override` aus der Bibliothek |

Automatisch in Installationen, live manuell mit Bestätigung; zurückgeschaltet wird nur bewusst. Not-Halt und Freigaben kommen erst mit bewegter Technik als Device-Actors.

## Werkzeuge und LLM

Editor, Showbook, REPL, CLI und LLM sind Clients desselben Session-Protokolls und arbeiten über Deltas mit IDs.

- **Graph-Editor:** Fluss von oben nach unten, Regions als verschachtelte Kästen, Effekt-Schiene, Node-Browser mit Suche, Inspector (Bereich, Einheit, Herkunft), Live-Werte und Textur-Vorschau, rote Nodes mit Diagnose, CPU/GPU-Badges und Transfers, automatisches Layout beim ersten Öffnen und für LLM-Vorschläge, danach gilt die eigene Anordnung (`.layout.json`). Bidirektional mit dem Text.
- **Text-Editor:** kanonischer Printer, IDs zeigen / blass / ausblenden, LSP.
- **Engine-Editoren** für Cues, Presets, Timeline, State Machine, Schedule und Bindings; dazu System-Ansicht, Previz, Multiviewer, Programmer-Liste, Preflight.
- **Showbook:** Notizbuch, verbunden mit dem laufenden System; Zellen für Text, Code bzw. REPL, Live-Ansichten, Controls und LLM; Replay mit Log-Scrubber; Kalibrierung, Probe, Übergabe; versioniert mit git.
- **git:** Diff- und Merge-Treiber auf Graph-Ebene über IDs, blame bis auf Cue- und Preset-Ebene, CI-Render-Regression.
- **Tests:** Invarianten des Printers (`parse(print(x)) = x`), Snapshot-Tests für Printer und Diagnosen, Fuzzing des Parsers, Golden Images, Determinismus-CI, Tests der Actor-Laufzeit, später Simulation des verteilten Systems; `deftest` in der Sprache folgt.
- **Doku:** `:doc` an jeder Definition, Hilfe-Patches pro Node.

**LLM als Mitarbeiter**

- Sieht dieselben IDs, Typen, Diagnosen, Herkunft (`why`), Topologie und Live-Daten wie Menschen; bekommt die Auswahl als `selection://current`.
- Arbeitet über Generatoren (MCP-Tools), Deltas mit `:why` und `check`; kann Bilder aus Forks, Previz und Ausgängen anfordern.
- Vorschläge laufen in Forks mit Bild; Varianten nebeneinander.
- Besitzt nichts, handelt im Recht einer Person; Eingriffe in fremde Parameter werden markiert; Inhalte von außen sind für es Daten.
- Schreibt nie direkt live; im Show-Modus nur in Forks; übernommen wird durch einen Menschen.
- **Produkt-Skills:** Anleitungen für Agenten (Patchen, Show-Programmierung, Live-Betrieb, Debugging, Fehlermeldung) im Format Agent Skills; die Engine liefert sie über MCP mit aus (`skill_reference`, `skills://`). Details im Architektur-Blueprint, Abschnitt 12.

## Kernsyntax und Standardbibliothek

Die Kernsyntax ist klein; alles andere liegt in Namensräumen der Standardbibliothek und wird per `use` geladen (der Editor fügt `use` automatisch ein).

| Bereich | Namen |
| --- | --- |
| Kernsyntax | `module`, `use`, `defop`, `defprocess`, `defrecord`, `defenum`, `definterface`, `instance`, `defisland`, `defactor`, `defstream`, `defmessages`, `defbehaviour`, `defsupervisor`, `defgenerator`, `let`, `\|>`, `fn`, `for-each`, `if`, `when`, `match`, `xfade`, `switch`, `repeat`, `loop`, `frame` |
| `core` | `defaults`, `send-to`, `sample`, `port`, `on`, `state`, `send`, `call`, `task`, `after`, `catch`, `raise`, `try`, `unwrap-or`, `readback`, `why`, `edit`, `run` |
| `show` | `cues`, `cue`, `all`, `sequence`, `random`, `go`, `back`, `jump`, `skip`, `set-next`, `pause`, `resume`, `release`, `start`, `stop`, `load`, `devamp`, `fade`, `arm`, `disarm`, `presets`, `preset`, `recall`, `blend`, `cook`, `defscope`, `safe`, `park`, `hand-over`, `defcontrol`, `defsignal`, `state-machine`, `schedule`, `maintenance`, `defcall`, `standby` |
| `time` | `timeline`, `defclock`, `deftimecode`, `defmodulator`, `modulate` |
| `sel` | `select`, `defgroup`, `freeze-selection`, `store-group`, `selection`, `spread`, `grid` |
| `input` | `fit-curve`, `one-euro`, `bindings`, `bind`, `defdesk`, `page` |
| `view` | `fork`, `in`, `apply`, `discard`, `defbus`, `preview`, `take`, `cut`, `tally`, `on-tally`, `defcompose`, `layer`, `stack`, `downstream`, `tap` |
| `stage` | `defsurface`, `sync-group`, `defvenue`, `previz`, `study`, `output-master`, `output-blackout`, `output-freeze` |
| `ops` | `defmode`, `defui`, `defcontent`, `publish`, `defhealth`, `show freeze`, `show bundle` |

Wichtige Optionen: `:replicate`, `:placement`, `:compute`, `:tick`, `:in`, `:out`, `:mode`, `:sender`, `:level`, `:owner`, `:role`, `:kind`, `:quantize`, `:on-error`, `:on-seek`, `:fallback`.

## Offene Punkte

**Durch Spikes zu bestätigen**

- [ ] Typcheck-Regeln eindeutig an allen Beispielen und an LLM-Patches (S4)
- [ ] Ergonomie von Kernsyntax plus Bibliothek für das LLM, ID-Erhalt (S5)
- [ ] Stift-Latenz über Windows Ink bzw. WinTab; Delegated Ink nur, falls nötig (S1)
- [ ] Compile-Latenz bei Hot-Swap (S2)

**Noch zu entwerfen**

- [ ] Format und Bandbreite der Neuverankerung für `:visual`
- [ ] Ausweichpfade der Fähigkeitsmatrix im Detail
- [ ] `deftest` in der Sprache
- [ ] Schnittstelle des optionalen Bevy-Adapters

**Später**

- [ ] Export-Formate
- [ ] BEAM-Backend für Actors
- [ ] Audioanalyse, ML-Inferenz als Stage bzw. GPU-Op
- [ ] kamerabasierte Kalibrierung
- [ ] `:framelock` mit Hardware-Sync
- [ ] Lizenz der Engine (vorerst geschlossen)
