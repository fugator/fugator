# Offene Auslegungen: Fragen zum Entscheiden

Paket Offene Auslegungen, [Issue #301](https://github.com/fugator/fugator/issues/301). Stand vor der ersten Karte: 21.12.2026, geprüft an `main` bei 8751522. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Auf `main` wartet keine Regel mehr als Vorschlag, aber acht Sätze stehen dort als Auslegung (`status: interpretation`): Das Modell rechnet mit ihnen, und kein entschiedener Text sagt sie. Dieses Paket legt sie dir gemeinsam vor, jeden mit einem Beispiel und einer Empfehlung.
2. Meine Empfehlung ist bei allen acht: so, wie sie stehen. Nur [[LET-07]] bekommt einen Zusatz, „außer unter `module` und `use`“, weil der Satz sonst [[MOD-51]] widerspräche, das du mit dem Paket Module entschieden hast.
3. Keine Karte. Nach [[ADR-0079]] bekommt ein Punkt eine Karte nur, wenn man seine Antwort an einem Programm aus einem Szenario oder dem Korpus spürt. Bei sechs Punkten schreibt kein solches Programm, was die Antworten trennt. Bei [[EFFECT-19]] und [[LET-07]] gäbe die andere Lesart zwar Fehler in Programmen des Korpus, aber sie widerspricht entschiedenem Text, bei [[EFFECT-19]] auch deinen Karten F2 und F4 bei den Wirkungen; es bleibt keine zweite Antwort, zwischen der du wählen könntest. Willst du zu einem Punkt doch eine Karte, bekommt er eine (ADR-0079 Satz 5).
4. Kein Urteil des Modells ändert sich. Der Bau ist klein: eine Entscheidung ADR-0098 mit den acht Sätzen, die acht Notizen werden `decided`. Danach entscheidet dein „merge PR“ dieses Pull Requests.

## Die acht auf einen Blick

| | Auslegung | Beispiel | Empfehlung |
| --- | --- | --- | --- |
| A1 | [[READ-14]] Nur `-` ist ein Minus | `−3` mit U+2212 ist ein Name, keine Zahl | so lassen |
| A2 | [[READ-15]] Die neueste Fassung von Unicode sagt, was eine Ziffer ist | `(let [𞥑 1] 2)` mit der Adlam-Ziffer 1: `E-FORM-03` | so lassen |
| A3 | [[LET-07]] Ein Feldpfad verweist auf den Namen vor seinem ersten Punkt | `s.phase` zeigt auf `s` | mit Zusatz für `module` und `use` |
| A4 | [[EFFECT-19]] `send`, `output` und `emit` haben den Typ `Unit` | `(send a -> p)` darf vor dem letzten Ausdruck stehen | so lassen |
| A5 | [[PURE-56]] Ist ein Körper zwei Stellen zugleich, meldet jede | `:pure` und Rekursion mit `prev`: zwei Befunde | so lassen |
| A6 | [[PURE-57]] Ein Aufruf bekommt je Stelle einen Befund | zwei Wege zu Zustand: ein Befund | so lassen |
| A7 | [[RASTER-61]] `:filter :nearest` liest den Texel ⌊u · n⌋ | 2 × 1 Texel, Lage 0.5: der rechte | so lassen |
| A8 | [[SWAP-18]] Eine Zelle ohne Namen trägt den Namen ihrer Bindung | `v (prev (* 2 t) 0)` behält beim Swap seinen Wert | so lassen |

## Worum es geht

**Umfang.** Die acht Notizen, die `python model/spec.py queue` auf `main` bei 8751522 als `interpretation` zeigt. Johannes hat es am 21.12.2026 um 16:31 UTC so gewollt: „Mach das“ auf den Vorschlag des Koordinators, „die 8 Auslegungen gesammelt vorbereiten“. Die übrigen 42 Punkte der Warteschlange sind offene Fragen; sie gehören nicht hierher (Abschnitt „Nicht in diesem Paket“).

**Stand.** Jede Auslegung steht als Regel im Vault, mit Beispielen, die `check` auf `main` prüft. Die Werte und Befunde unten sind die Urteile des Modells an diesen Beispielen; was eine andere Lesart ergäbe, habe ich von Hand aus ihrem Satz gerechnet und sage es dort. Code trägt keine Datei; das Paket braucht keinen.

**So liest du es.** Zu jeder Auslegung: der Satz, woher er kommt, ein Beispiel, die Gegenposition mit ihrem Ergebnis, die Empfehlung und warum keine Karte. Den entschiedenen Text, auf dem ein Punkt ruht, zitiere ich wörtlich mit seiner Stelle.

**Zusagen.** Keine Empfehlung ändert, was das Modell heute rechnet; deshalb halten [[ZS-10]] (Noch einmal gleich) und die Gesetze [[ZS-20]] bis [[ZS-24]] wie heute. [[SWAP-18]] ruht unter den Zusagen des Swaps ([[ZS-26]] bis [[ZS-29]]) nur dort, wo eine Zelle ohne Namen der ganze Wert einer Bindung ist; [[ZS-26]] vergleicht nicht, wo das Modell an [[NR-60]] hält, und daran ändert die Empfehlung nichts. Keine Empfehlung ändert den Text einer versiegelten Entscheidung. Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Art | Karte | warum |
| --- | --- | --- | --- |
| A1 [[READ-14]] | kleine Frage | keine | kein Programm eines Szenarios oder des Korpus schreibt ein anderes Minus als `-` (Satz 1) |
| A2 [[READ-15]] | kleine Frage | keine | kein Programm eines Szenarios oder des Korpus schreibt eine Ziffer außer 0 bis 9 (Satz 1) |
| A3 [[LET-07]] | Konflikt mit [[MOD-51]], den der Zusatz löst | keine | die Gegenposition widerspricht entschiedenem Text; der Zusatz ändert kein Programm des Korpus (Satz 4) |
| A4 [[EFFECT-19]] | folgt aus entschiedenem Text | keine | die Gegenposition widerspricht [[LET-05]] und deinen Karten F2 und F4 bei [[ADR-0041]]; es bleibt eine Antwort (Satz 1 und 4) |
| A5 [[PURE-56]] | kleine Frage | keine | ein Fehler unter jeder Antwort; nur die Zahl der Meldungen ist anders (Satz 1) |
| A6 [[PURE-57]] | kleine Frage | keine | ebenso (Satz 1) |
| A7 [[RASTER-61]] | kleine Frage | keine | kein Programm eines Szenarios oder des Korpus liest mit `:filter :nearest`; anders wäre es nur an der Grenze zweier Texel, also nur mit einer Messung (Satz 1 und 2) |
| A8 [[SWAP-18]] | kleine Frage | keine | kein Programm eines Szenarios oder des Korpus hat eine Zelle ohne Namen als ganzen Wert einer Bindung (Satz 1) |

Eine Wurzel hat das Paket nicht: Keine der acht Antworten trägt Regeln des Pakets. Willst du zu einem Punkt eine Karte, bekommt er eine (ADR-0079 Satz 5).

## Wurzeln und Konflikte

**A3, [[LET-07]] gegen [[MOD-51]].** [[MOD-51]] ist entschieden ([[ADR-0073]], N56 zu P10): „Unter `module` und `use` ist ein Feldpfad der Name eines Moduls und verweist auf keinen Namen.“ Würde [[LET-07]] im heutigen Wortlaut entschieden, „Ein Feldpfad verweist auf den Namen vor seinem ersten Punkt.“, sagten zwei entschiedene Sätze für `(use lib.fx)` Verschiedenes, und kein Text sagte, welcher gilt. Die Empfehlung nimmt die Ausnahme in den Satz (A3). Das ändert kein Urteil: Das Modell liest heute schon so ([[MOD-51]], erstes Beispiel: `(module a.b)` und danach `(let [a 1] a)` ergibt `1`).

**A4 und A8: Die Gegenposition stieße entschiedenen Text um.** Bei [[EFFECT-19]] widerspräche sie [[LET-05]] und den Karten F2 und F4 (A4); bei [[SWAP-18]] änderte sie die Urteile entschiedener Beispiele in [[EVERY-16]] bis [[EVERY-20]] und [[SWAP-15]] (A8). Das sind keine Konflikte der Empfehlung: Sie folgt dem entschiedenen Text.

## Die acht Auslegungen

### A1 [[READ-14]] Das Minus

> Als Minus vor einer Zahl und am Anfang eines Blattes zählt nur das Zeichen `-`.

**Woher.** [[READ-06]] ([[ADR-0030]]): „Ein Blatt aus Ziffern, mit höchstens einem Punkt dazwischen und höchstens einem Minus davor, ist eine Zahl.“ [[READ-08]] und [[READ-13]] sprechen ebenso von „einem Minus“. Welches Zeichen das ist, sagt keiner der Sätze. Unicode kennt außer `-` weitere Minuszeichen: U+2212 (`−`), das kleine U+FE63 (`﹣`) und das breite U+FF0D (`－`).

**Beispiel.** Wer eine Zahl aus einem Text kopiert, der das typografische Minus U+2212 setzt, schreibt `(* x −3)`. Nach der Empfehlung ist `−3` keine Zahl, sondern ein Name, den niemand bindet; das Modell hält dort heute am Kasten `library` an („Name −3 in Zeile 1“), weil es die Bibliothek noch nicht ganz kennt. `(let [−3 1] −3)` ergibt `1`, und `(let [-3 1] -3)` ist `E-FORM-03` ([[READ-14]]).

**Gegenposition.**

1. U+2212 und die anderen zählen auch als Minus. Dann ergibt `(let [x 2] (* x −3))` `-6`.
2. Nur `-` ist ein Minus, aber ein Blatt, das mit einem anderen Minuszeichen und einer Ziffer beginnt, ist auch kein Name, wie [[READ-13]] es für andere Ziffern sagt. Dann ist `(let [−3 1] −3)` `E-FORM-03`.

**Empfehlung: so lassen.** Für Ziffern, Punkt und Leerraum hast du jedes Mal nur das Zeichen aus ASCII genommen: [[READ-12]] „Nur 0 bis 9 sind Ziffern.“ ([[ADR-0050]]), [[READ-18]] „Nur . ist ein Punkt.“ und [[READ-16]] „Nur Leerzeichen, Tab und Zeilenumbruch trennen Blätter.“ ([[ADR-0051]]); die Karte zu [[NR-53]] begründete das so: „Wie bei den Ziffern (ADR-0050) bekommt ein Zeichen jenseits von ASCII keine stille Bedeutung“. Gegenposition 1 gäbe `−` eine stille Bedeutung. Gegenposition 2 bräuchte eine Liste der „anderen Minuszeichen“, und die hat Unicode nicht: Der Gedankenstrich U+2013 steht in Texten oft für ein Minus, ist aber keins. Wer `−3` schreibt, bekommt auch unter der Empfehlung fast immer eine Meldung, weil der Name nicht gebunden ist.

**Karte: keine.** Der Korpus und die Szenarien schreiben jedes Minus als `-` (gesucht nach U+2212, U+FE63 und U+FF0D in `docs/brainstorming/korpus/`, auch `neu/`).

### A2 [[READ-15]] Die neueste Fassung von Unicode

> Welche Zeichen Unicode als Ziffer führt, sagt seine neueste Fassung.

**Woher.** [[READ-13]] ([[ADR-0050]]): „Ein Blatt, das mit einem anderen Zeichen, das Unicode als Ziffer führt, oder mit einem Minus und einem solchen Zeichen beginnt, ist auch kein Name.“ Welche Fassung von Unicode, sagt der Satz nicht; „führt“ steht in der Gegenwart.

**Beispiel.** Adlam hat eigene Ziffern, seit Unicode 9.0. `(let [𞥑 1] 2)` ist `E-FORM-03`: `𞥑` beginnt mit einer Ziffer und ist kein Name. Ein Zeichen, das das Python des Modells nicht kennt, kann in einer neueren Fassung eine Ziffer sein; dort hält das Modell beim Kasten `unicode` an. So gibt `(let [𑽐 1] 2)` mit der Ziffer 0 der Schrift Kawi (seit Unicode 15.0) unter Python 3.13 `E-FORM-03`, unter Python 3.11 hält das Modell an.

**Gegenposition.** Eine feste Fassung, etwa Unicode 15.1, die Python 3.13 mitbringt. Dann hinge nicht vom Tag ab, ob ein Blatt ein Name ist, und das Modell bräuchte genau die Tabellen dieser Fassung; mit jeder neuen Schrift müsste eine Entscheidung die Fassung heben.

**Empfehlung: so lassen.** Der Unterschied ist klein, weil Unicode zusagt, was eine Ziffer ist: Die Zeichen mit der Kategorie Nd sind genau die mit Numeric_Type Decimal, sie kommen nur in Reihen von zehn, und Numeric_Type Digit bekommt kein Zeichen mehr neu ([Stabilitätsregeln von Unicode](https://unicode.org/policies/stability_policy.html)). Eine neue Fassung fügt also nur die Ziffern neuer Schriften dazu. Zwischen Python 3.11 und 3.13 sind 20 Zeichen dazugekommen, die Ziffern von Kawi und Nag Mundari, und kein bekanntes Zeichen hat seine Art geändert ([[READ-15]]). Ein Blatt, das mit einer Ziffer einer Schrift beginnt, die es heute noch nicht gibt, schreibt niemand. Die neueste Fassung braucht keine Entscheidung je Fassung, und wo das Modell ein Zeichen nicht kennt, hält es an, statt zu raten.

**Karte: keine.** Kein Programm des Korpus oder eines Szenarios hat eine Ziffer außer 0 bis 9 (gesucht mit `str.isdigit` über alle Dateien `.fuga`).

### A3 [[LET-07]] Feldpfad

Heute:

> Ein Feldpfad verweist auf den Namen vor seinem ersten Punkt.

Empfohlen:

> Außer unter `module` und `use` verweist ein Feldpfad auf den Namen vor seinem ersten Punkt.

**Woher.** [[LET-03]] (kern 4.1 Nr. 4, [[ADR-0030]]): „Vorwärtsverweise gibt es nur in `prev` und `readback`, als bloßer Name oder Feldpfad, auf einen Namen im selben oder einem umgebenden `let`.“ Auf welchen Namen ein Feldpfad verweist, sagt der Satz nicht. Das Beispiel `(prev s.phase (Wet))` in E5 ([[ADR-0002]]) zeigt auf `s`. [[READ-09]] ([[ADR-0030]]): „Jedes andere Blatt ist ein Name, wenn es keinen Punkt enthält, und sonst ein Feldpfad.“ [[MOD-51]] ([[ADR-0073]]): „Unter `module` und `use` ist ein Feldpfad der Name eines Moduls und verweist auf keinen Namen.“

**Beispiel.** `s.phase` zeigt auf `s`, `r.value.id` auf `r`, `p.px.x` im Delegate von `generate` auf `p`. Nach vorn zeigen darf ein Feldpfad nur in `prev` und `readback`: `(let [a r.value.id r 1] a)` ist `E-NAME-01`, `(let [a (prev s.phase 0) s 1] a)` ist `E-TYP-11`, weil ein `Int` kein Feld `phase` hat ([[REC-04]]). Unter `module` und `use` zeigt `a.b` auf keinen Namen: `(module a.b)` und danach `(let [a 1] a)` ergibt `1` ([[MOD-51]]).

**Gegenposition.** Ein Feldpfad ist ein Name für sich, wie in Clojure `a.b` ein Symbol ist. Dann zeigte `s.phase` auf nichts, was ein `let` bindet: E5 und [[REC-04]] („Ein Feldpfad findet sein Feld im Typ des Werts“) gingen nicht mehr, und jedes Programm des Korpus, das ein Feld liest, bekäme einen Fehler, so 01-julia mit `s.born` und `s.color`. Das widerspricht entschiedenem Text; eine andere Antwort, die mit ihm geht, gibt es nicht.

**Empfehlung: entscheiden, mit dem Zusatz.** Ohne ihn widerspräche der Satz [[MOD-51]] (Abschnitt „Wurzeln und Konflikte“). Kein Beispiel ändert sich. Was ein Feldpfad ist, vor dessen erstem Punkt kein Name steht (`.5`, `_.x`, `true.x`), sagt auch der neue Satz nicht; dort hält der Prüfer an, bis das Kapitel der Feldpfade kommt ([[LET-07]], [[20-expressions]]).

**Karte: keine.** Die Antwort steht schon fest; der Zusatz betrifft nur `module` und `use`, wo [[MOD-51]] schon gilt.

### A4 [[EFFECT-19]] `send`, `output` und `emit` haben den Typ `Unit`

> `send`, `output` und `emit` haben den Typ `Unit`.

**Woher.** [[ADR-0041]], „Nicht genannt“, Punkt 9: „Den Typ von `send`, `output` und `emit` nennt kein Satz. Die Regeln nehmen `Unit` an, wie entschiedener Text es voraussetzt“. Vorausgesetzt ist er hier:

- [[LET-05]] (kern 2 Nr. 12, [[ADR-0003]]): „Ein Körper ist eine Folge von Ausdrücken. Sein Wert ist der des letzten; alle davor sind Wirkungen und haben den Typ `Unit`.“
- deine Karte zu F2 bei den Wirkungen, 10.12.2026, 14:32 UTC, „A: Unit (ändert kern 5.2)“, mit dem Satz „35-speichern bleibt, wie es ist, und (when neu (for-each [x xs] (send x -> p))) geht.“ Nach [[EFFECT-18]] hat `when` den Typ `Unit`, und nach [[EFFECT-05]] hat ein `for-each` den Typ `Unit` nur, wenn sein Körper ihn hat.
- deine Karte zu F4, 14:34 UTC, „A: Deklarationen, show, system“, mit dem Satz „(defop warne [(text String)] -> Unit (emit (Warn text))) ist gültig.“ Dort ist `emit` der letzte Ausdruck eines Operators mit Ergebnis `Unit`.

**Beispiel.** SZ-09 endet so:

```
  (send (dmx-level hell) -> licht)
  (output wand (farbe feld.b)))
```

Nach der Empfehlung steht das `send` vor dem letzten Ausdruck ohne Fehler. Ebenso `(let [a 2] (send a -> p) a)`: Werte `2,2`, Wirkungen `2->p,2->p` ([[EFFECT-19]]).

**Gegenposition.** Eine Wirkung liefert, was sie sendet, wie eine Zuweisung in C. Dann wäre jedes `send` und `output` vor dem letzten Ausdruck `E-TYP-08` ([[LET-12]]): in SZ-09 das `send`, in 01-julia das erste `output`, in SZ-05 das `send` an `naehe` im Körper der Island `logik`. Das widerspricht [[LET-05]] und beiden Karten.

**Empfehlung: so lassen.** Den Typ gibt entschiedener Text schon vor; der Satz sagt ihn nur aus.

**Karte: keine.** Zwar bekäme ein Programm des Korpus unter der Gegenposition einen Fehler, aber die Gegenposition ist keine Antwort, die dir entschiedener Text lässt: Du hättest deine Karten F2 und F4 zurückzunehmen. Willst du trotzdem eine Karte, sag es (ADR-0079 Satz 5).

### A5 [[PURE-56]] Zwei Stellen an einem Körper melden beide

> Ist ein Körper zwei Stellen zugleich, bekommt jede ihren Befund.

**Woher.** [[PURE-09]] ([[ADR-0042]]): „Liegt eine Stelle in einer anderen, bekommt jede ihren Befund, wie ADR-0032 (Folgen) es für einen `fn` im Startwert festhält: E-REIN-05 und E-REIN-01.“ [[PURE-35]]: „… hat ein Befund je Stelle einen Code …“. Für einen Körper, der zwei Stellen zugleich ist, ohne dass eine in der anderen liegt, sagt kein Satz etwas. Das ist der Körper eines rekursiven Operators mit `:pure`: Er ist die Stelle unter `:pure` ([[PURE-19]]) und die eines rekursiven Operators ([[PURE-27]]).

**Beispiel.**

```
(defop f [(x Int)] -> Int :pure
  (+ (prev x 0) (f x)))
(f 1)
```

Nach der Empfehlung zwei Befunde in Zeile 2: `E-REIN-06` (Zustand unter `:pure`) und `E-REKURSION-01` (Rekursion mit Zustand). Ohne `:pure` nur `E-REKURSION-01`.

**Gegenposition.** Ein Code verdrängt den anderen: Nur einer der beiden Befunde kommt, und es braucht eine Regel, welcher.

**Empfehlung: so lassen.** Für zwei Stellen derselben Art ineinander hast du dasselbe entschieden, auf der Karte zu [[NR-72]] am 14.12.2026 um 14:28 UTC: „1: Jede Stelle ihren Befund“ ([[ADR-0069]]). Jede Zusage, die der Körper bricht, bekommt so ihre Meldung, und keine Regel muss sagen, welche wichtiger ist.

**Karte: keine.** Unter beiden Antworten hat das Programm einen Fehler; anders ist nur, ob eine Meldung oder zwei kommen (ADR-0079 Satz 1). Die Operatoren mit `:pure` in SZ-12 haben keinen Zustand und melden unter keiner Antwort etwas.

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

**Gegenposition.** Ein Befund je Weg: hier zweimal `E-REIN-01` in Zeile 3, einmal mit dem Weg über `m`, einmal über `zaehler`.

**Empfehlung: so lassen.** Ein Befund steht für eine Stelle, an der etwas zu ändern ist, und hier ist es der eine Aufruf. [[PURE-35]] gibt „einen Code je Stelle“; mehrere gleiche Meldungen an derselben Zeile sagten nichts Neues. Ist ein Körper zwei Stellen zugleich, bekommt der Aufruf an jeder seinen Befund (A5).

**Karte: keine.** Ein Fehler unter beiden Antworten; anders ist nur die Zahl der Meldungen (ADR-0079 Satz 1).

### A7 [[RASTER-61]] `:filter :nearest` liest den Texel unter der Lage

> `sample` mit `:filter :nearest` liest je Richtung mit n Texeln den Texel ⌊u · n⌋, u · n in binary32 gerechnet.

**Woher.** [[RASTER-48]] (E9 Regel 14, [[ADR-0058]]): „Ein Raster aus `Int`, `Bool` oder einem Enum liest man mit `texel` oder mit `:filter :nearest`.“ Und Z12 ([[RASTER-58]]): Ändert sich die Größe eines Rasters in einer Zelle, liest ein Texel aus `Int`, `Bool` oder einem Enum seinen alten Wert „mit `:filter :nearest`“. Welcher Texel der nächste ist, sagt kein Text; [[ADR-0058]] nennt [[RASTER-61]] selbst „eine Lesart“.

**Beispiel.** Ein Raster aus 2 × 1 Texeln mit den Werten 0 und 1. `(sample b (vec2 0.25 0.5) :filter :nearest)` liest den Texel 0, bei 0.75 den Texel 1, und bei 0.5, genau auf der Grenze, auch den Texel 1. Außerhalb gilt die Randregel: Bei −0.25 mit `:edge :wrap` liest es den Texel 1.

**Gegenposition.** Auf der Grenze den linken Texel, oder u · n genau statt in binary32 rechnen. Beides ändert nur, welcher Texel an einer Grenze gelesen wird, und nur, wenn die Lage genau dort oder ein letztes Bit daneben liegt.

**Empfehlung: so lassen.** So rechnet der Filter `nearest` in WebGPU, und binary32 ist die Zahl, mit der eine GPU die Lage hat. Wie die GPU der Engine an einer Grenze rundet, fragt allgemeiner [[NR-100]].

**Karte: keine.** Kein Programm des Korpus oder eines Szenarios liest mit `:filter :nearest`, und der Unterschied zeigt sich nur mit einer Messung an der Grenze zweier Texel (ADR-0079 Satz 1 und 2).

### A8 [[SWAP-18]] Eine Zelle ohne eigenen Namen

> Eine Zelle ohne eigenen Namen, die der ganze Wert einer Bindung ist, trägt deren Namen.

**Woher.** N8 in `nd-abschluss.md`, das [[ADR-0074]] zitiert: „Eine Stelle ist ein Vektor von Segmenten in dieser Reihenfolge: Island, Bindung, Operator (mit Nummer, wo nötig), Element-Schlüssel, Zweig, Schritt, Name.“ Die Stelle endet mit einem Namen. Ein `prev` über einem Ausdruck und ein `every-when` haben keinen eigenen ([[PREV-02]], [[EVERY-03]]).

**Beispiel.**

```
(let [t (+ (prev t 0) 1)
      v (prev (* 2 t) 0)]
  (+ t v))
;; === swap 3
(let [t (+ (prev t 0) 1)
      v (prev (* 3 t) 0)]
  (+ t v))
```

Die Zelle von `(prev (* 2 t) 0)` heißt nach der Empfehlung `v`, und nach dem Swap im dritten Tick nimmt die Zelle von `(prev (* 3 t) 0)` ihren Wert auf: Werte `1,4,7,10,17,21`. Dazu kommt an jedem `prev` über einem Ausdruck die Warnung `W-ZUSTAND-03` ([[PREV-05]]). Steht die Form nur in einem Teil des Werts, wie `(+ t (prev (* 2 t) 0))`, hält das Modell an [[NR-60]] an; das bleibt offen.

**Gegenposition.** Eine solche Zelle geht bei jedem Swap verloren. Dann verlöre jeder Swap, der den Körper eines `every-when` ändert, dessen Zelle, und ohne `confirm` würde er abgelehnt. Die Beispiele mit Swap in [[EVERY-16]] bis [[EVERY-20]] und [[SWAP-15]], die mit [[ADR-0074]] entschieden sind, schreiben das `every-when` als ganzen Wert einer Bindung; ihre Urteile hängen an diesem Satz ([[ADR-0074]], „Beim Eintrag festgelegt“).

**Empfehlung: so lassen.** Ohne den Satz hätte deine Antwort A auf F5 bei Speichern und Laden („Läuft ein `every-when`-Körper nach dem Swap, wenn nur ein Eingang neuen Code hat?“) kein Beispiel, das ohne `confirm` durchgeht, und die entschiedenen Beispiele bleiben mit ihm, wie sie sind.

**Karte: keine.** Kein Programm des Korpus oder eines Szenarios hat ein `prev` über einem Ausdruck oder ein `every-when` als ganzen Wert einer Bindung: Jedes `prev` in SZ-06 (Live ändern) und in 20a/20b (Hot-Swap) steht über einem Namen, und das einzige `every-when`, in SZ-01 Zeile 15, steht in einem `reset-when` und fällt damit unter [[NR-60]], nicht unter diesen Satz.

## Was der Bau ändert

- Neu: die Entscheidung `docs/decisions/ADR-0098.md`, `status: decided`, mit den acht Sätzen, [[LET-07]] im empfohlenen Wortlaut, und jedem Punkt einzeln (ADR-0047 Satz 4); `changes` nennt die acht Notizen. Gesiegelt zuletzt.
- Die acht Notizen bekommen `status: decided` und `decisions: [[ADR-0098]]`; ihr `source`, das sie als Auslegung ausweist, entfällt, wie bei [[ENTER-10]] nach [[ADR-0097]]. In [[LET-07]] ändert sich der Satz, kein Beispiel.
- Erläuterungen, die eine der acht noch eine Auslegung nennen, die auf dich wartet, werden nachgezogen, wo sie nicht versiegelt sind (etwa [[10-reading]], [[69-swap]], [[NR-60]]). Versiegelte Entscheidungen wie [[ADR-0050]] und [[ADR-0074]] bleiben, wie sie sind.
- Kein Code. `risk` sollte Klasse C geben, weil Status entschieden werden, mit null geänderten Urteilen.

## Nicht in diesem Paket

| Frage | worum es geht | warum nicht hier |
| --- | --- | --- |
| [[NR-60]] | eine Zelle ohne eindeutige Stelle, etwa ein `prev` in einem Teil des Werts oder das `every-when` von SZ-01 Zeile 15 | eine offene Frage mit eigenen Antworten; [[SWAP-18]] sagt nur den Fall, wo die Form der ganze Wert ist |
| [[NR-100]] | ein Vergleich von Float im GPU-Körper nahe seiner Schwelle | fragt allgemein, was die GPU an einer Grenze tut; [[RASTER-61]] legt nur fest, was das Modell rechnet |
| [[NR-29]], [[NR-43]] | Blätter, die mit einer Ziffer beginnen und keine Zahl sind, wie `08:00` | offene Fragen zum Lesen, nicht Auslegungen |
| übrige offene Fragen der Warteschlange | NR-01 bis NR-06, NR-13, NR-40 bis NR-97, NR-99, NR-100 | Fragen, keine Auslegungen; sie brauchen eigene Pakete oder Karten |

## Belege

- `python model/spec.py queue` auf `main` bei 8751522: acht Auslegungen, 42 offene Fragen, keine Regel `proposed`.
- Die Beispiele oben stehen in den Notizen der acht Auslegungen und in [[MOD-51]]; `check` prüft sie auf `main`.
- `python model/spec.py run '(let [x 2] (* x −3))'` mit U+2212: „not determined library: Name −3 in Zeile 1“; mit `-` ergibt `(let [x 2.0] (* x -0.5))` `-1.0`.
- Gesucht in `docs/brainstorming/korpus/` und `korpus/neu/` (alle Szenarien SZ-01 bis SZ-16): kein U+2212, U+FE63 oder U+FF0D; kein Zeichen außer 0 bis 9, das Python eine Ziffer nennt; kein `:filter :nearest` in einem Programm; `every-when` nur in SZ-01 Zeile 15; jedes `prev` über einem Namen, außer im Fehlerfall `fehler/W04-prev-ohne-namen.fuga`, der keinen Swap hat; `send`, `emit` und `output` vor dem letzten Ausdruck in 01-julia, SZ-05 und SZ-09; `:pure` nur in SZ-12, ohne Zustand.
- Die Stabilitätsregeln von Unicode (A2): <https://unicode.org/policies/stability_policy.html>, gelesen am 21.12.2026.

## Was danach passiert

Liest du das Dokument und willst zu keinem Punkt eine Karte, baue ich in diesem Pull Request die Entscheidung ADR-0098 und die acht Status, lasse eine Durchsicht mit frischem Kontext darüber gehen und nenne ihn dir dann für „merge PR“. Willst du zu einem Punkt eine Karte oder eine andere Antwort, sag welche; das kommt dann als Nachtrag ans Ende.
