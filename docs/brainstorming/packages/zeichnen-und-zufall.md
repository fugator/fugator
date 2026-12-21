# Zeichnen und Id/Zufall: Fragen zum Entscheiden

Paket Zeichnen und Id/Zufall, [Issue #279](https://github.com/fugator/fugator/issues/279). Stand vor der ersten Karte: 18.12.2026, geprüft an `main` bei a3da92f und an den offenen Pull Requests 221, 247, 260 und 261. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Das Paket bringt, was `main` in SZ-16 zum Zeichnen braucht: die Kurve als Wert, `draw` in 2D, `draw-strokes` mit `:grow`, `:offset` und `:color`, `over`, und die Regel, nach der ein Strich ein Pixel deckt. Dazu bringt es `kern.md` 4.6: `Id`, `event-id`, `new-id`, `id-of`, `random`, `hash` und `hash-float` für eine Zahl zwischen 0 und 1 aus einem Seed. Mit Bibliothek Teil 2 (`smoothstep`, `noise2`, `shift-hue`, `fade`) erreicht SZ-16 damit J2; die Pixel von `draw-strokes` und `over` legt dieses Paket für J3 fest.
2. Sechs Karten, alle zum Zeichnen: **K1** in welcher Einheit Breiten und Radien stehen (Höhe des Bildes, ein breiterer Raum oder Pixel), **K2** wie ein Strich ein Pixel deckt (16 Probepunkte mit weicher Kante oder hart), **K3** ob die Stücke eines Strichs mit derselben Id ein Strich sind, **K4** woher `draw-strokes` Kurve, Breite und Farbe eines Strichs nimmt, **K5** wo die Slots je Strich rechnen (CPU oder GPU), **K6** ob eine Funktion eine Kurve weitergeben darf, ohne sie zu lesen. Bei K3 empfehle ich B, bei den anderen fünf A.
3. Ohne Karte entscheidet dein Merge: zwei Konflikte mit entschiedenem Text, die man auf der Bühne nicht sieht (F3: Das Modell rechnet die Pixel von `draw` selbst, und die Golden Images aus E12 prüfen nur noch den Weg über die GPU; F9: Der Treffertest kommt später, obwohl deine Karte F6 bei Raster und GPU ihn hierher legte), eine Wurzel (F7: was eine Aufrufstelle ist), 17 kleine Fragen, 3 Fragen an die Werkzeuge, 10 Folgerungen, 52 neue Sätze und 7 neue Codes. Id und Zufall bekommen keine Karte: Kein Programm eines Szenarios oder des Korpus trennt ihre Antworten.
4. Die Nummern der Fragen: Mit NR-99 (PR 260) ist die höchste zweistellige vergeben; frei sind nur noch NR-01 bis NR-10, NR-12 und NR-13. Dieses Paket braucht keine Frage; für die nächsten schlage ich einen kleinen eigenen Pull Request für dreistellige Nummern vor (T1).

## Worum es geht

**Umfang.** `kern.md` 6.4 (Zeichnen) und 4.6 (Identität und Zufall), dazu, was die Stufen J2 und J3 von SZ-16 vom Zeichnen brauchen (`plan-durchsicht-2026-12-15.md` 1.3: „J2 | `main` ist bestimmt bis auf die Pixel: was `main` an `draw-strokes` gibt, mit `smoothstep`, `noise2`, `shift-hue`, `fade` und den Delegates“; „J3 | Das Bild ist bestimmt, auf das Bit, und der Prüfer prüft Deklarationen und Show“). Zwei Dinge kommen aus anderen Paketen hierher: `Curve` aus Bibliothek Teil 1 (PR 261: „`Curve` | Paket Zeichnen“), und aus Quellen und Drehbuch (PR 260, Karte K2 = B) die Frage, ob die Stücke eines Strichs zusammengehören („Ob `world` die Stücke eines Strichs zu einem zusammenfügt, hängt daran, was `draw-strokes` mit `:grow` tut. Das gehört zum Paket Zeichnen, wie `Curve`“, Nachtrag vom 17.12.2026, 13:12 UTC). Bibliothek Teil 1 hatte `random`, `hash`, `new-id` und `id-of` zu Teil 2 gelegt („Zufall hängt am Tick und am Kontext (`kern.md` 4.6); eigene Fragen“); der Plan des Koordinators gibt `kern.md` 4.6 diesem Paket, und so steht es hier. Rauschen (`noise2`) bleibt bei Teil 2.

**Was es nicht bringt.** Zeichnen in 3D (`:depth`, `:camera`), gesetzten Text, die übrigen Zeichen-Operatoren der Bibliothek (`draw-points`, `draw-lines`, `draw-circle`, `draw-polyline`, `draw-instances`, `draw-cards`, `draw-text`, `draw-rings`) und den Treffertest, dazu `paper-grain`, `pen-overlay` und `output`. Der Abschnitt „Nicht in diesem Paket“ nennt jedes mit seinem Ort. Die Regeln über Einheit, Deckung, Felder und Slots (K1, K2, K4, K5) gelten für diese Operatoren mit, wenn sie kommen.

**Stand.** Auf `main` bei a3da92f kennt das Modell weder Geometrie noch `draw` noch Zufall: `(generate (rel 1.0) (fn [p] (length-of linie)))` hält am Kasten `library` ([[GPU-39]]), und an `random`, `new-id` und `draw-strokes` hält es wie an jedem Namen, den es nicht kennt, am selben Kasten ([[20-expressions]]). Von `kern.md` 4.6 und 6.4 zählt `python model/spec.py sources` keinen der sechs Sätze; mit PR 221 zählen 6.4 Nr. 3 und Nr. 4 über [[RASTER-53]], [[RASTER-12]] und [[RASTER-13]] (`ADR-0078` im Zweig von PR 221). Zu SZ-16 hält das Modell heute an 34 Stellen; unter den Paketen Bibliothek Teil 1 und Quellen und Drehbuch bleibt `main` an `paper-grain` stehen, und darunter liest der Prüfer `draw-strokes` noch gar nicht.

**So liest du es.** Nach [[ADR-0079]] bekommt eine Karte nur, was man beim Schreiben oder auf der Bühne spürt, an einem Programm eines Szenarios oder des Korpus, oder was du verlangst. K1 bis K3 sieht man auf der Wand von SZ-16, SZ-12 und SZ-03, K4 und K5 spürt man beim Schreiben von SZ-16. Zu jedem Satz stehen Beispiele mit ihrem Ergebnis; das Modell kennt nichts davon, also habe ich sie von Hand aus den Sätzen gerechnet (die Deckungen und die Werte von `hash` mit einem kleinen Skript, das nur die Sätze nachrechnet; es liegt nicht im Repository). „Hält an“ heißt: Das Modell bestimmt nichts. Ein Raster schreibe ich hier als Tabelle der Texel, Zeile für Zeile; die Schreibweise der Beispiele im Modell legt der Bau fest (T2).

**Zusagen.** [[ZS-10]] (Noch einmal gleich) hält für `random`, weil `random` an keiner Sitzung hängt: Jeder Lauf gibt dieselben Zahlen. `new-id` und `event-id` hängen an der Sitzung, dem Lauf des Modells (P13). Die fünf Gesetze [[ZS-20]] bis [[ZS-24]] nehmen `random` und `new-id` aus („Ausgenommen sind auch Aufrufe von `random` und `new-id`, auch über etwas, das `p` aufruft: Sie hängen an der Aufrufstelle … Ob ein Aufruf dabei seinen Wert behält, sagt kein entschiedener Text“, [[ZS-20]]); F7 beantwortet, was eine Aufrufstelle ist, ändert die Gesetze aber nicht (Z8). `draw` rechnet wie `generate` Texel für Texel; [[GPU-16]] und [[AN-03]] gelten für seine GPU-Slots und seine Deckung unverändert (F3).

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Art | Karte | warum |
| --- | --- | --- | --- |
| F1 Längen im Raum des Zeichnens | Wurzel; unter B Konflikt mit [[RASTER-12]] | **K1** | auf der Wand: Mit der einen Antwort ist der Garten von SZ-12 eine grüne Fläche, mit der anderen sind die Halos von SZ-03 unsichtbar (ADR-0079 Satz 1); Plan 3.2 sah dafür die erste Karte vor |
| F2 Wie eine Form ein Texel deckt | Wurzel | **K2** | auf der Wand von SZ-16: Ein schräger Strich hat Treppen oder eine weiche Kante |
| F3 Die Pixel von `draw` rechnet das Modell | Konflikt mit E12 („Golden Images mit Toleranz“) | keine | man sieht es nicht; es entscheidet, ob es J3 gibt (Satz 4) |
| F4 Die Stücke eines Strichs | Wurzel | **K3** | auf der Wand von SZ-16 in Cue 3: An jeder Naht ein dunklerer Punkt, oder keiner |
| F5 Was ein Zeichen-Operator von einem Element liest | Wurzel; offen seit E12 („S10“) | **K4** | beim Schreiben: SZ-16 läuft, wie es dasteht, oder bekommt einen Fehler |
| F6 Auf welcher Ebene die Slots von `draw-strokes` rechnen | Wurzel; berührt `kern.md` 9.2 und [[GPU-28]] | **K5** | beim Schreiben: SZ-16 Zeile 58 liest `s.born`, eine `ShowTime`; auf der GPU ein Fehler |
| F7 Was eine Aufrufstelle ist | Wurzel | keine | kein Programm eines Szenarios oder des Korpus trennt die Antworten (Satz 4) |
| F8 Eine Kurve weitergeben | Wurzel; liest [[GPU-39]] | **K6** | beim Schreiben: SZ-16 Zeile 46 legt im `fn` von `fold` die Kurve eines Stücks in einen neuen `Stroke` |
| F9 Der Treffertest kommt später | Konflikt mit deiner Karte F6 bei [[ADR-0058]] | keine | kein Programm eines Szenarios oder des Korpus testet einen Treffer (Satz 4) |
| P1 bis P17 | kleine Fragen | keine | folgen entschiedenem Text oder einem Vorbild; kein Programm trennt ihre Antworten |
| T1 bis T3 | Fragen an die Werkzeuge | keine | sagen nichts über Fuga |
| Z1 bis Z10 | Folgerungen | keine | folgen aus entschiedenem Text und den Antworten |

Willst du zu einem Punkt ohne Karte eine, bekommt er eine (ADR-0079 Satz 5).

## Was schon gilt

| Was gilt | Quelle | Regeln |
| --- | --- | --- |
| „Geometrie (Kurve, Mesh, gesetzter Text) ist ein unveränderlicher Wert wechselnder Größe und in Delegates nie lesbar (E12, F17). Sie wird nur bei anderem Wert neu hochgeladen (E12); seit NF Schritt 3 gilt das für jede Sammlung und jedes Bild, die von der CPU auf die GPU gehen (7 Nummer 14).“ | `kern.md` 6.4 Nr. 1 | [[GPU-39]] („Geometrie im Delegate zu lesen ist ein Fehler.“), [[GPU-24]]; das Hochladen trägt PR 247 (`INCR-07` im Zweig) |
| „`draw` ist ein eingebauter Operator: Instanzen aus Liste, Pool, `Seq` oder den Texeln eines Rasters; Slots sind Delegates mit Ebene; `:into` zeichnet auf ein vorhandenes Ziel; Mischen `:over`, `:add`, `:max`, `:replace`. `generate` holt, `draw` schreibt (E12).“ | `kern.md` 6.4 Nr. 2 | keine |
| „`Color` ist linear und vormultipliziert (E12).“ | `kern.md` 6.4 Nr. 3 | [[RASTER-53]] |
| „Offen: der Koordinatenraum für 2D (E12).“ | `kern.md` 6.4 Nr. 4 | beantwortet für Lagen mit [[RASTER-12]] und [[RASTER-13]] (Karte F5 von [[ADR-0058]]) |
| „Der Typ nennt den Eckpunkt: `(Mesh V)`, `(Curve S)`.“; „Instanzen: Liste (Felder fester Größe werden hochgeladen), Pool, `Seq` oder die Texel eines Rasters. Ohne Instanzen bleiben die Delegates zweistellig.“; „Slots sind Delegates mit Ebene: Instanz auf der CPU, Instanz auf der GPU, Eckpunkt, Pixel. GPU-Slots müssen GPU-fähig sein und sehen nur Felder fester Größe.“; „Das Ergebnis von `:vertex` (Position plus weitere Felder) kommt in `:fragment` interpoliert an. Liefert `:fragment` einen Record, entsteht ein Record aus Rastern.“; „`:into` zeichnet auf ein vorhandenes Ziel (an Ort und Stelle, wenn es sonst niemand hält).“; „Mischen `:over`, `:add`, `:max`, `:replace`; Reihenfolge der Sammlung oder `:order`. Nur auf oberster Ebene.“ | E12 (`korpus/befunde.md`, Gruppe NC, entschieden am 30.11.2026) | teils [[GPU-05]], [[PURE-11]] |
| „Bibliothek: `draw-points`, `draw-instances`, `draw-cards` in Fuga über `draw`; `draw-strokes`, `draw-lines`, `draw-text`, `render` nativ mit demselben Slot-Vertrag.“ | E12 | keine |
| „Prüfung: für `draw` ist die Referenz der nicht optimierte Pfad auf lavapipe, dazu Golden Images mit Toleranz. "CPU gegen GPU" gilt für `generate`, Lifting und Pools.“ | E12 | keine (F3) |
| „Offen als eigene Entscheidung: Koordinatenraum für 2D (0 bis 1 in beiden Richtungen oder Höhe als Einheit). Offen: S10, Zeichen-Operator verlangt "Record mit Feld `curve`".“ | E12 | F1, F5 |
| „In 2D geht der Raum von `generate`, `sample` und `draw` in beiden Richtungen von 0 bis 1; `(0, 0)` ist die äußere Ecke des Texels, dessen `p.px` (0, 0) ist, und `x` und `y` wachsen mit `p.px.x` und `p.px.y`.“ | ADR-0058, Karte F5 | [[RASTER-12]] |
| „Die Zeile eines Rasters mit `p.px.y` gleich 0 liegt an einem Ausgang oben.“ | ADR-0058, Karte F5 | [[RASTER-13]] |
| „GPU-Körper sind der Delegate von `generate`, Texel-Operatoren beim Lifting, die GPU-Slots von `draw`, der Körper eines `for-each` über einen GPU-Pool und der Körper eines `defop` mit der Zusage `:gpu`.“ | W7 Regel 1 | [[GPU-05]] |
| „Wo eine Regel über Raster und GPU „oberste Ebene“ sagt, ist jede Stelle außerhalb eines GPU-Körpers gemeint.“ | ADR-0058 | [[GPU-07]] |
| „Eine Rechnung auf der GPU bedeutet dieselbe Rechnung auf der CPU, Texel für Texel und Element für Element.“ | ADR-0058, Karte F1 | [[GPU-16]], dazu [[AN-03]] |
| „Was in einem GPU-Körper nicht lesbar ist (Listen, Geometrie; `kern.md` 9.2), ist auch eingefangen ein Fehler.“ | NF Schritt 1 | [[GPU-24]] |
| „Das Format eines Rasters folgt seinem Texel-Typ: `Color` 16 Bit Float, …“ | E9 Regel 15 | [[RASTER-50]] |
| „Die Slots von `draw` und die Delegates von `filter`, `fold` und `iterate` bekommen die Codes des `fn`, wie 9.1 sagt.“ | `kern.md` 9.1 | [[PURE-11]] |
| „Textur pro Element bleibt erlaubt, mit Warnung W03.“ | E12 | [[GPU-68]] |
| „| Feld wechselnder Größe im GPU-Delegate lesen | nur Felder fester Größe | E12 | E-GPU-03 (F17) |“ und „| Geometrie im Delegate lesen | Slots von `draw` | E12 | wie F17 |“ | `kern.md` 9.2, Zeilen der Liste | [[GPU-28]], [[GPU-39]] |
| „Ein anderes Schlüsselwort, ein Schlüsselwort zum zweiten Mal und ein fehlendes `:tick` meldet der Prüfer mit `E-FORM-03`.“ | Islands | [[ISLAND-14]], dazu die Liste in [[ISLAND-12]] |
| „Die Stelle enthält den Zweig immer; der Zweig eines `match` ist sein Fall, nicht seine Position.“ | Swap | [[SWAP-09]] |
| „Gibt das Modell einem Programm Werte, gibt die Engine dieselben Befunde und in jedem Tick denselben Wert und dieselben Wirkungen, auf der CPU auf das Bit.“ | ADR-0054 Satz 2 | |
| „draw, Geometrie und Treffertest kommen mit den Kurven in ein eigenes Paket. Hier bleiben die GPU-Slots als Ort, E-GPU-03, der Raum, Color und W03.“ | ADR-0058, Karte F6 „A: Später, mit den Kurven“ | |
| Maßstab in Stufen J0 bis J3 | Karte 1 des Plans, „A: Ja, Stufen J0 bis J3“ (15.12.2026, 15:09:50 UTC) | |
| „`Id` ist ein CPU-Typ: vergleichbar, als Schlüssel erlaubt, sonst undurchsichtig. Quellen: `(event-id e)`, `(new-id salz…)`, `(id-of teil…)`. In GPU-Sammlungen ist die Identität Platz plus Generation (E8).“ | `kern.md` 4.6 Nr. 1 | teils [[IFACE-01]], [[EACH-21]], [[COLL-15]], [[GPU-33]] |
| „`(random salz)` kommt aus dem Seed der Island, der Aufrufstelle, dem Tick und dem Salz, ohne Session. `(hash …)` hängt nur an den Argumenten. Im Pixel-Delegate ist die Position als Salz nötig (E8, E9). Nachtrag vom 03.12.2026 (NF Schritt 2): `random` und `new-id` lesen Tick und Kontext und sind nicht umgebungsfrei; `hash`, `id-of` und `event-id` sind es. Wer einen Wert nur aus einem Seed will, nimmt `hash`; der Name für eine Zahl zwischen 0 und 1 daraus gehört NM und soll sich von `random` deutlich unterscheiden (`31` hat beides verwechselt).“ | `kern.md` 4.6 Nr. 2 | teils [[PURE-49]] (proposed), [[FN-20]] |
| „Drei Quellen: `(event-id e)` aus Session, Herkunft und Folgezähler des Absenders; `(new-id salz…)` aus Session, logischer Island, Aufrufstelle samt Element-Schlüssel, Tick und Salz; `(id-of teil…)` rein aus den Argumenten. `new-id` ohne Salz in einem Delegate gibt einen Hinweis.“; „Zufall: `(random salz)` aus Seed der Island, Aufrufstelle, Tick und Salz, ohne Session (die Show sieht jeden Abend gleich aus).“ | E8 | |
| „`random` im Pixel-Delegate braucht die Position als Salz“ | E9 („Aus E7/E8“) | |
| „Der Rang zählt überall, wo ein Satz den Element-Schlüssel nennt: `new-id` gibt zwei Gleichen verschiedene Ids, …“ | ADR-0052 | [[EACH-29]] |
| `StrokeId` ist ein Typ der Bibliothek mit `=`, ohne Literal, als Schlüssel wie `Id`; `ShowTime` hat 128 Bit; `Color`, `Vec2` | Bibliothek Teil 1 (PR 261: N72, `TIME-02` im Zweig) | |
| „Während der Stift zeichnet, liefert `Pen` jedes fest gewordene Stück eines Strichs als `(Committed s)`, alle Stücke eines Strichs mit derselben `StrokeId`.“ | Quellen und Drehbuch, Karte K2 „B: Stücke schon beim Zeichnen“ (PR 260, N5) | |

## Wurzeln und Konflikte

### F1 Längen im Raum des Zeichnens (Wurzel, Karte K1)

**Frage.** In welcher Einheit stehen Breiten, Radien und Größen beim Zeichnen? Die Lagen sind entschieden: 0 bis 1 in beiden Richtungen ([[RASTER-12]]). Auf einem Bild mit 16:9 ist eine Einheit waagrecht aber 1,78-mal so lang wie senkrecht, und eine Breite in diesem Raum gäbe liegende Ellipsen statt runder Pinsel (`plan-durchsicht-2026-12-15.md` 3.2). E12 ließ den Raum offen: „Koordinatenraum für 2D (0 bis 1 in beiden Richtungen oder Höhe als Einheit)“; [[RASTER-12]] hat für die Lagen die erste Möglichkeit gewählt. Für die Längen nennt der Plan in 3.2 drei Antworten; A, B und C hier sind seine a, b und c.

**Programme von der Bühne.** Der Korpus schreibt beides. Wie Pixel: SZ-12 Zeile 84 `(draw-lines gebogen :width (fn [s] (/ 3.0 (+ 1.0 s.tiefe))) …)` und Zeile 85 `(draw-points pollen :size 2.0 …)`, SZ-11 Zeile 87 `:size 2.0`, SZ-03 Zeile 53 `:size (fn [t] (* 4.0 …))`, 31-daten Zeile 67 `:width (fn [s] (/ 4.0 …))`, 33-schritte Zeile 51 `:width 4.0`. Wie Bruchteile des Bildes: SZ-03 Zeile 56 `:radius (fn [h] (* 0.08 h.staerke))`, 24-delegates Zeile 45 `(draw-circle (vec2 … 0.5) 0.02)`, 26-schwarm Zeile 57 `(triangle 0.006)`, 16-abend und SZ-07 `(text "Pause" :size 0.08)`. In SZ-16 kommt die Breite vom Stift (`:width s.width`); welche Zahl der Stift liefert, legt dieselbe Einheit fest.

**Antworten**, auf einer Wand mit 1920 × 1080:

| | A: Höhe des Bildes | B: `x` von 0 bis 16/9 | C: Pixel des Ziels |
| --- | --- | --- | --- |
| Satz | Längen messen in der Höhe des Ziels; Lagen bleiben 0 bis 1 | Lagen und Längen messen in der Höhe; `x` geht von 0 bis Breite durch Höhe | Längen messen in Texeln des Ziels; Lagen bleiben 0 bis 1 |
| SZ-12, `:width 3.0` | 3 Bildhöhen: Die Wand ist grün. Umschreiben auf 0.003 (3,2 px) | wie A | 3 px |
| SZ-03, `:radius 0.08` | 86 px | 86 px | 0,08 px, unsichtbar. Umschreiben auf 86.0 |
| SZ-16, Breite 0.004 vom Stift | 4,3 px an der Wand, 5,8 px am Display mit 2560 × 1440: immer derselbe Teil des Bildes | wie A | eine Breite 4.0 ist überall 4 Pixel: An einer Wand mit 3840 × 2160 ist der Strich halb so dick |
| `(vec2 0.5 0.5)` | Mitte des Bildes | links von der Mitte; die Mitte ist `(vec2 0.889 0.5)`. Ändert [[RASTER-12]] | Mitte des Bildes |
| umzuschreiben | 5 Programme mit Pixel-Zahlen (SZ-03 `:size`, SZ-11, SZ-12, 31, 33) | jedes Programm mit einer Lage `x`, dazu die 5 von A | 5 Programme mit Bruchteilen (SZ-03 `:radius`, 24, 26, 16, SZ-07) |

**Beispiel unter jeder Antwort.** Ein Ziel mit 16 × 9 Texeln und ein Strich aus einem einzigen Eckpunkt bei (0.5, 0.5) mit Breite 0.5, also ein runder Punkt (Deckung nach K2 A):

- A: eine runde Scheibe, 4,5 Texel breit und hoch, in der Mitte des Bildes, in den Spalten 5 bis 10 und Zeilen 2 bis 6; ihre mittlere Zeile ist 0.25, 1.0, 1.0, 1.0, 1.0, 0.25.
- B: dieselbe Scheibe um Spalte 4,5 statt um Spalte 8, also links von der Mitte, in den Spalten 2 bis 6.
- C: ein halbes Texel breit: Deckung 0.125 in zwei Texeln der Zeile 4, sonst nichts.

Zur Karte kommt, wie Plan 3.2 es vorsieht, ein Bild desselben Strichs aus SZ-16 unter A, B und C auf 16:9.

**Empfehlung: A.** Eine Show läuft auf Ausgängen verschiedener Auflösung (SZ-08, SZ-10, und in SZ-16 selbst Wand und Display); unter A sieht sie auf jedem gleich aus, wie [[RASTER-12]] es für die Lagen schon sagt. Gemessen wird in der Höhe, damit ein Pinsel rund bleibt. Der Preis: Breiten sind kleine Zahlen (0.004 statt 4.0), und fünf Programme schreiben sie um, sobald ihre Operatoren kommen (Zeichnen Teil 2); dieser Bau ändert an ihnen nichts. B gäbe quadratische Einheiten für Lagen und Längen, verschiebt aber jede Lage und ändert [[RASTER-12]], eine Entscheidung von dir. C passt zu den Pixel-Zahlen des Korpus, aber die Show sieht auf jeder Auflösung anders aus.

### F2 Wie eine Form ein Texel deckt (Wurzel, Karte K2)

**Frage.** Wie viel von einem Texel deckt ein Strich, ein Dreieck, ein Kreis? Das legt fest, ob eine Kante weich oder als Treppe erscheint, und es sind die Bits von J3.

**Programm von der Bühne.** SZ-16: Julia zieht einen schrägen Strich; die Wand zeigt ihn bei 1920 × 1080 mit 4 Pixeln Breite.

**Antworten.**

- **A: 16 Probepunkte (Empfehlung).** Ein Texel hat 16 Probepunkte, in vier Reihen zu vier, jeder in der Mitte seines Sechzehntels. Die Deckung ist der Anteil der Probepunkte, die in der Form liegen, also 0, 1/16, …, 1. Auf der Wand: eine weiche Kante, ohne Treppen.
- **B: Hart.** Ein Probepunkt, die Mitte des Texels. Die Deckung ist 0 oder 1. Auf der Wand: an jedem schrägen Strich Treppen mit 1 Pixel Stufe.

**Beispiele.** Ein Ziel mit 4 × 4 Texeln, ein Strich von (0, 0) nach (1, 1), Breite 0.25 (ein Texel nach K1 A). Deckung je Texel:

| Zeile | A | B |
| --- | --- | --- |
| 0 | 0.875, 0.1875, 0, 0 | 1, 0, 0, 0 |
| 1 | 0.1875, 0.875, 0.1875, 0 | 0, 1, 0, 0 |
| 2 | 0, 0.1875, 0.875, 0.1875 | 0, 0, 1, 0 |
| 3 | 0, 0, 0.1875, 0.875 | 0, 0, 0, 1 |

Ein Ziel mit 8 × 2 Texeln, ein waagrechter Strich von (0.0625, 0.375) nach (0.9375, 0.375), Breite 0.5: unter A obere Zeile 0.6875, 0.75, 0.75, 0.75, 0.75, 0.75, 0.75, 0.6875 (an den runden Enden weniger), untere Zeile 0.1875, 0.25, …, 0.25, 0.1875; unter B oben 1, unten 0.

**Warum 16 Probepunkte und nicht der Abstand zum Rand.** Eine weiche Kante ginge auch über den Abstand der Mitte zum Rand („Deckung 0,5 minus Abstand in Texeln“). Für Striche und Kreise sieht das wie A aus, aber zwei Dreiecke mit gemeinsamer Kante decken ein Texel an der Kante dann je zur Hälfte, und übereinander gemischt bleibt eine helle Linie, wo keine sein soll. Mit Probepunkten gehört jeder Punkt genau einem Dreieck (P5), und die Linie gibt es nicht. Was A von der Abstandsrechnung unterscheidet, sieht man nur an solchen Kanten und in den letzten Bits; kein Programm eines Szenarios oder des Korpus zeichnet solche Kanten, darum steht es hier und nicht auf K2.

**Empfehlung: A.** Eine Projektion zeigt Treppen deutlich, und Julias Striche sind schräg. A ist auf der GPU rechenbar wie auf der CPU: Der Shader prüft dieselben 16 Punkte. B ist schneller und einfacher, sieht aber nach 1990 aus.

### F3 Die Pixel von `draw` rechnet das Modell (Konflikt mit E12, keine Karte)

**Konflikt.** E12 sagt: „Prüfung: für `draw` ist die Referenz der nicht optimierte Pfad auf lavapipe, dazu Golden Images mit Toleranz. "CPU gegen GPU" gilt für `generate`, Lifting und Pools.“ Danach gäbe das Modell für `draw` keine Pixel. Später entschiedener Text sagt anderes: [[ADR-0054]] Satz 2 („auf der CPU auf das Bit“) gilt für jedes Programm, dem das Modell Werte gibt; Karte F1 von [[ADR-0058]] gibt jedem Wert auf der GPU den Wert der CPU-Referenz ([[GPU-16]], dessen Erklärung `draw` bis zu diesem Paket ausnimmt: „`draw` kommt später“); und die Stufe J3, die du auf Karte 1 des Plans gewählt hast, heißt „Das Bild ist bestimmt, auf das Bit“.

**Antworten.**

- **Das Modell rechnet die Pixel (Empfehlung).** `draw` und `draw-strokes` rechnen im Modell wie `generate`, Texel für Texel nach F2 und P17, mit den Slots als Rechnung auf der CPU; die Engine auf der CPU wird daran gemessen wie an allem anderen ([[ADR-0054]]). Lavapipe und Golden Images mit Toleranz bleiben als Prüfung des Wegs über die GPU, wo [[AN-03]] Abweichungen erlaubt; die Referenz ist das Modell, nicht lavapipe. Der Satz aus E12 gilt dann nur noch für die GPU.
- **E12 bleibt ganz.** Die Referenz für `draw` ist lavapipe, und das Modell hält an `draw` immer an. SZ-16 käme nie über J2 hinaus.

**Empfehlung: die erste.** Sie nimmt E12 nur dort zurück, wo später entschiedener Text schon anders sagt. Auf der GPU gilt [[AN-03]] auch für die Deckung: Ein Probepunkt genau an einer Kante kann dort auf die andere Seite fallen, weil eine Rechnung mit `Float` umgeordnet werden darf; eine neue Annahme braucht es dafür nicht.

**Warum keine Karte.** Auf der Bühne sieht man den Unterschied nicht; er entscheidet, ob es J3 gibt (ADR-0079 Satz 4).

### F4 Die Stücke eines Strichs (Wurzel, Karte K3)

**Frage.** Seit Karte K2 von Quellen und Drehbuch schickt der Stift einen Strich in Stücken, alle mit derselben `StrokeId`. SZ-16 hängt jedes Stück als eigenen `Stroke` an (Zeilen 45 bis 47), mit eigenem `:born`. Zeichnet `draw-strokes` sie als einzelne Striche oder als einen?

**Programm von der Bühne.** SZ-16, Cue 3 „Auflösen“: `dissolve` geht in 20 s auf 1, `:color` macht die Striche mit `(fade (- 1 (control dissolve)))` durchsichtig. Ein Strich aus fünf Stücken, halb verblasst.

**Antworten.**

- **A: Jedes Stück für sich.** Jedes Element ist ein eigener Strich. Wo zwei Stücke sich an der Naht überdecken (ihre runden Enden), mischt die Farbe zweimal: Auf der Wand hat ein halb verblasster Strich an jeder Naht einen dichteren Punkt. Solange er deckend ist, sieht man nichts. SZ-16 bleibt, wie es ist.
- **B: Gleiche Id, ein Strich (Empfehlung).** Elemente mit gleichem Feld `id` sind ein Strich: Ihre Stücke decken zusammen, und jeder Probepunkt mischt einmal. Jedes Stück behält sein eigenes `:grow` und seine Farbe. Auf der Wand: keine Nähte; das neueste Stück wächst in 0,4 s an das vorige an. SZ-16 bleibt, wie es ist.
- **C: Das Programm fügt zusammen.** `draw-strokes` weiß nichts von Ids; `world` hängt ein Stück an den `Stroke` mit derselben Id an, statt einen neuen anzulegen. SZ-16 Zeilen 45 bis 47 werden umgeschrieben (dazu braucht es einen Operator, der eine Kurve verlängert), und der ganze Strich hat ein `:born`, das des ersten Stücks: Spätere Stücke erscheinen ohne zu wachsen.

**Beispiel.** Ein Ziel mit 4 × 1 Texeln, zwei Stücke mit derselben Id: von (0.125, 0.5) nach (0.5, 0.5) und von (0.5, 0.5) nach (0.875, 0.5), Breite 1.0 (eine Höhe), Farbe weiß mit Deckkraft 0.5, vormultipliziert (0.5, 0.5, 0.5, 0.5). Die Deckkraft `a` je Texel:

| | Texel 0 | Texel 1 | Texel 2 | Texel 3 |
| --- | --- | --- | --- | --- |
| A | 0.4375 | 0.59375 | 0.59375 | 0.4375 |
| B | 0.4375 | 0.5 | 0.5 | 0.4375 |
| C | wie B | | | |

Unter A ist die Naht in Texel 1 und 2 dichter; unter B nicht. An den Enden fehlt unter jeder Antwort etwas, weil das runde Ende nicht das ganze Texel deckt.

**Empfehlung: B.** Du hast auf K2 die Stücke gewählt, damit der Strich dem Stift folgt; B zeigt ihn dann ohne Nähte, ohne dass SZ-16 sich ändert. Der Preis: `draw-strokes` liest ein weiteres Feld nach Namen, `id` (F5); hat ein Record keins, ist jedes Element ein eigener Strich.

### F5 Was ein Zeichen-Operator von einem Element liest (Wurzel, Karte K4)

**Frage.** `draw-strokes` muss von jedem Element die Kurve, die Breite und die Farbe kennen. E12 ließ offen, wie: „S10, Zeichen-Operator verlangt "Record mit Feld `curve`"“. 15-strich-leben schreibt dazu in einem Kommentar (Zeilen 112 bis 114): „BEFUND S10: draw-strokes verlangt "einen Record mit einem Feld curve". Das ist eine“ / „Anforderung an die Gestalt des Records, kein fester Typ. Interface (HasCurve)“ / „oder ein fester Huellen-Typ (Drawn :curve … :data …)?“.

**Programm.** SZ-16 Zeilen 56 bis 62: `(|> strokes (draw-strokes :grow … :offset … :color …))` über einer Liste von `Stroke` mit den Feldern `id`, `curve`, `color`, `width` und `born`. Es nennt weder Kurve noch Breite. So schreibt der ganze Korpus: `draw-points` zeichnet an `t.pos`, ohne es zu nennen (SZ-03 Zeile 52), `draw-lines` zwischen `s.a` und `s.b` (31-daten Zeile 67).

**Antworten.**

- **A: Felder nach Namen (Empfehlung).** Ein Zeichen-Operator liest von einem Element die Felder, die seine Signatur nennt; ein Slot gleichen Namens ersetzt das Feld. `draw-strokes` liest `curve`, `width`, `color` und, unter K3 B, `id`. SZ-16 und 15-strich-leben laufen, wie sie dastehen. Fehlt ein Feld und sein Slot, ist es ein Fehler am Aufruf.
- **B: Ein Interface.** Die Bibliothek hat `(definterface Strich [t] …)` mit `curve-of` und `width-of`; ein Programm schreibt für seinen Record eine Instanz. SZ-16 bekommt einen Fehler am Aufruf, bis es zwei Zeilen `instance` dazuschreibt.
- **C: Alles über Slots.** `:curve (fn [s] s.curve)` und `:width (fn [s] s.width)` sind Pflicht. SZ-16 bekommt einen Fehler, bis es beide dazuschreibt.

**Beispiel.** `(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))` und `(draw-strokes spuren)`: unter A gezeichnet, unter B ein Fehler (keine Instanz), unter C ein Fehler (kein `:curve`). `(defrecord Spur (curve (Curve Vec2)) (color Color))` ohne `width`: unter A `E-ZEICHNEN-05` am Aufruf; mit `:width (fn [s] 0.004)` gezeichnet.

**Empfehlung: A.** So liest der Korpus durchweg; ein Programm schreibt seinen Record einmal und zeichnet ihn, ohne Hülle und ohne Instanz. Der Prüfer kennt die Felder eines Records und meldet ein fehlendes am Aufruf. Der Preis: Ein Feldname wird Teil der Schnittstelle der Bibliothek; wer sein Feld `kurve` nennt, schreibt `:curve (fn [s] s.kurve)`. B ist die strengere Form, die erst mit Interfaces über mehrere Typparameter bequem würde ([[NR-41]] ist offen).

### F6 Auf welcher Ebene die Slots von `draw-strokes` rechnen (Wurzel, Karte K5)

**Frage.** E12: „Slots sind Delegates mit Ebene: Instanz auf der CPU, Instanz auf der GPU, Eckpunkt, Pixel.“ Welche Ebene haben `:width`, `:color` und `:grow` von `draw-strokes`, die einmal je Strich rechnen?

**Programm.** SZ-16 Zeile 58: `:grow (fn [s] (smoothstep 0 0.4 (- t (seconds s.born))))`. `s.born` ist eine `ShowTime`, eine ganze Zahl mit 128 Bit (`TIME-02` in PR 261).

**Was es berührt.** E12 und `kern.md` 9.2 nahmen an, `:color` von `draw-strokes` rechne auf der GPU. Die Liste in 9.2 hat die Zeile „| Feld wechselnder Größe im GPU-Delegate lesen | nur Felder fester Größe | E12 | E-GPU-03 (F17) |“, und F17 ist `:color` an `draw-strokes`. [[GPU-28]] („Ein Feld wechselnder Größe im GPU-Delegate zu lesen ist ein Fehler.“) sagt in seiner Erklärung „Im Dokument ist es `:color` an `draw-strokes`, das eine Kurve liest“ und hat genau diesen Aufruf als Beispiel. Die Meldung von F17 lautet „Feld 'curve' hat wechselnde Groesse und ist im GPU-Delegate nicht lesbar. Lesbar sind id, color, width, born.“

**Annahme.** Dass `(seconds s.born)` auf der GPU nicht geht, sagt kein entschiedener Text: `ShowTime` hat feste Größe, aber WGSL kennt keine ganze Zahl mit 128 Bit, und ob der Compiler sie dort nachbildet, sagt niemand. Unter B müsste der Bau das klären; unter A stellt sich die Frage nicht.

**Antworten.**

- **A: Je Strich auf der CPU (Empfehlung).** `:width`, `:color` und `:grow` rechnen einmal je Strich und Tick auf der CPU; `:offset` je Eckpunkt und `:fragment` je Pixel auf der GPU. SZ-16 läuft. F17 bleibt ein Fehler mit `E-GPU-03`, aber nach [[GPU-39]] („Geometrie im Delegate zu lesen ist ein Fehler.“), nicht nach [[GPU-28]]; seine Meldung sagt „im Delegate“ statt „im GPU-Delegate“ (Z5). [[GPU-28]] behält seinen Text und bekommt ein Beispiel an `:fragment`, das eine Kurve liest; der Fall F17 in `kern.md` 9.2 gehört dann zur Zeile „Geometrie im Delegate lesen“.
- **B: Je Strich auf der GPU.** Wie E12 und F17 es lasen. SZ-16 Zeile 58 ist ein Fehler, sofern `ShowTime` auf der GPU nicht geht; das Programm rechnet das Alter vorher auf der CPU, etwa in einem `for-each`, das jedem Strich ein Feld `alter` gibt.

**Beispiel.** `(draw-strokes strokes :grow (fn [s] (if (> (seconds s.born) 1.0) 1.0 0.5)))`: unter A gezeichnet, unter B ein Fehler am Slot, weil er nicht in der Teilmenge für WGSL liegt ([[GPU-22]]).

**Empfehlung: A.** Striche sind Hunderte, nicht Hunderttausende; eine Rechnung je Strich auf der CPU kostet nichts, darf alles lesen, was die CPU kennt (Zeit, Enums mit Payload), und das Ergebnis geht als Feld fester Größe auf die GPU. Wo viele Instanzen gezeichnet werden (Partikel), legen ihre Operatoren die Ebene auf die GPU (P8); das entscheidet dann ihr Paket.

### F7 Was eine Aufrufstelle ist (Wurzel, keine Karte)

**Frage.** `random` und `new-id` hängen an der Aufrufstelle. Was ist sie? Am Text gemessen (Zeile und Spalte) ändert jede Zeile darüber alle Zufallswerte darunter, auch beim Swap; am Weg der Namen gemessen nur, was im selben Namen steht.

**Empfehlung.** Die Aufrufstelle ist der Weg zum Aufruf: das Modul, die Island oder Definition, in der er steht, von außen nach innen die Namen der `let`-Bindungen und die Zweige bis zu ihm (der Dann- oder Sonst-Zweig eines `if`, der Fall eines `match`, wie [[SWAP-09]] es für die Stelle einer Instanz sagt: „der Zweig eines `match` ist sein Fall, nicht seine Position“), und seine Nummer unter den Aufrufen derselben Art unter dem innersten Namen oder Zweig, in der Folge des Texts; `random`, `random2` und `random3` zählen zusammen, `new-id` für sich. Steht er in einem Operator, steht die Aufrufstelle des Operators davor, so wie ein Operator ohne Zustand `(entered?)` „an seiner Aufrufstelle“ liest ([[DEFOP-17]]). Ein `fn` zählt dort, wo er steht ([[FN-20]]). Ein Element eines `for-each` gehört nicht zur Aufrufstelle von `random`; wer je Element andere Zahlen will, gibt Index oder Schlüssel als Salz, wie SZ-03 und 26-schwarm es tun. Bei `new-id` gehört der Element-Schlüssel dazu, wie E8 es sagt.

**Warum nicht wie beim Swap.** Beim Swap ordnet die Stelle einer Instanz mit Zustand alte und neue Fassung einander zu, „erst über den unveränderten Aufruf, Wert-Literale nicht mitgezählt, dann über die Reihenfolge der übrigen“ ([[SWAP-05]]). Eine Zufallszahl hat keine alte Fassung, mit der sie verglichen würde: Auch der erste Lauf einer Fassung muss sie kennen, und jeder Lauf derselben Fassung gibt dieselbe. Darum zählt die Nummer schlicht in der Folge des Texts. Die offene Frage [[NR-60]] (eine Zelle ohne eindeutige Stelle) betrifft das nicht, weil die Nummer jede Aufrufstelle eindeutig macht.

**Beispiele**, im ersten Tick von `main`, gerechnet nach P12 und P13. `(let [a (random 1) b (random 1)] (= a b))` ist `false`: `a` ist 0.8528566, `b` 0.36111104 (zwei Namen). `(let [a [(random 1) (random 1)]] (= (first a) (last a)))` ist `false`: 0.8528566 und 0.7350613 (Nummer 0 und 1 unter `a`). `(for-each [i (range 3)] (random))` gibt dreimal 0.69526833; `(for-each [i (range 3)] (random i))` gibt 0.6064759, 0.6306047, 0.1399427. Fügt ein Swap vor `a` eine Bindung `z` ein, behält `a` seine Zahlen; schreibt er in `a` vor den Aufruf ein zweites `random`, bekommt der alte die Nummer 1 und andere Zahlen.

**Warum keine Karte.** Kein Programm eines Szenarios oder des Korpus trennt die Antworten: Alle Aufrufe von `random` im Korpus stehen mit Salz in einem `:init` oder einem Element-Körper (26-schwarm, SZ-03, 02, 20a, 20b) oder werden nach Z2 zu `hash-float`.

### F8 Eine Kurve weitergeben (Wurzel, Karte K6)

**Frage.** [[GPU-39]]: „Geometrie im Delegate zu lesen ist ein Fehler.“ `kern.md` 6.4 Nr. 1: „in Delegates nie lesbar“. Ist es schon Lesen, eine Kurve in einem Delegate weiterzugeben, in ein Feld, eine Bindung, eine Sammlung oder als Ergebnis?

**Programm.** SZ-16 Zeilen 43 bis 47: Der `fn` von `fold` legt `s.curve`, die Kurve eines Stücks vom Stift, in einen neuen `Stroke`. Anders kommt eine Kurve aus einem Event nicht in die Liste der Striche, denn `fold` braucht einen Delegate.

**Antworten.**

- **A: Weitergeben ist kein Lesen (Empfehlung).** Lesen heißt, aus einer Geometrie etwas zu rechnen, etwa ihre Länge oder ihre Punkte. SZ-16 läuft. `(fn [s] (length-of s.curve))` bleibt `E-GPU-03`; in einem GPU-Körper ist eine Geometrie nach [[GPU-24]] auch weitergegeben ein Fehler.
- **B: Jede Erwähnung ist Lesen.** SZ-16 Zeile 46 ist `E-GPU-03`, und eine Kurve aus einem Event kommt in keine Liste, bis ein Operator der Bibliothek das ohne Delegate kann.

**Beispiel.** `(fold (list (Curve Vec2)) [(curve [(vec2 0.0 0.0)])] (fn [acc k] (append acc [k])))`: unter A eine Liste mit einer Kurve, unter B `E-GPU-03`. `(filter ks (fn [k] (> (length-of k) 1.0)))` mit `ks` einer Liste von Kurven: unter beiden `E-GPU-03`.

**Empfehlung: A.** [[GPU-24]] unterscheidet schon „nicht lesbar“ und „eingefangen“, also Lesen und Haben. Programm 15 des alten Korpus ist „nach E12 korrigiert“ (`korpus/befunde.md`) und gibt in Zeile 65 in einem `fn` eine Kurve weiter (`(with s :curve (extend s.curve pts))`); E12 sah darin keinen Fehler. Unter A ist `extend` dort trotzdem Lesen, weil es aus der Kurve rechnet; das sagt das Paket, das `extend` bringt. Der Preis: Der Prüfer unterscheidet, ob ein Ausdruck eine Geometrie nur bewegt oder etwas aus ihr rechnet.

### F9 Der Treffertest kommt später (Konflikt mit deiner Karte F6 bei Raster und GPU, keine Karte)

**Konflikt.** Auf Karte F6 des Pakets Raster und GPU hast du „A: Später, mit den Kurven“ gewählt, und die Antwort sagte weiter: "draw, Geometrie und Treffertest kommen mit den Kurven in ein eigenes Paket. Hier bleiben die GPU-Slots als Ort, E-GPU-03, der Raum, Color und W03." ([[ADR-0058]]). Dieses Paket bringt `draw`, Geometrie und Kurven, aber keinen Treffertest.

**Empfehlung.** Der Treffertest kommt mit dem Szenario, das ihn braucht, etwa Radieren durch Berühren. Für ihn bleibt E12 stehen: „Treffertest: auf der CPU für Geometrie-Werte (ungenau bei Verformung im Delegate), sonst ID-Raster mit Readback.“ N24 macht das ID-Raster schon möglich.

**Warum keine Karte.** Kein Programm eines Szenarios oder des Korpus testet einen Treffer; man spürt die Verschiebung weder beim Schreiben noch auf der Bühne (ADR-0079 Satz 4). Willst du ihn hier, kommt er hier hinein, und das Paket wird um einen Operator und seine Beispiele größer.

## Kleine Fragen

**P1 Zwischen zwei Punkten.** Eine Kurve läuft zwischen zwei Eckpunkten gerade. Grund: Der Stift reduziert seine Punkte mit `FitCurve :tolerance 0.5`; gerade Stücke durch die behaltenen Punkte liegen dann so nah an der Bewegung, wie der Stift es verspricht. Eine Kurve, die gerundet durch die Punkte läuft (Catmull-Rom), würde zwischen ihnen von dieser Bewegung abweichen. Kein Programm des Korpus schreibt eine Kurve mit wenigen Punkten von Hand; 33-schritte schreibt für eine gerundete Linie ausdrücklich `:smooth true` an `draw-polyline`.

**P2 Ein Mesh.** `(mesh xs)` macht aus je drei aufeinanderfolgenden Eckpunkten ein Dreieck. Bleiben am Ende ein oder zwei übrig, zeichnen sie nichts, mit einer Warnung zur Laufzeit wie bei [[NUM-04]]. Grund: `draw` braucht eine Geometrie, und eine Liste von Dreiecken ist die kleinste, die alles Weitere trägt (`triangle`, Karten, Instanzen).

**P3 Der Eckpunkt.** Der Eckpunkt einer Geometrie ist `Vec2` oder ein Record mit dem Feld `pos` vom Typ `Vec2`; `PenSample` der Bibliothek hat es (PR 260, N4). Seine übrigen Felder sieht `draw` in `:vertex` und `:fragment`; `draw-strokes` liest nur `pos`, keinen Druck. Wer den Druck zeichnen will, braucht einen Slot je Eckpunkt für die Breite; der kommt, wenn ein Programm ihn braucht.

**P4 Instanzen aus einem Raster.** Über die Texel eines Rasters ist `i` der Wert des Texels, Zeile für Zeile ([[RASTER-13]]). Ohne `:instances` ist `i` der Wert `(nothing)` („Ohne Instanzen bleiben die Delegates zweistellig“, E12).

**P5 Kanten von Dreiecken.** Liegt ein Probepunkt genau auf einer Kante, gehört er zum Dreieck, wenn sie eine obere (waagrecht, das Dreieck darunter) oder eine linke Kante ist: die Regel „oben links“ von Direct3D und Vulkan. So gehört er von zwei Dreiecken mit gemeinsamer Kante genau einem. Ein Strich deckt einen Probepunkt, wenn dessen Abstand zur Mittellinie höchstens die halbe Breite ist.

**P6 Mischen je Probepunkt.** Jeder Probepunkt beginnt mit dem Wert des Ziels; jede Form, die ihn deckt, mischt ihren Wert hinein, in der Reihenfolge der Instanzen und darin der Dreiecke; das Texel bekommt den Mittelwert seiner 16 Punkte. Mischen: `:over` (Vorgabe) z ← s + z·(1 − s.a), `:add` z ← z + s, `:max` je Kanal das Größere, `:replace` z ← s. Bei einem Feld aus `Float` oder einem Vektor ist `:over` wie `:replace`. Felder aus `Int`, `Bool` oder einem Enum haben einen einzigen Probepunkt, die Mitte, und gehen nur mit `:replace`, sonst `E-ZEICHNEN-03`; so schreibt man ein Raster aus Ids für den Treffertest (E12). Grund für „je Probepunkt“: Nur so decken zwei Dreiecke mit gemeinsamer Kante das Texel zusammen ganz (F2).

**P7 Der Wert des Slots `:fragment`.** Er wird einmal je Texel an dessen Mitte gerechnet. In `f` sind die Felder des Eckpunkts aus `Float`, Vektoren und `Color` linear über das Dreieck gemischt, die übrigen nimmt `draw` vom ersten Eckpunkt des Dreiecks. Bei `draw-strokes` trägt `f` die Farbe des Strichs (`.color`) und `.u`, den Anteil seiner Länge am nächsten Punkt der Mittellinie. Ohne `:fragment` ist der Wert `f.color`.

**P8 Ebenen der Slots von `draw`.** `:vertex (fn [v i] …)` rechnet je Eckpunkt, `:fragment (fn [f i] …)` je Pixel, beide auf der GPU; `draw` selbst hat keinen Slot je Instanz. Welche Ebene ein Slot eines Operators der Bibliothek hat, steht in seiner Signatur; Slots je Instanz auf der GPU gibt es bei Operatoren für viele Instanzen (Partikel), die später kommen.

**P9 Ziel und Größe.** Ohne `:size` und ohne `:into` zeichnet `draw` auf ein neues Raster der Größe `(rel 1.0)`: SZ-16 schreibt keines von beiden. Mit beiden ist es `E-ZEICHNEN-02`. Ein neues Ziel ist leer: jede Zahl 0, jede `Color` (0, 0, 0, 0). Ein `:into` gibt ein neues Raster mit dem Inhalt des Ziels als Anfang; dass es an Ort und Stelle geschieht, wenn es sonst niemand hält, ist Optimierung (E12).

**P10 `:grow` und `:offset`.** `:grow (fn [s] g)` zeichnet von der Kurve das Stück vom Anfang bis zum Anteil `g` ihrer Länge, mit einem Endpunkt dazwischen; unter 0 zählt `g` als 0, über 1 als 1, ohne `:grow` ist es 1. `:offset (fn [s p u] d)` schiebt jeden Eckpunkt um `d` (in Einheiten nach K1) entlang der Normalen der Kurve an ihm; `p` ist seine Lage, `u` sein Anteil an der Länge der ganzen Kurve. Die Normale an einem Eckpunkt ist für die Richtung `r` vom vorigen zum nächsten Eckpunkt (an den Enden die des ersten oder letzten Stücks) der Vektor (r.y, −r.x) der Länge 1, beide im Raum der Höhe (N25): Auf dem Ausgang, dessen erste Zeile oben liegt ([[RASTER-13]]), zeigt sie links von der Richtung. Ein positives `d` schiebt einen Strich, der nach rechts läuft, also nach oben. `:grow` schneidet zuerst, dann schiebt `:offset`. In SZ-16 ist `d` eine `Float`, sofern Teil 2 `noise2` eine `Float` geben lässt.

**P11 `over`.** `(over unten oben)` legt `oben` über `unten`: je Kanal oben + unten·(1 − oben.a), auf `Color`, und über Rastern Texel für Texel, weil `over` ein Texel-Operator ist ([[RASTER-30]], [[RASTER-31]]). So liest es [[EFFECT-06]] schon („Mit `an` wahr liegt `funken` über dem Hintergrund“), und SZ-16 Zeile 65 legt den Stift über das Bild.

**P12 Die Rechnung von `hash`.** `hash` mischt die Argumente als Wörter zu 32 Bit nacheinander ein, h ← pcg(h xor w), mit h = 0 am Anfang und der Funktion `pcg` von Jarzynski und Olano (2020, „Hash Functions for GPU Rendering“): s = w·747796405 + 2891336453, t = ((s >> ((s >> 28) + 4)) xor s)·277803737, pcg(w) = (t >> 22) xor t, alles modulo 2³². Ein `Int` ist ein Wort; eine `Float` ihre 32 Bit, −0.0 wie 0.0 und jedes NaN wie 0x7FC00000; `true` 1, `false` 0; ein Vektor oder eine `Color` ihre Komponenten in ihrer Folge; ein `String` oder `Keyword` seine Länge in Bytes und dann seine Bytes in UTF-8, je vier zu einem Wort, das erste Byte unten, das letzte Wort mit Nullbytes aufgefüllt; ein Enum ohne Payload die Nummer seines Falls ab 0; eine `ShowTime` ihre vier Wörter, eine `Duration` ihre zwei, das unterste zuerst. Ein Record, ein Enum mit Payload, eine Sammlung, ein Raster, eine Geometrie, eine Funktion, ein `Id` und eine `StrokeId` sind kein Argument von `hash`, sondern ein Fehler des Typs: Records bekämen `Hash` erst nach [[IFACE-07]] („`derive` ist eine Umschreibung auf `instance`, feldweise, für eine feste Menge von Interfaces der Bibliothek (`Lerp`, `Eq`, `Hash`, `Ord`, …)“), und das gehört zur Bibliothek; mit einem `Id` rechnet nach N38 niemand. Das Ergebnis ist das Wort als `Int` ([[NUM-01]]); `hash-float` nimmt seine oberen 24 Bit mal 2⁻²⁴. Grund: Nur mit einer festen Rechnung gibt die Engine dasselbe Bit (ADR-0054); `pcg` braucht nur Rechnungen mit ganzen Zahlen und ist darum auf der GPU genau so ([[AN-03]]: „Schritte mit `Int` und `Bool` weichen nicht ab“). `true` und `1` geben dasselbe; das schadet nicht, weil `hash` nur eine Zahl gibt.

**P13 Seed, Tick und Sitzung.** Jede Island hat den Seed 0. Eine Angabe `:seed` am Kopf einer Island gibt es nicht: [[ISLAND-12]] zählt die Schlüsselwörter einer Island auf, und [[ISLAND-14]] macht jedes andere zu `E-FORM-03`. Zwei Islands bekommen trotzdem verschiedene Zahlen, weil die Aufrufstelle den Namen der Island enthält. Der Tick ist die Nummer des Ticks der Island seit ihrem Start im Lauf, der erste hat die Nummer 0. `random` ist `hash-float` über diese Wörter in dieser Folge: den Seed, den `hash` des Wegs der Aufrufstelle als Text, die unteren und die oberen 32 Bit der Nummer des Ticks, dann das Salz. Der Weg als Text ist das Modul (ohne Modul leer), dann je mit `/` davor die Island oder Definition, die Namen der Bindungen und die Zweige (`then`, `else`, beim `match` `case:` und der Name des Falls), dann `#` und die Nummer: `(let [a (random 1)] a)` in `main` ohne Modul hat den Weg `/main/a#0`. Die Sitzung aus E8 ist der Lauf, im Modell eine `Session` (`65-stored`): `random` hängt nicht an ihm und gibt nach einem Neustart dieselben Zahlen; `new-id` und `event-id` hängen an ihm und geben nach einem Neustart andere Ids, auch an derselben Aufrufstelle im selben Tick, so dass ein gespeichertes `Id` nie mit einem neuen zusammenfällt. Ids aus verschiedenen Quellen (`event-id`, `new-id`, `id-of`) sind nie gleich.

**P14 `random` ohne Lage im Pixel-Delegate.** E8: „Im Pixel-Delegate ist die Pixel-Position als Salz nötig.“ E9: „`random` im Pixel-Delegate braucht die Position als Salz“. `kern.md` 4.6 Nr. 2: „Im Pixel-Delegate ist die Position als Salz nötig“. Also ist es ein Fehler, `E-ZUFALL-01`, wenn kein Salz eines `random` im Delegate von `generate` oder in `:fragment` den ersten Parameter des Delegates liest. Wer ein ganzes Bild in einem Tick mit derselben Zufallszahl färben will, ein Blitz etwa, rechnet sie außerhalb und fängt sie ein: `(let [r (random 1)] (generate (rel 1.0) (fn [p] (rgb r r r))))`. Ob ein Salz von der Lage abhängt, sieht der Prüfer daran, ob es den Parameter liest; mehr kann er nicht sehen.

**P15 Die Formen von `random`.** `kern.md` 4.6 und E8 schreiben `(random salz)`; der Korpus ruft auch `random2` und `random3` (26-schwarm, SZ-03, 02, 20a, 20b). Das Salz ist frei: keins, eins oder mehrere, wie bei `(new-id salz…)` (E8). `random2` und `random3` geben `Vec2` und `Vec3`, jede Komponente wie `random` mit ihrer Nummer (0, 1, 2) als letztem Salz. Grund: So schreibt der Korpus, und die Nummer als Salz hält die Komponenten verschieden, ohne eine eigene Rechnung.

**P16 Der Name `hash-float`.** `kern.md` 4.6 Nr. 2: „der Name für eine Zahl zwischen 0 und 1 daraus gehört NM und soll sich von `random` deutlich unterscheiden (`31` hat beides verwechselt)“. Bibliothek Teil 1 (NM) hat ihn nicht vergeben und `random` und `hash` zu Teil 2 gelegt; mit `kern.md` 4.6 kommt er hierher. `hash-float` sagt, woher die Zahl kommt, und teilt mit `random` keinen Wortteil.

**P17 Die Rechnung beim Zeichnen.** Damit J3 auf das Bit gilt, rechnet das Zeichnen jeden Schritt in `Float` nach [[NUM-02]] und [[NUM-11]], in dieser Folge. Ein Probepunkt liegt bei ((Spalte + (a + 0.5)/4) / Breite, (Zeile + (b + 0.5)/4) / Höhe) mit a und b von 0 bis 3; für Längen kommt `x` mal Breite durch Höhe dazu (N25). Ein Strich: t = ((q − a)·(b − a)) / |b − a|², auf 0 bis 1 begrenzt, das Quadrat des Abstands |q − (a + t·(b − a))|², verglichen mit dem Quadrat der halben Breite, damit keine Wurzel nötig ist. Ein Dreieck: die drei Kantenfunktionen (b − a) × (q − a) mit der Regel „oben links“ (P5). Gemischt wird je Probepunkt; der Mittelwert ist die Summe der 16 Werte, Zeile für Zeile, mal 1/16. Ein Ziel aus `Color` nimmt den Mittelwert danach in 16 Bit ([[RASTER-50]]), am Ende des `draw`; ein Probepunkt beginnt mit diesem gespeicherten Wert. Auf der GPU gilt [[AN-03]] (F3).

## Fragen an die Werkzeuge

**T1 Die Nummern der Fragen.** `model/spec.py` liest Fragen nur als `NR-` mit zwei Ziffern (`SHAPES`, Zeile 93). Vergeben sind NR-11 und NR-14 bis NR-99: NR-98 gehört dem Selbsttest, NR-69 und NR-99 nimmt PR 260, NR-68 PR 261. Nie vergeben waren NR-01 bis NR-10, NR-12 und NR-13; das sind die einzigen freien. Dieses Paket braucht keine Frage; der Bau nimmt eine nur, wenn er eine Lücke findet. Empfehlung: ein eigener kleiner Pull Request der Art `tool` vor dem nächsten Paket, das eine Frage braucht, der Fragen mit zwei oder drei Ziffern erlaubt (nach NR-99 kommt NR-100) und dazu einen Fehler in `model/selftest.py` bekommt (`AGENTS.md` Regel 18). Die zwölf freien kleinen Nummern zu nehmen, ginge ohne Werkzeug, aber sie stünden vor den ältesten Fragen und sähen aus wie deren Vorgänger.

**T2 Wie die Beispiele zeigen, was gezeichnet ist.** Ein Raster aus `Color` schreibt das Modell so, wie [[RASTER-12]] ein Raster aus Zahlen schreibt, mit jeder Farbe als vier Zahlen in Klammern; eine Kurve als Folge ihrer Eckpunkte; ein `Id` gar nicht, weil es undurchsichtig ist: Beispiele vergleichen Ids mit `=`. Die genaue Schreibweise legt der Bau fest und nennt sie in „For Johannes“.

**T3 Größe der Beispiele.** Zeichnen rechnet je Texel 16 Punkte gegen jedes Stück jeder Kurve. Das Modell rechnet das nur auf kleinen Rastern schnell genug; die Beispiele nennen ihre Größe mit `size=` ([[ADR-0062]]) und bleiben klein, höchstens 16 × 16. Für SZ-16 an der Wand gibt es keinen Lauf in voller Größe: J3 misst der Treiber, sobald `output` und die Geräte kommen, mit einer kleinen Bezugsgröße.

## Folgerungen zum Bestätigen

- **Z1** 15-strich-leben schreibt `Curve` ohne Typ des Eckpunkts (Zeilen 17 und 99). Nach E12 („Der Typ nennt den Eckpunkt“) ist das `E-ZEICHNEN-01`; der Bau schreibt `(Curve Vec2)`, und `(curve)` in Zeile 64 wird `(curve (list Vec2))`.
- **Z2** 31-daten rechnet in `grow` mit `(random seed)`. Nach `kern.md` 4.6 Nr. 2 hängt `random` am Tick: Der Baum sähe in jedem Tick anders aus. `kern.md` 10.4 nennt das schon („`31` (`grow` rechnet mit einem Wert nur aus dem Seed statt mit `random`, das nach E8 am Tick hängt)“). Der Bau schreibt in `korpus/neu/31-daten.fuga` Zeile 23 `(hash-float seed)` und `(hash-float (+ seed 1))`. Mit Seed 42 sind das in jedem Tick 0.28497612 und 0.74055445.
- **Z3** SZ-16 Zeile 59: `(* (control wobble) (noise2 (+ (* p 0.01) t)))`. Unter K1 A ist `p` eine Lage von 0 bis 1 und `(* p 0.01)` fast fest: Der Strich zittert als Ganzes. Und `wobble` bis 0.8 schiebt um bis zu 0,8 Bildhöhen. Der Bau schlägt vor: `(* 0.01 (control wobble) (noise2 (+ (* p 8.0) t)))`. Das ist Text eines Szenarios und kommt einzeln in „For Johannes“.
- **Z4** Die Beispiele von `SRC-05` und `SRC-06` (PR 260) schreiben `(curve)` als Platzhalter, weil die Kurve dem Paket Zeichnen gehört. Der Bau schreibt `(curve (list PenSample))`, die leere Kurve. Ihre Breite `:width 2.0` zeichnet dort niemand; sie bleibt.
- **Z5** F17 im Fehlerkorpus bleibt `E-GPU-03` ([[GPU-39]]); unter K5 A sagt seine Meldung „im Delegate“ statt „im GPU-Delegate“.
- **Z6** Unter K6 A ist SZ-16 Zeile 46 kein Fehler; unter B schreibt der Bau SZ-16 um, sobald ein Operator Kurven ohne Delegate sammeln kann, und bis dahin hält SZ-16 dort.
- **Z7** Das Drehbuch für J1 von SZ-16 kann die Kurven jetzt schreiben, etwa `(curve [(PenSample :pos (vec2 0.2 0.5) :pressure 1.0 :tilt (vec2 0.0 0.0)) …])`, und Breiten nach K1, unter A etwa 0.004. Das Drehbuch von PR 260 schreibt `:width 2.0`; unter K1 A deckt dieser Strich die ganze Wand, sobald J2 ihn zeichnet, und der Bau schreibt 0.004.
- **Z8** Mit F7 ändert `(every-when true p)` die Aufrufstelle nicht: Die Hülle ist keine Bindung. [[ZS-20]] nimmt `random` und `new-id` trotzdem weiter aus; ob das Gesetz sie aufnimmt, ist eine eigene Entscheidung über [[ADR-0049]] und nicht Teil dieses Pakets.
- **Z9** Der Satz aus E12 über lavapipe und Golden Images gilt nicht mehr (F3); [[ADR-0058]] Karte F6 nannte ihn als Grund, `draw` zu verschieben.
- **Z10** Von `kern.md` 4.6 und 6.4 zählen danach alle sechs Sätze: 4.6 Nr. 1 und 2 und 6.4 Nr. 2 über die neuen Regeln, 6.4 Nr. 1 über [[GPU-39]], N1 und die Regel von PR 247, 6.4 Nr. 3 und 4 über PR 221 und, für die Längen, N25.

## Neuer Wortlaut

Unter den empfohlenen Antworten. Wo eine Karte anders ausgeht, steht dabei, was sich ändert.

**Geometrie** (Kapitel 68-draw, Präfix `DRAW`)

- N1: „Geometrie ist ein unveränderlicher Wert wechselnder Größe; ihr Typ nennt den Eckpunkt: `(Curve S)` für eine Kurve, `(Mesh V)` für ein Mesh.“
- N2: „Der Eckpunkt einer Geometrie ist `Vec2` oder ein Record mit dem Feld `pos` vom Typ `Vec2`.“
- N3: „`Curve` oder `Mesh` ohne den Typ des Eckpunkts oder mit einem anderen Eckpunkt ist `E-ZEICHNEN-01`.“
- N4: „`(curve xs)` ist die Kurve durch die Eckpunkte der Liste `xs` in ihrer Reihenfolge; zwischen zwei Eckpunkten läuft sie gerade.“
- N5: „`(mesh xs)` ist das Mesh, in dem je drei aufeinanderfolgende Eckpunkte der Liste `xs` ein Dreieck sind; ein oder zwei übrige zeichnen nichts und geben eine Warnung zur Laufzeit.“
- N6 (K6): „Eine Geometrie weiterzugeben, in eine Bindung, ein Feld, eine Sammlung oder als Ergebnis, ist kein Lesen; lesen heißt, aus ihr etwas zu rechnen.“ Unter K6 B entfällt N6.

**`draw`** (68-draw)

- N7: „`draw` ist ein eingebauter Operator: `(draw g …)` zeichnet das Mesh `g` in ein Raster und ergibt dieses Raster.“
- N8: „Das Ziel von `draw` ist ein neues Raster der Größe `:size` oder, mit `:into z`, ein neues Raster mit dem Inhalt von `z`; ohne beide ist die Größe `(rel 1.0)`.“
- N9: „`:size` und `:into` an einem Aufruf sind `E-ZEICHNEN-02`.“
- N10: „Ein neues Ziel ist leer: jede Zahl 0, jedes `Bool` false, jede `Color` (0, 0, 0, 0), jedes Enum sein erster Fall; hat der einen Payload, ist es `E-ZEICHNEN-03`.“
- N11: „Mit `:instances xs` zeichnet `draw` die Geometrie einmal je Instanz: je Element einer Liste oder `Seq`, je belegtem Platz eines Pools, je Texel eines Rasters; ohne `:instances` einmal.“
- N12: „Die Instanzen kommen in der Reihenfolge ihrer Sammlung, ein Pool nach Plätzen, ein Raster Zeile für Zeile; mit `:order (fn [i] k)` nach `k` aufsteigend, Gleiche in der Reihenfolge der Sammlung.“
- N13: „Über die Texel eines Rasters ist `i` der Wert des Texels; ohne `:instances` ist `i` `(nothing)`.“
- N14: „Ein Slot ist ein Delegate mit Ebene: je Instanz auf der CPU, je Instanz auf der GPU, je Eckpunkt oder je Pixel; welche, sagt die Signatur des Operators.“
- N15: „Ein Slot je Instanz auf der GPU, je Eckpunkt oder je Pixel ist ein GPU-Slot im Sinn von [[GPU-05]]; ein Slot je Instanz auf der CPU ist kein GPU-Körper.“
- N16: „`draw` hat die Slots `:vertex (fn [v i] …)` je Eckpunkt und `:fragment (fn [f i] …)` je Pixel.“
- N17: „`:vertex` gibt den Eckpunkt mit seiner Lage im Ziel; ohne `:vertex` bleibt er, wie er ist.“
- N18: „`:fragment` rechnet einmal je Texel an dessen Mitte; in `f` sind die Felder des Eckpunkts aus `Float`, Vektoren und `Color` linear über das Dreieck gemischt, die übrigen vom ersten Eckpunkt des Dreiecks.“
- N19: „Gibt `:fragment` eine `Color`, ist das Ziel ein Raster aus `Color`; gibt es einen Record, ein Record aus Rastern; ohne `:fragment` ist der Wert `f.color`.“
- N20 (K2): „Ein Texel hat 16 Probepunkte, in vier Reihen zu vier, jeder in der Mitte seines Sechzehntels.“ Unter K2 B: „Ein Texel hat einen Probepunkt, seine Mitte.“
- N21: „Ein Dreieck deckt die Probepunkte in seinem Inneren und auf seinen oberen und linken Kanten.“
- N22: „Jeder Probepunkt beginnt mit dem Wert des Ziels, jede Form, die ihn deckt, mischt ihren Wert hinein, in der Reihenfolge der Instanzen und in einer Instanz der Dreiecke, und das Texel bekommt den Mittelwert seiner Probepunkte.“
- N23: „Mischen ist `:over` (Vorgabe): z ← s + z·(1 − s.a); `:add`: z ← z + s; `:max`: je Kanal das Größere; `:replace`: z ← s; bei einem Feld aus `Float` oder einem Vektor ist `:over` wie `:replace`.“
- N24: „Ein Feld aus `Int`, `Bool` oder einem Enum hat einen einzigen Probepunkt, die Mitte des Texels, und geht nur mit `:replace`; mit einer anderen Art zu mischen ist es `E-ZEICHNEN-03`.“
- N25 (K1): „Breiten, Radien und andere Längen beim Zeichnen messen in der Höhe des Ziels; ein Abstand rechnet `x` dazu mal Breite durch Höhe.“ Unter K1 B: „… messen in Texeln des Ziels“; unter C ändert sich [[RASTER-12]], und N25 lautet „Beim Zeichnen geht `x` von 0 bis Breite durch Höhe des Ziels, und Längen messen in der Höhe.“
- N26: „`draw` steht nur auf oberster Ebene; in einem GPU-Körper ist es `E-ZEICHNEN-04`.“

**`draw-strokes`** (68-draw)

- N27: „Ein Strich ist die Menge der Punkte, deren Abstand von seiner Kurve höchstens die halbe Breite ist; er deckt einen Probepunkt, der in ihr liegt.“
- N28: „`draw-strokes` zeichnet je Element einer Sammlung einen Strich entlang seiner Kurve, mit `:size`, `:into`, `:blend` und `:order` wie `draw`.“
- N29 (K4): „Ein Zeichen-Operator der Bibliothek liest von einem Element die Felder, die seine Signatur nennt, und ein Slot gleichen Namens ersetzt das Feld.“ Unter K4 B und C entfällt N29, und N30 nennt ein Interface oder Pflicht-Slots.
- N30: „`draw-strokes` liest `curve`, eine Kurve, `width`, eine `Float`, `color`, eine `Color`, und, wenn es das gibt, `id`; fehlt eines der drei ersten und sein Slot, ist es `E-ZEICHNEN-05` am Aufruf.“
- N31 (K3): „Elemente mit gleichem `id` sind ein Strich: Jeder Probepunkt, den eines ihrer Stücke deckt, mischt einmal, mit der Farbe des letzten Stücks, das ihn deckt, an der Stelle des ersten Stücks in der Reihenfolge.“ Unter K3 A entfällt N31, und `id` aus N30; unter C ebenso, und SZ-16 wird umgeschrieben.
- N32 (K5): „`:width (fn [s] …)`, `:color (fn [s] …)` und `:grow (fn [s] …)` rechnen je Instanz auf der CPU, `:offset (fn [s p u] …)` je Eckpunkt und `:fragment (fn [f s] …)` je Pixel.“ Unter K5 B: „… rechnen je Instanz auf der GPU …“.
- N33: „`:grow` gibt den Anteil `g` der Länge, den der Strich von seinem Anfang an zeigt, mit einem Endpunkt dazwischen; `g` unter 0 zählt als 0, über 1 als 1, und ohne `:grow` ist `g` 1.“
- N34: „`:offset` gibt `d`, und jeder Eckpunkt rückt um `d` entlang der Normalen der Kurve an ihm; `p` ist seine Lage, `u` sein Anteil an der Länge, und ohne `:offset` ist `d` 0.“
- N35: „Die Normale an einem Eckpunkt ist (r.y, −r.x) mit Länge 1 für die Richtung `r` vom vorigen zum nächsten Eckpunkt, an den Enden die des ersten oder letzten Stücks, beide im Raum der Höhe; `:grow` schneidet, bevor `:offset` schiebt.“
- N36: „In `:fragment` trägt `f` die Farbe des Strichs als `.color` und als `.u` den Anteil seiner Länge am nächsten Punkt der Mittellinie.“

**`over`** (68-draw)

- N37: „`(over unten oben)` legt `oben` über `unten`, je Kanal oben + unten·(1 − oben.a); über Rastern Texel für Texel.“

**`Id`** (Kapitel 75-identity, Präfix `ID`)

- N38: „`Id` ist ein Typ der CPU: Ids vergleichen mit `=`, ein `Id` ist ein Schlüssel, und sonst gibt es mit ihm nichts zu rechnen.“
- N39: „`(event-id e)` gibt dem Event `e` ein `Id` aus Sitzung (dem Lauf), Absender und dem Zähler der Events dieses Absenders: Zwei Events eines Absenders haben verschiedene, und wer dasselbe Event liest, bekommt dasselbe.“
- N40: „`(new-id salz…)` gibt ein `Id` aus Sitzung, Island, Aufrufstelle samt Element-Schlüssel, Tick und Salz; zwei sind nur gleich, wenn all das gleich ist.“
- N41: „`(id-of teil…)` gibt ein `Id` nur aus den Argumenten: gleiche Argumente, gleiches `Id`.“
- N42: „Ids aus `event-id`, `new-id` und `id-of` sind untereinander nie gleich.“
- N43: „`new-id` ohne Salz in einem Delegate gibt `W-HINWEIS-16`.“
- N44: „In einem Pool ist die Identität eines Elements sein Platz und seine Generation.“

**Zufall** (75-identity, Präfix `RAND`)

- N45: „`(random salz…)` gibt eine `Float` von 0 bis unter 1 aus dem Seed der Island, der Aufrufstelle, dem Tick und dem Salz, ohne Sitzung; das Salz kann fehlen; `random2` und `random3` geben einen `Vec2` und einen `Vec3`, jede Komponente wie `random` mit ihrer Nummer als letztem Salz.“
- N46: „Die Aufrufstelle ist der Weg zum Aufruf: Modul, Island oder Definition, von außen nach innen die Namen der `let`-Bindungen und die Zweige, und die Nummer des Aufrufs unter denen derselben Art unter dem innersten Namen oder Zweig; in einem Operator steht die Aufrufstelle des Operators davor.“
- N47: „Der Seed jeder Island ist 0; der Tick ist die Nummer ihres Ticks seit ihrem Start im Lauf, ab 0.“
- N47a: „`random` ist `hash-float` über den Seed, den `hash` des Wegs der Aufrufstelle als Text, die unteren und oberen 32 Bit der Nummer des Ticks und das Salz, in dieser Folge.“
- N48: „`(hash x…)` gibt ein `Int` nur aus den Argumenten, `(hash-float x…)` daraus eine `Float` von 0 bis unter 1; Argumente sind Zahlen, `Bool`, `String`, `Keyword`, Vektoren, `Color`, Enums ohne Payload, `ShowTime` und `Duration`.“
- N49: „`hash` mischt die Argumente als Wörter zu 32 Bit nacheinander ein, h ← pcg(h xor w) von h = 0 an, nach P12.“
- N50: „`random` und `new-id` lesen Tick und Kontext; `hash`, `hash-float`, `id-of` und `event-id` sind umgebungsfrei; `random`, `random2`, `random3`, `hash` und `hash-float` gehen auch in einem GPU-Körper.“
- N51: „Liest kein Salz eines `random` im Delegate von `generate` oder in `:fragment` den ersten Parameter des Delegates, ist es `E-ZUFALL-01`.“

## Beispiele zu den Sätzen

Alle von Hand aus den Sätzen gerechnet, unter den empfohlenen Antworten. Lagen und Breiten nach K1 A, Deckung nach K2 A.

| Satz | Programm | Ergebnis |
| --- | --- | --- |
| N1, N4 | `(let [k (curve [(vec2 0.0 0.0) (vec2 1.0 1.0)])] 1)` | 1; `k` ist eine `(Curve Vec2)` |
| N2, N3 | `(defrecord S (pos Vec2) (druck Float)) (let [k (curve [(S :pos (vec2 0.0 0.0) :druck 1.0)])] 1)` | 1 |
| N3 | `(defrecord Spur (curve Curve))` | `E-ZEICHNEN-01` (Z1) |
| N3 | `(curve [1.0 2.0])` | `E-ZEICHNEN-01`: `Float` ist kein Eckpunkt |
| N5 | `(draw (mesh [(vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 0.0 1.0) (vec2 1.0 1.0)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))` bei 2 × 2 | ein Dreieck; der vierte Punkt zeichnet nichts und gibt eine Warnung zur Laufzeit; Werte wie im nächsten Beispiel |
| N7, N10, N19, N21, N22 | `(draw (mesh [(vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 0.0 1.0)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))` bei 2 × 2 | Deckung oben 1.0, 0.375; unten 0.375, 0.0; Farbe = Deckung mal (1, 1, 1, 1). In Texel (1, 0) liegen 6 der 16 Punkte im Dreieck und 4 genau auf der Diagonalen, einer rechten Kante: Sie zählen nicht (N21) |
| N21, N22 | dazu das Dreieck `(vec2 1.0 0.0) (vec2 1.0 1.0) (vec2 0.0 1.0)` im selben Mesh | oben 1.0, 1.0; unten 1.0, 1.0: Die 4 Punkte auf der Diagonalen gehören dem zweiten Dreieck, keiner zählt doppelt |
| N6 (K6) | `(fold (list (Curve Vec2)) [(curve [(vec2 0.0 0.0)])] (fn [acc k] (append acc [k])))` | eine Liste mit einer Kurve, kein Befund |
| N6 | `(filter ks (fn [k] (> (length-of k) 1.0)))` mit `ks` einer Liste von Kurven | `E-GPU-03` ([[GPU-39]]) |
| N8, N9 | `(draw m :size (rel 1.0) :into bild)` | `E-ZEICHNEN-02` |
| N11 | `(draw m :instances [(vec2 0.0 0.0) (vec2 0.5 0.0)] :vertex (fn [v i] (+ v i)) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))` mit `m` dem ersten Dreieck oben, bei 2 × 2 | zwei Dreiecke, das zweite um ein halbes Bild nach rechts: Deckung oben 1.0, 1.0; unten 0.375, 0.375 |
| N12 | dieselben Instanzen mit `:blend :replace` und `:fragment (fn [f i] (rgb i.x 0.0 0.0))` | Texel (1, 0): Rot 0.5, weil das zweite Dreieck zuletzt alle 16 Punkte ersetzt; mit `:order (fn [i] (- i.x))` zuerst das zweite, dann ersetzt das erste 6 Punkte: Rot 0.3125. Deckkraft beide Male 1.0 |
| N13 | `(draw m :fragment (fn [f i] (rgb 1.0 1.0 1.0)))` ohne `:instances` | einmal gezeichnet, `i` ist `(nothing)` |
| N15, N26 | `(generate (rel 1.0) (fn [p] (draw m)))` | `E-ZEICHNEN-04` |
| N16, N17 | ohne `:vertex` | wie mit `:vertex (fn [v i] v)` |
| N18 | Eckpunkte mit Feld `hell` 0.0, 1.0, 0.0 und `:fragment (fn [f i] (rgb f.hell f.hell f.hell))` | in Texel (0, 0) ist `f.hell` 0.25 (Mitte (0.25, 0.25), linear gemischt) |
| N19 | `(defrecord Lage (farbe Color) (nr Int))` und `(draw m :blend :replace :fragment (fn [f i] (Lage :farbe (rgb 1.0 1.0 1.0) :nr 7)))` bei 2 × 2 | ein Record aus zwei Rastern: `farbe` mit Deckkraft oben 1.0, 0.375, unten 0.375, 0.0; `nr` 7 in Texel (0, 0), dessen Mitte das Dreieck deckt, sonst 0 |
| N20 (K2) | der Strich von F2 auf 4 × 4 | die Tabelle in F2 |
| N23 | ein weißes Dreieck mit Deckkraft 0.5 zweimal mit `:over` über demselben Texel | a = 0.5, dann 0.5 + 0.5·0.5 = 0.75 |
| N23 | dasselbe mit `:max` | 0.5 |
| N24 | `:fragment` gibt einen Record mit Feld `nr` (`Int`) und `:blend :over` | `E-ZEICHNEN-03` |
| N24 | dasselbe mit `:blend :replace` | `nr` in jedem Texel, dessen Mitte das Dreieck deckt |
| N25 (K1) | der Strich von F1 | die Liste in F1 |
| N27, N28, N30 | `(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color)) (draw-strokes [(Spur :curve (curve [(vec2 0.0625 0.375) (vec2 0.9375 0.375)]) :width 0.5 :color (rgb 1.0 1.0 1.0))])` bei 8 × 2 | die Deckung aus F2 mal (1, 1, 1, 1) |
| N30 | dasselbe ohne Feld `width` | `E-ZEICHNEN-05` in der Zeile des Aufrufs |
| N30 | ohne Feld `width`, mit `:width (fn [s] 0.5)` | wie das erste |
| N31 (K3) | das Beispiel von F4 | die Zeile B |
| N32 (K5) | die Beispiele von F6 | die Spalte A |
| N33 | `:grow (fn [s] 0.5)` am Strich oben | gezeichnet von (0.0625, 0.375) bis (0.5, 0.375) mit rundem Ende: obere Zeile 0.6875, 0.75, 0.75, 0.75, 0.3125, 0, 0, 0; untere 0.1875, 0.25, 0.25, 0.25, 0.0625, 0, 0, 0 |
| N33 | `:grow (fn [s] 2.0)` | wie ohne `:grow` |
| N34, N35 | `:offset (fn [s p u] 0.125)` am Strich oben | der Strich rückt nach oben auf y = 0.25, in die Mitte der oberen Zeile: oben 0.875, sechsmal 1.0, 0.875; unten achtmal 0 |
| N36 | `:fragment (fn [f s] (rgb f.u f.u f.u))` am Strich von F2 bei 8 × 2 | `f.u` ist in den Spalten 0 bis 7 0, 1/7, 2/7, …, 1 (als `Float`); jedes Texel ist seine Deckung mal (u, u, u, 1) |
| N37 | `(over (rgb 0.0 0.0 1.0) (rgba 1.0 0.0 0.0 0.5))` | (0.5, 0.0, 0.5, 1.0) ([[RASTER-53]]: `rgba` multipliziert selbst) |
| N38 | `(let [a (id-of 1)] (= a a))` | `true` |
| N39 | eine Island sendet in einem Tick zwei Events, eine andere liest beide: `(= (event-id (first es)) (event-id (last es)))` | `false` |
| N39 | zwei Islands lesen dasselbe Event und senden sein `event-id` an eine dritte | gleich |
| N40 | `(= (new-id 1) (new-id 1))` | `false` (zwei Aufrufstellen) |
| N40 | `(for-each [x [5 5] :key x] (new-id))` | zwei verschiedene ([[EACH-29]]) |
| N41 | `(= (id-of 1 2) (id-of 1 2))` | `true` |
| N41 | `(= (id-of 1 2) (id-of 2 1))` | `false` |
| N42 | `(= (id-of 1) (new-id 1))` | `false` |
| N43 | `(filter xs (fn [x] (= (new-id) (new-id))))` | zweimal `W-HINWEIS-16` |
| N45 | `(let [r (random)] (and (>= r 0.0) (< r 1.0)))` | `true` in jedem Tick |
| N45, N47, N47a | `(let [r (random 7) q (prev r -1.0)] r)` in `main` | Tick 0, 1, 2: 0.5983622, 0.37461865, 0.3525694; `q` ist -1.0, dann 0.5983622, dann 0.37461865 |
| N45 | `(let [v (random3 1)] v)` in Tick 0 | (0.39249206, 0.6709592, 0.988409) |
| N46 | die Beispiele von F7 | wie dort |
| N47 | `(let [r (random)] r)` in `main`, zweimal gestartet | beide Male im Tick 0 0.57333326 |
| N48, N49 | `(hash 7)`, `(hash 7 1)`, `(hash 1 7)` | 2120684060, -1485113121, 2029204165 |
| N48 | `(hash-float 7)`, `(hash-float 42)` | 0.49376023, 0.28497612 |
| N49 | `(= (hash 0.0) (hash -0.0))` | `true` (129708002) |
| N49 | `(= (hash true) (hash 1))` | `true` |
| N50 | `(defop f [(x Int)] -> Int :pure (hash x))` | kein Befund |
| N50 | `(defop f [] -> Float :pure (random))` | ein Befund wie bei jedem Lesen in `:pure`, sofern [[PURE-49]] so entschieden wird; heute hält das Modell an `random` |
| N50 | `(generate (rel 1.0) (fn [p] (hash-float p.px.x)))` bei 2 × 1 | 0.030199945 und 0.6591631 (`p.px.x` ist 0 und 1, [[RASTER-10]]) |
| N51 | `(generate (rel 1.0) (fn [p] (random 1)))` bei 2 × 1 | `E-ZUFALL-01` |
| N51 | `(generate (rel 1.0) (fn [p] (random p.px.x)))` und `(let [r (random 1)] (generate (rel 1.0) (fn [p] r)))` | kein Befund; zwei verschiedene Zahlen, und zweimal dieselbe |

## Was der Bau an entschiedenen Regeln ändert

- Beispiele entschiedener Regeln, die heute an `random`, `new-id`, `id-of`, `over` oder `draw-strokes` halten und danach rechnen oder einen Fehler geben: [[EACH-21]], [[EACH-29]], [[EACH-31]], [[EFFECT-06]], [[FN-20]], [[FN-23]], [[FN-25]], [[GPU-28]], [[IFACE-01]], [[ZS-20]], [[ZS-22]], [[ZS-23]], [[ZS-24]], dazu das vorgeschlagene [[ZS-21]]. Ihr Wortlaut bleibt. Wo ein Beispiel ein `Id` zeigen müsste, vergleicht es mit `=` (T2). Das macht den Bau zur Klasse C.
- [[GPU-28]]: Unter K5 A fällt sein Beispiel (`:color` an `draw-strokes`) unter [[GPU-39]]; es bekommt eines an `:fragment` (F6).
- [[GPU-39]]: Beispiel und `implementation` hielten an `length-of`, das außerhalb des Pakets bleibt; der Bau gibt [[GPU-39]] ein Beispiel, das ohne Bibliothek scheitert.
- [[GPU-24]], [[GPU-05]], [[PURE-11]], [[GPU-68]]: bekommen Beispiele mit `draw`; ihr Wortlaut bleibt.
- [[RASTER-12]], [[RASTER-13]], [[RASTER-53]]: je ein Beispiel mit `draw`; [[RASTER-13]] sagt „Das gilt auch für `draw`, wenn es später kommt (Karte 6)“, und das Beispiel zeigt es. Unter K1 B änderte sich [[RASTER-12]] selbst.
- [[PURE-49]] (vorgeschlagen): Seine Beispiele mit `random` und `new-id` halten nicht mehr; sein Wortlaut bleibt.
- `kern.md` 9.2: Unter K5 A gehört der Fall F17 zur Zeile „Geometrie im Delegate lesen“; der Text von `kern.md` bleibt, der Bau sagt es bei [[GPU-28]] und [[GPU-39]].
- `SRC-05`, `SRC-06` (PR 260): `(curve)` wird `(curve (list PenSample))` (Z4).
- SZ-16: Zeile 59 nach Z3; die Seite [[SZ-16]] nennt die Halte nach dem Bau. 15-strich-leben (Z1) und 31-daten (Z2) im Ordner `korpus/neu/`.

Jede dieser Änderungen nennt der Bau einzeln in „For Johannes“.

## Neue Codes

| Code | Wann | Satz |
| --- | --- | --- |
| `E-ZEICHNEN-01` | Geometrie ohne oder mit falschem Eckpunkt | N3 |
| `E-ZEICHNEN-02` | `:size` und `:into` an einem Aufruf | N9 |
| `E-ZEICHNEN-03` | ein Feld aus `Int`, `Bool` oder Enum nicht mit `:replace`, oder ein Enum, dessen erster Fall einen Payload hat, in einem neuen Ziel | N24, N10 |
| `E-ZEICHNEN-04` | `draw` in einem GPU-Körper | N26 |
| `E-ZEICHNEN-05` | ein Feld, das ein Zeichen-Operator liest, fehlt, und kein Slot ersetzt es | N30 |
| `E-ZUFALL-01` | `random` im Pixel-Delegate ohne Salz, das die Lage liest | N51 |
| `W-HINWEIS-16` | `new-id` ohne Salz in einem Delegate (E8) | N43 |

## Nicht in diesem Paket

| Was | Wohin | Warum |
| --- | --- | --- |
| Zeichnen in 3D: `:depth`, `:camera`, Eckpunkte mit `Vec3`, `render` | ein Paket 3D, mit 25-szene3d und 17-rauch | SZ-16 braucht es nicht; Tiefe und Kamera sind eine eigene Rechnung |
| Gesetzter Text: `text`, `draw-text` | mit Text in Bibliothek Teil 2 oder einem eigenen Paket | braucht Schriften und ihre Bits |
| `draw-points`, `draw-lines`, `draw-circle`, `draw-circles`, `draw-polyline`, `draw-rings`, `draw-instances`, `draw-cards`, `triangle` | Zeichnen Teil 2 (Bibliothek über `draw`, E12) | SZ-16 braucht sie nicht; auf diesem Paket sind sie klein, und K1, K2, K4 gelten für sie |
| Treffertest | mit dem Szenario, das ihn braucht (Radieren durch Berühren) | F9 |
| `noise2`, `smoothstep`, `shift-hue`, `fade`, `paper-grain`, `length-of` | Bibliothek Teil 2 | Bits von Rauschen und transzendenten Funktionen ([[NR-77]]) |
| `pen-overlay`, `output`, `Venue`, `Pen` mit `OneEuro` und `FitCurve` | Geräte und Ausgänge | was ein Gerät liefert und ein Ausgang zeigt |
| Druck als Breite je Punkt | wenn ein Programm es braucht | P3 |
| Eine gerundete Kurve (`:smooth`) | mit `draw-polyline` in Zeichnen Teil 2 | P1 |
| Operatoren, die eine Kurve lesen oder verlängern (`points`, `length-of`, `extend`) | Bibliothek Teil 2 | unter K3 A und B braucht SZ-16 keinen |
| Ob [[ZS-20]] `random` aufnimmt | eine eigene Entscheidung | Z8 |
| `:seed` am Kopf einer Island | ein Paket, das ihn braucht | ändert [[ISLAND-12]]; Islands trennt schon die Aufrufstelle (P13) |
| `Hash` und `Ord` für Records, `Id` und `StrokeId` | Bibliothek Teil 2, mit [[IFACE-07]] | P12 |
| Mehrere `draw` in einem Pass, Geometrie aus einem nativen Operator auf der GPU | die Engine | E12 nennt beides; es ändert keinen Wert |
| `fill` und `(Texture Color)` | Geräte und Ausgänge oder Zeichnen Teil 2, wohin Bibliothek Teil 1 sie gab | SZ-16 braucht sie nicht |

## Überschneidungen mit offenen Pull Requests

- **Bibliothek Teil 1 (PR 261).** Bringt `Vec2`, `Color`, `StrokeId`, `ShowTime` und `rgb`, auf die dieses Paket baut, und gab `Curve` hierher. Es legte `random`, `hash`, `new-id` und `id-of` zu Teil 2; dieses Paket nimmt sie, weil der Plan `kern.md` 4.6 hierher gibt. Teil 2 bekommt sie nicht noch einmal.
- **Quellen und Drehbuch (PR 260).** Bringt `PenSample` und `PenStroke` mit `(curve (Curve PenSample))` und die Stücke des Stifts (K2 = B). Seine Beispiele mit `(curve)` ändert der Bau (Z4). NR-99 ist dort vergeben.
- **Inkrementelles Rechnen (PR 247).** Trägt das Hochladen nur bei Änderung (`kern.md` 6.4 Nr. 1, zweiter Teil).
- **Kern-Verweise (PR 221).** Zählt `kern.md` 6.4 Nr. 3 und 4 über [[RASTER-53]], [[RASTER-12]], [[RASTER-13]]; N25 trägt den Rest von Nr. 4.
- Der Bau nimmt `main` einmal, wenn alle vier gemergt sind, und prüft die Ids dann noch einmal.

## Belege

- Korpus: `grep` über `korpus/neu/` und `korpus/` nach `draw-`, `Curve`, `random`, `hash`, `new-id`, `id-of`, `event-id`: 8 `draw-strokes`, 7 `draw-points`, 3 `draw-lines`, 3 `draw-instances`, kein `(draw ` von Hand; `random` in 31, 26, 02, 20a, 20b und als `random3` in SZ-03; `hash` nur in 31; `new-id`, `id-of` und `event-id` nirgends; `:seed` nur als Angabe an `noise2` (24-delegates).
- Die Deckungen in F1, F2, F4 und den Beispielen und die Zahlen von `hash` und `random` hat ein kleines Skript nachgerechnet, das nur N20 bis N23, N27, P12 und P13 umsetzt; es liegt nicht im Repository.
- Ids geprüft am 18.12.2026 an `main` und den Zweigen der Pull Requests 221, 247, 260, 261: ADR-0092 und ADR-0093 frei (ADR-0078, 0085, 0088 bis 0091 in offenen Pull Requests, ADR-0082 und ADR-0087 in Issues #232 und #249 genannt); Kapitel 68 frei ([[ADR-0058]]: „es gibt kein Kapitel 68-draw“), 75 frei; Präfixe `DRAW`, `ID`, `RAND` frei; `E-ZEICHNEN-…`, `E-ZUFALL-01` und `W-HINWEIS-16` frei.
- Eine frische Durchsicht am 18.12.2026 fand 25 Einwände, 6 davon `must`; alle sind eingearbeitet, die Liste steht im Pull Request.

## Was danach passiert

Eine frische Durchsicht hält jeden Punkt gegen den entschiedenen Text, bevor die erste Karte kommt; was sie findet, kommt hier hinein. Dann warten die Karten, bis du sagst, dass du bereit bist, eine nach der anderen. Gebaut wird nach dem Reset am Sonntag und wenn die Pull Requests 261, 260, 247 und 221 auf `main` sind; der Bau nimmt `main` einmal, bekommt eine Durchsicht und wartet auf „merge PR <n>“.

## Nachtrag vom 19.12.2026, 12:20 UTC: Antwort auf K1, das Paket ist geteilt

**K1.** Auf die Karte K1 hast du am 19.12.2026 um 12:12:45 UTC in Worten geantwortet: „Breite des Pinsels sollte in Koordinationsystem des Raumes ... Der Strich ist ein 3D Tube gemessen werden“. Ich habe die Karte K1 darauf zurückgezogen und nachgefragt: „K1 genauer: Welchen Raum meinst du für Lage und Breite des Strichs?“, mit den Antworten „B: Nur draw in gleichen Einheiten“ (empfohlen), „B: Alle drei in gleichen Einheiten“ und „3D-Welt mit Kamera“. Du hast um 12:14:56 UTC „3D-Welt mit Kamera“ gewählt; auf der Karte stand dazu: „Striche sind Tuben im 3D-Raum und werden mit Abstand dünner. draw-strokes wartet aufs Paket 3D, SZ-16 kommt erst später zu J2/J3.“ Keine der Antworten A, B und C von F1 gilt damit, und N25 entfällt.

**Geteilt.** Auf die Karte „Teilen wir das Paket nach deiner Wahl 3D-Welt mit Kamera?“ hast du um 12:16:25 UTC „Teilen, Id/Zufall zuerst“ gewählt (empfohlen); auf der Karte stand: „Hier bleiben Curve, Id, random, hash, over und K6, gebaut ab Sonntag. draw, draw-strokes und die Kamera kommen in ein neues Paket „Zeichnen in 3D“.“ Die andere Antwort war „Alles in diesem Paket“.

**Was hier bleibt.**

- Die Kurve, mit drei Sätzen in neuem Wortlaut:
  - N1: „Eine Kurve ist ein unveränderlicher Wert wechselnder Größe; ihr Typ nennt den Eckpunkt: `(Curve S)`.“
  - N2: „Der Eckpunkt einer Kurve ist `Vec2`, `Vec3` oder ein Record mit dem Feld `pos` von einem dieser Typen.“ `Vec3` kommt dazu, damit das Paket „Zeichnen in 3D“ den Satz nicht ändern muss ([[LIB-30]] hat `Vec3`).
  - N3: „`Curve` ohne den Typ des Eckpunkts oder mit einem anderen Eckpunkt ist `E-ZEICHNEN-01`.“
  - Dazu N4 und N6 wie oben, P1, P3 ohne seinen Teil über `draw`, Z1, Z4 und Z6.
- `over`: N37 und P11.
- Id und Zufall: N38 bis N51 mit N47a, P12 bis P16, F7, Z2 und Z8. N51 lautet hier „Liest kein Salz eines `random` im Delegate von `generate` den ersten Parameter des Delegates, ist es `E-ZUFALL-01`.“; `:fragment` kommt mit `draw` im Paket „Zeichnen in 3D“ dazu.
- Die Codes `E-ZEICHNEN-01` (N3), `E-ZUFALL-01` (N51) und `W-HINWEIS-16` (N43); T1, und T2 für Kurven und Ids.
- Kapitel 68-draw nimmt die Kurve und `over` auf, 75-identity Id und Zufall; die Entscheidung dieses Pakets bleibt ADR-0092.
- Von den Karten bleibt nur K6 (F8), denn SZ-16 Zeile 46 gibt eine Kurve in einem `fn` weiter.

Hier stehen damit 21 Sätze: N1 bis N4, N6, N37, N38 bis N51 und N47a.

**Was in das Paket „Zeichnen in 3D“ geht.** `Mesh`, `draw` und `draw-strokes`; F2 mit K2, F3, F4 mit K3, F5 mit K4, F6 mit K5 und F9; N5 und N7 bis N36 außer N25; P2, P4 bis P10 und P17; T3; Z3, Z5, Z7 für die Breiten und Z9; die Codes `E-ZEICHNEN-02` bis `E-ZEICHNEN-05`. Dort stehen sie unter der Antwort auf K1: Lage und Breite in einer 3D-Welt, die eine Kamera abbildet. Was dieses Dokument zu ihnen sagt, ist Vorarbeit für jenes Paket und wird hier nicht entschieden.

**Was sich dadurch ändert.**

- Von `kern.md` 6.4 trägt dieses Paket nur Nr. 1, über N1, N6 und [[GPU-39]]; Nr. 2 (`draw`) kommt mit dem Paket „Zeichnen in 3D“ (Z10).
- Von „Was der Bau an entschiedenen Regeln ändert“ bleiben die Beispiele mit `random`, `new-id`, `id-of` und `over` ([[EACH-21]], [[EACH-29]], [[EACH-31]], [[EFFECT-06]], [[FN-20]], [[FN-23]], [[FN-25]], [[IFACE-01]], [[ZS-20]] bis [[ZS-24]]), [[GPU-39]], [[PURE-49]], die Kurve in `SRC-05` und `SRC-06` (Z4), 15-strich-leben (Z1) und 31-daten (Z2). [[GPU-28]], [[GPU-24]], [[GPU-05]], [[PURE-11]], [[GPU-68]], [[RASTER-12]], [[RASTER-13]], [[RASTER-53]] und SZ-16 Zeile 59 gehen mit `draw` und `draw-strokes`.
- SZ-16 kommt mit diesem Paket bis zu `draw-strokes`; J2 und J3 warten auf das Paket „Zeichnen in 3D“.

## Nachtrag vom 19.12.2026, 13:25 UTC: Die Form der Kurve kommt mit 3D

Am 19.12.2026 um 12:46:34 UTC hast du das Bild konkretisiert (Tablet-Punkte mit Farbe und Dicke, in den Raum projiziert und mit CurveFit zu einer Bezier-Kurve gefittet, auch für Farbe und Dicke; gespeichert wird nur die Kurve; Animationen sind ebenfalls gefittete Bezier-Kurven). Auf die Karte „Bringt PR 280 nur den Kurven-Wert, und Bezier kommt mit 3D?“ hast du um 13:18:57 UTC „A: Nur der Wert, Form mit 3D“ gewählt (empfohlen); auf der Karte stand: „PR 280 bringt (Curve S) und (curve xs) ohne Form zwischen den Punkten, SZ-16 kommt zu J1. Bezier, Fit, Farbe, Dicke und Animation kommen mit 3D.“ Die anderen Antworten waren „B: Bezier schon in PR 280“ und „C: Kurve ganz zu 3D“.

Für die Kurve gilt damit hier:

- N1 wie im Nachtrag von 12:20 UTC: „Eine Kurve ist ein unveränderlicher Wert wechselnder Größe; ihr Typ nennt den Eckpunkt: `(Curve S)`.“
- N3 verengt: „`Curve` ohne den Typ des Eckpunkts ist `E-ZEICHNEN-01`.“
- N4 ohne Form: „`(curve xs)` ist die Kurve aus den Eckpunkten der Liste `xs` in ihrer Reihenfolge.“
- N6 wie oben (Karte K6: „A: Weitergeben ist kein Lesen“, 12:31:00 UTC).
- Z1 und Z4 bleiben: `(Curve Vec2)` statt `Curve` in 15-strich-leben, `(curve (list PenSample))` in `SRC-05` und `SRC-06`.

N2 (welche Eckpunkte eine Kurve hat), P1 (wie sie zwischen den Punkten läuft) und P3 gehen in das Paket „Zeichnen in 3D“ (Issue #281), mit Bezier, Fit, Farbe und Dicke als Kanälen und Animation. Hier stehen damit 20 Sätze: N1, N3, N4, N6, N37, N38 bis N51 und N47a.
