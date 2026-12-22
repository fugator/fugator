# Zeichnen und Raster: Fragen zum Entscheiden

Paket Zeichnen und Raster, [Issue #336](https://github.com/fugator/fugator/issues/336). Stand vor der ersten Karte: 22.12.2026, geprüft an `main` bei c2fef68 und an den offenen Pull Requests 316 und 319. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Auf `main` warten elf offene Fragen zu `draw`, `draw-strokes` und Rastern, die keine Messung auf einer GPU brauchen. Dieses Paket legt sie dir gemeinsam vor, jede mit Beispielen und einer Empfehlung. An ihnen halten heute 20 Beispiele der Spezifikation und drei Dateien des Korpus an.
2. **Drei Karten**, weil ein Programm des Korpus unter den Antworten verschieden ausgeht ([[ADR-0079]] Satz 1):
   - **F1 Teil 4 ([[NR-01]])**: `korpus/neu/15-strich-leben.fuga` lässt `draw-strokes` in Zeile 117 einen Record aus Farbe und Nässe zeichnen. Unter der Empfehlung geht das wie bei `draw`, unter der anderen Antwort ist es ein Fehler.
   - **F6 ([[NR-06]])**: `korpus/projekt/lib/pinsel.fuga` zeichnet in einem `defop` eines Moduls ohne Island. Unter der Empfehlung zeichnet es in der Größe dessen, der es aufruft; unter der anderen Antwort ist die Datei ein Fehler in Zeile 13, und die ganze Show startet nicht.
   - **F7 ([[NR-79]])**: `korpus/projekt/tests/szenen.fuga` schreibt in Zeile 9 `:size [640 360]`. Unter der Empfehlung heißt es `:size (pixels 640 360)`; unter einer anderen Antwort geht es, wie es dasteht.
3. **Die übrigen acht ohne Karte.** Kein Programm eines Szenarios oder des Korpus schreibt, was ihre Antworten trennt. Willst du zu einer doch eine Karte, bekommt sie eine (Satz 5).
4. **Wo ich von der Frage abweiche:** Bei [[NR-80]] empfahl die Notiz einen Fehler; ich empfehle den ersten Fall des Enums, weil [[DRAW-24]] ein leeres Ziel schon so füllt. Bei [[NR-83]] empfahl die Notiz einen Fehler; ich empfehle, dass `sample` über einem Raster aus Records Feld für Feld filtert und einen Hinweis gibt, weil [[RASTER-08]] jede Rechnung über einem Raster aus Records Feld für Feld rechnet; die Notiz nennt diese Antwort eine Warnung. Bei [[NR-82]] lasse ich `:linear` weg: Es ist schon die Vorgabe, und `sample` kennt das Wort nicht. Bei den übrigen acht empfehle ich, was die Notiz der Frage empfiehlt.
5. **Konflikte**, im Abschnitt „Wurzeln und Konflikte“: F3 ([[DRAW-22]] gegen [[DRAW-37]], [[DRAW-38]] und [[DRAW-48]]), F6 (was „in ihr“ in [[RASTER-17]] heißt), F7 (Beispiele entschiedener Regeln mit `:size [640 360]`), F10 ([[RASTER-08]] gegen das Wort „Meldung“ in E9) und F11 (ein Startwert, der nach [[PREV-06]] „nur“ beim ersten Mal rechnet). F6 und F7 haben ihre Karte ohnehin, die übrigen keine. Eine Wurzel: F11 sagt, wann eine Zelle umrechnet, und F9 trägt daran.
6. Der Bau: die Entscheidung ADR-0104, 29 neue Regeln, vier neue Fehlercodes und ein Hinweis, die elf Fragen werden `answered`, und das Modell rechnet, wo es heute anhält.

## Die elf auf einen Blick

| | Frage | Beispiel | Empfehlung | Karte |
| --- | --- | --- | --- | --- |
| F1 | [[NR-01]] Was `draw` zeichnet, wenn `:fragment` etwas anderes gibt | `:fragment (fn [f i] 1.0)` | ein Raster dieses Typs; ein Feld, das kein Raster trägt, und `depth` mit `:depth true` sind Fehler; `draw-strokes` wie `draw` | **Teil 4** |
| F2 | [[NR-02]] Was `draw-strokes` in einem GPU-Körper gibt | `draw-strokes` im Delegate von `generate` | `E-ZEICHNEN-04`, wie `draw` | keine |
| F3 | [[NR-03]] Was `draw` zeichnet, wenn `:fragment` nicht zum Ziel aus `:into` passt | zweiter Durchgang ohne Tiefe auf ein Ziel mit Tiefe | die Felder des Werts mischen, die übrigen bleiben; ein fremdes Feld ist ein Fehler | keine |
| F4 | [[NR-04]] Ob `draw` in ein Raster mit drei Achsen zeichnet | `:size (vox 2 2 1)` | nein, `E-ZEICHNEN-09` | keine |
| F5 | [[NR-05]] Was eine andere Art zu mischen ist | `:blend :mix` | `E-ZEICHNEN-10` | keine |
| F6 | [[NR-06]] An welcher Island ein `defop` sein Ziel misst | `pinsel.fuga` | an der Island, die es aufruft | **ja** |
| F7 | [[NR-79]] Eine feste Größe in zwei Dimensionen | `:size [640 360]` in einem Test | `(pixels 640 360)`, wie `(vox …)` | **ja** |
| F8 | [[NR-80]] Was `:zero` bei einem Enum liest | `(texel ampeln (ivec3 -1 0 0) :edge :zero)` | den ersten Fall, wie [[DRAW-24]] | keine |
| F9 | [[NR-82]] Was `:resize` an einer Zelle annehmen kann | `(prev s start :resize :nearest)` | `:nearest` oder `:reset` | keine |
| F10 | [[NR-83]] `sample` mit Filter auf einem Typ mit eigener `Lerp`-Instanz | ein Farbton, der über 1 zurück auf 0 springt | Feld für Feld, mit Hinweis `W-HINWEIS-17` | keine |
| F11 | [[NR-84]] Wann sich die Größe eines Rasters in einer Zelle ändert | `(rel k)` mit einem `k`, das wechselt | nur mit der Bezugsgröße der Island | keine |

## Worum es geht

**Umfang.** Johannes hat es am 22.12.2026 um 11:20 UTC so gewollt: „Ja“ auf das Angebot des Koordinators, die offenen Fragen zu Zeichnen in 3D und zu Rastern vorzubereiten, soweit sie ohne Hardware gehen. Sechs Fragen kamen aus dem Bau von Zeichnen in 3D ([[ADR-0094]]: [[NR-01]] bis [[NR-06]]), fünf aus dem Paket Raster und GPU ([[ADR-0058]]: [[NR-79]], [[NR-80]], [[NR-82]] bis [[NR-84]]). Draußen bleiben [[NR-13]], [[NR-77]], [[NR-78]], [[NR-81]], [[NR-85]] und [[NR-100]]: Sie warten auf die Messungen der Spikes nach Neujahr. Keine der elf hier braucht eine Messung: Jede fragt, was ein Programm bedeutet, nicht, was eine GPU kann.

**Stand.** Jede Frage liegt als Notiz in `docs/spec/`, mit dem, was der Text sagt, ihren Antworten und den Programmen, an denen das Modell anhält. Dieses Dokument wiederholt davon nur, was die Entscheidung braucht, und nennt die Sätze, die Regeln werden sollen. Die Werte unten habe ich aus den Sätzen gerechnet und, wo es ging, am Modell nachgerechnet, an einem Nachbarprogramm, das nach entschiedenen Regeln dasselbe rechnet; welches, sagt der Abschnitt „Belege“. Code trägt noch keine Datei.

**So liest du es.** Zu jeder Frage: worum es geht, was der Text sagt, die Antworten mit ihren Ergebnissen, die Empfehlung mit ihrem Grund und die neuen Sätze, S1 bis S29. Entschiedenen Text zitiere ich wörtlich mit seiner Stelle. Die Bilder sind klein, 2 × 2 Texel, wie die Beispiele in [[77-draw]]; ein Raster aus `Color` steht dort als vier Zahlen je Texel, `(r g b a)`, vormultipliziert. Fast alle Zeichnungen nehmen dasselbe Dreieck:

```fuga
(mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
```

Es deckt die obere linke Hälfte des Bildes. Auf 2 × 2 Texeln deckt es das Texel oben links ganz, die beiden auf der Diagonale zu 6 von 16 Probepunkten (0.375) und das unten rechts nicht; weiß gezeichnet ist das `2x2[(1.0 1.0 1.0 1.0);(0.375 0.375 0.375 0.375)|(0.375 0.375 0.375 0.375);(0.0 0.0 0.0 0.0)]` ([[DRAW-21]], [[DRAW-40]]). Unten heißt es kurz `dreieck`, und die Zahlen für dieses Bild kurz `[1.0;0.375|0.375;0.0]`.

**Zusagen.** [[ZS-10]] (Noch einmal gleich) hält unter jeder Empfehlung: Keine macht einen Wert von etwas abhängig, das nicht im Argument des Ticks steht; unter F11 hängt eine Größe nur an der Bezugsgröße, und die gehört dazu. [[GPU-16]] („Eine Rechnung auf der GPU bedeutet dieselbe Rechnung auf der CPU, Texel für Texel und Element für Element.“) hält: Jeder neue Satz sagt, was je Texel herauskommt, und keiner hängt am Gerät. Die Gesetze [[ZS-20]] bis [[ZS-23]] ändern sich nicht: Jede neue Fehlermeldung hängt an einer Stelle im Text von `p`, an einem Aufruf von `draw` oder `draw-strokes`, an einem `prev` oder im Körper eines `defop`, nicht an der Hülle. [[ZS-24]] gilt nur für `Int`, `Float` und `Bool` und berührt kein Raster. [[ZS-26]] (Null-Swap) hält unter F11: Ein Swap, der nichts ändert, ändert keine Bezugsgröße und damit keine Größe in einer Zelle. Keine Empfehlung ändert den Text einer versiegelten Entscheidung. Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C.

## Einteilung: welche Punkte eine Karte bekommen

Eine Karte bekommt ein Punkt nur, wenn ein Programm eines Szenarios oder des Korpus unter den Antworten einen Fehler bekommt oder nicht, oder anders aussieht, klingt oder abläuft ([[ADR-0079]] Satz 1). Gesucht habe ich in allen 194 `.fuga`-Dateien unter `docs/brainstorming/` (Korpus, `korpus/neu/` mit den Szenarien, `projekt/`, Fehlerkorpus, Probe) nach `draw`, `draw-strokes`, `:fragment`, `:into`, `:blend`, `vox`, `:size`, `:edge`, `:resize`, `Lerp`, `sample`, `(rel` und `prev` über einem Raster; dazu hat das Modell die Dateien geprüft, die `draw-strokes` rufen oder eine Größe schreiben (Abschnitt „Belege“).

| Punkt | Art | Karte | warum |
| --- | --- | --- | --- |
| F1 [[NR-01]] Teil 1 bis 3 | kleine Fragen | keine | `:fragment` steht im Korpus nur in `15-strich-leben` (alt und neu), mit einem Record aus `Color` und `Float`; keine Zahl, kein Vektor, kein Feld, das kein Raster trägt, kein Feld `depth` (Satz 1) |
| F1 Teil 4 | kleine Frage | **ja** | `korpus/neu/15-strich-leben.fuga` Zeile 116 und 117 (und `korpus/15-strich-leben.fuga` Zeile 115 und 116, die heute ebenso anhält) bekommen unter Antwort B einen Fehler, unter A nicht (Satz 1) |
| F2 [[NR-02]] | kleine Frage | keine | alle neun Aufrufe von `draw-strokes` stehen auf oberster Ebene oder in einem `defop`, das dort gerufen wird, keiner in einem GPU-Körper (Satz 1) |
| F3 [[NR-03]] | Konflikt | keine | kein Programm schreibt `:into` (Satz 1 und 4) |
| F4 [[NR-04]] | kleine Frage | keine | `vox` steht nur in `17-rauch`, an `generate` und `fill`, nie an `draw` (Satz 1) |
| F5 [[NR-05]] | kleine Frage | keine | `:blend` steht nur an `Surface` (`EdgeBlend`), nie an `draw` (Satz 1) |
| F6 [[NR-06]] | Konflikt | **ja** | `korpus/projekt/lib/pinsel.fuga` Zeile 13 ist unter Antwort B `E-GROESSE-02`, unter A nicht; die Show in `projekt/` startet unter B nicht (Satz 1) |
| F7 [[NR-79]] | Konflikt | **ja** | `korpus/projekt/tests/szenen.fuga` Zeile 9 ist unter A und C ein Fehler, unter B nicht (Satz 1) |
| F8 [[NR-80]] | kleine Frage | keine | `:edge :zero` steht nur in `SZ-04`, an einem Raster aus `Color` (Satz 1) |
| F9 [[NR-82]] | kleine Frage, hängt an F11 | keine | kein Programm schreibt `:resize` (Satz 1) |
| F10 [[NR-83]] | Konflikt | keine | eigene Instanzen von `Lerp` gibt es in `08-smooth` (für `Float` und `Vec2`) und `22-pga` (für `Motor`), aber kein Raster aus ihnen; `17-rauch` filtert über `(Volume t)` mit `:where [(Lerp t)]` und ruft es mit `Vec3` und `Float`, deren Instanzen die Bibliothek hat (Satz 1 und 4) |
| F11 [[NR-84]] | Wurzel und Konflikt | keine | in allen 18 Programmen mit einem `prev` über einem Raster (darunter `06-reaktion`, `SZ-09` und `17-rauch` alt und neu über einen Record) trifft das Raster der Zelle nur Raster seiner eigenen Größe, und keines ändert eine Größe im Text; `37-last` ändert seine Größe im Lauf, hält aber kein Raster in einer Zelle (Satz 1 und 4) |

Eine Durchsicht mit frischem Kontext hat diese Einteilung und jeden Punkt gegen den entschiedenen Text geprüft, bevor die erste Karte kommt; was sie fand und wie es eingearbeitet ist, steht im Pull Request.

## Wurzeln und Konflikte

**F3, [[NR-03]]: [[DRAW-22]] gegen [[DRAW-37]] und [[DRAW-38]].** [[DRAW-22]] ([[ADR-0094]], N15): „Das Ziel von `draw` ist ein neues Raster der Größe `:size` oder, mit `:into z`, ein neues Raster mit dem Inhalt von `z`; ohne beide ist die Größe `(rel 1.0)`.“ Danach hat das Ziel die Felder von `z`. [[DRAW-37]] (N26a): „Gibt `:fragment` eine `Color`, ist das Ziel ein Raster aus `Color`.“ [[DRAW-38]] (N26b): „Gibt `:fragment` einen Record, ist das Ziel ein Record aus Rastern, eines je Feld.“ Danach hat das Ziel die Felder des Werts. Ebenso [[DRAW-48]] (N35a): „Mit `:depth true` ergibt `draw` einen Record aus Rastern mit dem Feld `depth` und den Feldern des Werts von `:fragment`, bei einer `Color` dem Feld `color`.“ Wo `z` andere Felder hat als der Wert, geben die Sätze verschiedene Ziele, und keiner sagt, welcher gilt. Die Empfehlung lässt [[DRAW-22]] gelten und liest [[DRAW-37]], [[DRAW-38]] und [[DRAW-48]] für das neue Ziel ohne `:into`; mit `:into` engt sie die drei ein: Das Ziel hat dann die Felder von `z`, auch die, die der Wert nicht hat.

**F6, [[NR-06]]: was „in ihr“ in [[RASTER-17]] heißt.** [[RASTER-17]] ([[ADR-0058]]): „Hat eine Island keine Bezugsgröße, ist ein `(rel k)` in ihr `E-GROESSE-02`.“ Die Empfehlung liest „in ihr“ als „in einer Rechnung dieser Island“, auch im Körper eines `defop`, das die Island ruft, nicht als „im Text dieser Island“. Für sie spricht [[RASTER-16]]: „Die Bezugsgröße einer Island ist ihr `:size`; ohne `:size` die Größe des ersten Ausgangs, an den sie mit `output` ein Raster schreibt.“ Eine Bezugsgröße hat danach eine Island, nicht ein Text.

**F7, [[NR-79]]: Beispiele entschiedener Regeln und ein entschiedener Test.** Unter Antwort A und C ist `[640 360]` hinter `:size` keine Größe. So schreiben es zwei Beispiele entschiedener Regeln, [[RASTER-16]] und [[ISLAND-12]], die heute am Kasten `island-rasters` anhalten; die Beispiele einer entschiedenen Regel ändern sich „nur durch eine Entscheidung; weitere Beispiele dürfen dazukommen“ (`conventions.md`, Status `decided`). NF Schritt 2 Nr. 12 (`nf-abschluss.md` Abschnitt 4, entschieden am 03.12.2026) sagt von einem Test „`:size` die Bezugsgröße“, und U1 dort zeigt es an genau dem Test, der die Karte trägt: „Auch `:size` gehört zu dem, was ein Test liefert; so steht es in `malen-zeigt-striche`.“ Keiner dieser Texte entscheidet die Schreibweise `[640 360]`; sie steht dort, weil es keine andere gab. Unter A ändert ADR-0104 die beiden Beispiele auf `(pixels 640 360)` und nennt es, und `tests/szenen.fuga` bekommt `E-TYP-09` in Zeile 9 als erwarteten Befund. [[ADR-0058]] nennt dasselbe Programm in seinen Belegen; sein Text bleibt, er sagt, wo das Modell damals anhielt.

**F10, [[NR-83]]: [[RASTER-08]] gegen das Wort „Meldung“ in E9 Regel 14.** E9 Regel 14 (`korpus/befunde.md`, Gruppe NC, 30.11.2026): „`sample` filtert nur komponentenweise mischbare Typen, liest die Grundstufe; Mips nur mit `(mips a)`. Int, Bool, Enum: `texel` oder `:filter :nearest`. Typen mit eigener `Lerp`-Instanz: Meldung.“ [[RASTER-08]] ([[ADR-0058]]): „Ein Raster von Records ist ein Record aus Rastern: Ein Feld daraus ist ein Raster, und jede Rechnung, jede Randregel und jedes Format gilt Feld für Feld.“ Ein Record als Texel-Typ ist eine „feste Größe aus Zahlen“ ([[RASTER-31]]), und nach [[RASTER-08]] filtert `sample` ihn Feld für Feld, ohne die Instanz. „Meldung“ sagt nicht, ob es ein Fehler, eine Warnung oder ein Hinweis ist. E9 Regel 14 lässt sich auch anders lesen: Sie nennt die Typen mit eigener Instanz neben `Int`, `Bool` und Enums, also als Typen, die nicht „komponentenweise mischbar“ sind; dann spräche [[RASTER-47]] für Antwort 1, und „Meldung“ hieße Fehler. Die Empfehlung liest es so: Ein Record aus Zahlen ist komponentenweise mischbar, mit oder ohne Instanz; die Instanz sagt, wie `lerp` mischt, nicht, ob seine Felder mischbar sind. Sie lässt [[RASTER-08]] gelten und liest „Meldung“ als Hinweis. Für `Int`, `Bool` und Enums gilt [[GPU-40]] weiter, mit welcher Instanz auch immer; auch ein Programm, das `(instance Lerp Int …)` schreibt, bekommt dort `E-GPU-14`. Unter Antwort 1 hätte [[RASTER-08]] eine Ausnahme, unter Antwort 3 auch, und für Antwort 3 spräche [[RASTER-32]]: „Direkt passende Typen (Instanzen) gehen vor.“ Der Satz steht dort aber beim Liften über Raster (E9 Regel 7), nicht bei `sample`.

**F11, [[NR-84]]: eine Wurzel, und ein Startwert, der „nur“ beim ersten Mal rechnet.** Von F11 hängt ab, wann F9 gilt: `:resize` sagt, wie eine Zelle umrechnet, F11, wann. Die Empfehlung gibt der Zelle bei einer neuen Bezugsgröße die Größe ihres Startwerts mit dieser neuen Bezugsgröße. Dafür muss die Runtime die Größe des Startwerts noch einmal bestimmen. [[PREV-06]]: „Der Startwert ist ein fauler Ausdruck ohne eigenen Zustand. Er wird nur berechnet, wenn ein Leser keinen vorigen Wert findet.“ Die Empfehlung rechnet nur seine Größe, nicht seine Texel; die Größe ist ein Wert der CPU (E10: „Zahl und Reihenfolge der Passes, Größen und Formate liegen auf der CPU.“). Gegen „nur“ steht sie trotzdem, wo die Größe des Startwerts an einem anderen Wert hängt, etwa an `(size-of quelle)`. E17 Regel 10 legt den Neubeginn schon nahe: „`:resize` an der Zelle ändert das, auch auf Neubeginn“. Die Empfehlung spricht nur vom Lauf ohne Swap, wie [[RASTER-60]] („auch ohne Swap“). Beim Swap rechnet E17 lebende Werte um (Regel 1: „Beim Swap werden lebende Werte umgerechnet“), auch ein „kleineres Raster“ (Regel 9); welche Größe eine Zelle nach einem Swap hat, der ihren Startwert ändert, sagt kein Text. Das gehört zum Swap: Dort hält das Modell an jedem Raster in einer Zelle am Kasten `gpu-state` an ([[69-swap]]), und dabei bleibt es.

## Die Fragen mit Karte

### F1 [[NR-01]] Was `draw` zeichnet, wenn `:fragment` etwas anderes gibt

Vier Teile. Die ersten drei haben keine Karte; Teil 4 hat eine.

**Was der Text sagt.** [[DRAW-37]] und [[DRAW-38]] wie oben. [[RASTER-09]] ([[ADR-0058]]): „`generate` ist die Grundform: `(generate größe (fn [p] …))`, Delegate rein, `p` mit `.px`, `.uv`/`.uvw`, `.size`.“ Das Raster von `generate` hat den Typ dessen, was der Delegate je Texel gibt. [[RASTER-50]]: „Das Format eines Rasters folgt seinem Texel-Typ: `Color` 16 Bit Float, sonstige Floats 32 Bit, `Int` und Enum 32 Bit Integer, `Bool` 8 Bit, und `:format` überschreibt es.“ [[DRAW-43]] (N30): „Mischen ist `:over` (Vorgabe): z ← s + z·(1 − s.a); `:add`: z ← z + s; `:max`: je Kanal das Größere; `:replace`: z ← s; bei einem Feld aus `Float` oder einem Vektor ist `:over` wie `:replace`.“ [[DRAW-44]] (N31): „Ein Feld aus `Int`, `Bool` oder einem Enum hat einen einzigen Probepunkt, die Mitte des Texels, und geht nur mit `:replace`; mit einer anderen Art zu mischen ist es `E-ZEICHNEN-03`.“ [[DRAW-48]] (N35a): „Mit `:depth true` ergibt `draw` einen Record aus Rastern mit dem Feld `depth` und den Feldern des Werts von `:fragment`, bei einer `Color` dem Feld `color`.“ [[DRAW-54]] (N37): „`draw-strokes` zeichnet je Element einer Sammlung einen Strich entlang seiner Kurve, mit `:size`, `:into`, `:blend`, `:order`, `:camera` und `:depth` wie `draw`.“ Den Wert von `:fragment` nennt [[DRAW-54]] nicht.

Die Notiz der Frage hat drei Antworten: 1 ein Raster des Typs und sonst ein Fehler, für `draw-strokes` wie für `draw`; 2 nur `Color` und Records; 3 wie 1, aber `draw-strokes` nur mit `Color`. Teil 1 ist die Wahl zwischen 1 und 2, Teil 4 die zwischen 1 und 3; Teil 2 und 3 sagen, was unter 1 ein Fehler ist.

**Teil 1: eine Zahl, ein Vektor, ein `Bool` oder ein Enum.** E12 nennt ein „ID-Raster mit Readback“ für einen Treffertest; mit Teil 1 geht es ohne Record.

| Programm | (a) ein Raster dieses Typs | (b) ein Fehler |
| --- | --- | --- |
| `(draw dreieck :fragment (fn [f i] 1.0))` | `2x2[1.0;0.375|0.375;0.0]` | `E-ZEICHNEN-08` in Zeile 1 |
| `(draw dreieck :fragment (fn [f i] (vec2 1.0 0.5)))` | `2x2[(1.0 0.5);(0.375 0.1875)|(0.375 0.1875);(0.0 0.0)]` | `E-ZEICHNEN-08` in Zeile 1 |
| `(draw dreieck :blend :replace :fragment (fn [f i] 7))` | `2x2[7;0|0;0]`: ein Probepunkt in der Mitte; die Mitten der beiden Texel auf der Diagonale liegen auf ihrer rechten Kante und gehören nicht dazu ([[DRAW-41]]) | `E-ZEICHNEN-08` in Zeile 1 |
| `(draw dreieck :fragment (fn [f i] 7))` | `E-ZEICHNEN-03` in Zeile 1: ein `Int` mischt nur mit `:replace` | `E-ZEICHNEN-08` in Zeile 1 |
| `(draw dreieck :fragment (fn [f i] (rgb 1.0 1.0 1.0)))` | wie heute, `2x2[(1.0 1.0 1.0 1.0);…]` | ebenso |

Empfehlung (a): Sie liest [[DRAW-37]] und [[DRAW-38]], wie `generate` seinen Delegate liest: Das Raster hat den Typ dessen, was je Texel herauskommt. Unter (b) schreibt, wer ein Raster aus `Float` will, einen Record mit einem Feld und liest es heraus. Neue Sätze, Regeln DRAW-84 und DRAW-85 in 77-draw:

> S1. Gibt `:fragment` eine Zahl, einen Vektor, ein `Bool` oder ein Enum ohne Payload, ist das Ziel ein Raster dieses Typs.

> S2. Ein solches Raster mischt wie ein Feld seines Typs.

S2 holt [[DRAW-43]] und [[DRAW-44]] herüber, die von Feldern sprechen; deshalb ist die vierte Zeile `E-ZEICHNEN-03`.

**Teil 2: ein Feld, das kein Raster trägt.** Ein Record mit einer Liste oder einem `String` ist im GPU-Körper schon ein Fehler: etwas anzulegen ist `E-GPU-04` ([[GPU-29]]). Offen ist ein Feld, das man dort lesen und anlegen kann, aber kein Raster trägt, etwa ein Record in einem Record oder eine `Duration`.

| Programm | (a) ein Fehler | (b) ein Record aus Rastern auch im Feld |
| --- | --- | --- |
| `(defrecord Innen (a Float))` `(defrecord Aussen (i Innen))` `(draw dreieck :fragment (fn [f i] (Aussen :i (Innen :a 1.0))))` | `E-ZEICHNEN-08` in Zeile 3 | `(:i (:a 2x2[1.0;0.375|0.375;0.0]))` |
| `(defrecord Xs (xs (List Int)))` `(draw dreieck :fragment (fn [f i] (Xs :xs (list 1))))` | `E-GPU-04` und `E-ZEICHNEN-08` in Zeile 2 | `E-GPU-04` in Zeile 2 |

Empfehlung (a): Ein Raster trägt, was [[RASTER-50]] ein Format gibt. Ein Record in einem Record geht später, ohne dass ein Programm bricht; umgekehrt nicht. Neuer Satz, Regel DRAW-86:

> S3. Hat der Record, den `:fragment` gibt, ein Feld, dessen Typ keine `Color`, keine Zahl, kein Vektor, kein `Bool` und kein Enum ohne Payload ist, ist es `E-ZEICHNEN-08`.

**Teil 3: `:depth true` und ein Feld `depth`, oder ein Wert ohne Namen.** Nach [[DRAW-48]] hätte das Ergebnis zwei Felder `depth`, und eine Zahl hätte keinen Namen.

| Programm | (a) ein Fehler | (b) das Feld des Werts setzt die Tiefe |
| --- | --- | --- |
| `(defrecord Lage (depth Float) (farbe Color))` `(draw dreieck :depth true :fragment (fn [f i] (Lage :depth 1.0 :farbe weiss)))` | `E-ZEICHNEN-08` in Zeile 2 | die Tiefe der Probepunkte ist 1.0 statt 8.0, wo das Dreieck deckt; dazu bräuchte es Sätze, womit der Tiefentest vergleicht |
| `(draw dreieck :depth true :fragment (fn [f i] 1.0))` | `E-ZEICHNEN-08` in Zeile 1 | ebenso ein Fehler |
| `(defrecord Lage (tiefe Float) (farbe Color))` mit `(Lage :tiefe 1.0 :farbe weiss)` | wie heute: `(:depth 2x2[8.0;8.0|8.0;1000.0] :tiefe 2x2[1.0;0.375|0.375;0.0] :farbe 2x2[(1.0 1.0 1.0 1.0);…])` | ebenso |

`weiss` steht für `(rgb 1.0 1.0 1.0)`. Die Tiefe 8.0 ist der Abstand der Kamera ohne Angabe, 1000.0 ihr `far` ([[CAM-08]]); wo nichts deckt, bleibt `far` ([[DRAW-47]]).

Empfehlung (a): Ein Wert, der die Tiefe selbst setzt, wäre ein neues Mittel mit eigenen Sätzen; das kann ein Paket bringen, das es braucht. Wer eine Zahl mit Tiefe zeichnen will, gibt ihr in einem Record einen Namen. Neue Sätze, Regeln DRAW-87 und DRAW-88:

> S4. Mit `:depth true` ist ein Feld `depth` im Wert von `:fragment` `E-ZEICHNEN-08`.

> S5. Mit `:depth true` ist ein Wert von `:fragment`, der weder eine `Color` noch ein Record ist, `E-ZEICHNEN-08`.

S5 steht nicht in der Notiz der Frage; er folgt aus S1 und [[DRAW-48]], das die Felder nur für eine `Color` und einen Record nennt.

#### Teil 4: Was `draw-strokes` aus dem Wert von `:fragment` macht (Karte)

**Die Frage.** Gibt der Slot `:fragment` von `draw-strokes` etwas anderes als eine `Color`, etwa einen Record, ist dann das Ziel ein Record aus Rastern wie bei `draw`? [[DRAW-54]] nennt sechs Angaben „wie `draw`“, den Wert von `:fragment` nicht. [[DRAW-59]] (N41) gibt `draw-strokes` den Slot: „`:width (fn [s] …)`, `:color (fn [s] …)` und `:grow (fn [s] …)` rechnen je Instanz auf der CPU, `:offset (fn [s p u] …)` je Eckpunkt und `:fragment (fn [f s] …)` je Pixel.“ [[DRAW-69]] (N47): „Ohne `:fragment` hat eine Röhre in jedem Probepunkt, den sie deckt, die Farbe ihres Strichs.“

**Das Programm von der Bühne.** `korpus/neu/15-strich-leben.fuga`: Ein Strich ist nass, trocknet und verblasst; nasse Striche schimmern. Das Bild (Zeilen 99 bis 118, gekürzt):

```fuga
(defrecord Gezeichnet (curve (Curve Vec2)) (width Float) (color Color) (wet Float) (alpha Float))
(defrecord Lage (color Color) (wet Float))

(let [strokes (port welt strokes)
      sicht   (for-each [s strokes] (Gezeichnet … :wet … :alpha …))
      g       (draw-strokes sicht
                :fragment (fn [f s] (Lage :color (fade s.color s.alpha) :wet s.wet)))]
  (output main (|> (shimmer g.color :amount g.wet) (paper-grain 0.15))))
```

Das Bild bekommt in einem Durchgang die Farbe und, in einem Hilfsraster, die Nässe; `shimmer` liest sie je Pixel. Heute hält das Modell in Zeile 116 an dieser Frage an. `korpus/15-strich-leben.fuga` hat dieselben Zeilen eine Zeile früher.

**Die Antworten und was sie aus dem Programm machen.** Ein kleines Programm daneben, ein waagrechter roter Strich der Breite 1.0 quer durch die Mitte von 2 × 2 Texeln:

| | Antwort | 15-strich-leben, Zeile 116 und 117 | `:fragment (fn [f s] (Lage :color s.color :wet 0.5))` | `:fragment (fn [f s] 0.5)` |
| --- | --- | --- | --- | --- |
| A | wie `draw`: ein Record gibt einen Record aus Rastern, eine Zahl ein Raster aus Zahlen | `g` hat die Felder `color` und `wet`; nasse Striche schimmern, wie geschrieben | `(:color 2x2[(0.5 0.0 0.0 0.5);(0.5 0.0 0.0 0.5)|(0.5 0.0 0.0 0.5);(0.5 0.0 0.0 0.5)] :wet 2x2[0.25;0.25|0.25;0.25])` | `2x2[0.25;0.25|0.25;0.25]` |
| B | nur `Color`; alles andere ist ein Fehler | `E-ZEICHNEN-08` in Zeile 116; die Nässe braucht einen zweiten `draw-strokes` mit einer Farbe, aus der `shimmer` einen Kanal liest | `E-ZEICHNEN-08` in Zeile 2 | `E-ZEICHNEN-08` in Zeile 2 |

Unter beiden Antworten gibt `:fragment (fn [f s] (rgb 0.0 1.0 0.0))` wie heute `2x2[(0.0 0.5 0.0 0.5);…]`. Der Strich deckt in jedem Texel die Hälfte der Probepunkte; eine Zahl mischt mit `:over` wie mit `:replace` ([[DRAW-43]]), also 0.5 mal 0.5.

**Empfehlung: Antwort A.** Ein Strich ist eine Form wie ein Dreieck, und was je Pixel herauskommt, sollte bei beiden dasselbe Ziel geben. 15-strich-leben ist genau dafür geschrieben, ein Durchgang mit zwei Ergebnissen. E12 gibt `draw-strokes` denselben Vertrag: „`draw-strokes`, `draw-lines`, `draw-text`, `render` nativ mit demselben Slot-Vertrag.“ Das Dokument des Pakets Zeichnen in 3D sagte bei Karte K4, Antwort A: „SZ-16 und 15-strich-leben laufen, wie sie dastehen.“ Gemeint waren dort die Felder, die `draw-strokes` von einem Element liest; dass 15-strich-leben auch an seinem `:fragment` hängt, zeigte erst der Bau. Kostet: nichts Neues; Teil 1 bis 3 gelten dann auch für Striche.

**Neuer Satz** (Antwort A), Regel DRAW-89:

> S6. `draw-strokes` macht aus dem Wert von `:fragment` dasselbe Ziel wie `draw`.

Unter Antwort B hieße er „`:fragment` von `draw-strokes` gibt eine `Color`; ein anderer Wert ist `E-ZEICHNEN-08`.“

### F6 [[NR-06]] An welcher Island ein `defop` sein Ziel misst (Karte)

**Die Frage.** Ein `defop` zeichnet mit `draw-strokes` ohne `:size` und `:into`, oder rechnet mit `(rel 1.0)`. Misst es an der Bezugsgröße der Island, die es aufruft, oder an der Island, in deren Text es steht?

**Was der Text sagt.** [[RASTER-16]] und [[RASTER-17]] wie oben. [[DRAW-22]] (N15): ohne `:size` und `:into` „ist die Größe `(rel 1.0)`“. Ob ein `(rel k)` im Körper eines `defop` „in“ der Island steht, die es aufruft, sagt [[RASTER-17]] nicht. Siehe „Wurzeln und Konflikte“.

**Das Programm von der Bühne.** Das Projekt `korpus/projekt/`, die Show „Kopffarben Abend“ über mehrere Module. Die Bibliothek `lib/pinsel.fuga` (Zeilen 8, 9 und 12 bis 16, ohne Kommentare):

```fuga
(defop zeichne-striche [(strokes (List Stroke)) :wobble (wobble Float) :hue (hue Float) :dissolve (dissolve Float)]
    -> (Texture Color)
  (let [t (seconds now)]
    (draw-strokes strokes
      :grow   (fn [s]     (smoothstep 0 0.4 (- t (seconds s.born))))
      :offset (fn [s p u] (* wobble (noise2 (+ (* p 0.01) t))))
      :color  (fn [s]     (|> s.color (shift-hue hue) (fade (- 1 dissolve)))))))
```

Die Szene `szenen/malen.fuga` ruft es in einem `defop` ohne Island, `(defop malen [] -> (Texture Color) (|> (port world strokes) (zeichne-striche …) (paper-grain 0.15)))`; die Wurzel `show.fuga` ruft `malen` in `main` und schreibt das Bild mit `(output wand pic)`; der Test in `tests/szenen.fuga` ruft `malen` in einem Test mit `:size [640 360]`. Heute hält das Modell an `pinsel.fuga` in Zeile 13 an dieser Frage an.

**Die Antworten und was sie aus dem Programm machen.**

| | Antwort | `lib/pinsel.fuga` allein | `show.fuga` | `tests/szenen.fuga`, `malen-zeigt-striche` |
| --- | --- | --- | --- | --- |
| A | an der Island, die es aufruft | nichts | die Striche haben die Größe von `wand`, dem ersten Ausgang von `main` | die Striche haben 640 × 360 Texel, die Größe des Tests |
| B | am Text: ein `defop` im Wurzelmodul misst an `main`, eines in einem Modul ohne Island braucht `:size` oder `:into` | `E-GROESSE-02` in Zeile 13, auch wenn nichts es aufruft | startet nicht, weil `pinsel.fuga` dazugehört | ebenso |

Unter B gibt man `zeichne-striche` ein Ziel, `[(ziel (Texture Color)) (strokes (List Stroke)) …]` mit `(draw-strokes strokes :into ziel …)`. Das Ziel kann aber auch `malen` nicht anlegen, denn `szenen/malen.fuga` hat ebenso keine Island; erst `show.fuga` kann `(fill (rel 1.0) (rgba 0.0 0.0 0.0 0.0))` schreiben und es durch `malen` hindurchreichen.

Kleine Programme dazu, aus der Notiz der Frage:

| Programm | A | B |
| --- | --- | --- |
| `(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))` `(defop striche [(xs (List Spur))] -> Float (let [b (draw-strokes xs)] 1.0))`, in einem Modul ohne Island | nichts | `E-GROESSE-02` in Zeile 2 |
| `(defop g [(x Float)] -> Float (let [b (generate (rel 1.0) (fn [p] x))] x))`, ebenso | nichts | `E-GROESSE-02` in Zeile 1 |
| dazu `(striche (list Spur))` in `main`, ohne Bezugsgröße | `E-GROESSE-02` in Zeile 2 | ebenso |
| dazu `(striche (list Spur))` in `main`, mit einem Ausgang von 2 × 2 | `1.0`; das Ziel hat 2 × 2 Texel | ebenso, denn das Modul ist die Wurzel |

Der Befund steht unter beiden Antworten an der Zeile des `draw-strokes` im Körper, nicht am Aufruf; an den Aufruf rückt ein Befund nur, wo ein Satz es sagt, wie [[GPU-23]] für einen GPU-Körper.

**Empfehlung: Antwort A.** Ein `defop` ist ein Operator wie `draw` selbst, und `draw` misst an der Island, in der es rechnet; eine Bezugsgröße hat eine Island, kein Text ([[RASTER-16]]). Unter A gehen eine Bibliothek und eine Szene ohne Island, wie das Projekt sie schreibt; unter B müsste jede Größe von der Wurzel durch alle Aufrufe gereicht werden. Kostet: Der Prüfer misst an jedem Aufruf, nicht am Text, und ein Fehler erscheint erst, wenn eine Island ohne Bezugsgröße den Operator ruft.

**Neue Sätze** (Antwort A), Regeln RASTER-62, RASTER-63 und RASTER-64 in 67-rasters:

> S14. Ein `(rel k)` im Körper eines `defop` und das Ziel eines `draw` oder `draw-strokes` dort ohne `:size` und `:into` messen an der Bezugsgröße der Island, in der der Aufruf des `defop` rechnet.

> S15. Hat diese Island keine Bezugsgröße, ist es `E-GROESSE-02` in der Zeile im Körper des `defop`.

> S16. Ruft keine Island ein `defop` auf, meldet der Prüfer an seinem Körper kein `E-GROESSE-02`.

S16 folgt fast aus S14; ein eigener Satz ist er, weil das Modell heute genau dort an [[NR-06]] anhält und der Prüfer ohne ihn den Körper für sich messen könnte. Unter Antwort B hießen die Sätze „Ein `(rel k)` und ein Ziel ohne `:size` und `:into` im Körper eines `defop` messen an `main`, wenn das `defop` im Wurzelmodul steht.“ und „In einem anderen Modul sind sie `E-GROESSE-02`, auch wenn nichts das `defop` aufruft.“

### F7 [[NR-79]] Eine feste Größe in zwei Dimensionen (Karte)

**Die Frage.** Wie schreibt man eine feste Größe in zwei Dimensionen, etwa 640 × 360 Texel, in einem Ausdruck und hinter `:size` im Kopf einer Island?

**Was der Text sagt.** E9 Regel 12: „Jede Island hat eine Bezugsgröße für `(rel k)` (Standard: erster Ausgang, sonst `:size`). Umgerechnet wird nur am Ausgang, mit `:fit :stretch|:contain|:cover`.“ ([[RASTER-15]]). [[RASTER-04]]: „Die Dimension folgt aus dem Typ der Größe (`(rel …)`, `(vox …)`).“ [[RASTER-18]]: „`(rel k)` ist die Bezugsgröße mal k in jeder Richtung, in binary32 gerechnet und abgerundet, mindestens 1.“ [[RASTER-20]]: „In `(vox x y z)` zählt eine Seite unter 1 wie 1.“ [[COLL-05]]: „In einem Ausdruck ist `[a b c]` die Liste `(list a b c)`.“ Eine feste Größe in zwei Dimensionen kennt kein Text. [[ADR-0058]] schreibt in seinen Beispielen `(defisland bild :size [640 360] …)` und hält damit am Kasten `library` an.

**Das Programm von der Bühne.** `korpus/projekt/tests/szenen.fuga`, ein Test, der die Szene `malen` mit drei festen Strichen gegen ein Bild vergleicht (Zeilen 8 bis 13):

```fuga
(Test malen-zeigt-striche
  :ticks 60 :tick-rate 60 :size [640 360]
  :with  {(port world strokes) (fixture "tests/drei-striche.strokes")}
  :set   {wobble 0.0 hue 0.0 dissolve 0.0}
  :run   (fn [] (malen))
  :expect (golden "tests/golden/malen.png" :tolerance 0.01))
```

Ein Test hat eine eigene Island ([[PURE-13]]: „außer im Körper einer Deklaration mit eigener Island (`Test … :run`)“), und NF Schritt 2 Nr. 12 (`nf-abschluss.md` Abschnitt 4, entschieden am 03.12.2026) sagt: „Ein `Test` ist eine eigene Island mit eigener Umgebung: `:with` liefert Ports, `:set` Controls, `:ticks` und `:tick-rate` die Zeit, `:size` die Bezugsgröße.“ Was `Test` sonst nimmt, sagt die Bibliothek. Größen als Liste schreibt das Korpus auch an Geräten, `(VideoFormat :size [1920 1080] :fps 30)` in fünf Dateien und `(LedWall … :pixels [768 432] …)` in `28-ledraum`; ob dort eine Größe oder eine Liste steht, sagt ebenso die Bibliothek.

**Die Antworten und was sie aus dem Programm machen.**

| | Antwort | `tests/szenen.fuga`, Zeile 9 | `(generate … (fn [p] 1.0))` mit 2 × 1 | `(size-of r)` eines Rasters von 2 × 1 |
| --- | --- | --- | --- | --- |
| A | eine eigene Form wie `vox`: `(pixels 640 360)` | `E-TYP-09` in Zeile 9; richtig ist `:size (pixels 640 360)` | `(generate (pixels 2 1) …)` gibt `2x1[1.0;1.0]`; `(generate [2 1] …)` ist `E-TYP-09` | eine Größe, die sich wie `(pixels 2 1)` schreibt |
| B | eine Liste aus zwei `Int` ist eine Größe, wo eine Größe erwartet wird | geht, wie es dasteht: 640 × 360 | `(generate [2 1] …)` gibt `2x1[1.0;1.0]` | entweder eine Größe, dann ist `[2 1]` je nach Stelle zweierlei, oder die Liste `[2 1]` |
| C | eine Schreibweise im Leser: `640x360` | `E-TYP-09` in Zeile 9; richtig ist `:size 640x360` | `(generate 2x1 …)` gibt `2x1[1.0;1.0]` | eine Größe, die sich `2x1` schreibt |

Unter jeder Antwort gibt `(generate (vox 2 1 1) (fn [p] 1.0))` wie heute `2x1x1[1.0;1.0]` ([[RASTER-20]]). In der Spezifikation schreiben zwei Beispiele entschiedener Regeln `:size [640 360]` im Kopf einer Island, [[RASTER-16]] und [[ISLAND-12]]; heute halten sie am Kasten `island-rasters` an, weil das Modell Bezugsgrößen nur von `main` kennt. Unter A und C ist dort `[640 360]` keine Größe; siehe „Wurzeln und Konflikte“.

**Empfehlung: Antwort A, mit dem Namen `pixels`.** Sie passt zu `vox`, ändert den Leser nicht und lässt eine Liste eine Liste ([[COLL-05]]). Den Namen nehme ich aus dem Korpus: `(pixels-of wand)` gibt dort die Größe eines Ausgangs in Pixeln (`38-ausfall`, `39-kalibrierung`, `28-ledraum`), und `LedWall` nennt seine Größe `:pixels`. `px` wäre kürzer, heißt aber schon die Lage eines Texels, `p.px` ([[RASTER-10]]). Willst du einen anderen Namen, sag ihn in Worten. Kostet: einen Namen und eine Zeile im Test. Unter B hinge an der Stelle, ob `[640 360]` eine Liste ist, und `(size-of r)` hätte keinen eigenen Wert; unter C käme eine Regel zum Lesen dazu, die eine Größe von jeder Zahl trennt.

**Neue Sätze** (Antwort A), Regeln RASTER-65 bis RASTER-68:

> S17. `(pixels x y)` ist die Größe einer Textur mit x Texeln in der Breite und y in der Höhe, aus zwei Zahlen vom Typ `Int`.

> S18. In `(pixels x y)` zählt eine Seite unter 1 wie 1.

> S19. Hinter `:size` im Kopf einer Island und an einem `Test` steht eine Größe mit zwei Achsen.

> S20. Ein `(rel k)` hinter `:size` im Kopf einer Island ist `E-GROESSE-02`.

Beispiele: `(generate (pixels 0 2) (fn [p] 1.0))` gibt `1x2[1.0|1.0]` (S18). `(defisland bild :size (vox 2 2 2) …)` ist `E-TYP-09` (S19; den Code gibt [[TYPE-04]], wo keine andere Regel einen nennt). `(defisland bild :size (rel 0.5) …)` ist `E-GROESSE-02` (S20): Die Island misst `(rel k)` an ihrem eigenen `:size`, das es erst gäbe. Unter B hieße der Satz statt S17 und S18 „Wo eine Größe erwartet wird, ist eine Liste aus zwei Zahlen vom Typ `Int` eine Größe mit zwei Achsen.“, unter C „`640x360`, zwei Folgen von Ziffern mit einem `x` dazwischen und ohne Leerzeichen, ist eine Größe mit zwei Achsen.“ in 10-reading.

## Die Fragen ohne Karte

### F2 [[NR-02]] Was `draw-strokes` in einem GPU-Körper gibt

**Was der Text sagt.** [[DRAW-45]] (N32): „`draw` steht nur auf oberster Ebene; in einem GPU-Körper ist es `E-ZEICHNEN-04`.“ Der Satz nennt nur `draw`. [[GPU-17]]: „Was keine Regel in einem GPU-Körper verbietet, darf dort stehen.“ E12 sagt unter `draw`: „Nur auf oberster Ebene.“

| Programm | 1: wie `draw`, `E-ZEICHNEN-04` | 2: erlaubt |
| --- | --- | --- |
| `(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))` `(defop bild [(x Float)] -> Float (let [b (draw-strokes (list Spur))] x))` `(generate (rel 1.0) (fn [p] (bild p.uv.x)))` | `E-GPU-04` und `E-ZEICHNEN-04` in Zeile 3, am Aufruf ([[GPU-23]]) | `E-GPU-04` in Zeile 3; dazu bräuchte es einen Satz, was ein Strich je Texel eines anderen Rasters ist |
| dasselbe `(bild 0.5)` auf oberster Ebene | `0.5` | ebenso |

**Empfehlung: Antwort 1.** Eine Röhre deckt man so wenig je Texel eines anderen Rasters wie ein Dreieck, und das Paket Zeichnen in 3D gab `draw-strokes` die Angaben „wie `draw`“. [[GPU-17]] steht nicht entgegen: Danach darf dort stehen, was keine Regel verbietet, und dieser Satz verbietet es. Neuer Satz, Regel DRAW-90:

> S7. `draw-strokes` steht nur auf oberster Ebene; in einem GPU-Körper ist es `E-ZEICHNEN-04`.

### F3 [[NR-03]] Was `draw` zeichnet, wenn `:fragment` nicht zum Ziel aus `:into` passt

**Die Frage.** Mit `:into z` zeichnet `draw` auf ein vorhandenes Ziel. Was gilt, wenn der Wert von `:fragment` nicht genau die Felder von `z` hat? Siehe „Wurzeln und Konflikte“ für [[DRAW-22]] gegen [[DRAW-37]]. Dazu [[DRAW-50]] (N35c): „Mit `:depth true` und `:into` beginnt jeder Probepunkt mit der Tiefe aus dem Feld `depth` des Ziels in seinem Texel.“ [[DRAW-51]] (N35d): „`:depth true` mit `:into` auf ein Ziel ohne Feld `depth` ist `E-ZEICHNEN-07`.“

Im zweiten Programm zeichnet ein zweites Dreieck, `dreieck2` mit den Ecken (−1, 1), (1, 1) und (1, −1), also die obere rechte Hälfte, weiß ohne Tiefe auf ein Ziel, das ein blaues `dreieck` mit Tiefe gezeichnet hat:

| Programm | 1: die Felder des Werts mischen, die übrigen bleiben | 2: jede Abweichung ist ein Fehler |
| --- | --- | --- |
| `(draw dreieck :into (generate (rel 1.0) (fn [p] 0.5)) :fragment (fn [f i] weiss))` | `E-ZEICHNEN-08` in Zeile 1: eine `Color` in ein Raster aus `Float` (S10) | ebenso |
| `(let [z (draw dreieck :depth true :fragment (fn [f i] (rgb 0.0 0.0 1.0)))]` `(draw dreieck2 :into z :fragment (fn [f i] weiss)))` | `(:depth 2x2[8.0;8.0|8.0;1000.0] :color 2x2[(0.625 0.625 1.0 1.0);(1.0 1.0 1.0 1.0)|(0.0 0.0 0.375 0.375);(0.625 0.625 0.625 0.625)])`: weiß über blau, die Tiefe des ersten Durchgangs bleibt | `E-ZEICHNEN-08` in Zeile 2; man schreibt `:depth true` oder zeichnet `:into z.color` |
| `(defrecord Lage (color Color) (wet Float))` `(draw dreieck :into (draw dreieck :fragment (fn [f i] weiss)) :fragment (fn [f i] (Lage :color weiss :wet 0.5)))` | `E-ZEICHNEN-08` in Zeile 2: Das Ziel ist ein Raster aus `Color`, kein Record, und der Wert ist keine `Color` (S10) | ebenso |
| `(defrecord Lage (color Color) (wet Float))` `(let [z (draw dreieck :depth true :fragment (fn [f i] weiss))]` `(draw dreieck2 :into z :fragment (fn [f i] (Lage :color weiss :wet 0.5))))` | `E-ZEICHNEN-08` in Zeile 3: Das Ziel hat die Felder `depth` und `color`, aber kein `wet` (S9) | ebenso |
| `(let [z (draw dreieck :depth true :fragment (fn [f i] weiss))]` `(draw dreieck2 :into z :fragment (fn [f i] 1.0)))` | `E-ZEICHNEN-08` in Zeile 2: eine Zahl in einen Record aus Rastern (S9) | ebenso |
| ein Ziel `(:color … :wet …)` aus `Lage` und ein Wert `weiss` | `color` mischt, `wet` bleibt (S8) | `E-ZEICHNEN-08` |
| `(let [z (draw dreieck :fragment (fn [f i] (rgb 0.0 0.0 1.0)))]` `(draw dreieck :into z :fragment (fn [f i] weiss)))` | wie heute: `2x2[(1.0 1.0 1.0 1.0);(0.375 0.375 0.609375 0.609375)|(0.375 0.375 0.609375 0.609375);(0.0 0.0 0.0 0.0)]` | ebenso |

Im zweiten Programm ist das Feld `color` unter Antwort 1 genau das Raster, das `(draw dreieck2 :into z.color :fragment (fn [f i] weiss))` heute schon gibt. Die letzte Zeile rechnet das Modell schon heute; dort sagen beide Sätze dasselbe. In ihr mischt Weiß nur in die 6 von 16 Probepunkten, die Blau schon hat: 0.375 + 0.375 · 0.625 = 0.609375 in Blau und Deckung.

**Empfehlung: Antwort 1.** So bleibt [[DRAW-22]] („mit dem Inhalt von `z`“) wörtlich, und [[DRAW-37]] und [[DRAW-38]] sagen, was hineinkommt. Ein zweiter Durchgang ohne Tiefentest auf ein Ziel mit Tiefe, etwa eine Schrift über einer Szene, geht ohne Umweg. Ein Fehler bleibt, wo der Wert etwas hat, das das Ziel nicht hat. Neue Sätze, Regeln DRAW-91, DRAW-92 und DRAW-93:

> S8. Ist das Ziel aus `:into` ein Record aus Rastern, mischt `draw` jedes Feld des Werts von `:fragment` in das Feld des Ziels gleichen Namens, eine `Color` in das Feld `color`, und die übrigen Felder des Ziels bleiben, wie sie sind.

> S9. Ist das Ziel aus `:into` ein Record aus Rastern und fehlt ihm ein Feld, in das S8 mischt, oder hat es dieses mit einem anderen Typ, oder ist der Wert von `:fragment` weder ein Record noch eine `Color`, ist es `E-ZEICHNEN-08`.

> S10. Ist das Ziel aus `:into` kein Record, ist ein Wert von `:fragment`, der nicht den Typ seiner Texel hat, `E-ZEICHNEN-08`.

Mit `:depth true` gelten [[DRAW-47]] bis [[DRAW-51]] wie bisher; S8 sagt dann nur, was mit den Feldern außer `depth` geschieht. `draw-strokes` hat `:into` „wie `draw`“ ([[DRAW-54]]), also gelten S8 bis S10 auch dort. Unter Antwort 2 hieße der Satz statt S8 bis S10 „Mit `:into z` hat der Wert von `:fragment` genau die Felder von `z`, mit `:depth true` außer `depth`; sonst ist es `E-ZEICHNEN-08`.“

### F4 [[NR-04]] Ob `draw` in ein Raster mit drei Achsen zeichnet

**Was der Text sagt.** [[DRAW-21]] (N14): „`draw` ist ein eingebauter Operator: `(draw g …)` zeichnet das Mesh `g`, wie seine Kamera es sieht, in ein Raster und ergibt dieses Raster.“ [[CAM-06]] bildet einen Punkt der Welt auf x und y des Ziels ab; eine dritte Achse nennt kein Satz. Das Paket Zeichnen in 3D nennt Volumen unter dem, was nicht in es kommt.

| Programm | 1: ein Fehler | 2: jede Schicht dasselbe Bild |
| --- | --- | --- |
| `(draw dreieck :size (vox 2 2 1) :fragment (fn [f i] weiss))` | `E-ZEICHNEN-09` in Zeile 1 | `2x2x1[…]` mit dem Bild von `dreieck` |
| `(draw dreieck :into (generate (vox 2 2 2) (fn [p] (rgba 0.0 0.0 0.0 0.0))) :fragment (fn [f i] weiss))` | `E-ZEICHNEN-09` in Zeile 1 | zwei Schichten mit demselben Bild |
| `(draw dreieck :size (rel 1.0) :fragment (fn [f i] weiss))` | wie heute, `2x2[(1.0 1.0 1.0 1.0);…]` | ebenso |

**Empfehlung: Antwort 1.** Volumen kommen in ein eigenes Paket, und dort kann ein Satz sie erlauben, ohne dass ein Programm bricht. Antwort 2 wäre ein Satz für etwas, das kein Programm des Korpus will. Neuer Satz, Regel DRAW-94:

> S11. `draw` und `draw-strokes` zeichnen nur in ein Raster mit zwei Achsen; eine Größe mit drei Achsen hinter `:size` oder ein Ziel aus `:into` mit drei Achsen ist `E-ZEICHNEN-09`.

Der Befund steht in der Zeile des Aufrufs, wie `E-ZEICHNEN-02` ([[DRAW-23]]). Die Dimension steht beim Übersetzen fest, denn sie folgt aus dem Typ der Größe ([[RASTER-04]]).

### F5 [[NR-05]] Was eine andere Art zu mischen ist

**Was der Text sagt.** [[DRAW-43]] wie oben; ein anderes Keyword nennt der Satz nicht. Heute gibt `:blend 1.0` schon `E-TYP-09`, und `:blend (if c :add :over)` rechnet: Das Keyword darf im Lauf feststehen.

| Programm | 1: ein Fehler | 2: wie `:over` |
| --- | --- | --- |
| `(draw dreieck :blend :mix :fragment (fn [f i] weiss))` | `E-ZEICHNEN-10` in Zeile 1 | `2x2[(1.0 1.0 1.0 1.0);…]`, wie `:over` |
| `(let [c (< 1 0)] (draw dreieck :blend (if c :add :mix) :fragment (fn [f i] weiss)))` | `E-ZEICHNEN-10` in Zeile 1, auch wenn der Zweig nie läuft ([[ADR-0019]]) | wie `:over` |
| `(draw dreieck :blend (port a modus) :fragment (fn [f i] weiss))`, `a` sendet `:mix` | das `draw` scheitert in diesem Tick | wie `:over` |
| `(draw dreieck :blend :add :fragment (fn [f i] weiss))` | wie heute, auf einem leeren Ziel dasselbe wie `:over` | ebenso |

**Empfehlung: Antwort 1.** Unter Antwort 2 mischt ein Tippfehler still anders, als gemeint war. Neue Sätze, Regeln DRAW-95 und DRAW-96:

> S12. Zeigt der Text hinter `:blend` ein anderes Keyword als `:over`, `:add`, `:max` und `:replace`, ist es `E-ZEICHNEN-10`.

> S13. Ist das Keyword hinter `:blend` erst im Lauf ein anderes, scheitert der Aufruf in diesem Tick.

Ein Ausdruck, der scheitert, hat in diesem Tick keinen Wert, wie bei [[RASTER-24]]; was dann aussetzt, sagt `ne-abschluss.md` 5.2b. S12 und S13 gelten für `draw-strokes` mit ([[DRAW-54]]).

### F8 [[NR-80]] Was `:zero` bei einem Enum liest

**Was der Text sagt.** [[RASTER-44]] ([[ADR-0080]], Karte 6): „Außerhalb des Rasters liest `:zero` den neutralen Wert des Texel-Typs: 0 bei Zahlen, Vektoren und Farben, `false` bei `Bool`, bei einem Record jedes Feld so.“ Ein Enum ohne Payload ist ein Texel-Typ ([[RASTER-31]]). Seit dem Paket Zeichnen in 3D sagt [[DRAW-24]] ([[ADR-0094]], N17a): „Ein neues Ziel ist leer: jede Zahl 0, jedes `Bool` false, jede `Color` (0, 0, 0, 0), jedes Enum sein erster Fall.“ Das ist dieselbe Liste wie in [[RASTER-44]], mit dem Enum dazu. Die Notiz der Frage ist älter als [[DRAW-24]].

Mit `(defenum Ampel (Rot) (Gelb) (Gruen))`:

| Programm | 1: der erste Fall | 2: ein Fehler | 3: das Enum nennt ihn |
| --- | --- | --- | --- |
| `(texel (generate (vox 2 1 1) (fn [p] (Gelb))) (ivec3 -1 0 0) :edge :zero)` | `gpu[(Rot)]` | `E-GPU-16` in Zeile 2 | `E-GPU-16` in Zeile 2, außer `defenum` sagt `:zero (Gruen)`; dann `gpu[(Gruen)]` |
| dasselbe mit `:edge :clamp` | `gpu[(Gelb)]` | ebenso | ebenso |
| `(texel (generate (vox 2 1 1) (fn [p] 7)) (ivec3 -1 0 0) :edge :zero)` | wie heute, `gpu[0]` | ebenso | ebenso |

**Empfehlung: Antwort 1**, anders als die Notiz der Frage, die Antwort 2 empfiehlt. Die Notiz wandte gegen Antwort 1 ein, sie gebe der Reihenfolge der Fälle eine Bedeutung, die sie sonst nicht hat. Die hat sie seit [[DRAW-24]]: Ein leeres Ziel von `draw` beginnt mit dem ersten Fall. Unter Antwort 2 hätte dasselbe Enum zwei Vorstellungen von „leer“, eine beim Zeichnen und keine beim Lesen außerhalb. Kein Programm liest ein Raster aus Enums. Neuer Satz, Regel RASTER-69:

> S21. Außerhalb des Rasters liest `:zero` bei einem Enum seinen ersten Fall, wie er in `defenum` steht.

Bei einem Record mit einem Feld aus einem Enum gilt S21 für dieses Feld ([[RASTER-44]]: „bei einem Record jedes Feld so“). `E-GPU-16` käme nur unter Antwort 2 oder 3.

### F9 [[NR-82]] Was `:resize` an einer Zelle annehmen kann

**Was der Text sagt.** E17 Regel 10 (`korpus/befunde.md`, „E17 (vorläufig): Wenn sich die Gestalt eines Werts ändert“): „Größe eines Rasters wird umgerechnet (`Color` und Daten linear, `Int` und `Bool` nächster Nachbar; `:resize` an der Zelle ändert das, auch auf Neubeginn).“ ([[RASTER-59]]). [[RASTER-58]]: „Ändert sich die Größe eines Rasters in einer Zelle, liest jeder Texel der neuen Größe den alten Wert an seiner Lage `p.uv`: bei `Color` und den übrigen Zahlen mit `sample` und dem Filter aus N12, bei `Int`, `Bool` und Enums mit `:filter :nearest`, jeweils mit `:edge :clamp`.“ [[RASTER-61]]: „`sample` mit `:filter :nearest` liest je Richtung mit n Texeln den Texel ⌊u · n⌋, u · n in binary32 gerechnet.“ Einen Namen für den Filter aus [[RASTER-49]] hat `sample` nicht; `:filter :linear` hält heute am Kasten `raster-signatures` an. Wann sich die Größe ändert, sagt F11.

Die Zelle hält `2x1[0.25;0.75]`, und die Bezugsgröße ihrer Island wird von 2 × 1 zu 4 × 1. Startwert ist `(generate (rel 1.0) (fn [p] p.uv.x))`:

| `prev` | 1: `:linear`, `:nearest`, `:reset` | 1′ (Empfehlung): `:nearest`, `:reset` | 2: eine Funktion | 3: nur `:reset` |
| --- | --- | --- | --- | --- |
| `(prev s start)` | `4x1[0.25;0.375;0.625;0.75]` ([[RASTER-58]]) | ebenso | ebenso | ebenso |
| `(prev s start :resize :nearest)` | `4x1[0.25;0.25;0.75;0.75]` | ebenso | `E-GROESSE-03`; geschrieben wird eine Funktion | `E-GROESSE-03` |
| `(prev s start :resize :reset)` | `4x1[0.125;0.375;0.625;0.875]`: der Startwert in der neuen Größe | ebenso | eine Funktion, die das tut | ebenso |
| `(prev s start :resize :linear)` | wie ohne `:resize` | `E-GROESSE-03` | `E-GROESSE-03` | `E-GROESSE-03` |
| `(prev s 0.0 :resize :nearest)` | `E-GROESSE-03`: kein Raster in der Zelle | ebenso | ebenso | ebenso |

Hält die Zelle ein Raster aus `Int`, ändert `:resize :nearest` nichts: Es rechnet schon so um. Bleibt die Größe gleich, ändert `:resize` nichts: `(let [s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize :nearest)] s)` gibt bei 2 × 1 `2x1[0.25;0.75]`, wie ohne.

**Empfehlung: Antwort 1′.** Sie nimmt das Wort, das `sample` schon hat ([[RASTER-61]]), und „auch auf Neubeginn“ wird `:reset`. Anders als die Notiz der Frage lasse ich `:linear` weg: Es ist die Vorgabe für `Color` und Zahlen, bei `Int`, `Bool` und Enums gäbe es `E-GPU-14` ([[GPU-40]]), und `sample` kennt das Wort nicht; käme es dort, kann es hier folgen. Eine Funktion (2) wäre ein Delegate an einer Zelle, mit eigenen Sätzen zu Reinheit und Ebene. Neue Sätze, Regeln RASTER-70 bis RASTER-73:

> S22. `(prev e start :resize r)` nennt, wie die Zelle umrechnet, wenn sich die Größe eines Rasters in ihr ändert: `r` ist `:nearest` oder `:reset`.

> S23. Mit `:resize :nearest` liest jeder Texel der neuen Größe den alten Wert an seiner Lage `p.uv` mit `:filter :nearest` und `:edge :clamp`.

> S24. Mit `:resize :reset` liest `prev` nach einer Änderung der Größe seinen Startwert, wie beim ersten Mal.

> S25. Ein anderer Wert hinter `:resize` ist `E-GROESSE-03`, ebenso `:resize` an einer Zelle, in der kein Raster liegt.

Hält die Zelle einen Record mit mehreren Rastern, wie `fluid` in `17-rauch`, gilt `:resize` für jedes ([[RASTER-08]]). `:resize :reset` beginnt nur diese Zelle neu, nicht ihren Kontext wie `reset-when`.

### F10 [[NR-83]] `sample` mit Filter auf einem Typ mit eigener `Lerp`-Instanz

**Was der Text sagt.** E9 Regel 14 und [[RASTER-08]] wie oben, unter „Wurzeln und Konflikte“. [[RASTER-47]]: „`sample` filtert nur komponentenweise mischbare Typen, liest die Grundstufe; Mips nur mit `(mips a)`.“ [[RASTER-49]] sagt, wie: „gemischt werden die Texel i und i + 1 als `a · (1 − f) + b · f`, alles in binary32“. [[GPU-40]], mit dem Code `E-GPU-14`: „Ein `sample` mit Filter auf einem Raster aus `Int`, `Bool` oder einem Enum ist ein Fehler.“ Die Zeile von kern 9.2 nennt nur diese. [[FADE-19]]: „Die Bibliothek hat das Interface `Lerp` aus kern 2 Nr. 6 mit einer Instanz für `Float`.“ [[LIB-40]]: „Die Bibliothek hat Instanzen von `Lerp` für `Vec2`, `Vec3` und `Color`, die je Komponente rechnen wie die für `Float`.“ Eine eigene Instanz kann ein Programm also für einen eigenen Record schreiben, und für `Int`, `Bool` oder ein Enum, für die die Bibliothek keine hat ([[IFACE-05]] verbietet nur eine zweite); bei den drei gilt [[GPU-40]] weiter. Offen ist also der Record.

Ein Farbton, der über 1 auf 0 zurückspringt; die eigene Instanz nimmt hier der Kürze halber den näheren Wert:

```fuga
(defrecord Ton (h Float) (s Float))
(instance Lerp Ton (lerp [a b w] (if (< w 0.5) a b)))
(let [r (generate (rel 1.0) (fn [p] (Ton :h (if (< p.uv.x 0.5) 0.9 0.1) :s 1.0)))]
  (sample r (vec2 0.5 0.5)))
```

Bei 2 × 1 liegt (0.5, 0.5) genau zwischen den beiden Texeln, f = 0.5 in x und f = 0 in y:

| | Antwort | Wert | Befund |
| --- | --- | --- | --- |
| 1 | ein Fehler wie bei `Int` | keiner | `E-GPU-14` in Zeile 4; mit `:filter :nearest` geht es |
| 2 (Empfehlung) | Feld für Feld, die Instanz gilt nicht | `gpu[(Ton :h 0.5 :s 1.0)]` | `W-HINWEIS-17` in Zeile 4 |
| 3 | mit `lerp` der Instanz, je Richtung wie [[RASTER-49]] | `gpu[(Ton :h 0.1 :s 1.0)]`: in x `(lerp t0 t1 0.5)`, in y `(lerp x x 0.0)` | ein Hinweis in Zeile 4 |

Ohne `instance` gibt dasselbe Programm unter jeder Antwort `gpu[(Ton :h 0.5 :s 1.0)]` ohne Befund. Mit `(derive Lerp Ton)` statt `instance` ebenso: [[IFACE-07]] sagt „`derive` ist eine Umschreibung auf `instance`, feldweise, …“, und feldweise filtert auch `sample`. `17-rauch` ändert sich unter keiner Antwort: Sein `advect` filtert über `(Volume t)` mit `:where [(Lerp t)]`, und `main` ruft es mit `Vec3` und `Float` ([[LIB-40]], [[FADE-19]]).

**Empfehlung: Antwort 2**, anders als die Notiz der Frage, die Antwort 1 empfiehlt. [[RASTER-08]] rechnet jede Rechnung über einem Raster aus Records Feld für Feld, und [[RASTER-47]] sagt, `sample` filtert „komponentenweise“; Antwort 2 nimmt beide wörtlich. E9 sagt bei `Int`, `Bool` und Enums, was man stattdessen schreibt, und kern 9.2 macht nur daraus einen Fehler; bei der eigenen Instanz sagt E9 „Meldung“. Der Hinweis sagt, was ein Mensch übersehen kann: dass seine Instanz hier nicht gilt. Wer sie will, liest die vier Texel mit `texel` und mischt selbst. Antwort 1 wäre die strengere; sie bricht kein Programm, lässt aber [[RASTER-08]] eine Ausnahme. Antwort 3 wäre die bequemere; sie ließe auf der GPU je Texel eine Funktion des Programms laufen, wo sonst die Hardware filtert, und machte von [[RASTER-08]] und [[RASTER-47]] eine Ausnahme. Neue Sätze, Regeln RASTER-74 und RASTER-75:

> S26. Ein `sample` mit Filter auf einem Raster aus Records, für deren Typ das Programm mit `instance`, nicht mit `derive`, eine Instanz von `Lerp` schreibt, filtert Feld für Feld wie jedes andere und übergeht die Instanz.

> S27. Ein solches `sample` gibt den Hinweis `W-HINWEIS-17`.

Antwort 2 der Notiz nennt den Befund eine Warnung; ein Code mit `W` ist eine Warnung oder ein Hinweis (Glossar „Befund“), und ich nehme die Art `HINWEIS`, weil das Programm nichts falsch macht. Unter Antwort 1 hieße der Satz „Ein `sample` mit Filter auf einem Raster aus Records, für deren Typ das Programm mit `instance`, nicht mit `derive`, eine Instanz von `Lerp` schreibt, ist `E-GPU-14`.“, unter Antwort 3 „…mischt mit `lerp` dieser Instanz, je Richtung in der Folge von [[RASTER-49]].“ Dasselbe gilt dann beim Umrechnen einer Zelle ([[RASTER-58]]), das mit `sample` liest.

### F11 [[NR-84]] Wann sich die Größe eines Rasters in einer Zelle ändert

**Was der Text sagt.** [[RASTER-57]]: „Zustand pro Pixel ist `prev` auf dem ganzen Raster; bei Größenänderung wird umgerechnet.“ [[RASTER-58]] wie unter F9. [[RASTER-60]]: „Die Größe eines Rasters wird auch ohne Swap umgerechnet, wenn sich die Bezugsgröße ändert.“ [[RASTER-24]]: „Sind zwei Größen erst zur Laufzeit verschieden, scheitert der Ausdruck in diesem Tick.“ [[RASTER-25]]: „Größen müssen gleich sein; kein verstecktes Umrechnen.“ E17, „Vorgaben an spätere Gruppen“: „Dynamische Auflösung unter Last (Programm 37) darf keine Zellen anfassen, nur Passes ohne Zustand, weil wiederholtes Umrechnen unscharf macht.“

In den Programmen wechselt `k` im zweiten Tick von 0.5 auf 1.0, bei einer Bezugsgröße von 4 × 1:

| Programm | 1: es nimmt die Größe an, auf die es trifft | 2: nur mit der Bezugsgröße | 3: die Größe seines Startwerts, in jedem Tick |
| --- | --- | --- | --- |
| A: `(let [ganz 1.0 k (prev ganz 0.5) s (prev s (generate (rel 0.5) (fn [p] 1.0)))] (+ s (generate (rel k) (fn [p] 0.0))))` | `2x1[1.0;1.0]`, `4x1[1.0;1.0;1.0;1.0]` | `2x1[1.0;1.0]`, dann scheitert der Ausdruck | `2x1[1.0;1.0]`, dann scheitert der Ausdruck |
| B: wie A, aber `s (prev s (generate (rel k) (fn [p] p.uv.x)))` | `2x1[0.25;0.75]`, `4x1[0.25;0.375;0.625;0.75]` | `2x1[0.25;0.75]`, dann scheitert der Ausdruck | `2x1[0.25;0.75]`, `4x1[0.25;0.375;0.625;0.75]` |
| C: `(let [s (prev s (generate (rel 1.0) (fn [p] p.uv.x)))] (+ s (generate (rel 1.0) (fn [p] 0.0))))`, und der Ausgang wächst von 2 × 1 auf 4 × 1 | `2x1[0.25;0.75]`, `4x1[0.25;0.375;0.625;0.75]` | ebenso | ebenso |

Programm C ist der Fall, den [[RASTER-60]] meint; dort sagen alle drei dasselbe. A und B ändern eine Größe im Text, wie `37-last` es mit `(rel (snap q [0.5 0.75 1.0]))` tut.

**Empfehlung: Antwort 2.** Sie lässt [[RASTER-24]] und [[RASTER-25]] für jede Größe gelten, die der Text ändert, und [[RASTER-60]] für eine neue Bezugsgröße. Sie hält die Vorgabe aus E17: Eine Auflösung, die unter Last wechselt, fasst keine Zelle an; wer das versucht, bekommt einen Ausdruck, der scheitert, statt eines Bildes, das mit jedem Wechsel unschärfer wird. Antwort 1 ließe zwei Größen, die nicht zusammenpassen, je nach Herkunft einmal scheitern und einmal umrechnen, versteckt gegen [[RASTER-25]]. Antwort 3 rechnet einen Startwert in jedem Tick, der nach [[PREV-01]] nur beim ersten Mal gilt. Für die neue Größe unter Antwort 2 siehe „Wurzeln und Konflikte“. Neue Sätze, Regeln RASTER-76 und RASTER-77:

> S28. Ohne Swap ändert sich die Größe eines Rasters in einer Zelle nur, wenn sich die Bezugsgröße ihrer Island ändert.

> S29. Dann liest `prev` in diesem Tick jedes Raster der Zelle in der Größe, die es im Startwert in diesem Tick hätte.

Hat das Raster im Startwert eine Größe, die nicht an der Bezugsgröße hängt, etwa `(vox 96 96 96)` in `17-rauch` oder `(pixels 640 360)`, ändert S29 nichts. Unter Antwort 1 hieße der Satz „Trifft ein Raster aus einer Zelle in einem Texel-Operator auf eines derselben Dimension und anderer Größe, nimmt es dessen Größe an.“, unter Antwort 3 „In jedem Tick hat ein Raster in einer Zelle die Größe, die es im Startwert in diesem Tick hätte.“

## Neue Codes

- `E-ZEICHNEN-08`: Der Wert von `:fragment` passt nicht zum Ziel: ein Feld, das kein Raster trägt (S3), ein Feld `depth` oder ein Wert ohne Namen mit `:depth true` (S4, S5), ein Feld, das das Ziel aus `:into` nicht hat oder anders hat, ein Wert, der weder Record noch `Color` ist, auf einem Record aus Rastern, oder ein Wert, der nicht zu einem Ziel ohne Felder passt (S9, S10). Unter Antwort B von F1 Teil 4 auch ein Wert von `:fragment` an `draw-strokes`, der keine `Color` ist.
- `E-ZEICHNEN-09`: `draw` oder `draw-strokes` in ein Raster mit drei Achsen (S11).
- `E-ZEICHNEN-10`: ein anderes Keyword hinter `:blend` (S12).
- `E-GROESSE-03`: ein anderer Wert hinter `:resize`, oder `:resize` an einer Zelle ohne Raster (S25).
- `W-HINWEIS-17`: `sample` mit Filter übergeht eine eigene Instanz von `Lerp` (S27).

`E-GPU-16` käme nur unter Antwort 2 oder 3 von F8. `E-ZEICHNEN-04`, `E-GROESSE-02` und `E-TYP-09` gibt es schon. Die Meldungen sagen, wie es richtig heißt: etwa bei `E-ZEICHNEN-10` „`:mix` ist keine Art zu mischen; es gibt `:over`, `:add`, `:max` und `:replace`“, bei `E-TYP-09` in F7 „eine Größe schreibt sich `(pixels 640 360)`“.

## Was der Bau braucht

- Ein Raster aus Records oder aus Fällen eines Enums kann `generate` im Modell heute nicht rechnen; es hält am Kasten `raster-signatures` an. Die Beispiele zu F8 und F10 erreichen ihn. Der Bau rechnet sie, soweit [[RASTER-08]] und [[RASTER-50]] es sagen, sonst nennen ihre Beispiele den Kasten, und das steht dann als Abweichung in der Entscheidung.
- Eine Instanz, die ein Programm selbst für `Lerp` schreibt, kennt das Modell nicht (Kasten `library`, [[FADE-19]]). F10 braucht nur zu wissen, dass es sie gibt, nicht, was sie rechnet.
- Ein Lauf des Modells hat eine Bezugsgröße, die sich nicht ändert. F9 und F11 zeigen das Umrechnen deshalb an der Funktion, wie [[RASTER-58]] es tut, und an Programmen, deren Größe sich im Text ändert.
- F6 misst an der Island, die ruft. Das Modell kennt Bezugsgrößen nur von `main`; an einer anderen Island, die ein `(rel k)` oder `draw` erreicht, hält es am Kasten `island-rasters` an, und dort bleibt es.
- Ein Ausdruck, der scheitert, ist im Modell der Kasten `failure`; die Beispiele zu F5 und F11, die scheitern, nennen ihn.
- Die 20 Beispiele, die heute an einer der elf Fragen anhalten, in den Notizen der Fragen und in [[DRAW-22]], [[DRAW-38]], [[DRAW-43]], [[DRAW-50]], [[RASTER-58]], [[RASTER-59]] und [[RASTER-60]], bekommen ihr Ergebnis. Der Code, der dort anhält, steht in [[DRAW-22]], [[DRAW-38]], [[DRAW-45]], [[RASTER-04]], [[RASTER-17]], [[RASTER-24]] und [[67-rasters]].
- Unter F7 A schreiben die Beispiele in [[RASTER-16]] und [[ISLAND-12]] `:size (pixels 640 360)`, wo sie heute `:size [640 360]` schreiben, und ein neues Beispiel zeigt `E-TYP-09` für die Liste. Das ändert Beispiele entschiedener Regeln und steht dann als Abweichung in der Entscheidung. `korpus/neu/15-strich-leben.fuga` und `korpus/projekt/lib/pinsel.fuga` halten dann an anderen Kästen an, nicht mehr an [[NR-01]] und [[NR-06]].

## Belege

- Gelesen: die elf Fragen in `docs/spec/`; [[ADR-0058]], [[ADR-0079]], [[ADR-0080]], [[ADR-0092]], [[ADR-0094]] (Entscheidung, Karten, Nachträge); die Regeln [[DRAW-21]] bis [[DRAW-24]], [[DRAW-37]] bis [[DRAW-51]], [[DRAW-54]] bis [[DRAW-59]], [[DRAW-69]], [[DRAW-72]], [[RASTER-04]], [[RASTER-08]] bis [[RASTER-12]], [[RASTER-15]] bis [[RASTER-25]], [[RASTER-31]], [[RASTER-32]], [[RASTER-42]] bis [[RASTER-50]], [[RASTER-57]] bis [[RASTER-61]], [[GPU-07]], [[GPU-16]], [[GPU-17]], [[GPU-23]], [[GPU-24]], [[GPU-29]], [[GPU-40]], [[CAM-06]], [[CAM-08]], [[COLL-05]], [[FADE-19]], [[LIB-40]], [[IFACE-03]], [[PREV-01]], [[PREV-06]], [[PURE-13]], [[TYPE-04]] und die Zusagen [[ZS-10]], [[ZS-20]] bis [[ZS-26]]; `kern.md` 6 und 9.2; E9, E10, E12 und E17 in `korpus/befunde.md`; das Dokument `zeichnen-in-3d.md`.
- Korpus: `python model/spec.py run` an `korpus/neu/15-strich-leben.fuga` (hält an [[NR-01]] in Zeile 116), `korpus/projekt/lib/pinsel.fuga` (an [[NR-06]] in Zeile 13), `korpus/15-strich-leben.fuga` (an [[NR-01]] in Zeile 115), `korpus/projekt/tests/szenen.fuga` (an `library`, `Operator Test`), `korpus/neu/17-rauch.fuga`, `korpus/38-ausfall.fuga` und `korpus/07-szenen.fuga` (an keiner der elf). Die übrigen Stellen am Text, mit der Suche oben: `draw-strokes` in `01-julia`, `07-szenen`, `15-strich-leben` (alt und neu), `38-ausfall`, `SZ-16`, `pinsel` und den Fehlerkorpus-Dateien `F05` und `F17`, nie in einem GPU-Körper; ein `prev` über einem Raster in `19-fehler`, `29-springen`, `20a`, `20b`, `38-ausfall`, `40-modell`, `16-abend` (alt und neu), `F07`, `SZ-04` (Modul), `SZ-05`, `SZ-06`, `SZ-07`, `projekt/lib/fx` und, über einen Record, `06-reaktion`, `SZ-09` und `17-rauch` (alt und neu).
- Am Modell auf c2fef68 gerechnet, mit `picture` aus [[76-camera]] bei 2 × 2: das Bild von `dreieck` und `dreieck2` in Weiß; F1 Teil 1 an Nachbarn, die die Zahl in ein Feld eines Records legen und es herauslesen, `(let [r (draw dreieck :fragment (fn [f i] (V :v 1.0)))] r.v)`, ebenso für `Vec2` und für `Int` mit `:blend :replace` und mit `:over` (`E-ZEICHNEN-03`); F1 Teil 3 mit dem Feld `tiefe`; F1 Teil 4 der Strich mit `:fragment` `(rgb 0.5 0.5 0.5)`, dessen Kanal r die Nässe ist (0.25), und mit `(rgb 0.0 1.0 0.0)`; F3 der erste Durchgang mit Tiefe und `(draw dreieck2 :into z.color …)`; F9 und F11 mit `resized` aus [[RASTER-58]] (`2x1[0.25;0.75]` und `2x1[1.0;1.0]` auf 4 × 1) und `(generate (rel 1.0) (fn [p] p.uv.x))` bei 4 × 1; F10 `(sample … (vec2 0.5 0.5))` über `0.9` und `0.1` bei 2 × 1 (0.5, auch in binary32 genau). Von Hand: F8, die Werte unter den Antworten, die das Modell nicht rechnet, und F10 unter Antwort 3.
- Die Nummern DRAW-84 bis DRAW-96 und RASTER-62 bis RASTER-77 sind die nächsten freien auf `main` bei c2fef68 und in keinem offenen Zweig vergeben (Pull Request 319 nimmt PREV-13). Die Codes `E-ZEICHNEN-08` bis `E-ZEICHNEN-10`, `E-GROESSE-03`, `E-GPU-16` und `W-HINWEIS-17` sind frei. ADR-0099 nimmt Ports und Controls (Pull Request 319), ADR-0100 Typen-Restcodes (Pull Request 316), ADR-0101 bis ADR-0103 die Arbeit an den Prüfzeiten (Pull Requests 321, 333 und 335, Issue #320); dieses Paket nimmt ADR-0104.

## Was nicht in dieses Paket kommt

- Volumen als Ziel von `draw` (F4 hält es offen), ein Wert, der die Tiefe selbst setzt (F1 Teil 3), Records in Records als Felder eines Ziels (F1 Teil 2): je ein späteres Paket, wenn ein Programm es braucht.
- Was `sample` von einem Typparameter verlangt, etwa in `17-rauch`: Unter F10 Antwort 2 braucht es kein `Lerp`; ob ein generischer `sample` auf `Int` zur Definition oder zum Aufruf ein Fehler ist, sagt [[GPU-40]] für Typparameter nicht. Das ist eine eigene Frage, wenn der Bau sie braucht.
- `Test`, `VideoFormat`, `LedWall` und `pixels-of` gehören der Bibliothek.
- [[NR-13]], [[NR-77]], [[NR-78]], [[NR-81]], [[NR-85]] und [[NR-100]] warten auf die Spikes.

## Was danach passiert

Wenn du bereit bist, kommen die drei Karten, eine nach der anderen: F1 Teil 4, F6, F7. Danach baue ich den Pull Request, wenn du es sagst: die Entscheidung ADR-0104, die Regeln mit ihren Beispielen, den Code, die elf Fragen `answered`. Entschieden ist es mit deinem „merge PR …“ für diesen Pull Request.
