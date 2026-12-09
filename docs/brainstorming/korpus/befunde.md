---
status: draft
date: 2026-11-30
---
# Befunde aus dem Programmkorpus

Acht Programme, geschrieben streng nach dem Kern-Entwurf vom 30.11.2026 (14 Formen, Umschreibungen, Deklarationen). Jede Stelle, an der das Schreiben hakte, steht hier. Nichts davon ist entschieden.

Wichtigkeit: **A** = betrifft den Kern oder das Wertemodell, vor L0 klären. **B** = betrifft Schreibweise oder Bibliothek, vor der jeweiligen Stufe klären. **C** = Kleinigkeit.

## Kern

| Nr. | Befund | Programme | Wichtigkeit |
| --- | --- | --- | --- |
| K1 | `state`: Meint der Name in `:next` den alten Wert und liefert die Form den neuen? Wie liest man den alten Wert außerhalb? | 01, 04 | A |
| K2 | Ein aus `state` abgeleiteter Wert wird ausgegeben, aber nie zurückgeschrieben (Clear wirkte nur einen Tick). Lint nötig. | 01 | B |
| K3 | Zwei Arten von Zustand für Sammlungen: der `state` hält die ganze Liste (Partikel) oder ein `state` pro Element über `:key` (Besucher). Wann welche? Braucht die GPU `:key` überhaupt? | 02, 03 | A |
| K4 | `:reduce` am `for-each` ist überflüssig, wenn `fn` rein ist: `reduce`, `filter` und `map` sind Operatoren mit fn-Slot. `for-each` bleibt für Körper mit Zustand, Effekt oder Regions und für `:accumulate`. | 02 | A |
| K5 | Pixel-Domäne hat drei Wege: Lifting über Texturen, `generate` mit fn, `for-each` über Pixel. Vorschlag: nur Lifting und `generate`. | 05, 06 | A |
| K6 | Schleife aus Passes: `for-each :accumulate` über einen Bereich, dessen Körper ganze Texturen verarbeitet, ergibt N Passes. Dritte Ebene neben Domäne und innerer Schleife. Muss die Anzahl statisch sein? | 06 | A |
| K7 | `fn` fängt Werte ein (`t`, Controls). Regel: eingefangene Werte sind feste Eingänge, auf der GPU Uniforms. | 01, 05 | A |
| K8 | `fn` als Argument an einen in Fuga geschriebenen `defop` (`gradient`): muss statisch bekannt sein und wird eingesetzt, weil WGSL keine Funktionszeiger hat. | 05 | A |
| K9 | Ambiente Werte: `now` und `tick-dt` sind in jedem `defop` lesbar. Ist ein Operator, der sie liest, noch `:pure`? | 05, 08 | A |
| K10 | Ein `defop` liest einen Port (`malen-szene`). Erlaubt, oder nur auf oberster Ebene einer Island? | 07 | A |
| K11 | Module mit Ausdrücken auf oberster Ebene (implizite Island `main` mit `output`) lassen sich nicht als Szene importieren. Regel: wiederverwendbar ist nur, was `defop` ist; `output` steht nur im Wurzel-Patch. | 02, 05, 07 | A |
| K12 | Implizite Island braucht implizite Ports: `(port world strokes)` legt den Eingang an. | 01, 04 | B |
| K13 | Record-Update: `(with p :pos … :age …)` statt den ganzen Record neu zu bauen. | 02 | B |
| K14 | Bindung in der Pipe: `(for-each [p] …)` ohne Sammlung, wenn sie über `\|>` hereinkommt. | 02 | B |
| K15 | Bereich mit dynamischer Größe: `(range n :max 4096)`. | 02 | B |
| K16 | `:linger` als Option am `for-each` führt eine implizite Variable `alive` ein. Besser ausdrücklich binden. | 03 | B |
| K17 | Lifting mit Texturen in Records und gemischt mit Skalaren: `(* s.a s.b s.b)`, `(- 1.0 s.a)`. Testfall für den Typcheck. | 06 | A |
| K18 | `derive` für Interfaces auf Records (feldweise `Lerp`). | 08 | B |
| K19 | `xfade` über Enum-Varianten mit `:inactive :freeze`; Szenen sind `defop` ohne Eingänge mit Zustand. | 07 | B |
| K20 | Takt als Ausdruck `(block 512 :of 48000)`; Typen `(Block Float 512)` und `(Array Float 8)` mit Größe im Typ. | 04 | B |
| K21 | Zufall aus Identität: `(random3 i)` muss den Tick einschließen, sonst jeden Tick dieselben Werte. | 02 | C |

## Deklarationen

| Nr. | Befund | Programme | Wichtigkeit |
| --- | --- | --- | --- |
| D1 | Großschreibung: Der Kopf ist der Record-Typ, also `(Cues Main …)` statt `(cues Main …)`. Trennt Daten sichtbar von Operatoren. | alle | A |
| D2 | Wertesätze `{wobble 0.8 scene (Malen)}` ordnen jedem Control einen Wert seines Typs zu. Kein normales Schema kann das. Eingebauter Typ mit eigener Prüfregel. | 01, 03, 07 | A |
| D3 | Deklarationen mit Eingängen: `StateMachine` braucht Werte aus einer Island. Sie bekommt einen Typparameter (`:input Lage`) und wird in der Island verdrahtet: `(run Modus (Lage …))`. Umgekehrt liest `(current Betrieb)` den Ausgang einer Deklaration. | 03 | A |
| D4 | Tests brauchen einen Körper mit Zustand. `:run (fn [] (smooth 1.0 0.2))` verletzt „fn ist rein“. Schema braucht neben Fn-Feldern ein Feld für ein Stück Graph oder einen Verweis auf einen `defop`. | 08 | A |
| D5 | Aktionen als Daten mit typisierten Zielen: `(Send world cmd (Clear))` muss gegen den Port geprüft werden; `(Go Main)`, `(Panic)`. Ist die Menge der Aktionen erweiterbar? | 01 | B |
| D6 | Einheitliche Schreibregel gegen Lesbarkeit: `(Transition :from idle :to attract …)` ist länger als `idle -> attract`. | 03 | B |
| D7 | Literale für Uhrzeit und Datum: `08:00`, `2026-12-24`. | 03 | B |
| D8 | Typ eines Controls aus dem Standardwert abgeleitet; Enum als Control; `:set {…}` am Cue neben `:recall`. | 01, 07 | B |
| D9 | Quellen von Bindings als Daten: `(midi-cc 1)`, `(key :space)`. | 01 | C |

## Laufzeit und Bibliothek

| Nr. | Befund | Programme | Wichtigkeit |
| --- | --- | --- | --- |
| L1 | GPU-Form der Striche: `Curve` ist ein `Shared`-Typ, ein `for-each` über Striche mit Verformung liefe nur auf der CPU. `draw-strokes` nimmt deshalb fn-Slots, die auf der GPU laufen; die Geometrie wird nur bei Änderung hochgeladen. | 01 | A |
| L2 | Stift-Overlay läuft am Journal vorbei: nur lokal, nur auf `:performer`-Ausgängen, nie in replizierten Islands. | 01 | B |
| L3 | Geräte sind Deklarationen (`Pen`, `Tracker`, `AudioIn`); ein Port bindet sie mit `:from`. | 01, 03, 04 | B |
| L4 | `output` auf eine `Surface` statt auf einen Ausgang; der Host verteilt auf Projektoren. | 07 | B |
| L5 | Anzeige von GPU-Werten: `(hud (format … (readback n)))`. | 02 | C |

## Was gut ging

- Jedes Programm passt auf eine Bildschirmseite.
- `for-each :accumulate` über Events trägt als einziges Mittel für „Zustand aus Ereignissen“ (01, 04).
- `match` mit Enum-Varianten liest sich gut für Kommandos (01).
- Presets, Cues, Schedule und StateMachine als reine Daten kommen ohne eigene Syntax aus (01, 03, 07).
- Der Shader in Fuga (05) ist kürzer als die WGSL-Fassung und braucht keine zweite Implementierung.

## Nachtrag aus den Programmen 09 bis 14

### Kern

| Nr. | Befund | Programme | Wichtigkeit |
| --- | --- | --- | --- |
| K22 | Sieben verschiedene Formen lesen etwas von außen in eine Island: `(control c)`, `(port i p)`, `(current Betrieb)`, `(track Stueck bild)`, `(content logo)`, `(state-of beamer)`, `(texture live)`. Das sollte eine Form sein: Jede Deklaration hat typisierte Ausgänge, und die Island liest sie über denselben Mechanismus wie Ports. | 03, 10, 12, 13, 14 | A |
| K23 | Eine Island schreibt auf Controls (`drive spot.color farben`) und ist damit eine Quelle in der Arbitration, mit Priorität und Namen (`Source … :priority 150`). Bisher lesen Islands Controls nur. | 09 | A |
| K24 | Zustand auf der GPU über mehrere Rechner: `partikel-szene` läuft auf jedem Viewer für sich. Das Programm musste dafür zwei Islands ausdrücklich deklarieren. Was gilt für die implizite Island `main` im Cluster? | 11 | A |
| K25 | Rückgabe aus zwei Teilen (neuer Zustand, Effekte): im Programm als Record `(Step lamp [...])`. Tupel gibt es nicht. | 13 | B |
| K26 | Strings in Fuga: `format`, Zerlegen von Protokollzeilen. Nur auf der CPU. | 13 | B |

### Deklarationen

| Nr. | Befund | Programme | Wichtigkeit |
| --- | --- | --- | --- |
| D10 | Controls pro Element: `par.dimmer` ist ein Control über 12 Lampen. Wertesätze adressieren Gruppen (`front.dimmer`), und ein Wert kann ein Verlauf über die Gruppe sein (`Spread :by :x`). | 09 | A |
| D11 | Deklarationen erzeugen Deklarationen: Ein `Fixture` mit Profil erzeugt seine Controls. Das ist eine Art Expander, die wir ausgeschlossen hatten. | 09 | A |
| D12 | Vier Arten Zeit im Text: Uhrzeit `08:00`, Dauer in Sekunden `2.0`, Timecode mit Frames `00:00:45:00`, Takte `(beats 1)`. Dazu Brüche wie `2/60`. Braucht ein Einheitensystem oder klare Literale. | 03, 09, 10, 11 | A |
| D13 | Spurarten der Timeline: Spur auf ein Control, Medienspur, Marker mit Aktionen. | 10 | B |
| D14 | Von einem auf drei Rechner: Die Venue wächst um `Machine`, `:on` und `SyncGroup`. Das Programm bleibt nur dann gleich, wenn Replikation und Platzierung der Islands von Anfang an dastehen. | 11 | A |
| D15 | Bedienoberfläche als Daten: Widgets verweisen auf Controls, Inhalte und Aktionen; Rechte über Rollen. Ging ohne Reibung. | 12 | C |
| D16 | Aktionen sind inzwischen viele: `Send`, `Go`, `Panic`, `Force`, `Override`, `Warn`, `Write`. Ein gemeinsames, erweiterbares Enum, oder eines pro Verbraucher? | 01, 10, 12, 13 | B |
| D17 | Actor in Fuga geht mit reinem Handler `(Zustand, Nachricht) → Step`, Effekten als Daten und `:every` für Timer. Kein neues Ausführungsmodell im Compiler nötig. | 13 | B |

### Laufzeit und Bibliothek

| Nr. | Befund | Programme | Wichtigkeit |
| --- | --- | --- | --- |
| L6 | Bild auf Lampen: `sample-at` liest von der GPU zurück und treibt DMX. Readback hat Verzögerung und passt nicht in eine `:exact`-Island. | 09 | B |
| L7 | Ton von Video-Clips und Synchronität zum Timecode sind in der Timeline nicht ausgedrückt. | 10 | B |
| L8 | `history` mit Tiefe als Bibliothek über `state` trägt (30 Frames als Ring). | 14 | C |

### Was gut ging (Nachtrag)

- Die Bedienoberfläche für den Kunden (12) und der Projektor über PJLink (13) kamen ganz ohne neue Kernformen aus.
- Die Timeline (10) liest sich trotz einheitlicher Schreibregel gut.
- Für den Cluster (11) änderte sich am Bildcode nichts; neu sind nur Venue und zwei Island-Köpfe.

## Befunde aus der Graph-Ansicht (alle 14 Programme durchgesehen)

Grundlage ist `graphen.html`, erzeugt von `fuga2graph.py`. Das Layout stammt von graphviz; beurteilt wird die Struktur.

### Drei Klassen von Programmen

| Klasse | Programme | Eindruck als Graph |
| --- | --- | --- |
| Signalfluss | 03 (Bild), 04 (Ohr), 07, 09, 10, 12, 14 | sehr gut lesbar, wie ein vvvv-Patch |
| Mathematik | 05 (`smin`, `scene`), 06 (`gray-scott`), 08 | lesbar, aber dicht; die Formel ist als Text klarer |
| Zustand aus Ereignissen, Protokoll-Logik | 01 (Welt), 04 (`kick`), 13 (Handler) | schwer: tief geschachtelte Rahmen, viele kreuzende Drähte |

### Befunde

| Nr. | Befund | Programme | Wichtigkeit |
| --- | --- | --- | --- |
| G1 | `state` um `for-each :accumulate` um `match` ergibt drei bis vier geschachtelte Rahmen für „hänge Ereignisse an eine Liste“. Zustand und Akkumulator sollten Pins am Rand einer Region sein (Eingang oben, Ausgang unten, wie in VL), kein eigener Rahmen. | 01, 04, 06 | A |
| G2 | Delegates stehen als eigene Rahmen abseits ihres Nodes. Bei `generate` liegt der ganze Shader in einem `fn`. Ein Slot sollte als eingebettete Region am Node erscheinen. | 01, 02, 05, 06 | A |
| G3 | Feldzugriffe erzeugen viele Kleinst-Nodes (`.pos`, `.vel`, `.age`). Ein Record sollte als ein Split-Node mit mehreren Ausgängen aufklappen. | 01, 02, 05, 06 | B |
| G4 | Dichte Mathematik: ein Ausdrucks-Node, der eine Formel als Text im Graph hält. | 05, 06, 08 | B |
| G5 | Wiederholung ohne genutztes Element (`for-each [i (range 8)]`) zeigt einen losen Element-Pin. `repeat` verdient eine eigene Darstellung. | 05, 06 | B |
| G6 | Der Actor-Handler ist als Graph unbrauchbar: neun Zweige, `lamp` an sieben Stellen verdrahtet. Solche Logik bleibt Text; der Graph braucht einen Text-Node dafür. | 13 | B |
| G7 | Ambiente Werte (`tick-dt`, `now`) erscheinen im Graph als Draht von außen in einen `defop`. Das macht sichtbar, dass sie versteckte Eingänge sind (zu K9). | 05, 08 | A |
| G8 | `t` wird durch `march`, `scene` und `normal-at` gereicht. Als Graph fällt das stärker auf als im Text. | 05 | C |
| G9 | Programme, die vor allem aus Deklarationen bestehen, haben fast keinen Graph (7 Nodes bei Licht und Video, 4 beim Cluster). Die Show steckt in den Karten. Es fehlt die Verbindung: welcher Cue, welche Spur, welches Binding wirkt auf welches Control. | 09, 10, 11, 12 | A |
| G10 | Schlüsselwort als Wert und als Pin-Name sind nicht unterscheidbar: `(gradient-map :fire x)`. | 02, 06, 09 | A |
| G11 | Positionale Eingänge tragen im Graph nur „1“, „2“, „3“. Pins brauchen Namen aus der Signatur. | alle | B |
| G12 | Die Ordnungsnummern der Effekte tragen (`① run`, `② output`). | 03, 04 | – |
| G13 | Regions als Darstellung tragen für `xfade`, `when` und `for-each :key` mit Zustand pro Element. | 03, 04, 07 | – |

### Fehler des Werkzeugs (kein Befund zur Sprache)

- In 05 liegen die Pins `ro`, `rd`, `t` von `march` optisch im `for-each`-Rahmen.
- `:until` hängt als loser Knoten ohne Verbindung zum Ergebnis.
- Delegates werden weit entfernt von ihrem Ziel platziert.

## Nachtrag: Korpus 15 (Zustandsautomat als Programm)

Korpus 03 hat eine `StateMachine` als Deklaration (Einzelstück, steuert Presets). 07 (`xfade`) und 13 (Actor mit `:handle`) sind Automaten in anderer Gestalt. Ein Automat als Programm-Logik und pro Element fehlte bis 15.

| Nr | Befund | Wichtigkeit |
| --- | --- | --- |
| S1 | Ein Automat lässt sich ohne neue Form schreiben: Enum mit Payload, reine Schrittfunktion, `prev`/`fold`. | – |
| S2 | Die Zeit im Zustand muss von Hand im Payload mitlaufen (`since`). | B |
| S3 | Aktion beim Eintritt steht getrennt vom Übergang und braucht Flankenerkennung über `prev` mit Namen. Wunsch: `entered?`. | A |
| S4 | Übergänge aus Ereignissen (`fold`) und aus Zeit (`for-each`) stehen an zwei Stellen; zwei Schritte pro Tick sind möglich. | B |
| S5 | Folge der Einfrier-Regel: Zustand, der über Zustände weiterlaufen soll, gehört vor das `match`. Lint-Kandidat: derselbe Operator mit Zustand in mehreren Zweigen. | A |
| S6 | Die Deklaration `StateMachine` geht nicht pro Element. Idee: `(run Machine input)` ist ein Operator mit Zustand und darf im `for-each` mit `:key` stehen; liefert Zustand, Zeit im Zustand, "gerade eingetreten". Gehört zu D3 (Gruppe 4/6). | A |
| S7 | Reinheit eines `defop` muss abgeleitet werden (Aufruf im Delegate). Enum-Fall prüfen ohne `match` (`is`). | B |
| S8 | Hängt die Lebensdauer eines Elements an seinem Zustand, muss der Zustand als Feld im Element liegen (Liste im `prev`), nicht im Element-Körper. | B |
| S9 | Korpus 03 benutzt `:linger 2.0` und `alive` am `for-each`. Nach Entscheidung 3 wird das der Bibliotheks-Operator `retain`. | – |

## Nachtrag: Korpus 16 (hierarchische und parallele Automaten)

| Nr | Befund | Wichtigkeit |
| --- | --- | --- |
| H1 | Hierarchie ist ein Enum mit Payload. "Von überall" und "außen vor innen" ergeben sich aus der Reihenfolge der `match`. Geht ohne neue Form. | – |
| H2 | Parallele Automaten sind mehrere `prev` nebeneinander. Geht ohne neue Form. | – |
| H3 | History muss von Hand im Payload mitlaufen (`(Pause lauf)`). Zeit im Zustand muss ein Zähler sein, kein Zeitpunkt, sonst läuft sie in der Pause weiter. Verschärft S2. | A |
| H4 | Zwei Stile: Übergänge rein im `fold` (richtige Event-Reihenfolge, History von Hand) und Tätigkeiten in Zweigen (History durch Einfrieren geschenkt, aber ein `fold` pro Ebene sähe Events doppelt). Muster: ein `fold` für alle Ebenen, Tätigkeiten im `match` darüber. | A |
| H5 | Modularer Reset fehlt: `(reset-when c körper)` setzt alle `prev` im Körper und in aufgerufenen Operatoren zurück, native Operatoren über ihre Schnittstelle. Mechanismus im Compiler; `:on-enter :reset` und `prev … :reset` sind Sonderfälle. | A |
| H6 | "Läuft nur wenn aktiv, sonst letzter Wert" ist `(let [v (if c körper (prev v init))] v)`. Als Umschreibung `hold-when`. | B |
| H7 | Parallele Automaten, die sich im selben Tick bewachen: exakt nur als ein `fold` über beide Zustände; sonst liest der zweite den Endwert des Ticks. Über Islands immer mindestens ein Tick. | B |
| H8 | Gleiche Fallnamen in zwei Enums (`Pause`): Namensraum der Fälle klären. | B |
| H9 | Deklaration: Hierarchie durch geschachtelte `State`, `:history`, parallel durch mehrere `StateMachine` mit `(in Maschine zustand)`. Ein eigenes `Parallel` ist nicht nötig. Offen: `:input` als Record pro Tick passt nicht zu Events mit Reihenfolge. | A |

## Entscheidungen Gruppe 1: Zustand (30.11.2026)

Erledigt damit: K1, K2, K3, K4, G1. Die Programme 01–06 und 08 sind umgeschrieben, 15 und 16 sind neu.

**E1. `prev` ist die einzige Zustandsform.** `(prev x init)` liefert den Wert von `x` bei der vorigen Aktivierung, beim ersten Mal `init`. Die Form `state` entfällt; sie kann bei Bedarf als Umschreibung zurückkommen.
- Ein Kreis im Graph muss durch ein `prev` laufen (Kausalitätsprüfung). Ein Name darf nur innerhalb von `prev` vor seiner Definition stehen.
- Der Startwert bestimmt den Typ und wird ausgewertet, wenn die Instanz entsteht.
- Regel 1, Takt: `prev` gehört zu seinem Kontext. Existenz: Zustand existiert, solange sein Kontext existiert (`if`-Zweig immer, Element-Körper solange der Schlüssel vorkommt). Aktivierung: existierender Zustand läuft nur, wenn der Kontext aktiv ist, sonst friert er ein.
- Regel 2: Bei Kreisen über Operator-Grenzen muss das `prev` am Kreis sichtbar stehen.
- Regel 3: In-place ist Optimierung; `explain` zeigt, ob kopiert wird.
- Regel 4: Identität aus Scope und Name; `prev` über namenlosem Ausdruck gibt eine Warnung.
- Regel 5: Lange Verzögerungen über den nativen Operator `delay`.
- Native Operatoren haben undurchsichtigen Zustand mit Schnittstelle: anlegen, zurücksetzen, freigeben, Snapshot, wiederherstellen.

**E2. `:accumulate` und `:until` entfallen.** `for-each` ist die einzige Form "pro Element" (`:index`, mehrere Listen mit kürzester Länge). Eingebaute Operatoren mit reinem Delegate: `filter`, `fold`, `iterate` (mit Index), `iterate-until` (erst prüfen, Pflicht `:max`).
- Kein `reduce`. Parallel sind nur benannte Aggregate mit fester Baum-Reihenfolge: `sum`, `min`, `max`, `mean`, `count`, `any`, `all`.
- Ports liefern `(Events T)` mit Position in der Tick-Ordnung; `merge` führt Ports in dieser Ordnung zusammen.
- Rein heißt: ohne `prev`, ohne `send`, ohne nativen Zustand. Im Tick feste Werte (Controls, `now`) darf ein Delegate lesen.
- Semantische Grundoperatoren sind `fold` und `iterate-until`; `filter` und `iterate` sind im Referenz-Interpreter als `fold` definiert.

**E3. Zustand pro Element.** Zwei Formen: Liste im `prev` (überall) und Zustand im Element-Körper (`prev` oder Operator mit Zustand im `for-each`).
- Lebensdauer: solange der Schlüssel bei einer Aktivierung des `for-each` vorkommt; danach Startwert.
- Schlüssel: Ganzzahl, String, ID, Enum. Doppelte Schlüssel: das erste Element bekommt den Zustand, Fehlerstatus. Ohne `:key` gilt der Index, mit Warnung bei wechselnder Länge.
- `prev` im `for-each` über `(Events T)` ist ein Fehler.
- GPU: nur über Sammlungen mit festen Plätzen, kein `:key`, keine nativen Operatoren pro Element. Neubelegung eines Platzes: offen, Gruppe 2 mit L1.
- Hot-Swap: geänderter `:key`-Ausdruck oder geänderte Platzzahl setzt die Instanzen zurück.
- Ausblenden über Bibliotheks-Operator `retain`. Eine Region mit Reset beim Eintritt darf nach dem Verlassen ihren Speicher freigeben.

**E4. `reset-when` kommt in den Kern.** `(reset-when c körper)`: In einem Tick mit `c` wahr beginnt aller Zustand im Körper neu, auch in aufgerufenen Operatoren, in `for-each`-Instanzen und in nativen Operatoren. `prev … :reset` und `:on-enter :reset` sind Schreibweisen dafür.

Offen aus Gruppe 1 für später: `StateMachine` als Operator pro Element und mit Events als Eingang (S6, H9); Namensraum der Enum-Fälle (H8); `entered?`, `is`, `hold-when` als Bibliothek oder Umschreibung (S3, S7, H6).

## Nachtrag: Korpus 17 (Volumen)

| Nr | Befund | Wichtigkeit |
| --- | --- | --- |
| V1 | `generate` in 3D: Die Dimension hängt am Typ der Größe (`(vox 96 96 96)`), das Delegate bekommt einen Voxel (`.px` IVec3, `.uvw`). `Volume` und `Texture` sind derselbe Begriff mit anderer Dimension. | A |
| V2 | Randregel: `texel` außerhalb liefert den Randwert. Für Wände braucht ein Feld null am Rand. Die Randregel muss pro Feld wählbar sein. | B |
| V3 | `iterate` mit 20 Schritten über ein Volumen sind 20 Passes. `explain` muss Passes und Speicher zeigen. | B |
| V4 | `fold` über eine CPU-Liste in einem GPU-Delegate: Liste mit Obergrenze (`:max 8`) und Elemente fester Größe. Gilt auch in 2D. | A |
| V5 | Keine relative Größe für Volumen. | C |
| V6 | Record aus Volumen in einem Pass geht nur als Compute-Pass. | C |
| V7 | Scheiben und Stapel fehlen (`slice`, Volumen aus Texturen). | B |

## Nachtrag: Korpus 18 bis 40, Projekt, Änderungsaufgaben (30.11.2026)

171 Befunde aus den Dateien (als `BEFUND` im Quelltext), dazu 16 aus `aenderungen/aufgaben.md` (A1.1 bis A6.1). Die Texte stehen hier ohne Umlaute, wie in den Kommentaren.

| Nr | Befund | Datei |
| --- | --- | --- |
| N18.1 | Filter und Oszillator brauchen den vorigen Ausgangswert pro Sample. generate ueber einen Block geht nicht (Delegate rein). Loesung hier: die Island tickt mit 48000, ausgefuehrt wird in Bloecken (:block 256). prev heisst dann "voriges Sample". Offen: Zustellung von Nachrichten im Block, Kosten des Referenz-Interpreters. | `18-klang.fuga` |
| N18.2 | FEHLER IN E1 REGEL 1. Steht (prev lvl 0.0) in beiden Zweigen des if, gehoert jedes prev nach der Regel zu seinem Zweig und friert mit ihm ein. Beim Wechsel von Anstieg auf Abfall begaenne der Abfall beim alten Wert des Abfall-Zweigs, nicht beim aktuellen Pegel. Gemeint ist immer "lvl im vorigen Tick". Vorschlag: prev gehoert zum Kontext, in dem der NAME definiert ist, nicht zu dem, in dem prev steht. Dann sind beide (prev lvl …) dieselbe Zelle, und Einfrieren entsteht weiterhin fuer alles, was im Zweig definiert ist. So ist es unten geschrieben. | `18-klang.fuga` |
| N18.3 | dieselbe Note zweimal: remove + append behaelt den Schluessel, die Huellkurve laeuft weiter statt neu zu beginnen. Stimmen brauchen eine eigene ID aus einem Zaehler. Der Zaehler muesste im fold-Wert mitlaufen (Record aus Liste und Zaehler). | `18-klang.fuga` |
| N18.4 | diese Liste wird 48000-mal pro Sekunde neu gebaut, und :key heisst ein Hash-Zugriff pro Stimme und Sample. Der Compiler muss erkennen, dass sich die Menge der Schluessel nur bei Events aendert. | `18-klang.fuga` |
| N18.5 | (control cutoff) aendert sich im Bildtakt. Ohne smooth gibt es Knackser. Soll ein Control in einer Audio-Island von selbst geglaettet ankommen? | `18-klang.fuga` |
| N18.6 | ein langsamerer Kontext in der Island fehlt: Pegel alle 256 Samples messen oder eine FFT alle 512. Vorschlag (every n koerper): Aktivierung jedes n-te Mal, dazwischen haelt der Wert. Passt zur Regel Existenz und Aktivierung. | `18-klang.fuga` |
| N19.1 | es gibt zwei Arten Fehler. (a) Fehler als Wert: parse-json liefert (Result Wetter), man muss ihn mit match behandeln. (b) Fehlerstatus: ein Operator kann nicht liefern (Datei fehlt, Geraet weg). Die Grenze muss klar sein: (a) fuer Daten von aussen, (b) fuer Ressourcen. Sonst entstehen zwei parallele Stile. | `19-fehler.fuga` |
| N19.2 | check kann das vor dem Start melden. Zur Laufzeit (Datei wird geloescht, Platte voll) braucht es trotzdem try. | `19-fehler.fuga` |
| N19.3 | der Status eines Geraets muss als Wert lesbar sein (ok? live), und der Ersatz darf nicht flackern. Dafuer braucht es Entprellen: erst nach 0.5 s umschalten. | `19-fehler.fuga` |
| N19.4 | reset-when braucht eine Bedingung auf der CPU. "Enthaelt die Textur NaN" ist ein Wert auf der GPU. Reparatur muss pro Pixel auf der GPU geschehen (select), oder reset-when muss GPU-Bedingungen annehmen und dann pro Pixel wirken. | `19-fehler.fuga` |
| N19.5 | der Fehler geht hier still verloren. | `19-fehler.fuga` |
| N19.6 | (at liste 5) bei drei Elementen: Option, Fehlerstatus oder Randwert? Vorschlag: at liefert Option, at! setzt den Fehlerstatus. | `19-fehler.fuga` |
| N19.7 | was fliesst, wenn ein Operator ohne try scheitert? Letzter guter Wert, Standardwert des Typs oder der ganze Tick faellt aus? Und: sind die send dieses Ticks dann schon hinaus? Vorschlag: der Tick ist eine Transaktion. Scheitert er, gilt der vorige Zustand weiter und nichts wird gesendet. | `19-fehler.fuga` |
| N19.8 | Fehler muessen irgendwo ankommen: als Events (port system errors) fuer HUD, Protokoll und fuer eine StateMachine, die in den Notbetrieb geht. | `19-fehler.fuga` |
| N20.1 | Migration braucht einen Standardwert pro neuem Feld (:default) oder eine Funktion alt -> neu. Ohne beides: Zustand zuruecksetzen und melden. | `20b-hotswap-nachher.fuga` |
| N20.2 | Umbenennen im Text sieht aus wie Loeschen plus Neuanlegen. Der Editor kennt die ID, ein LLM, das Text schreibt, nicht. Vorschlag: (defop halo :was glow …) als Hinweis, den der Printer nach dem Swap wieder entfernt, oder Umbenennen nur ueber MCP. | `20b-hotswap-nachher.fuga` |
| N20.3 | Herausziehen aendert den Pfad jedes prev darin. Hier steckt keins im Koerper, also bleibt alles. Laege das prev dots im neuen Operator, waere der Zustand weg. Die Identitaet "Scope und Name" bricht bei jeder Umstrukturierung. | `20b-hotswap-nachher.fuga` |
| N20.4 | der Startwert wirkt nur bei Entstehung. Wer live den Startwert aendert, erwartet aber eine Wirkung. Es braucht "diesen Zustand neu starten" als Aktion im Editor und ueber MCP, und einen Hinweis nach dem Swap. | `20b-hotswap-nachher.fuga` |
| N20.5 | unvertraeglicher Typ: zuruecksetzen und melden. Vertraeglich waere eine Umrechnung, wenn eine Wandlung existiert (Color -> Float als Helligkeit)? Vorschlag: nie stillschweigend wandeln. | `20b-hotswap-nachher.fuga` |
| N20.6 | der Swap ist alles oder nichts. Bei einem Fehler laeuft die alte Fassung weiter. Offen: Swap an einer Tick-Grenze, bei mehreren Islands an derselben Show-Zeit, Shader werden vorher im Hintergrund uebersetzt. | `20b-hotswap-nachher.fuga` |
| N20.7 | nach jedem Swap braucht es einen Bericht: welcher Zustand blieb, welcher wurde migriert, welcher zurueckgesetzt, und warum. | `20b-hotswap-nachher.fuga` |
| N21.1 | ist ein Signal etwas anderes als ein Port mit Events? | `21-ablauf.fuga` |
| N21.2 | ein Prozess ist eine Folge von Schritten ueber viele Ticks. Die Umschreibung ist ein Automat mit Schrittzaehler und Zeitzaehler im prev. Lokale Namen muessen ueber wait hinweg leben, also auch ins prev. | `21-ablauf.fuga` |
| N21.3 | ein Prozess schreibt auf Controls. Nach der Regel "Engines steuern nur Controls" ist er eine Quelle mit Prioritaet wie ein Playback. Wo steht die Prioritaet? | `21-ablauf.fuga` |
| N21.4 | Warten auf ein Ereignis mit Zeitlimit. try faengt hier ein Zeitlimit, in Korpus 19 einen Fehlerstatus. Ist das dieselbe Form? | `21-ablauf.fuga` |
| N21.5 | warten in Takten, nicht Sekunden | `21-ablauf.fuga` |
| N21.6 | Starten, Abbrechen, Anhalten. Start ueber Cue oder Signal. Abbruch, wenn die Szene verlassen wird (reset-when). Pause der Show (Korpus 16) muss die wait-Zeit anhalten: folgt aus der Einfrier-Regel, wenn der Prozess im Zweig Show laeuft. | `21-ablauf.fuga` |
| N21.7 | was geschieht mit den Controls, wenn der Prozess endet oder abgebrochen wird? Wert halten oder Beitrag freigeben (mit Ausblendzeit)? | `21-ablauf.fuga` |
| N21.8 | switch ist match auf einem Wert. Braucht es die Form, wenn match dasselbe kann? | `21-ablauf.fuga` |
| N21.9 | Eintritt und Austritt wovon? Vom umgebenden Zweig (Aktivierung) oder von der Existenz? Braucht eine Bindung an den Kontext. | `21-ablauf.fuga` |
| N22.1 | * fuer eigene Typen. Ist * ein Interface (Mul)? Dann braucht es mehrere Typen und einen Ergebnistyp, der aus den Argumenten folgt: Motor*Motor -> Motor, Float*Bivector -> Bivector. Mit dem Vorwaerts-Typcheck geht das, weil die Argumente bekannt sind. Aber: zwei Instanzen fuer (Motor, Motor) darf es nicht geben. | `22-pga.fuga` |
| N22.2 | das Produkt zweier Motoren hat 48 Terme. Niemand schreibt das von Hand richtig. Es gibt keine Makros in Fuga. Wege: (a) erzeugte Datei aus einem Werkzeug, (b) nativer Operator, (c) Auswertung zur Uebersetzungszeit aus einer Tabelle. Hier (a): pga-gen.fuga wird erzeugt und eingebunden. | `22-pga.fuga` |
| N22.3 | + und * mit Float brauchen ebenfalls Instanzen. (derive Add Scale Motor) feldweise? | `22-pga.fuga` |
| N22.4 | Body hat 14 Floats und liegt in einer GPU-Sammlung. Das geht (feste Groesse). Als Texel-Typ ginge es nicht: eine Textur aus Motoren waeren zwei RGBA-Texturen. Die Regel "Record als Texel wird Record aus Texturen" traefe hier 8 Texturen. | `22-pga.fuga` |
| N22.5 | sandwich im Vertex-Delegate: der eigene Typ und seine Instanzen muessen nach WGSL uebersetzt werden. Der erzeugte Code muss dafuer GPU-faehig sein (keine Listen, keine Rekursion). check muss das pro Operator sagen koennen. | `22-pga.fuga` |
| N23.1 | der Kern hat keine Form fuer fremden Code. Hier als Koerper-Art von defop (:wgsl "…"). Die Signatur bleibt Fuga, der Koerper ist ein WGSL-Ausdruck oder eine Funktion mit festem Namen. | `23-auswege.fuga` |
| N23.2 | to_oklab und from_oklab muessen irgendwoher kommen: WGSL-Bibliothek einbinden (:include "assets/oklab.wgsl"). Namensraum und doppelte Definitionen sind offen. | `23-auswege.fuga` |
| N23.3 | fuer einen WGSL-Operator gibt es keine CPU-Referenz. Das Orakel "CPU gegen GPU" entfaellt. Entweder zweite Fassung in Fuga (:reference) oder nur Golden Images. | `23-auswege.fuga` |
| N23.4 | hier schreibt der Autor einen ganzen Pass. Der Compiler kann nichts verschmelzen und nicht pruefen, ob der Shader rein ist. Bindungen (Sampler, Uniforms) folgen aus der Signatur; die Namen im Shader muessen dazu passen. Fehler erst beim Laden. | `23-auswege.fuga` |
| N23.5 | eigene Form defnative oder defop mit :native? Sie braucht: Crate und Symbol, rein oder mit Zustand, deterministisch oder nicht (fuer :exact), Thread, Kosten. | `23-auswege.fuga` |
| N23.6 | die Schnittstelle aus E1 (anlegen, zuruecksetzen, freigeben, Snapshot, wiederherstellen) ist ein Rust-Trait. Kann ein Operator keinen Snapshot, muss das in der Deklaration stehen, und check verbietet ihn in :exact-Islands. | `23-auswege.fuga` |
| N23.7 | WASM ist portabel und eingesperrt, aber ohne GPU und langsamer. Wofuer genau? Fuer Operatoren von Dritten, die man nicht als Rust-Crate einbauen will. Rechte (Netz, Dateien) muessen in der Deklaration stehen. | `23-auswege.fuga` |
| N23.8 | Image ist ein CPU-Bild. to-cpu ist ein Readback mit Verzoegerung. | `23-auswege.fuga` |
| N24.1 | Fn ist rein. Soll der uebergebene Schritt selbst Zustand haben (ein Synth pro Stimme, eine Szene pro Kachel), braucht es einen zweiten Typ: Op. Ein Op-Wert ist ein Operator, der an der Aufrufstelle im Koerper instanziert wird. Er darf nur dort aufgerufen werden, wo Zustand erlaubt ist (nicht in fold, nicht in generate). | `24-delegates.fuga` |
| N24.2 | Funktionen als Rueckgabewert und in Records sind erlaubt, solange sie rein sind. Die Funktion schliesst k ein. Auf der GPU wird k zum Uniform. | `24-delegates.fuga` |
| N24.3 | n*n Texturen, dann zusammensetzen. Teuer und wie in Korpus 15 "Textur pro Element". Als ein Pass ginge es nur, wenn cell ein Pixel-Delegate waere: (Fn [Int Int Pixel] Color). | `24-delegates.fuga` |
| N24.4 | der Abschluss liest (control trail) und src. Beide sind im Tick fest, also rein. Im Graph ist das ein Draht von aussen in den fn-Rahmen (G7). | `24-delegates.fuga` |
| N24.5 | ein benannter Operator als Delegate, ohne fn darum: (per-voice vs saw-voice). Und teilweise angewendet: (tiles 4 (partial muster 0.3))? | `24-delegates.fuga` |
| N25.1 | die Liste aendert sich nie. Der Compiler muss das sehen (keine Abhaengigkeit von Zeit oder Controls) und nur einmal hochladen. | `25-szene3d.fuga` |
| N25.2 | die Szene ist ein Record-Wert, kein Graph aus Nodes. render verbraucht ihn. Material und Verformung sind Delegates in Slots: :deform  (Fn [Vertex Instanz] Vertex)   laeuft im Vertex-Shader :surface (Fn [Surface] Pbr)             laeuft im Fragment-Shader Beide muessen GPU-faehig sein. | `25-szene3d.fuga` |
| N25.3 | h ist ein Element der GPU-Sammlung, v ein Vertex. Der Typ des Slots haengt vom Typ der Instanzen ab (Halm oder Instance). | `25-szene3d.fuga` |
| N25.4 | render liefert einen Record aus Texturen (color, depth, normal). Schatten und weitere Passes stecken im Operator. explain muss sie trotzdem zeigen. | `25-szene3d.fuga` |
| N25.5 | nicht geprueft und vermutlich noetig: Skelett-Animation, Hierarchie von Transformationen (Baum), durchsichtige Flaechen mit Sortierung, mehrere Kameras auf dieselbe Szene, Auswahl per Klick. | `25-szene3d.fuga` |
| N25.6 | v.pos.y ist ein Feldzugriff ueber zwei Stufen. Geht das ueberall (Korpus 15 brauchte ein let fuer s.phase)? | `25-szene3d.fuga` |
| N26.1 | die Nachbarsuche braucht eine Hilfsstruktur (Gitter, sortiert). Das ist ein nativer Operator mit mehreren Passes. Sein Ergebnis ist ein Wert, den der Element-Koerper liest. | `26-schwarm.fuga` |
| N26.2 | nb ist eine Folge wechselnder Laenge auf der GPU. Sie existiert nie als Speicher, nur als Schleife. Erlaubt sind darauf fold und Aggregate, nichts, was eine Liste aufbaut. Braucht einen eigenen Typ (Seq T :max n). | `26-schwarm.fuga` |
| N26.3 | Aggregat mit Projektion. (mean nb (fn [o] o.pos)) oder (mean (for-each [o nb] o.pos))? Das zweite baut eine Liste auf. | `26-schwarm.fuga` |
| N26.4 | leere Folge: mean ist dann nicht definiert. Pflicht-Ersatzwert. | `26-schwarm.fuga` |
| N26.5 | jedes Element liest die alten Werte der anderen. In-place geht nicht, der Compiler nimmt zwei Buffer. Das folgt aus E1 Regel 3 und ist hier richtig sichtbar. | `26-schwarm.fuga` |
| N26.6 | der Startwert einer Sammlung ist ein Delegate pro Platz (:init (fn [i] …)). Das ist eine dritte Art Startwert neben "Wert" und "bei Neubelegung". | `26-schwarm.fuga` |
| N27.1 | iterate liefert nur das Ende. Hier werden alle Zwischenstufen gebraucht. Dafuer fehlt ein Operator: scan (wie iterate, liefert die Liste aller Stufen). Als fold mit append ginge es auch, liest sich aber schlecht. | `27-bloom.fuga` |
| N27.2 | jede Stufe hat eine andere Groesse. iterate ueber Texturen ist dann kein Ping-Pong. Der Typ ist gleich, die Groesse nicht: zulaessig, weil Groesse nicht im Typ steht. | `27-bloom.fuga` |
| N27.3 | (+ t (upsample acc (size-of t))) besteht die Groessenpruefung nur, wenn sie (size-of t) als Symbol versteht. Fuer Elemente einer Liste gibt es kein Symbol pro Element. Hier muss die Pruefung zur Laufzeit geschehen. | `27-bloom.fuga` |
| N27.4 | levels kommt aus einem Control. Die Zahl der Passes aendert sich zur Laufzeit. Erlaubt, weil der Wert auf der CPU liegt. Jede Aenderung legt Texturen an oder gibt sie frei: Ruckler moeglich. | `27-bloom.fuga` |
| N27.5 | ungerade Groessen: (downsample) von 1921 Pixeln. Rundungsregel festlegen. | `27-bloom.fuga` |
| N28.1 | Helligkeit und Strom begrenzen ist Sicherheit, nicht Gestaltung. Gehoert an den Ausgang und darf vom Programm nicht umgangen werden. | `28-ledraum.fuga` |
| N28.2 | Schleife ueber die Teile einer Deklaration. (walls Raum) liest das Venue als Daten. Jede Deklaration muesste so lesbar sein (Reflexion), und die Liste ist zur Uebersetzungszeit fest. | `28-ledraum.fuga` |
| N28.3 | output im for-each: ein Effekt pro Wand. Drei Renderings derselben Szene mit drei Kameras. Schatten werden dreimal gerechnet, wenn render das nicht teilt. | `28-ledraum.fuga` |
| N28.4 | Textur -> 300 Farben -> DMX heisst Readback jedes Bild, mit Verzoegerung von ein bis drei Bildern. Wand und Band laufen sichtbar auseinander, ausser die Wand wird um dieselbe Zeit verzoegert. Braucht :align. | `28-ledraum.fuga` |
| N28.5 | (output w …) mit w als Wert aus einer Liste; sonst ist das Ziel von output ein Name. | `28-ledraum.fuga` |
| N28.6 | Farbe pro Wand (verschiedene Chargen): Kalibrierung gehoert ans Venue. Bild-Sync der Prozessoren (Genlock) ebenfalls. | `28-ledraum.fuga` |
| N28.7 | nur EIN Blickpunkt ist richtig. Bei mehreren Besuchern braucht es eine Regel, wem das Bild folgt. Das ist ein Zustandsautomat (Korpus 15/16). | `28-ledraum.fuga` |
| N29.1 | nach einem Sprung von 0:30 auf 2:10 hat ps den Zustand von 0:30. Richtig waere der Zustand, den 100 Sekunden Simulation ergeben haetten. Vier Antworten, waehlbar pro Island oder Region: :continue  weiterlaufen (falsch, aber billig) :reset     neu beginnen :preroll s  neu beginnen bei Zielzeit minus s und unsichtbar vorspulen :replay    naechsten Snapshot laden und bis zur Zielzeit nachrechnen | `29-springen.fuga` |
| N29.2 | :preroll und :replay verlangen, dass die Laufzeit Ticks schneller als Echtzeit mit zurueckgestellter Zeit rechnen kann. Fuer :exact-Islands gibt es das als Replay schon. Fuer GPU-Islands heisst es: viele Ticks in einem Bild. | `29-springen.fuga` |
| N29.3 | tick-dt beim Sprung. Rueckwaerts waere es negativ, vorwaerts 100 Sekunden. Regel noetig: tick-dt ist immer die Tick-Laenge; die Zeit des Stuecks ist ein eigener Wert, und "gesprungen" ist ein Ereignis (jumped? Stueck). | `29-springen.fuga` |
| N29.4 | Marker beim Sprung. Springt man ueber "Sturm" hinweg, muss Licht-Cue 4 trotzdem gelten (wie Tracking am Lichtpult), aber Marker mit einmaliger Wirkung (Ton abspielen, Projektor einschalten) duerfen nicht ausgeloest werden. Marker brauchen eine Art: :state oder :trigger. | `29-springen.fuga` |
| N29.5 | Automaten (Korpus 16) und Prozesse (Korpus 21) beim Sprung: ihr Zustand haengt an der Geschichte. Nur :replay stimmt immer. Deshalb: was mit der Timeline springen soll, sollte eine Funktion der Zeit sein oder in einer :exact-Island liegen. | `29-springen.fuga` |
| N29.6 | gleiches Problem bei "Gehe zu Cue 12" ohne Timeline. | `29-springen.fuga` |
| N30.1 | Playback ist eine eigene Deklaration: welche Liste, welche Prioritaet, welcher Fader. Der Fader skaliert den Beitrag. Bei helle ist das klar (Wert mal Fader). Bei farbe und bei Enums ist "halber Beitrag" nicht definiert: Mischen mit dem, was darunter liegt, oder hart schalten bei 50 %? | `30-playbacks.fuga` |
| N30.2 | relative Beitraege zaehlen ab der Prioritaet des Gewinners. Der Modulator mit 200 wirkt also auf Akzent, aber auch, wenn Haupt (100) gewinnt? Nach der Regel: ja, weil 200 >= 100. Ist das gemeint? | `30-playbacks.fuga` |
| N30.3 | Freigeben. Solange der Regler :live haelt, wirkt kein Cue auf wobble. Wie gibt der Operator frei? Taste, Zeitablauf, oder "Regler erreicht den Wert darunter"? | `30-playbacks.fuga` |
| N30.4 | Blind heisst: Aenderungen wirken auf eine zweite, unsichtbare Auswertung derselben Controls, die Buehne sieht nichts. Das ist eine zweite Arbitration und eine Vorschau, die das Programm mit den Blind-Werten rechnet. Kostet das doppelte Bild. | `30-playbacks.fuga` |
| N30.5 | Store schreibt in eine Deklaration zurueck, also in die Quelldatei. Wer schreibt? Der Host ueber den Printer, als Aenderung mit ID, die im Journal steht. Ein laufendes LLM-Edit an derselben Datei muss damit zurechtkommen. | `30-playbacks.fuga` |
| N30.6 | Tracking. Springt man zu Cue 2, ohne Cue 1 gespielt zu haben: gelten die Werte aus Cue 1, die Cue 2 nicht setzt? Am Lichtpult ja. Braucht eine Einstellung pro Liste. | `30-playbacks.fuga` |
| N30.7 | der Operator will sehen, WER gerade einen Wert bestimmt (Cue, Hand, Park, Limit). Die Arbitration muss das Ergebnis mit Herkunft liefern. | `30-playbacks.fuga` |
| N31.1 | rekursiver Typ. Geht nur ueber eine Liste (kids), nie direkt als Feld. | `31-daten.fuga` |
| N31.2 | Rekursion. Erlaubt fuer reine Operatoren auf der CPU. Nie auf der GPU, nie mit prev (sonst unbegrenzt viele Instanzen). Abbruch kann check nicht beweisen: Tiefengrenze zur Laufzeit mit Fehlerstatus. | `31-daten.fuga` |
| N31.3 | for-each liefert hier eine Liste von Listen. Es fehlt flatten oder ein for-each, das Listen zusammenfuegt (:concat). | `31-daten.fuga` |
| N31.4 | Eq, Hash, Ord ableiten | `31-daten.fuga` |
| N31.5 | Map. Die Reihenfolge beim Durchlaufen muss festgelegt sein (Einfuege- oder Schluesselordnung), sonst ist das Ergebnis nicht reproduzierbar. | `31-daten.fuga` |
| N31.6 | {} ist schon das Literal fuer "Control -> Wert" in Presets. Ist das dieselbe Map? | `31-daten.fuga` |
| N31.7 | Paare zerlegen im Binder | `31-daten.fuga` |
| N31.8 | Option. get liefert (Option String); ohne match oder or-else kein Zugriff. | `31-daten.fuga` |
| N31.9 | der Baum haengt nur an zwei Controls. Er darf nur neu gebaut werden, wenn sie sich aendern. Das ist dieselbe Frage wie N25.1: Berechnung nur bei Aenderung. | `31-daten.fuga` |
| N32.1 | smooth ist generisch ueber Lerp. Damit das geht, braucht (GpuValue Float) eine Lerp-Instanz, und das prev darin bleibt auf der GPU. Ein GPU-Wert verhaelt sich wie eine Textur der Groesse 1. Sollte es derselbe Begriff sein? | `32-scopes.fuga` |
| N32.2 | histogram ist kein generate und kein Aggregat mit festem Baum: jeder Pixel schreibt in ein Fach (scatter). Nativer Operator. Ergebnis (GpuValue (Array Int 256)). | `32-scopes.fuga` |
| N32.3 | readback liefert den Wert spaeter, und wie viel spaeter, ist nicht fest. Es verhaelt sich wie prev mit unbekannter Verzoegerung von mindestens einem Tick, braucht also einen Startwert. Erlaubt nur in Islands, die nicht :exact sind. | `32-scopes.fuga` |
| N32.4 | top-k ist eine Liste fester Laenge von der GPU. Mit Readback wird daraus eine CPU-Liste. Ohne Readback koennte ein GPU-Koerper sie lesen (wie Nachbarn in 26). | `32-scopes.fuga` |
| N32.5 | Show-Befehl aus einer Island senden | `32-scopes.fuga` |
| N33.1 | zwei Schritte zurueck. (prev (prev pos …) …) waere ein prev ueber einem namenlosen Ausdruck (Warnung nach Regel 4). Mit Namen geht es sauber. | `33-schritte.fuga` |
| N33.2 | Abstaende einhalten heisst: der Reihe nach ueber die Glieder, jedes aendert zwei Nachbarn in derselben Liste. Das ist fold ueber Indizes mit set-at. Ohne In-place-Optimierung waere das 39 Kopien pro Durchlauf. | `33-schritte.fuga` |
| N33.3 | beim Lesen eines schnelleren Ports gibt es drei sinnvolle Werte: den letzten, alle seit dem letzten Tick, oder den zeitlich passenden Zwischenwert. Umgekehrt (langsamer Sender, schneller Leser) braucht es Zwischenwerte aus den letzten zwei, sonst ruckelt es. Das gehoert zu den Lese-Formen (K22). | `33-schritte.fuga` |
| N34.1 | OSC-Nachrichten haben eine Adresse als String und Argumente ohne festen Typ. Zwei Wege: (a) match auf Strings mit Platzhaltern, (b) Routen als Deklaration, die getypte Werte liefern. (b) ist pruefbar und passt zu "Daten statt Code". | `34-protokolle.fuga` |
| N34.2 | Http liefert Events von Result | `34-protokolle.fuga` |
| N34.3 | Nachricht nach aussen als Effekt. Bei 60 Ticks und :rate 30 muss etwas wegfallen: aelteste, neueste, oder zusammenfassen pro Adresse? | `34-protokolle.fuga` |
| N34.4 | (Szene name) soll einen Cue ausloesen. String -> Cue ist erst zur Laufzeit pruefbar. Unbekannter Name: Fehlerstatus. | `34-protokolle.fuga` |
| N34.5 | NDI hinein ist ein Stream wie die Kamera, mit eigener Groesse und eigenem Takt. | `34-protokolle.fuga` |
| N34.6 | Ausgang ohne Bildschirm: wer gibt den Takt? | `34-protokolle.fuga` |
| N34.7 | Geheimnisse stehen nicht im Programm und nicht im Journal. (secret …) liest aus einem Speicher des Hosts. Die URL mit Schluessel darf in keiner Meldung erscheinen. | `34-protokolle.fuga` |
| N34.8 | in einer :exact-Island stehen alle Eingaben von aussen im Journal. Das Replay fragt das Netz nicht noch einmal. | `34-protokolle.fuga` |
| N35.1 | haltbares Control: wo liegt der Wert? | `35-speichern.fuga` |
| N35.2 | Ausloeser ist kein Control mit Wert, sondern ein Ereignis (siehe G10). | `35-speichern.fuga` |
| N35.3 | Datei schreiben ist ein Effekt nach aussen. Er dauert und kann scheitern. Er darf den Tick nicht aufhalten: der Host schreibt, das Ergebnis kommt als Event zurueck. | `35-speichern.fuga` |
| N35.4 | encode braucht ein Format. Dasselbe wie im Journal (postcard) ist nicht lesbar und haengt am Record. Fuer Daten, die Jahre halten sollen: Fuga-Text. Und beim Laden einer alten Datei stellt sich die Frage der Migration wie beim Hot-Swap (N20.1). | `35-speichern.fuga` |
| N35.5 | der Startwert eines prev kommt aus einer Datei. Der Startwert wird bei Entstehung ausgewertet, und Lesen ist kein reiner Ausdruck. Vorschlag: der Host laedt die Datei VOR dem ersten Tick (Deklaration Stored), die Island sieht einen festen Wert. | `35-speichern.fuga` |
| N35.6 | Bild speichern heisst Readback, also spaeter. Der Dateiname mit Datum braucht die Uhrzeit der Wand, nicht die Show-Zeit: ein Wert von aussen, der ins Journal muss. | `35-speichern.fuga` |
| N35.7 | das ganze Stueck als Video ist kein Programm, sondern ein Kommando: fugator render show.fuga --timeline Stueck --fps 50 --out stueck.mov Bedingungen: alle Zeit kommt aus der Show-Zeit, Geraete werden durch ein Journal ersetzt, Audio-Islands rechnen mit, Readback wartet, statt zu spaet zu liefern. Das ist derselbe Mechanismus wie :preroll in Korpus 29. | `35-speichern.fuga` |
| N36.1 | Beruehrung gehoert zu einem Ausgang. Koordinaten muessen durch Warp zurueck. | `36-bedienung.fuga` |
| N36.2 | Treffer gegen etwas, das nur auf der GPU existiert (Partikel, Shader), geht nur ueber ein ID-Bild mit Readback, also spaet. Fuer Bedienung zu langsam? | `36-bedienung.fuga` |
| N36.3 | hier wird eine Liste (Karten) gegen eine zweite (Finger) ueber eine ID verbunden. Das ist ein Join. find pro Karte ist n*m. | `36-bedienung.fuga` |
| N36.4 | Strings wachsen Zeichen fuer Zeichen. Umlaute, Emoji, Eingabemethoden (IME): "ein Zeichen" ist kein Byte und kein Codepunkt. | `36-bedienung.fuga` |
| N36.5 | Textsatz ist teuer und haengt nur am String und an der Breite. Ergebnis ist ein Wert wechselnder Groesse (Glyphen mit Lage), wie Curve bei den Strichen. Er darf nur bei Aenderung neu gerechnet werden (N25.1, N31.9). | `36-bedienung.fuga` |
| N36.6 | layout im Slot: CPU-Delegate, nicht GPU. | `36-bedienung.fuga` |
| N36.7 | Zwei-Finger-Gesten (Drehen, Zoomen) sind ein Automat pro Karte ueber zwei Finger. Dafuer waere eine Bibliothek noetig; von Hand wie oben wird es schnell falsch. | `36-bedienung.fuga` |
| N37.1 | die Frame-Zeit ist ein Messwert von aussen und nicht reproduzierbar. Als Control, das dem System gehoert, steht sie im Journal, und ein Replay sieht dieselben Werte. | `37-last.fuga` |
| N37.2 | die Groesse haengt an einem Laufzeitwert. (rel (* q 1.0)) ist dann kein festes Symbol mehr. Die Groessenpruefung muss "gleiches Symbol q" erkennen. Jede Aenderung legt alle Zwischentexturen neu an: Ruckler genau dann, wenn man sie vermeiden will. Besser feste Stufen (:steps [0.5 0.75 1.0]) mit Vorrat. | `37-last.fuga` |
| N37.3 | Ressource noch nicht geladen. (ready? finale) als Wert; bis dahin Ersatz. Ohne diese Abfrage: Fehlerstatus wie in Korpus 19 oder warten? | `37-last.fuga` |
| N37.4 | was tut eine Island, die ihren Tick nicht schafft? Auslassen, langsamer werden oder Qualitaet senken. Eine Audio-Island darf nie auslassen, eine :exact-Island darf nicht langsamer werden als ihre Kopien. Einstellung pro Island (:on-overrun). | `37-last.fuga` |
| N37.5 | Shader uebersetzen dauert. Beim Hot-Swap und beim ersten Zeigen einer Szene gibt es sonst einen Haenger. Alle Shader eines Programms vor dem Start und vor dem Swap im Hintergrund uebersetzen; fuer Szenen in inaktiven Zweigen auch. | `37-last.fuga` |
| N37.6 | Speicher. Eingefrorene Zweige halten Texturen (E3). Ein Budget fuer VRAM und eine Anzeige, wer wie viel haelt, gehoeren zu explain. | `37-last.fuga` |
| N38.1 | Hot-Swap gilt auf allen Rechnern am selben Tick | `38-ausfall.fuga` |
| N38.2 | das Tablett haengt an Rechner a. Faellt a aus, ist der Stift weg, egal wer uebernimmt. Geraete brauchen :on, und check muss sagen, was ein Ausfall kostet. | `38-ausfall.fuga` |
| N38.3 | die Welt ist :exact und laeuft auf allen dreien mit, gefuettert vom Journal des Servers. Faellt der Server aus, muss ein anderer Server werden, ohne dass zwei es zugleich sind. | `38-ausfall.fuga` |
| N38.4 | die implizite Island main gibt es im Cluster pro Rechner. Jede rechnet das ganze Bild oder nur ihren Ausschnitt? Hier ausdruecklich: eine Island pro Rechner, :visual, mit dem Ausschnitt ihres Ausgangs. | `38-ausfall.fuga` |
| N38.5 | Rueckkopplung im Bild (:visual) ist auf jedem Rechner eigener Zustand. An der Naht zwischen links und rechts passt er nur, wenn beide dasselbe rechnen. Zufall und Zeit muessen aus der Show-Zeit kommen, nie aus dem Rechner. | `38-ausfall.fuga` |
| N38.6 | nach der Uebernahme hat Rechner c keine Spur. :visual-Zustand ist weg, ausser er wird regelmaessig nachgezogen (:reanchor). Wie oft, und was kostet eine 4K-Textur ueber das Netz? | `38-ausfall.fuga` |
| N38.7 | Nachzuegler. Ein Rechner, der spaeter startet oder neu startet, braucht einen Snapshot der :exact-Islands und das Journal seither. | `38-ausfall.fuga` |
| N38.8 | Dateien. Medien und Programm muessen auf allen Rechnern in derselben Fassung liegen. Pruefsummen beim Start, sonst startet der Cluster nicht. | `38-ausfall.fuga` |
| N38.9 | der Operator verbindet sich mit dem Cluster, nicht mit einem Rechner. Editor und MCP sprechen mit dem Server; faellt er aus, muss die Verbindung umziehen. | `38-ausfall.fuga` |
| N39.1 | das ist ein Werkzeug, keine Show. Es laeuft als Prozess (Korpus 21): Muster zeigen, warten bis die Kamera es sicher gesehen hat, Bild festhalten, naechstes Muster. "Warten bis gesehen" haengt an der Verzoegerung von Projektor und Kamera. | `39-kalibrierung.fuga` |
| N39.2 | Schleife im Prozess, die Werte sammelt | `39-kalibrierung.fuga` |
| N39.3 | grab haelt eine Textur ueber Ticks fest | `39-kalibrierung.fuga` |
| N39.4 | die Rechnung dauert Sekunden. Sie darf keinen Tick blockieren: nativer Operator, der im Hintergrund laeuft und sein Ergebnis als Event liefert (wie Http in 34). | `39-kalibrierung.fuga` |
| N39.5 | das Ergebnis gehoert ins Venue, also in eine Datei neben dem Programm. Wie Store in Korpus 30: der Host schreibt, und das Venue liest neu. | `39-kalibrierung.fuga` |
| N39.6 | waehrend des Einmessens muss der Ausgang OHNE Warp zeigen. Das Programm muss also eine Stufe des Ausgangs umgehen koennen (:raw). | `39-kalibrierung.fuga` |
| N40.1 | das Modell ist eine Stufe eines Streams, kein Operator im Tick. Es laeuft in seinem eigenen Takt und liefert Bilder mit dem Zeitstempel ihres Eingangs. | `40-modell.fuga` |
| N40.2 | das aktuelle Kamerabild und die neueste Maske gehoeren nicht zum selben Augenblick. Entweder das Bild verzoegern, bis es zur Maske passt (richtig, aber spaeter), oder die alte Maske auf das neue Bild legen (schnell, aber Raender schleifen nach). Braucht eine Form: (aligned live maske). | `40-modell.fuga` |
| N40.3 | Groessen: Maske 256x256, Bild 1280x720. Die strenge Groessenregel verlangt hier ein ausdrueckliches resize. Richtig so. | `40-modell.fuga` |
| N40.4 | faellt das Modell aus oder wird zu langsam, steht die Maske. ok? und Alter des letzten Bildes muessen lesbar sein (wie N19.3). | `40-modell.fuga` |
| N40.5 | ein Modell ist nie reproduzierbar ueber Rechner hinweg. Im Cluster muss sein Ergebnis von einem Rechner kommen und verteilt werden, oder es bleibt :visual. | `40-modell.fuga` |
| P.1 | braucht ein Projekt eine Datei ausserhalb der Sprache? Hier ja: Wurzelmodul, Venue-Wahl und Bibliotheken mit Version muessen bekannt sein, bevor etwas gelesen wird. | `projekt/fugator.toml` |
| P.2 | das Venue kommt nicht ueber use, sondern ueber die Projektdatei oder die Kommandozeile (--venue tour). Das Programm benutzt Namen (wand, julia), die jedes Venue liefern muss. Das ist eine Schnittstelle: (requires-venue (Output julia) (Surface wand)). | `projekt/show.fuga` |
| P.3 | nur das Wurzelmodul hat einen Koerper auf oberster Ebene (die implizite Island main). Alle anderen Module duerfen nur definieren. Sonst gaebe es mehrere main. | `projekt/show.fuga` |
| P.4 | im Studio gibt es keine Lampen. par muss trotzdem existieren, sonst bricht licht.fuga. Ein Ersatz-Geraet (:simulated) mit Anzeige im Editor. | `projekt/venue-studio.fuga` |
| P.5 | alle Controls an einem Ort oder bei der Szene, die sie benutzt? Hier zentral, weil Presets, Cues und Pult sie alle brauchen. Dann sind es globale Variablen der Show. Liegen sie bei der Szene, heissen sie malen.wobble und sturm.wobble: Namen mit Modul. | `projekt/controls.fuga` |
| P.6 | sichtbar oder privat. Ein Control, das nur eine Szene intern braucht, soll im Pult nicht auftauchen und von aussen nicht setzbar sein (:private). | `projekt/controls.fuga` |
| P.7 | eine Island in einem Modul. Wer das Modul benutzt, bekommt die Island genau einmal, auch wenn drei Module es benutzen. Module sind keine Vorlagen (K11). | `projekt/welt.fuga` |
| P.8 | huion steht im Venue, nicht hier. Die Island nennt ein Geraet, das sie nicht kennt. Gleiche Schnittstellen-Frage wie P.2. | `projekt/welt.fuga` |
| P.9 | ein Operator, der einen Port einer Island dieses Moduls liest. Er ist nicht rein (haengt an der Island) und hat Zustand. Wer ihn aufruft, bekommt einen impliziten Eingang in seine Island. Zwei Aufrufer in derselben Island: zwei Zustaende, ein Port. | `projekt/klang.fuga` |
| P.10 | eine Szene ist ein Operator ohne Eingaenge mit Zustand. Sie liest Ports und Controls aus der Umgebung. Ihre Signatur () -> Texture verraet davon nichts. Fuer den Leser und fuer explain muss sichtbar sein, was ein Operator von aussen liest. | `projekt/szenen/malen.fuga` |
| P.11 | sturm zeichnet die Striche noch einmal. Zwei Szenen, die waehrend xfade beide laufen, zeichnen dieselben Striche doppelt. Gemeinsames gehoert vor den xfade. | `projekt/szenen/sturm.fuga` |
| P.12 | now ist die Show-Zeit. Die Szene will "Zeit seit Eintritt". Das ist ein prev im Zweig, das beim Eintritt neu beginnt: (since-enter), setzt :on-enter :reset voraus. | `projekt/szenen/finale.fuga` |
| P.13 | die Bibliothek braucht den Typ Stroke aus abend.welt und holt damit die Island world mit herein. Typen sollten in einem eigenen Modul ohne Islands liegen (abend.typen). Regel-Kandidat: ein Modul mit Island darf nur vom Wurzelmodul und von Szenen benutzt werden. | `projekt/lib/pinsel.fuga` |
| P.14 | benannte Parameter in der Signatur. Bisher sind :schluessel nur beim Aufruf vorgekommen. Reihenfolge, Standardwerte, Pflicht? | `projekt/lib/pinsel.fuga` |
| P.15 | privater Helfer. Ohne Sichtbarkeit ist jeder Operator eines Moduls oeffentlich und taucht in der Suche des Editors und im Vorschlag des LLM auf. (defop- …) oder :private. | `projekt/lib/fx.fuga` |
| P.16 | par.dimmer entsteht aus dem Profil im Venue. Dieses Modul kennt das Venue nicht. Der Typ von par muss aus (requires-venue (Fixture par)) folgen, mit Angabe des Profils. | `projekt/licht.fuga` |
| P.17 | Cue 2 setzt sturm-kraft ueber das Preset und szene ueber :set. Zwei Wege fuer dasselbe. | `projekt/ablauf.fuga` |
| P.18 | ein Preset und ein Enum-Fall heissen beide sturm/Sturm, ein Operator auch. Drei Namensraeume (Presets, Enum-Faelle, Operatoren) oder einer? | `projekt/ablauf.fuga` |
| P.19 | (Send world cmd (Clear)) nennt die Island world, die dieses Modul nicht benutzt (kein use abend.welt). Verweise in Aktionen muessen genauso aufgeloest werden wie im Code. | `projekt/pult.fuga` |
| P.20 | eine Szene testen heisst: Controls setzen, Ports fuettern, Bilder vergleichen. Der Test braucht ein Venue (hier keins) und Ersatz fuer Geraete und fuer die Island world. Islands muessen im Test ersetzbar sein (:with). | `projekt/tests/szenen.fuga` |
| P.21 | :run ist ein fn, enthaelt aber Zustand (D4). | `projekt/tests/szenen.fuga` |

## Neue Gruppen (ersetzen die Gruppen 2 bis 6)

Wichtigkeit A: vor dem Kern (Stufen L0 bis L2) zu klären. B: später.

| Gruppe | Thema | Wichtigkeit | Befunde | Anmerkung |
| --- | --- | --- | --- | --- |
| NA | Zustand, Nachbesserung an E1 bis E4 | A | N18.2 N18.3 N18.4 N19.4 N20.4 N26.6 N33.1 N33.2 N35.5 P.12 N21.9 S2 S3 H3 H6 | N18.2 ist ein Fehler in E1 Regel 1 und muss zuerst entschieden werden. |
| NB | Takte: Sample-Takt, langsamere Kontexte, Lesen zwischen Takten | A | N18.1 N18.5 N18.6 N33.3 N34.6 N37.4 N29.3 K22 | Prüft die Takt-Regel. `every` und die Lese-Formen gehören zusammen. |
| NC | GPU (bisher Gruppe 2): Pixel, Passes, Sammlungen, Readback, Zeichnen | A | K5 K6 K17 L1 V1 V2 V4 N22.4 N24.3 N25.2 N25.3 N25.4 N26.1 N26.2 N26.3 N26.4 N26.5 N27.1 N27.2 N27.3 N27.4 N27.5 N28.3 N28.4 N32.1 N32.2 N32.3 N32.4 N36.2 N37.2 N40.3 N23.8 P.11 | Entscheidung 1 liegt vor. Entscheidungen 2 bis 4 jetzt mit den Programmen 17, 25, 26, 27, 32. |
| ND | Identität und Hot-Swap | A | N20.1 N20.2 N20.3 N20.5 N20.6 N20.7 N38.1 N37.5 A3.1 A3.2 A3.3 A4.1 A4.2 A5.1 A5.3 A6.1 | Kernversprechen Live-Coding. Die Regel 'Scope und Name' bricht bei Umbenennen und Herausziehen. |
| NE | Fehler: Status, Werte, Ersatz, Transaktion | A | N19.1 N19.2 N19.3 N19.5 N19.6 N19.7 N19.8 N21.4 N31.8 N37.3 N40.4 | Der Mechanismus Fehlerstatus ist nirgends festgelegt. |
| NF | Delegates, Reinheit, Rechnen nur bei Änderung (bisher Gruppe 3) | A | K7 K8 K9 G2 G7 N24.1 N24.2 N24.4 N24.5 N25.1 N31.2 N31.9 N36.5 N36.6 P.9 P.10 S7 | Neu: zweiter Delegate-Typ `Op` und 'nur bei Änderung neu rechnen'. |
| NG | Lesen, Schreiben, Effekte nach außen (bisher Gruppe 4) | A | K10 K23 D3 N32.5 N34.2 N34.3 N34.8 N35.2 N35.3 N35.6 N39.4 N28.2 N28.5 N30.5 N39.5 N36.3 | Neu: Effekte, die dauern (Datei, Netz), und Zurückschreiben in Deklarationen. |
| NH | Module, Namen, Projekt (bisher Gruppe 5) | A | K11 K24 H8 P.1 P.2 P.3 P.4 P.5 P.6 P.7 P.8 P.13 P.14 P.15 P.16 P.18 P.19 A2.1 A2.2 N31.6 N31.7 N21.1 N21.8 N25.6 | Venue als Schnittstelle des Programms ist neu und wichtig. |
| NI | Zeit: Springen, Prozesse, Rechnen ohne Echtzeit | A | N29.1 N29.2 N29.4 N29.5 N29.6 N21.2 N21.5 N21.6 N39.1 N39.2 N39.3 N35.7 N30.6 D12 | Zustand gegen Zeitachse. Kein unlösbares Problem, aber eine Entscheidung pro Island. |
| NJ | Auswege und eigene Typen | B | N23.1 N23.2 N23.3 N23.4 N23.5 N23.6 N23.7 N22.1 N22.2 N22.3 N22.5 | Eine Form für fremden Code fehlt im Kern. Interfaces mit mehreren Typen. |
| NK | Show: Arbitration, Playbacks, Cues, Deklarationen (bisher Gruppe 6) | B | D1 D2 D10 D11 N30.1 N30.2 N30.3 N30.4 N30.7 N21.3 N21.7 A1.1 A5.2 P.17 S6 H9 G9 G10 | Stufe L4. Die Arbitration hält, hat aber offene Ränder (Fader bei Farben, Freigeben, Blind). |
| NL | Bühne, Geräte, Cluster | B | D14 N28.1 N28.6 N28.7 N36.1 N39.6 N34.5 N34.7 N37.1 N37.6 N38.2 N38.3 N38.4 N38.5 N38.6 N38.7 N38.8 N38.9 N40.1 N40.2 N40.5 N35.1 | Stufe L5 und Venue. |
| NM | Bibliothek und Typen | B | D4 N31.1 N31.3 N31.4 N31.5 N36.4 N36.7 N34.1 N34.4 N35.4 N25.5 P.20 P.21 V7 | Meist Bibliothek. Wichtig darin: Reihenfolge in Maps, Tests mit ersetzbaren Islands. |

## Entscheidungen Gruppe NA (30.11.2026)

**E5. E1 Regel 1 neu gefasst (aus N18.2).** `(prev e init)` ist der Wert von `e` bei der vorigen Aktivierung des Kontexts, in dem `e` berechnet wird. Für einen Namen ist das der Ort seiner Definition (`let`: wo es steht; Parameter: die Aufruf-Instanz; Name im `for-each`-Körper: die Element-Instanz; Name aus einem Muster: der Zweig). Für einen Ausdruck ohne Namen ist es der Ort des `prev`.
- Eine Zelle pro Name. Sie weiß, ob es einen vorigen Wert gibt. Fehlt er (erste Aktivierung, nach Reset), nimmt der Leser seinen Startwert, der dann berechnet wird. Verschiedene Startwerte pro Leser sind erlaubt, `check` gibt einen Hinweis.
- Einfrieren gilt für alles, was in einem Zweig definiert ist, auch für dort aufgerufene Operatoren mit Zustand.
- `(prev x init :reset c)` ist Kurzschreibweise für `(if c init (prev x init))` und wirkt nur auf diesen Leser.
- Vorwärtsverweis nur als bloßer Name oder Feldpfad (`(prev s.phase (Wet))`), auf einen Namen im selben oder einem umgebenden `let`.
- Jeder Name wird in einem `let` genau einmal gebunden. Verdecken über Ebenen ist erlaubt, außer ein Vorwärtsverweis in `prev` würde dadurch mehrdeutig.
- Präzisierung von E2: Ein Delegate definiert keinen Zustand, darf aber `prev` auf äußere Namen lesen.

**E6. Startwerte (aus N26.6, N35.5, N20.4).**
- Der Startwert ist ein fauler Ausdruck ohne eigenen Zustand. Er wird nur berechnet, wenn ein Leser keinen vorigen Wert findet. Quellen (`(texture live)`) sind erlaubt, Operatoren mit Zustand nicht.
- Der Startwert pro Platz (`:init (fn [i] …)`) gehört zum Konstruktor der Sammlung.
- `Stored` ist ein getypter Speicherplatz des Hosts: `(Stored x :type T :else wert)`, lesen mit `(stored x)` (zuletzt gesicherter Inhalt), schreiben mit dem Effekt `(Save x wert)`. Fuga-Text im Datenordner des Projekts. In `:exact`-Islands steht jede Änderung im Journal.
- `:resume true` an der Island: Start aus Snapshot plus Journal, derselbe Mechanismus wie Nachzügler und Übernahme im Cluster. CPU-Zustand zugesichert, GPU-Zustand nur auf Wunsch. Die Show-Zeit läuft weiter, wo sie stand. Snapshot schlägt `Stored` (folgt aus der Faulheit). Schutz vor Absturzschleifen, `--fresh`. Stufe L3. Programmänderungen zwischen Läufen: Regeln des Hot-Swap.
- Ein geänderter Startwert wirkt im Betrieb nicht von selbst. Der Swap-Bericht nennt ihn; die Aktion "Zustand neu starten" (Zelle oder Region) gibt es im Editor und über MCP, in `:exact`-Islands als Befehl im Journal.

**E7. Eintritt und Austritt (aus S2, S3, H6, P.12, N21.9).**
- Eingebauter, im Tick fester Wert `(entered?)`: wahr bei der ersten Aktivierung eines Kontexts, wenn er bei der vorigen Aktivierung des umgebenden Kontexts nicht aktiv war.
  1. Kontext: nächster umgebender Zweig von `if`/`match` oder Element-Körper. Operator: Aufrufstelle. Delegate: wo es steht.
  2. `match`: derselbe Zweig mit anderem Payload ist kein Eintritt.
  3. `for-each`: neuer Schlüssel oder Index; auf der GPU neue Generation des Platzes.
  4. Ein `reset-when` um einen Kontext löscht dessen Vorgeschichte (danach Eintritt); innerhalb ist es durchsichtig. In einem langsameren Kontext (`every`) gilt der Eintritt bis zur nächsten Aktivierung des Lesers.
  5. Oberste Ebene: wahr im ersten Tick und für neu eingespielten Code, nicht nach `:resume`.
  6. Das Bit ist Zustand des umgebenden Kontexts. In einem eigenen Zweig eines Delegates oder Texel-Operators ist `(entered?)` nicht erlaubt. Kosten nur, wo es benutzt wird.
- Kein Austritt im Kern. Bibliothek: `(falling c)` für Zweige, `(removed xs schlüssel)` für Elemente (mit letzten Werten). `lifecycle :exit` entfällt, `:enter` ist `(when (entered?) …)`. `:on-enter :reset` ist `(reset-when (entered?) körper)`.
- Bibliothek auf `prev`: `first?`, `age`, `rising`, `falling`, `changed?`, `became?`, `time-true`, `added`, `removed`.
- Regel: Was bestimmt, ob ein Teil läuft, ist eine Form und kein Operator (Argumente eines Operators werden immer berechnet). Kern: `if`, `match`, `for-each`, `reset-when`. Umschreibungen: `when`, `hold-when`, `every`, `xfade`.
- Offen nach NK: Zeit im Zustand bei Automaten als reine Funktion im `fold` (H3).

**E8. IDs, In-place, Ebene der Bedingung (aus N18.3, N18.4, N33.2, N19.4, K21).**
- IDs haben den CPU-Typ `Id` (vergleichbar, als Schlüssel erlaubt, sonst undurchsichtig). Drei Quellen: `(event-id e)` aus Session, Herkunft und Folgezähler des Absenders; `(new-id salz…)` aus Session, logischer Island, Aufrufstelle samt Element-Schlüssel, Tick und Salz; `(id-of teil…)` rein aus den Argumenten. `new-id` ohne Salz in einem Delegate gibt einen Hinweis. In GPU-Sammlungen ist die Identität Platz plus Generation.
- Zufall: `(random salz)` aus Seed der Island, Aufrufstelle, Tick und Salz, ohne Session (die Show sieht jeden Abend gleich aus). `(hash …)` hängt nur an den Argumenten. Im Pixel-Delegate ist die Pixel-Position als Salz nötig.
- In-place: Listen und Maps sind persistente Strukturen; kein Operator kopiert eine ganze Liste (geteilt O(log n), ungeteilt an Ort und Stelle). Flache Typen fester Größe werden bei geteiltem Wert ganz kopiert. Der Compiler gibt jeden Namen nach seiner letzten Verwendung frei und plant den ändernden Verbraucher zuletzt ein. `send` und `prev` mit mehreren Lesern halten den Wert. GPU: Entscheidung am Graph, `explain` zeigt sie. Lizenz der Bibliothek für persistente Strukturen prüfen (`im`: vermutlich MPL-2.0).
- Die Bedingung einer Form liegt auf der Ebene, auf der die Form steht. Oberste Ebene: CPU-Wert (GPU-Wert nur über `readback`). Im Körper eines `for-each` über eine GPU-Sammlung: Wert des Elements. Für Texturen: `select` oder `(finite x ersatz)`.
- Anforderung an die Laufzeit: Bei `:key` im Sample-Takt die Zuordnung behalten, solange Schlüssel und Reihenfolge gleich bleiben.

Gruppe NA ist damit abgeschlossen (E5 bis E8).

## Entscheidungen Gruppe NC: GPU (30.11.2026)

**E9. Raster (aus K5, K17, V1, V2, N22.4, N27.3, N27.5, N32.1, N37.2, N40.3).**
Eine Textur ist ein Wert auf einem Raster, keine Sammlung. Es gibt kein `for-each` über Pixel.
1. Ein Begriff für alle Dimensionen: Wert auf der GPU (0), Textur (2), Volumen (3); eine Dimension folgt bei Bedarf. Die Dimension folgt aus dem Typ der Größe (`(rel …)`, `(vox …)`). Aggregate liefern das Raster mit null Dimensionen.
2. Records als Texel bedeuten "Record aus Rastern"; der Compiler verteilt Felder auf Kanäle und Texturen, `explain` zeigt es.
3. Randregel pro Lesezugriff: `:edge :clamp` (Standard), `:zero`, `:wrap`, `:mirror`. Bibliotheks-Operatoren mit Nachbarzugriff reichen `:edge` durch.
4. Halbieren rundet ab, mindestens eins.
5. Zwei Größen sind gleich, wenn sie derselbe Ausdruck sind. Wo das erst zur Laufzeit feststeht, prüft die Laufzeit (Fehlerstatus).
6. `generate` ist die Grundform: `(generate größe (fn [p] …))`, Delegate rein, `p` mit `.px`, `.uv`/`.uvw`, `.size`.
7. Lifting ist Kurzschreibweise, definiert über `texel`. Nur Texel-Operatoren: rein, nur Texel-Typen (feste Größe aus Zahlen, Enums ohne Payload), keine Raster-Parameter, keine Delegates. Direkt passende Typen (Instanzen) gehen vor.
8. Kein Lifting für `if` und `match`; pro Pixel wählt `select`.
9. Größen müssen gleich sein; kein verstecktes Umrechnen.
10. Jeder Ausdruck bedeutet ein fertiges Raster; Verschmelzen ist Optimierung; "Pass" ist kein Sprachbegriff.
11. Zustand pro Pixel ist `prev` auf dem ganzen Raster; bei Größenänderung wird umgerechnet.
12. Jede Island hat eine Bezugsgröße für `(rel k)` (Standard: erster Ausgang, sonst `:size`). Umgerechnet wird nur am Ausgang, mit `:fit :stretch|:contain|:cover`.
13. Lifting verlangt gleiche Dimension; null Dimensionen passen zu allem.
14. `sample` filtert nur komponentenweise mischbare Typen, liest die Grundstufe; Mips nur mit `(mips a)`. Int, Bool, Enum: `texel` oder `:filter :nearest`. Typen mit eigener `Lerp`-Instanz: Meldung.
15. Formate nach Texel-Typ: `Color` 16 Bit Float, sonstige Floats 32 Bit, Int und Enum 32 Bit Integer, Bool 8 Bit; `:format` überschreibt.
16. Aggregate heißen `sum`, `mean`, `count`, `any`, `all`, `min-of`, `max-of`.
Aus E7/E8: `(entered?)` im eigenen Zweig verhindert Lifting; `random` im Pixel-Delegate braucht die Position als Salz; Bedingungen auf oberster Ebene sind CPU-Werte.
Vorgemerkt für die Bibliothek: `length` doppelt belegt; `Color` vormultipliziert?; Filtern von 32-Bit-Float ist in wgpu optional.

**E10. Passes, Schleifen, Readback (aus K6, L5, L6, V3, N27.1, N27.4, N28.4, N32.2 bis N32.4, N36.2, N23.8).**
- Grundsatz: Zahl und Reihenfolge der Passes, Größen und Formate liegen auf der CPU. Die Zahl der Elemente in einem Pass und alles pro Pixel oder Element darf auf der GPU liegen. Ein `if` auf oberster Ebene spart den Pass ein, `select` rechnet beide Seiten.
- Schleifen nach Ebene: `iterate`, `iterate-until`, `fold` werden im Delegate zur Schleife im Shader, auf oberster Ebene über Raster zu einer Folge von Passes. Schrittzahl darf ein CPU-Wert sein; ist sie kein Literal, ist `:max` Pflicht. Abbruch nach GPU-Daten auf oberster Ebene ist ein Fehler (Muster: Schrittzahl im `prev`, nachregeln über Readback).
- `(iterate-all x n schritt)`: wie `iterate`, liefert alle Stufen samt Startwert (n+1 Elemente). Der Name `scan` bleibt frei.
- `(readback g start)`: nur auf oberster Ebene, zählt für die Kausalität wie `prev`. `:latest` (Standard) oder `:delay k` (genau k Ticks; verfehlte Fristen: voriger Wert, Fehlerstatus, Protokoll). Typen: 0 Dimensionen → Wert, 1 → `Array`, Textur → `Image` (Hinweis auf Kosten, `:scale`). In einer `:exact`-Island ein Fehler. Beim Rechnen ohne Echtzeit wartet Readback auf seine Soll-Verzögerung. Verzögerungen der Geräte gehören ans Venue (NL).
- Schreiben an eine beliebige Stelle ist Zeichnen mit additivem Mischen (Entscheidung 4). Schreiben in Volumen und in fremde Plätze einer Sammlung: native Operatoren. Operatoren mit versteckten Passes sind nativ.
- `explain` liefert Daten (Passes, Raster mit Größe/Format/Speicher, Doppel-Buffer mit Grund, Readbacks), auch über MCP, und ist in Tests prüfbar. Die Zahlen gehören nicht zur Bedeutung des Programms.

**E11. Sammlungen mit festen Plätzen (aus N26.1 bis N26.6, V4, E3, E7).** Geändert am 01.12.2026 durch N11: `:empty` an den Aggregaten heißt `:else`.
- Zweiter Sammlungstyp Pool: `(pool T :capacity n :init (fn [i] …))`, `:init` freiwillig (sonst leer). Feste Zahl Plätze, jeder belegt oder leer, Records fester Größe, Identität ist Platz plus Generation, Reihenfolge ist Platzordnung. Gleiche Bedeutung auf CPU und GPU.
- Ein Pool lebt in einer Domäne, auch durch `prev`. **Geändert durch W7 (01.12.2026):** Er liegt auf der GPU, außer er trägt `:domain :cpu`. Abgeleitet wird nichts mehr; was auf der GPU nicht geht, ist ein Fehler an der Stelle, die es verlangt. `:domain :gpu` darf weiter dastehen. (Fassung vom 30.11.: Die Domäne folgt aus allen Verwendungen; `check` nennt die Stelle, die die CPU erzwingt; `:domain :gpu` macht das Ausweichen zum Fehler.)
- `for-each` über belegte Plätze, Ergebnis mit gleicher Belegung, `:index` ist die Platznummer, kein `:key`. `filter` leert Plätze, schiebt nicht zusammen. `append` (Liste, `Seq` oder Pool) füllt den niedrigsten freien Platz zuerst und erhöht die Generation; voll: neue verfallen (Zahl verspätet im Fehlerstatus) oder `:overflow :ring`. Kein `for-each` über zwei Pools; "mein voriger Wert" ist `(prev p.feld start)`. Sortieren nur als Option beim Zeichnen. `fold` über einen Pool nur auf der CPU.
- Zustand im Element-Körper gehört zur Belegung: ein Buffer pro Zelle, Neubeginn und `(entered?)` bei neuer Generation. Eigenes Element lesen: an Ort und Stelle; Nachbarn lesen: zwei Buffer.
- `Seq` ist eine begrenzte, nicht gespeicherte Folge, überall: Quellen `(range n)`, `(neighbours …)`, `(bounded liste n)` (schneidet ab, Fehlerstatus). `for-each` und `filter` darüber liefern wieder eine `Seq`; `fold` und Aggregate verbrauchen sie. Zur Liste wird sie nur, wo gespeichert wird (`prev`, `send`, Record-Feld): auf der CPU von selbst, auf der GPU ein Fehler. Zustand im Körper über einer `Seq`: Index als Schlüssel, nur CPU.
- Aggregate nehmen nur eine Sammlung (kein Delegate). `:empty` ist Pflicht bei `mean`, `min-of`, `max-of`.
- Grenzen: Kapazität fest (Änderung setzt zurück); `Id` im Element zwingt auf die CPU (nach W7: ist in einem GPU-Pool ein Fehler, Ausweg `:domain :cpu`); kein GPU-Pool in eine `:exact`-Island; Ereignisse aus dem Pool nur als Zahl über `readback`; neue Elemente mit GPU-bestimmter Zahl später.
- Kosten: Platzvergabe braucht pro Tick mit neuen Elementen einen Durchlauf über alle Plätze; Zeichnen ruft den Shader für alle Plätze auf (Operator darf verdichten).

**E12. Zeichnen und Daten wechselnder Größe (aus L1, N24.3, N25.2 bis N25.4, N36.2, W03, Programm 15).**
- Geometrie (Kurve, Mesh, gesetzter Text) ist ein unveränderlicher Wert wechselnder Größe. Er entsteht auf der CPU oder in einem nativen Operator auf der GPU, wird nur bei anderem Wert neu hochgeladen und ist in Delegates nie lesbar. Der Typ nennt den Eckpunkt: `(Mesh V)`, `(Curve S)`.
- `draw` ist ein eingebauter Operator (keine Kernform): `(draw mesh :instances xs :size s | :into ziel :vertex (fn [v i] …) :fragment (fn [f i] …) :blend … :order … :depth … :camera …)`. `generate` holt, `draw` schreibt.
  - Instanzen: Liste (Felder fester Größe werden hochgeladen), Pool, `Seq` oder die Texel eines Rasters. Ohne Instanzen bleiben die Delegates zweistellig.
  - Slots sind Delegates mit Ebene: Instanz auf der CPU, Instanz auf der GPU, Eckpunkt, Pixel. GPU-Slots müssen GPU-fähig sein und sehen nur Felder fester Größe.
  - Das Ergebnis von `:vertex` (Position plus weitere Felder) kommt in `:fragment` interpoliert an. Liefert `:fragment` einen Record, entsteht ein Record aus Rastern.
  - `:into` zeichnet auf ein vorhandenes Ziel (an Ort und Stelle, wenn es sonst niemand hält). Tiefe gehört zum Ziel (Record aus Farbe und Tiefe). Mehrere `draw` nacheinander auf dasselbe Ziel werden ein Pass.
  - Mischen `:over`, `:add`, `:max`, `:replace`; Reihenfolge der Sammlung oder `:order`. Nur auf oberster Ebene.
- Bibliothek: `draw-points`, `draw-instances`, `draw-cards` in Fuga über `draw`; `draw-strokes`, `draw-lines`, `draw-text`, `render` nativ mit demselben Slot-Vertrag.
- Effekte pro Element: (a) Wert pro Element in ein Hilfsraster zeichnen, ein Effekt über das Bild nimmt es als Parameter; (b) Schichten nach Zustand statt Elemente. Textur pro Element bleibt erlaubt, mit Warnung W03.
- `Color` ist linear und vormultipliziert; `(rgba r g b a)` multipliziert selbst.
- Treffertest: auf der CPU für Geometrie-Werte (ungenau bei Verformung im Delegate), sonst ID-Raster mit Readback.
- Prüfung: für `draw` ist die Referenz der nicht optimierte Pfad auf lavapipe, dazu Golden Images mit Toleranz. "CPU gegen GPU" gilt für `generate`, Lifting und Pools.
- Offen als eigene Entscheidung: Koordinatenraum für 2D (0 bis 1 in beiden Richtungen oder Höhe als Einheit). Offen: S10, Zeichen-Operator verlangt "Record mit Feld `curve`".

Gruppe NC ist damit abgeschlossen (E9 bis E12). Programm 15 ist nach E12 korrigiert, 02, 05, 06 an E9/E11 angepasst.

## Entscheidungen Gruppe NB: Takte (30.11.2026)

**E13. Takt und Ausführung einer Island (aus N18.1, N34.6, N37.4, N29.3).** Präzisiert am 01.12.2026 durch N19 in `../nd-abschluss.md`: Beim Nachrechnen im Rückstand werden nur verspätete Bilder und Klang-Blöcke verworfen; `send` wird ausgeführt.
- Zwei Arten Takt, eine Quelle pro Island: Raster der Show-Zeit (`:tick 120`, auch Klang mit `:tick 48000 :block 256`) und Bildtakt (`:tick :display`, Standard für `main`; ohne Bildschirm fester Takt 60). Bei mehreren Ausgängen mit verschiedenen Bildraten gibt einer den Takt.
- Die Formel "Tick k bei ⌊k·254.016.000.000/f⌋" gilt für das Raster. Im Bildtakt ist ein Tick ein gezeigtes Bild, `now` die Show-Zeit, für die es gerechnet wird; eine Island im Bildtakt ist nie `:exact` (außer beim Rechnen ohne Echtzeit).
- `tick-dt` ist die Show-Zeit seit dem vorigen ausgeführten Tick der Island. Außerhalb von `:exact` gilt die Obergrenze `:max-dt` (Standard 100 ms). `tick-dt` hängt nie an der Zeit einer Timeline.
- Sample-Takt wird in Blöcken ausgeführt; das Gerät zieht nur die Ausführung. Innerhalb der Island ändert die Blockgröße nichts am Ergebnis; zwischen Islands bestimmt sie, wann Nachrichten ankommen. Zustellregel: erster Empfänger-Tick nach der Sendezeit, der noch nicht gerechnet ist; in `:exact`-Islands steht er im Journal. Die Bedeutung von Wert-Ports bleibt "letzter Wert vor dem Tick des Empfängers".
- Events an eine Klang-Island: mit `:offset` (Standard eine Blocklänge) stimmt ihr Abstand auf das Sample, sonst sind sie auf Blöcke gerastert.
- Rückstand: `:exact` rechnet alle Ticks nach (verspätete Ausgabe wird verworfen); sonst `:on-overrun :catch-up` oder `:skip`; Bildtakt braucht nichts. Verpasste Audio-Blöcke werden gezählt.
- Die Island im Block-Takt `(block 512 :of 48000)` bleibt als eigene Art (ein Tick ist ein Block als Wert).
- Stufe: Klang-Erzeugung im Sample-Takt später (braucht übersetzte Schleifen); Analyse im Block-Takt früh.
- Offen nach NL: welche Uhr Meister der Show-Zeit ist (Host, Audiogerät, PTP, Timecode) und der Ausgleich am Gerät.

**E14. Langsamere Kontexte (aus N18.6, E7).**
- Neue Kernform, die sechzehnte: `(every-when c körper)`. Der Körper läuft bei der ersten Aktivierung und in jedem Tick, in dem `c` wahr ist; dazwischen hält der Wert. Es braucht nie einen Startwert. `tick-dt` im Körper ist die Summe der äußeren `tick-dt` seit dem letzten Lauf, `tick-rate` der Kehrwert.
- `(every n körper)` ist Umschreibung auf `(every-when (pulse-every n) körper)`. Bibliothek: `(pulse-every n :phase k)`, `(pulse-rate hz)`, `(gather c events)` (Liste aller Events seit dem letzten `c`).
- Drei Arten Lücke: `if`/`match`/`hold-when` sind Pause (Zeit steht); `every-when`/`every` sind gröbere Schritte (Zeit läuft als Summe weiter); fehlender Schlüssel im `for-each` ist das Ende der Instanz. `hold-when` bleibt Umschreibung auf `if` und `prev` mit Startwert.
- Zustand im Körper nach E5 (langsame Zellen; `prev` auf äußere Namen ist der vorige äußere Tick). Der Lauf-Zustand gehört zum umgebenden Kontext; `reset-when` außen lässt den Körper im nächsten Tick laufen. `(entered?)` ist durchsichtig und gehalten bis zum nächsten Lauf.
- Lesen über die Grenze: Events direkt im Körper zu lesen ist ein Fehler (außen sammeln, `gather`). Lint: `history` oder `delay` im Körper auf einem äußeren Namen. Kurze Pulse zwischen zwei Läufen sind innen nicht sichtbar.
- Effekte im Körper geschehen nur in Ticks, in denen er läuft; `output` dort gibt einen Hinweis. `c` liegt auf der Ebene der Form (E8). Auf oberster Ebene fallen in den übrigen Ticks die Passes weg.
- Kein schnellerer Kontext (mehrere Schritte pro Tick mit Zustand): eigene Island oder `iterate` ohne Zustand.

**E15. Lesen zwischen verschiedenen Takten (aus N33.3, N18.5).** Geändert am 01.12.2026 durch N11: `:start` am Port heißt `:init`.
- Wert-Ports haben im Kern zwei Lese-Arten: `:latest` (Standard, letzter Wert vor dem eigenen Tick) und `:all` (ein Eintrag pro `send` seit dem vorigen eigenen Tick, als Events mit Sendezeit). Event-Ports wie in E2. Übertragen wird nur, was ein Leser sehen kann.
- Wert vor der ersten Nachricht: Startwert am Leser (`(port a b :start v)`) oder an der Deklaration des Ports; fehlt beides, Fehler.
- Zwischenwerte sind Bibliothek auf `:all`: `:read :interpolated` zeigt den Stand eine Sender-Periode plus einen eigenen Tick zurück, braucht `Lerp`, hält bei fehlendem Wert den letzten. Ohne bekannte Sender-Periode ist `:lag` Pflicht. Für Listen mit Schlüssel noch offen.
- Die Show-Engine rechnet Controls als eingebaute Island `show` mit festem Takt (Standard 120 Hz). Ein Control zu lesen ist Port-Lesen (`:latest`, mindestens ein eigener Tick später; `:interpolated` für Zahlen). Keine automatische Glättung; Hinweis, wenn ein Zahlen-Control im Sample-Takt ungeglättet in die Rechnung geht.
- Kein Lesen im selben Tick zwischen Islands; Verzögerung summiert sich pro Station; Islands rechnen parallel. `:phase` an festen Takten verkleinert die Verzögerung. Die Sendezeit einer Island im Bildtakt ist der Zeitpunkt des Rechnens.
- Samples an langsamere Islands als Block (`history` außen, `every`).
- Mehrere Schreiber: Wert-Port Fehler, Event-Port erlaubt.

Gruppe NB ist damit abgeschlossen (E13 bis E15).

NE Schritt 1 ist am 02.12.2026 entschieden (`../ne-abschluss.md`, Abschnitt 5.2b). Das berührt Entscheidungen weiter oben, deren Wortlaut hier stehen bleibt: E7 (ein Tick, in dem ein Zweig oder Element nur wegen eines fehlenden Werts nicht lief, zählt für `(entered?)` nicht); E8 (auch `prev` mit nur einem Leser hält seinen Wert bis zum Ende des Ticks); E14 (Fehlen nach einem Fehler ist eine vierte Art Lücke und verhält sich wie Pause; eine fehlende Sammlung beendet keine Instanz). Das Wort "Fehlerstatus" heißt seitdem Fehler (der Ausdruck hat keinen Wert) in E9 Regel 5 und bei der Rekursionstiefe, und Warnung zur Laufzeit (das Programm rechnet mit dem festgelegten Ergebnis weiter) in E3 (doppelter Schlüssel), E10 (verpasste Frist bei `readback :delay`) und E11 (voller Pool, `bounded`). Die Befunde N19.1, N19.2, N19.5 (teils), N19.6, N19.7, N21.4 und N31.8 sind damit beantwortet; N19.3, N19.8, N37.3 und N40.4 folgen mit den Schritten 2 und 5 und mit NG.

NE Schritt 2, erster Teil, ist am 02.12.2026 entschieden (`../ne-abschluss.md`, Abschnitte 6.1, 6.1a, 6.1b; zusammengefasst in `../nd-abschluss.md`, Nachträge). Das berührt Entscheidungen weiter unten und oben, deren Wortlaut hier stehen bleibt: E19 Regel 1 (eine Geste im Graph ist ein Zwischenstand und wird mit Löchern `_` und Baustellen angenommen; bewusst Eingereichtes wird nur wegen neuer Fehler abgelehnt), Regel 10 (drei Gründe für den Rückfall; in `:develop` bleibt ein Fehler stehen, und ein Verursacher wird gesperrt); E18 Regel 2 (in `:develop` schließt ein Gerät nicht, weil seine Benutzung verschwindet; Schonfrist), Regel 3 (Bestätigung in `:develop` im Voraus), Regeln 7 und 10 (für Gesten in `:develop` eine Frist, und Baustelle statt Ablehnung), Regel 8 (Beiseitegelegtes gehört dem Vorrat); E16 und B1 Regel 2 (eingefroren vor "nicht zuordenbar"); W2 Regel 5 (eine Geste reicht sofort ein) und die Vormerkung "Liste der Gesten" (jeder Stand des Graphen hat einen Text; eine Geste ist eine Transaktion); W8 Regel 1 (die Bereitschaft `ready` gilt auch für das, was nach der Frist noch vorbereitet wird). Beantwortet ist damit aus E18 "wie eine noch ladende Datei im Programm aussieht" (Platzhalter und Status). Offen bleiben aus E18 der Mechanismus "Ausfall und Wiederkehr" im Einzelnen und die Sicherung von GPU-Bestand gegen Geräteverlust (NE 6.3, 6.4).

NE Schritt 2, zweiter Teil, ist am 02.12.2026 entschieden (`../ne-abschluss.md`, Abschnitt 6.2; zusammengefasst in `../nd-abschluss.md`, Nachträge). Das berührt: N19.6 und N31.8 (bestätigt: `at` und `get` liefern `Option`; dazu kommt `at` mit Randregel, wie in der Vormerkung zu W4 gewünscht); E9 Regel 5 (bleibt; eine Quelle kann die Größenprüfung nicht mehr auslösen, weil sie in ihrer deklarierten Größe liefert); P11 (Ganzzahl-Division durch null: festgelegtes Ergebnis mit Warnung); E6 ("Zustand zurücksetzen" wird am Fehler mit Umfang angeboten); B1 Regel 3 (die Bestätigung im Voraus trägt den selbsttätigen Neubeginn in `:installation`). N19.8 (Fehler müssen irgendwo ankommen) und N37.3 folgen mit Schritt 5.

NE Schritt 2, dritter Teil, ist am 02.12.2026 entschieden (`../ne-abschluss.md`, Abschnitt 6.3; zusammengefasst in `../nd-abschluss.md`, Nachträge). Das berührt: E18 Regel 3 (`:fallback` der Ausgangsstufe gilt für jede Ursache; Vorgabe nach Modus) und die Vorgabe aus E18 an NE, den Mechanismus "Ausfall und Wiederkehr" zu regeln (für Senken beantwortet: dasselbe Wort `:fallback` an jedem Gerät; für Quellen gilt Wert und Status aus NE1). N34.6 (Ausgang ohne Bildschirm) bleibt bei NG.

NE Schritt 2, vierter Teil, ist am 02.12.2026 entschieden (`../ne-abschluss.md`, Abschnitt 6.4 mit L1 bis L13; zusammengefasst in `../nd-abschluss.md`, Nachträge). Das berührt: E18 (die Vorgabe an NE, ob GPU-Bestand gegen den Verlust des Geräts gesichert wird, ist beantwortet: `:keep` an GPU-Zustand schließt Snapshots der Island in Abständen ein, sonst auf Wunsch, flüchtiger nie; zu Regel 10: das eigene Budget wird vor dem Befehl geprüft, fehlender Speicher ist kein später Fehler; zu Regel 5: lässt sich nach einem Wechsel der Auflösung nicht neu anlegen, bleibt die alte Größe); E19 Regel 10 (ein Fehler nimmt einen Swap nur zurück, wenn der Swap die Island des Ursprungs berührt hat; was "geändert" heißt, sagt Regel 5) und Regel 14 (hilft der Neubeginn einer nativen Instanz nicht, bleibt der Neustart des Hosts; eine WASM-Komponente wird neu instanziiert); E1 mit `../kern.md` 4.1 Nummer 9 (eine unbrauchbare native Instanz wird nicht zurückgesetzt, sondern neu angelegt); N16 (eine unbrauchbare Instanz in einer `:exact`-Island kommt aus Snapshot und Replay zurück); P12 (eine bleibende Abweichung steht im Journal). 6.5 folgt im nächsten Vermerk.

NE Schritt 2, fünfter Teil, ist am 02.12.2026 entschieden (`../ne-abschluss.md`, Abschnitt 6.5; zusammengefasst in `../nd-abschluss.md`, Nachträge). Das berührt: E8 (`(finite x ersatz)` bleibt; dazu kommt, dass eine Zelle von selbst nichts annimmt, was nicht endlich ist, und dann ihren alten Wert behält, je Zahl, Vektor oder Texel); N19.4 (bestätigt: Die Reparatur geschieht pro Pixel auf der GPU, und zwar im Kernel, der die Zelle schreibt; `reset-when` braucht dafür keine GPU-Bedingung); `19`, Fall 3 (das `select` wählt Schwarz statt des alten Texels und ist nicht mehr nötig, damit das Bild überlebt); E1 und E6 (ist der Startwert einer Zelle nicht endlich, gilt der neutrale Wert des Typs); die Aufstellung in v0.2 Kapitel 8 (`:nan-guard` an der Island statt am Process, Zählen in jedem Modus). 6.6 folgt im nächsten Vermerk.

NE Schritt 2, sechster Teil, ist am 02.12.2026 entschieden (`../ne-abschluss.md`, Abschnitt 6.6 in zweiter Fassung; zusammengefasst in `../nd-abschluss.md`, Nachträge). NE Schritt 2 ist damit abgeschlossen. Das berührt: E13 (geändert: Aufholen ist für jede Island begrenzt, auch `:exact` lässt darüber Ticks aus, als Eintrag im Journal, und `:max-dt` gilt dann auch dort; dazu die harte Grenze für einen Tick und die Größengrenze für einen Wert an der Island); E19 Regel 5 (ergänzt: ein überfälliger Tick wird für einen bereiten Swap gestrichen) und Regel 10 (die harte Zeitgrenze für den Hänger ist bestimmt; anhaltender Rückstand nimmt nichts zurück, außer in `:installation` mit einem `Budget`); N37.1 und N37.2 (bestätigt: der Messwert als Control des Systems im Journal, feste Stufen), N37.4 (beantwortet: auslassen nach Angabe der Island, auch in `:exact`; Qualität nur über ein `Budget`; Vorrang Klang, Raster, Bild), N37.6 (Budget für Speicher: GPU nach E18 Regel 10, dazu ein Budget des Hosts für die Werte der Sprache); `../kern.md` 3 Nummer 6 (neben der Rekursionstiefe ist die Größe eines Werts eine Grenze; an der Zeit scheitert nichts). Offen sind die Schritte 3 bis 5 von NE.

NE Schritt 3 ist am 02.12.2026 entschieden (`../ne-abschluss.md`, Abschnitt 7; zusammengefasst in `../nd-abschluss.md`, Nachträge). Das berührt: E7 und `../kern.md` 4.1 Nummer 6 (bestätigt und ausdrücklich: ob Zustand läuft, hängt nie am Gebrauch oder am Hinsehen; was keinen Zustand hat und von keiner Senke, Wirkung oder Zelle aus erreicht wird, wird nur für einen Blick gerechnet); E10 (unverändert; `readback` ist zugleich das Ausleiten eines GPU-Werts, weil es Zustand ist und mit seinem Kontext läuft; `(readback n)` in `02` braucht einen Startwert); E9 Regel 10 (eine Kette auf der Seite wird für ihre Vorschau in voller Größe gerechnet); L5 (Anzeige von GPU-Werten: `hud` mit `readback` ist Ausleiten und liegt in jedem Modus vor); N1 (neunte Invariante: Hinsehen ändert nichts). Offen sind die Schritte 4 und 5 von NE.

NE Schritt 4, erster Teil, ist am 03.12.2026 entschieden (`../ne-abschluss.md`, Abschnitt 8.1; zusammengefasst in `../nd-abschluss.md`, Nachträge). Das berührt: N1 (zehnte Invariante "Noch einmal gleich"; Invariante 4 gilt für alles, was neben dem laufenden Programm rechnet); N18 (neuer Grund "festgehalten"); N13 (ein nativer Operator ohne Snapshot liefert beim Wiederholen, was er damals geliefert hat, soweit es festgehalten ist); E19 Regel 3 (der Fork auf geteilten Werten trägt auch den Debugger und die Vorschau beim Anhalten); E13 (im Sample-Takt ist die Einheit des Festhaltens der Block); E11 ("`append` füllt den niedrigsten freien Platz zuerst" ist Voraussetzung dafür, dass ein Pool auf der GPU sich gleich wiederholt). Durchgespielt an `01`, `02`, `14`, `18`, `19`, `20a`, `23`, `26` und `38`. Offen sind 8.2 und Schritt 5 von NE.

NE Schritt 4, zweiter Teil, ist am 03.12.2026 entschieden (`../ne-abschluss.md`, Abschnitt 8.2; zusammengefasst in `../nd-abschluss.md`, Nachträge). NE Schritt 4 ist damit abgeschlossen. Das berührt: E13 und E15 (die Zustellung steht auch für nicht exakte Islands im Journal, als Nummer des sendenden Ticks); E10 (ein angekommener `readback` steht im Journal, mit Wert, wenn er leicht ist); E19 Regel 3 und B1 Regel 5 (Probelauf: auf der CPU, für die berührten Islands, samt festgehaltenen Ticks; lehnt bei neuem Fehler oder Hänger ab; fragt bei zu langer Zeit nach); N24 Punkt 7 (entschieden: CPU-Probelauf in Phase 3); N23 (neue Wörter Trockenlauf, Aufzeichnung, Drehbuch; "Durchlauf" und "Plan" bleiben, was sie waren); W8 (aus einer Aufzeichnung zählen Bedienung und Geräte, nicht Struktur und Werte). Durchgespielt an `01`, `02`, `16`, `19`, `20a`, `20b`, `23`, `26` und `38`. Offen ist Schritt 5 von NE.

NE Schritt 5 ist am 03.12.2026 entschieden (`../ne-abschluss.md`, Abschnitt 9; zusammengefasst in `../nd-abschluss.md`, Nachträge). Das berührt: N19.8 (beantwortet: `(port system errors)` liefert Öffnen, Ruhen und Schließen einer Meldung, frühestens einen Tick später; am Pult steht ohne Zutun des Programms, was offen ist, die Schleife in `19` entfällt); N19.5 (ohne eigene Entscheidung: Ein `Result` ist ein Wert; sichtbar macht ihn das Programm mit `emit` oder eine `defhealth`-Regel; ob die Runtime `Err` je Ausdruck zählt, geht an NM); die Vormerkungen "eine Ursache, eine Meldung" und "wird gemeldet" aus NE Schritt 2 (Stufe und Ort stehen jetzt fest; ein gefangener Fehler ist eine Warnung); N17 ("neu" beim Rückfall ist eine Ursache, die es unter der alten Fassung nicht gab); N18 (von selbst festgehalten wird, wenn eine Meldung öffnet; je Ursache bleiben der erste und der letzte festgehaltene Tick); N23 ("Bericht" gilt für jeden Vorgang; "Diagnose" bleibt dem Text, zur Laufzeit heißt es Meldung). Durchgespielt an `01`, `02`, `03`, `14`, `16`, `18`, `19` und `21`. **Damit ist NE abgeschlossen** (`../ne-abschluss.md`, Abschnitt 10, mit den Antworten auf N19.1 bis N19.8, N21.4, N31.8, N37.3, N40.4 und X3).

NF Schritt 1 ist am 03.12.2026 entschieden (`../nf-abschluss.md`, Abschnitt 3). Das berührt: N24.1 (abgelehnt: kein zweiter Typ `Op`; Zustand je Element schreibt das Programm mit `for-each … :key`, `kern.md` 1.1 bleibt wörtlich); N24.2 (Funktionen als Ergebnis ja, in Records nur in Deklarationen); N24.4 und K7 (bestätigt: eingefangene Werte sind Eingänge wie Argumente); K8 (bestätigt und verallgemeinert: Der Code steht an jedem Aufruf fest); N24.5 (der bloße Name eines reinen Operators ist ein Funktionswert; `partial` an NM); D4 und P.21 (`Test … :run` ist ein Körper, kein `fn`); E2 und E5 (bleiben wörtlich); E7, E8 und E14 (dazu: Eine Funktion liest, was am Kontext hängt, an dem Ort, an dem sie steht; für `tick-dt` und `tick-rate` ist das neu); W3 (Vorgaben an NF beantwortet); W8 (ein `fn` ist Struktur). `25` ist, wie es dasteht, nicht mehr erlaubt (N25.2: Material mit eigenem Code geht an NJ). Nebenbefund zu E2: Eine Kette variabler Länge mit Zustand je Stufe lässt sich nicht schreiben; vorgemerkt in `../kern.md` 10.3. Geprüft an allen 93 `fn` des Korpus. Offen sind die Schritte 2 und 3 von NF.

NF Schritt 2 ist am 03.12.2026 entschieden (`../nf-abschluss.md`, Abschnitt 4). Das berührt: K9 (beantwortet: Ein Operator, der `now`, `tick-dt` oder ein Control liest, ist rein); K10 (beantwortet: Lesen ist in jedem Operator erlaubt und wird abgeleitet); K12 (bestätigt für Operatoren; ob der Kopf einer Island vollständig sein muss, bleibt bei NG); G7 und P.10 (beantwortet: sichtbar in Registry, `explain`, Graph und `check`, nicht an der Signatur); P.9 (bestätigt; "nicht rein" ist `kick` wegen seines Zustands, nicht wegen des Lesens); W3 (der Satz zum Lesen ist bestimmt; Regel 5 geändert: Methoden von Interfaces sind umgebungsfrei, also rein und ohne Lesen); E2 (bleibt wörtlich); E14 (der Fehler für Events in einem `every-when`-Körper gilt durch Operatoren hindurch und für Funktionen von außen); E15 (der Hinweis im Sample-Takt gilt durch Operatoren hindurch; `:read :interpolated` zählt als Zustand); E17 Regel 8 und N11 (`Migrate` und `:else` an Feld und `Stored` sind umgebungsfrei); W5 Regel 2 (genauer: wo der Host außerhalb eines Ticks auswertet, umgebungsfrei); W8 (die Vorgabe "strukturell" ist beantwortet; `:const` geht an Schritt 3); N23.5 und N23.6 (bestätigt; Schreibweise an NJ); N31.9 (Voraussetzung geklärt: `grow` muss umgebungsfrei sein; `31` rechnet mit `random`, das nach E8 am Tick hängt, und ist dort falsch); die Capabilities von v0.2 (ersetzt durch die Liste der abgeleiteten Eigenschaften, `../kern.md` 9.4). Nebenbefund zu E8: `random` steht im Korpus zweimal, und keine der beiden Verwendungen braucht einen Wert je Tick; E8 bleibt, der Name für Zufall nur aus einem Seed geht an NM. Geprüft an 13 Programmen, den Änderungsaufgaben A2 und A4 und 20 gedachten Abläufen. Offen ist Schritt 3 von NF.

NF Schritt 3, erster Teil, ist am 03.12.2026 entschieden (`../nf-abschluss.md`, Abschnitt 5). Das berührt: N25.1 (beantwortet: Die Liste steht; dass `render` nur einmal hochlädt, braucht die Auskunft "unverändert" an den nativen Operator, NJ); N31.9 (beantwortet: Der Baum entsteht nur neu, wenn sich ein Eingang ändert; das ist zugesagt); N36.5 (beantwortet für `gruss`; in Funktionen, die nativer Code aufruft, bleibt nichts stehen, der Satz je Karte gehört in ein `for-each … :key`); P.11 (Gemeinsames vor dem `xfade` wird nur gerechnet, wenn eine laufende Szene es braucht); N37.6 (eine inaktive Szene hält auch ihre stehenden Raster; sie zählen ins Budget); E12 (verallgemeinert: Jede Sammlung und jedes Bild wird nur bei anderem Wert neu hochgeladen); E10 und `../kern.md` 4.1 Nummer 6 (genauer: Es zählt der Bedarf in diesem Tick; P15 aus NE ist beantwortet); E14 (`every-when` bleibt die Form für "nur dann"); E3 (was steht, lebt wie eine Zelle so lange wie sein Kontext); E19 (der Plan nennt, was neu gerechnet wird); W8 (`:const` entfällt); W05 (gilt nicht, wenn im Körper etwas je Element stehen bleibt); N1 (elfte Invariante "Gehalten gleich"). Geprüft an sechs Programmen und fünfzehn gedachten Abläufen. Offen ist der zweite Teil von Schritt 3 (Rechnen neben dem Tick, X14).

ND ist am 01.12.2026 abgeschlossen (`../nd-abschluss.md`, Abschnitt 3). E16 bis E19, B1 und B2 sind damit nicht mehr vorläufig; sie gelten in der Fassung von `../nd-abschluss.md`, und ihre Wörter folgen dort N23 (etwa Bewährungszeit, Swap zurücknehmen, Replay, Fork, Stand von T). Die Texte unten sind der Stand davor.

## E16 (vorläufig): Was beim Hot-Swap erhalten bleibt (ND-1)

Abschluss am 01.12.2026: Die Regeln 2, 3, 7 und der letzte Satz von Regel 4 sind durch `../nd-abschluss.md`, Block 1, ersetzt (Zuordnung in sechs Schritten, `:keep` statt `:id`, `Moved` und `Keep` als Deklarationen). Regel 5 (Ablage) geht in den Ständen auf (Block 3, N18). Der Text hier ist der Stand davor.

Stand: angenommen "erst mal". Wird mit ND-2, Ressourcen und ND-3 zusammen noch einmal geprüft.

1. **Getauscht werden nur Zellen und Host-Zustand.** Zellen sind `prev` und was dieselbe Sache in anderer Gestalt ist: gehaltener Wert von `every-when`, Instanzmenge von `for-each`, Bit von `entered?`, Zustand nativer Operatoren. Host-Zustand sind Controls, `Stored`, Ports. Alles andere wird neu berechnet.
2. **Eine Zelle hängt an Weg plus Name.** Weg = Instanzen von der Island bis zum Körper (Bindungsname + Operator, sonst Bindung + Operator + Nummer, Element-Schlüssel). Ist der Name im Körper eindeutig, zählt nur er; ein `if` oder `match` um die Stelle ändert nichts. Kommt er in mehreren Zweigen vor, zählt der Zweig mit.
3. **Zuordnung in fester Reihenfolge:** (a) Hinweise, (b) gleiche Stelle, (c) Inhalts-Hash nur für Flüchtiges, nur im selben Körper, nur wenn auf beiden Seiten eindeutig, (d) sonst neu mit Startwert. Passt die Stelle, aber der Typ nicht, entscheidet ND-2.
4. **Bestand** sind Zellen in `:exact`-Islands, Zellen mit `:id` und Controls. Bestand wird nie still verworfen und nie geraten: nicht zuordenbar heißt Swap abgelehnt, der Plan schlägt vor. Löschen nur ausdrücklich (Bestätigung im Plan oder Angabe am Swap). Ändert sich die Anzahl gleicher Operatoren ohne Namen in einer Bindung, wird Bestand abgelehnt und ein Name verlangt.
5. **Flüchtiges** beginnt neu; der alte Wert geht in die Ablage und kommt zurück, wenn die Stelle mit passendem Typ wieder auftaucht. Die Ablage hält nur Flüchtiges und darf deshalb auch nach Speicher geräumt werden (gelockert durch E18; die frühere Forderung nach Determinismus war zu streng). Bestand, der mit Bestätigung gelöscht wurde, liegt nicht in der Ablage, sondern im Speicher für das Rückgängigmachen (ND-3) und kehrt nie von selbst zurück. Rückkehr aus der Ablage ist eine Pause nach E14 (`tick-dt` durch `:max-dt` begrenzt).
6. **`entered?` ist eine Zelle.** Zugeordneter Kontext: kein Eintritt. Neuer Kontext: Eintritt. Aus der Ablage zurück: Eintritt, wie ein Zweig, der inaktiv war. Ersetzt die frühere Formulierung "ein Swap erzeugt nie einen Eintritt" und ergänzt E7 Regel 5. Der Plan nennt die Eintritte, die ein Swap auslöst.
7. **Ein geänderter `every-when`-Körper läuft im ersten Tick nach dem Swap einmal.** Geändert heißt: Inhalts-Hash des Körpers samt der aufgerufenen Definitionen. (Strittigster Punkt, bei der Gesamtprüfung noch einmal ansehen.)
8. **Die Prozess-Position ist eine Zelle.** Sie ist sicher, wenn alle Schritte vor dem laufenden unverändert sind, oder wenn der laufende Schritt unverändert und sein Inhalt eindeutig ist, oder wenn der Schritt einen Namen trägt (`:step name`). Sonst: Flüchtiges beginnt von vorn, Bestand wird abgelehnt. Durchlaufene Schritte laufen nicht erneut.
9. **Zur Laufzeit feste Plätze.** Hashes nur bei Swap, Snapshot und Ablage. Der Baumvergleich ist ein eigener Baustein, schlägt vor und berichtet, entscheidet aber nie über Zustand.

**Hinweise** kommen auf zwei Wegen: im Quelltext (`:id`, `:was`) und am Swap selbst (was Editor oder LLM beim Umbenennen wissen, `(Moved alt neu)`); letztere stehen im Journal. Ein `:was`, das auf nichts mehr zeigt, meldet der Compiler als entfernbar.

**Snapshots** benutzen dieselbe Zuordnung (Wiederaufnahme, Nachzügler mit älterem Stand). Ein Snapshot trägt pro Zelle Stelle, Typ-Hash und Definitions-Hash. Events, die beim Swap unterwegs sind, sind Werte und folgen ND-2.

**Grenzen:** Operator herausziehen oder einsetzen ändert den Weg (Flüchtiges beginnt neu, außer das Werkzeug liefert den Hinweis). Islands teilen oder umbenennen braucht Hinweise. Abhängigkeit zu NF: jede Instanz mit Zustand braucht einen festen Weg; Zustand in mehrfach aufgerufenen Delegates und Rekursion würden das brechen.

**Geprüft und verworfen:** "Swap erzeugt nie einen Eintritt" (neue Szene träte nie ein); Inhalts-Hash für Bestand (zwei gleiche Zähler erben falsch); "Nachbarn gleich" als Regel für Prozess-Schritte (geraten).

## E17 (vorläufig): Wenn sich die Gestalt eines Werts ändert (ND-2)

Abschluss am 01.12.2026: ergänzt durch `../nd-abschluss.md`, Block 2 (Enum-Fälle mit `:else` und `:was`, `Migrate` über die Stelle, `:else` statt `:empty`, zwei Wege für alte Daten) und Abschnitt 1 (Pool-Domäne nach W7). Regel 7 zum entfernten Fall ist durch Block 3 ersetzt (N15); die Regeln 10 (Kapazität schrumpft) und 12 (Events unterwegs) werden dort für exakten Zustand zu Bedingungen bei T.

Stand: angenommen als vorläufig. Wird mit E16, Ressourcen und ND-3 zusammen noch einmal geprüft.

1. **Beim Swap werden lebende Werte umgerechnet** (Zellen, Events unterwegs). **Gespeichertes** (Snapshots, `Stored`, Ablage) behält seinen Typ-Hash und wird erst beim Lesen umgerechnet.
2. **Abgleich direkt zwischen gespeicherter und heutiger Gestalt, über Feldnamen** (wie Avro: Gestalt des Schreibers gegen Gestalt des Lesers). Kein Protokoll der Swaps. Gespeicherte Werte beschreiben sich selbst; die Gestalt steht einmal pro Datei.
3. **Records:**

| Änderung | Flüchtig | Bestand |
| --- | --- | --- |
| Felder umsortiert | folgenlos | folgenlos |
| Record umbenannt | folgenlos | folgenlos |
| Feld neu, Wert vorhanden (siehe 4) | bekommt den Wert | bekommt den Wert |
| Feld neu, kein Wert | Zelle beginnt neu | abgelehnt |
| Feld entfernt | fällt weg | nur mit Bestätigung |
| Feld umbenannt | altes weg, neues nach 4 | nur mit `:was` |
| Feldtyp geändert | Zelle beginnt neu | nur mit `Migrate` |

4. **Ein fehlendes Feld** kommt zuerst aus `:else` am Feld (`(width Float :else 1.0)`), sonst aus dem Startwert der Zelle oder aus `:init` des Pools für den jeweiligen Platz. Listen brauchen `:else`. **Der Konstruktor bleibt vollständig:** `:else` ist kein Wert für vergessene Felder, sondern derselbe Begriff wie bei `(Stored x :else w)`.
5. **`:was` am Feld** nimmt mehrere Namen (`:was [breite width]`). Ein Name, der unter `:was` steht, ist für andere Felder desselben Typs gesperrt (Fehler beim Übersetzen, wie `reserved` in Protobuf). Wiederverwenden nur mit neuer `:version` und `Migrate`. An Feldern gespeicherter Typen bleibt `:was` stehen, solange alte Dateien lesbar sein sollen; entfernbar meldet der Compiler es nur bei Typen, die nirgends gespeichert werden.
6. **Typ-Hash** geht über Feldnamen, Feldtypen und `:version`. Nicht über Reihenfolge, Record-Namen oder `:else`. `(defrecord Stroke :version 2 […])` für geänderte Bedeutung bei gleicher Gestalt.
7. **Enums:** neuer Fall folgenlos; umbenannter Fall `:was`; entfernter Fall bei Bestand immer `Migrate` (statisch entschieden), bei Flüchtigem bleibt die Zelle, solange kein Wert im entfernten Fall steht. Payloads ohne Feldnamen nach Position und Typ.
8. **`Migrate`** für alles andere: `(Migrate Stroke :from #a1b2 (fn [alt] …))`, auch mit Zellennamen statt Typ (bekommt den ganzen alten Wert, etwa für `for-each … :index`). Rein, nur eingebaute Funktionen. **Eingefroren:** nennt alte und damalige neue Gestalt; der Plan erzeugt das Gerüst. Höchstens eines pro Hash. `Migrate` zwischen gleichen Gestalten ohne neue `:version` ist ein Fehler. Weg eines alten Werts: `Migrate` für seinen Hash anwenden, wiederholen bis keines passt, Rest über Namen, sonst Fehler.
9. **Was verliert, braucht bei Bestand eine Bestätigung** (entferntes Feld, kleinerer Pool, kleineres Raster, engeres Format). Die Bestätigung ist eine Angabe am Swap und steht im Journal. Beim Lesen von Platte braucht es keine; die alte Datei bleibt als Kopie liegen (eine pro Gestalt, nie von selbst gelöscht).
10. **Raster und Pools:** Größe eines Rasters wird umgerechnet (`Color` und Daten linear, `Int` und `Bool` nächster Nachbar; `:resize` an der Zelle ändert das, auch auf Neubeginn). Gilt auch ohne Swap bei geänderter Bezugsgröße (Ergänzung zu E9). Format per Pass. Pool-Feld per GPU-Pass, sonst über CPU. Kapazität wächst: Plätze bleiben (Ergänzung zu E11); schrumpft: Bestätigung bei Bestand.
11. **`Stored`:** `:else` gilt nur bei "nicht vorhanden". Vorhanden, aber nicht lesbar ist ein Fehler beim Start und wird nie überschrieben. Umbenannter `Stored`-Name braucht `:was`; der Compiler meldet, wenn ein `Stored`-Name verschwindet und ein neuer mit gleichem Typ auftaucht. Der Compiler weiß, welche Typen gespeichert werden, und warnt, wenn ein Hinweis nur am Swap dort nicht reicht.
12. **Events unterwegs,** die sich nicht umrechnen lassen: Empfänger `:exact` heißt Swap abgelehnt, sonst fallen sie weg und stehen im Bericht.

**Vorgaben an spätere Gruppen:** Dynamische Auflösung unter Last (Programm 37) darf keine Zellen anfassen, nur Passes ohne Zustand, weil wiederholtes Umrechnen unscharf macht. "Ausführung gestreckt" gehört nach ND-3 (teure Migration wie ein Nachzügler: Snapshot umrechnen, Journal nachspielen, umschalten).

**Grenzen:** Feld auskommentieren und wieder einschalten verliert dessen Daten in der laufenden Sitzung (Ablage arbeitet pro Zelle). Wer die Bedeutung eines Felds ändert und `:version` vergisst, bekommt falsche Werte ohne Meldung. Zwei vertauschte Payloads gleichen Typs erkennt niemand.

**Geprüft und verworfen:** Migrationsprotokoll mit der Invariante "als hätte der Wert alle Swaps miterlebt" (vererbt jeden Umweg an alte Dateien); `:default` als Wert im Konstruktor (füllt vergessene Felder still); Erkennung umbenannter Records (unnötig, Zelle hängt an der Stelle); `:else` bei nicht lesbarer Datei (würde gespeicherte Bilder überschreiben).

## E18 (vorläufig): Ressourcen beim Hot-Swap (ND-R)

Abschluss am 01.12.2026: ergänzt durch `../nd-abschluss.md`, Block 2 (`:preload`, WASM und WGSL tauschbar, native Operatoren in der Abzweigung, Regel 3 verweist auf `:fallback` der Ausgangsstufe) und Abschnitt 1 (Regeln 1, 2, 8, 9 nach W5 und W8). Block 3 ergänzt Regel 10 (Stände, N18) und hält den Vorrat der letzten bewährten Fassung bis zum Ende des Beobachtungsfensters (N17).

Stand: angenommen als vorläufig. Wird mit E16, E17 und ND-3 zusammen noch einmal geprüft.

1. **Vier Arten, vier Schlüssel.**

| Art | Beispiele | Schlüssel | Beim Swap |
| --- | --- | --- | --- |
| Unveränderlich | Shader, Pipelines, Geometrie, Dateien, gesetzter Text | Herleitung (Definition + Eingaben), bei Shader-Code und Dateien der Inhalt | bleibt im Vorrat des Hosts |
| Arbeitsspeicher | Zwischentexturen, Instanz-Buffer eines `draw`, `readback`-Buffer | Größe und Format | lebt bis zum letzten Leser, dann zurück in den Vorrat; was unterwegs ist, bleibt |
| Gerät, Verbindung | Kamera, Audio, MIDI, NDI, TCP, Fenster, Ausgänge | Name der Deklaration | bleibt offen, Felder werden verglichen |
| Nativer Operator | Decoder, Löser, `history` | Stelle nach E16 | wie eine Zelle, plus "übernehmen" |

   Herleitung statt Inhalt, weil das Hashen eines großen Werts mehr kostet als das Hochladen; persistente Werte (E8) machen den Vergleich billig (gleicher Zeiger). Was sich jeden Tick ändert, wird in Arbeitsspeicher geschrieben und nie adressiert. Der Vorrat gilt pro GPU-Gerät; übersetzte Shader liegen zusätzlich auf der Platte.
2. **Geräte gehören dem Host** (auf oberster Ebene deklariert, Islands lesen über Ports) und sind offen, solange sie deklariert und irgendwo im Programm benutzt sind, auch in einem inaktiven Zweig. Felder werden einzeln verglichen; das Gerät meldet pro Feld "im Betrieb änderbar" oder "Neuöffnen". Umbenannte Deklaration mit gleichem Inhalt behält ihr Gerät, wenn eindeutig. Dasselbe Gerät unter zwei Deklarationen mit gleichen Feldern ist ein Fehler beim Übersetzen.
3. **Ein Neuöffnen sieht für das Programm aus wie Ausfall und Wiederkehr** (ein Mechanismus, Regel dafür aus NE). An Ausgängen und Audio ist es eine Unterbrechung und braucht eine Bestätigung am Swap. Ausgang: neues Fenster entsteht über dem alten, bevor das alte schließt (randlose Fenster statt exklusivem Vollbild). Audio: um die Lücke wird ausgeblendet.
4. **Ein fehlendes Gerät blockiert keinen Swap.** Es ist ein Ausfall (Programm 38, NE); der Bericht nennt es.
5. **Geräteänderungen können scheitern, der Swap gilt trotzdem.** Die alte Einstellung bleibt, das Gerät meldet es. "Alles oder nichts" gilt für den Zustand, nicht für die Außenwelt.
6. **Native Operatoren:** Zustand wenn möglich als gewöhnlicher Wert (dann gelten E16 und E17 ohne Sonderweg). Für Undurchsichtiges die sechste Fähigkeit "übernehmen" (alter Zustand + neue Parameter; ist `Migrate` für nativen Zustand), sonst Neubeginn nach E16. Snapshots tragen die Version des Operators.
7. **Alles Neue entsteht vor dem Umschalten,** mit Budget pro Tick, damit die laufende Show nicht ruckt. Vorab nur die statische Menge: alle Pipelines des ganzen Programms, auch inaktiver Zweige, samt unsichtbarem Probe-Draw; Dateien mit festem Pfad nach erklärter Ladeart (Standard vorab). Dateien mit berechnetem Pfad sind immer "bei Bedarf". **Vorgabe an den Compiler:** Shader werden nie still auf Laufzeitwerte zugeschnitten (Werte als Uniforms), sonst ist die Menge der Pipelines nicht statisch.
8. **Jede Ressource hat genau einen Besitzer** (Host, Island, Actor oder Vorrat). Freigabe in umgekehrter Reihenfolge des Anlegens.
9. **Dateien:** Neuladen an der Tick-Grenze mit Inhalts-Hash im Journal; abschaltbar (an beim Entwickeln, aus bei gesperrter Show); ein fehlgeschlagenes Neuladen behält das Alte.
10. **Speicher nach eigenem Budget** aus der Venue-Datei (wgpu misst nicht verlässlich); die Ablage zählt dazu. Reicht es während des Swap nicht: erst Ablage räumen, dann unbenutzten Vorrat, sonst Swap ablehnen. Der Plan rechnet die Summe der vorab geladenen Dateien aus.
11. **Wiederverwendung ändert nie ein Ergebnis.** Jede Textur ist ganz beschrieben (generate, Kopie + draw, oder gelöscht + draw).

**Vorgaben an spätere Gruppen:** NE: Mechanismus "Ausfall und Wiederkehr"; wie eine noch ladende Datei im Programm aussieht; ob Bestand auf der GPU (Leinwand mit `:id`) gegen Geräteverlust regelmäßig gesichert wird. Show-Gruppe: Vorbereiten einer Szene vor ihrem Cue. ND-3: gesperrte Show; Speicher fürs Rückgängigmachen; Wiedergabe braucht die Datei von damals (Hash im Journal reicht nur, solange sie existiert).

**Geprüft und verworfen:** Inhalt als Schlüssel für berechnete Werte; "Arbeitsspeicher trägt zwischen Ticks keinen Inhalt" (Ports, `readback`); Geräte im Besitz einer Island; Erzeugen bei erster Benutzung (ruckt beim Szenenwechsel); deterministische Ablage zusammen mit Räumen nach Speicher.

## E19 (vorläufig): Der Ablauf eines Swap (ND-3)

Abschluss am 01.12.2026: ergänzt und in Teilen ersetzt durch `../nd-abschluss.md`, Block 3. Ersetzt sind Regel 5 für den Cluster (Frist nach Modus, N21), Regel 9 (zwei Befehle statt drei Wege; von selbst ersetzt wird nur exakter Zustand durch Wiedergabe und flüchtiger durch den Stand von T; `Stored` spult mit; N16, N19) und die Ausführung von Regel 10 (N17). Ergänzt sind Bedingungen bei T (N15), Stände (N18), Wirkungen (N19), wer bestätigt (N20), Fassungen und Angaben am Swap (N21b, N21c). Regel 16 ist durch W9 ersetzt. Der Text hier ist der Stand davor.

Stand: angenommen als vorläufig. Gesamtprüfung von E16 bis E19 steht aus.

**Begriffe:** Der **Plan** ist statisch, entsteht immer und ist der Bericht (in E16 bis E18 hieß er zuerst "Probelauf"). Der **Probelauf** ist echte Ausführung auf einer Abzweigung des Zustands und wahlweise.

1. **Fünf Schritte:** Prüfen mit Plan (übersetzen, zuordnen nach E16, Umrechnungen nach E17 planen), Vorbereiten (E18, im Hintergrund), Probelauf (wahlweise), Umschalten bei T, Beobachten. Bis zum Umschalten läuft das alte Programm ungestört; eine Ablehnung ändert nichts.
2. **Der Plan ist ein Wert:** Zuordnungen, Neubeginne, Eintritte, Verluste, Neuöffnungen, Speicher, geschätzte Dauer, was einen Neustart braucht. Editor, Agent und Tests lesen dieselben Daten.
3. **Der Probelauf** rechnet einige Ticks auf einer Abzweigung (CPU billig durch persistente Werte, GPU eine Generation Texturen zusätzlich), ohne Wirkung nach außen (`send` an Geräte, `Save`, Ausgänge). Findet Laufzeitfehler; Zeitmessung unter geteilter Last nur als Schätzung. Beim Entwickeln aus, bei gesperrter Show an. Tests (`tests/…`) können auf derselben Abzweigung als Schranke laufen.
4. **Ein Swap ist immer eine Fassung des ganzen Projekts** und nennt die Fassung, auf der er aufbaut. Stimmt sie nicht mit der laufenden überein, wird er abgelehnt (Zusammenführen über den Baumvergleich). Jeder Swap trägt seine Herkunft (Editor, Agent, Pult).
5. **Umschalten zur Show-Zeit T.** Jede geänderte Island wechselt an ihrem ersten Tick ab T, Audio an einer Blockgrenze. "Unverändert" heißt samt allem, wovon die Island abhängt (Bibliotheks-Operatoren, Port-Deklarationen, Takte der Sender); unveränderte Islands werden nicht berührt. Cluster: T wird angesagt; ist ein Knoten nach einer Frist nicht bereit, wird abgelehnt und der Knoten genannt. Fällt ein Knoten zwischen "bereit" und T aus, kommt er als Nachzügler mit dem neuen Programm zurück.
6. **Umgerechnet wird genau bei T.** Vorbereitet über geteilte Struktur: der Stand von T0 wird im Hintergrund umgerechnet, das Ergebnis pro Knoten gemerkt, bei T bleiben nur die seitdem neuen Knoten. Ein `Migrate` über eine ganze Zelle blockiert einen Tick; der Plan nennt die Dauer.
7. **Ein neuer Swap verdrängt einen wartenden,** solange T nicht angesagt ist. Vorbereitetes bleibt im Vorrat.
8. **Bei jedem Swap entsteht ein Snapshot der `:exact`-Islands.** Der Swap steht im Journal, bevor umgeschaltet wird.
9. **Drei Wege zurück:**

| Vorgang | Was er tut | Grenze |
| --- | --- | --- |
| Code zurück | gewöhnlicher Swap auf die alte Fassung, Zustand läuft weiter | holt nichts Verlorenes zurück |
| Zustand von T | für Flüchtiges: alter Code mit dem aufbewahrten Zustand, als Pause nach E14 | nur im Beobachtungsfenster |
| Zurückspulen | für alle `:exact`-Islands gemeinsam: Snapshot vor T, Journal ohne den Swap | braucht den Snapshot, kostet Rechenzeit |

   Wirkungen nach außen holt keiner zurück. `Save` wird beim Zurückspulen erneut ausgeführt; die Datei in neuer Gestalt bleibt als Kopie (E17).
10. **Rückfall:** Fällt eine Island im Beobachtungsfenster aus, kehrt der Host von selbst zurück. Rückfallpunkt ist die letzte bewährte Fassung (die letzte, die ihr Fenster überstanden hat); alle Swaps danach teilen sich diesen Punkt. Fenster wenige Sekunden, einstellbar.
11. **Absturz des Hosts:** Der Schutz gegen Absturzschleifen (E6) geht auf die letzte bewährte Fassung zurück, nicht nur auf `--fresh`.
12. **Das Journal** trägt Swaps (Fassung als Hash, Hinweise, Bestätigungen, T, Herkunft), Rückfälle und die Version der Engine. Quelltexte liegen nach Hash daneben. Exakte Wiedergabe ist nur mit derselben Engine-Version zugesagt.
13. **Dateien in Aufzeichnungen:** kleine nach Hash kopiert, große verwiesen; fehlt eine oder hat sie sich geändert, klare Meldung.
14. **Was sich nicht tauschen lässt** (native Operatoren in Rust, Engine-Update, anderes GPU-Gerät, Aufstellung des Clusters) braucht einen Neustart über `:resume`; der Plan sagt das.
15. **Gesperrte Show:** Schalter am Host. Probelauf und Tests an, Swap nur mit Freigabe (nach Herkunft), kein Neuladen von Dateien.
16. **Ausgänge blenden über:** Das alte Programm rechnet einen Block (Audio, immer) oder ein Bild (wahlweise) über T hinaus, der Ausgang blendet.

**Ein Mechanismus:** Start, Wiederaufnahme, Nachzügler, Swap und Zurückspulen sind dasselbe. Die Welt der `:exact`-Islands ist eine Funktion aus Snapshot, Eingaben und der Folge der Programmfassungen.

**Geprüft und verworfen:** teure Umrechnung per Snapshot von T0 und Nachspielen mit dem neuen Programm (verschiebt den Swap rückwirkend, Islands passen nicht mehr zusammen); Rückfall oder Rückgängig pro Island (ebenso); Probelauf als Pflichtschritt (Verzögerung, Last neben der Show).

**Offen für die Gesamtprüfung:** deterministische Mathematik (`sin`, `exp`) zwischen verschiedenen Rechnern als Teil der Zusage von `:exact`.

## ND: Nachträge aus der Prüfung am Korpus (01.12.2026)

Geprüft gegen 18 Programme, das Projektgerüst und die Änderungsaufgaben. Die Befunde B1 bis B10 werden einzeln entschieden und beim Abschluss von ND in E16 bis E20 eingearbeitet. Übersicht und Stand: `stand.md`.

### B1 (angenommen): Klassen von Zustand

Ergänzt am 01.12.2026 durch `../nd-abschluss.md`, Block 3: N20 (wer bestätigt, nach Rechten und Modus; Zurückspulen und Rückfall), N15 (möglicher Verlust unter Bedingungen), N16 (von selbst ersetzt wird nur exakter Zustand durch Wiedergabe und flüchtiger durch den Stand von T; fester und geschützter läuft weiter).

**Anlass.** In `32` kann ein neu beginnendes `rising` ein `Go` an die Show schicken. In `16` fällt der Automat `betrieb` bei einer Umbenennung ohne Hinweis still auf `(Aus)`. E16 fragte nur nach der Island und nicht danach, was Zustand ist.

1. **Die Klasse folgt dem Typ der Zelle.** CPU-Werte (Zahlen, Records, Enums, Listen) sind **fest**. GPU-Werte (`Texture`, `GpuValue`, Pool ohne `:domain :cpu`; Wortlaut nach W7) sind **flüchtig**. GPU-Zustand ist fest, wenn sein Wert über `readback` in eine CPU-Zelle, ein Ereignis oder ein `Save` fließen kann (ein Zähler im HUD zählt nicht, weil er nur ins Bild geht). `:keep name` (bisher `:id`, siehe B7) macht **geschützt**. Zellen in `:exact`-Islands und Controls sind **exakt**.
2. **Jeder Verlust von nicht flüchtigem Zustand braucht eine Bestätigung am Swap** und steht damit im Journal. Verlust heißt: gelöscht, nicht zuordenbar, Neubeginn wegen eines Typs, der sich nicht umrechnen lässt, oder verlustbehaftete Umrechnung nach E17. Als Zustand zählen auch die Position eines Prozesses, das Bit von `entered?`, die Instanzen eines `for-each`, der gehaltene Wert von `every-when` und nativer Zustand. Es zählt die Klasse in der alten Fassung.
3. **Wer bestätigen darf** (Voreinstellung des Hosts, einstellbar):

| Klasse | Wer | Verlust bestätigt | Kehrt von selbst aus den Ständen zurück | Zurückspulbar |
| --- | --- | --- | --- | --- |
| exakt | Zellen in `:exact`-Islands, Controls | ein Mensch | nein | ja |
| geschützt | `:keep` | ein Mensch | nein | nein |
| fest | CPU ohne Angabe; GPU mit Weg in die Logik | Mensch, Agent oder der Editor von selbst | ja | nein |
| flüchtig | übrige GPU | niemand | ja | nein |

   Der Editor bestätigt von selbst nur ohne Kandidat. Ein Kandidat ist jede neue, nicht zugeordnete Zelle mit verträglichem Typ und jede neue Instanz desselben Operators, irgendwo im Programm. Bei gesperrter Show bestätigt er nichts von selbst. Bestätigungen lassen sich im Voraus mitgeben (Einspielen auf eine Installation); fehlt eine beim Start, läuft die letzte bewährte Fassung.
4. **Kanten-Operatoren feuern nie bei ihrer Entstehung.** `rising`, `falling`, `changed?`, `became?`, `added` und `removed` vergleichen beim ersten Mal mit dem aktuellen Wert. Wer die Entstehung als Kante will, schreibt `(entered?)` dazu. Für von Hand geschriebene Kanten mit festem Startwert gibt es einen Lint.
5. **Der Probelauf vergleicht Wirkungen:** was alter und neuer Code in den Probe-Ticks senden und speichern. Unterschiede stehen im Bericht. Das fängt auch neuen Code, der selbst falsch sendet.

**Folgen für E16 und E17 (beim Abschluss einzuarbeiten).** "Bestand" ist alles nicht Flüchtige. Die Regel für namenlose Instanzen (E16 Regel 4) gilt damit auch für festen Zustand. Fester Zustand kehrt wie Flüchtiges von selbst zurück, geschützter und exakter nicht (E16 Regel 5). Die Position eines Prozesses ist fest; "Flüchtiges beginnt von vorn" in E16 Regel 8 entfällt dort. Der Inhalts-Hash "nur für Flüchtiges" (E16 Regel 3c) betrifft nur noch GPU-Zellen, siehe B5. In E17 gilt die Spalte "Bestand" für alles nicht Flüchtige, mit der Bestätigung als Ausweg; die Spalte "Flüchtig" gilt nur noch für GPU ohne `:keep` und ohne Weg in die Logik.

**Bewusst nicht erfasst.** Was der neue Code selbst zurücksetzt (`reset-when` mit wahrer Bedingung, geänderter Filter vor einem `for-each` mit Schlüssel). Späte Folgen: Der Probelauf sieht nur die ersten Ticks. Selbstheilendes auf der CPU (der Wert in `smooth`) ist ebenfalls fest; stören die Rückfragen, wäre eine Angabe "darf neu beginnen" der Ausweg, einzuführen erst, wenn der Testkorpus es verlangt. Ohne Probelauf kann ein Neubeginn auf der GPU, der nur über späte Folgen wirkt, unbemerkt bleiben.

**Geprüft und verworfen.** Schützen, was etwas anderes als Bild und Ton erreicht ("wirksam") als alleinige Regel: fängt Fall 16 nicht, weil `betrieb` nur Bild und Saallicht speist. Löschen von CPU-Zustand immer von Hand bestätigen: zu viel Reibung beim Tippen. Klasse nur über Angaben des Autors: Fall 16 zeigt, dass die Angabe fehlt, wo sie gebraucht wird.

**Offen nach NL.** Ob eine CPU-Island auf dem Raster ohne Angabe exakt ist. Für ND ist das nicht mehr nötig.

### B2 (angenommen, nach Abgleich mit der Sprachspezifikation v0.2): Zustand der Show-Engine

**Anlass.** E16 nannte als Host-Zustand nur Controls, `Stored` und Ports. A5.1 (Cues rücken auf) war unbeantwortet. Cues tragen Aktionen: `:then [(Send world cmd (Clear))]` im Projekt leert die Leinwand, `:do [(Send beamer (PowerOn))]` in `13` schaltet den Projektor.

1. **Der Zustand der Show-Engine ist exakt.** Die Spezifikation legt das schon fest: `:exact` garantiert "bitgleich; Cues, Presets, Arbitration, Kurven, Striche als Daten".
2. **Zustand sind nur Schlüssel, Zeiten und festgehaltene Werte.** Alles andere wird aus den Daten berechnet: Der Beitrag eines Stacks ist der getrackte Stand am aktiven Cue, gerechnet aus den Deklarationen, wie sie jetzt sind ("Jump berechnet den getrackten Zustand exakt"). Eine Änderung an den Daten ändert deshalb sofort das Ziel, auch die an einem früheren Cue, dessen Wert bis zum aktiven durchläuft. **Der Übergang morpht** nach den Regeln der Spezifikation (`:update-fade`, Diskretes nach `:snap`); es springt nichts. Der Plan nennt jeden Control-Wert, der sich dadurch bewegt.
   - Schlüssel: aktiver und nächster Cue, Zustand einer State Machine, wartende quantisierte Auslöser.
   - Zeiten: Lauf einer Blende, wartende Folge-Aktionen, Transport einer Timeline (Start, Pause, Rate), Reihenfolge der Aktivierung (für `:ltp`). Modulatoren und Clocks tragen keinen eigenen Zustand: Ein Modulator ist eine geloopte Kurve auf einer Clock, und die Taktposition ist eine Kurve aus dem Log (berichtigt nach dem Abgleich).
   - Festgehalten: Ausgangswerte einer Blende, Park, Safe, Programmer pro Person, Live-Griffe, Undo GO, Automation.
3. **Identität über den Namen der Deklaration, sonst über den natürlichen Schlüssel.** Das ersetzt die "stabilen IDs für Cues, Presets, Keys und Zustände" der Spezifikation. Cue: das erste Argument, eine Zahl oder ein Name (`(Cue 12.5 …)`, `(Cue sturm …)`); die Reihenfolge ist die im Text. Binding: die Quelle. Key und Marker: die Zeit. Alles andere: der Name. (Spezifikation: `(cue :storm …)` mit abgeleiteter ID aus Liste und Schlüssel; Korpus: Nummern, in `13` schon mit Lücken.)
4. **Aktionen werden nur durch ein Bedien-Event scharf** (`Go`, Erreichen eines Markers). Das gilt für `:do`, `:then`, `:start`, `:stop` und Folge-Aktionen. Keine Revision und keine Wertänderung löst sie aus. Ein neues `:start` am aktiven Cue wirkt beim nächsten `Go`; der Plan sagt das. (Spezifikation: "Alle Auslösungen sind Bedien-Events im Log.")
5. **Verschiebungen werden erkannt:** unveränderter Inhalt oder eindeutiger Name unter einem anderen Schlüssel, während der alte Schlüssel anderen Inhalt hat oder fehlt. Hängt Zustand daran, braucht es `:was` oder die Bestätigung eines Menschen. Verweise im Programm auf die betroffenen Schlüssel (`(Go Licht :cue 4)` in einem Marker) nennt der Plan mit.
6. **`:was` wirkt nur in dem Swap, der es einführt.** Steht es schon in der laufenden Fassung, ist es erledigt und wird als entfernbar gemeldet. Das gilt für Zellen, Operatoren, Islands, Controls und Cues. An Feldern gespeicherter Typen bleibt es nach E17 ein dauerhafter Alias.

Die Regeln gelten auf beiden Wegen: Revision (Textänderung mit neuer Struktur) und Wertänderung (`Update`, `Store`, geänderte Werte im Text).

**Nach NK.** Was ein Playback tut, wenn sein aktiver Cue gelöscht wird; wie eine laufende Blende auf ein geändertes Ziel reagiert; Tracking-Optionen; die beiden Arten von Markern aus N29.4; mehrere Instanzen eines Prozesses.

**Geprüft und verworfen.** "Der aktive Cue folgt seiner Deklaration" als Regel (zu eng, weil Tracking auch frühere Cues wirken lässt). "`:was` gilt nur für eine Deklaration, die es vorher nicht gab" (versagt bei Ketten: `a` wird `b`, `b` wird `c`). "Wirkt sofort und springt" (Spezifikation: Werte morphen). Verschiebung nur am unveränderten Inhalt erkennen (versagt, wenn beim Umnummerieren auch geändert wird).

### Abgleich von ND mit der Sprachspezifikation v0.2 (01.12.2026)

Die Spezifikation (Claude Docs, rev 68) ist ganz gelesen. ND war bis hierher aus dem Korpus und aus E1 bis E15 entworfen, ohne sie daneben zu legen.

**Von der Spezifikation bestätigt.** Revisionswechsel in zwei Phasen am Tick N (Server übersetzt, Viewer erzeugen Pipelines und melden bereit); Kompilierfehler lassen die letzte gute Revision laufen; Vorschau in Forks mit gesperrten und aufgezeichneten Effekten; Snapshots und `:on-seek :resimulate` (exakt nachrechnen aus dem Log); alles, was auf den Zustand einer Island wirkt, ist ein Eintrag im Log; Modi und signierte Revisionen; Wartungsfenster mit Update und Rollback.

**Dort schon beantwortet, bei ND bisher als offen geführt.**
- Deterministische Mathematik: `:exact` ist "nur CPU, mit eigener deterministischer Mathematik"; dazu deterministische Maps, feste Reduktionsreihenfolge, feste SIMD-Breite, eigene libm mit fester Version, kanonische NaNs, Zeit und Zufall nur aus dem Log; CI-Vergleich der Hashes auf x86, ARM und WASM.
- Tick als Transaktion: State wird bei einem Fehler im Tick nicht committet; GPU-State ist dazu doppelt gepuffert (Ping-Pong), `:in-place` nur ausdrücklich. Das weicht von E1 Regel 3 ab ("In-place ist Optimierung") und gehört nach NE.
- NaN: `:nan-guard` (Standard an) ersetzt beim Commit NaN und Inf durch den alten Wert.
- Geräteverlust: Wiederherstellung aus Pipeline-Cache und lokalem Snapshot; Snapshots macht jeder Viewer lokal (`:snapshot {:at :sections :every t}`).
- Vorbereiten vor einem Cue: Warm-up für den nächsten Cue jedes Stacks, Zustand `:cold → :loading → :warm → :live`.
- Noch ladende Ressource: Status Pending mit Platzhalter; in replizierten Islands gilt ein Asset erst ab dem Log-Eintrag `(ready :asset X :at-tick N)`.
- Vorschau und Programm: Fork (`:follow`, `:frozen`, `:ahead`) und Bus (`preview`, `take`, `cut`) sind dort entworfen.
- Rückweg vom Graph zum Text: Regeln des Printers (`let`, verschachtelt, `|>`, Reihenfolge) stehen dort, allerdings auf IDs gebaut.

**Abweichungen, zu entscheiden.**
- **S1 Ebenen der Änderung.** Die Spezifikation kennt fünf Arten von Log-Einträgen: Struktur (`(revision 43 :hash … :at-tick N)`, mit Compile), Werte (`set-pin`, Preset-, Cue-, Kalibrierwerte, ohne Compile), Bedienung (Events), Inhalte (Aktivierung zu Tick N), Bereitschaft. E19 Regel 4 sagt dagegen "ein Swap ist immer eine Fassung des ganzen Projekts". Nur Struktur ist ein Swap im Sinn von E16 bis E19. Das beantwortet B6 und geht weiter: Auch das Ändern einer Konstante (`set-pin`) ist dort eine Wertänderung ohne Compile.
- **S2 IDs.** Die Spezifikation baut auf sichtbare IDs im Text (`(mul #m4qk7z …)`): State-Übernahme, Deltas aller Werkzeuge, Journal (`(set-pin #m4q9xk :factor 3.0)`), Dreiwege-Merge, Layout, `apply … :only [#…]`. ND ersetzt IDs durch Namen und Stellen. Berichtigt am 01.12.: Eine Entscheidung dazu gibt es nicht. Der Korpus schreibt keine IDs in den Text, nimmt sie aber im Modell an (N20.2: "Der Editor kennt die ID, ein LLM, das Text schreibt, nicht"; N30.5: Änderung "mit ID, die im Journal steht"). Die Spezifikation führt "ID-Erhalt" durch das LLM selbst als offenen Punkt S5. Zu entscheiden ist damit genau eines: ob IDs in der Datei stehen (siehe Nachtrag zum Blueprint).
- **S3 LLM.** Leitprinzip 9: Das LLM "schreibt nie direkt in die laufende Show", arbeitet in Forks, "übernommen wird durch einen Menschen". B1 Regel 3 nennt für festen Zustand "Mensch, Agent oder der Editor von selbst". Der Agent gehört dort heraus; die Spalte gehört an Rollen, Rechte (`:edit`, `:operate`) und Modi (`:develop`, `:rehearsal`, `:show`, `:installation`) gehängt.
- **S4 Probelauf heißt Fork.** `(fork World :as blind :mode :follow … :effects :blocked)`, `(apply blind :only […] :fade 2.0 :quantize :bar)`, `(discard blind)`. Dazu gehört, was E19 nicht hat: teilweises Übernehmen, Übernehmen mit Morph und zum Takt quantisiert.
- **S5 Fassungen.** Das Journal trägt Commit-Hash und Venue; Show läuft auf einem Live-Branch mit automatischen Commits. E19 Regel 12 legt Quelltexte "nach Hash daneben".
- **S6 Frist im Cluster.** `:ready-timeout`: im Show-Modus kein Wechsel ohne alle Viewer, in der Probe Wechsel und Late Join des Nachzüglers. E19 Regel 5 lehnt immer ab.
- **S7 Werte morphen.** Leitprinzip 3: "Werte morphen, Struktur crossfadet"; "es springt nie etwas". E19 Regel 16 kennt nur das Überblenden am Ausgang.
- **S8 Zustand von Actors** fehlt in der Liste von E16 (Handler mit Zustand und Nachricht; "wertvoller Zustand gehört in Content-Store oder Log").
- **S9 Ausgang beim Neuöffnen.** Die Spezifikation hat die Ausgangsstufe (`output-freeze`, `:fallback [:last-frame 2.0 (still …) :black]`, Fallback-Prozess mit Notbild hinter dem Hauptfenster). E18 Regel 3 erfindet dafür "neues Fenster über dem alten".

### Nachtrag: Abgleich mit dem Architektur-Blueprint v4 (01.12.2026)

Der Blueprint (Claude Docs, rev 58) ist ganz gelesen. Er regelt Hot-Swap, Identität, Werte, Journal und Ressourcen bereits, auf der Grundlage von Node-IDs. Der erste Abgleich oben kannte ihn nicht und war damit unvollständig.

**Die Wurzel: Identität (zu entscheiden, vor B3 bis B5 und B8).** Leitentscheidung 2 des Blueprints: "Stabile Identität: State, Deltas, Layout, Inspektion und Diagnosen hängen an Node-IDs." IDs stehen im Text (`(mul #m4q9xk :factor 2.0)`); ein Node ohne ID ist neu; fehlende IDs schreibt die Engine per "Format on Save" zurück; Änderungen aus Datei und Texteditor "werden über die IDs zu einem Delta abgeglichen"; "Kernel-Instanzen hängen an (NodeId, Signatur) und überleben Recompiles; bei Typänderung `migrate()` oder Reset"; Layout in `.layout.json` über Node-IDs; MCP liefert "kanonischen Text mit IDs"; Let-Namen sind dort nur Labels. E1 Regel 4 und E16 setzen dagegen auf Scope und Name, und der Korpus enthält keine einzige ID. B3, B4, B5, B8 und die Schreibweise für Stellen sind Regeln für ein Leben ohne IDs. Drei Wege:
- A. Nur Namen. Der Text bleibt frei von IDs; das Modell hat Handles nur innerhalb einer Sitzung; über Fassungen hinweg zählen Namen und Stellen. Blueprint §4, §5, §11 und §12 (Deltas, Journal-Adressen, Layout, MCP) müssen dann auf Stellen umgestellt werden.
- B. IDs wie im Blueprint, ND als Regel für Text ohne IDs. Zustand folgt der ID; kommt ein Block ohne IDs (vom LLM neu geschrieben), ordnen die Regeln von ND zu.
- C. IDs nur dort, wo Zustand ohne Namen steht.

**Entschieden am 01.12.2026 (Wurzel W1 in `../abgleich.md`):** Es gilt Weg A in der genaueren Fassung unten. IDs sind Handles des Modells innerhalb einer Sitzung; in der Datei stehen keine; über Fassungen hinweg und für Text von außen trägt die Zuordnung nach E16 die Identität. Johannes: Spezifikation und Blueprint sind keine unabänderlichen Bestände; als sie entstanden, galt noch die Annahme, dass IDs nötig sind.

**Präzisierung (01.12., nach erneutem Durchdenken).** Die Frage ist enger als "IDs oder Namen". Beide Entwürfe brauchen Wege (Aufrufstelle, Element-Schlüssel), und beide brauchen im Modell eine Kennung pro Node. Offen ist nur, ob diese Kennung **in der Datei** steht. Die Spezifikation sagt ja ("In der Datei stehen IDs immer mit 6 Zeichen", "State-Übernahme über IDs"). Der Korpus schreibt in 41 Programmen und im Projektgerüst keine und nimmt sie nur im Modell an (N20.2).
- Weg A, genauer: IDs bleiben Handles des Modells innerhalb einer Sitzung; Deltas, Journal, Diagnosen, Profiler und MCP arbeiten damit wie im Blueprint. In der Datei stehen keine. Kommt Text von außen (Tippen, Datei-Watcher, `replace-text`, Start mit `:resume`), stellt die Zuordnung von ND die Verbindung her. Rangfolge der Belege: Hinweis (`Moved`, `:was`), mitgeschickter Handle, Name und Stelle, Inhalts-Hash (nur Flüchtiges), Nachfrage.
- Der Preis von A war oben zu hoch angesetzt. Zu ändern sind nur die Sätze zur Datei: Spezifikation Leitprinzip 1 ("sichtbare IDs") und der Absatz "IDs"; Blueprint §4 ("IDs stehen … in der Datei", "Ein Node ohne ID ist neu", Abgleich von außen "über die IDs", "Format on Save") und §11 (Layout über Node-IDs, Merge-Treiber über IDs). Spike S5 bekommt einen neuen Inhalt: statt "ID-Erhalt" die Zuordnung bei Änderungen, geprüft am Testkorpus aus Fassungspaaren.
- B und C lassen sich später ergänzen, ohne etwas zu brechen: Eine ID in der Datei wäre ein weiterer, stärkerer Beleg in derselben Rangfolge. Umgekehrt lassen sich IDs aus Dateien kaum wieder entfernen.
- Schwäche von IDs in der Datei: Die Regel "bei doppelter ID behält das erste Vorkommen sie" gibt nach Kopieren und Einfügen den Zustand der Kopie, wenn sie über dem Original steht. Ein LLM, das einen Block neu schreibt, verliert die IDs; die Zuordnung über Namen braucht es also in jedem Fall.
- Risiko von A: Die Zuordnung wird zum kritischsten Algorithmus, weil jeder getippte Swap durch sie läuft. Milderung: Editor und LSP kennen den geänderten Bereich; alles außerhalb behält seinen Handle ohne Abgleich.
- Vorbilder: rust-analyzer (salsa und rowan wie im Blueprint) leitet stabile Kennungen für Items aus Art und Name ab, mit einem Zähler bei Gleichheit und der Kennung des Elternteils (`AstIdMap`, https://docs.rs/ra_ap_span/latest/src/ra_ap_span/ast_id.rs.html). Compose und React (`vorbilder.md`) leiten Identität ebenfalls aus Stelle und Schlüssel ab.
- B1 Regel 3 nach S3, Vorschlag (nicht entschieden): Bestätigen kann, wer den Swap anwenden darf (Rechte und Modus der Spezifikation). Für exakt und geschützt nur ein Mensch. Der Editor von selbst nur ohne Kandidat.

**Im Blueprint schon geregelt (ND wiederholt es oder weicht ab).**
- Werte und Struktur (§5): Jedes Literal hat einen Konstanten-Slot, auf der GPU einen Eintrag im Uniform-Block. `set-pin` gleichen Typs schreibt ins Journal und dann nur den Slot, ohne Compile. `#[pin(structural)]` markiert Pins, deren Änderung neu übersetzt. Zwei Revisionszähler: Struktur und Werte. Ein Slider-Drag ist ein Undo-Schritt. Das beantwortet B6.
- Delta-Format (§4): `(edit :base 41 …)`; gegen `:base` prüfen, auf eine Kopie anwenden und typprüfen, atomar ins Journal schreiben, Inverse auf den Undo-Stack; `:dry-run` prüft nur. Entspricht E19 Regel 4 und "Code zurück".
- Hot-Swap (§6 E): atomar an einer Frame-Grenze, erst wenn alles fertig ist; Layoutänderungen an Records migrieren State-Buffer per generiertem Kernel über Feldnamen; GPU-Zustand doppelt gepuffert, `:nan-guard`, Rollback auf den letzten committeten Zustand; Kompilierjobs mit Generationsnummer; Pipeline-Manifest, `check --show` garantiert keinen Compile während der Show; optional `:swap (fade 0.5)`, Standard ist der harte Schnitt.
- Ressourcen (§6 D): persistente hängen an der Node-Instanz, transiente kommen aus einem Pool mit Lebenszeitanalyse; ein Auflösungswechsel skaliert Texturen und übersetzt nichts; Upload nur bei geändertem Stamp; VRAM-Anzeige pro Node und Budget. Deckt große Teile von E18.
- Interpreter (§5): Die CPU-Seite ist ein DAG-Interpreter über Slots mit Change Stamps und Early Cutoff ("Rechnen nur bei Änderung", NF); Kernels laufen in `catch_unwind`; `frame-delay` ist in Source und Commit zerlegt.
- Journal (§5): Jede zustandswirksame Änderung ist ein Eintrag; die Patch-Datei ist eine Ansicht des Journals; lokale Snapshots in festen Abständen.
- Verteilung (§9): Revisionen als Log-Einträge mit Artefakten per Hash, zwei Phasen, `:ready-timeout`; Nachrechnen im Hintergrund-Fork schneller als Echtzeit, danach Crossfade.
- Device-Actors (§10) kapseln Geräte und überleben den Neustart einer Island (E18 Regel 2).
- Orakel (§16): "Hot-Swap: Zustandserhalt beim Tausch auf eine äquivalente Revision" und "Replay: Journal gegen Live-Session". Das sind zwei der acht Invarianten.
- MVP (§15): Hot-Swap mit Zustandserhalt, Journal mit Replay und lokale Snapshots gehören zum MVP; Forks und Cluster kommen danach. Die Stufen von ND sind daran auszurichten; Probelauf und Cluster-Regeln liegen nach dem MVP.
- Begriff: `check --plan` ist dort der Pass-Plan mit Grenz-Gründen. Der "Plan" von ND braucht einen anderen Namen (im früheren Entwurf `check --swap`).
- Ökosystem-Recherche vom 30.11. (§14): entelechy ist "architektonisch fast ein Zwilling", löst aber keine State-Migration; "Hot-Swap mit State-Migration der GPU-Buffer" steht unter "weiter selbst zu bauen".

**Was ND darüber hinaus beiträgt.** Klassen von Zustand und die Bestätigung von Verlust (B1). Die Gestalt gespeicherter Werte über die Zeit: `:else`, `:was`, `:version`, `Migrate`, Regeln für `Stored` (E17). Zustand der Show-Engine unter Änderungen (B2). Bedingungen bei T, Zurückspulen, Stände (E19 und Gesamtprüfung). Die Zuordnung ohne IDs (E16, B3 bis B5).

**Berichtigungen am Abgleich mit der Spezifikation.**
- S3 (LLM): nicht "Agent heraus", sondern nach Modus. Im MVP wendet das LLM Deltas über MCP an (`apply_patch_delta`, `set_pin`), im Recht einer Person. In `:show` arbeitet es nur in Forks, übernommen wird durch einen Menschen (Skill `live-operation`: "fragt vor GO und vor Änderungen am Live-Branch"). Die Spalte "wer bestätigt" in B1 hängt damit am Modus.
- S7 (Werte morphen) ist keine eigene Abweichung: Der Blueprint tauscht Revisionen standardmäßig hart, `:swap (fade …)` ist wahlweise. Das Morphen von Werten steht bei B2 und bei `apply … :fade`.
- B1 Regel 1: Die Domäne eines Pools folgt nach E11 "aus allen Verwendungen". Die Klasse hängt also daran, wo der Pool lebt, nicht an der Angabe `:domain :gpu`. (Erledigt durch W7: Die Domäne steht am Pool.)

## Entscheidungen zu den Wurzeln des Abgleichs (01.12.2026)

Die Wurzeln W1 bis W10 stehen in `../abgleich.md`, Abschnitt 5: Annahmen von Spezifikation v0.2 und Blueprint v4, die der Kern-Entwurf oder die Entscheidungen verlassen haben, ohne dass es festgehalten war. Hier steht der Wortlaut der Entscheidungen dazu.

**W1 Identität (entschieden).** IDs sind Handles des Modells innerhalb einer Sitzung; in der Datei stehen keine. Über Fassungen hinweg und für Text von außen trägt die Zuordnung nach E16 die Identität. Begründung und Folgen: "Nachtrag: Abgleich mit dem Architektur-Blueprint v4" weiter oben.

**W10 Schreibweise (entschieden).** Wo Korpus und Spezifikation v0.2 in der Schreibweise abweichen, gilt der Korpus:
- `(let [name ausdruck …] körper)` statt `(let name ausdruck)`.
- `defrecord` mit Feldern ohne Vektor: `(defrecord Dot (id Int) (pos Vec2))`. `(derive Lerp Look)` ist eine eigene Form statt `:derive` am Record.
- `defenum` mit großgeschriebenen Fällen ohne Vektor: `(defenum CanvasCmd (Clear) (Erase (id StrokeId)))`. Zweige in `match` sind Paare: `((Show l) ausdruck)`, `(_ ausdruck)`. `Ok`, `Err`, `Some`, `None` sind großgeschrieben.
- `(defop name [(p Typ) …] -> Typ körper)`: ein Ergebnis ohne Namen; mehrere Ergebnisse sind ein Record. Parameter sind positionell; Keyword-Parameter stehen als `:kw (name Typ)` im Parametervektor (Beispiel `zeichne-striche`).
- `(definterface Lerp [t] (lerp [(a t) (b t) (w Float)] -> t))` und `(instance Lerp Float (lerp [a b w] …))`.
- `(send wert -> port)` statt `(send-to Island :port wert)`.
- `:tick 120`, `:tick 48000 :block 256`, `:tick :display` (E13) statt `(hz 120)`.
- `(module name)` und danach `(use a b c)` statt `use` im Kopf des Moduls.
- Ports im Kopf der Island als `(name Typ :from quelle)` und `(name Typ :to ziel)`; Lese-Arten nach E15.

Offen daraus: die Regel, wann ein Parameter positionell ist und wann er ein Keyword bekommt (wird beim Zusammenschreiben des Kerns aus dem Korpus abgeleitet und vorgelegt). `:only` und `:as` an `use`, Sichtbarkeit und Projektordner gehören zu NH (X2). Folge für die Graph-Ansicht: Ein Node hat genau einen Ausgang; ein Record als Ergebnis lässt sich aufklappen.

**W6 Deklarationen (entschieden).** Eine Deklaration ist ein Ausdruck auf oberster Ebene mit großgeschriebenem Kopf; der Kopf ist der Record-Typ (D1). Die kleingeschriebenen `def…`-Formen der Bibliothek aus v0.2 (`defcontrol`, `cues`, `presets`, `defclock`, `defvenue`, `defsurface`, `defui`, …) heißen `Control`, `Cues`, `Presets`, `Clock`, `Venue`, `Surface`, `Ui`, …. Kleingeschriebenes `def…` bleibt den Definitionen des Kerns vorbehalten (`defop`, `defrecord`, `defenum`, `definterface`, `defisland`). `defsignal` wird `Signal`. Über `defnative`, `defprocess` und `defop-` entscheiden NJ, NI und NH. Die Schreibweise der einzelnen Deklarationen (etwa der Cues, X5) bleibt bei NK.

**W3 Operation und Process (entschieden).**
1. Es gibt eine Definitionsform, `defop`. `defprocess` in der Bedeutung der Spezifikation v0.2 (Node mit State) entfällt.
2. Ein Operator hat Zustand, wenn in seinem Körper eine Zelle nach E16 Regel 1 entsteht (`prev` auf eigene Namen, `every-when`, `(entered?)` in einem eigenen Zweig, `for-each` mit Zustand im Körper, nativer Zustand) oder wenn er einen Operator mit Zustand aufruft. Rein ist er ohne Zustand und ohne `send` (E2).
3. Der Compiler leitet das ab und prüft es überall, wo Reinheit verlangt ist. Graph, Registry und `explain` zeigen es; ein Node mit Zustand sieht im Graph anders aus.
4. `:pure` am `defop` ist eine freiwillige, geprüfte Zusage: Verletzt der Körper sie, steht der Fehler an der Definition. An `defnative` bleibt `:pure` eine Angabe.
5. Methoden von Interfaces sind immer rein (sonst hinge die Art eines generischen Operators an der gewählten Instanz).

Begründung: Erklärte Arten färben die Aufrufkette. Wer tief unten Zustand einbaut, müsste jede als rein erklärte Definition darüber umschreiben; beim Live-Coding ist das der Normalfall. Zwei Formen fallen praktisch auf eine Form mit freiwilliger Zusage zurück. Die Gegenposition ist geprüft: Zélus verlangt `node` für Funktionen mit Zustand, VL und v0.2 trennen ebenso. Der Korpus arbeitet abgeleitet: 15 von 51 `defop` haben Zustand, neun reine stehen in Delegates (etwa `scene`, `march`, `normal-at` in `05`), und der Fehlerkorpus meldet an der Benutzung (F03, F11, F19, W01, W05).

W3 betrifft nur den Zustand. Wirkungen (`send`) und das Lesen der Umgebung sind eigene abgeleitete Eigenschaften (NF, NG).

Vorgaben. An NF: `Fn` und `Op` als Typen (N24.1); ob ein `fn` Zustand enthalten darf, wo ein Stück Programm verlangt ist (D4, P.21: `Test … :run`); Operatoren mit `Op`-Parameter; was das Lesen von Ports und Controls an der Signatur bedeutet (K9, K10, P.9, P.10). An NI: der Name der Form für Abläufe (`defprocess` ist frei, erinnert aber an den Process aus VL). Für das Zusammenschreiben des Kerns: die Liste der Stellen, an denen Reinheit verlangt ist (verstreut in E2, E3, E5, E6, E9, E12, E17, N31.2; neu dazu: Ausdrücke in Deklarationen), und ein neuer Fall im Fehlerkorpus für eine verletzte Zusage `:pure`.

**W4 Lifting über Listen (entschieden).** Lifting ist bei Sammlungen eine ausdrückliche Handlung, nie stilles Verhalten.
1. Über Sammlungen (Liste, `Seq`, Pool, Events) wird nicht geliftet. Pro Element heißt `for-each`.
2. Lifting gibt es nur für Raster (E9 Regeln 7 bis 9 und 13). Grundsatz: Raster werden geliftet und nie durchlaufen; Sammlungen werden durchlaufen und nie geliftet.
3. Eine Typvariable steht für jeden Typ, auch für eine Liste. Die Sonderregel aus v0.2 (bloße Typvariable gilt als Element, `(List v)` für die ganze Liste) entfällt.
4. Wer eine Sammlung übergibt, wo ein Element erwartet wird, bekommt einen Fehler mit dem Vorschlag `for-each`. Dafür kommt ein Fall in den Fehlerkorpus.
5. Ergänzung zu E2: `:wrap true` am `for-each` über mehrere Sammlungen. Die erste Sammlung bestimmt die Länge; alle weiteren werden im Kreis gelesen. Ist eine der Sammlungen leer, ist das Ergebnis leer. `:index` und `:key` beziehen sich auf die erste Sammlung. Ohne `:wrap` bleibt es bei der kürzesten Länge. Gilt für Listen und `Seq` auf der CPU; über Pools bleibt E11. Beispiel: `(for-each [i (range 24) c farben :wrap true] …)`.
6. Hinweise von `check`: wenn die Längen zweier Sammlungen in einem `for-each` ohne `:wrap` beim Übersetzen bekannt und verschieden sind; wenn `:wrap` bei nur einer Sammlung steht.

Was damit gegenüber v0.2 wegfällt: das stille elementweise Anwenden (`(sin xs)`), das Mitlaufen von Einzelwerten (`(* xs 2.0)`), die Regel "die längste Liste gewinnt, kürzere wiederholen sich" als Verhalten jedes Operators. Was bleibt: Zeichnen vieler Dinge (`draw … :instances`, `draw-points`), Rechnen auf Rastern, Rechnen mit Vektoren und Farben, Aggregate, `fold`, `filter`, Pools.

Zu Regel 5: "Die erste bestimmt die Länge" statt "die längste gewinnt" (vvvv beta), weil sich sonst Elemente der ersten Sammlung wiederholen und mit `:key` doppelte Schlüssel entstehen (E3: Fehlerstatus). Wer die längste will, stellt `(range n)` an den Anfang. `:wrap` ist dasselbe Wort wie die Randregel `:edge :wrap` der Raster (E9 Regel 3).

Begründung für 1: Elemente einer Liste haben Identität (`:key`), und stilles Lifting bietet keinen Ort für den Schlüssel; die Länge einer Liste steht erst zur Laufzeit fest, und Modulo verdeckt Fehler; Lifting, Generics und Instanzen greifen ineinander; VL hat das automatische Spreading von vvvv beta ebenfalls nicht übernommen. Das Ziel, dass beim Patchen nichts abbricht, hängt am Fehlermodell (NE), nicht am Modulo. Der Korpus benutzt an keiner Stelle Listen-Lifting; er enthält allerdings auch kein Programm im Spread-Stil.

Vorgemerkt. Für das Nachziehen des Korpus: ein Programm im Spread-Stil mit `:wrap`. An NM: ob Rechenzeichen für Zahlenreihen fester Länge Instanzen bekommen (`(* bands 2.0)`). An NE: N19.6 (`at` außerhalb der Länge), möglichst mit derselben Wortfamilie wie die Randregel.

**W7 Ort von Wert und Rechnung (entschieden).**
1. Den Ort eines Werts bestimmt sein Typ, den Ort einer Rechnung die Stelle, an der sie steht. Der Compiler wählt nicht nach Kosten. GPU-Werte sind Raster (`Texture`, `Volume`, `GpuValue`) und Pools ohne `:domain :cpu`. GPU-Körper sind der Delegate von `generate`, Texel-Operatoren beim Lifting, die GPU-Slots von `draw`, der Körper eines `for-each` über einen GPU-Pool und der Körper eines `defop` mit der Zusage `:gpu`. Alles andere liegt auf der CPU.
2. Der Compiler verlegt nie etwas auf die CPU, weil es auf der GPU nicht geht, und fügt nie von selbst einen `readback` ein. Stattdessen gibt es einen Fehler an der Stelle, die es verlangt, mit dem Ausweg in der Meldung. Der Swap wird abgelehnt, das laufende Programm läuft weiter.
3. Ein Pool liegt auf der GPU, außer er trägt `:domain :cpu`. Abgeleitet wird nichts mehr (Änderung an E11). `:domain :gpu` darf weiter dastehen. Ein GPU-Pool in einer `:exact`-Island bleibt ein Fehler; der Ausweg ist `:domain :cpu`.
4. `:gpu` am `defop` ist eine freiwillige, geprüfte Zusage wie `:pure` (W3): Steht im Körper etwas, das auf der GPU nicht geht, erscheint der Fehler an der Definition.
5. Übergänge sind immer sichtbar: zur GPU, indem ein CPU-Wert in einem GPU-Körper benutzt wird (Uniform oder Upload), zurück nur über `readback` (E10).
6. Optimierungen dürfen verschieben, was keinen Zustand trägt und das Ergebnis im zugesagten Rahmen nicht ändert (Uniform-Hoisting, Fusion, Verschmelzen von Passes). Zustand wechselt nie durch eine Optimierung den Ort.
7. Es entfallen aus v0.2 die Kostenregeln für die Platzierung samt Hysterese, `:on :gpu | :cpu` und `:compute :prefer-gpu | :prefer-cpu`. Von den fünf Regeln dort bleiben die ersten beiden (Fähigkeit, Lage der Daten) und sind die ganze Regel. Die Hysterese im Optimierer des Blueprints betrifft die Fusion und bleibt. Das Fähigkeitsprofil der Venue wählt weiter Ausweichpfade, aber immer auf der GPU.

Werkzeuge (folgt aus W3 und W7). Jede Einfügestelle verlangt etwas (GPU-fähig, rein, in einer `:exact`-Island exakt), und jeder Operator hat abgeleitete Eigenschaften, die sagen, was er erfüllt. Der Node-Browser zeigt, was passt; den Rest auf Wunsch ausgegraut, mit dem Grund. Die Registry bietet dem LLM dieselbe Filterung. An einem Draht mit einem Raster filtert schon der Typ.

Begründung. Nach B1 ist CPU-Zustand fest und GPU-Zustand flüchtig; ein nach Kosten oder Verwendung gewählter Ort könnte die Klasse einer Zelle durch eine harmlose Änderung kippen. CPU und GPU rechnen nicht bitgleich. Ein `readback` kostet Bilder. Ableiten und Filtern schließen sich aus: Der Node-Browser kann nur filtern, wenn der Ort vor dem Einfügen feststeht. Am Korpus: Nur 2 von 8 Pools tragen `:domain :gpu`, die übrigen sechs (bis 50 000 Elemente) sind für die GPU gedacht und wären nach der alten Regel still auf die CPU gefallen, sobald jemand etwas Unpassendes einfügt.

Folge für den Hot-Swap. Die Domäne eines Pools wechselt nur, wenn jemand `:domain` ändert; der Plan nennt das. Von CPU nach GPU wird der Inhalt hochgeladen. Von GPU nach CPU beginnt der Pool neu, weil der alte Inhalt flüchtig war. Beim Abschluss von ND in E17 aufzunehmen.

Vorgemerkt. Für das Zusammenschreiben des Kerns: die Liste dessen, was auf der GPU nicht geht, mit je einem Fall im Fehlerkorpus (vorhanden: `:key` F14, Felder wechselnder Größe F17, Listen anlegen F18; fehlen: `Id`-Feld, `fold` über den Pool, native Operatoren pro Element, Wirkungen pro Element, Rekursion). Für das Nachziehen des Korpus: `:domain :gpu` kann an den Pools entfallen. An NF: `:gpu` und `:pure` als Zusagen gemeinsam fassen; "GPU-fähig" als abgeleitete Eigenschaft; Hinweis von `check` bei sehr großen Listen auf der CPU. An die Werkzeuge (Spezifikation Kap. 22, Blueprint §11 und §12): Filter im Node-Browser und in der Registry.

**W8 Ebenen der Änderung und lebende Literale (entschieden).** Übernommen aus Spezifikation v0.2 (Leitprinzip 2, Kapitel 7) und Blueprint v4 (§5 "Werte und Struktur"), mit ND zu einem Ablauf verbunden.
1. Es gibt vier Ebenen der Änderung: Struktur, Werte, Inhalte, Bedienung. Alle laufen über das Journal; die Ausnahme bleibt die Ausgangsstufe. Im Log kommt als fünfte Art von Eintrag die Bereitschaft dazu (`(ready …)`), die keine Änderung durch eine Person ist.
2. Werte im Programm: Eine Wertänderung liegt vor, wenn der Baum derselbe bleibt und nur Literale gleichen Typs andere Werte haben, von denen keines an einer Strukturstelle steht. Sie übersetzt nichts, ändert weder Menge noch Gestalt der Zellen und wirkt am ersten Tick jeder betroffenen Island ab dem Zeitpunkt des Eintrags (dieselbe Regel wie E19 Regel 5; im Cluster als gewöhnlicher Log-Eintrag).
3. Werte in Deklarationen: Die Daten der Show-Deklarationen (Presets, Cues, Keys, Bindings, Kalibrierung) sind Werte, auch wenn Einträge dazukommen oder wegfallen. Sie übersetzen nichts; was mit laufendem Zustand geschieht, regelt B2, und der Plan nennt es. Ausdrücke und Delegates innerhalb von Deklarationen sind Programm.
4. Was eine Strukturstelle ist, leitet der Compiler ab: Ein Literal ist Struktur, wenn seine Änderung die Menge, die Zuordnung oder die Gestalt von Zellen und Ressourcen ändern kann oder neuen Code verlangt. Dazu gehören Typen, Größen, Kapazitäten und Obergrenzen (`:capacity`, `:max`, Tiefe von `history`), Takte, Schrittzahlen, die Wahl einer Variante, Ausdrücke in `:key`, Namen und Pfade von Host-Zustand (`Stored`, Geräte) und alles, was die Menge der Pipelines bestimmt. Für native Operatoren steht es an der Deklaration (im Blueprint `#[pin(structural)]`); für Operatoren in Fuga folgt es aus dem Körper. Die Werkzeuge zeigen den Unterschied, bevor man ändert.
5. Ein Ablauf für alles: Jede Änderung wird auf demselben Weg eingereicht, und der Planer ordnet sie ein. Eine reine Wertänderung ist der einfachste Swap: Der Plan enthält nur die Werte und allenfalls Vermerke (Startwert wirkt nicht von selbst, E6; ein reiner `every-when`-Körper läuft einmal, falls der Vorschlag zu E16 Regel 7 bestätigt wird), es gibt kein Vorbereiten. E16 bis E19 beschreiben den Fall Struktur, B2 den Fall Show-Daten, E18 Regel 9 den Fall Inhalte.
6. Basis eines Swap: Er nennt die Fassung, auf der er aufbaut, als Strukturzähler und Wertzähler (zwei Zähler wie im Blueprint). Hat sich seither nur die Werte-Ebene geändert, wird er nicht abgelehnt. Übernommen wird, was der Einreicher gegenüber seiner Basis geändert hat; Werte, die er nicht angefasst hat, behalten ihren heutigen Stand. Ändern beide dasselbe Literal, gilt der Swap, und der Plan meldet den überschriebenen Wert. Das ergänzt E19 Regel 4.
7. Auf der GPU sind Werte Uniforms, auf der CPU Slots (dieselbe Vorgabe wie E18 Regel 7). Zu Konstanten gebacken wird beim Export.

Begründung: Wer live eine Zahl stellt, will sie sofort sehen; mit Slider oder einem LLM, das Parameter in Bildgeschwindigkeit sucht, wäre ein Swap mit Übersetzen pro Wert nicht tragbar. Regel 6 verhindert, dass ein Slider-Zug einen wartenden Vorschlag des LLM entwertet und dass dessen Text einen inzwischen gestellten Wert still zurücksetzt.

Geprüft und berichtigt gegenüber dem ersten Vorschlag: "berührt keine Zelle" galt nicht für Show-Daten und nicht für `every-when` (jetzt Regeln 2, 3, 5); `:key` fehlte in der Liste der Strukturstellen (ein Literal dort würde sonst still allen Zustand pro Element zurücksetzen, E3); das Kriterium ist die Wirkung und nicht das Übersetzen (eine Größe braucht keinen neuen Code, ändert aber die Gestalt von Zellen und ist deshalb Struktur); Regel 6 kannte den Fall des veralteten Literals nicht.

Damit erledigt: B6 (zwei Arten Swap) und S1 (Ebenen der Änderung).

Vorgemerkt. Beim Abschluss von ND: E19 Regel 4 um Regel 6 ergänzen; zu B5: Wert-Literale zählen nicht in den Inhalts-Hash. An NF: Constant Folding greift live nur über Strukturstellen; "strukturell" als abgeleitete Eigenschaft eines Parameters; ob `:const` als Angabe bleibt. An W2: wer den Text schreibt, wenn ein Wert sich ändert, und dass getippter Text erst mit dem Einreichen gilt, nicht bei jedem Tastendruck. An NK: ob Optionen wie `:blend :add` live umschaltbar sind (im Blueprint über Uber-Kernel). An W9: ob eine Wertänderung springt oder gleitet.

**W2 Text, Modell und Printer (entschieden).** Die Struktur gehört dem Autor, das Layout hat eine kanonische Form.
1. Die Datei ist die Wahrheit. Das Modell ist ihr geparster Stand; der Syntaxbaum bleibt verlustfrei erhalten, mit Kommentaren und Layout.
2. Ob `let`, verschachtelt oder `|>`, welche Namen, welche Reihenfolge, entscheidet, wer schreibt. Kein Werkzeug baut um, was es nicht anfassen muss.
3. Werkzeuge ändern gezielt: Ein Slider ersetzt ein Literal, `Store` einen Eintrag einer Deklaration, eine Geste im Graph genau die betroffene Form.
4. Die Printer-Regeln aus v0.2 (`let` bei zwei Verbrauchern oder einem Namen, sonst verschachtelt, `|>` bei Ketten) gelten für das, was ein Werkzeug neu schreibt, und als Formatierer. Bestehendes zu formatieren ist eine eigene Handlung.
5. Getippter Text gilt erst mit dem Einreichen (Speichern oder Auswerten). Slider und `set_pin` wirken sofort.
6. `|>` und Verschachtelung bedeuten dasselbe. Stellen und Zuordnung werden am entzuckerten Baum gebildet, damit die Schreibweise keinen Zustand kostet.

Es entfallen: "Das Patch-Modell im Speicher ist die Wahrheit; der Text ist seine kanonische Projektion" (Blueprint §4); der Printer, der über `let`, Verschachtelung und `|>` entscheidet und die ganze Datei schreibt; die Invariante `parse(print(m)) == m` (neu: Formatieren ändert die Bedeutung nicht, und eine Werkzeug-Änderung am Text ergibt dasselbe Modell wie dieselbe Änderung am Modell); "die Patch-Datei ist eine Ansicht des Journals" (neu: das Journal hält die Fassungen der Datei und die Werteinträge dazwischen, W8 Regel 6); "zurück kommt immer die kanonische Form" (Blueprint §12).

Begründung: Ein Printer, der alles bestimmt, baut um, was jemand bewusst so geschrieben hat, bricht bei jeder Werkzeug-Änderung neu um und versetzt Kommentare. Seit W1 tragen Namen die Identität; vom Printer vergebene Namen würden zu Trägern von Zustand. Dem LLM stünde nach jedem Edit ein anderer Text gegenüber als der, den es geschrieben hat. `vorbilder.md` hält zu Unison fest, dass die Textdatei die Wahrheit bleiben soll. Der Korpus ist von Hand gesetzt, mit ausgerichteten Spalten und Kommentaren mitten im Ausdruck.

Kosten: Statt eines Printers braucht jede Geste im Graph eine Regel, wie sie den Text ändert (der "Rückweg vom Graph zum Text"). Für dasselbe gibt es zwei Schreibweisen (verschachtelt und `|>`). Ein externer Editor mit ungespeicherten Änderungen kann einen vom Werkzeug geschriebenen Wert überschreiben.

Vorgemerkt. Für die Werkzeuge (Spezifikation Kap. 22, Blueprint §4, §11, §12): die Liste der Gesten im Graph mit ihrer Textänderung; die Regel für Namen, die ein Werkzeug vergibt (einmal geschrieben, gehört der Name dem Autor und wird nie von selbst geändert); das Delta-Format auf Textänderungen und Handles umstellen; "kanonische Form" als erwartetes Testergebnis gilt nur noch für den Formatierer. X7 (`Store` schreibt in die Quelldatei) ist im Grundsatz beantwortet: Der Host ändert gezielt den Eintrag, über das Journal. Für E20: Stellen am entzuckerten Baum; die Zählung gleicher Operatoren darf nicht von der Schreibweise abhängen. Zur offenen Frage in `stand.md`: `|>` ist der Sache nach eine Umschreibung; ob die Liste es beim Kern führt, wird beim Zusammenschreiben des Kerns vorgelegt.

**W5 Actors, Streams und Generatoren (entschieden, Weg B).** Zustand, den ein Programm führt, liegt in Islands; Actors und Streams sind Bausteine der Laufzeit.
1. Die sechs Formen aus v0.2 (`defactor`, `defmessages`, `defbehaviour`, `defsupervisor`, `defstream`, `defgenerator`) sind keine Kernformen. Der Kern bleibt bei 17.
2. Zustand, den ein Programm führt, liegt immer in einer Island (die eingebaute Island `show` eingeschlossen). Reine Delegates dürfen überall stehen, wo eine Deklaration sie verlangt (Routen, Bedingungen, Filter).
3. Actors und Streams sind Bausteine der Laufzeit und im Programm als Deklarationen sichtbar: Geräte, Verbindungen, Dienste, Medienströme. Sie laufen asynchron und überwacht (Blueprint §10 bleibt), gehören dem Host (E18) und sprechen mit Islands nur über Ports und durchs Journal.
4. Logik mit Zustand über Nachrichten (Protokolle, Geräte-Dialoge, Sitzungen) steht in einer Island nach dem Muster S1: Enum, reine Schrittfunktion, `fold` über die Events des Ports, `send` an die Deklaration. Viele gleiche laufen über `for-each … :key` (E3). Die Deklaration `Actor` mit `:handle` entfällt; `13` wird umgeschrieben.
5. Solche Logik steht auf oberster Ebene einer Island auf dem Raster. In einem Zweig friert sie ein, in einer Island im Bildtakt wird sie unter Last langsamer. `check` gibt dafür einen Hinweis (Lint).
6. Streams sind Deklarationen mit `Stage`-Einträgen. Verzweigen geht über mehrere `Stream … :from`, Mischen geschieht in der Island. Beim Hot-Swap gilt E18 (Schlüssel ist der Name der Deklaration; Stufen sind native Operatoren nach E18 Regel 6).
7. `defgenerator` ist keine Form der Sprache. Der Grundsatz "keine Nutzer-Makros, Erzeugen zur Edit-Zeit" bleibt; Erzeugen ist Sache der Werkzeuge und ergibt nach W2 Textänderungen. Eigene Editor-Gesten in Fuga zu schreiben entfällt.
8. Nicht verbaut, als spätere Zusätze offen: ein dritter Takt "bei Ankunft" an `defisland` und eine Kurzschreibweise `Actor` für das Muster S1. Auslöser wäre ein Programm, das mit dem Tick nicht auskommt.

Begründung in einem Satz: Nach dem Übersetzen ist jede Island eine reine Schrittfunktion, deren Zustand und Wirkungen der Runtime gehören (Vertrag in `stand.md`); der Actor mit Handler schrieb dasselbe von Hand und brauchte dafür jede Regel ein zweites Mal.

Folgen. X6 und S8 sind beantwortet: Zustand in Fuga folgt E16 und E17, Geräte, Verbindungen und Streams folgen E18; E16 Regel 1 bleibt, wie sie ist. X4 ist für `merge` erledigt (gehört nur noch den Ports). Aus v0.2 entfallen neben den sechs Formen: `on`, `call`, `task`, `after`, `tee` und `merge` für Streams, eigene Stages in Fuga, `dynamic-supervisor`. Was davon Laufzeit ist, bleibt als Feld an den Deklarationen oder im Blueprint: Neustart und Backoff (`:restart`, `:reconnect`), begrenzte Mailboxen, Platzierung, Supervision. Das Wort "Actor" bezeichnet nur noch einen Baustein der Laufzeit. Der Satz des Blueprints "Dinge mit Lebenszyklus (Geräte, Dienste, Sitzungen) sind Actors" gilt für die Laufzeit weiter. Abgewichen wird vom Wortlaut der frühen Festlegung "Actors sind Teil der Sprache"; beide Ebenen bleiben.

Vorgaben. An NG: was eine Deklaration an ihren Ports liefert (Events, Status wie `ok?`, Ergebnisse von Wirkungen; K22); eine Deklaration mit vielen Verbindungen; wie viel ein Event-Port hält, wenn die Island steht (v0.2 `:on-unavailable`); Wirkungen, die dauern (N35.3, N39.4); Wirkungen beim Beenden. An NF: eine Deklaration als Parameter eines Operators, damit ein Treiber ein Operator mit Zustand sein kann (K10, P.9). An NL: Ort von Geräten (`:on`, N38.2); Aufzeichnung als Senke eines Streams. An X11: ein Sammelwort für Deklarationen von Geräten, Verbindungen, Diensten und Streams fehlt (in der Prüfung "Endpunkt"). Für den Korpus (Schritt 5): `13` als Island; ein Fall für den Lint aus Regel 5.

Prüfung, auf der die Entscheidung beruht (01.12.2026). Der erste Vorschlag (Actor als Deklaration der Bibliothek mit reinem Handler, als eigene asynchrone Art neben der Island) wurde gegen den Korpus, v0.2 Kapitel 6 und 9 bis 11, Blueprint §1 und §8 bis §10 sowie E13 bis E19, B1 und B2 nachgeprüft und durchgespielt.

Hauptbefund: zwei Wege für dieselbe Sache. `Actor` steht im Korpus einmal (`13`). Dieselbe Aufgabe (Zustand aus Nachrichten von außen, Wirkungen nach außen) lösen `19` (WebSocket), `34` (OSC, HTTP), `35` (Dateien) und `36` (Touch, Tastatur) in einer Island: Endpunkt als Deklaration, Events über `:from`, `fold` über `prev`, `send` an den Endpunkt. S1 hält das schon fest (Automat ohne neue Form: Enum, reine Schrittfunktion, `prev`/`fold`; `13` ist "ein Automat in anderer Gestalt"). Eine Island hat jede Eigenschaft eines Actors: eigener Zustand, Postfach (Event-Ports), spricht nur über Nachrichten, rechnet nebenläufig, hat einen Ort im Cluster. Der einzige Unterschied: Sie leert ihr Postfach im Takt, nicht bei Ankunft.

Fehler und Lücken im ersten Vorschlag:
- "Zustand weg beim Absturz" war aus v0.2 abgeschrieben und passt nicht zu einem reinen Handler: Ein gescheiterter Schritt hat nichts verändert.
- "Aus dem Nachrichten-Log wiederholbar" setzte ein Log voraus, das der Vorschlag nicht festlegte (v0.2: "Aufzeichnung jeder Nachricht").
- "Zelle beim Host nach E16 und E17" war zu knapp. E16 Regel 1 kennt Zustand von Actors nicht (S8). Einzeln zu regeln wären: Klasse nach B1, Zeitpunkt des Wechsels ohne Tick (E19 Regel 5), Nachrichten im Postfach (E17 Regel 12), Rückfall, Zurückspulen, Probelauf, `:resume`.
- Ein Actor hatte nur `state-of` als Ausgang. Kurze Ereignisse zwischen zwei Ticks des Lesers gingen verloren (K22: typisierte Ausgänge).
- Zeit fehlte: Ein reiner Handler kennt keine Uhr, und `(after t …)` aus v0.2 hatte keinen Ersatz.
- Viele gleiche Geräte: "ein Actor mit einer Map als Zustand" trägt nicht, weil ein Actor genau einen Transport hat.
- Sprache und Laufzeit waren vermengt. Supervision, Mailboxen und Registry (Blueprint §10) sind Laufzeit und bleiben; zur Wahl stehen nur die Formen der Sprache.
- Doppelte Schreibweisen wären entstanden: `(Lost)` als Nachricht neben `(ok? x)` (N19.3, E18 Regel 3), `(state-of x)` neben `(port x y)`, Liste von Wirkungen neben `send`.

Zwei Wege (gewählt ist B):
- A, Actor als eigene Art (asynchron, Schritt pro Nachricht, außerhalb des Journals). Funktioniert, braucht aber: Zustand in E16 Regel 1 und Klasse nach B1; Wechsel "bei der ersten Nachricht ab T"; Schatten-Actor im Probelauf; Verhalten bei Zurückspulen und `:resume`; Fehler im Schritt als Transaktion; Ausgänge für Events; Zeit im Handler und einmalige Zeitgeber; Ort im Cluster; eine Form für viele gleiche Actors; Vertrag zwischen Transport und Enum; Typ der Wirkungen (D16).
- B, Zustand in Fuga nur in Islands. Actors und Streams sind Bausteine der Laufzeit, sichtbar als Deklarationen (Geräte, Protokolle, Dienste, Medienströme), parametrisiert mit Daten und reinen Delegates. Logik mit Zustand über Nachrichten steht in einer Island (Muster S1). Alle Regeln gelten schon (E16 bis E19 für den Zustand, E18 für die Endpunkte); X6 und S8 sind damit beantwortet. Kosten: keine Reaktion ohne Takt (frühestens der nächste Tick des Empfängers), die Deklaration `Actor … :handle` aus `13` entfällt, Abkehr vom Wortlaut der frühen Festlegung "Actors sind Teil der Sprache". Offen bleibt als späterer Zusatz ein Takt "bei Ankunft" an `defisland`.

Zweiter Durchgang (A gegen B). Richtig gebaut ist A kein Gegenentwurf, sondern B plus zwei Zusätze: ein dritter Takt "bei Ankunft" an `defisland` und eine Kurzschreibweise `Actor` für das Muster S1. Zu entscheiden ist also nur, ob die Zusätze jetzt gebraucht werden.
- Für A spricht: Reaktion bei Ankunft; die Logik läuft von selbst immer (bei B muss Geräte-Logik auf oberster Ebene einer Island auf dem Raster stehen, nicht in einem Zweig und nicht in einer Island im Bildtakt, die unter Last langsamer wird; Lint-Kandidat); der Zustand hängt an einem einzigen Namen; Zeit ist eine Nachricht, der ganze Ablauf lässt sich durch Füttern von Nachrichten testen; eine Deklaration genügt.
- Zusätzlich für B: (1) Im reinen Handler gilt die Bibliothek der Operatoren mit Zustand nicht (`rising`, `debounce`, `every`, Abläufe); alles Zeitliche wandert von Hand in den Zustand. Beleg: `13` meldet "Lampe tauschen" bei jeder Antwort des Geräts, also alle 5 s, weil die Flanke fehlt. (2) Jeden Mechanismus gibt es einmal: Journal, Replikation und Übernahme, Hot-Swap, Fehler. v0.2 musste Nachrichten von Actors getrennt aufzeichnen und "Log und Actor-Zustand" getrennt replizieren. (3) Die Bausteine von OTP haben im Kern ein Gegenstück: Postfach = Event-Port, `init` = Startwert und `(entered?)`, Zeitgeber = `every`, viele Prozesse = `for-each … :key`, Neustart = `reset-when`, Hot Code Loading = Hot-Swap, Verteilung = Replikation der Islands. (4) Umkehrbarkeit: Von B kommt man zu A, ohne ein Programm zu brechen; umgekehrt nicht.

Unabhängig von W5 aufgefallen (zum Abschluss von ND): E19 Regel 9 sagt nur für `Save`, was beim Nachspielen geschieht. E13 verwirft beim Nachrechnen "verspätete Ausgabe"; ob das `send` an Geräte einschließt, steht nirgends (N34.8 sagt es nur für Eingaben). Erledigt durch N19 in `../nd-abschluss.md`, Block 3.

**W9 Übergänge an Bild und Ton (entschieden in der zweiten Fassung).** Frage der Wurzel: Was geschieht an Bild und Ton, wenn etwas wechselt (Fassung, Wert, Szene)? Ausgangslage: v0.2 Leitprinzip 3 ("Werte morphen, Struktur crossfadet"), `xfade` und `switch` als Regions, Bus mit `take`, `(cue :finale (scene-c) :fade 4.0)` "ist ein `take` auf dem Standard-Bus"; Blueprint §6E (harter Schnitt Standard, `:swap (fade 0.5)` wahlweise), §7 ("ein reiner Werte-Unterschied wird zum Morph"); E7 (`xfade` ist Umschreibung, ohne Ziel), E19 Regel 16, B2, W8 (offen: springt oder gleitet eine Wertänderung).

Geprüft und berichtigt gegenüber der ersten Fassung:
- Zwei Uhren für einen Übergang. `xfade` hatte eine eigene Zeit (`:time`). Im Projekt setzt Cue 2 `szene` mit `:fade 8`, das `xfade` in `show.fuga` blendet mit `:time 3.0`. Das Preset morpht 8 s; das Enum springt nach `:snap` (in v0.2 Standard Mitte), die Szene blendet also von Sekunde 4 bis 7. Ein Befund dazu fehlte bisher. In v0.2 gehörte die Dauer dem Cue (Take auf dem Bus); der Korpus hat den Bus durch `xfade` ersetzt und die Verbindung verloren. Mit eigener Uhr gibt es auch kein Überblenden von Hand am Fader (N30.1 fragt, was der halbe Beitrag eines Enums ist).
- `:fade` am Swap hatte zwei Bedeutungen (Literale gleiten, oder der Ausgang blendet), je nachdem, ob der Swap Struktur enthält.
- Es fehlte: der Payload eines ausblendenden Zweigs; Ausgänge für Darsteller (ein gehaltenes Bild stört beim Malen); Wirkungen, die während der Blende in beiden Zweigen geschehen.
- "Zwei Fassungen nie auf einem Ausgang" war zu hart gefasst: Als späterer Zusatz über die Abzweigung des Probelaufs ist echtes Überblenden zweier laufender Fassungen möglich.

Entscheidung:
1. Grundsatz (ersetzt Leitprinzip 3): Ein Übergang gehört dem, der ihn auslöst. Still blendet nichts, außer dem Ton über einen Block.
2. Show-Engine: Controls morphen nach ihren Regeln (Fade des Auslösers, Fader, Release, `:slew`; B2). Vorgabe an NK: Ein Enum-Control im Übergang liefert die Gewichte seiner Fälle, mit derselben Dauer wie die Zahlen daneben. Die Lesart als einfacher Wert springt weiter nach `:snap`.
3. Programm: `xfade` blendet nach Gewichten, die es bekommt, und hat keine eigene Uhr. Ein Zweig rechnet, solange sein Gewicht über 0 liegt; das Ergebnis ist das gewichtete Mittel (`Lerp`); der Payload eines ausblendenden Zweigs wird gehalten; `:inactive :freeze` (Standard) oder `:reset`. Umschreibung auf `if` pro Zweig und `lerp`. `:time t` am `xfade` ist Kurzform für einen Operator der Bibliothek mit Zustand, der aus einem springenden Wert Gewichte macht (jedes Gewicht läuft mit 1/t auf 1, wenn gewählt, sonst auf 0; normiert). Elemente einer Menge blenden über `retain` (E3).
4. Fassung und Werte im Programm: Ein Swap schneidet hart bei T, mit erhaltenem Zustand; Literale springen und gleiten nie. `:fade t` am Swap hat eine Bedeutung: Die Ausgangsstufe hält das letzte Bild und blendet in das laufende (alle Ausgänge außer Rolle `:performer`; Voreinstellung des Hosts je Modus). Ton blendet bei jedem Swap, der eine Klang-Island betrifft, über einen Block (E19 Regel 16, erweitert auf Wertänderungen). Dasselbe gilt für alles, was E19 als denselben Mechanismus führt (Rückfall, Zurückspulen, Nachzügler).
5. Kein stiller Morph: Der Compiler ersetzt eine Überblendung nie durch Interpolation der Argumente.

Entfällt damit: "Strukturwechsel laufen über Crossfade" als Grundsatz; `apply … :fade` als Morph von Pin-Werten (Ersatz: Control, oder Blende am Ausgang); die Automatik "reiner Werte-Unterschied wird zum Morph"; E19 Regel 16 für das Bild in der Fassung "ein Bild über T hinaus".

Vorgaben: an NK (Gewichte von Enum-Controls in der Arbitration, Schreibweise der Lesart, Fader auf Enums nach N30.1, Bus, Übergangsarten, Gewicht im Zweig lesbar für eigene Übergänge und für Beiträge an Controls, Wirkungen in beiden Zweigen nach P.11, Schwelle für kleine Gewichte, Spur einer Timeline auf Gewichten); an NI (wie eine Region nach `:preroll` ins Bild kommt); an NM (`Lerp` für Records mit diskreten Feldern, Verlauf des Gewichts); zum Abschluss von ND (Wortlaut E19 Regel 16, `:fade` und `:quantize` am Swap); an X1 (`switch`); für den Korpus (Projekt auf Gewichte umstellen, `07` behält `:time`; Lint "Cue mit `:fade` setzt ein Enum, das mit eigener Zeit geblendet wird"; Fehlerfall "`xfade` ohne `Lerp`").
