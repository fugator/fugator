---
status: draft
date: 2026-12-20
---
# Gemalte Marionette und geometrische Algebra

Arbeitsdatei, nichts hier ist entschieden. Herkunft: ein Gespräch von Johannes mit Claude am 19. und 20.12.2026 außerhalb des Repositorys. Johannes hat ausgewählt, was davon nach Fugator gehört; der Rest bleibt dort. Geprüft an `main` bei 94117c8.

Dazu gehören:

- `korpus/41-marionette-rig.fuga`, `korpus/41a-marionette-pga.fuga`, `korpus/41b-marionette-klassisch.fuga`
- `korpus/41-befunde.md`: Messung und Befunde M41.1 bis M41.8
- die Python-Referenz, die zeigt, dass 41a und 41b dasselbe rechnen, liegt vorerst außerhalb des Repositorys

## 1 Vorschlag für ein Szenario: die gemalte Marionette

Ob daraus eine volle Seite unter `product/` wird und welche Nummer sie bekommt, entscheidet Johannes.

### Lage

Projection Painting in 3D. Vor der Show wird ein Rig gebaut und in den Proben gewichtet und getestet: starre Glieder, biegsame Teile (Rods), Gelenke mit Grenzen (Knie als Scharnier, Hüfte und Schulter als Kugelgelenk mit Swing und Twist), Fäden zu einem Spielkreuz, Kollision mit Boden und zwischen Gliedern. Das Rig kann ein Zweibeiner sein, ein Vierbeiner, ein Vogel, eine Schlange, ein Baum.

In der Show wird nur noch gezeichnet oder abgespielt. Julia malt aus einer 3D-Perspektive auf eine im Raum platzierte Fläche; die 2D-Punkte werden in den Raum projiziert (Join aus Augpunkt und Bildpunkt, Meet mit der Malebene). Ein Strich bindet sich beim Malen an ein Glied und hängt von da an an ihm. Vorbereitete Zeichnungen entstehen Strich für Strich, im Rhythmus, in dem Julia sie gemalt hat.

### Ablauf

| Zeit | Ereignis | Erwartung |
| --- | --- | --- |
| Probe | Rig laden, Spielkreuz bewegen | die Figur hängt und pendelt; Massen, Grenzen, Steifigkeit und Dämpfung lassen sich ändern, ohne dass sie neu startet |
| Probe | das Rig bekommt ein Glied mehr | die Physik startet neu, die Striche bleiben |
| Probe | Spielkreuz und Striche werden aufgezeichnet | daraus werden vorbereitete Zeichnungen und Regressionstests |
| Show | Julia malt auf die Fläche am Arm | der Strich hängt am Arm, auch während die Figur schwingt; er läuft schon mit, bevor er fertig ist |
| Show | eine vorbereitete Zeichnung per Cue | sie entsteht Strich für Strich in Julias Rhythmus, auf der bewegten Figur |
| Show | das Knie wird überstreckt | das Gelenk hält weich an der Grenze |
| Show | Panik | die Figur springt in die Ruhepose, die Striche bleiben |
| | dieselben Eingaben noch einmal, auf demselben Rechner | dieselbe Bewegung bis aufs Bit |

### Wie es sich in Fuga schreibt (nach Korpus 41)

- Die Physik läuft auf der CPU in einer `:exact`-Island mit festem Takt (240 Hz, Substeps über `iterate`). Das erzwingt [[GPU-32]], und es passt: Eine Marionette hat wenige Dutzend Körper. Dafür ist die Physik deterministisch, journalisiert, im Cluster repliziert und in der Probe nachspielbar.
- Die Körper sind eine Liste im `prev`; der Solver ist ein `fold` über die Gelenke (Gauss-Seidel in Listenreihenfolge); Gelenkarten sind Fälle eines Enums.
- Striche liegen in derselben Island, damit sie gegen die Pose desselben Takts binden (L = M̃ · S).
- Die GPU verformt nur, ohne Zustand: im Zeichen-Slot der Weltmotor des Glieds mal der lokale Motor je Sample.
- Das Rig ist ein Wert, in der Show gesperrt; Striche lesen die Motoren und schreiben nie zurück. Massen gehören dem Rig, nicht den Strichen.
- Notbremse ist `reset-when`; eine Zelle nimmt kein NaN an.
- Für Striche: Lage als Spline in der Malebene fitten, Orientierung aus Tangente und Normale der Ebene, der Motor entsteht erst bei der Auswertung. Interpolation in SE(3) würde die gezeichnete Linie auf Schraubenbahnen verzerren.

## 2 Lücken, die das Szenario findet

Je Punkt das Paket, zu dem er gehört. Fragen ohne Nummer; die vergibt, wer sie anlegt.

| Lücke | Paket |
| --- | --- |
| `at!` und `set-at` sind nicht spezifiziert; der Solver braucht sie auf der CPU (wie das Seil in `33`). Ob `at` in einem GPU-Körper auf eine hochgeladene Liste erlaubt ist, ist offen; weiches Blending über Gelenke je Eckpunkt braucht es. | Bibliothek Teil 2 |
| Hochladen „bei Änderung“ gilt je Wert. Ändern sich je Takt nur die Daten der Instanzen und nicht die Kurven darin, müssen deren Buffer bleiben, sonst lädt jeder Takt alle Striche neu. | Bibliothek, Engine (verwandt N25.1) |
| Skelett und Hierarchie von Transformationen: N25.5 nennt sie „vermutlich nötig“, das Szenario braucht sie. Auf der CPU geht es als `fold` in topologischer Ordnung mit `at!`. | NM |
| Vec3 hat kein `cross`; Quaternionen gibt es nicht. | Bibliothek Teil 1 |
| `PenSample` hat keine Zeit je Sample; ohne sie gibt es keinen Rhythmus beim Abspielen. | NG |
| Aufgezeichnete Eingänge als Quelle und das Drehbuch eines Trockenlaufs: beides braucht die Probe. Das Journal der `:exact`-Island enthält die Eingaben schon. | NG, NM |
| `draw-tubes` als nativer Operator; Mesh-Shader sind Sache der Engine. | NJ (`defnative`) |
| `:exact` mit Fließkomma im Cluster setzt dieselbe Binary auf derselben Architektur voraus. | Angaben zum Venue |
| Große Rigs (ein Baum mit tausenden Ästen) passen nicht auf die CPU und auf der GPU nicht in `:exact`. Dann nicht exakt oder native Physik, ohne Determinismus und Nachspielen. | NC |

## 3 Vorschläge an NJ zur geometrischen Algebra

Aus der Messung in `41-befunde.md`: PGA spart im Solver etwa ein Fünftel der Zeilen und eine Korrekturfunktion, braucht aber 25 Namen mehr von außen und hatte beim Schreiben vier Fehler (drei Vorzeichen der Bibliothek, eine Verwechslung von Rate und Linie), die klassische Fassung keinen. Für die Physik allein lohnt sich GA kaum.

Der größere Wert liegt im Editor: Mit Werkzeugen für Verbinden, Schneiden, Spiegeln, Projizieren und „Bewegung von A nach B“ lässt sich viel konstruieren, ohne die Algebra zu verstehen. Ergebnisse haben keine Sonderfälle (parallele Ebenen schneiden sich in einer idealen Linie), jedes Element ist zugleich Transformation (zwei Spiegel ergeben eine Drehung), jedes Zwischenergebnis ist zeichenbar. Der Graph ist dann das Konstruktionsprotokoll. Das ist eine Vermutung, noch nicht gemessen.

Vorschläge:

1. GA als Bibliothek, nicht als Voraussetzung der Sprache.
2. Ein Generator mit der Signatur als Parameter statt `pga-gen`: 3D-PGA zuerst, weitere Algebren ohne neues Werkzeug. Eigene Typen je Algebra; Einbettungen (`lift`, `drop`) mit erzeugt.
3. `Rate` und `Line` als eigene Typen (M41.2).
4. Die Vorzeichen der erzeugten Bibliothek mit Tests festlegen (M41.8).
5. NR-41: Für 41a reicht ein Typparameter je Interface (`sandwich` über Punkt und Linie, `scale` für Zahl mal Element). Offen bleibt nur, ob `*` zugleich Motor mal Motor und Zahl mal Rate heißen darf.
6. Werkzeuge zum Konstruieren im Editor mitdenken; prüfen ließe es sich an einem Korpusprogramm (etwa ein Kaleidoskop aus Spiegeln und gemalten Strichen, mit PGA und klassisch).

## 4 Merkposten, bewusst nicht weitergereicht

Nur damit sie nicht verloren gehen; kein Auftrag.

- 2D-CGA auf der Malebene: Kreise und Bögen als Elemente, Fitten eines Kreises linear, Inversion.
- Elliptische und hyperbolische PGA: dieselben Koordinaten mit e₀² = κ; κ als Regler zwischen Kugel, Ebene und hyperbolischem Raum.
- STA: Striche mit Zeit als Weltkurven; Abspielen als Schnitt mit einer gekippten Ebene „jetzt“.
- Inferenz (Hand-Tracking als Spielkreuz) als nativer Baustein mit NPU oder GPU als Backend.

## Nachtrag vom 20.12.2026: die Lücken aus Abschnitt 2 am Stand von `main`

Beim Einchecken je Lücke gesucht, ob eine Frage oder eine Regel sie schon trägt (an `main` bei 94117c8). Die Abschnitte 1 bis 4 stehen, wie Johannes sie ausgewählt hat. Nichts hier ist entschieden.

| Lücke | Was es schon gibt | Ergebnis |
| --- | --- | --- |
| `at!`, `set-at`, `at` im GPU-Körper | `kern.md` 10.3, Gruppe NM: „Formen mit `!`“, „`at` mit Randregel (`:edge :wrap`, `:clamp`)“; `packages/bibliothek-1.md`, „Nicht in diesem Paket“: `at!` und `last!` ins Paket Fehler, `at` mit Randregel und `set-at` in Teil 2; `packages/sammlungen.md` gibt `at!` und `set-at` an NM; an `at!` hält das Modell am Kasten `library` an ([[PURE-18]]). Im GPU-Körper: [[GPU-42]] („In einem GPU-Körper ist eine Liste, deren Länge der Text nicht zeigt, nur über `(bounded liste n)` lesbar.“), [[NR-85]] fragt genau den Fall von `rig.bodies`, ein Listenfeld eines Records unter `bounded`, und [[NR-54]], wann eine Länge feststeht; `kern.md` 10.3, Gruppe NE: „nichts scheitert in einem GPU-Körper“ | getragen, keine neue Frage |
| Hochladen nur der geänderten Teile | `kern.md` 6.4 Nr. 1 (E12): Geometrie „wird nur bei anderem Wert neu hochgeladen (E12); seit NF Schritt 3 gilt das für jede Sammlung und jedes Bild, die von der CPU auf die GPU gehen (7 Nummer 14)“; E12, zitiert in `packages/zeichnen-in-3d.md` (Pull Request 282) unter „Was schon gilt“: „Instanzen: Liste (Felder fester Größe werden hochgeladen)“; [[INCR-07]]. Eine Kurve ist danach ein Wert für sich, und mit den Instanzen gehen nur ihre Felder fester Größe; ausdrücklich sagt keiner der Sätze, dass eine unveränderte Kurve in einer geänderten Liste stehen bleibt. Das Hochladen kennt das Modell nicht (Kasten `uploads` in [[71-incremental]]) | getragen in der Richtung; die Sätze kommen mit den Paketen zum Zeichnen |
| Skelett, Hierarchie von Transformationen | N25.5 in `korpus/befunde.md`, Gruppe NM; keine Frage, keine Regel | neue Frage [[NR-101]] |
| `cross`, Quaternionen | [[LIB-30]] bis [[LIB-39]] ohne beides; `packages/bibliothek-1.md` nennt nur `rotate` und `rotate-uv` für Teil 2 | neue Frage [[NR-102]] |
| Zeit je `PenSample` | [[SRC-04]] (ohne Zeit), [[SRC-05]] (Stücke kommen je in ihrem Tick); Paket „Gemälde und Animation“ nach Zeichnen in 3D | neue Frage [[NR-103]] |
| aufgezeichnete Eingänge, Drehbuch eines Trockenlaufs | `kern.md` 10.3, Gruppe NG: „aufgezeichnete Eingänge als Quelle“ (NE 8.1), „`record` am Gerät oder Stream“ (NE 8.2); Gruppe NM: „das Drehbuch eines Trockenlaufs (Schritte mit Zeit oder Bedingung, Anfang frisch oder aus einem Stand, …)“ (NE 8.2); `packages/quellen-und-drehbuch.md` führt „aufgezeichnete Eingänge; `record`“ unter „Nicht in diesem Paket“. Das Drehbuch eines Beispiels ([[ADR-0091]]) gilt nur für Beispiele | getragen als offene Punkte von NG und NM, keine neue Frage |
| `draw-tubes` nativ | E12: „`draw-strokes`, `draw-lines`, `draw-text`, `render` nativ mit demselben Slot-Vertrag“; im Paket „Zeichnen in 3D“ (Pull Request 282) ist ein Strich eine Röhre im Raum, gezeichnet von `draw-strokes`; `defnative` ist die Gruppe NJ und im Modell keine Form ([[52-defop]]) | getragen, keine neue Frage |
| `:exact` mit Fließkomma im Cluster | [[AN-02]]: „Dieselbe Rechnung ergibt auf der CPU dasselbe Bit, auf einem Rechner und für `:exact` zwischen Rechnern. Die Engine muss dafür selbst etwas tun (feste Rundung, keine Wege, die am Prozessor hängen, keine Reihenfolge, die an Threads hängt); der Rest ist Annahme über Prozessor und Compiler“; [[NR-77]] fragt, welche Bits `sin` und die anderen Funktionen geben, die 41 benutzt | getragen; [[AN-02]] verlangt mehr als dieselbe Binary, nämlich Bits, die die Engine selbst festlegt |
| große Rigs | [[GPU-32]] (GPU-Zustand in einer `:exact`-Island ist ein Fehler), [[ZS-10]] („auf der GPU so genau, wie zwei Rechner übereinstimmen“); `kern.md` 10.3, Gruppe NJ: „nativer Zustand in einer `:exact`-Island braucht einen Snapshot“, Angaben an `defnative` wie `:deterministic` und `:snapshot` | Folge entschiedener Sätze, keine Lücke im Text; native Physik ist ein offener Punkt von NJ |

## Nachtrag vom 20.12.2026, 11:19 UTC: was das Modell zu 41a und 41b sagt

41a und 41b kamen um 11:13 UTC vollständig; die drei anderen Dateien stimmen mit dieser Fassung überein. `fuga_check.py` aus `probe/v2` meldet für sie nichts Neues: Neun Namen sind in beiden Fassungen definiert (`inertia`, `world`, `along`, `between`, `link`, `fall`, `settle`, `substep`, `at-rest`), und es gibt 19 Köpfe ohne Signatur mehr. `python model/spec.py run` gibt beiden Programmen, zusammen mit dem Rig wie im Treiber des Korpus, Befunde nach entschiedenen Regeln:

| Befund | Stelle | Regel |
| --- | --- | --- |
| `1e-12` ist keine Zahl und steht nicht, wo eine Deklaration es liest (`E-BLATT-01`) | 41a Zeilen 60, 65, 78; 41b Zeilen 66, 88, 99 | [[READ-20]] |
| `(* h (+ i 1))`: Der Index von `iterate` ist ein `Int` ([[COLL-39]]), `h` ein `Float` (`E-TYP-09`) | 41a Zeile 127; 41b Zeile 148 | [[NUM-05]] |
| Das Modul `korpus.pga-gen` gibt es nicht (`E-MODUL-01`), wie in `22-pga.fuga` | 41a Zeile 9 | [[MOD-46]] |

So, wie sie gegeben sind, bestünden die beiden Programme den Treiber des Korpus nicht: Ein Programm bekommt dort keinen Fehler, außer eine entschiedene Entscheidung erwartet ihn unter `expects` ([[ADR-0037]]). Wo sie liegen, entscheidet Johannes.

## Nachtrag vom 20.12.2026, 11:21 UTC: wo 41a und 41b liegen

Johannes hat am 20.12.2026 um 11:21:12 UTC auf einer Karte „Wie gegeben, außerhalb des Korpus“ gewählt. 41a und 41b liegen deshalb unverändert unter `marionette-ga/`, wo der Treiber des Korpus nicht liest; das Modell prüft sie nicht mit. Das Rig bleibt in `korpus/`, denn es bekommt keinen Fehler. Die Pfade `korpus/41a-marionette-pga.fuga` und `korpus/41b-marionette-klassisch.fuga` oben unter „Dazu gehören“ bleiben, wie Johannes sie geschrieben hat.

## Nachtrag vom 21.12.2026, 14:20 UTC: am Stand von `main` bei 91d0ef9

Der erste Nachtrag ist an 94117c8 geschrieben. Seitdem sind [[ADR-0092]] und [[ADR-0094]] („Zeichnen in 3D“, Pull Request 282) entschieden, und die Durchsicht des Pull Requests fand eine Zeile, die nicht stimmt. Was sich an seiner Tabelle ändert:

- `at!`, `set-at`, `at` im GPU-Körper: [[NR-85]] fragt nicht den Fall von 41. 41 liest `rig.bodies` nur auf der CPU (41a Zeilen 126 und 135, 41b Zeilen 147 und 154); sein GPU-Slot liest nur Felder der Instanz. Weiches Blending je Eckpunkt läse eine Liste aus einem Port je Index; das tragen [[GPU-42]] und `at` mit Randregel (Gruppe NM), nicht [[NR-85]], das nach dem Listenfeld eines Records unter `bounded` fragt. Das Ergebnis bleibt: getragen.
- Hochladen nur der geänderten Teile: [[ADR-0094]] bringt keinen Satz über das Hochladen und sagt das zu `kern.md` 6.4 Nr. 1 selbst: „gesetzter Text und das Hochladen nur bei anderem Wert fehlen“. Die Lücke bleibt in der Richtung getragen und wartet auf ein späteres Paket.
- `cross`, Quaternionen: [[CAM-06]] rechnet schon mit dem Kreuzprodukt, als Satz der Kamera und nicht als Operator der Bibliothek; [[NR-102]] nennt es.
- `draw-tubes` nativ: Was die Tabelle als Dokument des Pull Requests 282 nennt, ist nun [[ADR-0094]].
- [[NR-101]] und [[NR-103]] nennen [[ADR-0094]]: Gruppen im Raum und vorbereitete Bilder kommen in das Paket „Gemälde und Animation“, was der Stift liefert, in das Paket Geräte und Ausgänge.
