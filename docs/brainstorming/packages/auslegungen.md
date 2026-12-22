# Offene Auslegungen: Fragen zum Entscheiden

Paket Offene Auslegungen, [Issue #301](https://github.com/fugator/fugator/issues/301). Stand vor der ersten Karte: 21.12.2026, geprüft an `main` bei 8751522. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Auf `main` wartet keine Regel mehr als Vorschlag, aber acht Sätze stehen dort als Auslegung (`status: interpretation`): Das Modell rechnet mit ihnen, und kein entschiedener Text sagt sie. Dieses Paket legt sie dir gemeinsam vor, jeden mit einem Beispiel und einer Empfehlung.
2. Fünf empfehle ich, wie sie stehen. Drei bekommen etwas dazu:
   - **A1 Minus:** ein neuer Satz, damit `−3` mit dem typografischen Minus kein Name ist, so wie du es bei `-١` entschieden hast. Das ändert ein Urteil des Modells.
   - **A3 Feldpfad:** „außer unter `module` und `use`“, sonst widerspräche der Satz [[MOD-51]].
   - **A8 Swap:** „wenn dort dieselbe Form steht“, wie das Modell schon rechnet.
3. Keine Karte. Bei A1, A2, A7 und A8 schreibt kein Programm eines Szenarios oder des Korpus, was die Antworten trennt; bei A5 und A6 hat das Programm unter jeder Antwort einen Fehler, nur die Zahl der Meldungen ist anders; bei A3 und A4 widerspricht die andere Lesart entschiedenem Text, bei A4 auch deinen Karten F2 und F4 bei den Wirkungen ([[ADR-0079]] Satz 1 und 4). Willst du zu einem Punkt doch eine Karte, bekommt er eine (Satz 5).
4. Beim Prüfen fiel ein Fehler des Modells auf: `prev` über einem Feldpfad wie `s.x` stürzt bei einem Verweis nach vorn ab und liest im Zweig die falsche Zelle. Das ist [Issue #312](https://github.com/fugator/fugator/issues/312), ein eigener Pull Request; an der Entscheidung hier ändert es nichts.
5. Der Bau ist klein: die Entscheidung ADR-0098, die acht Notizen werden `decided`, dazu der neue Satz zu A1 mit seinem Code. Danach entscheidet dein „merge PR 302“.

## Die acht auf einen Blick

| | Auslegung | Beispiel | Empfehlung |
| --- | --- | --- | --- |
| A1 | [[READ-14]] Nur `-` ist ein Minus | `(* x −3)` mit U+2212 | so lassen, dazu: `−3` ist kein Name |
| A2 | [[READ-15]] Die neueste Fassung von Unicode sagt, was eine Ziffer ist | `(let [𞥑 1] 2)` mit der Adlam-Ziffer 1: `E-FORM-03` | so lassen |
| A3 | [[LET-07]] Ein Feldpfad verweist auf den Namen vor seinem ersten Punkt | `s.phase` zeigt auf `s` | mit Zusatz für `module` und `use` |
| A4 | [[EFFECT-19]] `send`, `output` und `emit` haben den Typ `Unit` | `(send a -> p)` darf vor dem letzten Ausdruck stehen | so lassen |
| A5 | [[PURE-56]] Ist ein Körper zwei Stellen zugleich, meldet jede | `:pure` und Rekursion mit `prev`: zwei Befunde | so lassen |
| A6 | [[PURE-57]] Ein Aufruf bekommt je Stelle einen Befund | zwei Wege zu Zustand: ein Befund | so lassen |
| A7 | [[RASTER-61]] `:filter :nearest` liest den Texel ⌊u · n⌋ | 2 × 1 Texel, Lage 0.5: der rechte | so lassen |
| A8 | [[SWAP-18]] Eine Zelle ohne Namen folgt beim Swap ihrer Bindung | `v (prev (* 2 t) 0)` behält beim Swap seinen Wert | mit „dieselbe Form“ |

## Worum es geht

**Umfang.** Die acht Notizen, die `python model/spec.py queue` auf `main` bei 8751522 als `interpretation` zeigt. Johannes hat es am 21.12.2026 um 16:31 UTC so gewollt: „Mach das“ auf den Vorschlag des Koordinators, „die 8 Auslegungen gesammelt vorbereiten“. Die 42 offenen Fragen der Warteschlange gehören nicht hierher.

**Stand.** Jede Auslegung steht als Regel im Vault, mit Beispielen, die `check` auf `main` prüft. Die Werte und Befunde unten sind die Urteile des Modells, mit `python model/spec.py run` nachgerechnet. Was eine andere Lesart oder der neue Satz zu A1 ergäbe, habe ich von Hand aus dem Satz gerechnet und sage es dort.

**So liest du es.** Zu jeder Auslegung: der Satz, woher er kommt, ein Beispiel, die Gegenposition mit ihrem Ergebnis, die Empfehlung und warum keine Karte. Entschiedenen Text zitiere ich wörtlich mit seiner Stelle.

**Zusagen.** [[ZS-10]] (Noch einmal gleich) und die Gesetze [[ZS-20]] bis [[ZS-24]] halten wie heute: Der neue Satz zu A1 macht nur aus einem Namen ein Blatt, das kein Name ist, und das hängt nur am Text. Die Zusagen des Swaps ([[ZS-26]] bis [[ZS-29]]) ruhen für eine Zelle ohne eigenen Namen auf [[SWAP-18]]; „dieselbe Form“ sagt nur aus, was das Modell schon rechnet. Keine Empfehlung ändert den Text einer versiegelten Entscheidung. Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Art | Karte | warum |
| --- | --- | --- | --- |
| A1 [[READ-14]] | kleine Frage | keine | kein Programm eines Szenarios oder des Korpus schreibt ein anderes Minus als `-` (Satz 1) |
| A2 [[READ-15]] | kleine Frage | keine | kein Programm eines Szenarios oder des Korpus schreibt eine Ziffer außer 0 bis 9 (Satz 1) |
| A3 [[LET-07]] | Konflikt mit [[MOD-51]], den der Zusatz löst | keine | die Gegenposition widerspricht entschiedenem Text; der Zusatz ändert kein Programm (Satz 4) |
| A4 [[EFFECT-19]] | folgt aus entschiedenem Text | keine | die Gegenposition widerspricht [[LET-05]] und deinen Karten F2 und F4 bei [[ADR-0041]]; es bleibt eine Antwort (Satz 1 und 4) |
| A5 [[PURE-56]] | kleine Frage | keine | ein Fehler unter jeder Antwort; nur die Zahl der Meldungen ist anders (Satz 1) |
| A6 [[PURE-57]] | kleine Frage | keine | ebenso (Satz 1) |
| A7 [[RASTER-61]] | kleine Frage | keine | kein Programm eines Szenarios oder des Korpus liest mit `:filter :nearest` oder hält ein Raster aus `Int`, `Bool` oder einem Enum in einer Zelle (Satz 1) |
| A8 [[SWAP-18]] | kleine Frage | keine | kein Programm eines Szenarios oder des Korpus tauscht eine Zelle ohne eigenen Namen; die zwei Szenarien mit einem `readback` als ganzem Wert einer Bindung zeigen keinen Swap (Satz 1) |

Eine Wurzel hat das Paket nicht: Keine der acht Antworten trägt Regeln des Pakets.

## Wurzeln und Konflikte

**A3, [[LET-07]] gegen [[MOD-51]].** [[MOD-51]] ist entschieden ([[ADR-0073]], N56 zu P10): „Unter `module` und `use` ist ein Feldpfad der Name eines Moduls und verweist auf keinen Namen.“ Würde [[LET-07]] im heutigen Wortlaut entschieden, „Ein Feldpfad verweist auf den Namen vor seinem ersten Punkt.“, sagten zwei entschiedene Sätze für `(use lib.fx)` Verschiedenes, und kein Text sagte, welcher gilt. Die Empfehlung nimmt die Ausnahme in den Satz. Das ändert kein Urteil: `(module a.b)` und danach `(let [a 1] a)` ergibt `1` ([[MOD-51]]).

**A4 und A8: Die Gegenposition stieße entschiedenen Text um.** Bei [[EFFECT-19]] widerspräche sie [[LET-05]] und den Karten F2 und F4; bei [[SWAP-18]] widerspräche die Lesart „geht immer verloren“ [[SWAP-02]] und [[ZS-26]]. Das sind keine Konflikte der Empfehlung: Sie folgt dem entschiedenen Text.

## Die acht Auslegungen

### A1 [[READ-14]] Das Minus

> Als Minus vor einer Zahl und am Anfang eines Blattes zählt nur das Zeichen `-`.

Neu dazu, als eigene Regel READ-22:

> Ein Blatt, das mit U+2212 (`−`), U+FE63 (`﹣`) oder U+FF0D (`－`) und einem Zeichen beginnt, das Unicode als Ziffer führt, ist auch kein Name.

**Woher.** [[READ-06]] ([[ADR-0030]]): „Ein Blatt aus Ziffern, mit höchstens einem Punkt dazwischen und höchstens einem Minus davor, ist eine Zahl.“ [[READ-08]] und [[READ-13]] sprechen ebenso von „einem Minus“. Welches Zeichen das ist, sagt keiner der Sätze. Unicode kennt außer `-` weitere Minuszeichen, darunter die drei oben.

**Beispiel.** Wer eine Zahl aus einem gesetzten Text kopiert, schreibt leicht das Minus U+2212: `(* x −3)`.

| | `(* x −3)` | `(let [−3 1] −3)` |
| --- | --- | --- |
| heute, [[READ-14]] allein | `−3` ist ein Name, den niemand bindet; das Modell hält am Kasten `library` an | `1` |
| Empfehlung, mit READ-22 | `E-BLATT-01` an `−3`: „ist keine Zahl“, wie heute bei `-١` | `E-FORM-03`, wie bei `(let [-3 1] -3)` |
| Gegenposition: U+2212 ist ein Minus | mit `x` gleich 2: `-6` | `E-FORM-03` |

**Empfehlung: [[READ-14]] so lassen, READ-22 dazu.** Bei den Ziffern und beim Leerraum hast du zweimal dasselbe entschieden: Was wie eine Zahl oder ein Trenner aussieht, wird nicht still zu etwas anderem. Antwort 1 zu [[NR-51]] ist nicht gewählt, weil „dann Namen wie Zahlen aussehen“; das Minus kam in [[READ-13]], weil „sonst wäre -١ ein Name“ ([[ADR-0050]]); für U+00A0 hast du den Fehler beim Lesen gewählt, nicht „Gehört zum Blatt wie ein Buchstabe“, und die Karte sagte dazu: „bekommt ein Zeichen jenseits von ASCII keine stille Bedeutung, und ein Fehler zeigt auf das unsichtbare Zeichen“ ([[ADR-0051]]). Heute ist `−3` ein Name, der wie eine Zahl aussieht, und `−١` auch; READ-22 schließt das. Dass U+2212 ein Minus ist (Gegenposition), gäbe einem Zeichen jenseits von ASCII eine stille Bedeutung, gegen [[READ-12]] „Nur 0 bis 9 sind Ziffern.“ und [[READ-18]] „Nur . ist ein Punkt.“ Die Liste ist fest wie die in [[READ-16]]: die drei Zeichen, die [[READ-14]] schon nennt. Ein Gedankenstrich wie U+2013 bleibt ein Zeichen eines Namens.

**Karte: keine.** Der Korpus und die Szenarien schreiben jedes Minus als `-` (gesucht nach U+2212, U+FE63 und U+FF0D).

### A2 [[READ-15]] Die neueste Fassung von Unicode

> Welche Zeichen Unicode als Ziffer führt, sagt seine neueste Fassung.

**Woher.** [[READ-13]] ([[ADR-0050]]): „Ein Blatt, das mit einem anderen Zeichen, das Unicode als Ziffer führt, oder mit einem Minus und einem solchen Zeichen beginnt, ist auch kein Name.“ Welche Fassung von Unicode, sagt der Satz nicht; „führt“ steht in der Gegenwart.

**Beispiel.** Adlam hat eigene Ziffern, seit Unicode 9.0: `(let [𞥑 1] 2)` ist `E-FORM-03`. Ein Zeichen, das das Python des Modells nicht kennt, kann in einer neueren Fassung eine Ziffer sein; dort hält das Modell beim Kasten `unicode` an. So gibt `(let [𑽐 1] 2)` mit der Ziffer 0 der Schrift Kawi (seit Unicode 15.0) unter Python 3.13 `E-FORM-03`, unter Python 3.11 hält das Modell an.

**Gegenposition.** Eine feste Fassung, etwa Unicode 15.1, die Python 3.13 mitbringt. Dann hinge nicht vom Tag ab, ob ein Blatt ein Name ist; das Modell bräuchte genau die Tabellen dieser Fassung, und mit jeder neuen Schrift müsste eine Entscheidung die Fassung heben.

**Empfehlung: so lassen.** Der Unterschied ist klein, weil Unicode zusagt, was eine Ziffer ist: Die Zeichen der Kategorie Nd sind genau die mit Numeric_Type Decimal, sie kommen nur in Reihen von zehn, und Numeric_Type Digit bekommt kein Zeichen mehr neu ([Stabilitätsregeln von Unicode](https://unicode.org/policies/stability_policy.html)). Eine neue Fassung bringt also nur die Ziffern neuer Schriften. Zwischen Python 3.11 und 3.13 waren das 20 Zeichen, die Ziffern von Kawi und Nag Mundari ([[READ-15]]). Die Engine braucht unter beiden Antworten eine Tabelle der Ziffern von Unicode, denn die Standardbibliothek von Rust kennt die Kategorie Nd nicht allein; das kostet unter beiden dasselbe.

**Karte: keine.** Kein Programm des Korpus oder eines Szenarios hat eine Ziffer außer 0 bis 9 (gesucht mit `str.isdigit` über alle Dateien `.fuga`).

### A3 [[LET-07]] Feldpfad

Heute:

> Ein Feldpfad verweist auf den Namen vor seinem ersten Punkt.

Empfohlen:

> Außer unter `module` und `use` verweist ein Feldpfad auf den Namen vor seinem ersten Punkt.

**Woher.** [[LET-03]] ([[ADR-0058]], N15): „Vorwärtsverweise gibt es nur in `prev` und `readback`, als bloßer Name oder Feldpfad, auf einen Namen im selben oder einem umgebenden `let`.“ Auf welchen Namen ein Feldpfad verweist, sagt der Satz nicht; das Beispiel `(prev s.phase (Wet))` in E5 ([[ADR-0002]]) zeigt auf `s`. [[READ-09]] ([[ADR-0030]]): „Jedes andere Blatt ist ein Name, wenn es keinen Punkt enthält, und sonst ein Feldpfad.“ [[MOD-51]] ([[ADR-0073]]): „Unter `module` und `use` ist ein Feldpfad der Name eines Moduls und verweist auf keinen Namen.“

**Beispiel.** `s.phase` zeigt auf `s`, `r.value.id` auf `r`, `p.px.x` im Delegate von `generate` auf `p`. Nach vorn zeigen darf ein Feldpfad nur in `prev` und `readback`: `(let [a r.value.id r 1] a)` ist `E-NAME-01`, und `(let [a (prev s.phase 0) s 1] a)` ist `E-TYP-11`, weil ein `Int` kein Feld `phase` hat ([[REC-04]]: „Ein Feldpfad wie `p.pos` auf ein Feld, das der Typ nicht hat, ist ein Fehler.“).

**Gegenposition.** Ein Feldpfad ist ein Name für sich, wie in Clojure `a.b` ein Symbol ist. Dann zeigte `s.phase` auf nichts, was ein `let` bindet, E5 ginge nicht mehr, und jedes Programm des Korpus, das ein Feld liest, bekäme einen Fehler, so 01-julia mit `s.born` und `s.color`. Das widerspricht entschiedenem Text; eine andere Antwort, die mit ihm geht, gibt es nicht.

**Empfehlung: entscheiden, mit dem Zusatz.** Ohne ihn widerspräche der Satz [[MOD-51]] (Abschnitt „Wurzeln und Konflikte“). Was ein Feldpfad ist, vor dessen erstem Punkt kein Name steht (`.5`, `_.x`, `true.x`), sagt auch der neue Satz nicht; dort hält der Prüfer an, bis das Kapitel der Feldpfade kommt.

**Ein Fehler des Modells.** Den Fall aus E5 rechnet das Modell heute nicht nach diesem Satz. `(let [s (Dot :id 1 :x (+ (prev s.x 0.0) 1.0))] s.x)` mit `(defrecord Dot (id Int) (x Float))` stürzt ab, statt `1.0, 2.0, 3.0, 4.0` zu geben, und in einem Zweig liest `(prev s.x 0)` eine eigene Zelle statt der von `s`. Das ist [Issue #312](https://github.com/fugator/fugator/issues/312); der Pull Request dazu nimmt diese Programme als Beispiele von [[LET-07]]. Die Entscheidung hier braucht ihn nicht.

**Karte: keine.** Die Antwort steht schon fest; der Zusatz betrifft nur `module` und `use`, wo [[MOD-51]] schon gilt.

### A4 [[EFFECT-19]] `send`, `output` und `emit` haben den Typ `Unit`

> `send`, `output` und `emit` haben den Typ `Unit`.

**Woher.** [[ADR-0041]], „Nicht genannt“, Punkt 9: „Den Typ von `send`, `output` und `emit` nennt kein Satz. Die Regeln nehmen `Unit` an, wie entschiedener Text es voraussetzt“. Vorausgesetzt ist er hier:

- [[LET-05]] (kern 2 Nr. 12, [[ADR-0003]]): „Ein Körper ist eine Folge von Ausdrücken. Sein Wert ist der des letzten; alle davor sind Wirkungen und haben den Typ `Unit`.“
- deine Karte zu F2 bei den Wirkungen, 10.12.2026, 14:32 UTC, „A: Unit (ändert kern 5.2)“, mit dem Satz „35-speichern bleibt, wie es ist, und (when neu (for-each [x xs] (send x -> p))) geht.“ `when` hat den Typ `Unit` ([[EFFECT-18]]). Ein `for-each` hat nach kern 5.2 Nr. 1 als Ergebnis „den Wert des Körpers pro Element“, und den Typ `Unit` gibt ihm [[EFFECT-05]] nur für einen Körper vom Typ `Unit`. Also geht das Programm nur, wenn `(send x -> p)` `Unit` ist.
- deine Karte zu F4, 14:34 UTC, „A: Deklarationen, show, system“, mit dem Satz „(defop warne [(text String)] -> Unit (emit (Warn text))) ist gültig.“ Dort ist `emit` der letzte Ausdruck eines Operators mit Ergebnis `Unit`.

**Beispiel.** SZ-09 endet so:

```
  (send (dmx-level hell) -> licht)
  (output wand (farbe feld.b)))
```

Das `send` steht vor dem letzten Ausdruck, ohne Fehler. Ebenso `(let [a 2] (send a -> p) a)`: Werte `2,2`, Wirkungen `2->p,2->p` ([[EFFECT-19]]).

**Gegenposition.** Eine Wirkung liefert, was sie sendet, wie eine Zuweisung in C. Dann wäre jedes `send` und `output` vor dem letzten Ausdruck `E-TYP-08` ([[LET-12]]): in SZ-09 das `send`, in 01-julia das erste `output`, in SZ-05 das `send` an `naehe` im Körper der Island `logik`. Das widerspricht [[LET-05]] und beiden Karten.

**Empfehlung: so lassen.** Den Typ gibt entschiedener Text schon vor; der Satz sagt ihn nur aus.

**Karte: keine.** Zwar bekäme ein Programm des Korpus unter der Gegenposition einen Fehler, aber sie ist keine Antwort, die dir entschiedener Text lässt: Du müsstest deine Karten F2 und F4 zurücknehmen.

### A5 [[PURE-56]] Zwei Stellen an einem Körper melden beide

> Ist ein Körper zwei Stellen zugleich, bekommt jede ihren Befund.

**Woher.** [[PURE-09]] ([[ADR-0042]]): „Liegt eine Stelle in einer anderen, bekommt jede ihren Befund, wie ADR-0032 (Folgen) es für einen `fn` im Startwert festhält: E-REIN-05 und E-REIN-01.“ Für einen Körper, der zwei Stellen zugleich ist, ohne dass eine in der anderen liegt, sagt kein Satz etwas. Das ist der Körper eines rekursiven Operators mit `:pure`: die Stelle unter `:pure` ([[PURE-19]]) und die eines rekursiven Operators ([[PURE-27]]).

**Beispiel.**

```
(defop f [(x Int)] -> Int :pure
  (+ (prev x 0) (f x)))
(f 1)
```

Zwei Befunde in Zeile 2: `E-REIN-06` (Zustand unter `:pure`) und `E-REKURSION-01` (Rekursion mit Zustand). Ohne `:pure` nur `E-REKURSION-01`.

**Gegenposition.** Ein Code verdrängt den anderen; dann braucht es eine Regel, welcher bleibt.

**Empfehlung: so lassen.** Für den Delegate von `generate`, der zugleich ein `fn` ist, sagt [[RASTER-14]] (Z11, [[ADR-0058]]) schon dasselbe: „Zustand oder eine Wirkung im Delegate von `generate` ist `E-LIFT-02`, und weil der Delegate ein `fn` ist, kommt dessen Code dazu, `E-REIN-01` oder `E-REIN-02`.“ Und für zwei Stellen derselben Art ineinander hast du auf der Karte zu [[NR-72]] am 14.12.2026 um 14:28 UTC „1: Jede Stelle ihren Befund“ gewählt ([[ADR-0069]]). Jede Zusage, die der Körper bricht, bekommt so ihre Meldung. Auf dem Satz ruhen Beispiele in [[PURE-27]] und [[EFFECT-21]].

**Karte: keine.** Unter beiden Antworten hat das Programm einen Fehler; anders ist nur, ob eine Meldung kommt oder zwei (Satz 1). Die Operatoren mit `:pure` in SZ-12 haben keinen Zustand und melden unter keiner Antwort etwas.

### A6 [[PURE-57]] Ein Befund je Aufruf und Stelle

> Ein Aufruf bekommt an einer Stelle nur einen Befund, auch wenn er auf mehr als einem Weg zu Zustand führt.

**Woher.** [[PURE-10]] ([[ADR-0042]]): „Kommt der Zustand über einen Aufruf, steht der Befund am Aufruf und nennt den Weg, wie nf-abschluss 4 Punkt 8 es für eingeschränktes Lesen sagt: „Der Fehler steht am Aufruf und nennt den Weg.““ Wie viele Befunde ein Aufruf bekommt, der auf mehr als einem Weg zu Zustand führt, sagt der Satz nicht.

**Beispiel.**

```
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(defop beide [] -> Int (let [m (+ (prev m 0) (zaehler))] m))
(let [f (fn [] (beide))]
  (f))
```

`beide` hat eine eigene Zelle `m` und ruft `zaehler`, der auch eine hat: zwei Wege zu Zustand. Der Aufruf `(beide)` im `fn` bekommt `E-REIN-01` einmal, in Zeile 3.

**Gegenposition.** Ein Befund je Weg: hier zweimal `E-REIN-01` in Zeile 3, einmal über `m`, einmal über `zaehler`. Oder ein Befund, der jeden Weg nennt.

**Empfehlung: so lassen.** Ein Befund zeigt auf die Stelle, an der etwas zu ändern ist, und hier ist es der eine Aufruf an der einen Stelle. Welchen Weg die Meldung nennt, legt kein Satz fest; das Modell nennt den, den es zuerst findet, hier `m`. Für das Urteil zählen Code und Zeile, und die sind unter der Empfehlung und unter „ein Befund, der jeden Weg nennt“ gleich. Ist ein Körper zwei Stellen zugleich, bekommt der Aufruf an jeder seinen Befund (A5).

**Karte: keine.** Ein Fehler unter jeder Antwort; anders ist nur die Zahl der Meldungen (Satz 1).

### A7 [[RASTER-61]] `:filter :nearest` liest den Texel unter der Lage

> `sample` mit `:filter :nearest` liest je Richtung mit n Texeln den Texel ⌊u · n⌋, u · n in binary32 gerechnet.

**Woher.** In [[ADR-0058]] Z1.39 (E9 Regel 14): „Int, Bool, Enum: `texel` oder `:filter :nearest`.“, als [[RASTER-48]]. Und Z12 ([[RASTER-58]]): Ändert sich die Größe eines Rasters in einer Zelle, liest ein Texel aus `Int`, `Bool` oder einem Enum seinen alten Wert „mit `:filter :nearest`“. Welcher Texel der nächste ist, sagt kein Text; [[ADR-0058]] nennt [[RASTER-61]] selbst „eine Lesart“.

**Beispiel.** Ein Raster aus 2 × 1 Texeln mit den Werten 0 und 1. `(sample b (vec2 0.25 0.5) :filter :nearest)` liest den Texel 0, bei 0.75 den Texel 1, und bei 0.5, genau auf der Grenze, auch den Texel 1. Außerhalb gilt die Randregel: Bei -0.25 mit `:edge :wrap` liest es den Texel 1.

**Gegenposition.** Auf der Grenze den linken Texel: Bei 0.5 läse es den Texel 0. Oder u · n genau rechnen statt in binary32: anders nur, wenn die Lage ein letztes Bit neben einer Grenze liegt.

**Empfehlung: so lassen.** So rechnet der Filter `nearest` in WebGPU, und binary32 ist die Zahl, mit der eine GPU die Lage hat. Wie die GPU der Engine an einer Grenze rundet, fragt allgemeiner [[NR-100]].

**Karte: keine.** Kein Programm des Korpus oder eines Szenarios liest mit `:filter :nearest` oder hält ein Raster aus `Int`, `Bool` oder einem Enum in einer Zelle, wo [[RASTER-58]] den Filter braucht (Satz 1).

### A8 [[SWAP-18]] Eine Zelle ohne eigenen Namen

Heute:

> Eine Zelle ohne eigenen Namen, die der ganze Wert einer Bindung ist, trägt deren Namen.

Empfohlen:

> Eine Zelle ohne eigenen Namen, die der ganze Wert einer Bindung ist, folgt beim Swap dieser Bindung, wenn dort in der neuen Fassung dieselbe Form steht.

**Woher.** N8 in `nd-abschluss.md`, das [[ADR-0074]] zitiert: „Eine Stelle ist ein Vektor von Segmenten in dieser Reihenfolge: Island, Bindung, Operator (mit Nummer, wo nötig), Element-Schlüssel, Zweig, Schritt, Name.“ Die Stelle endet mit einem Namen. Ein `prev` über einem Ausdruck und ein `every-when` haben keinen eigenen ([[PREV-02]], [[EVERY-03]]), ebenso ein `readback`, das der Prüfer „wie ein `prev` über einem Ausdruck ohne Namen“ aufschreibt ([[ADR-0058]]).

**Beispiel.**

```
(let [t (+ (prev t 0) 1)
      v (prev (* 2 t) 0)]
  (+ t v))
;; === swap 3
(let [t (+ (prev t 0) 1)
      v (prev (+ t t t) 0)]
  (+ t v))
```

Nach dem dritten Tick kommt Fassung B; ab dem vierten nimmt die Zelle von `(prev (+ t t t) 0)` den Wert der alten auf, denn an `v` steht wieder ein `prev`: Werte `1,4,7,10,17,21`. An jedem `prev` über einem Ausdruck kommt die Warnung `W-ZUSTAND-03` ([[PREV-05]]). Stünde an `v` in Fassung B ein `every-when`, fände der Swap die Zelle nicht und lehnte ohne `confirm` ab; so rechnet das Modell schon, und „dieselbe Form“ sagt es aus. Steht die Form nur in einem Teil des Werts, wie `(+ t (prev (* 2 t) 0))`, hält das Modell an [[NR-60]] an; das bleibt offen.

**Gegenposition.**

1. Eine solche Zelle geht bei jedem Swap verloren. Das widerspricht [[SWAP-02]] („Eine reine Wertänderung ändert keine Zelle.“) und [[ZS-26]]: Schon ein Swap auf dieselbe Fassung verlöre die Zelle. Dazu hängen an [[SWAP-18]] die entschiedenen Beispiele mit Swap in [[EVERY-16]] bis [[EVERY-20]] und [[SWAP-15]], die das `every-when` als ganzen Wert einer Bindung schreiben ([[ADR-0074]], „Beim Eintrag festgelegt“).
2. Ein `every-when` folgt der Bindung, ein `prev` über einem Ausdruck nur, solange sich sein Code nicht ändert, außer in Werten. Dafür spricht der Fall W04 im Korpus, aus dem [[PREV-05]] kommt: „Der Zustand ueberlebt Umbauten des Programms nicht. Gib dem Ausdruck einen Namen.“ Im Beispiel oben änderte `(+ t t t)` den Code; der Swap fände die Zelle nicht und würde ohne `confirm` abgelehnt, Fassung A rechnete weiter: `1,4,7,10,13,16`.

**Empfehlung: so lassen, mit „dieselbe Form“.** Eine Zelle mit Namen folgt ihrem Namen, auch wenn sich der Code ihres Ausdrucks ändert ([[SWAP-08]]); die Empfehlung behandelt die Zelle ohne Namen an einer Bindung ebenso. Die Warnung bleibt richtig: Der Zustand geht verloren, sobald die Form nicht mehr der ganze Wert ihrer Bindung ist oder die Bindung anders heißt. Ohne den Satz hätte deine Antwort A auf F5 bei Speichern und Laden („Läuft ein `every-when`-Körper nach dem Swap, wenn nur ein Eingang neuen Code hat?“) kein Beispiel, das ohne `confirm` durchgeht.

**Karte: keine.** Jedes `prev` in SZ-06 (Live ändern) und in 20a/20b (Hot-Swap) steht über einem Namen; das einzige `every-when`, in SZ-01 Zeile 15, steht in einem `reset-when` und fällt unter [[NR-60]]. Ein `readback` als ganzer Wert einer Bindung steht in SZ-04 Zeile 15 und SZ-09 Zeile 50 (dazu in 28-ledraum und 32-scopes), und der Satz gilt auch für seine Zelle. Keines dieser Szenarien beschreibt einen Swap, und das Modell hält bei einem Swap solcher Programme schon vorher am Kasten `gpu-state` an.

## Was der Bau ändert

- Neu: die Entscheidung `docs/decisions/ADR-0098.md`, `status: decided`, mit den Sätzen der acht Auslegungen, [[LET-07]] und [[SWAP-18]] im empfohlenen Wortlaut, und READ-22; jeder Punkt einzeln (ADR-0047 Satz 4). `changes` nennt die acht Notizen. Gesiegelt zuletzt.
- Die acht Notizen bekommen `status: decided` und nennen unter `decisions` die neue Entscheidung ADR-0098; ihr `source`, das sie als Auslegung ausweist, entfällt, wie bei [[ENTER-10]] nach [[ADR-0097]]. [[RASTER-61]] nennt unter `decisions` dann ADR-0098 statt [[ADR-0058]]. Ihr Text verliert, was sie eine Auslegung nennt („Eine Auslegung.“, „Lesart“, „sagt kein Satz“), und ihre Gegenpositionen stehen danach als Grund in der Entscheidung. In [[RASTER-14]] wird „ist Lesart“ zum Verweis auf die Entscheidung.
- Neu: READ-22 in [[10-reading]], mit den Beispielen aus A1 und dem Code, der ein solches Blatt nicht als Name liest. In [[READ-14]] ändern sich die Beispiele: `(let [−3 1] −3)` wird `E-FORM-03`, und in der Python-Sitzung sind `−3`, `−١` und `－3` keine Namen mehr.
- Versiegelte Entscheidungen, etwa [[ADR-0030]], [[ADR-0050]], [[ADR-0058]] und [[ADR-0074]], bleiben, wie sie sind.
- `risk` gibt Klasse C: Status werden entschieden, und an READ-14 ändern sich Urteile. `mutation.py` läuft, weil Code dazukommt.

## Nicht in diesem Paket

| Was | worum es geht | warum nicht hier |
| --- | --- | --- |
| [Issue #312](https://github.com/fugator/fugator/issues/312) | `prev` über einem Feldpfad rechnet das Modell falsch (A3) | ein Fehler des Modells, kein Satz; eigener Pull Request |
| [[NR-60]] | eine Zelle ohne eindeutige Stelle, etwa ein `prev` in einem Teil des Werts oder das `every-when` von SZ-01 Zeile 15 | eine offene Frage mit eigenen Antworten; [[SWAP-18]] sagt nur den Fall, wo die Form der ganze Wert ist |
| [[NR-100]] | ein Vergleich von Float im GPU-Körper nahe seiner Schwelle | fragt allgemein, was die GPU an einer Grenze tut; [[RASTER-61]] legt nur fest, was das Modell rechnet |
| die 42 offenen Fragen der Warteschlange | von NR-01 bis NR-100 | Fragen, keine Auslegungen |

## Belege

- `python model/spec.py queue` auf `main` bei 8751522: acht Auslegungen, 42 offene Fragen, keine Regel `proposed`.
- Die Beispiele stehen in den Notizen der acht Auslegungen und in [[MOD-51]]; `check` prüft sie auf `main`. Nachgerechnet mit `python model/spec.py run`: `(let [x 2] (* x −3))` hält am Kasten `library` („Name −3 in Zeile 1“), `(let [x 2] (* x -١))` gibt `E-BLATT-01`, das Beispiel zu A8 mit `(+ t t t)` gibt `1, 4, 7, 10, 17, 21`, derselbe Swap auf dieselbe Fassung `1, 4, 7, 10, 13, 16`. Die Programme aus [Issue #312](https://github.com/fugator/fugator/issues/312) ebenso.
- Gesucht in `docs/brainstorming/korpus/` mit `neu/` und `fehler/` und in den 13 Szenarien `docs/product/SZ-*.md`: kein U+2212, U+FE63 oder U+FF0D; kein Zeichen außer 0 bis 9, das Python eine Ziffer nennt; kein `:filter :nearest` in einem Programm; `every-when` nur in SZ-01 Zeile 15; jedes `prev` über einem Namen, außer im Fall W04, der keinen Swap hat; `readback` als ganzer Wert einer Bindung in SZ-04, SZ-09, 28-ledraum und 32-scopes; `send`, `emit` und `output` vor dem letzten Ausdruck in 01-julia, SZ-05 und SZ-09; `:pure` nur in SZ-12, ohne Zustand.
- Die Stabilitätsregeln von Unicode (A2): <https://unicode.org/policies/stability_policy.html>, gelesen am 21.12.2026.
- Eine Durchsicht mit frischem Kontext hat das Dokument im Stand 6401697 gegen den entschiedenen Text gehalten (22 Einwände, 10 davon Muss); alle sind eingearbeitet, der Pull Request nennt jeden.

## Was danach passiert

Liest du das Dokument und willst zu keinem Punkt eine Karte, baue ich in diesem Pull Request die Entscheidung ADR-0098, die acht Status und READ-22, lasse eine Durchsicht mit frischem Kontext darüber gehen und nenne ihn dir dann für „merge PR 302“. Willst du zu einem Punkt eine Karte oder eine andere Antwort, sag welche; das kommt dann als Nachtrag ans Ende.
