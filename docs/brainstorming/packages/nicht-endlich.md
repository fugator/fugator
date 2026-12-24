# NaN und Unendlich: Fragen zum Entscheiden

Paket NaN und Unendlich, [Issue #655](https://github.com/fugator/fugator/issues/655). Stand vor der ersten Karte: 24.12.2026, geprüft an 1c807df9, dem Stand des gemeinsamen Laufs in PR 706, der als Nächstes auf `main` kommt (`main` steht bei 4aa9d4c). Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Was mit einer Zahl geschieht, die keine endliche Zahl ist, hast du am 2. Dezember entschieden (`ne-abschluss.md` 6.5): Im Tick rechnet sie weiter, in keiner Zelle bleibt sie stehen. Dieses Paket fragt das nicht noch einmal. Es macht daraus Regeln, die das Modell rechnet.
2. Bis heute hält das Modell an, sobald irgendwo NaN oder Unendlich herauskommt. Mit dem Bau läuft dein Beispiel durch: In Tick 30 kommt `inf` heraus, in Tick 31 geht es mit -1.0 weiter.
3. **Keine Karte.** Kein Programm des Korpus und kein Szenario liefe je nach Antwort anders (gesucht wie unter „Einteilung“ beschrieben). Willst du zu einem Punkt eine, bekommt er eine.
4. An fünf Stellen passen entschiedene Texte nicht ganz zusammen (W1 bis W5). Die wichtigsten zwei: was eine Zelle hält, die noch nie einen endlichen Wert hatte, und ob eine Liste an einem Port wegen eines einzigen schlechten Punkts ganz stehen bleibt.
5. Neu zu schreiben sind nur vier Dinge: `is-nan`, `finite?`, `(finite x ersatz)` und `:nan-guard false` an einer Island. Alles andere geschieht von selbst.
6. Zähler, Meldung und Marke für nicht angenommene Werte bleiben draußen: Das Modell gibt Werte aus und keine Meldungen. Sie bleiben entschieden und stehen im Kasten `warnings`.

## Auf einen Blick

| | Punkt | Empfehlung | Karte |
| --- | --- | --- | --- |
| W1 | Eine Zelle, die noch nie etwas Endliches hatte | es gilt, was beim ersten Mal gilt: der Startwert | keine |
| W2 | Eine Liste oder ein Record an einem Port, ein Teil davon ist nicht endlich | nur dieser Teil behält seinen alten Wert, wie in einer Zelle | keine |
| W3 | Regeln und eine Zusage, die „der vorige Wert“ sagen | der Schutz ist die Ausnahme; die Zusage zu `prev` spricht nur noch über endliche Werte | keine |
| W4 | Ein Drehbuch mit einem Wert, der nicht endlich ist | das Werkzeug lehnt es ab | keine |
| W5 | Drei Funktionen, die von IEEE 754 abweichen | die entschiedenen Regeln der Funktionen gelten weiter | keine |
| P1 | Rechnen im Tick | wie entschieden, nach IEEE 754 | keine |
| P2 | `is-nan`, `finite?`, `finite` | für Zahlen, Vektoren, Farben und je Texel | keine |
| P3 | Was die Funktionen an NaN und Unendlich geben | was IEEE 754 empfiehlt | keine |
| P4 | Vergleichen, kleinstes und größtes Element | NaN ist auch in einer Liste nie gleich; `max-of` lässt es weg wie `max` | keine |
| P5 | Was eine Zelle nimmt | wie entschieden; dazu, wo der alte Wert eines Teils steht | keine |
| P6 | Ein unendliches Literal als Startwert | wie entschieden, `E-ZUSTAND-03` | keine |
| P7 | Operatoren, die sich etwas merken | halten wie eine Zelle, `changed?` wie entschieden ausgenommen | keine |
| P8 | `:nan-guard` | der Name bleibt, nur an der Island, nicht an einer Zelle | keine |
| P9 | Ein Swap, der den Schutz einschaltet | was nicht endlich ist, zählt als nie angenommen | keine |
| P10 | Zeichnen | ein Dreieck mit einer Ecke im Unendlichen deckt nichts | keine |
| P11 | `fit-curve` mit zwei fast gleichen Punkten | das Modell gibt Breiten statt NaN | keine |
| P12 | Eine neue Zusage | nach keinem Tick steht etwas nicht Endliches in einer Zelle | keine |

## Worum es geht

**Umfang.** Punkt 1 deiner Liste vom 24.12.2026, 14:24:17 UTC: „NaN und Unendlich: ne-abschluss.md 6.5 (entschieden 02.12.2026) in Regeln und Modell bringen, danach in die Engine.“ Dieses Paket ist der erste Teil. Die Engine folgt mit den Issues #656 (CPU) und #657 (GPU).

**Stand.** „Heute“ heißt: das Urteil des Modells bei 1c807df9. An jeder Rechnung, die NaN oder Unendlich ergibt, hält es am Kasten `non-finite` an; 41 Beispiele der Regeln zeigen das. Die Ergebnisse unten hat ein Wegwerf-Versuch gerechnet, der die Sätze über das Modell legt; er liegt nicht im Repository und ist kein Teil des Baus. Mit ihm habe ich auch in jedem Beispiel, das heute einen Wert hat, jede `Float` durch NaN, Unendlich und minus Unendlich ersetzt, 14 625 Programme. Außer bei einem Raster von unendlicher Größe (P3) hat jedes ein Ergebnis. **Von Hand** gerechnet sind die Zeilen, die mit ✋ enden: `is-nan`, `finite?` und `finite`, die Ports, das Vergleichen in Listen, `min-of` und `max-of`, der Swap und die Befunde des Prüfers.

**So liest du es.** `inf` ist Unendlich, `-inf` minus Unendlich, wie `str` sie schreibt ([[TEXT-11]], [[TEXT-20]]); ein Beispiel schreibt sie unter `value=` ebenso. Wo in einer Reihe NaN oder `inf` steht, ist es der Wert in diesem Tick; was die Zelle danach hält, zeigt der nächste. „6.5“ ist der Abschnitt in `ne-abschluss.md`. Sätze in „…“ mit einer Stelle dahinter sind entschiedener Text, wörtlich. Die Sätze, die Regeln würden, heißen N1 bis N36.

**Zusagen.** [[ZS-10]] (Noch einmal gleich) hält: Der Schutz ist eine Funktion des neuen und des alten Werts, und N11 nimmt den Bits eines NaN, was zwei Prozessoren verschieden setzen könnten. [[ZS-30]] (Gehalten gleich) hält: Verglichen wird bitweise, und jedes NaN hat dieselben Bits. [[ZS-24]] (`prev` verschiebt um einen Tick) hält nicht mehr, wie es dasteht; das ist W3. [[ZS-20]] bis [[ZS-23]] halten, weil die Hülle denselben Wert sieht wie das, was sie umhüllt. Zu den Zusagen zum Swap, [[ZS-26]] bis [[ZS-28]], sagt P9 etwas; [[ZS-29]] (Wiederaufnahme) hält, weil ein Snapshot Zellen sichert, und was darin steht, ist schon geschützt. [[AN-03]] ist nicht berührt: Dass WGSL über NaN nichts zusagt, gehört zu #657. Mit dem Bau wird der Pull Request Klasse C, weil Programme, die heute anhalten, ein Ergebnis bekommen; heute ist er Klasse A.

## Einteilung: welche Punkte eine Karte bekommen

Eine Karte bekommt ein Punkt, wenn man seine Antwort beim Schreiben oder auf der Bühne merkt, gezeigt an einem Programm eines Szenarios oder des Korpus ([[ADR-0079]] Satz 1). Gesucht habe ich in allen Programmen unter `docs/brainstorming/korpus/` samt `neu/` und `projekt/` und in den Szenarien `docs/product/SZ-*.md`:

| Wo es vorkommen kann | Was geschieht | Warum die Antwort dort gleich bleibt |
| --- | --- | --- |
| `19-fehler`, Fall 3: `(select (is-nan x) (rgb 0 0 0) x)` in einer Rückkopplung | der Texel wird schwarz | entschieden: „E8 und Korpus `19`, Fall 3, bleiben gültig.“ (6.5); das `select` steht vor der Zelle, der Schutz greift nie |
| `26-schwarm`: `(normalize d)` mit `d` gleich 0, wenn ein Finger genau auf einem Boid liegt | `vel` und `pos` dieses Boids werden NaN | der Boid hat einen alten Platz und behält ihn (6.5 Fall 4, entschieden); weder W1 noch W2 kommt vor |
| [[SZ-04]]: „ein Texel wird NaN“ | „der Texel behält seinen alten Wert“ | entschieden (6.5 Fall 1) |
| [[SZ-05]]: `(/ 10.0 abstand)` mit `abstand` 0.0 | 5.0, 5.0, `inf`, `inf` | es steht in keiner Zelle |
| die Ports, die eine Liste oder einen Record senden (`01`, `04`, `15`, `16`, `33`, `34`, `36`, `38`, [[SZ-07]], [[SZ-11]], [[SZ-16]], [[SZ-17]]) | die Zahlen kommen vom Stift, aus der Kamera oder aus Rechnungen mit einer Grenze, etwa `(max 0.0001 (length d))` in `33` | Geräte liefern nichts, was nicht endlich ist ([[DEVICE-41]]) |
| `18` und [[SZ-02]]: `(min 1.0 (+ (prev lvl 0.0) (/ dt attack)))` mit `attack` 0; [[SZ-08]]: `(clamp (/ x o) 0.0 1.0)` mit einer Überlappung `o` von 0 | die Division gibt Unendlich, `min` und `clamp` machen daraus 1.0 | entschieden ([[LIB-14]], [[LIB-16]]); in die Zelle geht nur 1.0 |
| `08`, `16`, `18`, `28`, `32` und [[SZ-07]] mit `smooth`, `14` und `18` mit `history`, `03` mit `retain`, `19` mit `debounce` | was hineingeht, kommt von Geräten, Controls oder Rechnungen ohne Division | nichts davon wird NaN |

`:nan-guard` schreibt kein Programm, und `every-when` steht nur in [[SZ-01]] und [[SZ-02]], ohne eine Division darin. Darum bekommt nach Satz 1 und 4 kein Punkt eine Karte. W1 bis W5 stehen für sich, weil dort entschiedene Texte aufeinandertreffen. Willst du zu einem Punkt doch eine Karte, bekommt er eine (Satz 5); am ehesten lohnt sie sich bei W2.

## Wurzeln und Konflikte

Die Wurzel des Pakets ist entschieden: „NaN und Unendlich gibt es damit nur innerhalb eines Ticks.“ (6.5 Punkt 2). An ihr hängt alles andere. Fünf Stellen brauchen trotzdem deinen Blick.

### W1 Eine Zelle, die noch nie etwas Endliches hatte

**Der Konflikt.** 6.5 Punkt 3 sagt, dass die Zelle „ihren alten“ Wert behält. Die Präzisierung danach sagt „beim ersten Mal gibt es keinen“ und regelt den Fall, dass der *Startwert* nicht endlich ist: Dann „gilt stattdessen der neutrale Wert des Typs“. Offen bleibt der andere Fall: Der Startwert ist gut, aber der erste *neue* Wert ist NaN. Was hält die Zelle dann? Der Startwert steht nicht in ihr; ihn schreibt jeder Leser selbst, und zwei Leser dürfen verschiedene schreiben ([[PREV-04]]).

**Empfehlung.** Es ist, als wäre noch nichts geschehen. Punkt 3 sagt selbst, woher das kommt: „Das ist dieselbe Regel wie bei einem gescheiterten Ausdruck (5.2b Regel 6), nur kleiner“. Für einen gescheiterten Ausdruck ist der Fall schon geregelt (`FAIL-12`): Gab es noch keinen Wert, liest `prev` seinen Startwert. Dasselbe gilt dann für einen Teil: Ein Vektor in einem Record, der noch nie endlich war, kommt aus dem Startwert, von derselben Stelle.

> N1: Hat eine Zelle seit dem Anfang oder dem letzten Reset noch nichts Endliches angenommen, gilt für sie, was beim ersten Mal gilt.
>
> N2: Fehlt nur einem Teil eines Werts ein alter, liest ein `prev` ihn aus seinem Startwert, von derselben Stelle.
>
> N3: Steht dort keiner oder ist er nicht endlich, ist der Teil der neutrale Wert seines Typs.
>
> N4: Ist der Startwert einer Zelle nicht endlich, gilt stattdessen der neutrale Wert des Typs.

N4 ist der Satz der Präzisierung, wörtlich. Der neutrale Wert ist der aus [[RASTER-44]], also 0 bei Zahlen, Vektoren und Farben. „Was beim ersten Mal gilt“ heißt bei `prev`: der Startwert, in jedem Tick neu gelesen ([[PREV-06]]); bei `every-when`: Der Körper läuft im nächsten Tick wieder, wie nach einem ersten Lauf, der scheitert (`FAIL-13`); bei `smooth`, `debounce`, `history` und `delay`: Sie beginnen beim nächsten Mal neu, was [[NATIVE-10]] für `delay` schon sagt.

| Programm | Ticks |
| --- | --- |
| `x` ist NaN, NaN, 5.0, 5.0; daneben `[(prev x 1.0) (prev x 2.0)]` | [1 2], [1 2], [1 2], [5 5] |
| `(let [x (+ (prev x (/ 1.0 0.0)) 1.0)] x)` | 1.0, 2.0, 3.0: der Startwert ist 0.0 (N4) |
| `v` ist immer `(vec2 NaN 1.0)`; daneben `(prev v (vec2 3.0 inf))` | (0 0), (0 0): der Startwert ist als Ganzes nicht endlich (N4) |
| `xs` ist immer `[2.0 NaN]`; daneben `(prev xs [5.0 6.0])` | [5 6], [2 6], [2 6]: die 6.0 kommt aus dem Startwert (N2) |
| `xs` ist erst `[1.0]`, dann `[2.0 NaN]`; daneben `(prev xs [9.0])` | [9], [1], [2 0], [2 0]: Platz 1 gibt es im Startwert nicht (N3) |
| `(every-when c x)`, `c` wahr in Tick 1, 3 und 5, `x` ist `inf`, 2, 3, 4, 5, 6 | `inf`, 2, 3, 3, 5, 5: Tick 1 hält nichts, also läuft der Körper in Tick 2 noch einmal |
| `x` ist 1, 5, 1, NaN, 1, 1, mit einem Reset in Tick 4; darin `(prev x 9.0)` | 9, 1, 5, 9, 9, 1: Der Reset leert die Zelle, das NaN füllt sie nicht (`FAIL-11`) |

**Warum.** Ein Satz für beides, das Fehlen und das Nicht-Endliche; wer den einen kennt, kennt den anderen. **Gegenposition.** Die Zelle hielte beim ersten Mal gleich den neutralen Wert, 0. Das wäre für die Engine einfacher, weil jede Zelle immer gefüllt ist. Aber dann spränge ein Filter mit dem Startwert 0.5 wegen eines NaN im ersten Tick auf 0, und derselbe Satz „behält den alten“ hieße an zwei Stellen Verschiedenes. Für die Engine reicht es, in der leeren Zelle das NaN stehen zu lassen: Sein Bitmuster heißt dort „leer“.

### W2 Ports: ganz oder je Teil

**Der Konflikt.** 6.5 Punkt 6 sagt von den Senken: „An jeder anderen Senke fehlt der Wert für diese Sendung, und es gilt 6.3: Ein Strom hält seinen letzten Wert, ein Ereignis wird nicht gesendet.“ Der Ausgang einer Island ist eine Senke ([[ADR-0085]] P7), und „Fehlt einem `send` sein Wert, behält ein Wert-Port seinen Wert“ (`FAIL-08`). Wörtlich genommen bleibt also eine Liste von tausend Punkten ganz stehen, solange ein einziger davon NaN ist. Punkt 3 will genau das an einer Zelle nicht, und der Abschnitt über den Blueprint sagt, warum: Das ganze Raster zurückzurollen „hielte eine Rückkopplung wegen eines Texels an, und bei einer Ursache, die bleibt, für immer.“

**Empfehlung.** Ein Wert-Port nimmt an wie eine Zelle: Nur der schlechte Punkt behält seinen alten Platz, die anderen laufen weiter. Eine Nachricht an einen Event-Port hat keinen alten Wert, an dem sich ein Teil festhalten könnte; sie geht gar nicht hinaus, wie es Punkt 6 und [[DEVICE-99]] sagen. `Save` steht in der Tabelle von 6.3 bei den Befehlen, „nichts senden“.

> N5: Ein Wert-Port einer Island nimmt an, was eine Zelle annähme, auch unter `:nan-guard false`.
>
> N6: Eine Nachricht an einen Event-Port, in der eine Zahl nicht endlich ist, wird nicht gesendet.
>
> N7: Ein `Save`, in dessen Wert eine Zahl nicht endlich ist, wird nicht ausgeführt.

Ist gar nichts Neues daran, etwa bei einer einzelnen Zahl, wird nichts gesendet, und `:read :all` sieht auch nichts ([[PORT-03]]). Ist nur ein Teil schlecht, geht eine Nachricht hinaus, mit dem alten Teil darin. „Auch unter `:nan-guard false`“, weil 6.5 Punkt 5 den Schutz der Zellen abschaltet und Punkt 2 trotzdem gilt: „Eine Senke sendet sie nicht“. Was ein Port für Raster zwischen Islands tut, kennt das Modell nicht (Kasten `island-rasters`); der Satz gilt dort ebenso.

| Eine Island sendet | `main` liest in seinen ersten Ticks, `:init` zuerst |
| --- | --- |
| 1.0, `inf`, -1.0, an `(n Float :init 0.0)` | 0.0, 1.0, 1.0, -1.0 ✋ |
| `[1 5]`, `[2 NaN]`, `[3 5]`, an `(xs (List Float) :init [0.0])` | [0], [1 5], [2 5], [3 5]; wörtlich nach Punkt 6 wäre es [0], [1 5], [1 5], [3 5] ✋ |
| `[1 NaN]` in jedem Tick, an denselben Port | [0], [1 0], [1 0] (N3) ✋ |
| `(Beat :strength NaN)` an einen Event-Port | nichts ✋ |

**Warum.** Dieselbe Regel an der Zelle und am Port; wer eine Simulation aus `main` in eine Island verschiebt, bekommt dasselbe Bild. **Gegenposition.** Wörtlich nach Punkt 6 bleibt alles stehen. Das ist ein Satz weniger, und nie stehen ein alter und ein neuer Teil nebeneinander. Es hält aber die ganze Show an, solange die Ursache bleibt, und die merkt niemand, weil es keine Meldung im Bild gibt.

### W3 Was „der vorige Wert“ sagt

**Der Konflikt.** Dreizehn entschiedene Sätze sagen „der vorige Wert“ oder „der letzte Wert“, ohne den Schutz zu nennen, und eine Zusage sagt es als Gesetz. [[PREV-01]]: „`(prev e start)` ist der Wert von `e` bei der vorigen Aktivierung“. War der NaN, ist es das seit dem 2. Dezember nicht mehr. Ebenso [[EVERY-02]] („dazwischen hält der Wert“), [[STATE-12]], [[STATE-24]], [[STATE-27]], [[STATE-28]], [[STATE-29]], [[FADE-35]], [[FADE-43]], [[GPU-50]], [[PORT-04]], [[PORT-12]] und `FAIL-12`.

**Empfehlung.** Die dreizehn Sätze bleiben, wie sie sind; der Schutz ist die Ausnahme, die für alle gilt, und steht einmal in seinen eigenen Regeln (P5, P7). Jede der dreizehn Regeln bekommt einen Verweis und ein Beispiel. Die Zusage [[ZS-24]] muss ihren Bereich enger ziehen, denn eine Zusage, die für ein Programm nicht hält, ist falsch:

> N8 (neuer Wortlaut von [[ZS-24]]; neu ist das Wort „endlichen“): Für einen Ausdruck `p`, der weder selbst noch über etwas, das er aufruft, `random` oder `new-id` aufruft und in jedem Tick einen endlichen Wert derselben Art gibt, `Int`, `Float` oder `Bool`, einen Namen `v`, der in `p` nicht vorkommt, und einen Startwert `s` dieser Art gibt `(let [v p] (prev v s))` im ersten Tick `s` und danach in jedem Tick den Wert, den `p` im Tick davor gab.

| Programm | Ticks |
| --- | --- |
| `p` ist 1.0, `inf`, 3.0, 4.0; `(let [v p] (prev v 0.0))` | 0.0, 1.0, 1.0, 3.0; nach dem heutigen Wortlaut wäre es 0.0, 1.0, `inf`, 3.0 |

**Warum.** Dreizehn Sätze mit „außer er war nicht endlich“ zu verlängern sagt nichts Neues und muss bei der nächsten Regel wieder jemand wissen. Der Wortlaut von [[ZS-24]] ist entschieden ([[ADR-0049]]); die Entscheidung dieses Pakets ersetzt ihn, wie es `record-decision` vorsieht.

### W4 Ein Drehbuch mit NaN

**Der Konflikt.** Z7 in [[ADR-0090]] sagt: „Keine Quelle liefert NaN“, und das Dokument dazu, „das Werkzeug lehne einen Wert des Drehbuchs ab, der nicht endlich ist, und `check` melde dann `CRASH`“. [[ADR-0091]] Folge 3 sagt: „Ein Wert, der nicht endlich ist, wird nicht abgelehnt“, mit der Begründung, dass das Modell vorher am Kasten `non-finite` anhält. Der Kasten fällt weg, und mit ihm die Begründung.

**Empfehlung.** Zurück zum ersten Satz. Ein Drehbuch, das ein Gerät NaN liefern lässt, beschreibt etwas, das es nicht gibt ([[DEVICE-41]]).

> N9: Das Werkzeug lehnt ein Drehbuch ab, in dem ein Wert nicht endlich ist.

Zwei Sitzungen in [[72-sources]] zeigen heute den Halt, `;; @ 1 g n (/ 1.0 0.0)` und ein Literal über dem Bereich; sie zeigen dann die Ablehnung. ✋

### W5 Drei Funktionen, die von IEEE 754 abweichen

**Der Konflikt.** 6.5 Punkt 1: „Im Tick sind NaN und Unendlich gewöhnliche Werte nach IEEE 754.“ Drei Regeln der Mathematik sagen an einzelnen Stellen etwas anderes als IEEE 754-2019, Abschnitt 9.2.1, seit dieses Modell Unendlich als Argument bilden kann: [[MATH-15]] gibt bei `pow` „mit einer negativen Basis und einem Exponenten, der keine ganze Zahl ist“ NaN, IEEE bei der Basis minus Unendlich aber `inf` oder 0.0. [[MATH-16]] gibt für `(atan2 -0.0 x)` mit negativem `x` π, IEEE −π. [[MATH-18]] gibt für `(pow -0.0 -1.0)` Unendlich, IEEE minus Unendlich.

**Empfehlung.** Die drei Regeln gelten weiter. Sie sind entschieden ([[ADR-0107]]), sie sind einfacher, und kein Programm merkt den Unterschied. Der Satz dazu ist N16 in P3: IEEE gilt, „außer wo eine Regel es anders sagt“.

| Ausdruck | Ergebnis | IEEE 754 empfiehlt |
| --- | --- | --- |
| `(pow (/ -1.0 0.0) 0.5)` | NaN | `inf` |
| `(atan2 -0.0 (/ -1.0 0.0))` | 3.1415927410125732 | -3.1415927410125732 |
| `(pow -0.0 -1.0)` | `inf` | `-inf` |

## Die Punkte

### P1 Rechnen im Tick

> N10: Im Tick sind NaN und Unendlich gewöhnliche Werte nach IEEE 754. Nichts scheitert an ihnen.
>
> N11: Wo die Bits einer `Float` zählen, hat jedes NaN dieselben, 0x7FC00000.

N10 ist 6.5 Punkt 1, wörtlich. N11 folgt aus Punkt 9 („NaN-Bits unterscheiden sich zwischen Prozessoren“) und aus [[RAND-06]], wo der Hash eines NaN schon dieses Wort nimmt: `changed?` vergleicht bitweise, und ein NaN, das zwei Rechnungen verschieden schreiben, zählte sonst als Änderung.

| Programm | Ergebnis |
| --- | --- |
| dein Beispiel, `(let [n (+ (prev n 0) 1)] (/ 1.0 (- 30.0 (float n))))` | Tick 29: 1.0, Tick 30: `inf`, Tick 31: -1.0, Tick 32: -0.5 |
| `[(/ 0.0 0.0) (/ 1.0 0.0) (/ -1.0 0.0) (/ 1.0 -0.0)]` | [NaN `inf` `-inf` `-inf`] |
| `(* 0.0 (/ 1.0 0.0))`, `(- (/ 1.0 0.0) (/ 1.0 0.0))` | NaN, NaN |
| `340282356779733661637539395458142568448.0`, ein Literal über dem Bereich | `inf` ([[NUM-10]]) |

Der Wert von `main`, den `play` und `value=` zeigen, ist der gerechnete, auch wenn er NaN ist. Was ein Ausgang daraus macht, sagen [[DEVICE-97]] bis [[DEVICE-99]]: Im Bild wird es schwarz, im Klang still.

### P2 `is-nan`, `finite?` und `finite`

6.5 Punkt 1: „Es gibt `(is-nan x)`, `(finite? x)` und `(finite x ersatz)` (E8), auf CPU und GPU.“ Offen ist, was sie an einem Vektor geben. Empfehlung: Sie sehen ihn als Ganzes und geben ein `Bool`, wie der Schutz ihn als Ganzes sieht. Nur so geht `(if (finite? p.pos) …)`, und nur so läuft `(select (is-nan x) (rgb 0 0 0) x)` aus `19-fehler`, wo `x` ein Bild ist und `select` je Texel ein `Bool` braucht.

> N12: `(is-nan x)` ist wahr, wenn eine Zahl in `x` NaN ist.
>
> N13: `(finite? x)` ist wahr, wenn jede Zahl in `x` endlich ist.
>
> N14: `(finite x ersatz)` ist `x`, wenn jede Zahl in `x` endlich ist, und sonst `ersatz`.
>
> N15: `x` ist an allen dreien eine `Float`, ein Vektor aus `Float` oder eine `Color` und `ersatz` vom selben Typ; sonst ist es `E-TYP-09`.

Über einem Raster gelten sie je Texel, wie jeder Operator dieser Art ([[RASTER-31]]).

| Programm | Ergebnis |
| --- | --- |
| `x` ist 1.0, NaN, 3.0; `(finite x 0.0)` | 1.0, 0.0, 3.0 ✋ |
| `(finite (vec2 (/ 0.0 0.0) 1.0) (vec2 5.0 5.0))` | (5.0 5.0) ✋ |
| `[(is-nan (/ 1.0 0.0)) (finite? (/ 1.0 0.0)) (is-nan (/ 0.0 0.0))]` | [false false true] ✋ |
| ein Raster `2x1[NaN;3.0]`; `(finite r 0.0)` | `2x1[0.0;3.0]` ✋ |
| `(let [n 1] (is-nan n))` | `E-TYP-09` in Zeile 1: `n` ist ein `Int` ✋ |

Gegenposition: `is-nan` je Komponente, mit einem Vektor aus `Bool` als Ergebnis, wie in WGSL. Fuga hat keinen solchen Vektor.

### P3 Was die Funktionen geben

[[MATH-15]] bis [[MATH-19]] und [[MATH-22]] sagen, was an endlichen Stellen ohne reellen Wert herauskommt. Was die Funktionen geben, wenn das *Argument* nicht endlich ist, hat das Paket Rechnen und Farbe verschoben, „wenn das Modell sie bilden kann“ (`bibliothek-2.md`). Jetzt kann es das.

> N16: `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `exp`, `log`, `pow` und `sqrt` geben für ein Argument, das nicht endlich ist, was IEEE 754-2019 in Abschnitt 9.2.1 dafür nennt, außer wo eine Regel es anders sagt.
>
> N17: `floor`, `ceil` und `round` geben ein Argument, das nicht endlich ist, unverändert zurück.
>
> N18: Wo eine Regel aus einer `Float` eine ganze Zahl macht, etwa die Größe eines Rasters oder den Platz eines Texels, gelten [[LIB-25]] und [[LIB-26]]: außerhalb des Bereichs die nähere Grenze, bei NaN 0.

| Ausdruck | Ergebnis |
| --- | --- |
| `sin`, `cos`, `tan`, `asin`, `acos` von `inf` | NaN |
| `(atan inf)`, `(atan2 1.0 -inf)`, `(atan2 inf inf)` | 1.5707963705062866, 3.1415927410125732, 0.7853981852531433 |
| `(exp inf)`, `(exp -inf)`, `(log inf)`, `(sqrt inf)`, `(log -inf)` | `inf`, 0.0, `inf`, `inf`, NaN |
| `(pow 1.0 NaN)`, `(pow NaN 0.0)`, `(pow 2.0 -inf)` | 1.0, 1.0, 0.0 |
| `(floor NaN)`, `(ceil inf)`, `(round -inf)`, `(fract inf)` | NaN, `inf`, `-inf`, NaN |
| `(floor-int NaN)`, `(int -inf)`, `(round-int inf)` | 0, -2147483648, 2147483647 ([[LIB-25]], [[LIB-26]]) |
| `(min NaN 1.0)`, `(min 1.0 NaN)`, `(clamp NaN 0.0 1.0)` | 1.0, 1.0, 0.0 ([[LIB-14]], [[LIB-16]]) |
| `(smoothstep 0.0 1.0 inf)`, `(smoothstep 0.0 1.0 NaN)`, `(lerp 0.0 1.0 inf)` | 1.0, 0.0, NaN: aus ihren Formeln |
| `(sum [1.0 NaN])`, `(mean [1.0 inf] :else 0.0)` | NaN, `inf` |
| `(generate (rel NaN) …)` | ein Raster mit 1×1 Texel ([[RASTER-18]]: „mindestens 1“) |
| `(sample a (vec2 inf 0.5) :filter :nearest)`, mit NaN statt `inf` | der letzte Texel der Zeile, der erste |
| dasselbe mit dem gewöhnlichen Filter | NaN: Er mischt mit f = t − ⌊t⌋ ([[RASTER-49]]) |

Alles andere folgt aus den Formeln, die schon dastehen. `(rel inf)` verlangt ein Raster mit 2147483647 Texeln in jeder Richtung. Was mit einem Raster geschieht, das zu groß ist, sagt heute kein Text, auch nicht bei `(rel 100000.0)`; das gehört nicht zu diesem Paket.

### P4 Vergleichen, kleinstes und größtes Element

[[ADR-0022]]: „ein NaN ist nie gleich, auch nicht mit sich selbst“. Das gilt auch in einer Liste, einem Record und einer Map, und `min-of` und `max-of` sollen NaN behandeln wie `min` und `max`; [[COLL-62]] spricht ausdrücklich nicht davon.

> N19: Zwei zusammengesetzte Werte sind für `=` nicht gleich, wenn irgendwo in ihnen ein NaN steht.
>
> N20: Ist im Baum von `min-of` oder `max-of` eine der beiden verglichenen Zahlen NaN und die andere nicht, kommt das Element mit der anderen heraus.

| Ausdruck | Ergebnis |
| --- | --- |
| `(let [a [(/ 0.0 0.0)]] (= a a))` | false ✋ |
| `(max-of [(/ 0.0 0.0) 3.0] :else 0.0)`, `(max-of [3.0 (/ 0.0 0.0)] :else 0.0)` | 3.0, 3.0; ohne N20 wäre das erste NaN und das zweite 3.0 ✋ |
| `(sort-by [1.0 NaN 0.5] (fn [x] x))` | [0.5 1.0 NaN] ([[DATA-22]], entschieden) ✋ |

### P5 Was eine Zelle nimmt

Fast alles steht wörtlich in 6.5 Punkt 3:

> N21: Wäre der neue Wert einer Zelle am Ende des Ticks nicht endlich, behält sie ihren alten.
>
> N22: Das gilt für die Zahl selbst oder, wenn die Zahl Teil eines Vektors, einer Farbe oder eines Texels ist, für diesen als Ganzes; Felder eines Records und Elemente einer Sammlung einzeln.
>
> N23: Ein Raster mit einem schlechten Texel behält genau diesen Texel.
>
> N24: „Endlich“ heißt: im Format der Zelle darstellbar (bei 16 Bit Float bis 65504).

(In N22 heißt es statt „Sie gilt“ „Das gilt“, damit der Satz allein stehen kann.) Zwei Dinge sagt Punkt 3 nicht: was mit einem Enum ist und welcher alte Teil zu welchem neuen gehört.

> N25: Was in einem Fall eines Enums steht, zählt wie Felder eines Records, und die Eckpunkte einer `Curve` oder eines `Mesh` zählen wie Elemente einer Liste.
>
> N26: Der alte Wert eines Teils ist der an derselben Stelle: dasselbe Feld, derselbe Platz einer Liste, derselbe Schlüssel einer Map, derselbe Platz eines Pools mit derselben Generation, derselbe Fall eines Enums, der Texel, den ein `prev` dort läse.

| Programm; in Tick 3 kommt NaN oder `inf` | Ticks 1 bis 5 |
| --- | --- |
| `x` zählt um 1.0 weiter, `(+ (prev x 0.0) …)` | 1, 2, NaN, 3, 4 |
| `x` wächst je Tick auf das 10¹⁵-Fache, ab Tick 4 halbiert es sich (6.5 Fall 2) | 1·10¹⁵, 1·10³⁰, `inf`, 5·10²⁹, 2,5·10²⁹ |
| ein `Vec2`, nur die erste Zahl wird NaN | (0 1), (0 2), (NaN 3), (0 3), (0 4): der Vektor behält sich ganz |
| ein Record mit `pos` und `alter`, `pos` wird NaN | `alter` ist 1, 2, 3, 4, 5; `pos.x` ist 1, 2, NaN, 3, 4 |
| eine Liste, ihr erstes Element wird `inf` | [1 2], [2 4], [`inf` 6], [3 8], [4 10] |
| ein Raster mit zwei Texeln, der linke wird `inf` | [1;1], [2;2], [`inf`;3], [3;4], [4;5] |
| ein Bild aus `Color`, in jedem Tick mal 30000, ab Tick 3 mal 0.5 | 30000, `inf`, 15000, 7500: in Tick 2 wäre es 900 000 000, über 65504 |
| ein Enum, erst `(Punkt)`, dann `(Kreis inf)`; daneben `(prev f (Kreis 7.0))` | (Kreis 7), (Punkt), (Kreis 7), (Kreis 7): `Punkt` hat keinen Radius, also nach N2 der aus dem Startwert |

**Eine Falle, die bleibt.** In einer Liste gehört ein Teilchen zu seinem Platz, nicht zu sich selbst. Fällt in Tick 3 das erste von zweien weg und wird das zweite im selben Tick NaN, rückt es auf Platz 0 und bekommt dort den alten Wert des ersten: Es springt von 22.0 auf 13.0 statt auf 23.0. In einem Pool geschieht das nicht, weil dort jedes seinen Platz behält, und der Korpus hält Teilchen in Pools (`02`, `22`, `26`, [[SZ-03]], [[SZ-12]]). In einer Liste hilft `(with p :x (finite neu p.x))`: Dann greift der Schutz nie.

### P6 Ein unendliches Literal als Startwert

Die Präzisierung zu 6.5: „Steht ein nicht endlicher Startwert als Literal im Text, meldet `check` das bei eingeschaltetem Schutz als Fehler.“ Ein Literal für NaN gibt es in Fuga nicht; gemeint sein kann nur eine Zahl, die zu Unendlich gerundet wird ([[NUM-10]]), also ab etwa 3,4 · 10³⁸.

> N27: Steht im Startwert einer Zelle ein Literal, das zu Unendlich gerundet wird, meldet der Prüfer dort `E-ZUSTAND-03`, außer unter `:nan-guard false`.
>
> N28: Das `:init` eines Ports, der `:default` eines Controls und das `:else` eines `Stored` gelten wie der Startwert einer Zelle mit Schutz.

| Programm | Ergebnis |
| --- | --- |
| `(let [x 1.0] (prev x 400000000000000000000000000000000000000.0))` | `E-ZUSTAND-03` in Zeile 1 ✋ |
| `(let [x 1.0] (prev x (/ 1.0 0.0)))` | 0.0, 1.0, 1.0: gerechnet, kein Literal, also N4 |
| `(Control c :default (/ 0.0 0.0) :range [0 1])` | `E-QUELLE-01` in Zeile 1: NaN und Unendlich liegen in keinem Bereich ([[SRC-12]]) |
| `(Control c :default (/ 0.0 0.0))`, gelesen mit `(control c)` | 0.0 (N4) ✋ |

„Im Startwert“ heißt an jeder Stelle darin, auch in `(vec2 400…0.0 0.0)`. `E-ZUSTAND-03` ist frei.

### P7 Operatoren, die sich etwas merken

[[ADR-0113]] W6 hat das entschieden, als das Modell noch kein NaN kannte: „`changed?` vergleicht mit dem Wert, den x wirklich hatte, auch wenn er NaN war […]. Alles andere hält seinen Zustand wie eine Zelle.“ Das Dokument dazu nennt neben `changed?` auch `debounce`: „Damit ist es, mit `debounce`, das einzige, was sich hier etwas merkt, das ein `prev` nicht hielte.“ In die Entscheidung kam nur der erste Halbsatz; die Empfehlung folgt dem Dokument, denn `debounce` zählt „seit der letzten Änderung von x“ ([[STATE-28]]), und ein NaN, das steht, ändert sich nicht.

> N29: Was ein Operator für die nächste Aktivierung behält, nimmt er an wie eine Zelle, außer dem Wert, mit dem `changed?` und `debounce` vergleichen.
>
> N30: Ist die Zeit in Sekunden an `smooth`, `debounce` oder `retain` NaN, gilt 0.0.

N30 sagt, was [[NATIVE-11]] für `delay` sagt. Für `history` und `delay` ist der alte Wert eines neuen Eintrags der vorige Eintrag.

| Programm; `x` ist 1.0, NaN, NaN, 2.0 | Ticks 1 bis 4 |
| --- | --- |
| `(changed? x)` | false, true, false, true |
| `(history x :depth 3)` | [1 1 1], [NaN 1 1], [NaN 1 1], [2 1 1] |
| `(smooth x 0.0)` | 1, NaN, NaN, 2 |

Die drei Zeilen stehen so schon im Dokument zu [[ADR-0113]], von Hand gerechnet; der Versuch gibt dasselbe.

| Programm | Ticks |
| --- | --- |
| `x` ist 2.0, in Tick 3 NaN; `(smooth x 0.5)` | 2, 2, NaN, 2, 2 |
| `x` ist 1.0, ab Tick 4 NaN; `(debounce x 0.02)` | 1, 1, 1, 1, 1, NaN: Zwei Ticks nach der Änderung sind 0.02 s um |
| `x` ist 1, 2, NaN, NaN, 5, 6; `(delay x 0.05)` | 1, 1, 1, 1, 2, 2 (wie im Dokument zu [[ADR-0131]]) |
| `x` ist 1, 2, 3; `(smooth x (/ 0.0 0.0))` und `(debounce x (/ 0.0 0.0))` | 1, 2, 3 und 1, 2, 3 (das zweite ✋) |
| `x` ist 1, 2, 3; `(smooth x (/ 1.0 0.0))` und `(debounce x (/ 1.0 0.0))` | 1, 1, 1: Eine unendliche Zeit ist nie um |
| `(readback (sum g) 7.0)`, die Summe ist 1, `inf`, 3, 4 | 7, 1, 1, 3, 4 |

### P8 Der Name `:nan-guard` und wo er steht

6.5 Punkt 5: „Abschaltbar im Text, nicht nach Modus: `:nan-guard false` an der Island“. `kern.md` 10.3 gibt zwei Fragen weiter: „der Name der Angabe `:nan-guard` (sie prüft auch Unendlich) und ob sie an einer einzelnen Zelle stehen kann“.

**Empfehlung zum Namen.** Er bleibt. Er steht so in 6.5, in `kern.md` 4.1 Nr. 8 und in [[ISLAND-12]], und NaN ist das Wort, das jeder kennt. `:finite-guard` wäre genauer; dafür müsste ein entschiedenes Wort weichen, das in keinem Programm vorkommt.

**Empfehlung zum Ort.** Nur an der Island. Eine Zelle gehört ihrem Namen und kann viele Leser haben ([[PREV-04]]); stünde die Angabe an einem `prev`, müssten alle Leser sie gleich schreiben. Wer „noch kein Treffer“ mit Unendlich sagen will, hat, was 6.5 unter „Grenzen“ nennt: „dafür `Option` oder eine große Zahl, oder der Schutz ist an dieser Island aus.“

> N31: In einer Island mit `:nan-guard false` nehmen die Zellen auch an, was nicht endlich ist.
>
> N32: Hinter `:nan-guard` steht `true` oder `false`; `:nan-guard true` gilt wie keine Angabe.

N32 ist gebaut wie [[STORE-25]] zu `:resume`; alles andere dahinter ist `E-FORM-03`. `main` hat keinen Kopf, an dem die Angabe stehen könnte, und ist immer geschützt.

| Programm | Ergebnis |
| --- | --- |
| in einer Island mit `:nan-guard false`: `x` ist `(+ (prev x 0.0) (/ 1.0 0.0))`, und sie sendet 1.0, wenn `(= x x)`, sonst 2.0 | `main` liest 0.0, 1.0, 1.0, 1.0: `x` bleibt Unendlich, und Unendlich plus Unendlich ist Unendlich |
| dieselbe Island sendet `x` selbst | `main` liest immer nur das `:init` (N5) ✋ |
| `(defisland s … :nan-guard :off …)` | `E-FORM-03` ✋ |

`explain` und der Hinweis im Preflight aus Punkt 5 („`check` nennt im Preflight Islands mit Rückkopplung und abgeschaltetem Schutz“) bleiben entschieden; ein Preflight gibt es im Modell noch nicht.

### P9 Ein Swap, der den Schutz einschaltet

Nimmst du `:nan-guard false` weg, während die Show läuft, kann in einer Zelle Unendlich stehen. „Eine Zelle nimmt nichts an, was nicht endlich ist“ (`kern.md` 4.1 Nr. 8), aber sie hat es schon.

> N33: Nimmt ein Swap `:nan-guard false` weg, zählt jeder Teil einer Zelle, der nicht endlich ist, als nie angenommen.

Ab dem Swap gilt also W1: Die Zelle liest wieder ihren Startwert, statt für immer Unendlich zu halten. Es geht dabei nichts verloren, was man bestätigen müsste ([[SWAP-14]]). [[ZS-26]] und [[ZS-27]] sind nicht berührt: Ein Swap, der `:nan-guard` ändert, ist keiner auf eine gleichbedeutende Fassung.

### P10 Zeichnen

[[DRAW-41]] sagt, welche Probepunkte ein Dreieck deckt. Liegt eine Ecke im Unendlichen oder ist sie NaN, gibt es kein Inneres.

> N34: Ein Dreieck, von dem eine Ecke nicht endlich ist, in der Welt oder von der Kamera abgebildet, deckt nichts.

| Programm | Ergebnis |
| --- | --- |
| ein Dreieck mit den Ecken (0 0), (`inf` 0), (0 1) auf 2×2 | alles 0 |
| ein Dreieck mit den Ecken (±3·10³⁸, ±3·10³⁸), das ganze Bild darin | deckt die untere Hälfte und die Diagonale, wie jedes große Dreieck |

**Was man auf der Bühne sieht.** Das Teilchen im Zentrum einer Kraft (6.5 Fall 4) behält seinen Platz in der Zelle. Gezeichnet wird aber der Wert dieses Ticks, und der ist NaN; solange die Ursache bleibt, ist das Teilchen also nicht zu sehen. Das sagt 6.5 selbst: „Innerhalb eines Ticks schützt nichts.“ Wer es sehen will, schreibt `finite` davor.

### P11 `fit-curve` mit zwei fast gleichen Punkten

[[DRAW-80]] rechnet die Breite an den Griffen einer Kurve mit dem δ, „das die Summe der Quadrate seiner Abweichungen über die Eckpunkte des Abschnitts am kleinsten macht“. Liegt ein Eckpunkt so nah am Ende, dass sein Platz auf der Kurve genau das Ende ist, hängt diese Summe nicht mehr von δ ab: Jedes δ macht sie gleich klein, und die Formel rechnet 0/0. Heute zeigt das der Kasten `non-finite`; ohne einen Satz käme eine Kurve mit der Breite NaN heraus.

> N35: Legt diese Summe kein δ fest, ist δ 0.

Das Beispiel der Regel, drei Punkte mit den Breiten 0.1, 0.3 und 0.1, die letzten zwei 0.0000001 auseinander, gibt dann an beiden Griffen die Breite 0.1, wie ohne einen Punkt dazwischen ([[DRAW-80]]: „ohne Eckpunkt dazwischen 0“). ✋

### P12 Eine neue Zusage

> N36 (ZS-32, „Nichts Unendliches bleibt“): Nach jedem Tick ist jede Zahl in einer Zelle, an einem Wert-Port und in einem `Stored` endlich, außer in den Zellen einer Island mit `:nan-guard false`, im Zustand eines nativen Operators mit `:opaque` und in dem Wert, mit dem `changed?` und `debounce` vergleichen.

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
| [[76-camera]], zwei Beispiele | ein großes Dreieck, das deckt, was es soll; ein Bild, dessen Rot 70000 im vollen Texel `inf` ist und in den halb gedeckten 26256.0 |
| [[DRAW-80]] | die Kurve mit den Breiten 0.1 (P11) ✋ |
| [[SRC-12]] | `E-QUELLE-01` in Zeile 1 und `E-TYP-09` in Zeile 2 |
| [[ISLAND-12]], `:nan-guard false` | kein Befund |
| [[ISLAND-40]], `tick-rate` bei einer Dauer von 0 | 0.0, 0.0: gesendet wird `inf`, und der Port behält sein `:init` (N5) ✋ |

[[SZ-05]] bekommt sein zweites Ergebnis, 5.0, 5.0, `inf`, `inf`, und nennt den Kasten nicht mehr; [[SZ-04]] ebenso.

## Was draußen bleibt

| Was | Wohin | Warum |
| --- | --- | --- |
| Zählen, Warnung, Marke, lesbarer Zähler (6.5 Punkt 4) | Kasten `warnings` in [[20-expressions]]; der Zähler zu den Ports von `system` | entschieden; das Modell gibt keine Meldungen aus |
| „Hält es an“ (6.5 Punkt 7) | mit der Leiter aus `ne-abschluss.md` 6.2 | das Modell kennt weder die vier Arten noch den Neubeginn einer Einheit |
| Erkennung am Bitmuster, zusätzlicher Pass, Selbsttest (6.5 Punkt 8) | Issue #657 | wie ein Kernel es tut, sagt nichts über Fuga |
| Formen mit Ersatzwert für Division, `sqrt`, `log` und die anderen (`kern.md` 10.3) | eigenes Paket | 6.5 gibt es an NM; `(finite (/ a b) 0.0)` schreibt dasselbe |
| Blur und Bloom, die endliche Eingänge verlangen (`kern.md` 10.3) | wenn die Bibliothek sie bekommt | es gibt sie noch nicht |
| `explain` und der Hinweis im Preflight (6.5 Punkt 5) | wenn es sie gibt | entschieden, P8 |
| Ein Raster, das zu groß ist | nicht hier | die Frage stellt sich auch ohne Unendlich (P3) |

## Wohin die Sätze kommen

Die Nummern vergibt der Bau. Vorgesehen: N10 und N11 in [[20-expressions]]; N21 bis N26, N1 bis N4 und N27 in [[40-state]] oder, soweit sie dort nicht hinpassen, im neuen Kapitel `98-finite` (FINITE), zusammen mit N12 bis N15, N18, N25, N33 und N36; N5, N6 und N28 bei den Ports, N7 bei `Stored`; N9 in [[72-sources]]; N16 in [[78-math]]; N17 in [[73-library]]; N19 und N20 bei den Sammlungen; N29 und N30 in [[83-state-operators]]; N31 und N32 in [[60-islands]]; N34 und N35 in [[77-draw]]. Die Entscheidung bekommt die Nummer ADR-0162. Der Kasten `non-finite` verschwindet.

## Quellen

- `docs/brainstorming/ne-abschluss.md` 6.5 mit „Präzisierung nach der Entscheidung“, 6.3 (Punkt 7, die Tabelle der Senken), 6.2, 5.2b Regel 6; `nd-abschluss.md`, Nachtrag „aus NE Schritt 2, fünfter Teil“; `nf-abschluss.md` (bitweise vergleichen); `kern.md` 4.1 Nr. 8 und 10.3 (NF, NG, NM); E8 in `korpus/befunde.md`.
- [[ADR-0017]], [[ADR-0022]], [[ADR-0049]], [[ADR-0079]], [[ADR-0085]], [[ADR-0090]], [[ADR-0091]], [[ADR-0107]], [[ADR-0113]], [[ADR-0124]], [[ADR-0131]] und ADR-0125 (Löcher und Fehler, mit den Regeln `FAIL-07`, `FAIL-08`, `FAIL-11` bis `FAIL-13`; sie kommen mit PR 706 auf `main`).
- IEEE 754-2019, Abschnitt 9.2.1. Der Text ist nicht frei zugänglich, ich habe ihn nicht vor mir; dieselben Werte verlangt der Anhang F der C-Norm. Darum habe ich den Versuch mit der C-Bibliothek dieses Rechners (glibc) verglichen: 165 Aufrufe der elf Funktionen aus N16, in denen mindestens ein Argument NaN, `inf` oder `-inf` ist. 162 geben dasselbe, die drei anderen sind die aus W5: `(atan2 -0.0 -inf)`, `(pow -inf 0.5)` und `(pow -inf -0.5)`.
