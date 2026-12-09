---
status: draft
date: 2026-12-01
---
# Abgleich: Spezifikation v0.2, Blueprint v4, Entscheidungen, Korpus

Arbeitsdatei. Sie enthält Befunde und Vorschläge. Entschieden ist nur, was ausdrücklich so markiert ist; der Wortlaut der Entscheidungen steht in `korpus/befunde.md`.

## 0 Vorgehen (bestätigt am 01.12.2026)

Ausgangslage: drei Schichten mit verschiedenen Annahmen. Spezifikation v0.2 und Blueprint v4 (24.11., Claude Docs), Kern-Entwurf mit Korpus und E1 bis E15 (30.11.), ND mit E16 bis E19, B1, B2 (01.12.). Keine davon ist Vorgabe für die anderen. Der Kern-Entwurf vom 30.11. steht in keiner Datei; es gibt ihn nur im Korpus, in den Regeln von `korpus/fuga2graph.py` und als Änderungen in E1 bis E15.

Regeln:
1. Keine Quelle ist Vorgabe. Bei Widerspruch zählt, ob sich eine Regel am Korpus zeigen lässt; dann entscheidet Johannes.
2. Nichts entfällt stillschweigend. Eine alte Aussage verschwindet nur durch eine Entscheidung, die sie nennt.
3. Erst abgleichen, dann entwerfen. Jede offene Gruppe beginnt mit dem, was Spezifikation und Blueprint dazu schon sagen.
4. Am Wortlaut prüfen. Was ein Dokument sagt, wird an der Quelle nachgesehen, bevor es in eine Datei kommt.
5. Wurzeln und echte Konflikte werden einzeln entschieden. Folgerungen kommen als Liste, jede mit der Entscheidung, aus der sie folgt.

Schritte: (1) Bestandsaufnahme in dieser Datei. (2) Wurzeln entscheiden. (3) Kern zusammenschreiben (Zustand, GPU, Takte). (4) Gruppen schließen: ND, dann NE bis NI; NJ bis NM nur auf Widerspruch prüfen. (5) Spezifikation v0.3 und Blueprint v5 schreiben, Korpus nachziehen. (6) Schlussprüfung.

Fertig ist es, wenn: jede Aussage genau einen gültigen Ort hat; jedes alte Kapitel ein Urteil und jede Entscheidung einen Platz hat; jede Form, die der Korpus benutzt, in genau einer Liste steht (Kern, Umschreibung, Deklaration, Bibliothek); es einen Begriff pro Sache gibt; die Szenarien an der Schlussfassung ohne Widerspruch durchlaufen (`20a`/`20b`, A1 bis A6, ein Abend, Ausfall, Springen, Neustart); alles Offene als offen dasteht, mit seiner Gruppe.

Urteile in den Tabellen: **bleibt** (passt zu Entscheidungen und Korpus), **folgt** (ist wegen einer genannten Entscheidung umzuschreiben, ohne neue Entscheidung), **Konflikt** (Nummer X…; braucht eine Entscheidung), **offen** (gehört in die genannte Gruppe), **entfällt** (durch die genannte Entscheidung).

## 1 Die Sprache, wie der Korpus sie benutzt

Erfasst mit `korpus/formen.py` am 01.12.2026: 82 Dateien `.fuga` (41 Programme, Projektgerüst, Tests), 558 verschiedene Köpfe von Aufrufen. Zahlen: Vorkommen / Dateien.

### Kernformen (17)

| Form | Benutzung | Form | Benutzung |
| --- | --- | --- | --- |
| `module` | 82 / 82 | `let` | 116 / 68 |
| `use` | 104 / 82 | `\|>` | 45 / 34 |
| `defop` | 50 / 25 | `if` | 28 / 18 |
| `defrecord` | 36 / 25 | `match` | 41 / 14 |
| `defenum` | 21 / 12 | `for-each` | 53 / 30 |
| `definterface` | 2 / 2 | `prev` | 59 / 38 |
| `instance` | 3 / 2 | `reset-when` | 1 / 1 |
| `defisland` | 22 / 19 | `every-when` | **0** |
| `fn` | 100 / 34 | | |

Optionen an `defisland`: `:tick` 22, `:out` 18, `:in` 16, `:replicate` 7, `:placement` 2, `:runs-on` 2, `:reanchor` 1, `:block` 1. An `defop`: `:where` 2, `:wgsl` 1, `:wgsl-pass` 1, `:size` 1.

### Formen, die in keiner Liste stehen oder deren Liste nicht entschieden ist

| Form | Benutzung | Stand |
| --- | --- | --- |
| `when` | 4 / 4 | Umschreibung laut E7 |
| `every` | 1 / 1 | Umschreibung laut E14 |
| `xfade` | 2 / 2 | Umschreibung laut E7; Optionen `:time`, `:inactive`; worauf umgeschrieben wird, steht nirgends |
| `hold-when` | 0 | Umschreibung laut E7 und E14; im Korpus nur als Wunsch in einem Kommentar (`16`) |
| `switch` | 1 / 1 | Region der Spezifikation v0.2; im Korpus nur in `21`, als Schritt in einem `defprocess`; keine Entscheidung (NI) |
| `repeat` | 1 / 1 | Region der Spezifikation v0.2; im Korpus nur in `21`, als Schritt in einem `defprocess`; E2 kennt nur `iterate` und `iterate-until` |
| `defprocess` | 2 / 2 | Kernform der Spezifikation v0.2 mit anderer Bedeutung; im Korpus für Abläufe aus Schritten; in `befunde.md` nie erwähnt (NI) |
| `defnative` | 3 / 1 | benutzt in `23`; E1 nennt nur die Schnittstelle nativer Operatoren (NJ) |
| `defsignal` | 1 / 1 | Spezifikation v0.2 Leitprinzip 4; keine Entscheidung (NH) |
| `defop-` | 1 / 1 | privater Operator, P.15; keine Entscheidung (NH) |
| `derive` | 2 / 2 | bei den Typ-Formen in `fuga2graph.py`; keine Entscheidung |
| `frame` | 0 | Spezifikation v0.2; im Korpus nicht benutzt |
| `try` / `or-else` | 2 / 2, 2 / 2 | Fehlerbehandlung; keine Entscheidung (NE) |
| `wait`, `wait-for`, `wait-frames`, `await`, `parallel`, `do`, `step` | je 1 bis 3 | Schritte in Abläufen; keine Entscheidung (NI) |
| `on-seek` | 2 / 1 | Optionen `:preroll`, `:reset`; keine Entscheidung (NI) |
| `history` | 2 / 2 | in E14 und E15 erwähnt, nirgends definiert |

### Quellen und Effekte

Quellen (lesen von außerhalb der Island): `control` 69 / 35, `port` 36 / 28, `texture` 10 / 6, `track` 2, `content` 2, `pen-overlay` 2, `current` 1, `state-of` 1.

Effekte: `output` 62 / 58, `send` 35 / 21, `emit` 5 / 2, `play` 2, `set` 2, `run` 1, `drive` 1. Welche davon Effekte im Sinn der Sprache sind (Reihenfolge, Verbot im Delegate, Verhalten bei gescheitertem Tick), ist nirgends als Liste festgelegt (NG).

### Deklarationen (großgeschriebener Kopf auf oberster Ebene): 42 Arten

`Control` 61, `Venue` 10, `Cues` 9, `Media` 6, `Stream` 6, `Camera` 5, `Group` 4, `Presets` 3, `Bindings` 3, `Tracker` 3, `Test` 3, `Modulator` 3, `Touch` 3, `Trigger` 3, `AudioIn` 2, `Clock` 2, `Timecode` 2, `Timeline` 2, `Content` 2, `Asset` 2, `Playback` 2; je einmal `Pen`, `Schedule`, `StateMachine`, `Role`, `Ui`, `Actor`, `MidiIn`, `AudioOut`, `WebSocket`, `OscIn`, `OscOut`, `Http`, `TextureIn`, `TextureOut`, `OscRoutes`, `Stored`, `Keyboard`, `Font`, `Budget`, `Cluster`, `Panel`.

Dazu 79 großgeschriebene Köpfe, die nur innerhalb von Deklarationen stehen (`Cue` 23, `Output` 16, `Bind` 15, `Preset` 10, `Key` 9, `Step` 9, `Transition` 6, `Track` 6, …), und 80, die nur im Code stehen (Typen und Konstruktoren: `Events` 22, `Texture` 19, …). Die Regel D1 ("der Kopf ist der Record-Typ") trägt alle; als Entscheidung steht sie nirgends (NK).

### Bibliothek

338 kleingeschriebene Köpfe außerhalb des Kerns. Davon sind 47 im Korpus selbst definiert (`defop` und Verwandte), 9 lokal gebunden, **282 eingebaut oder Bibliothek** (254 ohne Arithmetik und Vergleiche). 157 davon kommen genau einmal vor. Die häufigsten: `*` 111, `+` 83, `-` 57, `rgb` 32, `rel` 31, `fill` 28, `seconds` 27, `fold` 23, `with` 22, `vec3` 22.

### Entschieden, aber im Korpus nicht benutzt

Kein Programm benutzt: `every-when` (E14), `(entered?)` (E7; nur einmal in einem Kommentar oder als Text in `15`), `draw` (E12), `iterate-all` (E10), `gather`, `pulse-every` (E14), `stored`, `Save` (E6), `new-id`, `event-id`, `id-of` (E8), `first?`, `falling`, `changed?`, `became?`, `added`, `removed` (E7), `min-of`, `max-of`, `any` (E9), `finite` (E8), `delay` (E1), `mips` (E9).

Umgekehrt benutzt der Korpus noch, was Entscheidungen gestrichen oder freigehalten haben: `lifecycle` 1 (E7: entfällt), `scan` 1 (E10: der Name bleibt frei), `repeat` 1, `switch` 1.

Das bestätigt den Vermerk in `stand.md`: Die Programme sind nicht auf E5 bis E15 nachgezogen. Für das Kriterium "jede Form in genau einer Liste" heißt es: Der Korpus ist nach den Entscheidungen umzuschreiben, bevor er als Prüfstein der Schlussfassung taugt.

## 2 Spezifikation v0.2, Kapitel für Kapitel

W… verweist auf eine Wurzel (Abschnitt 5), X… auf einen Konflikt (Abschnitt 6).

### 2.1 Zweck und Leitprinzipien

| Aussage v0.2 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| 1 Graph und Text gleichwertig; der Text ist die Wahrheit | bleibt | |
| 1 "kanonischer Printer" | Konflikt W2 | Der Korpus ist von Hand gesetzt; keine Entscheidung nennt den Printer. |
| 1 "sichtbare IDs" | entfällt W1 | |
| 2 Vier Ebenen von Änderungen (Struktur, Werte, Inhalte, Bedienung), alles über das Log | bleibt, W8 | ND hat nur die Ebene Struktur geregelt und muss das sagen. |
| 3 Werte morphen, Struktur crossfadet | Konflikt W9 | Blueprint 6E: harter Schnitt ist Standard. E19: nur Ausgänge blenden über. |
| 4 Reduktion statt Flut (`fit-curve`, `reduce`, `defsignal`, Presets, Defaults-Kaskade) | offen NH, NM | `reduce` kollidiert im Namen mit E2 ("kein `reduce`"). `defsignal` einmal im Korpus, Defaults-Kaskade nie. |
| 5 Jeder Tick endet | bleibt | E2: `iterate-until` mit Pflicht `:max`. |
| 6 Replikation mit erklärter Genauigkeit (`:exact`, `:visual`, `:authoritative`) | bleibt | B1 baut darauf. `:authoritative` kommt im Korpus und in ND nicht vor (X12). |
| 7 Mechanismen, keine Pflichten | bleibt | Bestätigt durch NE Schritt 5 (03.12.): Nach außen meldet nur eine `defhealth`-Regel; der Preflight warnt für `:installation`, wenn keine da ist. |
| 8 Show ist logisch, Venue ist konkret | bleibt | NH: Venue als Schnittstelle des Programms. |
| 9 LLM ist Mitarbeiter; "sieht dieselben IDs"; schreibt nie direkt in die laufende Show | folgt W1; sonst bleibt | Wer Verlust bestätigt, hängt daran (B1 Regel 3, X10). |
| 10 Etwa 25 Formen sind Syntax | folgt E1 bis E15 | 17 Formen. Was mit den übrigen geschieht: W3, W5, X1. |

### 2.2 Syntax, Kernsyntax, kanonische Form und IDs

| Aussage v0.2 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| Lexik: Aufruf, Vektor, Map, Keyword, Typ groß, Typvariable klein, `\|>`, Kommentar | bleibt | |
| Node-ID `#m4qk7z`, abgeleitete ID `#c7kq2a/storm` | entfällt W1 | An die Stelle der abgeleiteten ID tritt die Stelle (E20, vorgeschlagen). |
| `<->` bidirektionale Bindung | Konflikt W6 | Im Korpus 0-mal; Bindungen sind Deklarationen (`Bindings`, `Bind`). |
| Kernsyntax: `defprocess` | Konflikt W3 | |
| Kernsyntax: `defactor`, `defstream`, `defmessages`, `defbehaviour`, `defsupervisor`, `defgenerator` | Konflikt W5 | |
| Regions `for-each`, `if`, `match` | bleibt | Kernformen. |
| Region `when` | folgt E7 | Umschreibung. |
| Region `xfade` | folgt E7, Konflikt W9 | E7 nennt sie Umschreibung, ohne zu sagen worauf. |
| Regions `switch`, `repeat`, `loop` | Konflikt X1 | E2 führt `iterate` und `iterate-until` ein, nennt diese drei aber nicht. Korpus: `switch` 1 und `repeat` 1 (beide in `21`, als Schritte in `defprocess`), `loop` 0. |
| `frame` | bleibt | Nur Ansicht; im Korpus unbenutzt. |
| Neu, in v0.2 nicht enthalten | folgt E1, E4, E14 | `prev`, `reset-when`, `every-when`. |
| Regeln des Printers (`let` bei zwei Verbrauchern oder Namen, sonst verschachtelt, `\|>` ab drei Nodes) | Konflikt W2 | |
| Pins: erster Eingang positionell, weitere mit Keyword | Konflikt W10 | Korpus: mehrere positionelle Argumente (`(smooth mittel 0.5)`, `(mix a b t)`). |
| `(let wave (mul …))`, eine Bindung ohne Körper | Konflikt W10 | Korpus: `(let [name ausdruck …] körper)`, 116-mal. |
| Reihenfolge der Effekte ist die Textreihenfolge; As-if-Regel | bleibt | `fuga2graph.py` nummeriert Effekte so. Liste der Effekte fehlt (NG). |
| "zweiphasiger State von `defprocess`" hängt nicht von der Reihenfolge ab | folgt E1, E5 | `prev` liest den vorigen Wert. |
| IDs in der Datei, Präfixe, IDs an Definitionen für sicheres Rename, Merge-Treiber | entfällt W1 | Rename ist eine Operation des Werkzeugs; im rohen Text `:was` (E16, E17). |

### 2.3 Module, Pakete, Projekt und Plugins

| Aussage v0.2 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| Eine Datei ist ein Modul; Imports explizit | bleibt | 82 Dateien, 82 `module`. |
| `(module name :owner … (use …) (defaults …))`, `use` im Modulkopf, `:only`, `:as` | Konflikt X2 (NH) | Korpus: `(module x)` und danach `(use core input)`, mehrere Module in einem `use`; `:only` und `:as` nie. |
| Privat ist Standard, `:pub` exportiert | Konflikt X2 (NH) | Korpus: alles öffentlich, privat mit `defop-` (1-mal), P.15. `:pub` 0-mal. |
| `:owner` am Modul | offen NK | Im Korpus `:owner` nur an `Control` (4-mal). |
| Manifest `show.toml`, `show.lock` | Konflikt X2 (NH) | Korpus: `projekt/fugator.toml`. |
| Pakete: Patch, Shader (WESL), nativ (`#[node]`), WASM | offen NJ | Korpus: `defnative … :crate … :symbol …`, `:wasm`, `defop … :wgsl`. |
| Projektordner: `src/*.patch (+ .layout.json)`, `shaders/`, `native/`, `wasm/`, `books/`, `venues/`, `sessions/`, `assets/` | Konflikt X2 (NH) | Korpus: Endung `.fuga`, Ordner `szenen/`, `lib/`, `tests/`, Venues als `venue-*.fuga`. |
| Journal als Aufzeichnung, lesbar als Delta-Text mit `#`-IDs | folgt W1 | Sonst bleibt. NE Schritt 5 (03.12.): Je Sitzung liegen neben dem Journal Meldungen, festgehaltene Ticks und Messungen. Wie lange was bleibt und was bei vollem Datenträger geschieht, steht in `ne-abschluss.md` Abschnitt 9, Punkte 8 und 9 (Sitzungen in `:rehearsal` und `:show` bleiben, in `:develop` und `:installation` rollen sie; für Journal und Snapshot ist Platz vorab angelegt). Probennotizen: NK. |
| Show und Venue; `defsurface`, `sync-group`, `defvenue` | folgt W6 | Korpus: `Venue`, `Surface`, `SyncGroup`. |
| Bundle | bleibt | |

### 2.4 Typen und Definitionen

| Aussage v0.2 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| "Die Sprache trennt wie VL reine Operationen von Nodes mit State": `defop` rein und liftbar, `defprocess` mit State, zweiphasig, nie geliftet | Konflikt W3 | E1: `prev` steht in jedem `defop`. E2: rein heißt ohne `prev`, ohne `send`, ohne nativen Zustand. |
| `defrecord`, `defenum`, `definterface`, `instance` | bleibt | Kernformen. |
| `(defrecord (Keyframe v) [(time Float) (value v)])`, Felder im Vektor | Konflikt W10 | Korpus: Felder ohne Vektor, 36-mal. |
| `:derive [Lerp Eq Serialize …]` am Record | Konflikt W10 | Korpus: eigene Form `derive` (2-mal). |
| Pins `(name Typ Default? :option …)`, Ausgänge benannt nach `->`, mehrere Ausgänge | Konflikt W10 | Korpus: `-> Typ` ohne Namen. Default an Feldern: `:default` (E17 schlägt `:else` für Gespeichertes vor). |
| Inferenz vorwärts, Monomorphisierung, Literale passen sich an | bleibt | Keine Entscheidung berührt es. |
| Eigene Interfaces mit genau einem Typparameter | offen NJ | NJ: "Interfaces mit mehreren Typen". |
| Lifting über Listen, modulo der Längen (Länge 0 gewinnt) | Konflikt W4 | E2: `for-each` ist die einzige Form pro Element, mehrere Listen mit kürzester Länge. E9: Lifting nur für Raster. |
| Row-Types für Records und Populationen (`HasField`) | offen NM | S10 und E12: "Record mit Feld `curve`" offen. |
| Kohärenz der Instanzen | bleibt | |
| Wert-Arten Pod, Shared, Gpu, Population, Event, `MediaRef` | folgt E9, E11, E12, E2 | Raster, Pool, `Seq`, Geometrie, `(Events T)`. "Population" heißt Pool oder Liste. |
| Capabilities `:effect`, `:deterministic`, `:wgsl`, `:local-variance` | ersetzt durch abgeleitete Eigenschaften, entschieden NF Schritt 2 (03.12.); "sendet" NG | Korpus an `defnative`: `:pure`, `:deterministic`; an `defop`: `:wgsl`. NF Schritt 2: hat Zustand, sendet, liest, kann scheitern, GPU-fähig, darf in `:exact` laufen, braucht Fähigkeiten der Venue, je Parameter strukturell (`kern.md` 9.4). Am `defop` nur die Zusagen `:pure` und `:gpu`; Angaben nur an `defnative` (NJ). |
| Interpolation nach Typ, `:snap`, `Curve T` | bleibt | B2 benutzt `:snap`. |
| Defaults-Kaskade | offen NH | Im Korpus 0-mal. Wirkt auf den Hot-Swap: Ein geänderter Default trifft viele Aufrufe (W8). |

### 2.5 Regions und Terminierung

| Aussage v0.2 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| `for-each` mit `:key`, `:acc`, `yield` | folgt E2, E3 | `:acc` entfällt (`fold`); `yield` 0-mal im Korpus, in keiner Entscheidung genannt (X1). |
| `xfade`, `switch` als Regions mit Überblendung | Konflikt W9, X1 | |
| `repeat`, `loop` mit `:max` | Konflikt X1 | |
| `fn` reiner Delegate; Process-Typen über `InstanceMap<K>` | bleibt; `InstanceMap<K>` entfällt, entschieden NF Schritt 1 (03.12.) | `fn` bleibt ein reiner Delegate (E2 und E5 wörtlich). `InstanceMap<K>` entfällt ohne Ersatz, und den zweiten Typ `Op` aus N24.1 gibt es nicht: Zustand je Element schreibt das Programm mit `for-each … :key`, Bibliotheken liefern dafür Daten (`kern.md` 1.1 bleibt wörtlich). Funktionen sind Programm: Der Code steht an jedem Aufruf fest; ein Funktionswert steht nur an einem Namen, als Argument, als Ergebnis und in Deklarationen (`nf-abschluss.md` Abschnitt 3). |
| Inaktive Branches frieren ein; `:on-enter :resume \| :reset`, `:on-exit :keep \| :dispose` | folgt E1, E4, E5, E7 | `:on-enter :reset` ist `(reset-when (entered?) körper)`. Freigeben nach E3. |
| `lifecycle` mit `:linger`, `:fade-in` | folgt E3, E7 | `retain`; `lifecycle :exit` entfällt. Der Korpus benutzt `lifecycle` noch einmal. |
| GPU: `for-each` über eine GPU-Population wird Compute-Kernel | folgt E11 | Pool. |
| Terminierung, begrenzte Rekursion nur auf der CPU | bleibt; "garantierte Frame-Zeiten" entfällt NE (02.12.) | Ein Tick endet immer, aber nicht in garantierter Zeit. Dazu kommt die Größengrenze für einen Wert. "Lange Rechnungen in einem Actor-`task`": Die Aufgabe bleibt, die Form geht an NF (`ne-abschluss.md` 6.6). |

### 2.6 Ausführung: Islands, Actors, Streams, Ports, Platzierung

| Aussage v0.2 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| GALS: Islands, Actors, Streams | Islands bleiben; Actors und Streams Konflikt W5 | |
| Ticks `(hz n)`, `(block n)`, `:display`, `(external …)` | folgt E13 | `:tick 120`, `:tick 48000 :block 256`, `:tick :display`, `(block 512 :of 48000)`. `(external …)`: offen NL (Meister der Show-Zeit). |
| Ports im Kopf als `:in`, `:out` | bleibt | 16- und 18-mal. Dazu im Korpus `(port insel name)` als Quelle, 36-mal; K12 (NG). NF Schritt 2 (03.12.): Lesen ist in jedem Operator erlaubt und wird abgeleitet; was eine Island liest, folgt aus dem Kopf und aus dem, was sie aufruft. Ob der Kopf vollständig sein muss: NG. |
| `:mode :all \| :latest \| :hold \| :interpolate` am Port, `:init` | folgt E2, E15 | Event-Ports `(Events T)`; Wert-Ports `:latest` und `:all`; `:read :interpolated` ist Bibliothek; Startwert `:start`. |
| `:meta`, `(age port)`, Raten | offen NG | |
| `(send-to World :strokes seg)` | Konflikt W10 | Korpus: `(send wert -> port)`, 35-mal. |
| Senden: Ziele, Rate, Kanal, `:sender` | offen NG, NL | |
| `:placement` auf Rechnern | bleibt, offen NL | Korpus 2-mal; dazu `:runs-on` 2-mal, das v0.2 nicht kennt. |
| Platzierung auf CPU und GPU pro Node nach Kostenregeln mit Hysterese; `:on :gpu`, `:compute :prefer-gpu` | Konflikt W7 | E9 bis E11: Der Ort folgt aus Typ und Verwendung; `:domain :gpu` macht Ausweichen zum Fehler. B1 hängt die Klasse an den Ort. |

### 2.7 Replikation und Zeit

| Aussage v0.2 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| Das Log mit fünf Arten von Einträgen | bleibt, W8; erweitert NE 8.2 | Beantwortet B6 und S1. NE 8.2 (03.12.): Dazu schreibt das Journal mit, was nicht exakte Islands von außerhalb lesen, soweit es leicht ist (Zeiten der Ticks, Zustellung, Geräte, Status, `readback`, Grenzwerte), und Vermerke für die Abdeckung. |
| "Die Patch-Datei ist eine Ansicht des Logs" | Konflikt W2 | |
| Determinismus-Klassen; `check` meldet `:exact` mit GPU-Zustand | bleibt | E10, E11 stimmen überein. |
| Hygiene: Readback nur mit festem Versatz `:offset k`; `:local-variance` in `:exact` verboten | folgt E10; Rest X12 (NL) | E10: `:latest` oder `:delay k`, in `:exact` ein Fehler. Ob `:latest` in einer replizierten `:visual`-Island erlaubt ist, sagt E10 nicht. NF Schritt 2 (03.12.): Was Fuga-Code liest, kommt durchs Journal; nativer Code läuft in `:exact` nur, wenn er sich als deterministisch ausweist (N23.5, NJ). Was eine replizierte Island von der eigenen Maschine sieht: NL. |
| Show-Zeit ganzzahlig, 254.016.000.000 Ticks pro Sekunde | bleibt | E13 benutzt dieselbe Formel. |
| Zustellung: erster Tick des Empfängers nach der Sendezeit; mindestens ein Empfänger-Tick zwischen Islands | bleibt | E13, E15 gleich. NE 8.2 (03.12.): Die Zustellung steht auch für nicht exakte Islands im Journal, als Nummer des sendenden Ticks. |
| Ordnung im Tick, Versiegeln, Watermarks | bleibt, NL | |
| Revisionen in zwei Phasen, `:ready-timeout` | bleibt | E19 muss es übernehmen (S6). |
| "State-Übernahme über IDs, Migrationen deterministisch" | folgt W1, E16, E17 | |
| `:on-seek :continue \| :reset \| :resimulate` | offen NI | N29.1 nennt vier Antworten; Korpus: Form `on-seek` mit `:preroll`, `:reset`. |
| Snapshots (`:snapshot`, `(snapshot :at T)`), Late Join | bleibt | E6 `:resume` und E19 bauen darauf. Die "Stände" der Gesamtprüfung sind dasselbe (X11). NE 8.1 (03.12.): Ein festgehaltener Tick ist ein Stand mit den Eingängen eines Ticks (Grund "festgehalten"). |
| Prüfen und heilen (`:verify`) | bleibt, NL | |
| Rechenbudget: `:max-catchup`, `:on-overload :follow-anchors` | geändert NE (02.12.), ändert E13 | `:max-catchup` begrenzt das Aufholen jeder Island; darüber lässt auch `:exact` Ticks aus, als Eintrag im Journal. Überlast ist kein Fehler; ein Hänger wird vom Host behandelt (Tick streichen, Ausdruck sperren). "Simulation geht vor Bildqualität" wird zum Vorrang Klang, Raster, Bild. Qualität sinkt nur über ein `Budget`. `:on-overload :follow-anchors` für Kopien: NL (`ne-abschluss.md` 6.6). |
| Determinismus-Regeln für `:exact` | bleibt | Beantwortet die Vorgabe "deterministische Mathematik" aus ND. |

### 2.8 Fehlermodell

Das ganze Kapitel ist die Ausgangslage für NE. In `befunde.md` heißt es dazu "Der Mechanismus Fehlerstatus ist nirgends festgelegt"; hier steht er.

| Aussage v0.2 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| Ein Fehler hält nie den Frame an; letzter guter Wert; Status Error, Pending, Nachfolger | entschieden NE (02.12.) | Es setzt aus, was den Wert des gescheiterten Ausdrucks braucht; alles andere läuft. Kein letzter guter Wert pro Node; wer ihn will, schreibt `(try e :hold start)` (`ne-abschluss.md` 5.2b). Pending: Eine Quelle liefert Wert und Status (5.2b); was nach der Frist noch "vorbereitet wird", verhält sich so (6.1b G2). |
| `:on-error :keep \| :default \| :propagate`, pro Element `:skip` | entschieden NE (02.12.) | Als Formen an der Stelle statt als Angabe am Node: aussetzen ohne Zutun, `(try e :else y)`, `(try e :hold start)` (Wort offen); das Überspringen eines Elements braucht eine Kurzform (NM). Kein `:on-error` (`ne-abschluss.md` 5.2a). |
| State wird bei einem Fehler im Tick nicht committet | geändert NE (02.12.) | Nicht alle Zellen, sondern die, deren neuer Wert fehlt. Die Vorgabe aus ND (N19.7) ist damit ersetzt. Gründe: Wirkungen sind seit N1 Daten; ein ganzer Tick, der nicht gilt, bleibt bei einem Fehler am eigenen Zustand für immer stehen (`ne-abschluss.md` 5.2). Vorher stand hier "bleibt, alle Zellen". |
| GPU-State doppelt gepuffert; `:in-place` nur ausdrücklich | entschieden NE (02.12.), X3 erledigt | Eine Zelle behält ihren Wert, bis ihr neuer feststeht: auf der CPU immer (auch `prev` mit nur einem Leser), Bestand auf der GPU doppelt gepuffert, flüchtiger Zustand auf der GPU darf in place. An Arbeitswerten im Tick bleibt in place erlaubt. Kein `:in-place` als Angabe (`ne-abschluss.md` 5.2b, Folge 5). |
| GPU-Laufzeitfehler sind späte Fehler, Rückrollen; Device Lost aus Pipeline-Cache und Snapshot | geändert NE (02.12.) | Ein GPU-Wert gilt erst, wenn sein Pass ohne Fehler durchlief; fehlender Speicher wird vor dem Befehl geprüft und ist kein später Fehler; ein Validierungsfehler ist ein Defekt der Engine. Device Lost: neu anlegen, höchstens wenige Male in kurzer Zeit; gesperrt wird nur auf Verdacht und nur Geändertes; `:keep` an GPU-Zustand schließt Snapshots ein, flüchtiger Zustand beginnt nach der Angabe der Island (`ne-abschluss.md` 6.4, L1 bis L3, L9). E18 Regel zum Neuöffnen passt dazu (S9). |
| `:nan-guard` | bleibt, entschieden NE (02.12.) | Eine Zelle nimmt nichts an, was nicht endlich ist (der alte Wert bleibt, je Zahl, Vektor oder Texel; endlich im Format der Zelle), gezählt und gemeldet in jedem Modus, abschaltbar an der Island statt am Process. Neu: Senken senden es nicht; hält es an, gilt 6.2; auf der GPU sitzt die Prüfung im schreibenden Kernel, kein Rollback des Rasters (ändert v4 §3 und §6 E); Selbsttest pro Gerät (`ne-abschluss.md` 6.5). E8: `(finite x ersatz)` bleibt das Mittel im Programm für einen anderen Ersatz. |
| Panics in nativen Nodes; Kompilierfehler lassen die letzte gute Revision laufen | geändert NE (02.12.) | Für bewusst Eingereichtes bleibt es (abgelehnt wird nur wegen neuer Fehler; ein Loch `_` ist keiner). Eine Geste im Graph ist ein Zwischenstand und wird mit Baustellen angenommen (`ne-abschluss.md` 6.1a). Panics: entschieden (`ne-abschluss.md` 6.4): nicht "bei Wiederholung zurücksetzen"; unbrauchbar wird nur undurchsichtiger Zustand in place, die Instanz beginnt dann sofort als neue Instanz. Anhaltender Fehler: `ne-abschluss.md` 6.2 (Einheiten beginnen neu, nach Modus; nie von selbst für Bleibendes). |
| `Result`, `Option`, `try`, `catch`, `raise`; kein `Result` im Shader | entschieden NE (02.12.) | `catch` ist Kernform; `try … :else` und `try … :hold` sind Umschreibungen; `raise text`; `try` wie `?` in Rust entfällt. In einem GPU-Körper kann nichts scheitern (`!` und `raise` sind dort ein Übersetzungsfehler). Die Operatoren zu `Result` und `Option` über `match`, `or-else` und `and-then` hinaus gehen an NM (`ne-abschluss.md` 5.2b und Abschnitt 10). |
| "Wiederholte Fehler sind eine Diagnose mit Zähler"; Error: "Node rot, Diagnose mit Fix"; "Diagnosen erscheinen in Presence, auch aus der Ferne" | bleibt, entschieden NE Schritt 5 (03.12.) | Zur Laufzeit heißt es Meldung; "Diagnose" bleibt für `check` und den Compiler. Eine Meldung ist ein Zustand je Ursache (Ausdruck oder Ding außerhalb des Programms), mit dem darin, was ihretwegen ohne Wert bleibt; offen, ruhend oder geschlossen; über Swaps folgt sie ihrem Ausdruck. Drei Stufen (Fehler, Warnung, Hinweis); ein gefangener Fehler ist eine Warnung. In Presence und über MCP steht in jedem Modus alles; am Pult steht in `:rehearsal` und `:show`, was offen ist (`ne-abschluss.md` Abschnitt 9). |

### 2.9 Actors

| Aussage v0.2 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| Handler bekommt Zustand und Nachricht, gibt neuen Zustand zurück; keine Mutation | bleibt | Passt zum funktionalen Kern (`fold`). |
| `defmessages`, `defactor` mit `(on …)`, `defbehaviour`, `defsupervisor` als Formen | Konflikt W5 | Korpus: Deklaration `Actor` mit `:transport`, `:restart`, `:init`, `:every`, `:handle` (1-mal); Geräte und Protokolle als `Http`, `WebSocket`, `OscIn`, `Pen`, … |
| `send` ohne Warten, `call` mit `:timeout`; Islands warten nie, Antworten kommen über Ports | bleibt | Ausgangslage für NG (Effekte, die dauern). |
| Supervision, Neustart, Backoff; State geht beim Absturz verloren | bleibt | Was mit dem Zustand eines Actors beim Hot-Swap geschieht, sagt weder v0.2 noch ND (X6). |
| Platzierung, Editor-Ansicht | bleibt | |

### 2.10 Streams

| Aussage v0.2 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| `defstream` als Kette aus Stages mit `\|>`, `tee`, `merge` | Konflikt W5 | Korpus: Deklaration `Stream` (6-mal, `:from`, `:latency`, `:on-late`) mit `Stage`-Einträgen; `Media`, `Camera`. |
| `merge` für Streams | Konflikt X4 | E2 vergibt `merge` für Ports. |
| Stream-Typen, Videoformate, HAP, Back-Pressure, Timing | bleibt | NL, Blueprint. |
| `(MediaRef T)` in replizierten Islands | bleibt | |

### 2.11 Generatoren und eingebaute Engines

| Aussage v0.2 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| Keine Nutzer-Makros | bleibt | Die "Umschreibungen" des Kern-Entwurfs sind eingebaut. |
| `defgenerator` erzeugt einmalig ein Delta; Geste, MCP-Tool, Befehl | Konflikt W5 | Im Korpus 0-mal. Hängt am Delta-Format (W1, W2). |
| Sechs Show-Werkzeuge sind Daten für feste Engines; Anlegen ist eine Wertänderung, kein Compile | bleibt, W8 | B2 regelt, was dabei mit dem laufenden Zustand geschieht. |
| Drei Kerne: Wertesätze, Zustandsgraph, Zeitachse | bleibt | B2 pro Kern fassen. |
| Formen `cues`, `state-machine`, `presets`, `timeline`, `schedule`, `bindings` | folgt W6 | Korpus: `Cues`, `StateMachine`, `Presets`, `Timeline`, `Schedule`, `Bindings`. |
| Stabile IDs für Cues, Presets, Keys und Zustände | folgt W1, B2 | B2 Regel 3: Namen, sonst natürlicher Schlüssel. |
| Neu, in v0.2 nicht enthalten | folgt E15 | Die Show-Engine rechnet als eingebaute Island `show` mit 120 Hz. |
| Neu, in v0.2 nicht enthalten | offen NK | Automaten als Programm (`fold`, Korpus 15 und 16) neben `StateMachine` (S6, H9). |

### 2.12 Werte im Live-Betrieb

| Aussage v0.2 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| `defcontrol` | folgt W6 | Korpus: `Control`, 61-mal, mit `:default`, `:range`, `:owner`, `:slew`, `:combine`, `:persist`. |
| `defsignal` | Konflikt X9 | Im Korpus einmal, kleingeschrieben, neben 42 großgeschriebenen Arten von Deklarationen. |
| Arbitration: Regel, Stufen `:base` bis `:override`, Kombination | bleibt | NK: offene Ränder (N30.1 bis N30.4, N30.7). |
| Safe, Park, Ownership, Automation | bleibt | NK. |
| `presets`, `preset`, `recall`, `blend`, `cook`; `:update-fade` | folgt W6 | B2 benutzt `:update-fade`. |
| Programmer; Update und Store sind Wertänderungen ohne Compile | bleibt, W8 | N30.5: `Store` schreibt in die Quelldatei zurück. Wer den Text schreibt, hängt an W2 (X7). |

### 2.13 Selektion und spread

| Aussage v0.2 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| Selektion als Wert; `select`, `defgroup`, `spread`, `grid` | folgt W6; sonst bleibt | Korpus: `Group`, `Sel`. NK, NM. |
| Elemente brauchen eine stabile ID (`:key`) | bleibt | E3, E8. |
| `spread` über Populationen ist ein Compute-Pass | folgt E11 | Pool. |

### 2.14 Zeit und Auslösung

| Aussage v0.2 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| Alle Auslösungen sind Bedien-Events im Log | bleibt | B2 Regel 4 baut darauf. |
| `(cue :intro (recall Look :calm) :fade 4.0)`: Name als Keyword, Aktionen als Formen | Konflikt X5 (NK) | Korpus: `(Cue 1 "Einlass" :recall ruhe :set {…} :then […])`, Nummer und Name, Aktionen als Optionen und Records. |
| Tracking, Stacks, Verkettung, Bedienung mit Undo GO | bleibt | B2 Regel 2. |
| `defclock`; die Taktposition ist eine Kurve | folgt W6; sonst bleibt | Korpus: `Clock`. |
| Quantisierung | bleibt | |
| `defmodulator`, `modulate`; Modulatoren sind geloopte Kurven | folgt W6; sonst bleibt | Korpus: `Modulator`. B2 ist danach berichtigt. |
| Follow Actions | bleibt | |
| `deftimecode`; `:on-jump :seek`, Simulationen folgen `:on-seek` | folgt W6; offen NI | |

### 2.15 Eingaben und Bedienoberflächen

| Aussage v0.2 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| `fit-curve`; Commit mit `:all`, Tail mit `:latest` | bleibt | E15 kennt beide Lese-Arten. |
| Device-Actor als `defactor Tablet :behaviour Device (on (Samples batch) …)` | Konflikt W5 | Korpus: `(Pen … :api … :filter (OneEuro …) :fit (FitCurve …))`. |
| Overlay-Island `:local-predicted`, Stiftschicht pro Plattform | bleibt | |
| `defdesk`, `bindings`, `bind` mit `<->` und `->` | folgt W6 | Korpus: `Bindings`, `Bind`, `Panel`, `Button`, `Fader`. |
| Schutz gegen Fehlbedienung; "Undo GO vor Verhindern" | bleibt | Als Grundsatz auch für die Bestätigungen in B1 (X10). NE (02.12., `ne-abschluss.md` 6.1a F5, 6.1b G7): In `:develop` fragt ein Swap nie vorher, weil Zustand zurückkehrt; für Wirkungen nach außen gilt `:guard` mit `:arm` auch aus dem Programm (an NK). |

### 2.16 Vorschau, Übergänge und Komposition

| Aussage v0.2 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| Fork: `fork`, `in`, `apply`, `discard`; `:follow`, `:frozen`, `:ahead` | bleibt | Das ist der "Probelauf" von E19 (X11). Im Korpus 0-mal. NE 8.1 (03.12.): Der Debugger rechnet im Fork oder in einer Sitzung ohne Echtzeit; in `:show` und `:installation` gibt es auf dem Rechner der Show keinen Fork zum Debuggen. In `:develop` trägt der Fork auch die Vorschau, wenn die Sitzung angehalten ist. NE 8.2 (03.12.): Der Probelauf rechnet auf der CPU die berührten Islands und die festgehaltenen Ticks; die Vorschau des nächsten Cue (`:ahead`) kommt nach dem MVP. |
| `apply … :only [#…]`, Dreiwege-Merge über IDs | folgt W1 | |
| `apply` übernimmt Deltas: Werte morphen, Struktur per Hot-Swap | bleibt | E16 bis E19 sagen, was der Hot-Swap ist. |
| Bus: `defbus`, `preview`, `take`, `cut`, Übergänge | offen NK, W9 | Korpus: kein Bus; Szenenwechsel über `xfade` (`07`, `projekt/show`). |
| Vorbereiten: Warm-up, Zustände `:cold` bis `:live`, GO wird immer ausgeführt | bleibt | E18 (alles Neue vor dem Umschalten) und `:preload` passen dazu. NE (02.12., `ne-abschluss.md` 6.1b G2): Für Gesten in `:develop` gilt eine kurze Frist; was dann fehlt, "wird vorbereitet". |
| Move in Black, Tally | bleibt | NK. |
| `defcompose` mit `layer`, `stack`, `downstream`, `tap` | offen NK | Korpus: Komposition im Programm mit `over` (14-mal). Vorgabe aus NE (02.12., `ne-abschluss.md` 6.3 Punkt 11): `over` fängt nichts; eine Form für unabhängige Ebenen (jede darf für sich scheitern, Vorgabe "fällt weg", an der Ebene `:hold`) ist eine Umschreibung auf `try`. |

### 2.17 Raum und Ausgabe

| Aussage v0.2 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| `defsurface`, `sync-group`, `defvenue` | folgt W6 | Korpus: `Venue` 10, `Surface`, `Output`, `SyncGroup`, `EdgeBlend`. |
| Synchronität, Presentation Delay, Late Latching, Soft-Sync | bleibt | NL. E10 verweist Geräteverzögerungen ans Venue. |
| Ausgangsstufe, nicht über das Log | bleibt | E19: Ausgänge blenden über; S9. NE (02.12., `ne-abschluss.md` 6.3): `:fallback` gilt für jede Ursache, nicht nur bei technischem Ausfall; ohne Angabe hält der Ausgang, in `:installation` 30 Sekunden und dann Schwarz; dasselbe Wort an Geräten. |
| Previz; Kalibrierung auf der Werte-Ebene, im Show-Modus gesperrt | bleibt, W8 | |
| Import-Formate | bleibt | |

### 2.18 Betrieb, Rollen, Inhalte und Sicherheit

| Aussage v0.2 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| Rollen (auch `:llm`), Rechte `:edit`, `:operate`, `:content`, `:view`; Modi `:develop`, `:rehearsal`, `:show`, `:installation` | bleibt | B1 Regel 3 hängt die Bestätigung daran (X10). |
| Preflight: "Rot fragt nach, blockiert nie" | bleibt, ergänzt NE 8.2 (03.12.) | Dazu: Abdeckung (was unter dieser Fassung nie lief oder seither geändert ist), Kosten je Abschnitt gegen Takt und `Budget`, und je Island, ob sie sich nachrechnen lässt. |
| `defcall`, Calling | folgt W6 | NK. |
| Show-Lebenszyklus: Live-Branch, automatische Commits, letzte gute Revision, Nachlese | bleibt | E19 beschreibt dasselbe mit anderen Wörtern (X11). NE 8.2 (03.12.): Aufzeichnung und Nachlese stehen auf einer Regel: Was nicht exakte Islands lesen, steht im Journal, soweit es leicht ist; nachgerechnet wird mit Replay (exakte Welt) und Trockenlauf mit Aufzeichnung (der Rest). Der Probelauf vor dem Umschalten kommt in Phase 3. |
| `defcontent`, `defui` | folgt W6 | Korpus: `Content`, `Ui`, `Role`. |
| Sicherheit; signierte Revisionen | bleibt | |
| Optional: Understudy, Server-Standby, `defhealth`, Wartung, Panic | bleibt, ergänzt NE (02.12., 03.12.) | NL. `defhealth` ist der einzige Weg, auf dem eine Meldung von selbst nach außen geht, auch auf der letzten Stufe der Leiter (`ne-abschluss.md` 6.2 und Abschnitt 9, Punkt 4). Regeln über Meldungen, ihre Dauer und Zähler: NK. |

### 2.19 Werkzeuge und LLM

| Aussage v0.2 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| Alle Clients arbeiten über Deltas mit IDs | folgt W1 | Handles im Modell. Die Operationen des Delta-Formats hängen an W2. |
| Graph-Editor, eigene Anordnung in `.layout.json`, bidirektional mit dem Text | bleibt | Layout über Stellen statt IDs (W1). |
| Text-Editor: kanonischer Printer, IDs zeigen oder ausblenden | Konflikt W2; IDs entfallen W1 | |
| git: Merge-Treiber auf Graph-Ebene über IDs | folgt W1 | Merge über den Text. |
| Tests: Invarianten des Printers; `deftest` folgt | Konflikt W2; offen NM | Korpus: Deklaration `Test` (3-mal). NE 8.2 (03.12.): Der Trockenlauf ist eine Sitzung ohne Echtzeit wie `Test`; sein Drehbuch geht an NM. NF Schritt 1 (03.12.): `:run` ist ein Körper in der Island des Tests, kein `fn` (D4, P.21). |
| LLM als Mitarbeiter | bleibt | "sieht dieselben IDs": W1. |
| Inspector (Bereich, Einheit, Herkunft), Live-Werte und Textur-Vorschau; Showbook mit Live-Ansichten; "Diagnosen erscheinen in Presence, auch aus der Ferne" | bleibt, entschieden NE Schritt 3 (02.12.) | Regeln in `ne-abschluss.md` Abschnitt 7: neunte Invariante "Hinsehen ändert nichts"; vier Fälle, woher ein Wert kommt; der Grund, wenn es keinen gibt; welche Instanz gemeint ist. In `:show` und `:installation` liest Hinsehen nur. Wohin Ausgeleitetes angezeigt wird, geht an NK. "Diagnosen erscheinen in Presence": siehe 2.8 (Meldungen, NE Schritt 5). |
| Showbook: "Replay mit Log-Scrubber"; Tests: "Golden Images, Determinismus-CI" | bleibt, ergänzt NE 8.1 (03.12.) | Replay bleibt die exakte Welt. Für alles andere: festgehaltener Tick (jeder Modus), Mitschrift (`:develop`, `:rehearsal`), Aufzeichnung (8.2). Der Debugger nach NE9 mit `ne-abschluss.md` 8.1; `:develop` kann die laufende Sitzung anhalten. |

### 2.20 Kernsyntax und Standardbibliothek

| Aussage v0.2 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| Liste der Kernsyntax (27 Namen) | folgt E1 bis E15 | 17 Formen; Rest: W3, W5, X1. |
| Namensräume `core`, `show`, `time`, `sel`, `input`, `view`, `stage`, `ops` | bleibt | Der Korpus benutzt `core`, `input`, `stage`, `show`, `time`, `sel`. |
| `core`: `state` | entfällt E1 | |
| `core`: `send-to`, `defaults`, `on`, `call`, `task`, `after`, `catch`, `raise`, `unwrap-or`, `edit`, `why` | je nach Kapitel | W10, W5, NE, NG. |
| `def…`-Formen der Bibliothek (`defcontrol`, `defclock`, `defvenue`, …) | folgt W6 | |
| Wichtige Optionen (`:compute`, `:mode`, `:on-error`, `:on-seek`, …) | je nach Kapitel | W7, E15, NE, NI. |

### 2.21 Offene Punkte

"Ergonomie … für das LLM, ID-Erhalt (S5)" wird wegen W1 zu "Zuordnung bei Änderungen". Die übrigen Punkte bleiben offen wie notiert.

## 3 Blueprint v4, Kapitel für Kapitel

Der Blueprint sagt in §1: "wo beide abweichen, gilt die Spezifikation". Das bleibt für das Verhältnis von Sprache und Bau richtig, macht aber keine der beiden Fassungen zur Vorgabe für die Entscheidungen (Regel 1).

### 3.1 Zweck und Leitentscheidungen

| Aussage v4 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| 1 Eigener Host aus winit, wgpu, egui | bleibt | |
| 2 Stabile Identität: State, Deltas, Layout, Inspektion, Diagnosen hängen an Node-IDs | folgt W1 | Handles im Modell innerhalb einer Sitzung; über Fassungen hinweg Namen und Stellen. |
| 3 Alles geht durch das Journal; Werte umgehen den Compiler, nie das Journal | bleibt, W8; erweitert NE 8.2 (03.12.) | Erweitert: Auch was nicht exakte Islands von außerhalb lesen, steht im Journal, soweit es leicht ist; schwere Eingänge nur mit `record` (`ne-abschluss.md` 8.2). |
| 4 Die letzte gute Revision läuft weiter | geändert NE (02.12.) | Für bewusst Eingereichtes ja; Gesten in `:develop` werden mit Baustellen angenommen; nach Verlust des GPU-Geräts oder Hänger wird dort zuerst der Verursacher gesperrt (`ne-abschluss.md` 6.1a, 6.1b G4). |
| 5 Live und Bake sehen gleich aus | bleibt | E9 Regel 10, E10: Optimierung ändert die Bedeutung nicht. |
| 6 Nichts wird geraten; Fehler tragen ID, Ursachenkette, Fixes als Delta | bleibt; "ID" folgt W1 | Gleicher Grundsatz wie E16 Regel 4. |
| 7 Determinismus nur, wo er deklariert ist | bleibt | |
| 8 Tolerant lesen, strikt schreiben; kanonischer Printer | Konflikt W2 | |
| 9 Mechanismen, keine Pflichten | bleibt | |
| 10 Ein Rechner ist der Sonderfall eines Clusters | bleibt | |

### 3.2 Überblick der Laufzeit und 3.3 Host und Prozesse

| Aussage v4 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| Struktur als Delta ins Journal, durch Typcheck und Optimierer; Pin-Werte ins Journal und direkt in Slots | bleibt, W8 | |
| "Dinge mit Lebenszyklus (Geräte, Dienste, Sitzungen) sind Actors" | Konflikt W5 | |
| "Elemente mit Identität laufen über `for-each :key`" | bleibt | E3. |
| "die GPU bestimmt Anzahlen" | bleibt | E10 Grundsatz; E11 schiebt GPU-bestimmte Zahlen neuer Elemente auf später. |
| Ein Prozess pro GPU, Threads, Present-Schicht, Late Latching, Betriebsarten | bleibt | |
| Fallback-Prozess, Device Lost (Pipeline-Cache, Snapshot plus Journal), späte GPU-Fehler | geändert NE (02.12.) | Wie oben (`ne-abschluss.md` 6.4). Vorgaben an v5: der vorige GPU-Wert bleibt, bis der neue feststeht (Spike); Budget vor dem Befehl; Grenze für das Neuanlegen des Geräts; Spur, die einen Absturz übersteht; Abbruch im Plugin fangen; Wechsel der Zellwerte in einem Schritt; kein leeres Fenster vor dem Notbild, und ob der Fallback-Prozess einen Reset des Treibers übersteht. E18, E6. |
| Backends und Fähigkeitsmatrix; Ausweichpfade über `(capability …)` | bleibt | Im Korpus nur `:capabilities` an `defnative`. Raytracing, Mesh Shader, Ray Query, `GpuMesh` prüft kein Programm (X17). |

### 3.4 Compiler-Pipeline

| Aussage v4 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| "Das Patch-Modell im Speicher ist die Wahrheit; der Text ist seine kanonische Projektion" | Konflikt W2 | Spezifikation: "Der Text ist die Wahrheit". |
| Lexer logos, fehlertoleranter CST im rowan-Stil, salsa | bleibt | |
| IDs mit 6 Zeichen in der Datei; Node ohne ID ist neu; doppelte ID | entfällt W1 | |
| Let-Namen sind Labels, keine IDs | folgt W1 | Namen tragen die Identität über Fassungen. |
| Textreihenfolge bestimmt die Reihenfolge der Effekte | bleibt | |
| Invarianten `parse(print(m)) == m`, `print(parse(t)) == fmt(t)`; Tabelle der Printer-Ausgabe | Konflikt W2 | |
| Delta-Format `(edit :base n …)` mit `:dry-run`, Inversen, Journal | bleibt | Entspricht E19 (Prüfen, alles oder nichts, zurück). NE 8.2 (03.12.): `:dry-run` fragt den Plan ab und ist kein Trockenlauf; im Code auseinanderhalten. |
| Operationen `add-node`, `connect`, `disconnect`, `label`, `move`, `replace-text` über IDs | folgt W1, hängt an W2 | Adressen sind Handles oder Stellen. Ob `connect` zu verschachtelten Ausdrücken passt, hängt am Printer. NE (02.12., `ne-abschluss.md` 6.1a F9): Eine Geste ist eine Transaktion und ein Swap; `disconnect` hinterlässt ein Loch `_`, `add-node` eine unbenutzte Bindung; ein Swap trägt die Angabe "Zwischenstand". |
| Änderungen von außen werden über IDs abgeglichen; fehlende IDs per "Format on Save" | entfällt W1 | Zuordnung nach E16. |
| Typcheck: Vorwärtsinferenz, Monomorphisierung, `HasField`, Exhaustiveness | bleibt | |
| "Lifting erst, wenn die Eingangstypen feststehen; `(List v)` steht für die ganze Liste" | Konflikt W4 | |
| Rate-Analyse Const < OnChange < PerFrame < PerElement | bleibt | Ausgangslage für NF ("Rechnen nur bei Änderung"). NF Schritt 3, erster Teil (03.12.): bleibt als Analyse für `explain`, Hoisting und Hinweise; die Raten sind keine Bedeutung. Ob sich etwas in einem Tick geändert hat, sagen die Change Stamps. |
| salsa-Queries; `set-pin` umgeht den Typcheck | bleibt, W8 | |
| Diagnosen mit ID, Code, Ursachenkette, Kandidaten, Fixes als Delta | bleibt; "ID" folgt W1; ergänzt NE Schritt 5 (03.12.) | Bleibt für den Text (`check`, Compiler); ein fehlendes Modul ist eine Diagnose mit allem, was daran hängt. Meldungen der Laufzeit haben dieselbe Gestalt ohne Fix, mit Ursache, Stufe, Zustand, Zähler und Dauer, als Text und als JSON (`ne-abschluss.md` Abschnitt 9, Punkt 2). |
| Optimierer: IR mit Hash-Consing, Regeln, IEEE-sicher, `:fast-math` nie in `:exact` | bleibt | |
| Fusion, Zugriffsmuster, Grund-Codes, `check --plan` | bleibt | E10 nennt dasselbe `explain` (X11). |
| Kostenregel "neu berechnen oder speichern", live mit Hysterese; Hints `^materialize`, `^inline` | bleibt | Gehört zum offenen Einzelpunkt "Schedule zu E10". Die Hysterese hier betrifft Fusion, nicht den Ort von Zustand. NE Schritt 3 (02.12.): `^materialize` leitet nichts aus; ein Wert ohne Zustand, den nichts braucht, wird nicht gerechnet. Ausleiten ist `readback`. NF Schritt 3, erster Teil (03.12.): `^materialize` gibt auf der GPU einem kleinen Ausdruck ein eigenes Ergebnis, das stehen bleibt. |
| "`observer`-Nodes sind nur Roots, wenn ihre Ansicht sichtbar ist; `bypass` reicht den primären Input durch" | entfällt, NE Schritt 3 (02.12.) | Ein Blick gehört dem Werkzeug und steht nicht im Programm; was auf einem Ausgang erscheinen soll, ist Programm (`hud`, umstecken). `bypass` als Geste geht an NF. NF Schritt 3, erster Teil (03.12.): Abschalten und Überbrücken sind Gesten, die Programmtext mit `if` schreiben; mit einem Literal als Bedingung ist das Umschalten eine Wertänderung. Der "Memo-Cache für schwere reine Nodes" aus demselben Satz von v4 geht in der Zusage "nur bei Änderung" auf. |
| Live gegen Bake: Literale als Uniforms, Uber-Kernel pro Enum | bleibt, W8 | NF Schritt 3, erster Teil (03.12.): `:const` entfällt als Angabe; gebacken wird beim Export. |

### 3.5 Interpreter, Wertemodell und Journal

| Aussage v4 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| DAG-Interpreter mit Slots, Change Stamps, Early Cutoff | bleibt; zugesagt, NF Schritt 3 (03.12.) | Ausgangslage für NF. Zu prüfen gegen E13/E14 (Takte, `every-when`). Geprüft gegen E13 und E14, ohne Befund. NF Schritt 3, erster Teil (03.12.): Was sich nicht geändert hat, wird nicht neu gerechnet (zugesagt für alles, was nicht klein ist), und es läuft nur, was der Tick braucht. "Geändert" heißt bitweise anders, auf der GPU neu gerechnet. Fehler bleiben nicht stehen. |
| Schedule: "nur Steps, die von Senken, Effekten oder aktiven Inspektoren erreichbar sind" | geändert, NE Schritt 3 (02.12.) | Widersprach `kern.md` 4.1 Nummer 6 (Zustand läuft mit seinem Kontext). Wurzeln sind Senken, Wirkungen und Zellen. Ein Blick fügt nur Schritte ohne Zustand hinzu, und nur in `:develop` und `:rehearsal`. |
| `frame-delay` zerlegt in Source und Commit | folgt E1 | Die Form heißt `prev`. |
| "Kernel-Instanzen hängen an `(NodeId, Signatur)` …; bei Typänderung `migrate()` oder Reset" | folgt W1, E16, E17 | |
| Langsame Nodes liefern den letzten Wert plus `Pending` | bleibt | NE, NG. |
| Readback als Node; in replizierten Islands nur `:offset k` | folgt E10 | `:latest` oder `:delay k`. |
| Wertemodell: Pod, Shared, Gpu, Media, Event; Fehler und `Pending` als Status des Slots | bleibt | NE: Das ist der "Fehlerstatus", auf den E3, E9, E10, E11 verweisen. |
| Shared (`List`) als `Arc` mit Copy-on-Write | folgt E8 | Persistente Strukturen. §14 nennt `rpds`, E8 nennt `im` (X14). |
| Kernels schreiben an Ort und Stelle, kopiert wird nur bei Fan-Out | bleibt | E1 Regel 3, E8. |
| Zeit ganzzahlig | bleibt | E13. |
| Werte und Struktur: Konstanten-Slot pro Literal, `#[pin(structural)]`, zwei Revisionszähler | bleibt, W8 | NF Schritt 2 (03.12.): "strukturell" ist eine abgeleitete Eigenschaft eines Parameters (`kern.md` 3 Nummer 9); `#[pin(structural)]` bleibt die Angabe an nativem Code. `:const` entfällt (NF Schritt 3, erster Teil). |
| Journal: jeder zustandswirksame Eintrag; Replay; Snapshots; ein Format | bleibt, genauer NE 8.1 | E6, E19. NE 8.1 (03.12.): Festgehaltener Tick, Mitschrift und Aufzeichnung haben dasselbe Format. "Replay … visuell gleich für `:visual`" gilt nur ohne eigenen Zustand; mit eigenem Zustand nur ab einem Stand und mit den Eingängen von damals. Zehnte Invariante "Noch einmal gleich". |
| "Die Patch-Datei ist eine Ansicht des Journals, geschrieben vom Printer" | Konflikt W2 | |

### 3.6 GPU-Pfad

| Aussage v4 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| `GpuFrame` als Daten; Struktur ändert sich nur mit der Strukturrevision | bleibt | |
| Zeiten pro Pass, zugeordnet zur Node-ID | folgt W1 | |
| `GpuList`: Buffer, Kapazität, Count auf der GPU; stabile Kompaktierung; Überlauf; wächst wahlweise | Konflikt X13 | E11: Pool mit festen Plätzen und Generation, kein Zusammenschieben, Kapazität fest. |
| `GpuValue` | bleibt | E9 Regel 1: Raster mit null Dimensionen. |
| `Blas`, `Tlas`, `Hit`, `GpuMesh`, `ray-query`, `mesh-draw`, `compute-geometry` | bleibt | Vom Korpus nicht geprüft (X17). E12 kennt Geometrie nur als unveränderlichen Wert. |
| Codegen nach WESL; Records zu Structs; Live-Literale zu Uniform-Feldern; strukturelle Pins zu `override` | bleibt, W8 | |
| Kommentare mit IDs, Source Map mit Node-ID | folgt W1 | |
| Import von WGSL als Nodes; Slots mit `fn`-Delegates | bleibt | E12 Slot-Vertrag; Korpus `defop … :wgsl`. NJ. NF Schritt 1 (03.12.): Slots nehmen reine Funktionen, deren Code am Aufruf feststeht; eingefangene Werte werden Uniforms oder gebundene Texturen. |
| Inspektion mit Debug-Ausgang | bleibt, ergänzt NE Schritt 3 (02.12.) | Entsteht erst, wenn jemand hinsieht, und verschwindet danach; kein Swap, kein Eintrag im Journal; nur in `:develop` und `:rehearsal`. In `:show` und `:installation` liest Hinsehen nur; was dort zu sehen sein soll, leitet das Programm aus (`readback`). Scheitert der Kernel mit Debug-Ausgang, läuft wieder der ohne; kein Swap wird deswegen zurückgenommen. |
| "`check --show` garantiert keinen Compile während der Show" | bleibt, bestätigt NE Schritt 3 | Gilt für das laufende Programm und fürs Hinsehen. Ein eingereichter Swap übersetzt weiter im Hintergrund. |
| Ressourcen: persistente an der Node-Instanz, transiente aus dem Pool | bleibt; "Node-Instanz" folgt W1 | E18 sagt dasselbe genauer (vier Arten). |
| Größen relativ zur Ausgabe `(rel 0.5)` | bleibt | E9 Regel 12. |
| Verlauf: an Ort und Stelle, Ping-Pong, Ringpuffer `history :depth n` | bleibt | `history` ist nirgends als Operator definiert. |
| "Verläufe überleben Hot-Reload"; bei Auflösungswechsel skaliert | bleibt | E9 Regel 11, E17 `:resize`. |
| Feedback rechnet pro Sekunde (`:decay-per-second`) | offen NM | Korpus: `(* 0.96)` pro Tick (`20a`), also von der Bildrate abhängig. |
| Hot-Swap atomar an der Frame-Grenze; Migration über Feldnamen; doppelt gepuffert; Generationsnummer; Pipeline-Manifest; `check --show` | bleibt | E16 bis E19 führen es aus. |
| `:swap (fade 0.5)` wahlweise, Standard harter Schnitt | bleibt, W9 | |

### 3.7 Engines für den Live-Betrieb

| Aussage v4 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| Live-Konzepte laufen auf der Werte-Ebene, kein Compile | bleibt, W8 | |
| Arbitration: Regel und Stufen | bleibt | |
| "Release-Morphs sind Processes" | folgt W3 | Wortlaut. |
| Arbitration für große Populationen als Compute-Pass auf der GPU | Konflikt X15 (NK) | B2 Regel 1: Zustand der Show-Engine ist exakt, also CPU. E15: Island `show`. |
| Sechs Formen auf drei Kernen, Daten in Werte-Slots | bleibt | Großschreibung W6. |
| Fork, Warm-up, Move in Black, Tally, `compose`, Ausgangsstufe | bleibt | |
| Bus und `xfade`: beide Quellen laufen im Übergang, reiner Werte-Unterschied wird Morph | bleibt, W9 | Das ist die fehlende Bedeutung der Umschreibung `xfade`. |

### 3.8 bis 3.10 Eingabe, Verteilung, Actor-Laufzeit

| Aussage v4 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| Geräte sind Device-Actors; Stiftschicht; `fit-curve` an der Quelle | bleibt; Schreibweise W5 | |
| `defdesk`, `defstream`, `defsignal` in der Tabelle der Eingaben | folgt W5, W6 | |
| Session-Protokoll, Transport, Rollen | bleibt | |
| Log-Replikation, Zustellung, Ordnung, Versiegeln, Determinismusklassen, `:verify` | bleibt | Gleich der Spezifikation 2.7. NL. |
| Revisionen als Log-Einträge in zwei Phasen; Vorschau im Fork; `:ready-timeout` | bleibt | In E19 aufnehmen. |
| Snapshots, Late Join, `:on-seek`; Nachrechnen im Hintergrund-Fork, danach Crossfade | bleibt; offen NI | |
| Sync-Gruppen, Redundanz | bleibt | NL. |
| Actor-Laufzeit: Supervision, Mailboxen, nur über Ports, durch das Journal | bleibt | |
| Device-Actors überleben den Neustart einer Island | bleibt | E18: Geräte gehören dem Host. NE (02.12., `ne-abschluss.md` 6.1b G1): In `:develop` schließt ein Gerät nicht, weil seine Benutzung verschwindet; Schonfrist. |

### 3.11 und 3.12 Editor, git, LLM-Schnittstelle

| Aussage v4 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| Drei gleichwertige Ansichten: Graph, Text, Spezial-Editoren | bleibt | |
| Layout in `.layout.json` über Node-IDs; Handpositionen haben Vorrang | folgt W1 | Über Stellen; nach Änderungen von außen über die Zuordnung. |
| Text: kanonischer Printer, IDs zeigen | Konflikt W2; IDs entfallen W1 | |
| Dateien `.patch`, `.layout.json`, `.pipelines` | Konflikt X2 | Korpus: `.fuga`. |
| Merge-Treiber auf Graph-Ebene über IDs; für den Anfang tree-sitter und mergiraf | folgt W1 | Der Anfang wird der Normalfall. |
| Show-Lebenszyklus | bleibt | |
| MCP: `patch://current` als kanonischer Text mit IDs | folgt W1; hängt an W2 | Handles als Ansicht. |
| MCP-Tools `apply_patch_delta`, `set_pin`, `inspect_pin`, `capture_viewport`, `why`, `check` | bleibt | E6: "Zustand neu starten" und E10: `explain` kommen dazu. NE Schritt 3 (02.12.): `inspect_pin` und `capture_viewport` nehmen den Weg zur Instanz statt einer Node-ID; ohne Weg keine stille Wahl; in `:show` und `:installation` nur, was vorliegt. |
| MCP-Ressource `scene://stats` ("Zeiten pro Pass und Fusionsgruppe, VRAM pro Node, Kompilierzeiten, Cache-Treffer") | bleibt, ergänzt NE Schritt 5 (03.12.) | Teil der Zähler und Messungen, die ohne Zutun in jedem Modus entstehen und sich nach Marken schneiden lassen (`ne-abschluss.md` 8.2 Punkt 5, Abschnitt 9 Punkt 7). Dazu kommen die Meldungen als Liste und der Bericht der Sitzung als Wert. |
| Sichtbar im Graph: "Live-Werte an Drähten, Debug-Overlays" | bleibt, NE Schritt 3 (02.12.) | Mit den Regeln aus `ne-abschluss.md` Abschnitt 7; das Werkzeug zeigt schon in `:develop` und `:rehearsal`, welche Blicke in `:show` dunkel wären. |
| Showbook nach dem MVP, rerun als Vorlage für Aufzeichnung und Scrubbing; Skill `debugging` ("`why`, `inspect_pin`, `check --plan`, Replay, minimaler Patch") | bleibt, ergänzt NE 8.1 (03.12.) | Der Skill nennt den festgehaltenen Tick; festhalten, lesen und wiederholen kommen als MCP-Werkzeuge dazu. Phasen mit 8.2 und §15. |
| "IDs machen Zeilen für Suchen-und-Ersetzen eindeutig" | entfällt W1 | Ersatz: Blöcke über Namen adressieren. |
| Produkt-Skills | bleibt | Inhalt folgt den Entscheidungen. NE Schritt 5 (03.12.): `reporting` ("minimaler Patch, Journal-Ausschnitt, Version, Venue") nimmt dazu die Meldung und den festgehaltenen Tick. |

### 3.13 bis 3.17 Sicherheit, Bausteine, MVP, Prozess, offene Punkte

| Aussage v4 | Urteil | Was gilt oder fehlt |
| --- | --- | --- |
| Sicherheit und Lizenzen | bleibt | |
| Rust-Bausteine und Ökosystem-Recherche | bleibt | Name "ShowLisp" wird Fugator. "Property-Tests für Spread-Lifting": W4. Selbst zu bauen "Pretty-Printer, der … stabile IDs nutzt": W1, W2. NE Schritt 5 (03.12.): `tracing` und `tracing-opentelemetry` ("Telemetrie") tragen die Messungen; sie liegen getrennt vom Journal und gehören nicht zur Sprache. |
| MVP: "Parser, kanonischer Printer, IDs, …, Hot-Swap mit Zustandserhalt" | folgt W1; Printer W2 | |
| Spike S5 "ID-Erhalt bei Änderungen" | folgt W1 | Wird "Zuordnung bei Änderungen", geprüft an Fassungspaaren. |
| Phasen 0 bis 4 | Konflikt X16 | Daneben gibt es die Stufen L0 bis L5 des Kern-Entwurfs und die Stufen 0 bis 3 von ND. NE 8.2 (03.12.): Vorschlag für §15 in `ne-abschluss.md` 8.2 Punkt 8. Entschieden ist davon nur der CPU-Probelauf in Phase 3 (N24 Punkt 7). |
| Entwicklungsprozess: Spezifikation als Referenz, Regeln mit Nummern, jedes Beispiel ein Testfall | bleibt | Der Korpus ist diese Sammlung von Beispielen. "kanonische Form" als erwartetes Ergebnis: W2. |
| §16: Die Engine "protokolliert … in jeder Probe die Zeit vom OS-Zeitstempel eines Stift-Events bis zum Present sowie Present-Zeitstempel, verlorene und doppelte Frames pro Ausgang. Ein Bericht nach der Probe erzeugt Issues, wenn ein Budget überschritten ist." | bleibt, ergänzt NE Schritt 5 (03.12.) | Das ist der Bericht der Sitzung (`ne-abschluss.md` Abschnitt 9, Punkt 10): ein Wert für Editor, Agent und Tests, mit Meldungen, Eingriffen der Runtime, Abdeckung, Kosten je Abschnitt, Bildern, Speicher und Platz. Gemessen wird in jedem Modus, nicht nur in der Probe. |
| Orakel "Hot-Swap: Zustandserhalt beim Tausch auf eine äquivalente Revision", "Replay" | bleibt | Zwei der acht Invarianten der Gesamtprüfung. NE 8.1 (03.12.): dazu Ticks festhalten und wiederholen als Test der zehnten Invariante. |
| Offene Punkte der Architektur | bleibt | |

## 4 Entscheidungen und ihr Platz

Vorschlag für die Gliederung der Sprachspezifikation v0.3. In Klammern: woher der Inhalt kommt.

| Nr | Kapitel | Inhalt aus |
| --- | --- | --- |
| 1 | Zweck und Leitprinzipien | v0.2 Kap. 1; W1, W2, W8, W9 |
| 2 | Schreibweise: Lexik, Listen der Formen (Kern, Umschreibungen, Deklarationen), Reihenfolge der Effekte | v0.2 Kap. 2; Kern-Entwurf; W6, W10, X1 |
| 3 | Module, Namen, Projekt | v0.2 Kap. 3; NH, X2 |
| 4 | Typen und Definitionen | v0.2 Kap. 4; W3, W4; NJ |
| 5 | Zustand: `prev`, Kontext, Startwerte, `reset-when`, `(entered?)`, IDs und Zufall | **neu**; E1, E3 bis E8 |
| 6 | Sammlungen und Schleifen: `for-each`, `fold`, `iterate`, Aggregate, Liste, Pool, `Seq` | v0.2 Kap. 5; E2, E3, E8, E11 |
| 7 | Takte und Islands: Takte, `every-when`, Ports, Lesen zwischen Takten | v0.2 Kap. 6; E13, E14, E15 |
| 8 | GPU: Raster, Lifting, Schleifen und Readback, Zeichnen | **neu**; E9, E10, E12; W7 |
| 9 | Delegates, Reinheit, Rechnen nur bei Änderung | NF; v4 Rate-Analyse |
| 10 | Lesen, Schreiben, Effekte nach außen | v0.2 Kap. 6 (Senden); NG; E6 (`Stored`, `Save`) |
| 11 | Fehler | v0.2 Kap. 8; NE |
| 12 | Zeit: Show-Zeit, Springen, Abläufe, Rechnen ohne Echtzeit | v0.2 Kap. 7 und 14 (Teile); NI |
| 13 | Ebenen der Änderung, Log und Journal | v0.2 Kap. 7 (Log); W8 |
| 14 | Identität und Hot-Swap | **neu**; E16 bis E20, B1; W1 |
| 15 | Vorschau: Fork | v0.2 Kap. 16 (Fork); E19 Probelauf |
| 16 | Actors, Streams, Geräte | v0.2 Kap. 9, 10, 15; W5; NG, NJ |
| 17 | Replikation und Cluster | v0.2 Kap. 7; NL |
| 18 | Raum und Ausgabe, Venue | v0.2 Kap. 17; NL |
| 19 | Show-Engine: Controls, Arbitration, Presets, Cues, Zeitachsen, Bindings, Selektion | v0.2 Kap. 11 bis 14; E15, B2; NK |
| 20 | Übergänge und Komposition: Bus, `xfade`, `compose` | v0.2 Kap. 16; W9; NK |
| 21 | Betrieb, Rollen, Inhalte, Sicherheit | v0.2 Kap. 18 |
| 22 | Werkzeuge und LLM | v0.2 Kap. 19; W1, W2 |
| 23 | Auswege: native Operatoren, WGSL, WASM | v0.2 Kap. 3 (Pakete); NJ |
| 24 | Standardbibliothek und Glossar | v0.2 Kap. 20; NM |
| 25 | Offene Punkte | |

Der Blueprint behält seine 17 Kapitel. Eingriffe: §1 (Leitentscheidungen 2 und 8), §4 (IDs, Printer, Delta-Format, Lifting), §5 (`prev`, persistente Strukturen, Identität der Instanzen), §6 (GPU-Typen, Hot-Swap mit Planer und Zuordnung aus E16 bis E19), §11 und §12 (Layout, Merge, Adressen), §15 (MVP, Spikes, Stufen), dazu der Name.

| Entscheidung | Spezifikation v0.3 | Blueprint v5 |
| --- | --- | --- |
| E1, E4, E5, E6, E7 | 5 | §5 Interpreter |
| E2 | 6; Ports nach 7 | §4 Typcheck |
| E3 | 5, 6 | |
| E8 | 5 (IDs, Zufall), 6 (persistente Strukturen), 8 (Ebene der Bedingung) | §5 Wertemodell |
| E9, E10, E12 | 8 | §4 Optimierer, §6 |
| E11 | 6, 8 | §6 GPU-Typen |
| E13, E14 | 7 | §5 |
| E15 | 7; Show-Island nach 19 | §7 |
| E16, E17, E19, B1 | 14 | §5, §6 E, §9 |
| E18 | 14 | §6 D |
| B2 | 19 | §7 |
| Kern-Entwurf (nirgends geschrieben) | 2 | §4 |

## 5 Wurzeln

Annahmen der alten Dokumente, die der Kern-Entwurf oder die Entscheidungen verlassen haben, ohne dass eine Entscheidung es nennt. An jeder hängen mehrere Zeilen der Tabellen oben.

| Nr | Frage | Alte Dokumente | Entscheidungen und Korpus | Stand |
| --- | --- | --- | --- | --- |
| W1 | Wo steht die Identität? | IDs in der Datei; State, Deltas, Layout, Merge hängen daran | E1 Regel 4, E16: Namen und Stellen; Korpus ohne IDs | **entschieden 01.12.**: Handles im Modell innerhalb einer Sitzung, keine IDs in der Datei; über Fassungen und für Text von außen die Zuordnung nach E16 |
| W2 | Wer bestimmt die Gestalt des Textes? | Kanonischer Printer; "Modell ist die Wahrheit, Text seine Projektion" (v4) gegen "Text ist die Wahrheit" (v0.2); der Printer wählt `let`, Verschachtelung, `\|>` und vergibt Labels; die Datei ist eine Ansicht des Journals | Korpus von Hand gesetzt, mit Kommentaren; keine Entscheidung | **entschieden 01.12.**: die Datei ist die Wahrheit, verlustfreier Syntaxbaum; Struktur gehört dem Autor; Werkzeuge ändern gezielt; kanonische Form nur für neu Geschriebenes und als Formatierer; getippter Text gilt erst mit dem Einreichen; Stellen am entzuckerten Baum |
| W3 | Gibt es Operation und Process als zwei Arten? | `defop` rein und liftbar, `defprocess` mit State | E1: `prev` in jedem `defop`; E2: Reinheit ist eine abgeleitete Eigenschaft; der Korpus benutzt `defprocess` für Abläufe | **entschieden 01.12.**: eine Form `defop`; Zustand wird abgeleitet und an der Benutzung geprüft; `:pure` als freiwillige geprüfte Zusage; Methoden von Interfaces sind rein |
| W4 | Werden Operatoren über Listen geliftet? | Ja, elementweise, modulo der Längen | E2: `for-each` ist die einzige Form pro Element, kürzeste Länge; E9: Lifting nur für Raster | **entschieden 01.12.**: kein stilles Lifting über Sammlungen; ausdrücklich mit `for-each`, im Kreis mit `:wrap true` (die erste Sammlung bestimmt die Länge) |
| W5 | Sind Actors, Streams und Generatoren Formen der Sprache? | Sechs Kernformen | Korpus: Deklarationen (`Actor`, `Stream`, `Pen`, `Http`, …); `defgenerator` nie | **entschieden 01.12.** (Weg B: Zustand in Fuga nur in Islands; `Actor` mit Handler entfällt) |
| W6 | Wie sehen Deklarationen aus? | Rund 30 kleingeschriebene Formen der Bibliothek (`defcontrol`, `cues`, `defvenue`, …) | D1: großgeschriebener Kopf ist der Record-Typ; 42 Arten im Korpus; Ausnahme `defsignal` | **entschieden 01.12.**: großgeschriebener Kopf, der zugleich der Record-Typ ist; `defsignal` wird `Signal` |
| W7 | Was bestimmt, ob etwas auf CPU oder GPU liegt? | Platzierung pro Node nach Kostenregeln mit Hysterese; `:on :gpu` | E9 bis E11: folgt aus Typ und Verwendung; `:domain :gpu`; B1 hängt die Klasse von Zustand an den Ort | **entschieden 01.12.**: Ort folgt aus Typ und Stelle; nie stilles Ausweichen auf die CPU, sondern Fehler mit Ausweg; Pool liegt auf der GPU außer `:domain :cpu` (ändert E11); Zusage `:gpu` am `defop`; Node-Browser filtert nach dem, was die Stelle verlangt |
| W8 | Gelten die vier Ebenen der Änderung und die lebenden Literale weiter? | Struktur, Werte, Inhalte, Bedienung; Literale sind Slots und Uniforms, `set-pin` ohne Compile, `#[pin(structural)]`, `:const` | Nirgends erwähnt; ND regelt nur Struktur; E18 Regel 7 passt dazu | **entschieden 01.12.**: vier Ebenen gelten; Wertänderung = gleicher Baum, Literal an einer Wertstelle, kein Compile; Strukturstellen leitet der Compiler nach der Wirkung ab; ein Ablauf über den Planer; Basis eines Swap mit zwei Zählern. Erledigt B6 und S1 |
| W9 | Was geschieht am Bild bei einem Strukturwechsel? | v0.2: "Struktur crossfadet", `xfade` und `switch` als Regions; v4: harter Schnitt, `:swap (fade …)` wahlweise | E7: `xfade` ist Umschreibung; E19 Regel 16: Ausgänge blenden über | **entschieden 01.12.** (Übergang gehört dem Auslöser; `xfade` nach Gewichten; Swap schneidet hart, Ausgang blendet auf Wunsch) |
| W10 | Welche Schreibweise gilt, wo Korpus und v0.2 abweichen? | `(let x e)`; Felder im Vektor; benannte Ausgänge; ein positionelles Argument; `send-to`; `(hz 120)`; `use` im Modulkopf; `:derive` | `(let [x e] körper)`; Felder ohne Vektor; `-> Typ`; mehrere positionelle Argumente; `(send w -> port)`; `:tick 120`; `(use a b)`; Form `derive` | **entschieden 01.12.**: der Korpus gilt; die Regel für positionelle und Keyword-Parameter ist K1 in `kern.md` |

## 6 Konflikte und offene Punkte je Gruppe

Nummern X… wie in den Tabellen. "Ausgangslage" nennt, was die alten Dokumente zur Gruppe schon regeln.

**Kern (Formenliste).**
- X1: `switch`, `repeat`, `loop`, `yield` sind in v0.2 Regions bzw. Teil von `for-each`; keine Entscheidung nennt sie. Im Korpus stehen beide nur in `21`: `switch` im Bild-Teil als Auswahl ohne Blende (N21.8), `repeat` als Schritt im `defprocess` (berichtigt am 01.12.). Erledigt durch K3 (`../kern.md` 10.2): keine Formen.
- X4: Namen doppelt belegt. `merge`: Ports (E2) und Streams (v0.2); erledigt durch W5, `merge` gehört nur noch den Ports. `reduce`: gestrichen in E2, in v0.2 Leitprinzip 4 eine Reduktion von Eingängen; erledigt (`kern.md` 10.1, F7).
- X9: `defsignal` steht als einzige kleingeschriebene Deklaration im Korpus. Erledigt (W6, `kern.md` 10.1, F6): in `21` ein `Trigger`.
- Entschieden, aber im Korpus unbenutzt: siehe Abschnitt 1. Offen aus `stand.md`: ob `|>` Kernform oder Umschreibung ist.

**ND Identität und Hot-Swap.**
- Ausgangslage: v0.2 Kap. 7 (Log, Revisionen in zwei Phasen, Snapshots), Kap. 8 (kein Commit bei Fehler, Rückrollen), Kap. 16 (Fork); v4 §4 (Delta-Format), §5 (Werte und Struktur, Journal), §6 D und E.
- X6: Zustand von Actors und Streams beim Hot-Swap ist nirgends geregelt (E18 Regel 8 nennt Actors nur als Besitzer). Beantwortet durch W5: Zustand in Fuga liegt in Islands (E16, E17); Geräte, Verbindungen und Streams folgen E18.
- X8: Vorgabewert an Feld oder Pin in drei Schreibweisen: an dritter Stelle (v0.2), `:default` (Korpus, 75-mal, meist an `Control`), `:else` (E17). Erledigt durch N11 (`nd-abschluss.md`): `:init`, `:default`, `:else`.
- X10: Wer einen Verlust bestätigt (B1 Regel 3). v0.2 hat dafür Rollen, Rechte und Modi, dazu die Grundsätze "Undo vor Verhindern" und "Rot fragt nach, blockiert nie". Vorschlag: Bestätigen kann, wer den Swap anwenden darf; exakt und geschützt nur ein Mensch; der Editor von selbst nur ohne Kandidat. Erledigt durch N20 (`nd-abschluss.md`, Block 3).
- X11: Begriffe. Fassung und Revision; Probelauf und Fork; Stand, Ablage und Snapshot; Plan und `check`; `explain` (E10) und `check --plan` (v4); gesperrte Show und Modus `:show`; Rückfall und "letzte gute Revision". Erledigt durch N23 (`nd-abschluss.md`, Block 4).
- X12: `:authoritative` fehlt in B1. Ob `readback … :latest` in einer replizierten `:visual`-Island erlaubt ist, sagt E10 nicht (v0.2: nur fester Versatz). Erledigt durch N14.
- X16: drei Stufenschemata: Phasen 0 bis 4 (v4), Stufen L0 bis L5 (Kern-Entwurf, in `befunde.md` benutzt), Stufen 0 bis 3 (ND). Erledigt durch N24: Gezählt wird nur in den Phasen aus Blueprint §15; L0 bis L5 entfällt, die Stufen von ND bleiben als Baureihenfolge ohne eigene Zählung.
- E19 Regel 5 lehnt im Cluster nach der Frist immer ab; v0.2 unterscheidet nach Modus (`:ready-timeout`: in der Probe Wechsel und Late Join). Erledigt durch N21.
- E18 Regel 9 (Dateien neu laden mit Hash im Journal) ist in v0.2 die Ebene "Inhalte" mit den Einträgen Aktivierung und `(ready …)`.
- B6 ist durch W8 beantwortet, sobald W8 entschieden ist. B3 bis B5 und B8 gelten nach W1 nur für Text von außen. B7, B9, B10 erledigt (N7, N9, N10).
- Die Vorschläge der Gesamtprüfung (Liste in `korpus/stand.md`) sind mit den Blöcken 1 bis 3 von `nd-abschluss.md` entschieden, zum Teil in anderer Fassung.

**NC GPU (abgeschlossen; Nachtrag nötig).**
- X13: `GpuList` (v4: kompaktiert, Count auf der GPU, wächst wahlweise) gegen Pool (E11: feste Plätze, Generation, kein Zusammenschieben).
- X17: Raytracing, Ray Query, Mesh Shader, `GpuMesh`, `compute-geometry` stehen im Blueprint und in keinem Programm.
- Offen wie bisher: Koordinatenraum für 2D; Schedule zu E10 (v4 hat dafür die Kostenregel und die Hints `^materialize`, `^inline`).

**NE Fehler (abgeschlossen am 03.12.2026, `ne-abschluss.md` Abschnitt 10).**
- Ausgangslage: v0.2 Kap. 8 ganz (Status Error und Pending, `:on-error`, kein Commit bei Fehler, `:nan-guard`, `Result`, `try`, `catch`); v4 §5 (Fehler und `Pending` als Status des Slots), §4 (Diagnosen).
- X3: In-place als Optimierung (E1 Regel 3, E8) gegen Rückrollen auf den letzten guten Zustand (v0.2: `:in-place` nur ausdrücklich). Erledigt am 02.12. durch NE Schritt 1 (`ne-abschluss.md` 5.2b, Folge 5).
- Der Korpus schreibt `try … :else`, `or-else`, `freeze-last`; `:on-error` nie.
- Schritt 3 (02.12.): v4 §5 (Schedule nach Erreichbarkeit, auch von aktiven Inspektoren) und §4 (`observer`-Nodes) gegen `kern.md` 4.1 Nummer 6 (Zustand läuft mit seinem Kontext). Erledigt: Wurzeln sind Senken, Wirkungen und Zellen; `observer`-Nodes entfallen; neunte Invariante "Hinsehen ändert nichts" (`ne-abschluss.md` Abschnitt 7).
- Schritt 4, erster Teil (03.12.): v4 §5 ("visuell gleich für `:visual`") gegen die Klassen von Zustand (B1): Eine Island mit eigenem, nicht exaktem Zustand hat keine Vergangenheit außer Ständen. Erledigt durch `ne-abschluss.md` 8.1 (festgehaltener Tick, Mitschrift, zehnte Invariante); die Aufzeichnung ist offen in 8.2.
- Schritt 4, zweiter Teil (03.12.): Die Aufzeichnung, die v0.2 (Nachlese, Bake) und v4 ("Replay von Julias Journalen") voraussetzen, war nur für Programme vollständig, in denen alles durch exakte Islands läuft. Erledigt durch `ne-abschluss.md` 8.2 (leichte Eingänge, Zustellung und Grenzwerte im Journal; Trockenlauf; Abdeckung). N24 Punkt 7 ist entschieden: CPU-Probelauf in Phase 3.
- Schritt 5 (03.12.): v0.2 Kap. 8 und v4 §4 führen zur Laufzeit eine Liste von Diagnosen mit Zähler; seit Schritt 1 bleiben wegen einer Ursache viele Ausdrücke ohne Wert, in jedem Tick. Erledigt durch `ne-abschluss.md` Abschnitt 9: Meldung als Zustand je Ursache, drei Stufen, Pult und `defhealth`, Aufbewahren und voller Datenträger, Bericht der Sitzung.
- Abschluss (03.12.): Alle Befunde der Gruppe haben eine Antwort (Tabelle in `ne-abschluss.md` Abschnitt 10). N19.5 hat keine eigene Entscheidung; es folgt aus 5.2b und Schritt 5, der Rest geht an NM. Offen bleiben Zahlen (Venue, Blueprint), Namen (NG, NK, NM) und vier Wörter mit mehr als einer Bedeutung (Schlussprüfung).

**NF Delegates, Reinheit, Rechnen nur bei Änderung.**
- Ausgangslage: v4 §4 Rate-Analyse (Const, OnChange, PerFrame, PerElement), §5 Change Stamps und Early Cutoff; v0.2 Capabilities (`:effect`, `:deterministic`, `:wgsl`, `:local-variance`).
- Hängt an W3 (Reinheit als abgeleitete Eigenschaft) und W8 (lebende Literale begrenzen das Constant Folding).
- X14: persistente Strukturen: E8 nennt `im`, v4 §14 nennt `rpds`.
- Schritt 1 (03.12.): v0.2 ("`fn` | reiner Delegate; Process-Typen als Parameter über `InstanceMap<K>`") und der Befund N24.1 (zweiter Typ `Op`) gegen `kern.md` 1.1 (nur eine Form bestimmt, ob ein Teil läuft). Erledigt durch `nf-abschluss.md` Abschnitt 3: ein Typ `Fn`, rein; kein `Op`; Funktionen sind Programm und stehen nie in Zweigen, Sammlungen, Records im Code, Zellen oder Ports.
- Schritt 2 (03.12.): v0.2 (vier Capabilities am Node; "Eine Island deklariert ihre Grenze einmal im Kopf … Aus `:in` ergibt sich das Schema des Logs") und v4 §12 (Registry mit `#[pin(structural)]`, `:const` und Capabilities; "Capabilities der Nodes werden gegen das Fähigkeitsprofil der Venue geprüft") gegen W3 (abgeleitet statt erklärt) und den Korpus (sieben Operatoren lesen Ports oder Controls, keine Signatur zeigt es). Erledigt durch `nf-abschluss.md` Abschnitt 4: Lesen ist in jedem Operator erlaubt und wird abgeleitet; rein und umgebungsfrei; eine Liste abgeleiteter Eigenschaften statt der Capabilities; das Schema des Journals folgt aus dem Kopf und aus dem Abgeleiteten. v0.2 "Reine Zeitfunktionen … zum eigenen Frame ausgewertet": Ein Operator, der nur `now` liest, rechnet mit der Zeit der Island, die ihn aufruft; für Ausgänge von Deklarationen an NG und NI.
- Schritt 3, erster Teil (03.12.): v4 §5 ("Ein Step läuft, wenn seine Rate `PerFrame` ist oder ein Input-Stamp neuer ist …", Early Cutoff), §4 (Rate-Analyse, Memo-Cache, `:const`) und die Befunde N25.1, N31.9, N36.5 gegen NE Schritt 3 (was nicht gebraucht wird, wird nicht gerechnet; P15) und gegen das Verschmelzen. Erledigt durch `nf-abschluss.md` Abschnitt 5: zugesagt für alles, was nicht klein ist; Bedarf im Tick; elfte Invariante "Gehalten gleich"; `:const` entfällt. Offen: Schritt 3, zweiter Teil (Rechnen neben dem Tick; X14).

**NG Lesen, Schreiben, Effekte nach außen.**
- Ausgangslage: v0.2 Kap. 6 (Senden: Ziele, Rate, Kanal, `:sender`), Kap. 9 ("Islands warten nie", `call` nur aus Actors, Antworten über Ports), v4 §10.
- X7: `Store` schreibt in die Quelldatei zurück (N30.5); wer den Text schreibt, hängt an W2.
- Eine Liste der Effekte fehlt (Abschnitt 1).

**NH Module, Namen, Projekt.**
- Ausgangslage: v0.2 Kap. 3.
- X2: `use` im Modulkopf mit `:only` und `:as` gegen `(use a b)`; privat als Standard mit `:pub` gegen öffentlich mit `defop-`; `show.toml` gegen `fugator.toml`; Projektordner und Endung `.patch` gegen `.fuga`.
- Defaults-Kaskade: in v0.2 tragend (Leitprinzip 4), im Korpus nie benutzt.

**NI Zeit.**
- Ausgangslage: v0.2 Kap. 7 (`:on-seek`, Snapshots, Late Join), Kap. 14 (Timecode, `:on-jump :seek`); v4 §9 (Nachrechnen im Hintergrund-Fork, danach Crossfade).
- `defprocess` als Form für Abläufe hängt an W3.

**NJ Auswege.** Ausgangslage: v0.2 Kap. 3 (Pakete: Patch, Shader, nativ, WASM), v4 §6 B (Import von WGSL, Slots).

**NK Show.**
- Ausgangslage: v0.2 Kap. 11 bis 14, 16; v4 §7.
- X5: Cues mit Keyword-Namen und Aktionen als Formen (v0.2) gegen Nummer, Name und Optionen (Korpus).
- X15: Arbitration als Compute-Pass auf der GPU (v4) gegen "Zustand der Show-Engine ist exakt" (B2) und die Island `show` (E15).
- Bus und `compose` (v0.2) gegen Komposition im Programm mit `over` und `xfade` (Korpus); `StateMachine` neben Automaten als Programm.

**NL Bühne, Geräte, Cluster.** Ausgangslage: v0.2 Kap. 7, 17, 18; v4 §9. Offen: `(external …)` als Takt, `:runs-on` (nur im Korpus), X12.

**NM Bibliothek.** 282 Namen im Korpus, 157 davon einmal. `Test` (Korpus) gegen `deftest` (v0.2, angekündigt). Feedback pro Tick im Korpus gegen `:decay-per-second` (v4).
