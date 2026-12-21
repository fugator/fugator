# Zeichnen in 3D: Fragen zum Entscheiden

Paket Zeichnen in 3D, [Issue #281](https://github.com/fugator/fugator/issues/281). Stand vor der ersten Karte: 19.12.2026, geprüft an `main` bei 57aa236 und an den offenen Pull Requests 221, 247 und 280 (dort am Commit 80d7808). Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Am 19.12.2026 hast du im Paket „Kurve, Id und Zufall“ (PR 280) auf die Karte zu den Breiten in Worten geantwortet: „Breite des Pinsels sollte in Koordinationsystem des Raumes ... Der Strich ist ein 3D Tube gemessen werden“, dann „3D-Welt mit Kamera“ gewählt und „Teilen, Id/Zufall zuerst“. Um 12:46 UTC hast du das Bild konkretisiert: Punkte, Farben und Dicken vom Tablett, in den Raum projiziert und zu einer Bezier-Kurve gefittet, auch für Farbe und Dicke; gespeichert wird nur die Kurve; Gemälde aus vielen Kurven, Gruppen von Gemälden, Animationen als Kurven. Dieses Paket bringt den Strich im Raum: die Kurve als Bezier-Kurve, deren Eckpunkte auch Farbe und Dicke tragen können, `Mesh`, `draw` und `draw-strokes` in einer Welt mit drei Achsen, die eine Kamera auf das Ziel abbildet. Ein Strich ist eine Röhre um seine Kurve; seine Breite ist ihr Durchmesser in Einheiten der Welt, und weiter weg ist er dünner. Gemälde, Gruppen und Animation kommen unter meiner Empfehlung in ein eigenes Paket danach (Karte zum Zuschnitt im Thread, 19.12.2026).
2. Sieben Karten. Neu sind **K7**: was `draw` zeigt, wenn das Programm keine Kamera nennt (SZ-16 nennt keine); **K8**: ob eine Röhre flach in ihrer Farbe erscheint oder beleuchtet wie ein Rohr; **K9**: wer oben liegt, wo sich zwei Striche kreuzen. Aus PR 280 kommen mit ihren Nummern **K2** (wie ein Strich ein Pixel deckt), **K3** (ob die Stücke eines Strichs mit derselben Id ein Strich sind), **K4** (woher `draw-strokes` Kurve, Breite und Farbe nimmt) und **K5** (wo die Slots je Strich rechnen). Bei K3 empfehle ich B, bei den anderen sechs A.
3. Unter den Empfehlungen läuft SZ-16, wie es dasteht. Die Leinwand-Kamera blickt senkrecht auf die Ebene z = 0, eine Lage `Vec2` liegt in dieser Ebene, die Höhe des Bildes ist eine Einheit, und jeder Strich liegt unter dem Stift. Ein Strich der Breite 0.004 ist an der Wand mit 1920 × 1080 4,3 Pixel breit und am Display mit 2560 × 1440 5,8, und rund ist er auf jedem Seitenverhältnis.
4. Ohne Karte entscheidet dein Merge: die Welt selbst (F10), die Form der Kurve (F15: kubische Bezier-Stücke, wie du schreibst), Farbe und Dicke entlang der Kurve (F16), wer fittet (F17: weiter der Stift, wie SZ-16 schreibt; das ist unter K7 A dasselbe wie im Raum zu fitten), drei Konflikte mit entschiedenem Text (F3: das Modell rechnet die Pixel; F9: der Treffertest kommt später; F14: [[RASTER-12]] gilt bei `draw` für das Ziel, nicht für die Lagen), 18 kleine Fragen, 2 Fragen an die Werkzeuge, 10 Folgerungen, 56 neue Sätze und 7 neue Codes.
5. Gebaut wird nach PR 280, denn die Röhren brauchen dessen `Curve`. Eine neue Frage braucht das Paket nicht.

## Worum es geht

**Umfang.** `kern.md` 6.4 Nr. 2 (`draw`) und Nr. 4 (der Raum), E12 mit `:depth` und `:camera`, und was die Stufen J2 und J3 von SZ-16 vom Zeichnen brauchen (`plan-durchsicht-2026-12-15.md` 1.3: „J2 | `main` ist bestimmt bis auf die Pixel: was `main` an `draw-strokes` gibt, mit `smoothstep`, `noise2`, `shift-hue`, `fade` und den Delegates“; „J3 | Das Bild ist bestimmt, auf das Bit, und der Prüfer prüft Deklarationen und Show“). Was hierher kommt, sagt der Nachtrag vom 19.12.2026, 12:20 UTC im Dokument von PR 280: „`Mesh`, `draw` und `draw-strokes`; F2 mit K2, F3, F4 mit K3, F5 mit K4, F6 mit K5 und F9; N5 und N7 bis N36 außer N25; P2, P4 bis P10 und P17; T3; Z3, Z5, Z7 für die Breiten und Z9; die Codes `E-ZEICHNEN-02` bis `E-ZEICHNEN-05`. Dort stehen sie unter der Antwort auf K1: Lage und Breite in einer 3D-Welt, die eine Kamera abbildet.“ Dazu kommen die Welt und die Kamera selbst. Dein Bild vom 19.12.2026, 12:46:34 UTC, im Wortlaut: „Der Tablet Input ist eine Reihe von Punkten, Farben und Dicken. Dieser wird in den Raum projiziert und dann mittels CurveFit in eine Bezier Curve gefittet .... Jeweils auch für Farbe und Dicke.  Gespeichert wird nur die Curve. Die Gemälde ... Viele Curven im Raum können dann in 3D platziert skaliert animiert werden. Eine Show enthält wiederum viele Gemälde die wiederum auch in Gruppen zusammengefasst sind und auch Über die Gruppen animiert werden. Animationen sind auch Bezierkurven. Die auch aus realtimeInput gefitted werden. Wird eine Show abgespielt laufen im Prinzip nur die Curven“. Daraus bringt dieses Paket den Strich: die Form der Kurve, Farbe und Dicke entlang der Kurve und wie der Strich im Raum gezeichnet wird. Gibt PR 280 die Form der Kurve hierher (seine Karte „Bringt PR 280 nur den Kurven-Wert, und Bezier kommt mit 3D?“, empfohlen A), kommen von dort auch der Satz über die Eckpunkte einer Kurve (dort N2) und die Frage nach der Form zwischen den Punkten (dort P1). Was dort F2 bis F6 und F9 hieß, heißt hier gleich; die neuen Punkte zählen ab F10 weiter, die neuen Karten ab K7, damit keine Nummer in beiden Paketen etwas anderes meint.

**Was es nicht bringt.** Gemälde und Gruppen, die man im Raum platziert, skaliert und animiert, Animationskurven, und `fit-curve` für Live-Eingabe gehören unter meiner Empfehlung zu einem Paket „Gemälde und Animation“ danach, mit einem neuen Szenario aus deinem Bild; für sie gibt es noch kein Programm, an dem man eine Karte spüren könnte. Dazu `render` mit Szenen, Licht und Material (25-szene3d, 28-ledraum), Volumen (17-rauch), Kameras der Bibliothek wie `orbit-camera` und `camera-ray`, eine Kamera ohne Perspektive, gesetzten Text, die übrigen Zeichen-Operatoren der Bibliothek und den Treffertest. Der Abschnitt „Nicht in diesem Paket“ nennt jedes mit seinem Ort. Was hier über Welt, Kamera, Deckung, Felder und Slots steht (K7, K8, K2, K4, K5), gilt für jene Operatoren mit, wenn sie kommen.

**Stand.** Auf `main` bei 57aa236 kennt das Modell weder Geometrie noch `draw`: An `draw-strokes` hält es wie an jedem Namen, den es nicht kennt ([[20-expressions]]). `Curve` bringt PR 280; bis zu dessen Merge sind seine Sätze, auf die dieses Paket baut (dort N1, N3, N4 und N6), vorgeschlagen und nicht entschieden; N2 kommt unter seiner Karte A hierher (N49). Von `kern.md` 6.4 zählt `python model/spec.py sources` heute keinen Satz; Nr. 3 und Nr. 4 zählen mit PR 221 über [[RASTER-53]], [[RASTER-12]] und [[RASTER-13]], Nr. 1 mit PR 280.

**So liest du es.** Nach [[ADR-0079]] bekommt eine Karte nur, was man beim Schreiben oder auf der Bühne spürt, an einem Programm eines Szenarios oder des Korpus, oder was du verlangst. Alle sieben Karten spürt man an SZ-16, K7 auch an 24-delegates und 36-bedienung. Zu jedem Satz stehen Beispiele mit ihrem Ergebnis. Das Modell kennt nichts davon: Die Deckungen hat ein kleines Skript gerechnet, das nur die Sätze nachrechnet (es liegt nicht im Repository), den Rest habe ich von Hand gerechnet. „Hält an“ heißt: Das Modell bestimmt nichts. Ein Raster schreibe ich als Tabelle der Deckung je Texel, Zeile für Zeile, die oberste zuerst ([[RASTER-13]]); `B × H` heißt Breite mal Höhe des Ziels in Texeln. Ein gerades Stück von `a` nach `b` schreibe ich als Bezier-Stück mit den Griffen auf den Ankern, `(curve [a a b b])` (F15).

**Zusagen.** [[GPU-16]] („Eine Rechnung auf der GPU bedeutet dieselbe Rechnung auf der CPU, Texel für Texel und Element für Element.“) und [[AN-03]] gelten für die GPU-Slots von `draw` und für die Deckung unverändert (F3). [[ZS-10]] (Noch einmal gleich) hält, weil Kamera und Röhren an nichts hängen als an ihren Argumenten. Die fünf Gesetze [[ZS-20]] bis [[ZS-24]] berührt das Paket nicht.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Art | Karte | warum |
| --- | --- | --- | --- |
| F10 Die Welt | Wurzel | keine | kein Programm eines Szenarios oder des Korpus sieht unter einer anderen Antwort anders aus, als K7 es festlegt (ADR-0079 Satz 4) |
| F11 Was `draw` ohne Kamera zeigt | Wurzel; berührt [[RASTER-12]] (F14) | **K7** | beim Schreiben: SZ-16 läuft oder bekommt einen Fehler; auf der Wand: 24-delegates zieht seinen Kreis durch die Mitte oder durch das obere Viertel |
| F12 Wie eine Röhre aussieht | Wurzel | **K8** | auf der Wand von SZ-16: eine flache Farbe oder ein Rohr mit dunkleren Rändern |
| F13 Wer oben liegt, wo Striche sich kreuzen | Wurzel; liest E12 „Tiefe gehört zum Ziel“ | **K9** | auf der Wand von SZ-16: Kreuzen sich zwei Striche verschiedener Farbe, liegt der spätere oben, oder sie durchdringen sich |
| F2 Wie eine Form ein Texel deckt | Wurzel | **K2** | auf der Wand: ein schräger Strich hat Treppen oder eine weiche Kante |
| F3 Die Pixel von `draw` rechnet das Modell | Konflikt mit E12 („Golden Images mit Toleranz“) | keine | man sieht es nicht; es entscheidet, ob es J3 gibt (Satz 4) |
| F4 Die Stücke eines Strichs | Wurzel | **K3** | auf der Wand von SZ-16 in Cue 3: an jeder Naht ein dichterer Punkt, oder keiner |
| F5 Was ein Zeichen-Operator von einem Element liest | Wurzel; offen seit E12 („S10“) | **K4** | beim Schreiben: SZ-16 läuft, wie es dasteht, oder bekommt einen Fehler |
| F6 Auf welcher Ebene die Slots von `draw-strokes` rechnen | Wurzel; berührt `kern.md` 9.2 und [[GPU-28]] | **K5** | beim Schreiben: SZ-16 Zeile 58 liest `s.born`, eine `ShowTime`; auf der GPU ein Fehler |
| F9 Der Treffertest kommt später | Konflikt mit deiner Karte F6 bei [[ADR-0058]] | keine | kein Programm testet einen Treffer (Satz 4) |
| F14 [[RASTER-12]] gilt bei `draw` für das Ziel | Konflikt: verengt entschiedenen Text | keine | was man davon sieht, entscheidet K7 (Satz 4) |
| F15 Die Form der Kurve | Wurzel | keine | deine Worte („Bezier Curve“) geben die Antwort; kein Programm schreibt eine Kurve mit wenigen Punkten von Hand (Satz 4) |
| F16 Farbe und Dicke entlang der Kurve | Wurzel | keine | SZ-16 läuft unter der Empfehlung, wie es dasteht; kein Programm gibt heute Farbe oder Dicke je Punkt (Satz 4) |
| F17 Wer fittet | Wurzel; weicht in der Reihenfolge von deinen Worten ab | keine | unter K7 A ist das Ergebnis dasselbe Bild (Satz 4) |
| P1 bis P18 | kleine Fragen | keine | folgen entschiedenem Text oder einem Vorbild; kein Programm trennt ihre Antworten |
| T1, T2 | Fragen an die Werkzeuge | keine | sagen nichts über Fuga |
| Z1 bis Z10 | Folgerungen | keine | folgen aus entschiedenem Text und den Antworten |

Die Karten kämen in dieser Folge: K7, K8, K9, K2, K3, K4, K5. Willst du zu einem Punkt ohne Karte eine, bekommt er eine (ADR-0079 Satz 5).

## Was schon gilt

| Was gilt | Quelle | Regeln |
| --- | --- | --- |
| „`draw` ist ein eingebauter Operator: Instanzen aus Liste, Pool, `Seq` oder den Texeln eines Rasters; Slots sind Delegates mit Ebene; `:into` zeichnet auf ein vorhandenes Ziel; Mischen `:over`, `:add`, `:max`, `:replace`. `generate` holt, `draw` schreibt (E12).“ | `kern.md` 6.4 Nr. 2 | keine |
| „Offen: der Koordinatenraum für 2D (E12).“ | `kern.md` 6.4 Nr. 4 | für Lagen beantwortet mit [[RASTER-12]] und [[RASTER-13]] (Karte F5 von [[ADR-0058]]) |
| „Geometrie (Kurve, Mesh, gesetzter Text) ist ein unveränderlicher Wert wechselnder Größe. Er entsteht auf der CPU oder in einem nativen Operator auf der GPU, wird nur bei anderem Wert neu hochgeladen und ist in Delegates nie lesbar. Der Typ nennt den Eckpunkt: `(Mesh V)`, `(Curve S)`.“ | E12 (`korpus/befunde.md`, Gruppe NC, entschieden am 30.11.2026) | [[GPU-39]]; für `Curve` PR 280 |
| „`draw` ist ein eingebauter Operator (keine Kernform): `(draw mesh :instances xs :size s \| :into ziel :vertex (fn [v i] …) :fragment (fn [f i] …) :blend … :order … :depth … :camera …)`. `generate` holt, `draw` schreibt.“ | E12 | keine |
| „Instanzen: Liste (Felder fester Größe werden hochgeladen), Pool, `Seq` oder die Texel eines Rasters. Ohne Instanzen bleiben die Delegates zweistellig.“; „Slots sind Delegates mit Ebene: Instanz auf der CPU, Instanz auf der GPU, Eckpunkt, Pixel. GPU-Slots müssen GPU-fähig sein und sehen nur Felder fester Größe.“; „Das Ergebnis von `:vertex` (Position plus weitere Felder) kommt in `:fragment` interpoliert an. Liefert `:fragment` einen Record, entsteht ein Record aus Rastern.“ | E12 | teils [[GPU-05]], [[PURE-11]] |
| „`:into` zeichnet auf ein vorhandenes Ziel (an Ort und Stelle, wenn es sonst niemand hält). Tiefe gehört zum Ziel (Record aus Farbe und Tiefe). Mehrere `draw` nacheinander auf dasselbe Ziel werden ein Pass.“ | E12 | keine |
| „Mischen `:over`, `:add`, `:max`, `:replace`; Reihenfolge der Sammlung oder `:order`. Nur auf oberster Ebene.“ | E12 | [[GPU-07]] sagt, was oberste Ebene heißt |
| „Bibliothek: `draw-points`, `draw-instances`, `draw-cards` in Fuga über `draw`; `draw-strokes`, `draw-lines`, `draw-text`, `render` nativ mit demselben Slot-Vertrag.“ | E12 | keine |
| „Treffertest: auf der CPU für Geometrie-Werte (ungenau bei Verformung im Delegate), sonst ID-Raster mit Readback.“ | E12 | keine (F9) |
| „Prüfung: für `draw` ist die Referenz der nicht optimierte Pfad auf lavapipe, dazu Golden Images mit Toleranz. "CPU gegen GPU" gilt für `generate`, Lifting und Pools.“ | E12 | keine (F3) |
| „Offen als eigene Entscheidung: Koordinatenraum für 2D (0 bis 1 in beiden Richtungen oder Höhe als Einheit). Offen: S10, Zeichen-Operator verlangt "Record mit Feld `curve`".“ | E12 | F11, F5 |
| „In 2D geht der Raum von `generate`, `sample` und `draw` in beiden Richtungen von 0 bis 1; `(0, 0)` ist die äußere Ecke des Texels, dessen `p.px` (0, 0) ist, und `x` und `y` wachsen mit `p.px.x` und `p.px.y`.“ | ADR-0058, Karte F5 | [[RASTER-12]] (F14) |
| „Die Zeile eines Rasters mit `p.px.y` gleich 0 liegt an einem Ausgang oben.“ | ADR-0058, Karte F5 | [[RASTER-13]] |
| „GPU-Körper sind der Delegate von `generate`, Texel-Operatoren beim Lifting, die GPU-Slots von `draw`, der Körper eines `for-each` über einen GPU-Pool und der Körper eines `defop` mit der Zusage `:gpu`.“ | W7 Regel 1 | [[GPU-05]] |
| „Wo eine Regel über Raster und GPU „oberste Ebene“ sagt, ist jede Stelle außerhalb eines GPU-Körpers gemeint.“ | ADR-0058 | [[GPU-07]] |
| „Eine Rechnung auf der GPU bedeutet dieselbe Rechnung auf der CPU, Texel für Texel und Element für Element.“ | ADR-0058, Karte F1 | [[GPU-16]], dazu [[AN-03]] |
| „Was in einem GPU-Körper nicht lesbar ist (Listen, Geometrie; `kern.md` 9.2), ist auch eingefangen ein Fehler.“ | NF Schritt 1 | [[GPU-24]] |
| „Ein Feld wechselnder Größe im GPU-Delegate zu lesen ist ein Fehler.“ und „Geometrie im Delegate zu lesen ist ein Fehler.“; in `kern.md` 9.2 die Zeile „\| Feld wechselnder Größe im GPU-Delegate lesen \| nur Felder fester Größe \| E12 \| E-GPU-03 (F17) \|“ | ADR-0058; `kern.md` 9.2 | [[GPU-28]], [[GPU-39]] |
| „Das Format eines Rasters folgt seinem Texel-Typ: `Color` 16 Bit Float, sonstige Floats 32 Bit, `Int` und Enum 32 Bit Integer, `Bool` 8 Bit, und `:format` überschreibt es.“ | E9 Regel 15 | [[RASTER-50]] |
| „Die Bibliothek hat die Typen `Vec2` und `Vec3` mit Komponenten vom Typ `Float` und `IVec2` und `IVec3` mit Komponenten vom Typ `Int`.“ | Bibliothek Teil 1 | [[LIB-30]] |
| „Für die vier Grundrechenarten legt [[NUM-11]] auf der CPU jedes Bit fest. Für `sin`, `exp`, `pow` und die anderen Funktionen der Bibliothek mit `Float` sagt kein entschiedener Text, welches Bit herauskommt.“ | offene Frage | [[NR-77]] (P9) |
| „Das Modul `input` der Bibliothek hat die Records `PenSample` mit `pos`, `pressure` und `tilt`, `PenStroke` mit `id`, `curve` und `width` …“; „Während der Stift zeichnet, liefert `Pen` jedes fest gewordene Stück eines Strichs als `(Committed s)`, alle Stücke eines Strichs mit derselben `StrokeId`.“ | Quellen und Drehbuch ([[ADR-0090]]) | [[SRC-04]], [[SRC-05]] |
| „draw, Geometrie und Treffertest kommen mit den Kurven in ein eigenes Paket. Hier bleiben die GPU-Slots als Ort, E-GPU-03, der Raum, Color und W03.“ | ADR-0058, Karte F6 „A: Später, mit den Kurven“ | |
| Deine Antworten in PR 280 am 19.12.2026: auf K1 in Worten „Breite des Pinsels sollte in Koordinationsystem des Raumes ... Der Strich ist ein 3D Tube gemessen werden“ (12:12:45 UTC); auf die Nachfrage „3D-Welt mit Kamera“ (12:14:56 UTC), auf der Karte mit der Folge „Striche sind Tuben im 3D-Raum und werden mit Abstand dünner. draw-strokes wartet aufs Paket 3D, SZ-16 kommt erst später zu J2/J3.“; „Teilen, Id/Zufall zuerst“ (12:16:25 UTC) | PR 280, Abschnitt „Cards“ und Nachtrag vom 19.12.2026, 12:20 UTC | entschieden erst mit deinem Merge von PR 280 |
| In PR 280 vorgeschlagen: „Eine Kurve ist ein unveränderlicher Wert wechselnder Größe; ihr Typ nennt den Eckpunkt: `(Curve S)`.“; „Eine Geometrie weiterzugeben, in eine Bindung, ein Feld, eine Sammlung oder als Ergebnis, ist kein Lesen; lesen heißt, aus ihr etwas zu rechnen.“ (K6 A, 12:31:00 UTC); unter seiner Karte A auch „`Curve` ohne den Typ des Eckpunkts ist `E-ZEICHNEN-01`.“ und „`(curve xs)` ist die Kurve aus den Eckpunkten der Liste `xs` in ihrer Reihenfolge.“ Den Satz über die erlaubten Eckpunkte (dort N2) und die Frage nach der Form (dort P1) gibt PR 280 unter A hierher. | PR 280, N1, N3, N4, N6; Nachricht seines Threads vom 19.12.2026, 12:53 UTC | |
| Dein Bild vom 19.12.2026, 12:46:34 UTC, im Wortlaut unter „Umfang“; dazu die Karte in PR 280 „Bringt PR 280 nur den Kurven-Wert, und Bezier kommt mit 3D?“ (empfohlen A, noch offen) und meine Karte zum Zuschnitt (empfohlen: Gemälde und Animation als eigenes Paket danach, noch offen) | Thread von PR 280 und dieser Thread | keine |
| `(Pen huion :api :windows-ink :filter (OneEuro :cutoff 1.2) :fit (FitCurve :tolerance 0.5))`; `(defrecord Stroke (id StrokeId) (curve (Curve PenSample)) (color Color) (width Float) (born ShowTime))` | SZ-16 Zeilen 13 und 22 bis 24 (Text eines Szenarios, kein entschiedener Satz) | F16, F17 |
| Maßstab in Stufen J0 bis J3 | Karte 1 des Plans, „A: Ja, Stufen J0 bis J3“ (15.12.2026, 15:09:50 UTC) | |

## Wurzeln und Konflikte

### F10 Die Welt (Wurzel, keine Karte)

**Frage.** Was ist die Welt, in der gezeichnet wird?

**Empfehlung.** Die Welt hat drei Achsen x, y und z mit gleicher Einheit und ist rechtshändig: Zeigt x nach rechts und y nach unten, zeigt z vom Betrachter weg in das Bild hinein. Was oben ist, sagt nicht die Welt, sondern die Kamera mit ihrem `up`. Eine Lage `Vec2` (x, y) ist der Punkt (x, y, 0); so liegt eine Kurve aus Lagen des Stifts in der Ebene z = 0. Was eine Einheit auf dem Bild ist, sagt erst eine Kamera (K7).

**Gründe.** Gleiche Einheit auf allen Achsen ist, was du verlangst: Eine Breite misst im Raum, und ein runder Pinsel bleibt rund, wie immer die Kamera blickt. Rechtshändig sind glTF (25-szene3d lädt `statue.glb`) und der Raum, in dem Vulkan schneidet; ein linkshändiges System spiegelt jedes Bild einer Kamera mit `eye`, `target` und `up`. Dass die Welt kein Oben hat, lässt 25-szene3d mit y nach oben schreiben (die Sonne fällt in `(vec3 -0.4 -1.0 -0.3)`) und die Leinwand mit y nach unten, wie Raster und Stift es tun ([[RASTER-13]]).

**Warum keine Karte.** Spiegeln oder kippen würde ein Programm nur unter einer Kamera, die es selbst nennt; das tun im Korpus nur 17-rauch, 25-szene3d und 28-ledraum, mit `orbit-camera` aus der Bibliothek und `render`, die nicht in diesem Paket sind. Unter der Leinwand-Kamera sieht jedes Programm unter jeder Händigkeit gleich aus (ADR-0079 Satz 4).

### F11 Was `draw` ohne Kamera zeigt (Wurzel, Karte K7)

**Frage.** SZ-16 nennt keine Kamera, ebenso jedes andere Programm des Korpus mit einem Zeichen-Operator außer denen mit `render`. Was zeigt `draw` dann, und wo liegt eine Lage `Vec2` auf dem Bild?

**Programme von der Bühne.** SZ-16 Zeilen 56 bis 62: `(|> strokes (draw-strokes :grow … :offset … :color …))`, ohne Kamera; die Kurven kommen vom Stift, und auf Julias Display muss jeder Strich unter dem Stift liegen. 24-delegates Zeile 45: `(draw-circle (vec2 (ease t shape) 0.5) 0.02)`, ein Kreis, der auf halber Höhe von links nach rechts läuft. 36-bedienung Zeile 60: `(draw-text gruss :at (vec2 0.5 0.1))`, ein Gruß oben im Bild. SZ-12 Zeile 84 (`:width (fn [s] (/ 3.0 (+ 1.0 s.tiefe)))`) und 31-daten Zeile 67 (`:width (fn [s] (/ 4.0 (+ 1.0 s.depth)))`) rechnen heute von Hand nach, was eine Kamera mit Perspektive von selbst tut: weiter hinten dünner.

**Antworten.**

- **A: Die Leinwand (Empfehlung).** Ohne `:camera` blickt die Kamera senkrecht auf die Ebene z = 0, aus 4 Einheiten Abstand, mit y nach unten, so dass y von 0 bis 1 die Höhe des Ziels füllt und x links bei 0 beginnt. Auf einem Ziel mit 16:9 geht x dann bis 16/9; eine Einheit ist die Höhe des Bildes, die zweite Möglichkeit, die E12 offen ließ („Höhe als Einheit“). Was bei z = 4 liegt, ist doppelt so weit weg und halb so groß.
  - SZ-16 läuft, wie es dasteht, und liegt unter dem Stift, sofern der Stift Lagen auf dieser Leinwand liefert (Z5). Ein Strich der Breite 0.004 ist an der Wand 4,3 Pixel breit.
  - 24-delegates: Der Kreis läuft auf halber Höhe vom linken Rand bis x = 1, also bis gut über die Mitte (56 % der Breite).
  - 36-bedienung: Der Gruß steht oben, links von der Mitte (bei 28 % der Breite).
- **B: Mitte im Ursprung, y nach oben.** Ohne `:camera` blickt die Kamera aus (0, 0, 8) auf den Ursprung, mit y nach oben, so dass y von −1 bis 1 die Höhe füllt; x geht auf 16:9 von −16/9 bis 16/9. So rechnen viele 3D-Werkzeuge.
  - SZ-16 läuft und liegt unter dem Stift, wenn der Stift Lagen in diesem Raum liefert; die Zahlen im Drehbuch von SZ-16 bedeuten andere Stellen.
  - 24-delegates: Der Kreis läuft auf einem Viertel der Höhe von oben, von der Mitte bis bei 78 % der Breite.
  - 36-bedienung: Der Gruß steht knapp über der Mitte, rechts davon.
- **C: Ohne Kamera kein Bild.** `draw` und `draw-strokes` verlangen `:camera`; ohne ist es `E-KAMERA-01` am Aufruf. SZ-16 bekommt den Fehler in Zeile 57, bis es eine Kamera schreibt und Stift und Kamera zueinander passen; ebenso jedes andere Programm mit einem Zeichen-Operator.

**Beispiel unter jeder Antwort.** Ein Ziel mit 16 × 9 Texeln und `(draw-strokes [(Spur :curve (curve [(vec2 0.25 0.5) (vec2 0.25 0.5) (vec2 1.5 0.5) (vec2 1.5 0.5)]) :width 0.25 :color (rgb 1.0 1.0 1.0))])`:

- A: ein waagrechter Strich auf halber Höhe, 2,25 Texel dick, von Spalte 1 bis 14. Zeile 4: 0, 0.875, zwölfmal 1.0 (Spalten 2 bis 13), 0.625, 0; Zeilen 3 und 5: 0, 0.3125, 0.6875, zehnmal 0.75, 0.625, 0.1875, 0; die übrigen Zeilen 0.
- B: derselbe Strich, aber halb so dick (1,125 Texel) und im oberen rechten Viertel, von Spalte 8 bis 15. Zeile 1: achtmal 0, 0.0625, sechsmal 0.25, 0.0625; Zeile 2: achtmal 0, 0.3125, sechsmal 0.75, 0.1875; die übrigen Zeilen 0.
- C: `E-KAMERA-01`.

Dazu, unter A: ein einziger Eckpunkt bei (8/9, 0.5) mit Breite 0.5 ist eine runde Scheibe, 4,5 Texel breit und hoch, in der Mitte des Bildes, in den Spalten 5 bis 10 und Zeilen 2 bis 6; ihre mittlere Zeile ist 0.25, 1.0, 1.0, 1.0, 1.0, 0.25. Das ist genau das Ergebnis, das in PR 280 unter K1 A stand.

**Warum 4 Einheiten Abstand.** Aus einer Einheit Abstand wäre der Blickwinkel weit (53° in der Höhe), und ein Strich am linken oder rechten Rand der Wand erschiene ein gutes Viertel breiter als in der Mitte, weil eine Röhre, schräg gesehen, auf dem flachen Bild breiter wird. Aus 4 Einheiten (gut 14° in der Höhe) sind es am Rand von 16:9 knapp 3 %, und weiter hinten wird ein Strich doch deutlich dünner. Die Zahl hält auch die Rechnung frei von `tan` (P9).

**Empfehlung: A.** Sie lässt SZ-16, wie es ist, legt `(0, 0)` wie jedes Raster in die obere linke Ecke ([[RASTER-12]], [[RASTER-13]]) und misst in der Höhe des Bildes, wie E12 es als Möglichkeit nannte; ein Stift, der dieselben Zahlen liefert, malt unter der Spitze. B gibt den Raum, den 3D-Werkzeuge gewohnt sind, verschiebt aber jede Lage gegen die Raster und kippt y. C ist am ehrlichsten, kostet aber jedes Programm mit einem Zeichen-Operator eine Kamera, die es nur auf die Leinwand richtet.

### F12 Wie eine Röhre aussieht (Wurzel, Karte K8)

**Frage.** Ein Strich ist eine Röhre. Erscheint sie in einer flachen Farbe, nur mit dem Umriss und der Breite einer Röhre, oder beleuchtet, mit Rändern, die dunkler werden?

**Programm von der Bühne.** SZ-16: Julia zieht weiße Striche. Das Programm nennt kein Licht, nur `:color`.

**Antworten.**

- **A: Flach in ihrer Farbe (Empfehlung).** Jeder Probepunkt, den die Röhre deckt, bekommt die Farbe des Strichs. Die Röhre bestimmt, welche Pixel, wie breit je nach Abstand und, mit `:depth`, wie tief. Licht gibt ihr erst ein `:fragment`, das `f.normal` liest (N46). Auf der Wand: Striche wie gemalt, mit voller Farbe bis an den Rand.
- **B: Beleuchtet von der Kamera her.** Die Farbe wird mit dem Kosinus des Winkels zwischen der Richtung der Röhre an der getroffenen Stelle und der Richtung zur Kamera multipliziert, wie bei einem Licht an der Kamera. Auf der Wand: jeder Strich ein Rohr, in der Mitte hell, an den Rändern dunkel.

**Beispiel.** Ein Ziel mit 8 × 8 Texeln, ein waagrechter weißer Strich `(curve [(vec2 -1.0 0.5) (vec2 -1.0 0.5) (vec2 2.0 0.5) (vec2 2.0 0.5)])` mit Breite 0.5, unter K7 A. Er deckt die Zeilen 2 bis 5 ganz. Helligkeit in Spalte 4, Zeilen 2 bis 5:

| | Zeile 2 | Zeile 3 | Zeile 4 | Zeile 5 |
| --- | --- | --- | --- | --- |
| A | 1.0 | 1.0 | 1.0 | 1.0 |
| B | 0.62 | 0.96 | 0.96 | 0.62 |

Die Deckkraft ist unter beiden Antworten 1.0.

**Empfehlung: A.** SZ-16 ist Malerei: Julias Striche sollen die Farbe haben, die sie wählt, und unter Cue 3 gleichmäßig verblassen. A rechnet keine Wurzel und kein Licht, das kein Programm verlangt hat; wer Rohre will, schreibt ein `:fragment`. B sähe für eine 3D-Szene richtiger aus, aber Licht gehört dort zu `render`, das Licht und Material als Werte hat (25-szene3d).

### F13 Wer oben liegt, wo Striche sich kreuzen (Wurzel, Karte K9)

**Frage.** Zwei Röhren in derselben Ebene durchdringen sich, wo sie sich kreuzen. Liegt der Strich oben, der später in der Sammlung kommt, oder der, dessen Oberfläche der Kamera an dieser Stelle näher ist?

**Programm von der Bühne.** SZ-16: Julia zieht einen roten Strich, wechselt am Pult `brush-color` auf Blau und zieht einen zweiten quer darüber.

**Antworten.**

- **A: Der spätere liegt oben (Empfehlung).** Ohne `:depth` mischt jede Form in der Reihenfolge der Instanzen; die Tiefe zählt nur mit `:depth true` (N34). Auf der Wand: Der blaue Strich liegt über dem roten, wie Farbe auf Papier.
- **B: Die Tiefe entscheidet immer.** Jeder Probepunkt nimmt nur die Form, die ihm am nächsten ist. Auf der Wand: An der Kreuzung ein Kreuz aus Dreiecken, rot links und rechts, blau oben und unten, wo jeweils die eine Röhre höher ist als die andere. Halb durchsichtige Striche (Cue 3) hängen dann wieder von der Reihenfolge ab, denn ein naher Strich, der zuerst kommt, verdeckt einen fernen, der danach kommt, auch wenn er durchsichtig ist.

**Beispiel.** Ein Ziel mit 8 × 8 Texeln, unter K7 A: zuerst rot `(curve [(vec2 0.0 0.5) (vec2 0.0 0.5) (vec2 1.0 0.5) (vec2 1.0 0.5)])`, dann blau `(curve [(vec2 0.5 0.0) (vec2 0.5 0.0) (vec2 0.5 1.0) (vec2 0.5 1.0)])`, beide mit Breite 0.5. Die Kreuzung sind die Zeilen und Spalten 2 bis 5. Anteil Rot / Blau von 16 Probepunkten:

| Zeile | A, Spalten 2 bis 5 | B, Spalten 2 bis 5 |
| --- | --- | --- |
| 2 | 0/16, 0/16, 0/16, 0/16 | 6/10, 0/16, 0/16, 6/10 |
| 3 | 0/16, 0/16, 0/16, 0/16 | 16/0, 6/10, 6/10, 16/0 |
| 4 | 0/16, 0/16, 0/16, 0/16 | 16/0, 6/10, 6/10, 16/0 |
| 5 | 0/16, 0/16, 0/16, 0/16 | 6/10, 0/16, 0/16, 6/10 |

**Empfehlung: A.** Wer malt, erwartet, dass der neue Strich über dem alten liegt; SZ-16 bleibt, wie es ist, auch beim Verblassen. Wo die Tiefe zählen soll, sagt E12 schon, wie: „Tiefe gehört zum Ziel (Record aus Farbe und Tiefe)“ und `:depth …` am Aufruf. Unter A gibt `:depth true` die Tiefe dazu (N34, N35).

### F2 Wie eine Form ein Texel deckt (Wurzel, Karte K2)

Aus PR 280; was dort stand, gilt hier unter der Leinwand-Kamera unverändert, mit Lagen und Breiten in Einheiten der Welt.

**Frage.** Wie viel von einem Texel deckt eine Röhre oder ein Dreieck? Das legt fest, ob eine Kante weich oder als Treppe erscheint, und es sind die Bits von J3.

**Programm von der Bühne.** SZ-16: Julia zieht einen schrägen Strich; die Wand zeigt ihn bei 1920 × 1080 gut 4 Pixel breit.

**Antworten.**

- **A: 16 Probepunkte (Empfehlung).** Ein Texel hat 16 Probepunkte, in vier Reihen zu vier, jeder in der Mitte seines Sechzehntels. Die Deckung ist der Anteil der Probepunkte, die die Form deckt, also 0, 1/16, …, 1. Auf der Wand: eine weiche Kante, ohne Treppen.
- **B: Hart.** Ein Probepunkt, die Mitte des Texels. Die Deckung ist 0 oder 1. Auf der Wand: an jedem schrägen Strich Treppen mit 1 Pixel Stufe.

**Beispiel.** Ein Ziel mit 4 × 4 Texeln, unter K7 A, ein Strich von (0, 0) nach (1, 1) mit Breite 0.25 (ein Texel). Deckung je Texel:

| Zeile | A | B |
| --- | --- | --- |
| 0 | 0.875, 0.1875, 0, 0 | 1, 0, 0, 0 |
| 1 | 0.1875, 0.875, 0.1875, 0 | 0, 1, 0, 0 |
| 2 | 0, 0.1875, 0.875, 0.1875 | 0, 0, 1, 0 |
| 3 | 0, 0, 0.1875, 0.875 | 0, 0, 0, 1 |

Das sind dieselben Zahlen wie in PR 280: Auf einem quadratischen Ziel ist die Leinwand der Raum von [[RASTER-12]], und die Röhre deckt hier dieselben Probepunkte wie der flache Strich.

**Warum 16 Probepunkte und nicht der Abstand zum Rand.** Eine weiche Kante ginge auch über den Abstand der Mitte zum Rand. Zwei Dreiecke mit gemeinsamer Kante deckten ein Texel an der Kante dann je zur Hälfte, und übereinander gemischt bliebe eine helle Linie, wo keine sein soll. Mit Probepunkten gehört jeder Punkt genau einem Dreieck (P3). Das sieht man nur an solchen Kanten und in den letzten Bits, und kein Programm eines Szenarios oder des Korpus zeichnet solche Kanten; darum steht es hier und nicht auf K2.

**Empfehlung: A.** Eine Projektion zeigt Treppen deutlich, und Julias Striche sind schräg. A ist auf der GPU rechenbar wie auf der CPU: Der Shader prüft dieselben 16 Strahlen. B ist schneller, sieht aber nach 1990 aus.

### F3 Die Pixel von `draw` rechnet das Modell (Konflikt mit E12, keine Karte)

Aus PR 280, unverändert.

**Konflikt.** E12: „Prüfung: für `draw` ist die Referenz der nicht optimierte Pfad auf lavapipe, dazu Golden Images mit Toleranz. "CPU gegen GPU" gilt für `generate`, Lifting und Pools.“ Danach gäbe das Modell für `draw` keine Pixel. Später entschiedener Text sagt anderes: [[ADR-0054]] Satz 2 („auf der CPU auf das Bit“) gilt für jedes Programm, dem das Modell Werte gibt; Karte F1 von [[ADR-0058]] gibt jedem Wert auf der GPU den Wert der CPU-Referenz ([[GPU-16]], dessen Erklärung `draw` bis hierher ausnimmt: „`draw` kommt später“); und die Stufe J3, die du auf Karte 1 des Plans gewählt hast, heißt „Das Bild ist bestimmt, auf das Bit“.

**Empfehlung.** Das Modell rechnet die Pixel von `draw` und `draw-strokes` wie bei `generate`, Texel für Texel nach K2 und P9, mit den Slots als Rechnung auf der CPU; die Engine auf der CPU wird daran gemessen wie an allem anderen ([[ADR-0054]]). Lavapipe und Golden Images mit Toleranz bleiben als Prüfung des Wegs über die GPU, wo [[AN-03]] Abweichungen erlaubt; die Referenz ist das Modell. Der Satz aus E12 gilt dann nur noch für die GPU. Die andere Antwort wäre: E12 bleibt ganz, das Modell hält an `draw` immer an, und SZ-16 käme nie über J2 hinaus.

**Warum keine Karte.** Auf der Bühne sieht man den Unterschied nicht; er entscheidet, ob es J3 gibt (ADR-0079 Satz 4).

### F4 Die Stücke eines Strichs (Wurzel, Karte K3)

Aus PR 280; das Beispiel ist neu gerechnet, mit Röhren.

**Frage.** Seit Karte K2 von Quellen und Drehbuch schickt der Stift einen Strich in Stücken, alle mit derselben `StrokeId` ([[SRC-05]]). SZ-16 hängt jedes Stück als eigenen `Stroke` an (Zeilen 45 bis 47), mit eigenem `:born`. Zeichnet `draw-strokes` sie als einzelne Striche oder als einen?

**Programm von der Bühne.** SZ-16, Cue 3 „Auflösen“: `dissolve` geht in 20 s auf 1, `:color` macht die Striche mit `(fade (- 1 (control dissolve)))` durchsichtig. Ein Strich aus fünf Stücken, halb verblasst.

**Antworten.**

- **A: Jedes Stück für sich.** Jedes Element ist ein eigener Strich. Wo zwei Stücke sich an der Naht überdecken (ihre runden Enden), mischt die Farbe zweimal: Ein halb verblasster Strich hat an jeder Naht einen dichteren Punkt. Solange er deckend ist, sieht man nichts.
- **B: Gleiche Id, ein Strich (Empfehlung).** Elemente mit gleichem Feld `id` sind ein Strich: Ihre Stücke decken zusammen, und jeder Probepunkt mischt einmal. Jedes Stück behält sein eigenes `:grow` und seine Farbe. Auf der Wand: keine Nähte; das neueste Stück wächst in 0,4 s an das vorige an.
- **C: Das Programm fügt zusammen.** `draw-strokes` weiß nichts von Ids; `world` hängt ein Stück an den `Stroke` mit derselben Id an. SZ-16 Zeilen 45 bis 47 werden umgeschrieben (dazu braucht es einen Operator, der eine Kurve verlängert), und der ganze Strich hat ein `:born`, das des ersten Stücks: Spätere Stücke erscheinen, ohne zu wachsen.

**Beispiel.** Ein Ziel mit 8 × 2 Texeln, unter K7 A (x geht bis 4), zwei Stücke mit derselben Id: von (0.5, 0.5) nach (2.0, 0.5) und von (2.0, 0.5) nach (3.5, 0.5), Breite 0.5, Farbe weiß mit Deckkraft 0.5, vormultipliziert (0.5, 0.5, 0.5, 0.5). Die Deckkraft `a` je Texel, in beiden Zeilen gleich:

| | Spalten 0 bis 7 |
| --- | --- |
| A | 0.09375, 0.25, 0.25, 0.296875, 0.296875, 0.25, 0.25, 0.09375 |
| B | 0.09375, 0.25, 0.25, 0.25, 0.25, 0.25, 0.25, 0.09375 |
| C | wie B |

Unter A ist die Naht in den Spalten 3 und 4 dichter; unter B nicht.

**Empfehlung: B.** Du hast auf K2 von Quellen und Drehbuch die Stücke gewählt, damit der Strich dem Stift folgt; B zeigt ihn dann ohne Nähte, ohne dass SZ-16 sich ändert. Der Preis: `draw-strokes` liest ein weiteres Feld nach Namen, `id` (F5); hat ein Record keins, ist jedes Element ein eigener Strich.

### F5 Was ein Zeichen-Operator von einem Element liest (Wurzel, Karte K4)

Aus PR 280, unverändert.

**Frage.** `draw-strokes` muss von jedem Element die Kurve, die Breite und die Farbe kennen. E12 ließ offen, wie: „S10, Zeichen-Operator verlangt "Record mit Feld `curve`"“. 15-strich-leben schreibt dazu in einem Kommentar (Zeilen 112 bis 114): „BEFUND S10: draw-strokes verlangt "einen Record mit einem Feld curve". Das ist eine“ / „Anforderung an die Gestalt des Records, kein fester Typ. Interface (HasCurve)“ / „oder ein fester Huellen-Typ (Drawn :curve … :data …)?“.

**Programm.** SZ-16 Zeilen 56 bis 62 über einer Liste von `Stroke` mit den Feldern `id`, `curve`, `color`, `width` und `born`. Es nennt weder Kurve noch Breite. So schreibt der ganze Korpus: `draw-points` zeichnet an `t.pos`, ohne es zu nennen (SZ-03 Zeile 52), `draw-lines` zwischen `s.a` und `s.b` (31-daten Zeile 67).

**Antworten.**

- **A: Felder nach Namen (Empfehlung).** Ein Zeichen-Operator liest von einem Element die Felder, die seine Signatur nennt; ein Slot gleichen Namens ersetzt das Feld. `draw-strokes` liest `curve`, `width`, `color` und, unter K3 B, `id`. SZ-16 und 15-strich-leben laufen, wie sie dastehen. Fehlt ein Feld und sein Slot, ist es ein Fehler am Aufruf.
- **B: Ein Interface.** Die Bibliothek hat `(definterface Strich [t] …)` mit `curve-of` und `width-of`; ein Programm schreibt für seinen Record eine Instanz. SZ-16 bekommt einen Fehler am Aufruf, bis es zwei Zeilen `instance` dazuschreibt.
- **C: Alles über Slots.** `:curve (fn [s] s.curve)` und `:width (fn [s] s.width)` sind Pflicht. SZ-16 bekommt einen Fehler, bis es beide dazuschreibt.

**Beispiel.** `(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))` und `(draw-strokes spuren)`: unter A gezeichnet, unter B ein Fehler (keine Instanz), unter C ein Fehler (kein `:curve`). `(defrecord Spur (curve (Curve Vec2)) (color Color))` ohne `width`: unter A `E-ZEICHNEN-05` am Aufruf; mit `:width (fn [s] 0.004)` gezeichnet.

**Empfehlung: A.** So liest der Korpus durchweg; ein Programm schreibt seinen Record einmal und zeichnet ihn, ohne Hülle und ohne Instanz. Der Prüfer kennt die Felder eines Records und meldet ein fehlendes am Aufruf. Der Preis: Ein Feldname wird Teil der Schnittstelle der Bibliothek; wer sein Feld `kurve` nennt, schreibt `:curve (fn [s] s.kurve)`. B ist die strengere Form, die erst mit Interfaces über mehrere Typparameter bequem würde ([[NR-41]] ist offen).

### F6 Auf welcher Ebene die Slots von `draw-strokes` rechnen (Wurzel, Karte K5)

Aus PR 280, unverändert.

**Frage.** E12: „Slots sind Delegates mit Ebene: Instanz auf der CPU, Instanz auf der GPU, Eckpunkt, Pixel.“ Welche Ebene haben `:width`, `:color` und `:grow` von `draw-strokes`, die einmal je Strich rechnen?

**Programm.** SZ-16 Zeile 58: `:grow (fn [s] (smoothstep 0 0.4 (- t (seconds s.born))))`. `s.born` ist eine `ShowTime`, eine ganze Zahl mit 128 Bit ([[TIME-02]]).

**Was es berührt.** E12 und `kern.md` 9.2 nahmen an, `:color` von `draw-strokes` rechne auf der GPU. Die Liste in 9.2 hat die Zeile „| Feld wechselnder Größe im GPU-Delegate lesen | nur Felder fester Größe | E12 | E-GPU-03 (F17) |“, und F17 ist `:color` an `draw-strokes`. [[GPU-28]] sagt in seiner Erklärung „Im Dokument ist es `:color` an `draw-strokes`, das eine Kurve liest“ und hat genau diesen Aufruf als Beispiel.

**Annahme.** Dass `(seconds s.born)` auf der GPU nicht geht, sagt kein entschiedener Text: `ShowTime` hat feste Größe, aber WGSL kennt keine ganze Zahl mit 128 Bit. Unter B müsste der Bau das klären; unter A stellt sich die Frage nicht.

**Antworten.**

- **A: Je Strich auf der CPU (Empfehlung).** `:width`, `:color` und `:grow` rechnen einmal je Strich und Tick auf der CPU; `:offset` je Eckpunkt und `:fragment` je Pixel auf der GPU. SZ-16 läuft. F17 bleibt ein Fehler mit `E-GPU-03`, aber nach [[GPU-39]] („Geometrie im Delegate zu lesen ist ein Fehler.“), nicht nach [[GPU-28]]; seine Meldung sagt „im Delegate“ statt „im GPU-Delegate“ (Z2). [[GPU-28]] behält seinen Text und bekommt ein Beispiel an `:fragment`, das eine Kurve liest.
- **B: Je Strich auf der GPU.** Wie E12 und F17 es lasen. SZ-16 Zeile 58 ist ein Fehler, sofern `ShowTime` auf der GPU nicht geht; das Programm rechnet das Alter vorher auf der CPU, etwa in einem `for-each`, das jedem Strich ein Feld `alter` gibt.

**Beispiel.** `(draw-strokes strokes :grow (fn [s] (if (> (seconds s.born) 1.0) 1.0 0.5)))`: unter A gezeichnet, unter B ein Fehler am Slot, weil er nicht in der Teilmenge für WGSL liegt ([[GPU-22]]).

**Empfehlung: A.** Striche sind Hunderte, nicht Hunderttausende; eine Rechnung je Strich auf der CPU kostet nichts, darf alles lesen, was die CPU kennt, und das Ergebnis geht als Feld fester Größe auf die GPU. Wo viele Instanzen gezeichnet werden (Partikel), legen ihre Operatoren die Ebene auf die GPU (P6).

### F9 Der Treffertest kommt später (Konflikt mit deiner Karte F6 bei Raster und GPU, keine Karte)

Aus PR 280, unverändert.

**Konflikt.** Auf Karte F6 des Pakets Raster und GPU hast du „A: Später, mit den Kurven“ gewählt, und die Antwort sagte weiter: „draw, Geometrie und Treffertest kommen mit den Kurven in ein eigenes Paket. Hier bleiben die GPU-Slots als Ort, E-GPU-03, der Raum, Color und W03.“ ([[ADR-0058]]). Dieses Paket bringt `draw` und die Geometrie, aber keinen Treffertest.

**Empfehlung.** Der Treffertest kommt mit dem Szenario, das ihn braucht, etwa Radieren durch Berühren. Für ihn bleibt E12 stehen: „Treffertest: auf der CPU für Geometrie-Werte (ungenau bei Verformung im Delegate), sonst ID-Raster mit Readback.“ N31 macht das ID-Raster schon möglich; in der Welt ist der Treffertest auf der CPU ein Strahl der Kamera, wie ihn N36 schon rechnet.

**Warum keine Karte.** Kein Programm eines Szenarios oder des Korpus testet einen Treffer (ADR-0079 Satz 4). Willst du ihn hier, kommt er hier hinein.

### F14 [[RASTER-12]] gilt bei `draw` für das Ziel (Konflikt, keine Karte)

**Konflikt.** [[RASTER-12]]: „In 2D geht der Raum von `generate`, `sample` und `draw` in beiden Richtungen von 0 bis 1 …“. Mit deiner Antwort „3D-Welt mit Kamera“ liegen die Lagen von `draw` in der Welt, nicht in diesem Raum.

**Empfehlung.** Der Wortlaut von [[RASTER-12]] bleibt. Ein neuer Satz (N9) sagt, dass er bei `draw` den Raum des Ziels meint: Dort liegen Texel und Probepunkte, und dorthin bildet die Kamera die Welt ab (N5). Das verengt entschiedenen Text, darum steht es hier. Unter K7 A fallen beide Räume auf einem quadratischen Ziel zusammen; auf 16:9 geht die Leinwand in x bis 16/9, das Ziel bis 1.

**Warum keine Karte.** Was man davon sieht, ist, wo eine Lage auf dem Bild erscheint, und das entscheidet K7 (ADR-0079 Satz 4).

### F15 Die Form der Kurve (Wurzel, keine Karte)

**Frage.** Wie läuft eine Kurve zwischen ihren Eckpunkten?

**Was schon gilt.** E12 sagt nur „Geometrie (Kurve, Mesh, gesetzter Text) ist ein unveränderlicher Wert wechselnder Größe“. Unter der Empfehlung A seiner Karte bringt PR 280 `(curve xs)` ohne Form: „`(curve xs)` ist die Kurve aus den Eckpunkten der Liste `xs` in ihrer Reihenfolge.“ Deine Worte vom 19.12.2026, 12:46:34 UTC: „mittels CurveFit in eine Bezier Curve gefittet“. In SZ-16 fittet der Stift: `(Pen huion … :fit (FitCurve :tolerance 0.5))` (Zeile 22 bis 24), und seine Striche sind `(Curve PenSample)` ([[SRC-04]]).

**Empfehlung.** Eine Kurve besteht aus kubischen Bezier-Stücken. Ihre Eckpunkte wechseln als Anker und Griffe: A G G A G G A …; je zwei Anker mit den zwei Griffen dazwischen sind ein Stück, und eine Kurve aus n Stücken hat 3n + 1 Eckpunkte (N51). Ein Stück aus den Ankern a und d und den Griffen b und c geht durch die Punkte (1 − t)³·a + 3(1 − t)²t·b + 3(1 − t)t²·c + t³·d für t von 0 bis 1 (N52). Bleiben nach dem letzten vollen Stück ein oder zwei Eckpunkte übrig, oder hat die Kurve weniger als vier, zeichnen sie nichts und geben eine Warnung zur Laufzeit wie bei [[NUM-04]] (N53). Ein gerades Stück hat die Griffe auf den Ankern: `(curve [a a b b])`.

Beispiel: ein Bogen `(curve [(vec2 0.0 1.0) (vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 1.0 1.0)])` mit Breite 0.125 auf 8 × 8 unter der Leinwand-Kamera. Er beginnt unten links, steigt bis (0.5, 0.25) und endet unten rechts; die Griffe oben in den Ecken erreicht er nicht.

| Zeile | Deckung |
| --- | --- |
| 0 | 0, 0, 0, 0, 0, 0, 0, 0 |
| 1 | 0, 0, 0.125, 0.5, 0.5, 0.125, 0, 0 |
| 2 | 0, 0.4375, 0.9375, 0.5625, 0.5625, 0.9375, 0.4375, 0 |
| 3 | 0.3125, 0.8125, 0.0625, 0, 0, 0.0625, 0.8125, 0.3125 |
| 4 | 0.875, 0.25, 0, 0, 0, 0, 0.25, 0.875 |
| 5 | 0.875, 0, 0, 0, 0, 0, 0, 0.875 |
| 6 | 0.625, 0, 0, 0, 0, 0, 0, 0.625 |
| 7 | 0.5, 0, 0, 0, 0, 0, 0, 0.5 |

**Gegenpositionen.** (a) Gerade Stücke von Punkt zu Punkt, wie das Dokument von PR 280 bis zu seiner Karte: einfach, aber ein Fit gäbe dann viele dichte Punkte statt weniger Anker, und du schreibst Bezier. (b) Eine Kurve durch alle Punkte ohne Griffe (Catmull-Rom): kein Fit nötig, aber was ein Fit liefert, sind Griffe. (c) Quadratische Stücke: ein Griff weniger je Stück, aber das übliche Verfahren für den Fit (Schneider, Graphics Gems 1990) gibt kubische, wie SVG, PostScript und die Zeichenwerkzeuge sie kennen. (d) Ein Stück als Record aus Anker und zwei Griffen: mehr Struktur, aber dann hätte eine Kurve zwei Arten Eckpunkte, und `(Curve S)` aus PR 280 nennt nur eine.

**Warum keine Karte.** Deine Worte sagen Bezier. Ob kubisch und in welcher Folge die Punkte stehen, spürt kein Programm: Keines schreibt eine Kurve mit wenigen Punkten von Hand, SZ-16 bekommt seine vom Stift (ADR-0079 Satz 4).

### F16 Farbe und Dicke entlang der Kurve (Wurzel, keine Karte)

**Frage.** Wie trägt eine Kurve Farbe und Dicke, die sich entlang ändern?

**Was schon gilt.** Deine Worte: „Der Tablet Input ist eine Reihe von Punkten, Farben und Dicken.“ und „Jeweils auch für Farbe und Dicke.“ In SZ-16 haben Breite und Farbe nur der Strich als Ganzes (`Stroke` mit `color` und `width`, Zeile 13) und die Slots `:width` und `:color`. Der Eckpunkt `PenSample` hat `pos`, `pressure` und `tilt` ([[SRC-04]]). PR 280 hatte „Druck als Breite je Punkt“ verschoben (dort P3).

**Empfehlung.** Farbe und Dicke sind Felder des Eckpunkts. Eine Kurve aus `(defrecord Punkt (pos Vec2) (width Float) (color Color))` trägt sie; Felder aus `Float`, Vektoren und `Color` gehen entlang eines Stücks nach derselben Formel wie die Lage (N54). Weil die vier Gewichte der Formel nie negativ sind und zusammen 1 ergeben, bleibt eine Farbe zwischen den Farben ihrer Eckpunkte und eine Breite über 0. An einem Punkt ist die Breite des Strichs die Breite des Elements (oder seines Slots) mal der des Feldes dort, die Farbe ebenso je Kanal; hat das Element keine, gilt das Feld allein (N55). So läuft SZ-16, wie es dasteht: `PenSample` hat weder `width` noch `color`, und es gilt der Wert des Strichs. Ein Fit von Lage, Farbe und Dicke ist dann ein Fit einer einzigen Kurve mit mehr Zahlen je Punkt; die Griffe aller Kanäle sitzen an denselben Stellen.

Beispiel, mit `(defrecord Breit (pos Vec2) (width Float))`: `(curve [(Breit :pos (vec2 0.25 0.75) :width 0.5) (Breit :pos (vec2 0.25 0.75) :width 0.5) (Breit :pos (vec2 3.75 0.75) :width 1.5) (Breit :pos (vec2 3.75 0.75) :width 1.5)])` mit `:width 0.5` am Element und Farbe weiß, auf 8 × 2. Die Breite wächst von 0.25 links auf 0.75 rechts, in der Mitte (2.0, 0.75) ist sie 0.5. Zeile 0: 0, 0, 0, 0, 0, 0.0625, 0.25, 0.25; Zeile 1: 0.375, 0.5, 0.875, 1.0, 1.0, 1.0, 1.0, 1.0. Mit gleicher Breite 0.5 waren es Zeile 0 nichts und Zeile 1 0.9375, sechsmal 1.0, 0.9375.

**Gegenposition.** Drei eigene Kurven je Strich, eine für die Lage, eine für die Dicke, eine für die Farbe, jede mit eigenen Ankern; so lassen sich deine Worte „Jeweils auch für Farbe und Dicke“ auch lesen. Eine Farbe, die sich nicht ändert, braucht dann nur zwei Anker. Dafür braucht es einen Satz, wie die Stelle der einen Kurve die der anderen findet (etwa über den Anteil der Länge), drei Fits, und `draw-strokes` liest drei Felder statt einem.

**Warum keine Karte.** SZ-16 läuft unter beiden Antworten gleich, denn es gibt Breite und Farbe je Strich; kein Programm gibt heute Farbe oder Dicke je Punkt (ADR-0079 Satz 4). Den Druck des Stifts als Breite je Punkt zu nehmen, braucht einen Operator, der die Eckpunkte einer Kurve umrechnet; der kommt mit der Bibliothek Teil 2.

### F17 Wer fittet (Wurzel, keine Karte)

**Frage.** Fittet der Stift in seiner Fläche, oder kommen seine Punkte zuerst in den Raum und werden dort gefittet?

**Was schon gilt.** Deine Worte: „Dieser wird in den Raum projiziert und dann mittels CurveFit in eine Bezier Curve gefittet“. SZ-16 schreibt `:fit (FitCurve :tolerance 0.5)` an den Stift; was `Pen` liefert und wie, sagt das Paket Geräte und Ausgänge ([[SRC-04]] lässt die Einheit offen).

**Empfehlung.** Es fittet weiter der Stift, wie SZ-16 schreibt, und dieses Paket bringt keinen Operator für den Fit. Unter K7 A ist das dasselbe Bild wie ein Fit im Raum: Die Leinwand-Kamera blickt senkrecht auf die Ebene z = 0, und ein Punkt der Fläche des Stifts landet dort durch Strecken und Verschieben. Eine Bezier-Kurve, gestreckt und verschoben, ist die Bezier-Kurve aus den gestreckten und verschobenen Eckpunkten, und mit einer ebenso gestreckten Toleranz findet der Fit dieselbe. Anders wird es erst, wenn man mit einer schräg blickenden oder bewegten Kamera in den Raum malt: Dann ist der Weg vom Stift in den Raum eine Perspektive, und eine Bezier-Kurve bleibt darunter keine. Das gehört zu Gemälden im Raum und mit ihnen zum Paket „Gemälde und Animation“, mit `fit-curve` für Live-Eingabe.

**Gegenposition.** Wie deine Worte: ein Operator `fit-curve` in Fuga, der Punkte im Raum fittet. Er braucht eine Antwort, auf welche Fläche im Raum der Stift trifft, einen Fit mit festen Bits (das Verfahren von Schneider rechnet mit Newton-Schritten, deren Zahl in die Bits eingeht) und eine Toleranz in Einheiten der Welt. Kein Programm braucht ihn heute.

**Warum keine Karte.** Unter K7 A ist das Ergebnis dasselbe Bild (ADR-0079 Satz 4); wo es anders wäre, gibt es noch kein Programm.

## Kleine Fragen

**P1 Ein Mesh.** `(mesh xs)` macht aus je drei aufeinanderfolgenden Eckpunkten ein Dreieck. Bleiben am Ende ein oder zwei übrig, zeichnen sie nichts, mit einer Warnung zur Laufzeit wie bei [[NUM-04]]. Grund: `draw` braucht eine Geometrie, und eine Liste von Dreiecken ist die kleinste, die alles Weitere trägt (`triangle`, Karten, Instanzen). Aus PR 280 (P2).

**P2 Instanzen aus einem Raster.** Über die Texel eines Rasters ist `i` der Wert des Texels, Zeile für Zeile ([[RASTER-13]]). Ohne `:instances` ist `i` der Wert `(nothing)` („Ohne Instanzen bleiben die Delegates zweistellig“, E12). Aus PR 280 (P4).

**P3 Kanten von Dreiecken.** Liegt ein Probepunkt genau auf einer Kante des abgebildeten Dreiecks, gehört er zum Dreieck, wenn sie eine obere (waagrecht, das Dreieck darunter) oder eine linke Kante ist: die Regel „oben links“ von Direct3D und Vulkan, im Raum des Ziels. So gehört er von zwei Dreiecken mit gemeinsamer Kante genau einem. Ein Dreieck deckt von beiden Seiten; welche Seite der Kamera zugewandt ist, zählt nicht, denn kein Programm des Korpus zeichnet mit `draw` geschlossene Körper, bei denen man Rückseiten wegließe. Aus PR 280 (P5), mit der Abbildung.

**P4 Mischen je Probepunkt.** Jeder Probepunkt beginnt mit dem Wert des Ziels; jede Form, die ihn deckt, mischt ihren Wert hinein, in der Reihenfolge der Instanzen und darin der Dreiecke (unter K9 A); das Texel bekommt den Mittelwert seiner 16 Punkte. Mischen: `:over` (Vorgabe) z ← s + z·(1 − s.a), `:add` z ← z + s, `:max` je Kanal das Größere, `:replace` z ← s. Bei einem Feld aus `Float` oder einem Vektor ist `:over` wie `:replace`. Felder aus `Int`, `Bool` oder einem Enum haben einen einzigen Probepunkt, die Mitte, und gehen nur mit `:replace`, sonst `E-ZEICHNEN-03`; so schreibt man ein Raster aus Ids für den Treffertest (E12). Aus PR 280 (P6).

**P5 Der Wert des Slots `:fragment`.** Er wird einmal je Texel gerechnet, für den Strahl durch dessen Mitte. In `f` sind die Felder des Eckpunkts aus `Float`, Vektoren und `Color` linear über das Dreieck in der Welt gemischt, an der Stelle, an der dieser Strahl die Ebene des Dreiecks trifft, auch wenn sie knapp außerhalb liegt; die übrigen Felder nimmt `draw` vom ersten Eckpunkt des Dreiecks. Linear in der Welt ist, was GPUs „perspektivisch richtig“ nennen; linear auf dem Bild wäre es nur ohne Perspektive. Ohne `:fragment` ist der Wert `f.color`. Aus PR 280 (P7), mit der Abbildung.

**P6 Ebenen der Slots von `draw`.** `:vertex (fn [v i] …)` rechnet je Eckpunkt, `:fragment (fn [f i] …)` je Pixel, beide auf der GPU; `draw` selbst hat keinen Slot je Instanz. Welche Ebene ein Slot eines Operators der Bibliothek hat, steht in seiner Signatur; Slots je Instanz auf der GPU gibt es bei Operatoren für viele Instanzen (Partikel), die später kommen. Aus PR 280 (P8).

**P7 Ziel und Größe.** Ohne `:size` und ohne `:into` zeichnet `draw` auf ein neues Raster der Größe `(rel 1.0)`; SZ-16 schreibt keines von beiden. Mit beiden ist es `E-ZEICHNEN-02`. Ein neues Ziel ist leer: jede Zahl 0, jede `Color` (0, 0, 0, 0). Ein `:into` gibt ein neues Raster mit dem Inhalt des Ziels als Anfang; dass es an Ort und Stelle geschieht, wenn es sonst niemand hält, ist Optimierung (E12). Aus PR 280 (P9).

**P8 `:grow` und `:offset`.** `:grow (fn [s] g)` zeichnet von der Kurve das Stück vom Anfang bis zum Anteil `g` ihrer Länge in der Welt, mit einem Endpunkt dazwischen; unter 0 zählt `g` als 0, über 1 als 1, ohne `:grow` ist es 1. `:offset (fn [s p u] d)` schiebt jeden Punkt der zerlegten Kurve (P17) um `d` Einheiten der Welt entlang der Normalen der Kurve an ihm, in der Ebene z = 0; `p` ist seine Lage, `u` sein Anteil an der Länge der ganzen Kurve. Diese Punkte sind die Eckpunkte, an denen der Slot rechnet; Griffe verschiebt er nicht, denn an einem Griff hat die Kurve keine Normale. Die Normale ist (r.y, −r.x, 0) mit Länge 1 für die Richtung `r` vom vorigen zum nächsten Punkt (an den Enden die des ersten oder letzten Stücks). Unter der Leinwand-Kamera (K7 A, y nach unten) zeigt sie auf dem Bild links von der Richtung: Ein positives `d` schiebt einen Strich, der nach rechts läuft, nach oben, wie in PR 280. Eine Kurve aus `Vec3` hat keine Ebene, in der ihre Normale eindeutig wäre; `:offset` an ihr ist darum `E-ZEICHNEN-06`, bis ein Programm es braucht. Kein Programm des Korpus zeichnet eine Kurve aus `Vec3`. `:grow` schneidet zuerst, dann schiebt `:offset`. Aus PR 280 (P10), in Einheiten der Welt.

**P9 Die Rechnung beim Zeichnen.** Damit J3 auf das Bit gilt, rechnet das Zeichnen jeden Schritt in `Float` nach [[NUM-02]] und [[NUM-11]], in dieser Folge, und eine Wurzel nach IEEE 754 (`squareRoot`, genau gerundet). Ein Probepunkt liegt im Raum des Ziels bei ((Spalte + (a + 0.5)/4) / B, (Zeile + (b + 0.5)/4) / H) mit a und b von 0 bis 3. Sein Strahl beginnt bei `eye` und hat die Richtung e = f + r·(x − 1/2)·k·B/H + o·(1/2 − y)·k, mit k = 2 tan(`fov`/2) und f, r, o aus N5; ein Punkt eye + t·e des Strahls hat die Tiefe t. Ein Punkt eines Bezier-Stücks ist die Summe der vier Summanden von N52 in ihrer Folge, jede Potenz ein Produkt von links. Eine Röhre deckt ihn, wenn für ein gerades Stück a–b der zerlegten Kurve (P17) mit den Breiten w_a und w_b das Kleinste von |a + s·(b − a) − eye − t·e|² − ((w_a + s·(w_b − w_a))/2)² mit s von 0 bis 1 und t von `near` bis `far` höchstens 0 ist (P18); das Kleinste kommt aus der Lösung der zwei linearen Gleichungen, wenn die Funktion dort eine Mulde hat und die Lösung im Bereich liegt, sonst aus den Rändern s = 0, s = 1, t = `near`, t = `far`, in dieser Folge. Bei gleicher Breite ist das das kleinste Quadrat des Abstands gegen das Quadrat der halben Breite. Ein Dreieck: seine Eckpunkte abgebildet nach N5, dann die drei Kantenfunktionen im Raum des Ziels mit der Regel „oben links“ (P3); ein Dreieck, das vor `near` oder hinter `far` reicht, wird vorher an dieser Ebene geschnitten. Gemischt wird je Probepunkt; der Mittelwert ist die Summe der 16 Werte, Zeile für Zeile, mal 1/16. Ein Ziel aus `Color` nimmt den Mittelwert in 16 Bit ([[RASTER-50]]), am Ende des `draw`. Die Leinwand-Kamera braucht weder `tan` noch eine Wurzel: k ist 1/4, f, r und o sind Achsen. Eine Kamera mit `:fov` braucht `tan`, und dessen Bits sind offen ([[NR-77]]): An ihr hält das Modell an, bis NR-77 beantwortet ist. Auf der GPU gilt [[AN-03]] (F3). Aus PR 280 (P17), mit Strahlen.

**P10 Die Felder der Kamera.** `(camera :eye e :target t :up u :fov w)` mit `:near` und `:far` wahlweise, sonst 0.01 und 1000.0, wie die Bibliotheken von 3D-Werkzeugen es kennen. `:up` hat keine Vorgabe, weil die Welt kein Oben hat (F10). `fov` ist der Öffnungswinkel in der Höhe, in Grad, wie 17-rauch und 25-szene3d ihn an `orbit-camera` schreiben (`:fov 45.0`, `:fov 40.0`). Ist `eye` gleich `target`, liegt `up` in der Blickrichtung, ist `fov` nicht größer als 0 und kleiner als 180 oder `near` nicht größer als 0 und kleiner als `far`, zeichnet `draw` nichts und gibt eine Warnung zur Laufzeit wie bei [[NUM-04]]: Die Kamera ist ein Wert, den der Prüfer nicht kennt.

**P11 Die Tiefe.** Die Tiefe eines Punkts ist sein Abstand entlang der Blickrichtung, in Einheiten der Welt, nicht ein Wert zwischen 0 und 1 wie im Tiefenpuffer einer GPU. Grund: 25-szene3d rechnet mit ihr Nebel, `(exp (* -1.0 (control nebel) g.depth))`, und das geht nur mit einem Abstand. Ein Texel ohne Form hat die Tiefe `far`, weil Unendlich im Modell anhält (Kasten `non-finite` in [[20-expressions]]).

**P12 Breite ist der Durchmesser.** `width` und `:width` geben den Durchmesser der Röhre, nicht ihren Halbmesser, auch das Feld `width` eines Eckpunkts (N55): So heißt das Wort, und so lasen es PR 280 und der Korpus.

**P13 Eine Perspektive.** Jede Kamera in diesem Paket hat Perspektive; auf deiner Karte stand: „Striche sind Tuben im 3D-Raum und werden mit Abstand dünner“. Eine Kamera ohne Perspektive, unter der ein Strich in jedem Abstand gleich breit ist, kommt, wenn ein Programm sie braucht.

**P14 Eckpunkte aus `Vec3`.** Ein Mesh und eine Kurve dürfen Eckpunkte aus `Vec3` haben (für die Kurve sagt es PR 280 N2). Ein Mesh aus `Vec2` liegt wie eine Kurve aus `Vec2` in der Ebene z = 0.

**P15 Die Leinwand hängt am Ziel.** Unter K7 A reicht die Leinwand in x bis B/H: Dieselbe Show zeigt auf einem breiteren Ausgang links dasselbe und rechts mehr. Wand und Display von SZ-16 haben beide 16:9. Wer auf Ausgängen verschiedener Form dasselbe zeigen will, nennt eine Kamera.

**P16 Was `f` bei einer Röhre trägt.** In `:fragment` von `draw-strokes` trägt `f` die Farbe des Strichs als `.color`, als `.u` den Anteil seiner Länge an dem Punkt der Mittellinie, der dem Strahl durch die Mitte des Texels am nächsten kommt, und als `.normal` die Richtung von diesem Punkt zum ersten Punkt der Röhre auf dem Strahl, mit Länge 1; trifft der Strahl die Röhre nicht, zum nächsten Punkt des Strahls. Mit `.normal` kann ein Programm unter K8 A selbst Licht rechnen. `.u` kommt aus PR 280 (P7), `.normal` ist neu.

**P17 Ein Bezier-Stück als gerade Stücke.** Für Deckung, Länge, `:grow`, `:offset` und `.u` zählt jedes Bezier-Stück als 16 gerade Stücke zwischen seinen Punkten bei t = 0, 1/16, 2/16, …, 1 (N56). Grund: Den kleinsten Abstand eines Strahls von einem kubischen Stück gibt keine Formel (er ist die Nullstelle eines Polynoms fünften Grades), und eine Rechnung mit Iteration hätte Bits, die an der Zahl ihrer Schritte hängen. Bei einem Stück, das bis zu einem Zehntel der Bildhöhe spannt, weichen 16 gerade Stücke um weniger als ein Pixel an der Wand mit 1080 Zeilen ab; GPUs zerlegen Kurven ebenso. Gegenposition: zerlegen, bis ein Stück flach genug ist; das spart Stücke, aber ob ein Stück flach genug ist, hängt dann am letzten Bit eines Vergleichs.

**P18 Eine Röhre mit wechselnder Breite.** Ändert sich die Breite entlang der Kurve (F16), ist die Röhre die Vereinigung der Kugeln um die Punkte der Kurve, jede mit der halben Breite dort als Halbmesser (N36). Auf einem geraden Stück der zerlegten Kurve ändert sich die Breite linear zwischen seinen beiden Punkten, und der Strahl trifft die Röhre, wenn die Rechnung von P9 höchstens 0 ergibt. Bei gleicher Breite ist das die Röhre aus PR 280, und jedes Beispiel mit gleicher Breite bleibt, wie es ist.

## Fragen an die Werkzeuge

**T1 Größe der Beispiele.** Zeichnen rechnet je Texel 16 Strahlen gegen jedes Stück jeder Kurve. Das Modell rechnet das nur auf kleinen Rastern schnell genug; die Beispiele nennen ihre Größe mit `size=` ([[ADR-0062]]) und bleiben klein, höchstens 16 × 16. Für SZ-16 an der Wand gibt es keinen Lauf in voller Größe: J3 misst der Treiber, sobald `output` und die Geräte kommen, mit einer kleinen Bezugsgröße. Aus PR 280 (T3).

**T2 Wie die Beispiele zeigen, was gezeichnet ist.** Ein Raster aus `Color` schreibt das Modell so, wie [[RASTER-12]] ein Raster aus Zahlen schreibt, jede Farbe als vier Zahlen in Klammern; eine Kamera als Record. Die genaue Schreibweise legt der Bau fest und nennt sie in „For Johannes“. Aus PR 280 (T2), soweit es das Zeichnen betrifft.

## Folgerungen zum Bestätigen

- **Z1** SZ-16 Zeile 59: `(* (control wobble) (noise2 (+ (* p 0.01) t)))`. Unter K7 A ist `p` eine Lage von 0 bis 16/9 und `(* p 0.01)` fast fest: Der Strich zittert als Ganzes. Und `wobble` bis 0.8 schiebt um bis zu 0,8 Bildhöhen. Der Bau schlägt vor: `(* 0.01 (control wobble) (noise2 (+ (* p 8.0) t)))`. Das ist Text eines Szenarios und kommt einzeln in „For Johannes“. Aus PR 280 (Z3).
- **Z2** F17 im Fehlerkorpus bleibt `E-GPU-03` ([[GPU-39]]); unter K5 A sagt seine Meldung „im Delegate“ statt „im GPU-Delegate“. Aus PR 280 (Z5).
- **Z3** Das Drehbuch von PR 260 schreibt `:width 2.0`; in der Welt unter K7 A ist das ein Strich von zwei Bildhöhen, sobald J2 ihn zeichnet, und der Bau schreibt 0.004. Lagen im Drehbuch stehen in Einheiten der Leinwand, etwa `(PenSample :pos (vec2 0.2 0.5) :pressure 1.0 :tilt (vec2 0.0 0.0))` links auf halber Höhe. Aus PR 280 (Z7), für die Breiten.
- **Z4** Der Satz aus E12 über lavapipe und Golden Images gilt nur noch für den Weg über die GPU (F3); [[ADR-0058]] Karte F6 nannte ihn als Grund, `draw` zu verschieben. Aus PR 280 (Z9).
- **Z5** Damit ein Strich unter dem Stift liegt, muss der Stift Lagen in dem Raum liefern, den die Kamera ohne Angabe zeigt; unter K7 A x von 0 bis Breite durch Höhe der Fläche, die er abtastet, y von 0 oben bis 1 unten. Was ein Gerät liefert, sagt das Paket Geräte und Ausgänge ([[SRC-04]] lässt die Einheit offen); dieses Paket nennt nur, was es dort braucht: Lagen in diesem Raum und Kurven aus Bezier-Stücken nach N51, mit einer Toleranz des Fits in derselben Einheit (F17).
- **Z6** SZ-12 Zeile 84 und 31-daten Zeile 67 rechnen die Breite von Hand mit der Tiefe kleiner. In der Welt könnten sie ihre Linien bei z = Tiefe zeichnen; ihre Operatoren (`draw-lines`) kommen mit Zeichnen Teil 2, und dieser Bau ändert an ihnen nichts.
- **Z7** Von `kern.md` 6.4 zählen danach Nr. 2 über die neuen Regeln zu `draw` und Nr. 4 zusätzlich über N7 und N9; Nr. 1 und Nr. 3 tragen PR 280 und PR 221.
- **Z8** [[RASTER-13]] sagt in seiner Erklärung „Das gilt auch für `draw`, wenn es später kommt (Karte 6)“. Unter jeder Antwort auf K7 liegt die erste Zeile des Ziels oben; unter K7 A liegt dort auch y = 0 der Leinwand. Der Bau gibt [[RASTER-13]] ein Beispiel mit `draw`.
- **Z9** Was in PR 280 unter K1 A stand, ist unter K7 A für die Ebene z = 0 fast dasselbe: Längen in der Höhe des Bildes, `(0, 0)` oben links. Anders sind: x geht auf 16:9 bis 16/9 statt bis 1 (F14), was weiter hinten liegt, ist kleiner, und eine Röhre wird am Rand des Bildes ein wenig breiter (knapp 3 % auf 16:9).
- **Z10** Dein Satz „Gespeichert wird nur die Curve“ braucht unter den Empfehlungen keinen eigenen Satz: Die Welt von SZ-16 hält je Strich einen `Stroke` mit `curve`, `color`, `width` und `born` (Zeile 13); die 16 geraden Stücke je Bezier-Stück (P17) rechnet `draw-strokes` bei jedem Zeichnen und hält sie nicht. Was eine Show über einen Neustart behält, regelt [[ADR-0074]] (Speichern und Laden); dass beim Abspielen nur die Kurven laufen, ist Sache des Pakets „Gemälde und Animation“.

## Neuer Wortlaut

Unter den empfohlenen Antworten. Wo eine Karte anders ausgeht, steht dabei, was sich ändert. Die Nummern gelten in diesem Dokument; „aus N…“ nennt die Nummer im Dokument von PR 280.

**Welt und Kamera** (neues Kapitel 76-camera, Präfix `CAM`)

- N1: „Die Welt des Zeichnens hat drei Achsen x, y und z mit gleicher Einheit und ist rechtshändig.“
- N2: „Eine Lage `Vec2` (x, y) beim Zeichnen ist der Punkt (x, y, 0) der Welt.“
- N3: „Eine Kamera ist ein Wert vom Typ `Camera` mit den Feldern `eye`, `target` und `up` vom Typ `Vec3` und `fov`, `near` und `far` vom Typ `Float`.“
- N4: „`(camera :eye e :target t :up u :fov w)` ist die Kamera am Ort `e`, die auf `t` blickt, mit `u` als Richtung nach oben und dem Öffnungswinkel `w` in der Höhe, in Grad; ohne `:near` ist `near` 0.01, ohne `:far` ist `far` 1000.0.“
- N5: „Eine Kamera bildet einen Punkt q der Welt in den Raum des Ziels ab: Mit f, der Richtung von `eye` zu `target`, r = f × `up` und o = r × f, alle drei mit Länge 1, v = q − `eye` und k = 2 tan(`fov`/2) liegt er bei x = 1/2 + (v·r) / ((v·f)·k·B/H) und y = 1/2 − (v·o) / ((v·f)·k), für ein Ziel mit B × H Texeln.“
- N6: „Die Tiefe eines Punkts ist v·f; was eine Tiefe unter `near` oder über `far` hat, zeichnet nichts.“
- N7 (K7): „Ohne `:camera` zeichnet `draw` mit der Leinwand-Kamera seines Ziels: Sie blickt aus (B/2H, 1/2, −4) auf (B/2H, 1/2, 0), mit (0, −1, 0) als `up`, k = 1/4, `near` 0.01 und `far` 1000.0.“ Unter K7 B: „… aus (0, 0, 8) auf (0, 0, 0), mit (0, 1, 0) als `up` …“. Unter K7 C: „`draw` ohne `:camera` ist `E-KAMERA-01`.“
- N8: „Ist `eye` gleich `target`, liegt `up` in der Blickrichtung, ist `fov` nicht größer als 0 und kleiner als 180 oder `near` nicht größer als 0 und kleiner als `far`, zeichnet `draw` nichts und gibt eine Warnung zur Laufzeit.“
- N9: „Bei `draw` meint [[RASTER-12]] den Raum des Ziels, in dem Texel und Probepunkte liegen; die Lagen der Eckpunkte liegen in der Welt.“ (F14)

**Mesh** (Kapitel 68-draw, Präfix `DRAW`)

- N10 (aus N1): „Ein Mesh ist ein unveränderlicher Wert wechselnder Größe; sein Typ nennt den Eckpunkt: `(Mesh V)`.“
- N11 (aus N2): „Der Eckpunkt eines Mesh ist `Vec2`, `Vec3` oder ein Record mit dem Feld `pos` von einem dieser Typen.“
- N12 (aus N3): „`Mesh` ohne den Typ des Eckpunkts oder mit einem anderen Eckpunkt ist `E-ZEICHNEN-01`.“
- N13 (aus N5): „`(mesh xs)` ist das Mesh, in dem je drei aufeinanderfolgende Eckpunkte der Liste `xs` ein Dreieck sind; ein oder zwei übrige zeichnen nichts und geben eine Warnung zur Laufzeit.“

**`draw`** (68-draw)

- N14 (aus N7): „`draw` ist ein eingebauter Operator: `(draw g …)` zeichnet das Mesh `g`, wie seine Kamera es sieht, in ein Raster und ergibt dieses Raster.“
- N15 (aus N8): „Das Ziel von `draw` ist ein neues Raster der Größe `:size` oder, mit `:into z`, ein neues Raster mit dem Inhalt von `z`; ohne beide ist die Größe `(rel 1.0)`.“
- N16 (aus N9): „`:size` und `:into` an einem Aufruf sind `E-ZEICHNEN-02`.“
- N17 (aus N10): „Ein neues Ziel ist leer: jede Zahl 0, jedes `Bool` false, jede `Color` (0, 0, 0, 0), jedes Enum sein erster Fall; hat der einen Payload, ist es `E-ZEICHNEN-03`.“
- N18 (aus N11): „Mit `:instances xs` zeichnet `draw` die Geometrie einmal je Instanz: je Element einer Liste oder `Seq`, je belegtem Platz eines Pools, je Texel eines Rasters; ohne `:instances` einmal.“
- N19 (aus N12): „Die Instanzen kommen in der Reihenfolge ihrer Sammlung, ein Pool nach Plätzen, ein Raster Zeile für Zeile; mit `:order (fn [i] k)` nach `k` aufsteigend, Gleiche in der Reihenfolge der Sammlung.“
- N20 (aus N13): „Über die Texel eines Rasters ist `i` der Wert des Texels; ohne `:instances` ist `i` `(nothing)`.“
- N21 (aus N14): „Ein Slot ist ein Delegate mit Ebene: je Instanz auf der CPU, je Instanz auf der GPU, je Eckpunkt oder je Pixel; welche, sagt die Signatur des Operators.“
- N22 (aus N15): „Ein Slot je Instanz auf der GPU, je Eckpunkt oder je Pixel ist ein GPU-Slot im Sinn von [[GPU-05]]; ein Slot je Instanz auf der CPU ist kein GPU-Körper.“
- N23 (aus N16): „`draw` hat die Slots `:vertex (fn [v i] …)` je Eckpunkt und `:fragment (fn [f i] …)` je Pixel.“
- N24 (aus N17): „`:vertex` gibt den Eckpunkt mit seiner Lage in der Welt, die dann die Kamera abbildet; ohne `:vertex` bleibt er, wie er ist.“
- N25 (aus N18): „`:fragment` rechnet einmal je Texel für den Strahl durch dessen Mitte; in `f` sind die Felder des Eckpunkts aus `Float`, Vektoren und `Color` linear über das Dreieck in der Welt gemischt, die übrigen vom ersten Eckpunkt des Dreiecks.“
- N26 (aus N19): „Gibt `:fragment` eine `Color`, ist das Ziel ein Raster aus `Color`; gibt es einen Record, ein Record aus Rastern; ohne `:fragment` ist der Wert `f.color`.“
- N27 (K2, aus N20): „Ein Texel hat 16 Probepunkte, in vier Reihen zu vier, jeder in der Mitte seines Sechzehntels.“ Unter K2 B: „Ein Texel hat einen Probepunkt, seine Mitte.“
- N28 (aus N21): „Ein Dreieck deckt, von der Kamera abgebildet, die Probepunkte in seinem Inneren und auf seinen oberen und linken Kanten; was davon eine Tiefe unter `near` oder über `far` hat, deckt nichts.“
- N29 (K9, aus N22): „Jeder Probepunkt beginnt mit dem Wert des Ziels, jede Form, die ihn deckt, mischt ihren Wert hinein, in der Reihenfolge der Instanzen und in einer Instanz der Dreiecke, und das Texel bekommt den Mittelwert seiner Probepunkte.“ Unter K9 B: „…, und von den Formen, die ihn decken, mischt nur die mit der kleinsten Tiefe …“; N34 gilt dann immer, und `:depth true` gibt nur das Feld `depth` dazu.
- N30 (aus N23): „Mischen ist `:over` (Vorgabe): z ← s + z·(1 − s.a); `:add`: z ← z + s; `:max`: je Kanal das Größere; `:replace`: z ← s; bei einem Feld aus `Float` oder einem Vektor ist `:over` wie `:replace`.“
- N31 (aus N24): „Ein Feld aus `Int`, `Bool` oder einem Enum hat einen einzigen Probepunkt, die Mitte des Texels, und geht nur mit `:replace`; mit einer anderen Art zu mischen ist es `E-ZEICHNEN-03`.“
- N32 (aus N26): „`draw` steht nur auf oberster Ebene; in einem GPU-Körper ist es `E-ZEICHNEN-04`.“
- N33: „Mit `:camera c` zeichnet `draw` mit der Kamera `c`.“
- N34 (K9): „Mit `:depth true` hat jeder Probepunkt eine Tiefe, anfangs `far` oder die Tiefe des Ziels, und eine Form mischt nur in einen Probepunkt, an dem ihre Tiefe kleiner ist, und gibt ihm dann ihre.“
- N35: „Mit `:depth true` ergibt `draw` einen Record aus Rastern mit dem Feld `depth`, je Texel der kleinsten Tiefe seiner Probepunkte, und den Feldern des Werts von `:fragment`, bei einer `Color` dem Feld `color`; mit `:into` nimmt es die Tiefe aus dem Feld `depth` des Ziels, und hat das Ziel keins, ist es `E-ZEICHNEN-07`.“

**`draw-strokes`** (68-draw)

- N36 (aus N27): „Ein Strich ist eine Röhre: die Punkte der Welt, deren Abstand von einem Punkt seiner Kurve höchstens die halbe Breite des Strichs an diesem Punkt ist; er deckt einen Probepunkt, wenn der Strahl der Kamera durch ihn die Röhre zwischen `near` und `far` trifft.“
- N37 (aus N28): „`draw-strokes` zeichnet je Element einer Sammlung einen Strich entlang seiner Kurve, mit `:size`, `:into`, `:blend`, `:order`, `:camera` und `:depth` wie `draw`.“
- N38 (K4, aus N29): „Ein Zeichen-Operator der Bibliothek liest von einem Element die Felder, die seine Signatur nennt, und ein Slot gleichen Namens ersetzt das Feld.“ Unter K4 B und C entfällt N38, und N39 nennt ein Interface oder Pflicht-Slots.
- N39 (aus N30): „`draw-strokes` liest `curve`, eine Kurve, `width`, eine `Float`, `color`, eine `Color`, und, wenn es das gibt, `id`; fehlt eines der drei ersten, sein Slot und, bei `width` und `color`, das Feld gleichen Namens am Eckpunkt der Kurve, ist es `E-ZEICHNEN-05` am Aufruf.“
- N40 (K3, aus N31): „Elemente mit gleichem `id` sind ein Strich: Jeder Probepunkt, den eines ihrer Stücke deckt, mischt einmal, mit der Farbe des letzten Stücks, das ihn deckt, an der Stelle des ersten Stücks in der Reihenfolge.“ Unter K3 A entfällt N40, und `id` aus N39; unter C ebenso, und SZ-16 wird umgeschrieben.
- N41 (K5, aus N32): „`:width (fn [s] …)`, `:color (fn [s] …)` und `:grow (fn [s] …)` rechnen je Instanz auf der CPU, `:offset (fn [s p u] …)` je Eckpunkt und `:fragment (fn [f s] …)` je Pixel.“ Unter K5 B: „… rechnen je Instanz auf der GPU …“.
- N42 (aus N33): „`:grow` gibt den Anteil `g` der Länge, den der Strich von seinem Anfang an zeigt, mit einem Endpunkt dazwischen; `g` unter 0 zählt als 0, über 1 als 1, und ohne `:grow` ist `g` 1.“
- N43 (aus N34): „`:offset` gibt `d`, und jeder Punkt der zerlegten Kurve rückt um `d` entlang der Normalen der Kurve an ihm; `p` ist seine Lage, `u` sein Anteil an der Länge, und ohne `:offset` ist `d` 0.“
- N44 (aus N35): „Die Normale an einem Punkt der zerlegten Kurve ist (r.y, −r.x, 0) mit Länge 1 für die Richtung `r` vom vorigen zum nächsten Punkt, an den Enden die des ersten oder letzten Stücks; `:grow` schneidet, bevor `:offset` schiebt.“
- N45: „`:offset` an einer Kurve mit Eckpunkten aus `Vec3` ist `E-ZEICHNEN-06`.“
- N46 (aus N36): „In `:fragment` trägt `f` die Farbe des Strichs als `.color`, als `.u` den Anteil seiner Länge an dem Punkt der Mittellinie, der dem Strahl durch die Mitte des Texels am nächsten kommt, und als `.normal` die Richtung von dort zum ersten Punkt der Röhre auf dem Strahl, mit Länge 1, oder, trifft er sie nicht, zum nächsten Punkt des Strahls.“
- N47 (K8): „Eine Röhre hat in jedem Probepunkt, den sie deckt, die Farbe ihres Strichs.“ Unter K8 B: „… die Farbe ihres Strichs mal dem Kosinus des Winkels zwischen `.normal` an der getroffenen Stelle und der Richtung zur Kamera.“
- N48: „Die Breite eines Strichs ist der Durchmesser seiner Röhre in Einheiten der Welt.“

**Die Kurve** (68-draw; kommt hierher, wenn PR 280 seine Karte mit A beantwortet bekommt, F15, F16)

- N49 (aus N2 von PR 280): „Der Eckpunkt einer Kurve ist `Vec2`, `Vec3` oder ein Record mit dem Feld `pos` von einem dieser Typen.“
- N50: „`Curve` mit einem anderen Eckpunkt ist `E-ZEICHNEN-01`.“ (Ohne den Typ des Eckpunkts sagt es PR 280.)
- N51: „Die Eckpunkte einer Kurve wechseln als Anker und Griffe, A G G A G G A …, und je zwei Anker mit den zwei Griffen zwischen ihnen sind ein kubisches Bezier-Stück.“
- N52: „Ein Stück aus den Ankern a und d und den Griffen b und c geht durch die Punkte (1 − t)³·a + 3(1 − t)²t·b + 3(1 − t)t²·c + t³·d für t von 0 bis 1.“
- N53: „Ein oder zwei Eckpunkte nach dem letzten vollen Stück und eine Kurve mit weniger als vier Eckpunkten zeichnen nichts und geben eine Warnung zur Laufzeit.“
- N54: „Felder des Eckpunkts aus `Float`, Vektoren und `Color` gehen entlang eines Stücks nach der Formel von N52; die übrigen nimmt ein Punkt vom Anker am Anfang seines Stücks.“
- N55: „Hat der Eckpunkt einer Kurve das Feld `width` oder `color`, ist die Breite oder Farbe des Strichs an einem Punkt die des Elements mal der des Feldes dort, je Kanal, und hat das Element keine, die des Feldes.“
- N56: „Für Deckung, Länge, `:grow`, `:offset` und `.u` ist ein Bezier-Stück die Folge der 16 geraden Stücke zwischen seinen Punkten bei t = 0, 1/16, 2/16, …, 1.“

**Der Stift** (kein Satz dieses Pakets; Z5, F17)

Was der Stift liefert, auch dass seine Kurven aus Bezier-Stücken nach N51 bestehen, sagt das Paket Geräte und Ausgänge. Gezählt sind darum 56 Sätze.

## Beispiele zu den Sätzen

Unter den empfohlenen Antworten: Leinwand-Kamera nach K7 A, Deckung nach K2 A, flach nach K8 A, Reihenfolge nach K9 A. Weiß ist `(rgb 1.0 1.0 1.0)`; `m` ist das Mesh `(mesh [(vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 0.0 1.0)])`.

| Satz | Programm | Ergebnis |
| --- | --- | --- |
| N1, N2 | `(draw-strokes [(Spur :curve (curve [(vec3 0.25 0.75 0.0) (vec3 0.25 0.75 0.0) (vec3 3.75 0.75 0.0) (vec3 3.75 0.75 0.0)]) :width 0.5 :color weiß)])` bei 8 × 2 | wie dasselbe mit `vec2` statt `vec3`: Zeile 0 nichts, Zeile 1: 0.9375, sechsmal 1.0, 0.9375 |
| N3, N4 | `(let [c (camera :eye (vec3 0.0 0.0 -4.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 -1.0 0.0) :fov 40.0)] c.near)` | 0.01 |
| N4, N5 | `(draw m :camera (camera :eye (vec3 0.5 0.5 -4.0) :target (vec3 0.5 0.5 0.0) :up (vec3 0.0 -1.0 0.0) :fov 14.25))` | hält an: `tan` ([[NR-77]], P9) |
| N5, N7 | auf 16 × 9 unter der Leinwand: die Punkte (0, 0, 0), (16/9, 1, 0), (8/9, 0.5, 4) und (0, 0, 4) | bei (0, 0), (1, 1), (0.5, 0.5) und (0.25, 0.25) im Raum des Ziels: Was doppelt so weit weg ist, rückt halb so weit von der Mitte |
| N6 | ein Dreieck mit allen Eckpunkten bei z = −3.995, vor der Leinwand-Kamera | nichts gezeichnet: Tiefe 0.005 liegt unter `near` |
| N7 (K7) | das Beispiel in F11 | die Zeilen unter A |
| N8 | `(draw m :camera (camera :eye (vec3 0.0 0.0 0.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 40.0))` | ein leeres Raster und eine Warnung zur Laufzeit; das Modell prüft die Kamera vor `tan` |
| N9 | `(generate (rel 1.0) (fn [p] p.uv.x))` und `(draw m)` auf 16 × 9 | `p.uv.x` geht von 0 bis 1 über die Breite; die Ecke (1, 0) von `m` liegt bei 9/16 der Breite |
| N10, N11 | `(let [g (mesh [(vec3 0.0 0.0 0.0) (vec3 1.0 0.0 0.0) (vec3 0.0 1.0 0.0)])] 1)` | 1; `g` ist ein `(Mesh Vec3)` |
| N12 | `(defrecord Form (mesh Mesh))` | `E-ZEICHNEN-01` |
| N12 | `(mesh [1.0 2.0 3.0])` | `E-ZEICHNEN-01`: `Float` ist kein Eckpunkt |
| N13 | `(draw (mesh [(vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 0.0 1.0) (vec2 1.0 1.0)]) :fragment (fn [f i] weiß))` bei 2 × 2 | ein Dreieck; der vierte Punkt zeichnet nichts und gibt eine Warnung zur Laufzeit; Werte wie im nächsten Beispiel |
| N14, N17, N26, N28, N29 | `(draw m :fragment (fn [f i] weiß))` bei 2 × 2 | Deckung oben 1.0, 0.375; unten 0.375, 0.0; Farbe = Deckung mal (1, 1, 1, 1). Auf einem quadratischen Ziel fällt die Leinwand mit dem Raum des Ziels zusammen, und das sind die Zahlen aus PR 280: In Texel (1, 0) liegen 6 der 16 Punkte im Dreieck und 4 genau auf der Diagonalen, einer rechten Kante; sie zählen nicht (N28) |
| N28, N29 | dazu das Dreieck `(vec2 1.0 0.0) (vec2 1.0 1.0) (vec2 0.0 1.0)` im selben Mesh | oben 1.0, 1.0; unten 1.0, 1.0: Die 4 Punkte auf der Diagonalen gehören dem zweiten Dreieck |
| N11, N28 | dasselbe Dreieck wie `m`, aber mit `(vec3 … 4.0)`, also bei z = 4, bei 2 × 2 | doppelt so weit weg, halb so groß, zur Mitte hin: Ecken bei (0.25, 0.25), (0.75, 0.25), (0.25, 0.75); Deckung oben 0.25, 0.0625; unten 0.0625, 0.0 |
| N15, N16 | `(draw m :size (rel 1.0) :into bild)` | `E-ZEICHNEN-02` |
| N18, N24 | `(draw m :instances [(vec2 0.0 0.0) (vec2 0.5 0.0)] :vertex (fn [v i] (+ v i)) :fragment (fn [f i] weiß))` bei 2 × 2 | zwei Dreiecke, das zweite um eine halbe Einheit nach rechts: Deckung oben 1.0, 1.0; unten 0.375, 0.375 |
| N19 | dieselben Instanzen mit `:blend :replace` und `:fragment (fn [f i] (rgb i.x 0.0 0.0))` | Texel (1, 0): Rot 0.5, weil das zweite Dreieck zuletzt alle 16 Punkte ersetzt; mit `:order (fn [i] (- i.x))` zuerst das zweite, dann ersetzt das erste 6 Punkte: Rot 0.3125. Deckkraft beide Male 1.0 |
| N20 | `(draw m :fragment (fn [f i] weiß))` ohne `:instances` | einmal gezeichnet, `i` ist `(nothing)` |
| N22, N32 | `(generate (rel 1.0) (fn [p] (draw m)))` | `E-ZEICHNEN-04` |
| N23, N24 | ohne `:vertex` | wie mit `:vertex (fn [v i] v)` |
| N25 | Eckpunkte mit Feld `hell` 0.0, 1.0, 0.0 und `:fragment (fn [f i] (rgb f.hell f.hell f.hell))` bei 2 × 2 | in Texel (0, 0) ist `f.hell` 0.25 (Mitte (0.25, 0.25), linear gemischt; in der Ebene z = 0 ist linear in der Welt dasselbe wie auf dem Bild) |
| N26 | `(defrecord Lage (farbe Color) (nr Int))` und `(draw m :blend :replace :fragment (fn [f i] (Lage :farbe weiß :nr 7)))` bei 2 × 2 | ein Record aus zwei Rastern: `farbe` mit Deckkraft oben 1.0, 0.375, unten 0.375, 0.0; `nr` 7 in Texel (0, 0), dessen Mitte das Dreieck deckt, sonst 0 |
| N27 (K2) | der Strich von F2 auf 4 × 4 | die Tabelle in F2 |
| N30 | ein weißes Dreieck mit Deckkraft 0.5 zweimal mit `:over` über demselben Texel | a = 0.5, dann 0.5 + 0.5·0.5 = 0.75 |
| N30 | dasselbe mit `:max` | 0.5 |
| N31 | `:fragment` gibt einen Record mit Feld `nr` (`Int`) und `:blend :over` | `E-ZEICHNEN-03` |
| N31 | dasselbe mit `:blend :replace` | `nr` in jedem Texel, dessen Mitte das Dreieck deckt |
| N33 | `(draw m :camera (camera …))` mit derselben Kamera, die N7 ohne Angabe nimmt | hält an wie N4 (`tan`); ohne `:camera` dieselben Pixel ohne `tan` |
| N34, N35 | auf 2 × 2 zuerst ein blaues Dreieck `(vec3 0.0 0.0 -1.0) (vec3 4.0 0.0 -1.0) (vec3 0.0 4.0 -1.0)`, dann ein rotes `(vec3 0.0 0.0 0.0) (vec3 4.0 0.0 0.0) (vec3 0.0 4.0 0.0)`, beide decken das ganze Ziel | ohne `:depth`: überall rot (der spätere liegt oben); mit `:depth true`: überall blau, und `depth` ist in jedem Texel 3.0 |
| N35 | `(draw m :depth true :fragment (fn [f i] weiß))` bei 2 × 2 | `color` wie oben; `depth` oben 4.0, 4.0; unten 4.0, 1000.0 (Texel (1, 1) hat keine Form) |
| N35 | `(draw m :depth true :into bild)` mit `bild` einem Raster aus `Color` | `E-ZEICHNEN-07` |
| N36, N37, N39 | `(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color)) (draw-strokes [(Spur :curve (curve [(vec2 0.25 0.75) (vec2 0.25 0.75) (vec2 3.75 0.75) (vec2 3.75 0.75)]) :width 0.5 :color weiß)])` bei 8 × 2 | Zeile 0 nichts; Zeile 1: 0.9375, sechsmal 1.0, 0.9375, mal (1, 1, 1, 1) |
| N36 | ein Strich bei z = 0 und derselbe bei z = 4, je `:width 0.25`, waagrecht über ein Ziel mit 8 × 8 | bei z = 0 die Zeilen 3 und 4 ganz (1.0); bei z = 4 dieselben Zeilen halb (0.5): halb so breit |
| N39 | dasselbe ohne Feld `width` | `E-ZEICHNEN-05` in der Zeile des Aufrufs |
| N39 | ohne Feld `width`, mit `:width (fn [s] 0.5)` | wie das erste |
| N40 (K3) | das Beispiel von F4 | die Zeile B |
| N41 (K5) | das Beispiel von F6 | gezeichnet |
| N42 | `:grow (fn [s] 0.5)` am Strich bei 8 × 2 oben | gezeichnet bis (2.0, 0.75) mit rundem Ende: Zeile 1: 0.9375, 1.0, 1.0, 1.0, 0.375, 0, 0, 0 |
| N42 | `:grow (fn [s] 2.0)` | wie ohne `:grow` |
| N43, N44 | `:offset (fn [s p u] 0.25)` am Strich bei 8 × 2 oben | der Strich rückt nach oben auf y = 0.5, auf die Grenze der beiden Zeilen: beide Zeilen achtmal 0.5 |
| N45 | `(draw-strokes [(Spur3 :curve (curve [(vec3 0.0 0.0 0.0) (vec3 0.0 0.0 0.0) (vec3 1.0 0.0 0.0) (vec3 1.0 0.0 0.0)]) …)] :offset (fn [s p u] 0.1))` | `E-ZEICHNEN-06` |
| N46 | `:fragment (fn [f s] (rgb f.u f.u f.u))` am Strich `(curve [(vec2 -1.0 0.5) (vec2 -1.0 0.5) (vec2 2.0 0.5) (vec2 2.0 0.5)])` mit Breite 0.5 bei 8 × 8 | in Texel (4, 3) ist `f.u` etwa 0.5196 und `f.normal` etwa (0, −0.2348, −0.9720): Der Strahl trifft die Röhre auf der Seite zur Kamera, ein wenig oberhalb der Mitte |
| N47 (K8) | das Beispiel in F12 | die Zeile A |
| N48 | `:width 0.25` auf 4 × 4 | ein Texel breit (Beispiel in F2) |
| N49 | `(let [k (curve [(vec3 0.0 0.0 1.0) (vec3 1.0 0.0 1.0) (vec3 2.0 0.0 1.0) (vec3 3.0 0.0 1.0)])] 1)` | 1; `k` ist eine `(Curve Vec3)` |
| N49 | der Strich eines Stifts: `(Curve PenSample)` ([[SRC-04]]) | erlaubt: `PenSample` hat das Feld `pos` vom Typ `Vec2` |
| N50 | `(curve [1.0 2.0 3.0 4.0])` | `E-ZEICHNEN-01`: `Float` ist kein Eckpunkt |
| N50 | `(defrecord Spur (curve (Curve Int)))` | `E-ZEICHNEN-01` |
| N51, N52 | der Bogen in F15 auf 8 × 8 | die Tabelle in F15; der höchste Punkt ist (0.5, 0.25), bei t = 1/2: 1/8·0 + 3/8·0 + 3/8·1 + 1/8·1 = 0.5 in x, 1/8·1 + 0 + 0 + 1/8·1 = 0.25 in y |
| N51 | `(curve [a a b b])` | ein gerades Stück von `a` nach `b`; jedes Beispiel oben mit vier Eckpunkten zeichnet so eine gerade Röhre |
| N53 | `(curve [(vec2 0.25 0.75) (vec2 0.25 0.75) (vec2 3.75 0.75) (vec2 3.75 0.75) (vec2 4.0 0.0)])` als Kurve des Strichs bei 8 × 2 oben | wie mit vier Eckpunkten, und eine Warnung zur Laufzeit: der fünfte zeichnet nichts |
| N53 | `(curve [(vec2 0.0 0.0) (vec2 1.0 0.0)])` | nichts gezeichnet, eine Warnung zur Laufzeit |
| N54 | die Kurve aus `Breit` in F16, bei t = 1/2 | Lage (2.0, 0.75), Feld `width` 1/8·0.5 + 3/8·0.5 + 3/8·1.5 + 1/8·1.5 = 1.0 |
| N55 | dieselbe Kurve mit `:width 0.5` am Element, bei 8 × 2 | Breite 0.25 links, 0.5 in der Mitte, 0.75 rechts; Zeilen wie in F16 |
| N55 | dieselbe Kurve, das Element ohne `width` und ohne Slot `:width` | Breite 0.5 bis 1.5, das Feld allein; kein `E-ZEICHNEN-05` |
| N55 | ein Strich mit `:color (rgb 1.0 1.0 1.0)` und Eckpunkten mit `color` `(rgb 1.0 0.0 0.0)` | rot |
| N56 | `:grow (fn [s] 0.5)` am geraden Stück `(curve [(vec2 0.25 0.75) (vec2 0.25 0.75) (vec2 3.75 0.75) (vec2 3.75 0.75)])` | bis (2.0, 0.75): Die 16 Stücke liegen auf der Geraden, aber nicht gleich lang, denn mit den Griffen auf den Ankern läuft t am Anfang und am Ende langsamer; gezählt wird die Länge, nicht t (Beispiel N42) |

## Was der Bau an entschiedenen Regeln ändert

- [[RASTER-12]]: Wortlaut bleibt; N9 sagt, was er bei `draw` meint (F14). Ein Beispiel mit `draw` auf 16 × 9 zeigt den Unterschied (N9).
- [[RASTER-13]]: ein Beispiel mit `draw`; die Erklärung sagt „Das gilt auch für `draw`, wenn es später kommt (Karte 6)“, und das Beispiel zeigt es (Z8).
- [[RASTER-53]]: ein Beispiel mit `draw` und `rgba`.
- [[GPU-28]]: Unter K5 A fällt sein Beispiel (`:color` an `draw-strokes`) unter [[GPU-39]]; es bekommt eines an `:fragment` (F6).
- [[GPU-24]], [[GPU-05]], [[PURE-11]], [[GPU-68]]: bekommen Beispiele mit `draw`; ihr Wortlaut bleibt.
- [[GPU-16]]: Seine Erklärung nimmt `draw` aus („`draw` kommt später“); der Bau gibt ihm ein Beispiel mit `draw` (F3).
- `kern.md` 9.2: Unter K5 A gehört der Fall F17 zur Zeile „Geometrie im Delegate lesen“; der Text von `kern.md` bleibt, der Bau sagt es bei [[GPU-28]] und [[GPU-39]].
- SZ-16: Zeile 59 nach Z1; die Seite [[SZ-16]] nennt die Halte nach dem Bau. Das Drehbuch von PR 260 bekommt Breiten in der Welt (Z3).
- Beispiele, die heute an `draw-strokes` halten und danach rechnen oder einen Fehler geben: [[GPU-28]] (Klasse C).

Jede dieser Änderungen nennt der Bau einzeln in „For Johannes“.

## Neue Codes

| Code | Wann | Satz |
| --- | --- | --- |
| `E-ZEICHNEN-02` | `:size` und `:into` an einem Aufruf | N16 |
| `E-ZEICHNEN-03` | ein Feld aus `Int`, `Bool` oder Enum nicht mit `:replace`, oder ein Enum, dessen erster Fall einen Payload hat, in einem neuen Ziel | N31, N17 |
| `E-ZEICHNEN-04` | `draw` in einem GPU-Körper | N32 |
| `E-ZEICHNEN-05` | ein Feld, das ein Zeichen-Operator liest, fehlt, und kein Slot ersetzt es | N39 |
| `E-ZEICHNEN-06` | `:offset` an einer Kurve aus `Vec3` | N45 |
| `E-ZEICHNEN-07` | `:depth true` mit `:into` auf ein Ziel ohne Feld `depth` | N35 |
| `E-KAMERA-01` | nur unter K7 C: `draw` ohne `:camera` | N7 |

`E-ZEICHNEN-01` (Geometrie ohne oder mit falschem Eckpunkt) bringt PR 280 für `Curve` ohne Eckpunkt; N50 nimmt ihn für einen falschen Eckpunkt einer Kurve, N12 für `Mesh` mit.

## Nicht in diesem Paket

| Was | Wohin | Warum |
| --- | --- | --- |
| Gemälde und Gruppen aus vielen Kurven, im Raum platziert, skaliert und animiert; Animationskurven; `fit-curve` für Live-Eingabe und für Malen mit bewegter Kamera; eine Show, in der nur Kurven laufen | ein Paket „Gemälde und Animation“ nach diesem, mit einem neuen Szenario aus deinem Bild (meine Karte zum Zuschnitt, empfohlen) | kein Programm zeigt es heute; F17, Z10 |
| `render`, `Scene`, Licht, Material, Schatten (25-szene3d, 28-ledraum) | ein Paket Szenen, nach diesem | eigene Werte und Passes; dort gehört auch Licht hin (K8) |
| `orbit-camera`, `camera-ray` (17-rauch, 25-szene3d, 28-ledraum) | Bibliothek Teil 2 oder das Paket Szenen | Bibliothek über `camera` (N4) |
| Volumen und `generate` in 3D (17-rauch) | ein eigenes Paket | E9, V1; kein Zeichnen |
| Eine Kamera ohne Perspektive | wenn ein Programm sie braucht | P13 |
| Gesetzter Text: `text`, `draw-text` | mit Text in Bibliothek Teil 2 oder einem eigenen Paket | braucht Schriften und ihre Bits |
| `draw-points`, `draw-lines`, `draw-circle`, `draw-circles`, `draw-polyline`, `draw-rings`, `draw-instances`, `draw-cards`, `triangle` | Zeichnen Teil 2 (Bibliothek über `draw`, E12) | SZ-16 braucht sie nicht; K7, K8, K2, K4 gelten für sie |
| Treffertest | mit dem Szenario, das ihn braucht | F9 |
| `noise2`, `smoothstep`, `shift-hue`, `fade`, `paper-grain`, `tan` und `sin` mit festen Bits | Bibliothek Teil 2 | [[NR-77]] |
| `pen-overlay`, `output`, `Venue`, was `Pen` liefert, mit `OneEuro` und `FitCurve` | Geräte und Ausgänge | Z5, F17 |
| Druck als Breite je Punkt: ein Operator, der die Eckpunkte einer Kurve umrechnet (`pressure` zu `width`) | Bibliothek Teil 2 | F16 trägt die Breite je Punkt, sobald der Eckpunkt ein Feld `width` hat; in PR 280 P3 |
| `:offset` an Kurven aus `Vec3` | wenn ein Programm es braucht | P8 |
| Operatoren, die eine Kurve lesen oder verlängern (`points`, `length-of`, `extend`) | Bibliothek Teil 2 | unter K3 A und B braucht SZ-16 keinen |
| Mehrere `draw` in einem Pass, Geometrie aus einem nativen Operator auf der GPU | die Engine | E12 nennt beides; es ändert keinen Wert |
| `Curve`, `over`, `Id`, Zufall | PR 280 | dort entschieden |

## Überschneidungen mit offenen Pull Requests

- **Kurve, Id und Zufall (PR 280).** Bringt `Curve` (N1, N3, N4; unter seiner Karte A ohne N2 und ohne Form), die Regel, dass Weitergeben kein Lesen ist (N6), `over`, das Kapitel 68-draw und `E-ZEICHNEN-01`. Dieses Paket baut darauf und wird nach seinem Merge gebaut. Die Nummern der Regeln in 68-draw schließen an die von PR 280 an. ADR-0092 und ADR-0093 gehören PR 280.
- **Inkrementelles Rechnen (PR 247).** Trägt das Hochladen nur bei Änderung (`kern.md` 6.4 Nr. 1, zweiter Teil); das gilt für Meshes wie für Kurven.
- **Kern-Verweise (PR 221).** Zählt `kern.md` 6.4 Nr. 3 und 4 über [[RASTER-53]], [[RASTER-12]], [[RASTER-13]]; N7 und N9 tragen Nr. 4 für die Welt.
- Der Bau nimmt `main` einmal, wenn PR 280 gemergt ist, und prüft die Ids dann noch einmal.

## Belege

- Korpus: `grep` über `korpus/neu/` und `korpus/` nach `(draw`, `:camera` und `:depth`: kein `(draw ` von Hand; Zeichen-Operatoren in SZ-16, 15, 24, 26, 31, 33, 36, SZ-03, SZ-06, SZ-11, SZ-12 und weiteren des alten Korpus, alle ohne Kamera; Kameras nur in 17-rauch, 25-szene3d und 28-ledraum, über `orbit-camera` und `render`; `:depth` an Zeichen-Operatoren nirgends (an `history` und an Modulatoren mit anderer Bedeutung).
- Die Deckungen in F11, F12, F13, F2, F4, F15, F16 und in den Beispielen mit Röhren hat ein kleines Skript gerechnet, das N5, N7, N27, N29, N36, N40, N47, N52, N55, N56 und P18 umsetzt, mit Zahlen doppelter Genauigkeit; keine der Deckungen hängt an einem letzten Bit. Es liegt nicht im Repository. Die Beispiele mit Dreiecken in der Ebene z = 0 auf quadratischen Zielen sind die aus PR 280, weil die Leinwand-Kamera dort genau abbildet; die bei z = 4 habe ich von Hand gerechnet.
- Ids geprüft am 19.12.2026 an `main` 57aa236 und den Zweigen der Pull Requests 221 (ADR-0078), 247 (ADR-0085, 71-incremental) und 280 (ADR-0092, ADR-0093, 68-draw, 75-identity): ADR-0094 frei und in keinem Issue genannt; Kapitel 76 frei; Präfix `CAM` frei; `E-ZEICHNEN-02` bis `-07` und `E-KAMERA-01` frei.

## Was danach passiert

Eine frische Durchsicht hält jeden Punkt gegen den entschiedenen Text, bevor die erste Karte kommt; was sie findet, kommt hier hinein. Dann warten die Karten, bis du sagst, dass du bereit bist, eine nach der anderen, in der Folge K7, K8, K9, K2, K3, K4, K5. Gebaut wird erst, wenn PR 280 auf `main` ist und du den Bau freigibst; der Bau nimmt `main` einmal, bekommt eine Durchsicht und wartet auf „merge PR <n>“. Die Entscheidung wird ADR-0094.

## Nachtrag vom 19.12.2026, 13:10 UTC: Zuschnitt

Auf die Karte „Gemälde, Gruppen und Animation: in dieses Paket oder ein eigenes danach?“ hast du am 19.12.2026 um 13:05:09 UTC „Eigenes Paket danach“ gewählt (die Empfehlung; Folge auf der Karte: „Hier: Strich im Raum (Stift in den Raum, Bezier-Fit mit Farbe und Dicke, Röhre, Kamera). Danach „Gemälde und Animation“ mit einem neuen Szenario aus deinem Bild.“). Bei deiner Wahl stand das Dokument am Commit 947e65f im Zweig, ohne Nachtrag. Gestellt habe ich die Karte schon um 12:52 UTC, bevor das Dokument im Zweig lag; [[ADR-0043]] Satz 3 verlangt es vorher. Das nennt die Entscheidung als Abweichung.

Damit gilt, was dieses Dokument „unter meiner Empfehlung“ über den Zuschnitt sagt (Kurz Nr. 1, „Was es nicht bringt“, „Nicht in diesem Paket“), als deine Wahl, mit deinem Merge dieses Pull Requests. Gemälde und Gruppen im Raum, Animationskurven, `fit-curve` und eine Show, in der nur Kurven laufen, kommen in ein Paket „Gemälde und Animation“ nach diesem. Was die Karte „Hier“ nennt, ist so zu lesen, wie F17 es empfiehlt: Bezier-Fit mit Farbe und Dicke kommt über den Stift (F16, F17), ein Operator für den Fit im Raum kommt mit dem nächsten Paket. Weil seit dieser Karte nur am Ende etwas dazukommt, stehen auch die Ergebnisse der frischen Durchsicht und die Folgen der offenen Karte in PR 280 in Nachträgen.

## Nachtrag vom 19.12.2026, 13:41 UTC: Durchsicht, Form der Kurve und Fit

Eine frische Durchsicht hat das Dokument am Commit bbd9c9a gegen den entschiedenen Text gehalten (20 Einwände, 7 davon „must“). Dazu hast du in PR 280 geantwortet. Was hier steht, ändert das Dokument darüber; wo „ersetzt“ steht, gilt der frühere Text nicht mehr. Die Durchsicht fand alle Zitate wörtlich und die Zählung in „Kurz“ stimmig; die meisten Deckungen hat sie mit einem eigenen Skript nachgerechnet und bestätigt.

### Die Form der Kurve kommt hierher

Auf die Karte „Bringt PR 280 nur den Kurven-Wert, und Bezier kommt mit 3D?“ hast du am 19.12.2026 um 13:18:57 UTC „A: Nur der Wert, Form mit 3D“ gewählt; auf der Karte stand: „PR 280 bringt (Curve S) und (curve xs) ohne Form zwischen den Punkten, SZ-16 kommt zu J1. Bezier, Fit, Farbe, Dicke und Animation kommen mit 3D.“ PR 280 behält für Kurven N1, N3 („`Curve` ohne den Typ des Eckpunkts ist `E-ZEICHNEN-01`.“), N4 („`(curve xs)` ist die Kurve aus den Eckpunkten der Liste `xs` in ihrer Reihenfolge.“) und N6 (sein Nachtrag vom 19.12.2026, 13:25 UTC, Commit de79d9e). Hierher kommen sein N2 (die Eckpunkte; hier N49), sein P1 (die Form zwischen den Punkten; hier F15, dort hieß die Empfehlung „gerade“, hier ist es die Gegenposition a) und sein P3 („`draw-strokes` liest nur `pos`, keinen Druck. Wer den Druck zeichnen will, braucht einen Slot je Eckpunkt für die Breite“). Statt seines P3 gilt hier F16: `draw-strokes` liest auch die Felder `width` und `color` des Eckpunkts (N55), und den Druck rechnet ein Programm in ein Feld `width` um, bevor es fittet (F18). Animation kommt nach deiner Wahl auf meiner Karte in das Paket „Gemälde und Animation“.

### F17 ersetzt: Der Fit kommt in dieses Paket (Einwand 7)

**Abweichung, die ich behebe.** F17 empfahl, dass weiter der Stift fittet und dieses Paket keinen Fit bringt. Das widersprach zwei Antworten, die du gewählt hast: auf meiner Karte zum Zuschnitt die Folge „Hier: Strich im Raum (Stift in den Raum, Bezier-Fit mit Farbe und Dicke, Röhre, Kamera)“, und in PR 280 „Bezier, Fit, Farbe, Dicke und Animation kommen mit 3D.“ Deine Worte von 12:46:34 UTC sagen dasselbe: „Dieser wird in den Raum projiziert und dann mittels CurveFit in eine Bezier Curve gefittet“.

**Neue Empfehlung.** Dieses Paket bringt `(fit-curve xs :tolerance e)`: aus einer Liste von Eckpunkten eine Kurve aus Bezier-Stücken, die allen Feldern folgt, Lage, Dicke und Farbe (N59 bis N67). „In den Raum projiziert“ ist unter der Leinwand-Kamera N2: Eine Lage (x, y) des Stifts ist der Punkt (x, y, 0); `fit-curve` fittet dort, also im Raum, in deiner Reihenfolge. Wie der Stift auf eine Fläche im Raum trifft, wenn eine Kamera schräg blickt oder sich bewegt, kommt mit den Gemälden. Was `(Pen … :fit (FitCurve :tolerance 0.5))` in SZ-16 heißt, sagt das Paket Geräte und Ausgänge; es kann dort `fit-curve` nennen.

**Das Verfahren** folgt dem von Philip Schneider (Graphics Gems, 1990), ohne seine Newton-Schritte: Parameter nach der Länge der Sehnen, die Griffe auf den Tangenten mit der Länge, die die Summe der Quadrate der Abstände klein macht, und Teilen am Punkt mit dem größten Abstand, bis jeder Punkt höchstens `e` entfernt liegt. Es braucht nur die Grundrechenarten und die Wurzel (P9 unten).

- N59: „`(fit-curve xs :tolerance e)` ergibt eine Kurve aus Bezier-Stücken, deren Anker Eckpunkte von `xs` sind, der erste und der letzte eingeschlossen.“
- N60: „Ein Eckpunkt mit derselben Lage wie sein Vorgänger zählt für `fit-curve` nicht.“
- N61: „Bleibt kein Eckpunkt, ergibt `fit-curve` die leere Kurve, bleibt einer, die Kurve aus ihm, viermal.“
- N62: „Ein Abschnitt von Eckpunkt a bis Eckpunkt d wird ein Stück mit den Griffen a + α·t_a und d + β·t_d, mit den Tangenten t_a und t_d und den α und β, die die Summe von |B(u) − p|² über die Eckpunkte p des Abschnitts am kleinsten machen; u ist der Anteil des Wegs von a bis p am Weg von a bis d, entlang der Lagen.“
- N63: „Hat das Gleichungssystem für α und β keine eindeutige Lösung oder ist α oder β nicht größer als 0, sind beide ein Drittel des Abstands von a und d.“
- N64: „Ist ein Eckpunkt des Abschnitts weiter als `e` von B(u) entfernt, teilt der erste mit dem größten Abstand den Abschnitt, und beide Teile werden so gefittet, der vordere zuerst.“
- N65: „Die Tangente am ersten Eckpunkt zeigt zum zweiten, die am letzten zum vorletzten, und an einem Teilungspunkt zeigt sie für den vorderen Teil vom nächsten zum vorigen Eckpunkt und für den hinteren umgekehrt, jede mit Länge 1.“
- N66: „Ein Feld aus `Float`, einem Vektor oder `Color` außer `pos` hat an den Ankern eines Stücks deren Werte und an den Griffen die Werte bei einem und bei zwei Dritteln zwischen ihnen plus dasselbe δ, das die Summe der Quadrate seiner Abweichungen über die Eckpunkte des Abschnitts am kleinsten macht, und ohne Eckpunkt dazwischen 0.“
- N67: „Die übrigen Felder eines Griffs sind die des Ankers am Anfang seines Stücks.“

| Satz | Programm | Ergebnis |
| --- | --- | --- |
| N59, N62 | `(fit-curve [(vec2 0.0 0.0) (vec2 1.0 1.0) (vec2 2.0 0.0)] :tolerance 0.1)` | ein Stück: Anker (0, 0) und (2, 0), Griffe etwa (1.3333, 1.3333) und (0.6667, 1.3333); bei t = 1/2 geht es genau durch (1, 1) |
| N66 | dasselbe mit `Breit` und den Breiten 0.1, 0.3, 0.1 | die Griffe haben die Breite etwa 0.3667 (0.1 + 0.2/0.75), bei t = 1/2 ist sie 0.3 |
| N64, N65 | `(fit-curve [(vec2 0.0 0.0) (vec2 1.0 1.0) (vec2 2.0 0.0) (vec2 3.0 -1.0) (vec2 4.0 0.0)] :tolerance 0.5)` | ein Stück, Griffe etwa (2.4444, 2.4444) und (1.5556, −2.4444) |
| N64, N65 | dasselbe mit `:tolerance 0.05` | drei Stücke mit den Ankern (0, 0), (1, 1), (3, −1), (4, 0); Griffe etwa (0.3333, 0.3333), (0.5286, 1.0); (1.9428, 1.0), (2.0572, −1.0); (3.4714, −1.0), (3.6667, −0.3333) |
| N63 | `(fit-curve [(vec2 0.0 0.0) (vec2 1.0 0.0)] :tolerance 0.1)` | das gerade Stück mit den Griffen bei einem und zwei Dritteln |
| N60, N61 | `(fit-curve [(vec2 1.0 1.0) (vec2 1.0 1.0)] :tolerance 0.1)` | `(curve [p p p p])` mit p = (1, 1): ein runder Punkt, wie ein Tippen mit dem Stift |
| N61 | `(fit-curve [] :tolerance 0.1)` | die leere Kurve; sie zeichnet nichts und warnt nicht (N53a unten) |
| N59 | `(fit-curve [1.0 2.0] :tolerance 0.1)` | `E-ZEICHNEN-01` (N50) |

**Warum keine Karte.** Dass der Fit hierher kommt, sagen deine Antworten. Welches Verfahren, spürt kein Programm; zwei gute Verfahren unterscheiden sich um Bruchteile eines Pixels (ADR-0079 Satz 2).

### F18 Was der Stift liefert (liest deine Worte enger, keine Karte)

**Was abweicht.** Deine Worte: „Der Tablet Input ist eine Reihe von Punkten, Farben und Dicken.“ Der entschiedene Satz [[SRC-04]] gibt `PenSample` nur `pos`, `pressure` und `tilt`.

**Empfehlung.** [[SRC-04]] bleibt. Die Dicke des Tabletts ist `pressure`; die Farbe kommt aus dem Programm, etwa aus `(control brush-color)` in dem Augenblick, in dem der Punkt kommt. Wer Farbe und Dicke je Punkt will, macht aus den Punkten des Stifts Eckpunkte mit `width` und `color` und fittet sie: `(fit-curve (for-each [p punkte] (Punkt :pos p.pos :width (* 0.004 p.pressure) :color (control brush-color))) :tolerance 0.001)`.

**Warum keine Karte.** Kein Programm gibt heute Farbe oder Dicke je Punkt; SZ-16 läuft unverändert (ADR-0079 Satz 4). Entschiedenen Text ändert es nicht; es liest deine Worte enger, als Punkte mit Druck, nicht mit Farbe, und darum steht es hier.

### Karte K7: drei Programme mehr und eine vierte Antwort (Einwand 1)

Die Karte zeigte nur Programme, die für A sprechen. Diese drei gehören dazu:

| Programm | A: Leinwand, y nach unten | B: Mitte im Ursprung, y nach oben | C | D: Leinwand, y nach oben (neu) |
| --- | --- | --- | --- | --- |
| SZ-03 Zeile 11: Schwerkraft `(vec2 0.0 -0.3)` | die Funken steigen | die Funken fallen | `E-KAMERA-01` | die Funken fallen |
| 33-schritte Zeilen 18 und 25: Seil ab y = 0.9 abwärts, Schwerkraft `(vec2 0.0 -9.81)` | das Seil steht von unten nach oben, die Schwerkraft zieht nach oben | das Seil hängt rechts der Mitte | `E-KAMERA-01` | das Seil hängt von oben |
| 26-schwarm Zeile 51: `wrap01` hält die Boids in 0 bis 1 | der Schwarm füllt die linken 56 % von 16:9 | der Schwarm füllt das Viertel oben rechts | `E-KAMERA-01` | wie A |
| SZ-16, 24-delegates | wie in F11 | wie in F11 | `E-KAMERA-01` | wie A; bei SZ-16, wenn der Stift y nach oben liefert |
| 36-bedienung: Gruß bei `(vec2 0.5 0.1)` | oben | knapp über der Mitte, rechts davon | `E-KAMERA-01` | unten |

D heißt im Wortlaut von N7: „… aus (B/2H, 1/2, 4) auf (B/2H, 1/2, 0), mit (0, 1, 0) als `up` …“; der Strich aus F11 hat unter D dieselben Zeilen wie unter A. Die Empfehlung bleibt A: Dann liegt `draw` wie `generate` und `sample`, deren y nach [[RASTER-12]] und [[RASTER-13]] nach unten wächst, und ein Programm, das beides mischt, sieht kein gespiegeltes Bild. Unter A schreibt der Bau SZ-03 und 33-schritte um (Z12). Unter D blieben sie, aber `draw` stünde gegen `generate`.

### Weitere Änderungen

- **F11, ersetzt** (Einwand 2): „ein einziger Eckpunkt bei (8/9, 0.5)“ heißt `(curve [p p p p])` mit p = (8/9, 0.5); ein einziger Eckpunkt zeichnet nach N53b nichts. Die Zahlen bleiben.
- **N46, ersetzt** (Einwand 3), in vier Sätzen. N46a: „In `:fragment` von `draw-strokes` trägt `f` die Farbe des Strichs als `.color`.“ N46b: „`.u` ist der Anteil der Länge des Strichs an dem Punkt der Mittellinie, der dem ersten Punkt der Röhre auf dem Strahl durch die Mitte des Texels am nächsten liegt.“ N46c: „`.normal` ist die Richtung von diesem Punkt der Mittellinie zum ersten Punkt der Röhre auf dem Strahl, mit Länge 1.“ N46d: „Trifft der Strahl die Röhre nicht, nimmt `f` den Punkt der Mittellinie, der dem Strahl am nächsten kommt, und die Richtung von dort zum nächsten Punkt des Strahls.“ So ist `.normal` die Normale der Oberfläche, wie Licht sie braucht. Das Beispiel N46 gilt damit, wie es dasteht (0.5196; (0, −0.2348, −0.9720)); nach dem alten Wortlaut wären es 0.5208 und etwa (−0.0151, −0.2348, −0.9719) gewesen. Neu für N46d: derselbe Strich mit Breite 0.3, Texel (4, 2): Deckung 0.25, der Strahl durch die Mitte trifft nicht; `f.u` etwa 0.5208, `f.normal` etwa (0, −0.9989, −0.0468).
- **N47, ersetzt** (Einwände 10, 15): „Ohne `:fragment` hat eine Röhre in jedem Probepunkt, den sie deckt, die Farbe ihres Strichs.“ Unter K8 B: „… die Farbe ihres Strichs mal dem Kosinus des Winkels zwischen der Normalen der Röhre an der Stelle, an der der Strahl dieses Probepunkts sie zuerst trifft, und der Richtung zur Kamera.“ Die Zahlen von K8 B (0.62, 0.96) sind Mittel über die 16 Probepunkte und gelten mit diesem Wortlaut.
- **N58, neu** (Einwand 6): „Die Tiefe einer Röhre in einem Probepunkt ist die kleinste Tiefe eines Punkts der Röhre auf seinem Strahl zwischen `near` und `far`.“ Gerechnet wird sie je geradem Stück der zerlegten Kurve als kleinste Lösung von drei quadratischen Gleichungen in t: die beiden Kugeln an den Enden und die Seite dazwischen, die nur zählt, wo ihr Fußpunkt im Stück liegt; ändert sich die Breite schneller als die Lage, gibt es keine Seite. Beispiel: Texel (4, 3) des Strichs aus N46 hat die Tiefe etwa 3.7570.
- **N57, neu** (Einwand 5; PR 280 gibt es hierher, dort Nachtrag vom 19.12.2026, 12:20 UTC: „`:fragment` kommt mit `draw` im Paket „Zeichnen in 3D“ dazu“): „Liest kein Salz eines `random` in `:fragment` von `draw` oder `draw-strokes` den ersten Parameter des Slots, ist es `E-ZUFALL-01`.“ Beispiele: `:fragment (fn [f s] (rgb (random 1) 0.0 0.0))` ist `E-ZUFALL-01`; `:fragment (fn [f s] (rgb (random f.u) 0.0 0.0))` geht.
- **K9 B, ersetzt** (Einwand 9): In jedem der acht Texel auf den Diagonalen liegen 4 Probepunkte genau gleich tief, wegen der Spiegelung. Nach N34 mischt eine Form nur, wo ihre Tiefe kleiner ist; bei Gleichstand bleibt der frühere, der rote Strich. Die Ecken und die Mitte sind darum 10/6 (rot/blau), nicht 6/10. Der Satz in „Belege“, keine Deckung hänge an einem letzten Bit, gilt für K9 B nur, weil die Regel für Gleichstand feststeht. N29 unter K9 B heißt: „Unter K9 B gilt N34 für jede Form, mit `:depth` und ohne.“ So hängt auch unter B die Folge an der Reihenfolge, wenn zwei gleich tief sind.
- **K5 bekommt keine Karte mehr** (Einwand 11). Was man in SZ-16 unter B spürt, hängt an der Annahme, dass `ShowTime` auf der GPU nicht geht, und die macht kein entschiedener Text ([[GPU-22]] sagt nur, dass die Teilmenge für WGSL entscheidet). Nach ADR-0079 Satz 4 entscheidet A darum dein Merge. Willst du eine Karte, bekommt K5 eine (Satz 5). Damit bleiben sechs Karten: K7, K8, K9, K2, K3, K4.
- **Die Zuschnitt-Karte** (Einwand 8): Sie kam auch vor der frischen Durchsicht ([[ADR-0047]] Satz 3), und sie hatte keinen Grund nach ADR-0079: Kein Programm zeigt Gemälde, und du hattest keine Karte verlangt. Ich habe sie gestellt, weil die Antwort den Umfang deines Ziels änderte. Auch das nennt die Entscheidung als Abweichung. In die Einteilung kommt die Zeile: „Zuschnitt (Gemälde, Gruppen, Animation) | Umfang | beantwortet 19.12.2026, 13:05:09 UTC | entgegen ADR-0079 Satz 1 und ADR-0047 Satz 3, als Abweichung genannt“.
- **N8 und P10, ersetzt** (Einwand 12): „Ist `eye` gleich `target`, liegt `up` in der Blickrichtung, ist `fov` höchstens 0 oder mindestens 180, oder ist `near` höchstens 0 oder mindestens `far`, zeichnet `draw` nichts und gibt eine Warnung zur Laufzeit.“ Beispiele: `:fov 0.0`, `:fov 180.0`, `:near 0.0` und `:near 2000.0` geben je ein leeres Raster und eine Warnung, vor jedem `tan`.
- **P9, ersetzt in einem Punkt** (Einwand 18): Die Bits der Wurzel sind offen; [[NR-77]] nennt `sqrt` ausdrücklich. Das Paket schlägt vor, NR-77 für die Wurzel allein zu beantworten: genau gerundet wie in [[NUM-11]]. IEEE 754 verlangt das für `squareRoot` wie für die vier Grundrechenarten, und Rust sagt es für `f32::sqrt` zu (NR-77 zitiert es). Für alle anderen Funktionen bleibt NR-77 offen. Das ist eine Antwort auf eine offene Frage; der Bau ist darum Klasse C und nennt es in „For Johannes“. Ohne diese Antwort hielte das Modell an `:offset`, an `.normal`, an jeder Kamera, die nicht die Leinwand ist, und an `fit-curve` an. Zu den Zusagen kommt [[AN-02]] („Dieselbe Rechnung ergibt auf der CPU dasselbe Bit …“): Sie hält mit dieser Antwort auch für die Wurzel.
- **F19 Mehrere `draw` in einem Pass (Konflikt, keine Karte)** (Einwand 17): E12 sagt „Mehrere `draw` nacheinander auf dasselbe Ziel werden ein Pass.“, und die Zeile in „Nicht in diesem Paket“ sagte, das ändere keinen Wert. Mit `:depth` stimmt das nicht: Die Tiefe steht je Texel im Ziel (N35b), und jeder Probepunkt eines zweiten `draw` beginnt mit ihr (N35c); an Kanten gibt das andere Werte als ein einziger `draw` mit beiden Formen. Empfehlung: Der Satz aus E12 bleibt eine Freiheit der Engine, die keinen Wert ändern darf ([[GPU-16]]); wo `:depth` an einer Kante etwas anderes gäbe, zeichnet die Engine in zwei Passes. Keine Karte: Den Unterschied zeigt nur eine Messung an Kanten (ADR-0079 Satz 2).
- **Z11** (Einwand 16): 15-strich-leben verlängert eine Kurve mit den rohen Punkten des Stifts, `(extend s.curve pts)`. Unter N51 wären diese Punkte Anker und Griffe: Die Linie liefe glatt an zwei von drei Punkten vorbei, und ein oder zwei übrige gäben in jedem Tick eine Warnung. Unter der Empfehlung schreibt der Bau dort `(extend s.curve (fit-curve pts :tolerance 0.001))`; `extend` kommt mit der Bibliothek Teil 2. Eine Karte bekommt das nicht: Bezier haben deine Antworten gewählt, und der Fit, den sie hierher holen, gibt dem Programm seine Form zurück.
- **Z12** (Einwand 1): Unter K7 A schreibt der Bau in SZ-03 Zeile 11 `(vec2 0.0 0.3)` und in 33-schritte ein Seil ab y = 0.1 abwärts mit `(vec2 0.0 9.81)`. Das ist Text von Szenario und Korpus und kommt einzeln in „For Johannes“.
- **N53, ersetzt**, damit ein Strich, der mit `(curve)` beginnt wie im Drehbuch von [[SRC-05]], nicht in jedem Tick warnt: N53a „Eine leere Kurve zeichnet nichts.“ N53b „Ein, zwei oder drei Eckpunkte, und ein oder zwei nach dem letzten vollen Stück, zeichnen nichts und geben eine Warnung zur Laufzeit.“

### Ein Satz, eine Regel (Einwand 13)

Diese Sätze teilen sich; der Wortlaut sonst bleibt.

- N4a: „`(camera :eye e :target t :up u :fov w)` ist die Kamera am Ort `e`, die auf `t` blickt, mit `u` als Richtung nach oben und dem Öffnungswinkel `w` in der Höhe, in Grad.“ N4b: „Ohne `:near` ist `near` 0.01, ohne `:far` ist `far` 1000.0.“
- N6: „Die Tiefe eines Punkts ist v·f.“ Dass vor `near` und hinter `far` nichts zeichnet, sagen N28 und N36b für ihre Formen.
- N13a: „`(mesh xs)` ist das Mesh, in dem je drei aufeinanderfolgende Eckpunkte der Liste `xs` ein Dreieck sind.“ N13b: „Ein oder zwei übrige Eckpunkte am Ende zeichnen nichts und geben eine Warnung zur Laufzeit.“
- N17a: „Ein neues Ziel ist leer: jede Zahl 0, jedes `Bool` false, jede `Color` (0, 0, 0, 0), jedes Enum sein erster Fall.“ N17b: „Ein neues Ziel aus einem Enum, dessen erster Fall einen Payload hat, ist `E-ZEICHNEN-03`.“
- N20a: „Über die Texel eines Rasters ist `i` der Wert des Texels.“ N20b: „Ohne `:instances` ist `i` `(nothing)`.“
- N25a: „`:fragment` rechnet einmal je Texel, für den Strahl durch dessen Mitte.“ N25b: „In `f` sind die Felder des Eckpunkts aus `Float`, Vektoren und `Color` linear über das Dreieck in der Welt gemischt, dort, wo dieser Strahl die Ebene des Dreiecks trifft.“ N25c: „Die übrigen Felder in `f` sind die des ersten Eckpunkts des Dreiecks.“
- N26a: „Gibt `:fragment` eine `Color`, ist das Ziel ein Raster aus `Color`.“ N26b: „Gibt `:fragment` einen Record, ist das Ziel ein Record aus Rastern, eines je Feld.“ N26c: „Ohne `:fragment` ist sein Wert `f.color`.“
- N35a: „Mit `:depth true` ergibt `draw` einen Record aus Rastern mit dem Feld `depth` und den Feldern des Werts von `:fragment`, bei einer `Color` dem Feld `color`.“ N35b: „Das Feld `depth` hat je Texel die kleinste Tiefe seiner Probepunkte.“ N35c: „Mit `:depth true` und `:into` beginnt jeder Probepunkt mit der Tiefe aus dem Feld `depth` des Ziels in seinem Texel.“ N35d: „`:depth true` mit `:into` auf ein Ziel ohne Feld `depth` ist `E-ZEICHNEN-07`.“
- N36a: „Ein Strich ist eine Röhre: die Punkte der Welt, deren Abstand von einem Punkt seiner Kurve höchstens die halbe Breite des Strichs an diesem Punkt ist.“ N36b: „Ein Strich deckt einen Probepunkt, wenn der Strahl der Kamera durch ihn die Röhre zwischen `near` und `far` trifft.“
- N39a: „`draw-strokes` liest von einem Element `curve`, eine Kurve, `width`, eine `Float`, `color`, eine `Color`, und, wenn es das gibt, `id`.“ N39b: „Fehlen `curve`, `width` oder `color` und sein Slot, bei `width` und `color` auch das Feld gleichen Namens am Eckpunkt der Kurve, ist es `E-ZEICHNEN-05` am Aufruf.“
- N44a: „Die Normale an einem Punkt der zerlegten Kurve ist (r.y, −r.x, 0) mit Länge 1 für die Richtung `r` vom vorigen zum nächsten Punkt, an den Enden die des ersten oder letzten Stücks.“ N44b: „`:grow` schneidet, bevor `:offset` schiebt.“
- N54a: „Felder des Eckpunkts aus `Float`, Vektoren und `Color` gehen entlang eines Stücks nach der Formel von N52.“ N54b: „Die übrigen Felder nimmt ein Punkt vom Anker am Anfang seines Stücks.“

### Beispiele, die fehlten (Einwände 4 und 14)

| Satz | Programm | Ergebnis |
| --- | --- | --- |
| N21 | `draw-strokes` mit `:width (fn [s] (first breiten))`, `breiten` eine Liste aus `Float` | gezeichnet: `:width` rechnet je Instanz auf der CPU (unter K5 A) und darf eine Liste lesen |
| N22 | `(draw m :fragment (fn [f i] (rgb (first breiten) 0.0 0.0)))` | ein Fehler nach [[GPU-24]]: `:fragment` ist ein GPU-Slot |
| N4b | `(let [c (camera :eye (vec3 0.0 0.0 -4.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 -1.0 0.0) :fov 40.0)] c.far)` | 1000.0 |
| N28, N36b | ein Dreieck bei z = 997 vor der Leinwand-Kamera | nichts gezeichnet: Tiefe 1001 liegt über `far` |
| N15 | `(draw m :into bild :fragment (fn [f i] weiß))` bei 2 × 2, `bild` überall `(rgb 0.0 0.0 1.0)` | Texel (1, 0): (0.375, 0.375, 1.0, 1.0); Texel (1, 1) bleibt blau |
| N17a | `:fragment` gibt einen Record mit einem Feld aus `Bool` und einem aus `(defenum Art (Leer) (Voll))`, mit `:blend :replace` | in Texeln, deren Mitte keine Form deckt: false und `(Leer)` |
| N17b | dasselbe mit `(defenum Art (Mit (n Int)) (Ohne))` | `E-ZEICHNEN-03` |
| N18, N19 | `:instances` ein Pool mit belegten Plätzen 2 und 0, eine `Seq`, ein Raster 2 × 1 | die Plätze in ihrer Folge 0, dann 2; die `Seq` in ihrer Reihenfolge; das Raster Texel (0, 0), dann (1, 0) |
| N20a | `:instances` ein Raster aus `Float` mit 0.25 und 0.75 | `i` ist 0.25, dann 0.75 |
| N35c | zuerst `(draw m :depth true …)`, dann ein zweites `draw` mit `:into` und `:depth true` und einem Dreieck bei z = 1, das das ganze Ziel deckt | das zweite deckt nur, wo die Tiefe 5.0 kleiner ist als die im Ziel: in Texel (1, 1), sonst nicht |
| N42 | `:grow (fn [s] -1.0)` am Strich bei 8 × 2 | wie `g` = 0: ein runder Punkt am Anfang, Zeile 1: 0.8125, dann siebenmal 0 |
| N44b | `:grow (fn [s] 0.5)` und `:offset (fn [s p u] 0.25)` | bis (2.0, 0.5) gezeichnet und nach oben gerückt: beide Zeilen 0.5, 0.5, 0.5, 0.5, 0.1875, 0, 0, 0 |
| N54b | Eckpunkte mit einem Feld `nr` aus `Int`: 1, 2, 3, 4 | an jedem Punkt des Stücks ist `nr` 1 |

### Kleineres (Einwände 19 und 20)

- Kurz Nr. 3: „jeder Strich liegt unter dem Stift“ gilt nur, wenn der Stift Lagen im Raum der Leinwand liefert (Z5).
- Kurz Nr. 1: Bezier hängt nicht mehr an einer offenen Karte; du hast es in PR 280 gewählt.
- Codes: Unter den Empfehlungen sind es 6 neue Codes; `E-KAMERA-01` kommt nur unter K7 C dazu.
- P15: Dass Wand und Display von SZ-16 beide 16:9 haben, steht in SZ-16 nicht; das war meine Annahme. Haben sie verschiedene Form, zeigt unter K7 A der breitere Ausgang rechts mehr.
- Zeilen: `Stroke` steht in SZ-16 in den Zeilen 12 und 13; der Kommentar zu S10 in `korpus/neu` in den Zeilen 113 bis 115.

### Stand nach diesem Nachtrag

Die Zahlen der neuen Beispiele hat dasselbe kleine Skript gerechnet, das jetzt auch N46, N58 und N59 bis N67 umsetzt; es liegt nicht im Repository.


Sechs Karten in der Folge K7, K8, K9, K2, K3, K4; ohne Karte F3, F6 (bisher K5), F9, F10, F14, F15, F16, F17, F18 und F19; 18 kleine Fragen, 2 Fragen an die Werkzeuge, 12 Folgerungen, 86 vorgeschlagene Sätze (die 56 von oben, 16 mehr durch das Teilen, N46b bis N46d, N57, N58 und N59 bis N67) und 6 neue Codes, unter K7 C 7. Der Bau ist Klasse C, weil P9 [[NR-77]] für die Wurzel beantwortet.

## Nachtrag vom 20.12.2026, 15:33 UTC: vor der ersten Karte, nach dem Bau von PR 280

Am 20.12.2026 um 15:31:50 UTC hast du geschrieben: „Dann lass mal mit zeichnen in 3d anfangen“. Vorher habe ich geprüft, was der Bau von PR 280 (am Commit cf9ac89, noch nicht gemergt) an diesem Dokument ändert.

- Das Kapitel der Kurve heißt dort 77-draw, nicht 68-draw, weil Kapitel nach ihrem Namen laden und die Kurve 73-library braucht. Es hat die Regeln DRAW-01 bis DRAW-05 (die Kurve, `Curve` ohne Eckpunkt, `(curve xs)`, Weitergeben ist kein Lesen, `over`). Wo dieses Dokument 68-draw sagt, ist 77-draw gemeint; die Regeln dieses Pakets zählen dort ab DRAW-06. 76-camera bleibt und lädt vor 77-draw.
- In PR 280 darf jeder Typ Eckpunkt einer Kurve sein. N49 und N50 verengen das auf `Vec2`, `Vec3` und Records mit `pos`: Ein Programm mit `(curve [1.0 2.0])` rechnet dort und bekommt hier `E-ZEICHNEN-01`. Der Bau nennt jedes Urteil, das sich so ändert, in „For Johannes“.
- An den Programmen der Karten ändert PR 280 nichts: SZ-16, 24-delegates, 36-bedienung, SZ-03, 33-schritte und 26-schwarm halten weiter an `draw-strokes` und den anderen Zeichen-Operatoren, und keine Zahl eines Beispiels hängt an PR 280.
- Zur Karte K7 gibt es ein Bild der Antworten A, B und D an diesen Programmen: wo der Gruß von 36-bedienung steht, wo der Kreis von 24-delegates läuft und wohin die Schwerkraft in SZ-03 zieht (Lesefassung im Projekt, `k7-kamera.png`).

## Nachtrag vom 20.12.2026, 19:50 UTC: Antworten auf die Karten

Du hast die sechs Karten am 20.12.2026 beantwortet, eine nach der anderen; bei jeder Wahl stand als letzter Nachtrag der vom 20.12.2026, 15:33 UTC.

| Karte | deine Wahl | Uhrzeit (UTC) | Empfehlung |
| --- | --- | --- | --- |
| K7 Was `draw` ohne Kamera zeigt | „B: Mitte im Ursprung, y oben“ | 16:30:27 | A; auf der Karte standen A, B, C und D |
| K8 Flach oder wie ein Rohr | „A: Flach in seiner Farbe“ | 16:40:46 | A |
| K9 Wer oben liegt | „A: Der spätere liegt oben“ | 16:42:40 | A |
| K2 Weiche Kante | „A: Ja, 16 Probepunkte“ | 16:44:39 | A |
| K3 Stücke mit derselben Id | „B: Gleiche Id, ein Strich“ | 16:48:33 | B |
| K4 Woher `draw-strokes` liest | „A: Felder nach Namen“ | 19:50:17 | A |

K5 hatte nach dem Nachtrag vom 19.12.2026, 13:41 UTC keine Karte mehr; dort gilt A mit deinem Merge.

### Was aus K7 B folgt

- **N7** heißt: „Ohne `:camera` zeichnet `draw` mit der Kamera, die aus (0, 0, 8) auf (0, 0, 0) blickt, mit (0, 1, 0) als `up`, k = 1/4, `near` 0.01 und `far` 1000.0.“ Die Höhe des Bildes geht von y = −1 unten bis y = 1 oben, die Breite auf 16:9 von x = −16/9 bis 16/9; der Ursprung liegt in der Mitte. Die Kamera braucht weder `tan` noch eine Wurzel. Sie hängt nicht mehr an der Breite des Ziels: Ein breiterer Ausgang zeigt links und rechts mehr, die Mitte bleibt (P15).
- **Die Beispiele.** Die Zahlen der Beispiele dieses Dokuments sind unter K7 A gerechnet, auch die in den Nachträgen. Der Bau rechnet jedes unter B neu und nennt jedes, dessen Programm oder Ergebnis sich ändert, in „For Johannes“ ([[ADR-0043]] Satz 7). Am Wortlaut der Sätze ändert B nichts, außer an N7 und N44a.
- **N44a.** Unter A zeigte die Normale (r.y, −r.x, 0) eines Strichs, der nach rechts läuft, auf dem Bild nach oben, wie PR 280 es beschrieb („Ein positives `d` schiebt einen Strich, der nach rechts läuft, nach oben“). Unter B zeigt sie nach unten. Damit `:offset` auf dem Bild dasselbe tut, heißt N44a: „Die Normale an einem Punkt der zerlegten Kurve ist (−r.y, r.x, 0) mit Länge 1 …“; sonst gleich.
- **Breiten.** Eine Einheit ist unter B die halbe Höhe des Bildes. Ein Strich der Breite 0.004 ist an der Wand mit 1080 Zeilen 2,2 Pixel breit statt 4,3. Für das Bild, das Kurz Nr. 3 beschrieb, schreibt der Bau im Drehbuch von SZ-16 die Breite 0.008 statt 0.004 (Z3).
- **Lagen des Stifts (Z5).** Der Stift muss Lagen in diesem Raum liefern, die Mitte der Fläche bei (0, 0) und y nach oben, damit ein Strich unter ihm liegt. Das sagt das Paket Geräte und Ausgänge. Die Lagen im Drehbuch schreibt der Bau in diesen Raum um, etwa `(vec2 -1.2 0.0)` für „links auf halber Höhe“.
- **Z12 entfällt:** SZ-03 und 33-schritte bleiben, wie sie sind; ihre Schwerkraft zieht unter B nach unten.
- **Z13, neu.** 24-delegates, 36-bedienung und 26-schwarm zeichnen unter B an anderen Stellen (Tabelle im Nachtrag vom 19.12.2026, 13:41 UTC). Der Bau schreibt die Lagen von 24-delegates und 36-bedienung so um, dass sie zeigen, was ihre Kommentare meinen: den Kreis auf halber Höhe quer durchs Bild, `(vec2 (- (* 2.0 (ease t shape)) 1.0) 0.0)`, und den Gruß oben, `(vec2 0.0 0.8)`. 26-schwarm hält seine Boids mit `wrap01` in 0 bis 1 und füllt darum das Viertel oben rechts; das ändert der Bau nicht, solange die Bibliothek kein `wrap` für den sichtbaren Bereich hat. Jede dieser Änderungen kommt einzeln in „For Johannes“.
- **Z8, Z9.** Die erste Zeile des Ziels liegt weiter oben ([[RASTER-13]]); dort liegt unter B y = 1. Z9 verglich mit K1 A aus PR 280 und entfällt.
- **F14** bleibt: [[RASTER-12]] meint bei `draw` den Raum des Ziels; unter B liegen Welt und Ziel nun auch in der Richtung von y gegeneinander.

### Berichtigung zum Nachtrag vom 20.12.2026, 15:33 UTC

PR 280 ist seit dem 20.12.2026, 16:58 UTC auf `main` (a8d8884). Anders als jener Nachtrag sagte, nimmt sein Modell als Eckpunkt nur `Vec2`, `Vec3` und Records mit einem Feld `pos` von diesen Typen und hält bei jedem anderen am Kasten `curve-vertices` an. N49 und N50 lösen diesen Kasten ab: `(curve [1.0 2.0])` hält heute an und gibt nach dem Bau `E-ZEICHNEN-01`. Eine Kurve, die ein GPU-Körper einfängt, ist dort `E-GPU-03` ([[GPU-24]]), ein Feld vom Typ einer Kurve zählt als Feld wechselnder Größe ([[GPU-28]]); daran ändert dieses Paket nichts.

### Wie es weitergeht

Gebaut wird, wenn PR 280 auf `main` ist und du den Bau freigibst. Der Bau nimmt `main` einmal, bringt ADR-0094 mit allen Sätzen, Beispielen und dem Code, bekommt eine Durchsicht und wartet auf „merge PR 282“.

## Nachtrag vom 20.12.2026, 22:41 UTC: aus der Durchsicht des Baus

Die frische Durchsicht des Baus (14 Einwände, 6 davon Muss) fand Stellen, zu denen kein Satz sagt, was gilt, und Zahlen, deren Bits nur der Code des Modells festlegte. Dieser Nachtrag bringt dafür vier Punkte ohne Karte, P19 bis P22, mit zwei neuen Sätzen, N68 und N69, und nennt vier neue Fragen. Keiner der Punkte bekommt eine Karte: Kein Programm eines Szenarios oder des Korpus sieht unter einer Antwort anders aus als unter der anderen ([[ADR-0079]] Satz 1; SZ-16 schiebt mit `:offset` um höchstens 0.02 Einheiten und liest `f.u` nicht), und bei P21 und P22 geht es nur um letzte Bits (Satz 2). Sie gelten mit dem Merge.

**P19 Eine Richtung ohne Länge.** N44a, N46c, N46d und N65 bringen eine Richtung auf die Länge 1. Hat sie in `Float` die Länge 0, teilte das Modell durch 0 und hielt an: an jedem Tippen mit dem Stift, das `:offset` hat, im ersten Bild jedes Strichs von SZ-16, denn `:grow` beginnt dort bei 0 und der Strich ist ein Punkt, und bei `fit-curve`, wo der vorige und der nächste Eckpunkt eines Teilungspunkts an derselben Stelle liegen. Neu:

- N68: „Hat die Richtung einer Normalen der Kurve, von `.normal` oder einer Tangente von `fit-curve` die Länge 0, ist sie (0, 0, 0).“

Ein Punkt rückt dann nicht, und ein Griff liegt auf seinem Anker (N63). Beispiele, von Hand: Ein Tippen bei (0, 0) mit der Breite 1.0 auf 4 × 4 mit `:offset (fn [s p u] 0.5)` zeichnet wie ohne, die vier mittleren Texel zu 0.8125. Der Strich von (−3.5, −0.5) nach (3.5, −0.5) mit der Breite 1.0 auf 8 × 2 mit `:grow (fn [s] 0.0)` und `:offset (fn [s p u] 0.5)` ist ein runder Punkt an seinem Anfang, wie mit `:grow (fn [s] -1.0)`: 0.8125 im Texel unten links, sonst nichts. Ein Tippen bei z = 8 − 0.01 auf einem Ziel aus einem Texel liegt bei `near` genau auf dem Strahl durch die Mitte; dort ist `.normal` (0, 0, 0). `fit-curve` über (0, 0), (1, 0), (1, 1), (1, 0), (2, 0) teilt an (1, 1), dem Eckpunkt mit dem größten Abstand; die Griffe dort liegen auf (1, 1). Grund: Ein Punkt ohne Richtung hat keine Seite, zu der er rücken könnte; anhalten hieße, dass SZ-16 in J2 an jedem neuen Strich anhielte.

**P20 Der Anteil an einem Strich ohne Länge.** N43 und N46b nennen den Anteil an der Länge; bei einer Kurve der Länge 0 ist er 0 durch 0. Neu:

- N69: „Hat die Kurve eines Strichs die Länge 0, ist der Anteil an ihrer Länge 0.“

Beispiel, von Hand: ein Tippen bei (0, 0) mit der Breite 2.0 auf 2 × 2 mit `:fragment (fn [f s] (rgb 1.0 f.u 0.0))`. Der Kreis vom Halbmesser 1 um die gemeinsame Ecke deckt in jedem Texel 13 der 16 Probepunkte, alle außer den drei, die weiter als 1 von der Ecke liegen; Grün ist 0, jedes Texel (0.8125, 0, 0, 0.8125). Grund: Ein Strich ohne Länge liegt ganz an seinem Anfang.

**P21 Tiefe und Treffer aus der Deckung.** P9 rechnet die Deckung aus dem Kleinsten einer Funktion, N58 die Tiefe aus drei quadratischen Gleichungen. Genau gerechnet finden beide dieselben Punkte; in binary32 konnte die Deckung einen Probepunkt haben, für den die Tiefe keinen Punkt fand, und der Bau hielt dort am Kasten `tube-depth` an. Neu, ohne neuen Satz: Ein gerades Stück, das den Probepunkt nach P9 nicht deckt, hat dort keine Tiefe; eines, das ihn deckt, hat die kleinste von `near`, wenn der Punkt bei `near` in der Röhre liegt, den Lösungen der drei Gleichungen zwischen `near` und `far` und dem t, an dem P9 das Kleinste findet. Ob der Strahl durch die Mitte eines Texels die Röhre trifft (N46d), sagt dieselbe Rechnung. Genau gerechnet ändert das keine Tiefe, denn jede dieser Lösungen und dieses t sind Punkte der Röhre, und die erste Lösung liegt vor dem t des Kleinsten. Der Kasten `tube-depth` entfällt; das Beispiel von N58 bleibt.

**P22 Die Rechenwege in binary32.** P9 sagt, dass das Zeichnen jeden Schritt in `Float` rechnet, in der Folge, in der die Sätze ihn schreiben. Wo ein Satz eine Größe nennt, aber nicht, in welchen Schritten man sie rechnet, galt im Bau, was der Code des Modells tat; das darf die Engine nicht nachbauen (AGENTS.md Regel 26). Neu: Es gelten diese Rechenwege, jeder in der Folge, in der er hier steht. Ein Produkt von Vektoren rechnet von links, x·x′ + y·y′, dann + z·z′ (wie [[LIB-36]]); ein Kreuzprodukt ist (y·z′ − z·y′, z·x′ − x·z′, x·y′ − y·x′); unit(v) teilt jede Komponente von v durch √(v·v) (wie [[LIB-37]] und [[LIB-39]]); clamp setzt einen Wert unter der unteren Grenze auf diese und einen über der oberen auf jene.

1. Ein Dreieck an `near` oder `far` geschnitten: von der Ecke a, die bleibt, zur Ecke b ist der neue Punkt a + (b − a)·((g − t_a)/(t_b − t_a)), mit g der Grenze und t_a, t_b den Tiefen der Ecken.
2. Die Ebene eines Dreiecks mit den Ecken c0, c1, c2: n = (c1 − c0) × (c2 − c0); der Strahl trifft sie bei t = (n·(c0 − eye))/(n·e), im Punkt h = eye + e·t.
3. Die Anteile der Ecken in P5: w0 = (n·((c1 − h) × (c2 − h)))/(n·n), w1 ebenso mit c2 und c0, w2 mit c0 und c1; ein Feld ist w0·v0 + w1·v1 + w2·v2.
4. Die Zahlen von P9 für ein gerades Stück a–b mit den Breiten w_a und w_b: mit d = a − eye, u = b − a, h = w_a·0.5 und dh = (w_b − w_a)·0.5 ist A = u·u − dh·dh, B = −(u·e), C = e·e, D = d·u − h·dh, E = −(d·e) und F = d·d − h·h. Die Größe aus P9 an (s, t) ist p·p − m·m mit p = a + (b − a)·s − eye − e·t und m = (w_a + (w_b − w_a)·s)·0.5.
5. Das Kleinste aus P9: Ist A > 0 und det = A·C − B·B > 0, ist die Lösung s = (B·E − C·D)/det und t = (B·D − A·E)/det; liegt sie im Bereich, ist das Kleinste die Größe dort. Sonst die Ränder in dieser Folge: s = 0 und s = 1, je mit t = clamp(−(B·s + E)/C) zwischen `near` und `far`; dann, nur wenn A > 0, t = `near` und t = `far`, je mit s = clamp(−(B·t + D)/A) zwischen 0 und 1. Von gleich kleinen gilt der erste.
6. Die drei Gleichungen von N58 haben die Form P·t² + 2Q·t + R = 0. Ist P = 0, ist die Lösung −R/(2·Q), wenn Q nicht 0 ist, sonst gibt es keine. Sonst gibt es keine, wenn Q·Q − P·R unter 0 liegt, und andernfalls mit w = √(Q·Q − P·R) die beiden (−Q − w)/P und (−Q + w)/P. Für die Kugel um ein Ende c mit der Breite w_c ist P = C, Q = −(d_c·e) und R = d_c·d_c − h_c·h_c, mit d_c = c − eye und h_c = w_c·0.5. Für die Seite, nur bei A > 0, ist P = A·C − B·B, Q = A·E − B·D und R = A·F − D·D, und eine Lösung t zählt, wenn −(B·t + D)/A zwischen 0 und 1 liegt. Bei `near` liegt der Punkt in der Röhre, wenn die Größe aus 4 bei t = `near` und s = clamp(−(B·`near` + D)/A) höchstens 0 ist, bei A ≤ 0 bei s = 0 oder s = 1.
7. Die Länge der zerlegten Kurve ist vom Anfang her die Summe der √(Δ·Δ) ihrer geraden Stücke, Stück für Stück; die Länge eines Punkts ist die Summe bis zu ihm, sein Anteil diese Länge geteilt durch die ganze L.
8. Der Endpunkt von `:grow`: c = g·L; auf dem geraden Stück p–q, in dem c endet, ist s = (c − l_p)/(l_q − l_p), und Lage, Breite, Farbe und Länge sind je p + (q − p)·s.
9. `:offset`: die neue Lage ist die Lage plus die Normale mal d.
10. Der Punkt der Mittellinie für `f` (N46b): h = eye + e·t mit der Tiefe t aus P21; je geradem Stück a–b mit u = b − a ist q = clamp(((h − a)·u)/(u·u)) zwischen 0 und 1, bei u·u = 0 ist q = 0, und es gilt das Stück mit dem kleinsten g·g für g = (a + (b − a)·q) − h, von gleich kleinen das erste. Trifft der Strahl die Röhre nicht (N46d), gilt von den Stücken mit den Breiten 0 das mit dem kleinsten Kleinsten nach 5, von gleich kleinen das erste, mit q gleich dessen s und h = eye + e·t mit dessen t. Dann ist `.u` gleich (l_a + (l_b − l_a)·q)/L, `.normal` gleich unit(h − (a + (b − a)·q)) und die Farbe c_a + (c_b − c_a)·q.
11. `fit-curve`: Die Anteile u eines Abschnitts sind die von 7 über die Lagen seiner Eckpunkte; eine Tangente von v nach w ist unit(w − v). Für α und β nimmt jeder Eckpunkt p mit seinem u und den Gewichten b0 bis b3 von N52 bei u: A1 = t_a·b1, A2 = t_d·b2 und r = p − (a·(b0 + b1) + d·(b2 + b3)); über die Eckpunkte in ihrer Folge summiert sind c00 = Σ A1·A1, c01 = Σ A1·A2, c11 = Σ A2·A2, x0 = Σ r·A1 und x1 = Σ r·A2, und mit det = c00·c11 − c01·c01, wenn det nicht 0 ist, α = (x0·c11 − c01·x1)/det und β = (c00·x1 − x0·c01)/det. Die Griffe sind a + t_a·α und d + t_d·β; ein Drittel des Abstands (N63) ist √((d − a)·(d − a))/3. Der Abstand eines Eckpunkts vom Stück (N64) ist √(g·g) mit g = B(u) − p.
12. Die Felder an den Griffen (N66): l_b = w_a + (w_d − w_a)/3 und l_c = w_a + (2·(w_d − w_a))/3; mit γ = b1 + b2 je Eckpunkt zwischen den Ankern ist der Zähler Σ (w − B_w(u))·γ und der Nenner Σ γ·γ, mit B_w(u) nach N52 aus w_a, l_b, l_c und w_d; δ ist Zähler geteilt durch Nenner.

Grund: [[AN-02]] verlangt auf der CPU dasselbe Bit für dieselbe Rechnung; erst mit diesen Wegen ist es dieselbe Rechnung. Jeder Weg rechnet die Größe des Satzes, den er nennt, so, wie man sie von Hand hinschriebe.

**Vier neue Fragen.** Wo der Bau am Kasten `raster-signatures` anhielt, obwohl kein Satz sagt, was gilt, stehen nun Fragen (AGENTS.md Regel 5): NR-03, was `draw` mit `:into z` zeichnet, wenn der Wert von `:fragment` nicht die Felder von `z` hat (ein Raster aus `Float` als Ziel einer `Color`; ein Ziel mit Feld `depth` ohne `:depth true`); NR-04, ob `draw` in ein Raster mit drei Achsen zeichnet; NR-05, was eine andere Art zu mischen als die vier von N30 ist. Dazu NR-06, an welcher Island ein `defop` sein Ziel ohne `:size` misst, an der seines Textes oder an der, die es aufruft (`korpus/projekt/lib/pinsel.fuga`). Das Modell hält an allen vier an.

## Nachtrag vom 20.12.2026, 23:28 UTC: aus der zweiten Durchsicht des Baus

Weil die erste Durchsicht Muss-Einwände hatte, gab es eine zweite (AGENTS.md Regel 33): 11 Einwände, 2 davon Muss. Dieser Nachtrag hält fest, was daraus folgt. Er ändert keine Wahl auf einer Karte und bringt keinen neuen Satz.

**P22 Nr. 8, genau.** Der Weg sagte nicht, was gilt, wenn c genau auf die Länge eines Punkts fällt; das trifft jeden Strich ohne `:grow`, wo c = L die Länge des letzten Punkts ist, und den Strich von N42 mit `:grow (fn [s] 0.5)`, wo c = 3.5 die Länge eines Punkts ist. Nr. 8 heißt nun: Der Endpunkt von `:grow`: c = g·L. Jeder Punkt, dessen Länge höchstens c ist, bleibt. Liegt c zwischen den Längen zweier Punkte p und q, l_p < c < l_q, kommt auf dem Stück p–q ein Endpunkt dazu, mit s = (c − l_p)/(l_q − l_p) und Lage, Breite, Farbe und Länge je p + (q − p)·s. Ist c = 0 und die Länge des zweiten Punkts größer als 0, kommt der Endpunkt mit s = 0 auf dem ersten Stück dazu, eine Kopie des ersten Punkts; der Strich ist dann ein Stück der Länge 0. Fällt c sonst auf die Länge eines Punkts, ist dieser Punkt das Ende, und kein Endpunkt kommt dazu. Kein Bild ändert sich dadurch: Ein Endpunkt auf einem Punkt läge an derselben Stelle wie er.

**P19, der Grund genauer.** Der Nachtrag von 22:41 UTC nannte nur SZ-16. `korpus/01-julia.fuga` (Zeile 57) und `korpus/projekt/lib/pinsel.fuga` (Zeile 15) schieben mit `:offset` um bis zu `wobble` mal `noise2`, im Preset `storm` und in der Szene `sturm` mit `wobble` 0.8. Nach N68 bleibt ein Tippen dort ein ruhender Punkt, und das erste Bild eines Strichs, dessen `:grow` bei 0 beginnt, ist ein Punkt an seinem Anfang, ab dem nächsten Bild schiebt `:offset` ihn mit. Die andere Lesart wäre die von `normalize` ([[LIB-39]]): Eine Richtung der Länge 0 ergäbe NaN, auch mit `wobble` 0, denn 0 mal NaN ist NaN. Ein Punkt an einer Lage aus NaN hat kein Bild; das Modell hält dort an, und eine GPU zeichnet ein solches Dreieck nicht. Das ist keine Antwort, die ein Programm wählen würde, sondern das Fehlen einer; eine dritte, eine feste Richtung für einen Punkt ohne Richtung, gibt kein Text her, und jede wäre willkürlich. Darum keine Karte. Wer will, dass ein Tippen mit `wobble` zittert, braucht einen neuen Satz.

**Was N68 an früheren Sätzen ändert.** N44a, N46c und N65 sagen „mit Länge 1“. N68 nimmt ihnen den Fall der Länge 0: Dort ist die Richtung (0, 0, 0), in jeder Komponente +0. Der Nachtrag von 22:41 UTC sagte, er ändere keinen Satz, der vorher stand; das stimmte für diese drei nicht. Ebenso gilt „unit(v) wie [[LIB-37]] und [[LIB-39]]“ in P22 nur für eine Länge über 0.

**NR-06: Das Modell hält an.** Der Nachtrag von 22:41 UTC sagte, das Modell halte an allen vier neuen Fragen an; im Bau maß es ein `defop`, das nichts aufruft, aber am Text, und `korpus/projekt/lib/pinsel.fuga` stand mit `E-GROESSE-02` in Zeile 13 unter `expects`. Nach Antwort 1 von NR-06 meldet ein solches Modul nichts. Nun hält das Modell dort an, bei `draw` und `draw-strokes` ohne `:size` und `:into` wie bei `(rel k)`. Für `(rel k)` ändert das ein Urteil, das das Modell vor dem Bau gab: `(defop g [(x Float)] -> Float (let [b (generate (rel 1.0) (fn [p] x))] x))` allein war `E-GROESSE-02` in Zeile 1 und hält nun an NR-06 an ([[RASTER-17]]). Ruft `main` das `defop` auf, bleibt es `E-GROESSE-02` an der Zeile des `(rel k)` oder des `draw`, nach beiden Antworten. `pinsel.fuga` steht nicht mehr unter `expects`.

**Die Überschrift des vorigen Nachtrags.** Im Commit 917e1e1 trug sie 22:50 UTC, eine Zeit nach dem Commit; im Commit 2db8f98 steht dort 22:41 UTC, die Zeit, zu der der Nachtrag geschrieben war. Sonst änderte sich an ihm nichts.
