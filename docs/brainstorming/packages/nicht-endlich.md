# NaN und Unendlich: Fragen zum Entscheiden

Paket NaN und Unendlich, [Issue #655](https://github.com/fugator/fugator/issues/655). Stand vor der ersten Karte: 24.12.2026, geprüft an 1c807df9, dem Stand des gemeinsamen Laufs in PR 706, der als Nächstes auf `main` kommt (`main` steht bei 4aa9d4c). Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Was mit einer Zahl geschieht, die keine endliche Zahl ist, hast du am 2. Dezember entschieden (`ne-abschluss.md` 6.5): Im Tick rechnet sie weiter, in keiner Zelle bleibt sie stehen. Dieses Paket fragt das nicht noch einmal. Es macht daraus Regeln, die das Modell rechnet.
2. Bis heute hält das Modell an, sobald irgendwo NaN oder Unendlich herauskommt. Mit dem Bau läuft dein Beispiel durch: In Tick 30 kommt `inf` heraus, in Tick 31 geht es mit -1.0 weiter.
3. **Eine Karte** ist offen (W1): Nimmt eine Zelle einen Wert nicht an, was sieht man in *diesem* Tick, den kaputten Wert oder den alten? Dreht jemand eine Rückkopplung zu weit auf, wird das Bild unter der einen Antwort schwarz und bleibt unter der anderen hell stehen. Ich empfehle: Man sieht den alten Wert.
4. An acht weiteren Stellen passen entschiedene Texte nicht ganz zusammen (W2 bis W9). Dort liefe kein Programm des Korpus und kein Szenario je nach Antwort anders, also bekommen sie keine Karte; du entscheidest sie mit dem Merge.
5. Neu zu schreiben sind nur vier Dinge: `is-nan`, `finite?`, `(finite x ersatz)` und `:nan-guard false` an einer Island. Alles andere geschieht von selbst.
6. Zähler, Meldung und Marke für nicht angenommene Werte bleiben draußen: Das Modell gibt Werte aus und keine Meldungen. Sie bleiben entschieden und stehen im Kasten `warnings`.

## Auf einen Blick

| | Punkt | Empfehlung | Karte |
| --- | --- | --- | --- |
| W1 | Was man im selben Tick sieht, wenn eine Zelle einen Wert nicht annimmt | was die Zelle behält | **1** |
| W2 | Eine Zelle, die noch nie etwas Endliches hatte | es gilt, was beim ersten Mal gilt: der Startwert | keine |
| W3 | Eine Liste oder ein Record an einem Port, ein Teil davon ist nicht endlich | nur dieser Teil behält seinen alten Wert, wie in einer Zelle | keine |
| W4 | Regeln und eine Zusage, die „der vorige Wert“ sagen | der Schutz ist die Ausnahme; die Zusage zu `prev` spricht nur noch über endliche Werte | keine |
| W5 | Ein Drehbuch mit einem Wert, der nicht endlich ist | das Werkzeug lehnt es ab | keine |
| W6 | Funktionen, die von IEEE 754 abweichen | die entschiedenen Regeln der Funktionen gelten weiter | keine |
| W7 | `debounce` und der Wert, mit dem es vergleicht | er zählt, wie er war, wie bei `changed?` | keine |
| W8 | Ein Swap, der den Schutz einschaltet | was nicht endlich ist, zählt als nie angenommen, ohne Bestätigung | keine |
| W9 | Der Schutz bei Klang, wo jedes Sample ein Tick ist | je Sample; wie die Engine das in Blöcken schafft, ist ihre Sache | keine |
| P1 | Rechnen im Tick | wie entschieden, nach IEEE 754 | keine |
| P2 | `is-nan`, `finite?`, `finite` | für Zahlen, Vektoren, Farben und je Texel | keine |
| P3 | Was die Funktionen an NaN und Unendlich geben | was IEEE 754 empfiehlt | keine |
| P4 | Vergleichen, kleinstes und größtes Element | NaN ist auch in einer Liste nie gleich; `max-of` lässt es weg wie `max` | keine |
| P5 | Was eine Zelle nimmt | wie entschieden; dazu, wo der alte Wert eines Teils steht | keine |
| P6 | Ein unendliches Literal als Startwert | wie entschieden, `E-ZUSTAND-03` | keine |
| P7 | Operatoren mit einer Zeit | eine Zeit, die NaN ist, zählt als 0 | keine |
| P8 | `:nan-guard` | der Name bleibt, nur an der Island, nicht an einer Zelle | keine |
| P9 | Zeichnen | ein Dreieck oder Strich mit einer Ecke, die nicht endlich ist, deckt nichts | keine |
| P10 | `fit-curve` mit kaputten oder fast gleichen Punkten | die Punkte zählen nicht; Breiten statt NaN | keine |
| P11 | Eine neue Zusage | nach keinem Tick steht etwas nicht Endliches in einer Zelle | keine |

## Worum es geht

**Umfang.** Punkt 1 deiner Liste vom 24.12.2026, 14:24:17 UTC: „NaN und Unendlich: ne-abschluss.md 6.5 (entschieden 02.12.2026) in Regeln und Modell bringen, danach in die Engine.“ Dieses Paket ist der erste Teil. Die Engine folgt mit den Issues #656 (CPU) und #657 (GPU).

**Stand.** „Heute“ heißt: das Urteil des Modells bei 1c807df9. An jeder Rechnung, die NaN oder Unendlich ergibt, hält es am Kasten `non-finite` an; 41 Beispiele der Regeln zeigen das. Die Ergebnisse unten hat ein Wegwerf-Versuch gerechnet, der die Sätze über das Modell legt; er liegt nicht im Repository und ist kein Teil des Baus. Mit ihm habe ich auch in jedem Beispiel, das heute einen Wert hat, jede `Float` durch NaN, Unendlich und minus Unendlich ersetzt, 14 625 Programme. So habe ich die Stellen gefunden, an denen ein Satz fehlt; wo das Ergebnis des Versuchs auf keinem Satz ruht, steht hier ein neuer. **Von Hand** gerechnet sind die Zeilen, die mit ✋ enden, dazu alles, was der Prüfer meldet.

**So liest du es.** `inf` ist Unendlich, `-inf` minus Unendlich, wie `str` sie schreibt ([[TEXT-11]]); ein Beispiel schreibt sie unter `value=` ebenso. „6.5“ ist der Abschnitt in `ne-abschluss.md`. Sätze in „…“ mit einer Stelle dahinter sind entschiedener Text, wörtlich. Die Sätze, die Regeln würden, heißen N1 bis N51. Alle Tabellen gelten unter der Empfehlung zu Karte 1; was unter der anderen Antwort anders wäre, steht in W1.

**Zusagen.** [[ZS-10]] (Noch einmal gleich) hält: Der Schutz ist eine Funktion des neuen und des alten Werts, und N19 nimmt den Bits eines NaN, was zwei Prozessoren verschieden setzen könnten. [[ZS-30]] (Gehalten gleich) hält: Verglichen wird bitweise, und jedes NaN hat dieselben Bits; stehen bleibt dabei, was der Ausdruck gab, nicht, was ein Name unter Antwort B zeigt. [[ZS-24]] (`prev` verschiebt um einen Tick) hält nicht mehr, wie es dasteht; das ist W4. [[ZS-20]] bis [[ZS-23]] und `ZS-31` halten: In der Hülle steht dasselbe Programm mit denselben Zellen, und ein `every-when` gibt den Wert, den sein Körper gerade gerechnet hat, wie er ist (W1). Zum Swap ([[ZS-26]] bis [[ZS-28]]) sagt W8 etwas. [[ZS-25]] (keine Nachricht geht verloren) hält: Eine Nachricht, die nicht gesendet wird, ist keine (N10). [[ZS-29]] (Wiederaufnahme) hält, weil ein Snapshot die Bits sichert, wie sie in den Zellen stehen, und keine Zelle beim Lesen noch einmal prüft. [[ZS-19]] und [[AN-03]] sind nicht berührt; dass WGSL über NaN nichts zusagt, gehört zu #657. Mit dem Bau wird der Pull Request Klasse C, weil Programme, die heute anhalten, ein Ergebnis bekommen; heute ist er Klasse A.

## Einteilung: welche Punkte eine Karte bekommen

Eine Karte bekommt ein Punkt, wenn man seine Antwort beim Schreiben oder auf der Bühne merkt, gezeigt an einem Programm eines Szenarios oder des Korpus ([[ADR-0079]] Satz 1). Gesucht habe ich in allen Programmen unter `docs/brainstorming/korpus/` samt `neu/` und `projekt/` und in den Szenarien `docs/product/SZ-*.md`:

| Wo es vorkommen kann | Was geschieht | Folge |
| --- | --- | --- |
| [[SZ-04]], die Rückkopplung am Beamer: „ein Texel wird NaN“ | das Szenario erwartet: „der Texel behält seinen alten Wert“ | **Karte 1**: Unter A ist der Punkt in diesem Bild schwarz, unter B hat er seine alte Farbe |
| `26-schwarm`: `(normalize d)` mit `d` gleich 0, wenn ein Finger genau auf einem Boid liegt | `vel` und `pos` dieses Boids werden NaN | **Karte 1**: Unter A verschwindet er, solange der Finger dort liegt, unter B bleibt er stehen |
| `19-fehler`, Fall 3: `(select (is-nan x) (rgb 0 0 0) x)` in einer Rückkopplung | der Texel wird schwarz | bleibt so: „E8 und Korpus `19`, Fall 3, bleiben gültig.“ (6.5); das `select` steht vor der Zelle, der Schutz greift nie |
| [[SZ-05]]: `(/ 10.0 abstand)` mit `abstand` 0.0 | 5.0, 5.0, `inf`, `inf` | es steht in keiner Zelle |
| die Ports, die eine Liste oder einen Record senden (`01`, `04`, `15`, `16`, `33`, `34`, `36`, `38`, [[SZ-07]], [[SZ-11]], [[SZ-16]], [[SZ-17]]) | die Zahlen kommen vom Stift, aus der Kamera oder aus Rechnungen mit einer Grenze, etwa `(max 0.0001 (length d))` in `33` | nichts davon wird NaN; Geräte liefern es nicht ([[DEVICE-41]]) |
| `18` und [[SZ-02]]: `(min 1.0 (+ (prev lvl 0.0) (/ dt attack)))` mit `attack` 0; [[SZ-08]]: `(clamp (/ x o) 0.0 1.0)` mit einer Überlappung `o` von 0 | die Division gibt Unendlich oder, bei `x` 0.0, NaN; `min` und `clamp` machen 1.0 oder 0.0 daraus | entschieden ([[LIB-14]], [[LIB-16]]); in die Zelle geht nur eine endliche Zahl |
| `08`, `16`, `18`, `28`, `32` und [[SZ-07]] mit `smooth`, `14` und `18` mit `history`, `03` mit `retain`, `19` mit `debounce` | was hineingeht, kommt von Geräten, Controls oder Rechnungen ohne Division | nichts davon wird NaN |

`:nan-guard` schreibt kein Programm, und `every-when` steht nur in [[SZ-01]] und [[SZ-02]], ohne eine Division darin. Darum bekommt nur W1 eine Karte (Satz 1 und 4). W2 bis W9 stehen für sich, weil dort entschiedene Texte aufeinandertreffen. Willst du zu einem von ihnen auch eine Karte, bekommt er eine (Satz 5); am ehesten lohnt sie sich bei W3.

## Wurzeln und Konflikte

Die Wurzel des Pakets ist entschieden: „NaN und Unendlich gibt es damit nur innerhalb eines Ticks.“ (6.5 Punkt 2). An ihr hängt alles andere. Neun Stellen brauchen trotzdem deinen Blick.

### W1 Was man im selben Tick sieht (Karte 1)

**Der Konflikt.** Die Zelle behält ihren alten Wert, das ist entschieden. Aber wer im selben Tick den *Namen* liest, etwa um ihn zu zeichnen, was bekommt der? 6.5 sagt beides.

Für den alten Wert spricht die Tabelle der Fälle: „Der Texel behält für diesen Tick seinen alten Wert; nichts breitet sich aus“ (Fall 1), „Das Partikel bleibt für diesen Tick, wo es war“ (Fall 4). Die Grenzen sagen vom Partikel, es „bleibt dort stehen, solange die Rechnung dort NaN ergibt“, und nennen für „Innerhalb eines Ticks schützt nichts“ nur dieses Beispiel: „Ein NaN-Texel aus einer Rechnung ohne Zustand, der im selben Tick durch einen Bloom läuft“. Punkt 8 rechnet bei der GPU „bei Zustand in place nur ein Schreiben, das ausbleibt“; wer danach aus demselben Speicher zeichnet, sieht den alten Wert.

Für den kaputten Wert spricht Punkt 3, der nur vom „Ende des Ticks“ redet, eben dieser Satz „Innerhalb eines Ticks schützt nichts“, wenn man ihn ohne sein Beispiel liest, und die Regel, von der der Schutz abstammt: Scheitert ein Ausdruck, bekommen seine Leser in diesem Tick gar nichts, auch nicht den alten Wert.

**Die Antworten.**

- **A: Der Schutz gilt erst ab dem nächsten Tick.** Ein Name hat in jedem Tick den Wert, den sein Ausdruck gibt, auch wenn seine Zelle ihn nicht annimmt.
- **B: Der Name gibt, was seine Zelle behält.** Wer `x` liest, liest schon in diesem Tick den alten Wert.

Unter B kommen zwei Sätze dazu, unter A keiner:

> N1: Hat ein Name, auf den ein `prev` zurückblickt, in einem Tick einen Wert, ist es der, den seine Zelle danach hält.
>
> N2: Hält die Zelle für den Wert oder einen Teil davon danach nichts, gibt der Name dort den neuen Wert, wie er ist.

N1 gilt für jeden solchen Namen: in einem `let`, als Parameter eines `defop`, als Binder eines `for-each`, auch wenn der `prev` nur ein Feld nennt wie in `(prev s.pos …)`. `hold-when` steht für ein `let` mit einem `prev` ([[REWRITE-03]]), also gibt es ebenfalls den gehaltenen Wert. Scheitert ein Ausdruck, hat der Name in diesem Tick unter beiden Antworten keinen Wert (`FAIL-07`).

| Auf der Bühne | A | B |
| --- | --- | --- |
| [[SZ-04]]: Ein Texel der Rückkopplung wird in einem Bild NaN | ein schwarzer Punkt in diesem Bild; bleibt die Ursache, bleibt er schwarz | der Punkt hat seine alte Farbe |
| `26-schwarm`: Ein Finger liegt genau auf einem Boid | der Boid ist weg, solange der Finger liegt | der Boid steht still |
| Eine Rückkopplung wird über 1 aufgedreht, bis das Bild überläuft (6.5 Fall 2) | die hellen Stellen werden schwarz und bleiben es, bis jemand zurückdreht | die hellen Stellen bleiben hell stehen und klingen ab, sobald jemand zurückdreht |
| Ein Schlag wird mit der Stärke `x` gesendet, und `x` ist in diesem Tick kaputt | es geht kein Schlag hinaus (N10) ✋ | der Schlag geht mit der alten Stärke hinaus |

| Programm | Ticks unter A | Ticks unter B |
| --- | --- | --- |
| `(let [x (+ (prev x 0.0) …)] x)`: jeder Tick zählt 1.0 dazu, in Tick 3 NaN | 1, 2, NaN, 3, 4 | 1, 2, 2, 3, 4 |
| ein Texel `b` aus 16 Bit, Start 40000, vier Ticks lang mal 1.5, dann mal 0.5; das Bild zeigt `b` | 60000, `inf`, `inf`, `inf`, 30000, 15000: Dieser Punkt ist am Beamer drei Bilder lang schwarz | 60000, 60000, 60000, 60000, 30000, 15000 |
| `x` ist `(/ 1.0 (- 3.0 (float t)))`; kein `prev` auf `x` | 0.5, 1.0, `inf`, -1.0 | dasselbe: `x` hat keine Zelle |
| dasselbe `x`, und irgendwo steht `(prev x 0.0)` | 0.5, 1.0, `inf`, -1.0 | 0.5, 1.0, 1.0, -1.0 |
| `x` ist 1, 2, `inf`, 4, 5, irgendwo steht `(prev x 0.0)`, und `s` summiert `x` auf: `(+ (prev s 0.0) x)` | 1, 3, `inf`, 7, 12: Die Summe lässt den Tick aus | 1, 3, 5, 9, 14: Sie zählt die 2 noch einmal |
| `x` ist NaN, NaN, 5.0, und irgendwo steht `(prev x 1.0)`; gezeigt wird `x` | NaN, NaN, 5 | NaN, NaN, 5: Die Zelle hat noch nichts (N2) |

**Empfehlung: B.** Es ist, was 6.5 dir in den Fällen versprochen hat und was SZ-04 erwartet, und es ist auf der Bühne das ruhigere Bild: Eine übersteuerte Rückkopplung bleibt hell statt schwarz zu werden. Man kann es sich leicht merken: Was `x` jetzt zeigt, ist, was `(prev x …)` im nächsten Tick liest, sobald die Zelle etwas hält; so bleibt [[PREV-01]] wörtlich wahr. Für die GPU ist es das Billigere, weil Zeichnen und Zustand denselben Speicher lesen; unter A bräuchte sie den kaputten Wert daneben noch einmal.

**Gegenposition.** Unter A hat ein Name immer den Wert seines Ausdrucks. Unter B nicht mehr, und das merkt man an vier Stellen:

- Ein `prev` an einer Stelle ändert, was `x` an einer anderen im selben Tick zeigt, und damit alles, was daraus gerechnet wird. Eine Summe zählt den alten Wert zweimal, statt den Tick auszulassen, und bleibt danach verschieden.
- Ein Schlag mit kaputter Stärke geht mit der alten hinaus, statt auszubleiben.
- Ein von Hand geschriebener Filter wie in `08-smooth` gibt für 2, 2, NaN, 2 unter B 2, 2, 2, 2; das `smooth` der Bibliothek gibt das NaN in seinem Tick weiter: 2, 2, NaN, 2. Unter A sind beide gleich.
- `(is-nan x)` ist an einem Namen mit Zelle fast nie wahr. Einen kaputten Wert findet man über die Zählung und die Marke aus 6.5 Punkt 4, oder man gibt der Rechnung vor der Zelle einen eigenen Namen.

Wer unter A das ruhige Bild will, schreibt es hin: `(finite neu alt)`, bei einem Bild um das fertige Raster herum (P2). Das muss aber jeder an jeder Rückkopplung wissen, bevor es das erste Mal passiert. Darum wiegt für mich der erste Satz der Empfehlung mehr als diese vier.

Unter beiden Antworten gleich: was `(prev x …)` an dem Namen liest, dessen Wert kaputt war, und alles, was weder selbst eine Zelle mit einem Namen hat noch aus einer rechnet, also auch dein Beispiel mit Tick 30. `smooth`, `history` und `delay` geben ein NaN in seinem Tick weiter (so im Dokument zu [[ADR-0113]] und zu [[ADR-0131]]), `every-when` ebenso: `(every-when true p)` muss dasselbe geben wie `p` ([[ZS-20]]). Mit `c` wahr in Tick 1, 3 und 5 und `x` gleich 1, 2, `inf`, 4, 5, 6 gibt `(every-when c x)` also 1, 1, `inf`, 1, 5, 5.

### W2 Eine Zelle, die noch nie etwas Endliches hatte

**Der Konflikt.** 6.5 Punkt 3 sagt, dass die Zelle „ihren alten“ Wert behält. Die Präzisierung danach sagt „beim ersten Mal gibt es keinen“ und regelt den Fall, dass der *Startwert* nicht endlich ist: Dann „gilt stattdessen der neutrale Wert des Typs“. Offen bleibt der andere Fall: Der Startwert ist gut, aber der erste *neue* Wert ist NaN. Was hält die Zelle dann? Der Startwert steht nicht in ihr; ihn schreibt jeder Leser selbst, und zwei Leser dürfen verschiedene schreiben ([[PREV-04]]).

**Empfehlung.** Es ist, als wäre noch nichts geschehen. Punkt 3 sagt selbst, woher das kommt: „Das ist dieselbe Regel wie bei einem gescheiterten Ausdruck (5.2b Regel 6), nur kleiner“. Für einen gescheiterten Ausdruck ist der Fall schon geregelt (`FAIL-12`): Gab es noch keinen Wert, liest `prev` seinen Startwert. Dasselbe gilt dann für einen Teil: Ein Vektor in einem Record, der noch nie endlich war, kommt aus dem Startwert, von derselben Stelle.

> N3: Ist der Wert einer Zelle eine einzelne Zahl, ein Vektor oder eine Farbe und war er seit dem Anfang oder dem letzten Reset noch nie endlich, ist es für die Zelle immer noch das erste Mal.
>
> N4: Ist an einem Wert aus mehreren Teilen einer nicht endlich und hat die Zelle für ihn keinen alten Wert, nimmt sie die anderen Teile an, und ein `prev` liest diesen aus seinem Startwert, von derselben Stelle.
>
> N5: Hat der Startwert dort nichts Endliches oder gibt es keinen Startwert, ist der Teil der neutrale Wert seines Typs.
>
> N6: Ist der Startwert einer Zelle nicht endlich, gilt stattdessen der neutrale Wert des Typs; bei einem Wert aus mehreren Teilen gilt das je Teil.
>
> N7: Bei `smooth`, `debounce`, `history` und `delay` ist der Startwert der Wert, der gerade hineingeht.

N6 ist bis zum Semikolon der Satz der Präzisierung. N7 sagt, womit diese vier ohnehin beginnen, und macht N4 auch für sie eindeutig. In einer Island mit `:nan-guard false` gilt keiner dieser Sätze (N43); sonst ginge nicht, was 6.5 unter „Grenzen“ zulässt, Unendlich als „noch kein Treffer“. Der neutrale Wert ist der aus [[RASTER-44]], also 0 bei Zahlen, Vektoren und Farben. „Das erste Mal“ heißt bei `prev`: Es liest den Startwert, in jedem Tick neu ([[PREV-06]]); bei `every-when`: Der Körper läuft im nächsten Tick wieder, wie nach einem ersten Lauf, der scheitert (`FAIL-13`); bei `smooth`, `debounce`, `history` und `delay`: Sie beginnen beim nächsten Mal neu, was [[NATIVE-10]] für `delay` schon sagt. N4 geht über [[PREV-06]] hinaus („wird nur berechnet, wenn ein Leser keinen vorigen Wert findet“): Der Startwert wird auch gerechnet, wenn nur ein Teil fehlt. Ein Teil kann auch später noch keinen alten Wert haben, wenn seine Stelle dazwischen weg war.

| Programm | Ticks |
| --- | --- |
| `x` ist NaN, NaN, 5.0, 5.0; daneben `[(prev x 1.0) (prev x 2.0)]` | [1 2], [1 2], [1 2], [5 5] |
| `(let [x (+ (prev x (/ 1.0 0.0)) 1.0)] x)` | 1.0, 2.0, 3.0: der Startwert ist 0.0 (N6) |
| `v` ist immer `(vec2 NaN 1.0)`; daneben `(prev v (vec2 3.0 inf))` | (0 0), (0 0): der Startwert ist als Ganzes nicht endlich |
| `xs` ist immer `[1.0 1.0]`; daneben `(prev xs [5.0 inf])` | [5 0], [1 1]: der Startwert je Teil |
| `xs` ist immer `[2.0 NaN]`; daneben `(prev xs [5.0 6.0])` | [5 6], [2 6], [2 6]: die 6.0 kommt aus dem Startwert (N4) |
| `xs` ist immer `[NaN]`; daneben `(prev xs [5.0 6.0])` | [5 6], [5], [5]: Die Liste nimmt die Zelle an, sie hat jetzt einen Platz, und dessen Zahl kommt aus dem Startwert |
| `xs` ist erst `[1.0]`, dann `[2.0 NaN]`; daneben `(prev xs [9.0])` | [9], [1], [2 0], [2 0]: Platz 1 gibt es im Startwert nicht (N5) |
| `xs` ist [1 2], [1], [1 NaN], [1 NaN]; daneben `(prev xs [8.0 9.0])` | [8 9], [1 2], [1], [1 9]: Platz 1 war dazwischen weg |
| `r` ist ein Raster, dessen linker Texel erst NaN ist und dann 5.0; `(smooth r 0.05)` | links NaN, 5, 5, 5, wie bei einer einzelnen Zahl (N7) ✋ |
| `xs` ist erst `[NaN]`, dann `[2.0]`; `(history xs :depth 2)` | erst beide Einträge [NaN], dann beide [2] (N37, N7) ✋ |
| `(every-when c x)`, `c` wahr in Tick 1, 3 und 5, `x` ist `inf`, 2, 3, 4, 5, 6 | `inf`, 2, 3, 3, 5, 5: Tick 1 hält nichts, also läuft der Körper in Tick 2 noch einmal |
| `x` ist 1, 5, 1, NaN, 1, 1, mit einem Reset in Tick 4; darin `(prev x 9.0)` | 9, 1, 5, 9, 9, 1: Der Reset leert die Zelle, das NaN füllt sie nicht (`FAIL-11`) |
| in einer Island mit `:nan-guard false`: `(let [best (min (prev best (/ 1.0 0.0)) d)] best)`, `d` ist 3, 2, 1 | 3, 2, 1; mit Schutz 0, 0, 0 |

**Warum.** Ein Satz für beides, das Fehlen und das Nicht-Endliche; wer den einen kennt, kennt den anderen. **Gegenposition.** Die Zelle hielte beim ersten Mal gleich den neutralen Wert, 0. Das wäre für die Engine einfacher, weil jede Zelle immer gefüllt ist. Aber dann spränge ein Filter mit dem Startwert 0.5 wegen eines NaN im ersten Tick auf 0, und derselbe Satz „behält den alten“ hieße an zwei Stellen Verschiedenes. Ein Enum zeigt den Preis der Empfehlung: Auf `(None)` folgt `(Some NaN)`, und ohne `Some` im Startwert liest `prev` danach `(Some 0.0)`, einen Wert, den es nie gab.

### W3 Ports: ganz oder je Teil

**Der Konflikt.** 6.5 Punkt 6 sagt von den Senken: „An jeder anderen Senke fehlt der Wert für diese Sendung, und es gilt 6.3: Ein Strom hält seinen letzten Wert, ein Ereignis wird nicht gesendet.“ Der Ausgang einer Island ist eine Senke ([[ADR-0085]] P7), und „Fehlt einem `send` sein Wert, behält ein Wert-Port seinen Wert“ (`FAIL-08`). Wörtlich genommen bleibt also eine Liste von tausend Punkten ganz stehen, solange ein einziger davon NaN ist. Punkt 3 will genau das an einer Zelle nicht, und der Abschnitt über den Blueprint sagt, warum: Das ganze Raster zurückzurollen „hielte eine Rückkopplung wegen eines Texels an, und bei einer Ursache, die bleibt, für immer.“

**Empfehlung.** Ein Wert-Port nimmt an wie eine Zelle: Nur der schlechte Punkt behält seinen alten Platz, die anderen laufen weiter. Eine Nachricht an einen Event-Port hat keinen alten Wert, an dem sich ein Teil festhalten könnte; sie geht gar nicht hinaus, wie es Punkt 6 und [[DEVICE-99]] sagen. `Save` steht in der Tabelle von 6.3 bei den Befehlen, „nichts senden“.

> N8: Ein Wert-Port einer Island nimmt an, was eine Zelle mit Schutz annähme; `:nan-guard false` ändert daran nichts.
>
> N9: Fehlt dort einem Teil ein alter Wert, kommt er aus dem `:init` am Ausgang der Island und sonst vom neutralen Wert seines Typs.
>
> N10: Eine Nachricht an einen Event-Port, in der eine Zahl nicht endlich ist, wird nicht gesendet.
>
> N11: Ein `Save`, in dessen Wert eine Zahl nicht endlich ist, wird nicht ausgeführt.

Ist gar nichts Neues daran, etwa bei einer einzelnen Zahl, wird nichts gesendet, und `:read :all` sieht auch nichts ([[PORT-03]]). Ist nur ein Teil schlecht, geht eine Nachricht hinaus, mit dem alten Teil darin; jeder Leser bekommt dieselbe, auch einer mit eigenem `:init` ([[PORT-09]]). `:nan-guard false` schaltet nach Punkt 5 den Schutz der Zellen ab, und Punkt 2 gilt trotzdem: „Eine Senke sendet sie nicht“. Was ein Port für Raster zwischen Islands tut, kennt das Modell nicht (Kasten `island-rasters`); der Satz gilt dort ebenso.

| Eine Island sendet | `main` liest in seinen ersten Ticks, `:init` zuerst |
| --- | --- |
| 1.0, `inf`, -1.0, an `(n Float :init 0.0)` | 0.0, 1.0, 1.0, -1.0 ✋ |
| `[1 5]`, `[2 NaN]`, `[3 5]`, an `(xs (List Float) :init [0.0])` | [0], [1 5], [2 5], [3 5]; wörtlich nach Punkt 6 wäre es [0], [1 5], [1 5], [3 5] ✋ |
| `[1 NaN]` in jedem Tick, an `(xs (List Float) :init [0.0 9.0])`, gelesen mit `:init [0.0 7.0]` | [0 7], [1 9], [1 9] (N9) ✋ |
| `(Beat :strength NaN)` an einen Event-Port | nichts ✋ |

**Warum.** Dieselbe Regel an der Zelle und am Port; wer eine Simulation aus `main` in eine Island verschiebt, bekommt dasselbe Bild. **Gegenposition.** Wörtlich nach Punkt 6 bleibt alles stehen. Das ist ein Satz weniger, und nie stehen ein alter und ein neuer Teil nebeneinander. So hält es ein Gerät: Bei [[DEVICE-41]] bleibt der letzte Wert, „auch wenn nur eine Zahl eines Records oder einer Liste nicht endlich ist“. Ein Paket aus dem Netz ist aber als Ganzes gemessen und als Ganzes kaputt; eine Liste aus einer Simulation besteht aus Dingen, die nichts miteinander zu tun haben.

### W4 Was „der vorige Wert“ sagt

**Der Konflikt.** Viele entschiedene Sätze sagen „der vorige Wert“ oder „der letzte Wert“, ohne den Schutz zu nennen, und eine Zusage sagt es als Gesetz. [[PREV-01]]: „`(prev e start)` ist der Wert von `e` bei der vorigen Aktivierung“. War der NaN, liest `prev` seit dem 2. Dezember einen älteren. Ebenso, soweit ich sie gefunden habe, [[EACH-13]], [[EVERY-02]] („dazwischen hält der Wert“), [[STATE-12]], [[STATE-24]], [[STATE-27]], [[STATE-28]], [[STATE-29]], [[FADE-35]], [[FADE-43]], [[GPU-50]], [[GPU-55]], [[GPU-57]], [[PORT-04]], [[PORT-12]] und `FAIL-12`.

**Empfehlung.** Die Sätze bleiben, wie sie sind; der Schutz ist die Ausnahme, die für alle gilt, und steht einmal in seinen eigenen Regeln (P5, W7). Jede dieser Regeln bekommt einen Verweis und ein Beispiel. Die Zusage [[ZS-24]] muss ihren Bereich enger ziehen, denn eine Zusage, die für ein Programm nicht hält, ist falsch:

> N12 (neuer Wortlaut von [[ZS-24]]; neu ist „endlichen“, zweimal): Für einen Ausdruck `p`, der weder selbst noch über etwas, das er aufruft, `random` oder `new-id` aufruft und in jedem Tick einen endlichen Wert derselben Art gibt, `Int`, `Float` oder `Bool`, einen Namen `v`, der in `p` nicht vorkommt, und einen endlichen Startwert `s` dieser Art gibt `(let [v p] (prev v s))` im ersten Tick `s` und danach in jedem Tick den Wert, den `p` im Tick davor gab.

| Programm | Ticks |
| --- | --- |
| `p` ist 1.0, `inf`, 3.0, 4.0; `(let [v p] (prev v 0.0))` | 0.0, 1.0, 1.0, 3.0; nach dem heutigen Wortlaut wäre es 0.0, 1.0, `inf`, 3.0 |

**Warum.** So viele Sätze mit „außer er war nicht endlich“ zu verlängern sagt nichts Neues und muss bei der nächsten Regel wieder jemand wissen. Der Wortlaut von [[ZS-24]] ist entschieden ([[ADR-0049]]); die Entscheidung dieses Pakets ersetzt ihn.

### W5 Ein Drehbuch mit NaN

**Der Konflikt.** Z7 in [[ADR-0090]] sagt: „Keine Quelle liefert NaN“, und das Dokument dazu, „das Werkzeug lehne einen Wert des Drehbuchs ab, der nicht endlich ist, und `check` melde dann `CRASH`“. [[ADR-0091]] Folge 3 sagt: „Ein Wert, der nicht endlich ist, wird nicht abgelehnt“, mit der Begründung, dass das Modell vorher am Kasten `non-finite` anhält. Der Kasten fällt weg, und mit ihm die Begründung.

**Empfehlung.** Zurück zum ersten Satz. Ein Drehbuch, das ein Gerät NaN liefern lässt, beschreibt etwas, das es nicht gibt ([[DEVICE-41]]).

> N13: Das Werkzeug lehnt ein Drehbuch ab, in dem ein Wert nicht endlich ist.

Zwei Sitzungen in [[72-sources]] zeigen heute den Halt, an einer Division durch null und an einem Literal über dem Bereich; sie zeigen dann die Ablehnung. ✋

### W6 Funktionen, die von IEEE 754 abweichen

**Der Konflikt.** 6.5 Punkt 1: „Im Tick sind NaN und Unendlich gewöhnliche Werte nach IEEE 754.“ Drei Regeln der Mathematik sagen an einzelnen Stellen etwas anderes als IEEE 754-2019, Abschnitt 9.2.1. [[MATH-15]] gibt bei `pow` „mit einer negativen Basis und einem Exponenten, der keine ganze Zahl ist“ NaN, IEEE bei der Basis minus Unendlich aber `inf` oder 0.0. [[MATH-16]] gibt für `(atan2 -0.0 x)` mit negativem `x` π, IEEE −π. [[MATH-18]] gibt für `(pow -0.0 -1.0)` Unendlich, IEEE minus Unendlich.

**Empfehlung.** Die drei Regeln gelten weiter. Sie sind entschieden ([[ADR-0107]]), sie sind einfacher, und kein Programm merkt den Unterschied. Der Satz dazu ist N24 in P3: IEEE gilt, „außer wo eine andere Regel es sagt“. Unendlich zählt dabei nicht als Zahl mit einem Bruchteil: `(pow -2.0 inf)` ist `inf`, wie bei IEEE.

| Ausdruck | Ergebnis | IEEE 754 empfiehlt |
| --- | --- | --- |
| `(pow -inf 0.5)`, `(pow -inf -0.5)` | NaN, NaN | `inf`, 0.0 |
| `(atan2 -0.0 -inf)` | 3.1415927410125732 | -3.1415927410125732 |
| `(pow -0.0 -1.0)`, schon heute nach [[MATH-18]] | `inf` | `-inf` |

`(atan2 -1.0 -inf)` ist −π, gerundet -3.1415927410125732. [[MATH-11]] sagt „größer als −π und höchstens π“; diese `Float` kommt aber schon heute heraus, bei `(atan2 -0.0000000000000000000000000000000000001 -1.0)`, weil der Winkel dort beim Runden auf sie fällt.

### W7 `debounce` und der Wert, mit dem es vergleicht

**Der Konflikt.** [[ADR-0113]] W6: „`changed?` vergleicht mit dem Wert, den x wirklich hatte, auch wenn er NaN war […]. Alles andere hält seinen Zustand wie eine Zelle.“ Danach vergliche `debounce` ein NaN immer mit der alten Zahl, und solange es steht, zählte jeder Tick als Änderung. [[STATE-28]] zählt aber „seit der letzten Änderung von x“, und ein NaN, das steht, ändert sich nicht. 6.5 sagt es unter „Vorgaben“ allgemein: „Für "hat sich geändert" (Rechnen nur bei Änderung, `changed?`) wird bitweise verglichen, sonst zählt ein NaN in jedem Tick als Änderung.“ Und das Dokument, aus dem W6 stammt, nahm `debounce` ausdrücklich dazu: „Damit ist es, mit `debounce`, das einzige, was sich hier etwas merkt, das ein `prev` nicht hielte.“

**Empfehlung.** `debounce` vergleicht wie `changed?` mit dem Wert, den x wirklich hatte. Sein Ergebnis hält es wie eine Zelle.

> N14: Was ein Operator für die nächste Aktivierung behält, nimmt er an wie eine Zelle, außer dem Wert, mit dem `changed?` und `debounce` vergleichen.

| Programm | Ticks |
| --- | --- |
| `x` ist 1.0, ab Tick 4 NaN; `(debounce x 0.02)` | 1, 1, 1, 1, 1, NaN: zwei Ticks nach der Änderung sind 0.02 s um; nach [[ADR-0113]] wörtlich bliebe es für immer 1 |
| `x` ist `inf`, `inf`, 3, 4, 5, 6; `(debounce x 0.02)` | `inf`, `inf`, 3, 3, 3, 3: Das Ergebnis beginnt neu, sobald es endlich ist (N3) ✋ |

**Gegenposition.** Bliebe es für immer 1, käme nie ein NaN durch `debounce`; das ist auf der Bühne freundlicher. Dann sagte aber derselbe Satz „seit der letzten Änderung“ bei NaN etwas anderes als bei jeder anderen Zahl.

### W8 Ein Swap, der den Schutz einschaltet

**Der Konflikt.** Nimmst du `:nan-guard false` weg, während die Show läuft, kann in einer Zelle Unendlich stehen. „Eine Zelle nimmt nichts an, was nicht endlich ist“ (`kern.md` 4.1 Nr. 8), aber sie hat es schon. [[SWAP-16]] sagt: „Was der Swap nicht berührt und was die Zuordnung wiederfindet, bleibt stehen“, und [[SWAP-12]]: „Nicht Flüchtiges ist ein Verlust und braucht eine Bestätigung.“ Bliebe Unendlich stehen, käme die Zelle nie davon los: Jeder neue Wert wäre wieder unendlich, also bliebe der alte.

**Empfehlung.** Die Zelle bleibt, der kaputte Teil zählt als nie angenommen. Eine Bestätigung braucht es nicht: Was verschwindet, dürfte es in der neuen Fassung nicht geben, und wer das Wort wegnimmt, will genau das.

> N15: Nimmt ein Swap `:nan-guard false` weg, zählt jeder Teil einer Zelle, der nicht endlich ist, als nie angenommen.

Ab dem Swap gilt also W2: Die Zelle beginnt mit ihrem Startwert, wie bei einem frischen Start der neuen Fassung. [[ZS-26]] ist nicht berührt, denn ein Swap, der `:nan-guard` ändert, ist keiner auf eine gleichbedeutende Fassung. [[ZS-28]] (Hin und zurück) spricht davon, dass die Zelle dieselbe bleibt, nicht ihr Inhalt; die Zelle bleibt es. **Gegenposition.** Mit Bestätigung merkte man es vorher. Der Swap würde aber gerade dann abgelehnt, wenn man eine festgefahrene Zelle retten will.

### W9 Der Schutz bei Klang

**Der Konflikt.** In einer Island mit `:tick f :block n` ist jedes Sample ein Tick ([[ISLAND-22]]), und die Zelle entscheidet „am Ende des Ticks“ (6.5 Punkt 3), also je Sample. Unter „Vorgaben“ steht aber: „Der Schutz der Zelle im Sample-Takt gilt pro Block (P9); an den späteren Bau des Sample-Takts (E13).“ P9 selbst sagt, wie das gemeint ist: „dort muss die Sicherung pro Block gelten, mit Nachrechnen bis zum Sample davor, damit die Blockgröße das Ergebnis nicht ändert“.

**Empfehlung.** Heraus kommt, was je Sample herauskäme. „Pro Block“ sagt, wie die Engine es bezahlbar macht: Sie prüft am Ende des Blocks und rechnet ihn nur im Fehlerfall noch einmal genau.

> N16: In einer Island mit `:tick f :block n` gilt der Schutz für jedes Sample, gleich wie groß der Block ist.

| Programm | Samples |
| --- | --- |
| ein Zähler um 1.0 in jedem Sample, in Sample 3 NaN, mit Blöcken von 2, 4 oder 256 | 1, 2, 2, 3, 4: immer dasselbe ✋ |

**Gegenposition.** Wörtlich „pro Block“ hieße: Ist am Ende des Blocks etwas nicht endlich, gilt der Zustand vom Anfang des Blocks. Dann änderte die Blockgröße das Ergebnis, was P9 gerade nicht will.

## Die Punkte

### P1 Rechnen im Tick

> N17: Im Tick sind NaN und Unendlich gewöhnliche Werte nach IEEE 754.
>
> N18: Nichts scheitert an ihnen.
>
> N19: Wo die Bits einer `Float` zählen, hat jedes NaN dieselben, 0x7FC00000.

N17 und N18 sind 6.5 Punkt 1, wörtlich. N19 folgt aus Punkt 9 („NaN-Bits unterscheiden sich zwischen Prozessoren“) und aus [[RAND-06]], wo der Hash eines NaN schon dieses Wort nimmt: `changed?` vergleicht bitweise, und ein NaN, das zwei Rechnungen verschieden schreiben, zählte sonst als Änderung.

| Programm | Ergebnis |
| --- | --- |
| dein Beispiel, `(let [n (+ (prev n 0) 1)] (/ 1.0 (- 30.0 (float n))))` | Tick 29: 1.0, Tick 30: `inf`, Tick 31: -1.0, Tick 32: -0.5 |
| `[(/ 0.0 0.0) (/ 1.0 0.0) (/ -1.0 0.0) (/ 1.0 -0.0)]` | [NaN `inf` `-inf` `-inf`] |
| `(* 0.0 (/ 1.0 0.0))`, `(- (/ 1.0 0.0) (/ 1.0 0.0))` | NaN, NaN |
| `340282356779733661637539395458142568448.0`, ein Literal über dem Bereich | `inf` ([[NUM-10]]) |

Der Wert von `main`, den `play` und `value=` zeigen, ist der gerechnete, auch wenn er NaN ist. Was ein Ausgang daraus macht, sagen [[DEVICE-97]] bis [[DEVICE-99]]: Im Bild wird es schwarz, im Klang still.

### P2 `is-nan`, `finite?` und `finite`

6.5 Punkt 1: „Es gibt `(is-nan x)`, `(finite? x)` und `(finite x ersatz)` (E8), auf CPU und GPU.“ Offen ist, was sie an einem Vektor geben. Empfehlung: Sie sehen ihn als Ganzes und geben ein `Bool`, wie der Schutz ihn als Ganzes sieht. Nur so geht `(if (finite? p.pos) …)`, und nur so läuft `(select (is-nan x) (rgb 0 0 0) x)` aus `19-fehler`, wo `x` ein Bild ist und `select` je Texel ein `Bool` braucht.

> N20: `(is-nan x)` ist wahr, wenn eine Zahl in `x` NaN ist.
>
> N21: `(finite? x)` ist wahr, wenn jede Zahl in `x` endlich ist.
>
> N22: `(finite x ersatz)` ist `x`, wenn jede Zahl in `x` endlich ist, und sonst `ersatz`.
>
> N23: `x` ist an allen dreien eine `Float`, ein Vektor aus `Float` oder eine `Color` und `ersatz` vom selben Typ; sonst ist es `E-TYP-09`.

Sie liegen im Modul `core` wie `min` und `clamp`, gelten in einem Körper auf der GPU und über einem Raster je Texel ([[RASTER-31]]). Ein Literal ohne Punkt ist dort eine `Float`, wie überall, wo eine erwartet wird ([[NUM-08]]). Eines sieht `finite` im Körper eines `generate` nicht: dass ein Wert erst beim Speichern in 16 Bit überläuft, denn gerechnet wird mit 32 Bit. Gegen das Überlaufen steht es außen, um das fertige Raster: `(finite (generate …) alt)`.

| Programm | Ergebnis |
| --- | --- |
| `x` ist 1.0, NaN, 3.0; `(finite x 0)` | 1.0, 0.0, 3.0 ✋ |
| `(finite (vec2 (/ 0.0 0.0) 1.0) (vec2 5.0 5.0))` | (5.0 5.0) ✋ |
| `[(is-nan (/ 1.0 0.0)) (finite? (/ 1.0 0.0)) (is-nan (/ 0.0 0.0))]` | [false false true] ✋ |
| ein Raster `2x1[NaN;3.0]`; `(finite r 0.0)` | `2x1[0.0;3.0]` ✋ |
| `(is-nan (count [1 2]))` | `E-TYP-09` in Zeile 1: `count` gibt ein `Int` ✋ |
| `(let [n 1] (is-nan n))` | false: Der Gebrauch macht `n` zur `Float` ([[TYPE-02]]) ✋ |

Gegenposition: `is-nan` je Komponente, mit einem Vektor aus `Bool` als Ergebnis, wie in WGSL. Fuga hat keinen solchen Vektor.

### P3 Was die Funktionen geben

[[MATH-15]] bis [[MATH-19]] und [[MATH-22]] sagen, was an endlichen Stellen ohne reellen Wert herauskommt. Was die Funktionen geben, wenn das *Argument* nicht endlich ist, hat das Paket Rechnen und Farbe verschoben, „wenn das Modell sie bilden kann“ (`bibliothek-2.md`). Jetzt kann es das.

> N24: `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `exp`, `log` und `pow` geben für ein Argument, das nicht endlich ist, was IEEE 754-2019 in Abschnitt 9.2.1 dafür nennt, außer wo eine andere Regel es sagt.
>
> N25: `floor`, `ceil` und `round` geben ein Argument, das nicht endlich ist, unverändert zurück.
>
> N26: Wo eine Regel aus einer `Float` eine ganze Zahl macht, etwa die Größe eines Rasters oder den Platz eines Texels, gelten [[LIB-25]] und [[LIB-26]]: außerhalb des Bereichs die nähere Grenze, bei NaN 0.
>
> N27: Wo eine Regel eine `Float` auf einen Bereich begrenzt, etwa `:grow` auf 0 bis 1, wird aus NaN die untere Grenze, wie bei `clamp`.

Die Werte zu N24, die auch in der Regel stehen werden, damit niemand die Norm braucht:

| Funktion | Ergebnis |
| --- | --- |
| jede von ihnen mit einem NaN | NaN, außer `(pow x 0.0)` und `(pow 1.0 y)`: 1.0 |
| `sin`, `cos`, `tan`, `asin`, `acos` von `inf` oder `-inf` | NaN |
| `(atan inf)`, `(atan -inf)` | 1.5707963705062866, -1.5707963705062866 |
| `(exp inf)`, `(exp -inf)`, `(log inf)`, `(log -inf)` | `inf`, 0.0, `inf`, NaN |
| `(atan2 y inf)`, `(atan2 y -inf)`, `y` endlich und über 0 | 0.0, 3.1415927410125732; unter 0 mit dem anderen Vorzeichen |
| `(atan2 inf x)`, `x` endlich; `(atan2 inf inf)`; `(atan2 inf -inf)` | 1.5707963705062866; 0.7853981852531433; 2.356194496154785; mit `-inf` als `y` negativ |
| `(pow x inf)`, der Betrag von `x` unter 1, gleich 1, über 1 | 0.0, 1.0, `inf`; mit `-inf` als Exponent `inf`, 1.0, 0.0 |
| `(pow inf y)`, `y` über 0, unter 0 | `inf`, 0.0 |
| `(pow -inf y)`, `y` eine ungerade ganze Zahl über 0, unter 0; eine gerade | `-inf`, -0.0; `inf`, 0.0 |
| `(pow -inf y)`, `y` keine ganze Zahl | NaN ([[MATH-15]], W6) |

| Ausdruck | Ergebnis |
| --- | --- |
| `(sqrt inf)` | `inf` ([[LIB-20]]) |
| `(floor NaN)`, `(ceil inf)`, `(round -inf)`, `(fract inf)` | NaN, `inf`, `-inf`, NaN |
| `(floor-int NaN)`, `(int -inf)`, `(round-int inf)` | 0, -2147483648, 2147483647 ([[LIB-25]], [[LIB-26]]) |
| `(min NaN 1.0)`, `(min 1.0 NaN)`, `(clamp NaN 0.0 1.0)` | 1.0, 1.0, 0.0 ([[LIB-14]], [[LIB-16]]) |
| `(smoothstep 0.0 1.0 inf)`, `(smoothstep 0.0 1.0 NaN)`, `(lerp 0.0 1.0 inf)` | 1.0, 0.0, NaN: aus ihren Formeln |
| `(sum [1.0 NaN])`, `(mean [1.0 inf] :else 0.0)` | NaN, `inf` |
| `(generate (rel NaN) …)` | ein Raster mit 1×1 Texel ([[RASTER-18]]: „mindestens 1“) |
| `(sample a (vec2 inf 0.5) :filter :nearest)`, mit NaN statt `inf` | der letzte Texel der Zeile, der erste |
| dasselbe mit dem gewöhnlichen Filter | NaN: Er mischt mit f = t − ⌊t⌋ ([[RASTER-49]]) |
| `tick-rate` in einer Island, deren `tick-dt` 0 ist | `inf`: der Kehrwert nach IEEE ([[ISLAND-30]]) |

Findet der Bau eine Stelle, an der kein Satz sagt, was mit NaN geschieht, wird sie eine Frage, und das Modell hält dort an. Eine kenne ich schon: `(rel inf)` verlangt ein Raster mit 2147483647 Texeln in jeder Richtung, und was mit einem Raster geschieht, das zu groß ist, sagt heute kein Text, auch nicht bei `(rel 100000.0)`. Das wird die Frage NR-227.

### P4 Vergleichen, kleinstes und größtes Element

[[ADR-0022]]: „ein NaN ist nie gleich, auch nicht mit sich selbst“. Listen, Maps, Vektoren und Records vergleichen Teil für Teil ([[DATA-37]], [[DATA-19]], [[LIB-35]], [[IFACE-14]]); steht irgendwo ein NaN, sind sie also nie gleich. Das braucht keinen neuen Satz. `min-of` und `max-of` sollen NaN behandeln wie `min` und `max`; [[COLL-62]] spricht ausdrücklich nicht davon.

> N28: Ist im Baum von `min-of` oder `max-of` eine der beiden verglichenen Zahlen NaN und die andere nicht, kommt das Element mit der anderen heraus.

| Ausdruck | Ergebnis |
| --- | --- |
| `(let [a [(/ 0.0 0.0)]] (= a a))` | false ✋ |
| `(max-of [(/ 0.0 0.0) 3.0] :else 0.0)`, `(max-of [3.0 (/ 0.0 0.0)] :else 0.0)` | 3.0, 3.0; ohne N28 wäre das erste NaN und das zweite 3.0 ✋ |
| `(sort-by [1.0 NaN 0.5] (fn [x] x))` | [0.5 1.0 NaN] ([[DATA-22]], entschieden) ✋ |

### P5 Was eine Zelle nimmt

Fast alles steht wörtlich in 6.5 Punkt 3:

> N29: Wäre der neue Wert einer Zelle am Ende des Ticks nicht endlich, behält sie ihren alten.
>
> N30: Nicht angenommen wird die Zahl selbst oder, wenn sie Teil eines Vektors, einer Farbe oder eines Texels ist, dieser als Ganzes; Felder eines Records und Elemente einer Sammlung zählen einzeln.
>
> N31: Ein Raster mit einem schlechten Texel behält genau diesen Texel.
>
> N32: „Endlich“ heißt: im Format der Zelle darstellbar (bei 16 Bit Float bis 65504).

N30 ist so umgestellt, dass es allein stehen kann; bei Punkt 3 beginnt der Satz mit „Sie gilt für“. Zu N32: Erst wird ins Format gerundet, dann geprüft; 65510 wird 65504 und ist endlich, ab 65520 rundet es zu Unendlich. Fünf Dinge sagt Punkt 3 nicht: was mit einem Raster von Records ist, was mit einem Enum, welcher alte Teil zu welchem neuen gehört, was bei Operatoren gilt, die ihre Elemente am Schlüssel erkennen, und was mit gesammelten Events ist.

> N33: In einem Raster von Records zählt jedes Feld eines Texels für sich, als wäre es ein eigenes Raster.
>
> N34: Was in einem Fall eines Enums steht, zählt wie Felder eines Records, und die Eckpunkte einer `Curve`, eines `Mesh` oder die Schlüssel einer `Anim` zählen wie Elemente einer Liste.
>
> N35: Der alte Wert eines Teils ist der an derselben Stelle: dasselbe Feld, derselbe Platz einer Liste, derselbe Schlüssel einer Map, derselbe Platz eines Pools mit derselben Generation, derselbe Fall eines Enums, der Texel, den ein `prev` dort läse.
>
> N36: Bei `retain`, `added` und `removed` ist der alte Wert eines Elements der unter seinem Schlüssel.
>
> N37: Bei `history` und `delay` ist der alte Wert eines neuen Eintrags der vorige Eintrag.
>
> N38: Ein Event, in dem eine Zahl nicht endlich ist, hält `gather` nicht über den Tick hinaus, in dem es kam.

N33 folgt aus [[RASTER-08]]: „Ein Raster von Records ist ein Record aus Rastern“; es geht N30 und N31 vor, die von einem Texel aus Zahlen sprechen. N38 folgt N10: Ein Event hat keinen alten Wert, an dem sich ein Teil festhalten könnte, und eine 0 darin wäre ein Event, das es nie gab.

| Programm; in Tick 3 kommt NaN oder `inf`, gezeigt wird der Name (Karte 1, Antwort B) | Ticks 1 bis 5 |
| --- | --- |
| `x` zählt um 1.0 weiter, `(+ (prev x 0.0) …)` | 1, 2, 2, 3, 4 |
| `x` wächst je Tick auf das 10¹⁵-Fache, ab Tick 4 halbiert es sich (6.5 Fall 2) | 1·10¹⁵, 1·10³⁰, 1·10³⁰, 5·10²⁹, 2,5·10²⁹ |
| ein `Vec2`, nur die erste Zahl wird NaN | (0 1), (0 2), (0 2), (0 3), (0 4): der Vektor behält sich ganz |
| ein Record mit `pos` und `alter`, `pos` wird NaN | `alter` ist 1, 2, 3, 4, 5; `pos.x` ist 1, 2, 2, 3, 4 |
| eine Liste, ihr erstes Element wird `inf` | [1 2], [2 4], [2 6], [3 8], [4 10] |
| ein Raster mit zwei Texeln, der linke wird `inf` | [1;1], [2;2], [2;3], [3;4], [4;5] |
| ein Raster von Records mit `a` und `b`, wie `feld` in [[SZ-09]]; `a` wird NaN, `b` zählt | `b` ist 1, 2, 3, 4, 5; `a` steht einen Tick ✋ |
| ein Bild aus `Color`, zwei Ticks lang mal 30000, dann mal 0.5 | 30000, 30000, 15000, 7500: In Tick 2 wäre es 900 000 000, über 65504 |
| ein Enum, erst `(Punkt)`, dann `(Kreis inf)`; daneben `(prev f (Kreis 7.0))` | (Kreis 7), (Punkt), (Kreis 7), (Kreis 7): `Punkt` hat keinen Radius, also nach N4 der aus dem Startwert |
| `(gather c events)`: Ein Event 2.0 kommt in Tick 3 und ist zu `inf` gerechnet, eines mit 3.0 kommt in Tick 4; `c` ist in geraden Ticks wahr | in Tick 3 [`inf`], in Tick 4 [3.0]; ohne das `inf` wären es [2.0] und [2.0 3.0] (N38) ✋ |

**Zwei Fallen, die bleiben.** In einer Liste gehört ein Teilchen zu seinem Platz, nicht zu sich selbst. Fällt in Tick 3 das erste von zweien weg und wird das zweite im selben Tick NaN, rückt es auf Platz 0 und bekommt dort den alten Wert des ersten: Es springt von 22.0 auf 12.0. In einem Pool geschieht das nicht, weil dort jedes seinen Platz behält, und der Korpus hält Teilchen in Pools (`02`, `22`, `26`, [[SZ-03]], [[SZ-12]]). In einer Liste hilft `(with p :x (finite neu p.x))`: Dann greift der Schutz nie. Und eine Drehung `Quat` ist ein Record ([[POSE-02]]), ihre vier Zahlen zählen also einzeln; wäre nur eine davon NaN, mischte die Zelle alt und neu zu etwas, das keine Drehung ist. Jede Rechnung mit `Quat`, die ich versucht habe, macht aber gleich alle vier zu NaN.

### P6 Ein unendliches Literal als Startwert

Die Präzisierung zu 6.5: „Steht ein nicht endlicher Startwert als Literal im Text, meldet `check` das bei eingeschaltetem Schutz als Fehler.“ Ein Literal für NaN gibt es in Fuga nicht; gemeint sein kann nur eine Zahl, die zu Unendlich gerundet wird ([[NUM-10]]), also ab etwa 3,4 · 10³⁸.

> N39: Ist der Startwert einer Zelle ein Literal, das zu Unendlich gerundet wird, oder steht ein solches als Komponente, Feld oder Element darin, meldet der Prüfer dort `E-ZUSTAND-03`, außer unter `:nan-guard false`.
>
> N40: Das `:init` eines Ports, der `:default` eines Controls und das `:else` eines `Stored` gelten wie der Startwert einer Zelle mit Schutz.
>
> N41: Sind an einem Control mit `:range` der `:default` und die beiden Grenzen nicht alle endlich, meldet der Prüfer `E-QUELLE-01`.

| Programm | Ergebnis |
| --- | --- |
| `(let [x 1.0] (prev x 400000000000000000000000000000000000000.0))` | `E-ZUSTAND-03` in Zeile 1 ✋ |
| dasselbe mit `(prev x (min 400000000000000000000000000000000000000.0 1.0))` | kein Befund: Der Startwert ist 1.0 |
| `(let [x 1.0] (prev x (/ 1.0 0.0)))` | 0.0, 1.0, 1.0: gerechnet, kein Literal, also N6 |
| `(Control c :default (/ 0.0 0.0) :range [0 1])` | `E-QUELLE-01` in Zeile 1 |
| `(Control c :default 0.5 :range [0 (/ 1.0 0.0)])` | `E-QUELLE-01` in Zeile 1 ✋ |
| `(Control c :default (/ 0.0 0.0))`, gelesen mit `(control c)` | 0.0 (N6) ✋ |

Steht ein solches Literal als `:default` neben einem `:range`, treffen N39 und N41 beide zu, und der Prüfer meldet beides, wie bei [[SRC-13]]. `E-ZUSTAND-03` ist frei.

### P7 Operatoren mit einer Zeit

> N42: Ist die Zeit in Sekunden an `smooth`, `debounce` oder `retain` NaN, gilt 0.0.

Das sagt [[NATIVE-11]] für `delay` schon. Die Zeit eines `xfade` steht als Zahl im Text und kann kein NaN sein.

| Programm; `x` ist 1.0, NaN, NaN, 2.0 | Ticks 1 bis 4 |
| --- | --- |
| `(changed? x)` | false, true, false, true |
| `(history x :depth 3)` | [1 1 1], [NaN 1 1], [NaN 1 1], [2 1 1] |
| `(smooth x 0.0)` | 1, NaN, NaN, 2 |

Die drei Zeilen stehen so schon im Dokument zu [[ADR-0113]], von Hand gerechnet; der Versuch gibt dasselbe.

| Programm | Ticks |
| --- | --- |
| `x` ist 2.0, in Tick 3 NaN; `(smooth x 0.5)` | 2, 2, NaN, 2, 2 |
| `x` ist 1, 2, NaN, NaN, 5, 6; `(delay x 0.05)` | 1, 1, 1, 1, 2, 2 (wie im Dokument zu [[ADR-0131]]) |
| `x` ist 1, 2, 3; `(smooth x (/ 0.0 0.0))` und `(debounce x (/ 0.0 0.0))` | 1, 2, 3 und 1, 2, 3 (das zweite ✋) |
| `x` ist 1, 2, 3; `(smooth x (/ 1.0 0.0))` und `(debounce x (/ 1.0 0.0))` | 1, 1, 1: Eine unendliche Zeit ist nie um |
| `(readback (sum g) 7.0)`, die Summe ist 1, `inf`, 3, 4 | 7, 1, 1, 3, 4 |

### P8 Der Name `:nan-guard` und wo er steht

6.5 Punkt 5: „Abschaltbar im Text, nicht nach Modus: `:nan-guard false` an der Island“. `kern.md` 10.3 gibt zwei Fragen weiter: „der Name der Angabe `:nan-guard` (sie prüft auch Unendlich) und ob sie an einer einzelnen Zelle stehen kann“.

**Empfehlung zum Namen.** Er bleibt. Er steht so in 6.5, in `kern.md` 4.1 Nr. 8 und in [[ISLAND-12]], und NaN ist das Wort, das jeder kennt. `:finite-guard` wäre genauer; dafür müsste ein entschiedenes Wort weichen, das in keinem Programm vorkommt.

**Empfehlung zum Ort.** Nur an der Island. Eine Zelle gehört ihrem Namen und kann viele Leser haben ([[PREV-04]]); stünde die Angabe an einem `prev`, müssten alle Leser sie gleich schreiben. Wer „noch kein Treffer“ mit Unendlich sagen will, hat, was 6.5 unter „Grenzen“ nennt: „dafür `Option` oder eine große Zahl, oder der Schutz ist an dieser Island aus.“

> N43: In einer Island mit `:nan-guard false` hat keine Zelle diesen Schutz: Sie nimmt jeden Wert an, wie er ist, auch als Startwert.
>
> N44: Hinter `:nan-guard` steht `true` oder `false`; `:nan-guard true` gilt wie keine Angabe.

Was in W1, W2 und P5 über Zellen steht, gilt dort also nicht. N44 ist gebaut wie [[STORE-25]] zu `:resume`; alles andere dahinter ist `E-FORM-03`. `main` hat keinen Kopf, an dem die Angabe stehen könnte, und ist immer geschützt.

| Programm | Ergebnis |
| --- | --- |
| eine Island rechnet `x` als `(- (/ 1.0 0.0) (prev x 0.0))` und sendet 1.0, wenn `(= x x)`, sonst 2.0; mit `:nan-guard false` | `main` liest 0.0, 1.0, 2.0, 2.0: `x` ist Unendlich, und Unendlich minus Unendlich ist NaN |
| dieselbe Island mit Schutz | 0.0, 1.0, 1.0, 1.0: `x` ist in jedem Tick Unendlich, `prev` liest immer 0.0 |
| dieselbe Island ohne Schutz sendet `x` selbst | `main` liest immer nur das `:init` (N8) ✋ |
| `(defisland s … :nan-guard :off …)` | `E-FORM-03` ✋ |

`explain` und der Hinweis im Preflight aus Punkt 5 („`check` nennt im Preflight Islands mit Rückkopplung und abgeschaltetem Schutz“) bleiben entschieden; ein Preflight gibt es im Modell noch nicht.

### P9 Zeichnen

[[DRAW-41]] sagt, welche Probepunkte ein Dreieck deckt, [[DRAW-53]] sagt es von einem Strich. Liegt eine Ecke im Unendlichen oder ist sie NaN, gibt es kein Inneres.

> N45: Ein Dreieck, von dem eine Ecke in der Welt nicht endlich ist oder nach dem Schnitt an `near` und `far` auf keinen endlichen Punkt abgebildet wird, deckt nichts.
>
> N46: Ein Strich, von dem die Lage oder die Breite eines Eckpunkts nicht endlich ist, deckt nichts.
>
> N47: Für `:order` steht NaN hinter jeder anderen Zahl.
>
> N48: Mischt `:max` einen Kanal, der NaN ist, mit einem, der es nicht ist, kommt der andere heraus.

„Nach dem Schnitt“ ist nötig, weil ein Dreieck, das hinter die Kamera reicht, dort geschnitten wird und davor weiter deckt. N47 sagt, was [[DATA-22]] für `sort-by` sagt, N48, was [[LIB-15]] für `max` sagt.

| Programm | Ergebnis |
| --- | --- |
| ein Dreieck mit den Ecken (0 0), (`inf` 0), (0 1) auf 2×2 | alles 0 |
| ein Dreieck mit den Ecken (-1 1 0), (1 1 0) und (-1 -1 8), die letzte genau in der Tiefe der Kamera, auf 4×4 | wie heute, Zeile für Zeile: 1 1 1 0.375; 1 1 0.375 0; 1 0.375 0 0; 0.375 0 0 0 |
| ein Dreieck mit den Ecken (-m -m), (m -m), (-m m), m = 3·10³⁸, auf 2×2 | 0.375 0; 1 0.375; wie mit m = 3 |
| eine Instanz von vielen, deren Lage NaN ist | nur sie fehlt ✋ |

### P10 `fit-curve` mit kaputten oder fast gleichen Punkten

[[DRAW-74]]: „Ein Eckpunkt mit derselben Lage wie sein Vorgänger zählt für `fit-curve` nicht.“ Für einen Punkt ohne endliche Lage soll dasselbe gelten; so verdirbt er nicht den ganzen Strich.

[[DRAW-80]] rechnet die Breite an den Griffen einer Kurve mit dem δ, „das die Summe der Quadrate seiner Abweichungen über die Eckpunkte des Abschnitts am kleinsten macht“. Liegt ein Eckpunkt so nah am Ende, dass sein Platz auf der Kurve genau das Ende ist, hängt diese Summe nicht mehr von δ ab: Jedes δ macht sie gleich klein, und die Formel rechnet 0/0. Heute zeigt das der Kasten `non-finite`; ohne einen Satz käme eine Kurve mit der Breite NaN heraus.

> N49: Ein Eckpunkt, dessen Lage nicht endlich ist, zählt für `fit-curve` nicht.
>
> N50: Legt die Summe der Quadrate aus [[DRAW-80]] kein δ fest, ist δ 0.

Das Beispiel der Regel, drei Punkte mit den Breiten 0.1, 0.3 und 0.1, die letzten zwei 0.0000001 auseinander, gibt dann an beiden Griffen die Breite 0.1, wie ohne einen Punkt dazwischen ([[DRAW-80]]: „ohne Eckpunkt dazwischen 0“). ✋

### P11 Eine neue Zusage

> N51 (ZS-32, „Nichts Unendliches bleibt“): Nach jedem Tick ist jede Zahl in einer Zelle, an einem Wert-Port und in einem `Stored` endlich, außer in den Zellen einer Island mit `:nan-guard false`, im Zustand eines nativen Operators mit `:opaque` und in dem Wert, mit dem `changed?` und `debounce` vergleichen.

Das ist 6.5 Punkt 2 als Satz, den ein Treiber an vielen Programmen prüfen kann. In den Zustand eines nativen Operators mit `:state :opaque` sieht Fuga nicht hinein ([[AN-01]]).

## Was aus den Beispielen wird, die heute anhalten

41 Beispiele tragen `open=non-finite`. Jedes bekommt sein Ergebnis; keines hält danach anderswo an.

| Regel | Ergebnis |
| --- | --- |
| [[NUM-10]], vier Beispiele | `inf`, 0.0, 1.0, 0.0 |
| [[NUM-11]], [[NUM-20]], der Kasten in [[20-expressions]], [[INCR-01]] | `inf` |
| [[INCR-03]] zweimal, [[INCR-05]] | 1, 1, 0.0 |
| [[LIB-20]], [[LIB-26]], [[LIB-39]] zweimal | NaN; 0; (NaN NaN), NaN |
| [[MATH-03]], [[MATH-10]], [[MATH-13]], [[MATH-15]] viermal | NaN |
| [[MATH-18]] zweimal, [[MATH-19]] zweimal | `inf`, `-inf` |
| [[TEXT-11]] zweimal, [[TEXT-20]] | "inf", "NaN"; "inf" (✋) |
| [[STATE-06]] | false, true |
| [[DATA-22]] | [0.5 1.0 NaN] ✋ |
| [[NATIVE-10]], [[NATIVE-11]] | viermal -0.5; 1 |
| [[POSE-13]], [[POSE-26]] | `:pos` (NaN NaN NaN), `:scale` `inf`; `(None)` |
| [[76-camera]], zwei Beispiele | das Dreieck aus P9 mit m = 3·10³⁸, 0.375 0; 1 0.375; dazu ein Bild, dessen Rot 70000 im vollen Texel `inf` ist und in den halb gedeckten 26256.0 |
| [[DRAW-80]] | die Kurve mit den Breiten 0.1 (P10) ✋ |
| [[SRC-12]] | `E-QUELLE-01` in Zeile 1 und `E-TYP-09` in Zeile 2 |
| [[ISLAND-12]], `:nan-guard false` | kein Befund |
| [[ISLAND-40]], `tick-rate` bei einer Dauer von 0 | 0.0, 0.0: gesendet würde `inf`, und der Port behält sein `:init` (N8) ✋ |

[[SZ-05]] bekommt sein zweites Ergebnis, 5.0, 5.0, `inf`, `inf`, und nennt den Kasten nicht mehr; [[SZ-04]] ebenso.

## Was draußen bleibt

| Was | Wohin | Warum |
| --- | --- | --- |
| Zählen, Warnung, Marke, lesbarer Zähler (6.5 Punkt 4) | Kasten `warnings` in [[20-expressions]]; der Zähler zu den Ports von `system` | entschieden; das Modell gibt keine Meldungen aus |
| Finden, wo ein NaN zuerst entstand (6.5 Punkt 4, letzter Satz) | mit den Werkzeugen aus Schritt 4 | sagt nichts darüber, was ein Programm gibt |
| „Hält es an“ (6.5 Punkt 7), und ab welchem Anteil eines Rasters das zählt (6.5 „Offen dazu“) | mit der Leiter aus `ne-abschluss.md` 6.2 | das Modell kennt weder die vier Arten noch den Neubeginn einer Einheit |
| Erkennung am Bitmuster, zusätzlicher Pass, Selbsttest (6.5 Punkt 8) | Issue #657 | wie ein Kernel es tut, sagt nichts über Fuga |
| Formen mit Ersatzwert für Division, `sqrt`, `log` und die anderen (`kern.md` 10.3) | eigenes Paket | 6.5 gibt es an NM; `(finite (/ a b) 0.0)` schreibt dasselbe |
| Blur und Bloom, die endliche Eingänge verlangen (`kern.md` 10.3) | wenn die Bibliothek sie bekommt | es gibt sie noch nicht |
| `explain` und der Hinweis im Preflight (6.5 Punkt 5) | wenn es sie gibt | entschieden, P8 |
| Ein Raster, das zu groß ist | Frage NR-227 | die Frage stellt sich auch ohne Unendlich (P3) |

## Wohin die Sätze kommen

Die Nummern vergibt der Bau; sie stehen, wo ihr Kapitel schon von der Sache spricht, und im neuen Kapitel `98-finite` (FINITE), was in keines passt, vor allem P2 und der Schutz der Zelle. Die Entscheidung bekommt die Nummer ADR-0162. Der Kasten `non-finite` verschwindet.

## Quellen

- `docs/brainstorming/ne-abschluss.md` 6.5 mit „Präzisierung nach der Entscheidung“, 6.3 (Punkt 7, die Tabelle der Senken), 6.2, 5.2b Regel 6 und P9 zum Sample-Takt; `nd-abschluss.md`, Nachtrag „aus NE Schritt 2, fünfter Teil“; `nf-abschluss.md` (bitweise vergleichen); `kern.md` 4.1 Nr. 8 und 10.3 (NF, NG, NM); E8 in `korpus/befunde.md`.
- [[ADR-0017]], [[ADR-0022]], [[ADR-0049]], [[ADR-0079]], [[ADR-0085]], [[ADR-0090]], [[ADR-0091]], [[ADR-0107]], [[ADR-0113]], [[ADR-0124]], [[ADR-0131]] und ADR-0125 (Löcher und Fehler, mit den Regeln `FAIL-08` und `FAIL-11` bis `FAIL-13` und der Zusage `ZS-31`; sie kommen mit PR 706 auf `main`).
- IEEE 754-2019, Abschnitt 9.2.1. Der Text ist nicht frei zugänglich, ich habe ihn nicht vor mir; dieselben Werte verlangt der Anhang F der C-Norm. Darum habe ich den Versuch mit der C-Bibliothek dieses Rechners (glibc) verglichen: 165 Aufrufe von `sqrt` und den zehn Funktionen aus N24, in denen mindestens ein Argument NaN, `inf` oder `-inf` ist. 162 geben dasselbe, die drei anderen sind die aus W6.

## Nachtrag vom 24.12.2026, 23:15 UTC: Die Antwort auf Karte 1

„Die letzte gute Farbe“ (Karte, 24.12.2026, 22:13:47 UTC), Antwort B wie empfohlen. Alle Sätze gelten damit in der Fassung, in der sie oben stehen.

## Nachtrag vom 24.12.2026, 23:15 UTC: Was der Bau anders macht

Der Bau hat gezeigt, wo die Sätze oben eine Lücke lassen. Zwei Sätze kommen dazu, einer steht anders da, und aus einer Frage wird ein Kasten.

> N52: `is-nan`, `finite?` und `finite` liegen in `core`.

Jeder Name der Bibliothek liegt in einem Modul ([[LIB-02]]), und oben steht nicht, in welchem diese drei. In `core` liegt, was ohne `use` da ist, und nach NaN fragt man überall. Der Satz steht in [[FINITE-26]].

> N53: Hält ein Ablauf einen Namen, dessen Wert oder ein Teil davon nie endlich war, gibt der Name vom nächsten Tick an dort den neutralen Wert seines Typs.

Ein Name in einem Ablauf trägt seinen Wert weiter, bis sein `let` zu Ende ist ([[STEP-22]]). Er ist also eine Zelle, aber ohne Startwert, und niemand hat gefragt, was er zeigt, wenn sein Wert NaN war. N5 sagt das für einen `prev` ohne Startwert; N53 sagt dasselbe für den Namen. `(sequence (let [x (/ 1.0 0.0)] (stay x)))` zeigt `inf`, 0.0, 0.0. Der Satz steht in [[STEP-60]].

**N18 steht als Regel für sich** und kann nicht „ihnen“ sagen: „Nichts scheitert an NaN und Unendlich.“ ([[NUM-23]]).

**Ein Raster, das zu groß ist, ist keine offene Frage.** `ne-abschluss.md` 6.6 Punkt 9 sagt: „Ein einzelner Wert über der Größengrenze entsteht nicht, und der Ausdruck scheitert (5.2b).“ Offen ist nur, wie hoch die Grenze liegt; das ist eine Zahl, die noch niemand gemessen hat, und keine Frage an die Sprache. Statt NR-227 steht deshalb der Kasten `raster-limits` in [[67-rasters]]. Das Modell hält an, wo ein Raster mehr als 8192 mal 8192 Texel hätte, auch bei `(rel 100000.0)`. Die Nummer NR-227 bleibt frei.

**Lesarten.** Sie folgen aus den Sätzen und stehen mit einem Beispiel in den genannten Regeln.

1. Was an einem Wert-Port zuletzt hinausging, gehört zum Zustand der Island. Mit `:resume true` hält ein Teil, der nicht endlich ist, also auch über einen Neustart, was er hatte ([[PORT-53]], [[STORE-23]]). Ein Swap ändert daran nichts, solange der Port bleibt.
2. Ein `readback` ist kein `prev`: Der Name, den es liest, zeigt weiter, was sein Ausdruck gibt, und nur das `readback` bekommt den alten Wert. N1 spricht nur vom `prev` ([[FINITE-16]]).
3. Die Funktion hinter [[ZS-29]] (Wiederaufnahme) vergleicht nicht, wo die Island in ihrem ersten Tick nach dem Neustart nichts sendet, weil der Wert nicht endlich ist. `main` beginnt dort neu und liest weiter sein `:init`; das ist kein Verstoß, denn der Satz spricht von der Island.
4. Die Funktion hinter ZS-32 sieht die Zellen von `main`. Ports und `Stored` zeigen nur die Beispiele von [[PORT-53]] und [[STORE-32]]; das steht so in ihrem Grad.

**Kleine Programme.** Die Muster `(/ 1.0 0.0)`, `(/ 0.0 0.0)`, `(finite? …)` und `(finite … …)` kommen dazu, damit der Treiber NaN und Unendlich überhaupt sieht. Sie gelten bis vier Knoten ([[ADR-0061]]): Das sind 85 858 Programme mehr, 3,7 Prozent; bis fünf Knoten wären es 49 Prozent.

**Wo die Sätze stehen.** N1 bis N6 und N39, N40 in [[FINITE-16]], [[FINITE-17]], [[FINITE-12]] bis [[FINITE-15]], [[FINITE-19]], [[FINITE-18]]; N7, N14, N36 bis N38, N42 in [[STATE-44]], [[STATE-43]], [[STATE-45]] bis [[STATE-47]], [[STATE-42]]; N8 bis N10 in [[PORT-53]] bis [[PORT-55]]; N11 in [[STORE-32]]; N12 in [[ZS-24]]; N13 in [[SRC-33]]; N15 in [[SWAP-68]]; N16, N43, N44 in [[ISLAND-42]] bis [[ISLAND-44]]; N17 bis N19 in [[NUM-22]] bis [[NUM-24]]; N20 bis N23 in [[FINITE-01]] bis [[FINITE-04]]; N24 in [[MATH-52]]; N25 bis N28 in [[LIB-60]], [[RASTER-94]], [[LIB-62]] und [[COLL-77]]; N29 bis N35 in [[FINITE-05]] bis [[FINITE-11]]; N41 in [[SRC-34]]; N45 bis N50 in [[FINITE-20]] bis [[FINITE-25]]; N51 in [[ZS-32]].

## Nachtrag vom 25.12.2026, 00:20 UTC: Was die Prüfung des Baus ergab

Eine Durchsicht mit frischem Kontext hielt den Bau gegen die Sätze und fand zwölf Einwände. Die meisten waren Fehler im Code und sind behoben, etwa dass eine Liste mit NaN sich selbst gleich war, entgegen P4. An drei Stellen sagt erst eine Lesart, was gilt; die Zählung geht weiter:

5. Ändert ein Raster in einer Zelle seine Größe, geht in einen neuen Texel womöglich einer ein, der nie endlich war. Dann hat auch der neue keinen alten Wert, und es gilt N4: Er kommt aus dem Startwert ([[FINITE-11]]).
6. An einem Port ist „gar nichts Neues“ (N8) auch das: Es ging noch nichts hinaus, kein Teil ist endlich, und hinaus ginge nur, was schon im `:init` steht. Dann geht keine Nachricht hinaus ([[PORT-53]]).
7. Scheitert das `:init` eines Ports, hat es keinen Teil, der eintreten könnte, und es gilt das „und sonst“ aus N9: der neutrale Wert ([[PORT-54]]).

Dazu drei Folgen der Sätze, die oben nicht ausgeschrieben sind:

- [[PREV-06]] rechnet den Startwert nur, „wenn ein Leser keinen vorigen Wert findet“. Fehlt der Zelle nur ein Teil, findet der Leser für diesen Teil keinen, und der Startwert wird gerechnet (W2, N4).
- Was nach N15 als nie angenommen zählt, kommt auch dann nicht wieder, wenn ein späterer Swap den Schutz von neuem abschaltet ([[SWAP-68]]).
- Auch ein Paar, eine `pose` und eine `camera` haben Felder; ein unendliches Literal darin ist als Startwert `E-ZUSTAND-03` (N39, [[FINITE-19]]).

## Nachtrag vom 25.12.2026, 18:40 UTC: Was dazukam, als das neue `main` hereinkam

Seit der Entscheidung sind andere Pakete auf `main` angekommen, vor allem die Zustände ([[ADR-0145]]), der Text im Bild ([[ADR-0161]]) und die Bilder in einer Zelle nach einem Swap ([[SWAP-64]]). An den Sätzen von [[ADR-0162]] ändert das nichts. Dazu kommen zwei Auslegungen und eine Frage:

- **Ein `states` hält seinen Zustand über den Tick, und nach N51 muss er endlich sein.** Der alte Wert eines Teils ist der aus demselben Fall des Enums (N35). Gibt es keinen, gilt vom nächsten Tick an der neutrale Wert, wie in einem Ablauf (N53): `(states (Zu) ((Zu) (to (Auf (/ 1.0 0.0)) :after 0.0)) …)` ist im Tick des Wechsels `(Auf inf)`, danach `(Auf 0.0)`. Das ist [[FINITE-28]], eine Auslegung.
- **Auch ein Event, das in einem `states` wartet, überdauert den Tick.** Ist eine Zahl darin nicht endlich, geht es verloren, wie bei `gather` (N38). Das ist [[FINITE-27]], eine Auslegung.
- **Was ein Text ist, dessen `:size` oder `:line` Unendlich ist, sagt kein Satz.** Das ist die Frage [[NR-227]]; bis zur Antwort hält das Modell dort an. Die Nummer war oben für das zu große Raster vorgesehen und dann frei geblieben. Bei `:size` NaN gibt es keine Frage: NaN ist nicht größer als 0, und der Text zeichnet nichts ([[LETTER-28]]).

Zwei Folgen der Sätze, die oben nicht ausgeschrieben sind:

- Ein `readback` hält seinen Wert zusammen mit dem Faktor hinter `:scale`. Wo das Modell ihn neben der Zelle aufhebt, steht er als Text, denn ein Faktor, der nicht endlich ist, ist kein Wert, der bleibt ([[GPU-86]]).
- Ändert ein Swap die Größe eines Bildes in einer Zelle, gilt dasselbe wie ohne Swap (Lesart 5): Ein Texel, in den einer eingeht, der nie endlich war, kommt aus dem Startwert ([[SWAP-64]]).
