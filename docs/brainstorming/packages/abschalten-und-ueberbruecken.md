# Abschalten und Überbrücken: Fragen zum Entscheiden

Paket Abschalten und Überbrücken, [Issue #411](https://github.com/fugator/fugator/issues/411). Stand vor der ersten Karte: 22.12.2026, geprüft an `main` bei 83a459c und am Zweig von Pull Request 350 bei d698b70. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Du willst im Graph einen Effekt kurz abschalten, und das Signal läuft durch. Die Bedeutung ist seit dem 03.12. entschieden: Statt des Ausdrucks gilt sein erster Eingang, und was in ihm Zustand hat, friert ein. Es fehlen die Form und der Name.
2. Ich empfehle `(bypass true (zoom …))`: Die Form legt sich um den Knoten, steht auch in einer Kette mit `|>`, und `false` schaltet ihn wieder ein.
3. Heute kann man es mit `let` und `if` ausschreiben. Das baut die Kette um, und wer es im Text tippt, verliert das Gedächtnis von allem, was links vom Knoten steht. Unter der Empfehlung kostet es nichts, getippt oder geklickt.
4. Zwei Karten: wie es im Text steht (K1), und was der zweite Klick schreibt (K2).
5. Gebaut wird erst auf dein Wort, und erst nach Pull Request 350 (Swap und Übergänge).

## Worum es geht

**Auftrag.** Johannes hat am 22.12.2026 um 19:13:33 UTC auf die Karte „Soll ich "Native Operatoren" und "Knoten überbrücken" jetzt vorbereiten?“ mit „Ja, beide“ geantwortet. Vorbereiten heißt: dieses Dokument und die Karten.

**Was entschieden ist.** `kern.md` 7 Nr. 20:

> Abschalten und Überbrücken sind Gesten, die Programmtext schreiben (`when` für eine Wirkung oder Ebene; der erste Eingang anstelle eines Ausdrucks gleichen Typs); mit einem Literal als Bedingung ist das Umschalten eine Wertänderung (W8 Regel 2). Der Name der Umschreibung gehört NM.

`nf-abschluss.md`, Abschnitt 5, Punkt 13:

> Abschalten und Überbrücken. Beides sind Gesten, die Programmtext schreiben, mit den Formen, die es gibt. Abschalten gilt für eine Wirkung oder eine Ebene: Sie steht dann in einem Zweig, der nicht läuft (`when`). Überbrücken gilt für einen Ausdruck, dessen Ergebnis denselben Typ hat wie sein erster Eingang: Dann gilt dieser Eingang, und der Ausdruck bleibt im anderen Zweig erhalten. Wo beides nicht passt, entsteht ein Loch (NE 6.1a). Was im abgeschalteten Ausdruck Zustand hat, friert ein (E14). Steht die Bedingung als Literal da, ist das Umschalten eine Wertänderung und braucht kein Übersetzen (W8 Regel 2: beide Zweige sind übersetzt); steht dort ein Control, ist es Bedienung. Der Name der Umschreibung (`bypass`) gehört NM.

[[EFFECT-06]] hat das für Ebenen geändert: „Eine Ebene schaltet man ab, indem man sie in ein `if` stellt, dessen anderer Zweig eine leere Ebene ist.“ `when` gilt seither nur für Wirkungen ([[EFFECT-18]]).

**Stand.** Was „heute“ heißt, hat das Modell gerechnet (`python model/spec.py run`), auf `main` und am Zweig von Pull Request 350 mit demselben Ergebnis. `bypass` kennt das Modell nicht; was damit herauskäme, habe ich von Hand aus den Sätzen gerechnet. In den Beispielen steht `hall` für einen Operator mit Gedächtnis:

```fuga
(defop hall [(x Float)] -> Float
  (let [s (max x (* 0.5 (prev s 0.0)))] s))
```

`ton` ist 8.0 im ersten Tick und danach 0.0; `(hall ton)` klingt also ab: 8, 4, 2, 1, 0.5. `frisch` ist derselbe Operator, der bei jedem Eintritt neu beginnt: Sein Körper steht in `(reset-when (entered?) …)`.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Art | Karte | warum |
| --- | --- | --- | --- |
| K1 Wie ein überbrückter Knoten im Text steht: S1 bis S7 | Wurzel | ja | man schreibt und liest es, gezeigt an 04-audio |
| K2 Was der zweite Klick schreibt: G2 | gilt unter jeder Antwort auf K1 | ja | man fühlt es auf der Bühne, gezeigt an 04-audio |
| R1, R2 Ausnahmen für die Stelle, den Eintritt und die Kette | Konflikte mit entschiedenem Text | keine eigene | sie tragen K1 A und fallen mit ihr weg |
| R3 kern 7 Nr. 20 kommt auf eine Liste | Zählung | keine | kein Programm hängt daran |
| G1 Welchen Text welcher Knoten bekommt | Folge entschiedener Sätze | keine | nf Abschnitt 5 Nr. 13, [[EFFECT-06]] und [[EFFECT-18]] legen es fest |
| G3 Wie es im Graph aussieht | Vorgabe an das Werkzeug | keine | keine Regel über Fuga |

Dass Zustand einfriert und dass ohne passenden Eingang ein Loch entsteht, ist entschieden und steht hier nicht zur Wahl. Willst du es anders oder zu einem Punkt ohne Karte doch eine, sag es.

## Wurzeln und Konflikte

**R1. Ein `bypass` anzulegen oder zu entfernen ändert nichts am Zustand (S5, S6).** Die Stelle ist die Adresse, unter der ein Swap den Zustand eines Ausdrucks wiederfindet. Nach dem Buchstaben von fünf entschiedenen Sätzen änderte die Hülle etwas:

- [[REWRITE-02]]: „Stellen werden am umgeschriebenen Baum gebildet (`|>`, `when`, `every`, `xfade`, `derive`)“, und [[SWAP-09]]: „Die Stelle enthält den Zweig immer; der Zweig eines `match` ist sein Fall, nicht seine Position.“ Was die Umschreibung in ihr `let` zieht, der erste Eingang, bekäme eine neue Stelle und verlöre seinen Zustand.
- [[RAND-02]] rechnet „die Namen der `let`-Bindungen und die Zweige“ zur Aufrufstelle. `random` gäbe unter der Hülle andere Zahlen.
- [[ENTER-14]]: „Neuer Kontext: Eintritt.“ Eine Hülle mit `false` setzte einen laufenden Effekt zurück. [[ENTER-12]]: „`entered?` ist eine Zelle.“ Die Hülle zu entfernen verlöre sie, und der Swap würde nach [[SWAP-14]] abgelehnt.

S5 und S6 nehmen `bypass` davon aus. Für S5 gibt es ein entschiedenes Vorbild (`nd-abschluss.md`, Ergänzung zu N8): „`catch` ist kein Segment der Stelle, wie `reset-when`. Ein `try` um einen Ausdruck zu legen oder zu entfernen ändert keine Stelle der Zellen darin.“ S6 hat keines und ist neu. ADR-0132 ergänzt damit [[ADR-0070]], [[ADR-0074]] und [[ADR-0092]], ohne ihren Text zu ändern.

**R2. `bypass` steht in der Kette (S4).** [[DEFOP-32]] sagt: „Andere Formen stehen nicht in der Kette.“ S4 macht eine Ausnahme, wie [[DEFOP-31]] sie für `for-each` hat. Ohne sie müsste die Geste jede Kette umbauen; 48 Dateien des Korpus schreiben `|>`. ADR-0132 ergänzt [[ADR-0063]].

**R3.** ADR-0080 sagt unter T3, kern 7 Nr. 20 komme „auf keine Liste“ der Sätze, die Regeln tragen. Mit diesem Paket tragen sie ihn; ADR-0132 nimmt ihn in ihre Liste `covers` und ändert T3 darin.

## K1. Wie ein überbrückter Knoten im Text steht

Aus `04-audio`, dem Klangbild mit Balken, Zoom und Blitz:

```fuga
(|> (bars bands :smooth 0.2)
    (zoom (+ 1.0 (* 0.1 kick)))
    (flash (* 0.4 kick)))
```

Du klickst auf `zoom`. Die Balken sollen ohne Zoom weiterlaufen und danach blitzen.

**A, empfohlen: eine Hülle um den Knoten.**

```fuga
(|> (bars bands :smooth 0.2)
    (bypass true (zoom (+ 1.0 (* 0.1 kick))))
    (flash (* 0.4 kick)))
```

**B: ausgeschrieben mit `let` und `if`**, den Formen, die es gibt.

```fuga
(|> (let [bild (bars bands :smooth 0.2)]
      (if true bild (zoom bild (+ 1.0 (* 0.1 kick)))))
    (flash (* 0.4 kick)))
```

Es braucht nichts Neues. Aber die Geste zieht die Balken in den Ausdruck hinein und erfindet einen Namen, und im Graph wird aus dem Knoten ein Bereich mit zwei Zweigen.

**C: eine Angabe am Aufruf.**

```fuga
(|> (bars bands :smooth 0.2)
    (zoom (+ 1.0 (* 0.1 kick)) :bypass true)
    (flash (* 0.4 kick)))
```

Das ist am kürzesten, die Kette bleibt, und das Gedächtnis auch. Dafür nimmt jeder Aufruf eine Angabe, die nicht in seiner Definition steht. Hat ein Operator selbst einen Parameter `:bypass`, stößt sie damit zusammen. Der Schalter steht hinter allen Einstellungen und sieht aus wie eine davon.

**Was mit dem Gedächtnis geschieht**, gerechnet an `(|> (hall ton) (* 3.0) (+ 1.0))`. Nach Tick 2 wird `(* 3.0)` überbrückt:

| | Ticks 1 bis 5 | |
| --- | --- | --- |
| ohne Klick | 25, 13, 7, 4, 2.5 | |
| A und C, geklickt oder getippt | 25, 13, 3, 2, 1.5 | der Hall klingt weiter |
| B, im Graph geklickt | 25, 13, 3, 2, 1.5 | der Hall klingt weiter, von Hand gerechnet: „In einer Sitzung trägt der Handle“ (`nd-abschluss.md`, Abschnitt 1) |
| B, im Text getippt | 25, 13, 1, 1, 1 | der Hall ist weg, vom Modell gerechnet |

Die letzte Zeile gilt, wenn der Verlust bestätigt ist, wie immer in `:develop` (NE 6.1a, F5). Sonst wird der Swap abgelehnt ([[SWAP-14]]).

**Die Sätze unter A.**

- **S1.** `(bypass c e)` steht für `(let [x a] (if c x e′))`: `a` ist der erste Eingang von `e`, `e′` ist `e` mit `x` an dessen Stelle, und der Name `x` kommt sonst nirgends vor.
- **S2.** Der erste Eingang eines Aufrufs ist sein erstes positionelles Argument, der eines `for-each` die Sammlung seines ersten Binders, der eines `bypass` der erste Eingang dessen, was darin steht.
- **S3.** Hat, was in einem `bypass` steht, keinen ersten Eingang, ist es `E-FORM-03`.
- **S4.** `|>` setzt durch ein `bypass` hindurch ein: `(|> a (bypass c (f b)))` ist `(bypass c (f a b))`.
- **S5.** Die Bindung und der Zweig, die ein `bypass` schreibt, sind kein Segment der Stelle und kein Teil der Aufrufstelle.
- **S6.** Legt ein Swap ein `bypass` um einen Ausdruck, übernimmt dessen Zweig das Bit für `(entered?)` vom Kontext darum; entfernt einer es, ist dieses Bit kein Verlust.
- **S7.** `bypass` ist ein Name wie `when`: Eine Bindung verdeckt ihn.

| Programm | Ergebnis | nach |
| --- | --- | --- |
| `(bypass true (* 3.0 2.0))` | 3.0 | S1, S2 |
| `(bypass false (* 3.0 2.0))` | 6.0 | S1 |
| `(bypass true (bypass false (* 3.0 2.0)))` | 3.0 | S2 |
| `(\|> 3.0 (bypass true (* 2.0)) (+ 1.0))` | 4.0 | S4 |
| `(\|> [1 2] (bypass true (for-each [x] (* x 2))))` | `[1 2]` | S2, S4 |
| `(\|> [10 20] (bypass true (for-each [x [1 2] y] (+ x y))))` | `[1 2]` | S2: der erste Binder zählt, auch wenn die Kette in den zweiten einsetzt |
| `(bypass true (let [n (+ (prev n 0) 1)] n))` | `E-FORM-03` | S3: ein `let` ist kein Aufruf |
| `(bypass true (< 1 2))` | `E-TYP-09` | S1: `Int` hinein, `Bool` heraus, wie bei jedem `if` |
| `(bypass (= t 3) (hall ton))`, `t` zählt die Ticks | 8, 4, 0, 2, 1 | S1: In Tick 3 kommt `ton` durch, `hall` steht |
| `(bypass false (+ 1.0 (random 1)))` im ersten Tick | 1.6306 | S5: dieselbe Zahl wie ohne Hülle; mit einem `if` wäre es 1.2137 |
| `(let [bypass (fn [c e] e)] (bypass true (* 3.0 2.0)))` | 6.0 | S7 |

Und über einen Swap hinweg:

| Ausdruck und Klicks | Ticks | nach |
| --- | --- | --- |
| `(hall ton)`; nach Tick 2 überbrückt, nach 4 wieder an, nach 6 die Hülle weg | 8, 4, 0, 0, 2, 1, 0.5, 0.25 | S5, S6: Der Hall macht weiter, wo er stand |
| `(frisch ton)`; nach Tick 2 eine Hülle mit `false` | 8, 4, 2, 1, 0.5 | S6: kein Eintritt; mit einem `if` wäre es 8, 4, 0, 0, 0 |
| `(frisch ton)`; nach Tick 2 überbrückt, nach 4 wieder an | 8, 4, 0, 0, 0, 0 | wieder an ist ein Eintritt, `frisch` beginnt neu |
| `(\|> (hall ton) (* 3.0))`; nach Tick 2 um beide eine Hülle mit `false` | 24, 12, 6, 3, 1.5 | S5, S6: Zwei Hüllen in einer Kette stören sich nicht |

**Was daraus folgt**, ohne eigenen Satz:

- Überbrückst du `(trails 0.9)` in `26-schwarm` und schaltest es nach einer Minute wieder ein, blitzt die alte Spur kurz auf. Wer das nicht will, schreibt sich einen Operator um `trails`, der bei jedem Eintritt neu beginnt, wie `frisch`.
- Einfrieren heißt: was im überbrückten Ausdruck steht. Ein Gedächtnis darum herum läuft weiter. Mit `n = (+ (prev n 0) 1)`, überbrückt in Tick 3, bleibt der Zähler stehen: 1, 2, 2, 3. Mit `n = (+ 1 (prev n 0))` ist die 1 der erste Eingang, und er springt: 1, 2, 1, 2.
- Der erste Eingang ist nicht immer das, was man für das Signal hält: `(* 0.1 kick)` gibt überbrückt 0.1. Der Graph zeigt deshalb vor dem Klick, welches Kabel durchliefe (G3).
- Überbrückt gilt der Eingang, wie er ist. `(bypass true (resize bild (rel 0.5)))` gibt `bild` in seiner alten Größe. Passt die dahinter nicht, gelten [[RASTER-22]] und [[RASTER-24]].
- Der übersprungene Teil sendet nichts und rechnet nichts. Der Prüfer meldet Befunde darin trotzdem ([[IF-03]]).
- Eine Kette überbrückt man Glied für Glied. In `(bypass true (|> a (f b) (g)))` ist nur `g` überbrückt, weil die Kette `(g (f a b))` ist.
- Wo ein eigener Zweig mit `(entered?)` verboten ist, in einem `fn`, einem Texel-Operator oder einem Startwert ([[ENTER-05]], [[ENTER-09]], [[FN-12]]), ist es auch ein `bypass` um einen Ausdruck, der `(entered?)` liest.

**Gegenposition.** A bringt eine neue Umschreibung in die Liste von kern 1.2 und braucht die Ausnahmen R1 und R2. B braucht nichts davon und ist wörtlich, was nf sagt: „mit den Formen, die es gibt“. Wer nur im Graph klickt, verliert unter B auch nichts. Für A spricht, dass der Text lesbar bleibt und dass Tippen und Klicken dasselbe tun. Andere Namen wären `skip` oder `mute`; `bypass` steht schon in nf und heißt in TouchDesigner und ComfyUI genauso. In TouchDesigner gilt auch derselbe Eingang: „Regardless of how many inputs an operator has, the first input is passed through.“ ([Bypass Flag](https://derivative.ca/UserGuide/Bypass_Flag))

## K2. Was der zweite Klick schreibt

`zoom` ist überbrückt, du klickst noch einmal.

**A, empfohlen: `true` wird `false`.** Die Hülle bleibt stehen:

```fuga
(bypass false (zoom (+ 1.0 (* 0.1 kick))))
```

Das ist nur ein Wert: Es wirkt sofort und ohne Übersetzen. Aufräumen ist eine eigene Handlung im Graph. Wer für die Show etwas zum Schalten vorbereitet, legt die Hülle vorher mit `false` an.

**B: Die Hülle geht wieder weg.** Der Text ist nach zwei Klicks, wie er war:

```fuga
(zoom (+ 1.0 (* 0.1 kick)))
```

Dafür ist jeder Klick eine neue Fassung, die erst übersetzt wird und dann umschaltet. Und `(entered?)` merkt das Wiedereinschalten nicht, wo ihm nur der Kontext darum bleibt: `frisch` macht nach dem zweiten Klick mit 2, 1 weiter statt mit 0, 0.

- **G2** (unter A). Der erste Klick legt die Hülle mit `true` um den Knoten; jeder weitere schaltet das Literal um. Die Hülle zu entfernen ist eine eigene Handlung.

Dasselbe gilt für `(when false …)`. Bei einem Loch nimmt der zweite Klick das `if` immer weg, denn ein Loch zählt auch in einem Zweig, der nie läuft (NE 6.1a, F1). Steht als Bedingung ein Control, bedient der Klick das Control. Steht dort ein anderer Ausdruck, etwa `(> kick 0.5)`, schaltet das Programm selbst, und der Klick ändert nichts.

**Gegenposition.** Unter A sammeln sich Hüllen mit `false` im Text; unter B bleibt er sauber. Entschieden ist, dass das Umschalten eines Literals eine Wertänderung ist; ob der zweite Klick umschaltet oder entfernt, sagt der Text nicht.

## G1. Welchen Text welcher Knoten bekommt

| Knoten | Beispiel | Text nach dem Klick |
| --- | --- | --- |
| eine Wirkung | `(send hell -> lampe)` | `(when false (send hell -> lampe))` |
| ein Ausdruck, dessen erster Eingang denselben Typ hat | `(zoom bild 1.1)` | `(bypass true (zoom bild 1.1))` |
| eine Ebene, die ganz weg soll | `(funken ps)` | `(if false (funken ps) leer)` |
| sonst | `(rms klang)` | `(if true _ (rms klang))` |

Die letzte Zeile ist das Loch. In `:develop` wartet, was den Wert braucht, und der Rest läuft. In den anderen Modi wird die Geste nicht angenommen, wenn ein Ausgang, eine Wirkung oder ein Port von dem Loch abhängt (NE 6.1a, F1). Einen Namen für `leer` gibt es noch nicht; er gehört nach [[EFFECT-06]] der Bibliothek, und bis dahin fehlt der Geste diese Zeile.

## G3. Wie es im Graph aussieht

Der Knoten bleibt an seinem Platz und wird blass, das Kabel läuft sichtbar an ihm vorbei. Seine übrigen Eingänge bleiben angeschlossen. Mit `false` sieht er aus wie jeder andere, mit einem kleinen Zeichen für die Hülle. Eine abgeschaltete Wirkung wird genauso blass, ohne Kabel daran vorbei. Schon vor dem Klick zeigt der Graph, welches Kabel durchliefe und ob Überbrücken überhaupt geht.

## Zusagen

- [[ZS-26]] (gleichbedeutende Fassung) hält mit S4 bis S6: verschachtelt oder als Kette, mit `(bypass false …)` oder ohne, es ist dieselbe Stelle, und nichts tritt neu ein.
- [[ZS-27]] und [[ZS-28]] (was ein Swap nicht zuordnet; hin und zurück) halten: S5 ordnet mehr zu, und jede Zelle hat weiter genau eine Stelle, weil der erste Eingang nur einmal dasteht (S1). Zwei Hüllen unter einem Namen unterscheidet die Reihenfolge, wie Pull Request 350 sie für Zweige regelt.
- Die übrigen berührt das Paket nicht. Neue Zusagen und neue Fehlercodes schlage ich nicht vor.

## Nicht in diesem Paket

- Der Name der leeren Ebene (Bibliothek).
- Wie Löcher sich verhalten: Paket Löcher und Fehler, Pull Request 407.
- Das Werkzeug selbst, der Graph und seine Gesten.
- Solo, also alles andere stumm, und mehrere Knoten mit einem Klick.

## Was der Bau ändert

Auf Johannes' Wort und nach Pull Request 350: ein Kapitel `57-bypass` mit einer Regel je Satz, ihre Beispiele aus den Tabellen oben, die Umschreibung im Modell und ADR-0132. G1 bis G3 stehen dann in ADR-0132 als Vorgabe für die Werkzeuge, nicht als Regeln.

## Karten

Beide kommen zusammen; keine ändert die Antworten der anderen.

1. K1 „Wie soll ein überbrückter Knoten im Text stehen?“ mit A, B und C.
2. K2 „Was soll der zweite Klick auf den Knoten tun?“ mit A und B.

## Nachtrag vom 22.12.2026, 19:55 UTC: Antwort auf Karte 1

Die beiden Karten gingen am 22.12.2026 kurz nach 19:40 UTC an Johannes, zum Stand des Dokuments bei 9ba3027. Eine erste Fassung mit Code in den Antworten wurde vorher ohne Antwort zurückgezogen; Fragen und Antworten waren dieselben. „Hülle“ heißt auf den Karten „Klammer“.

**Karte 1 (K1).** Frage: „Du überbrückst zoom im Klangbild: Wie soll das im Text stehen?“ Johannes hat um 19:54:24 UTC „A: Klammer mit bypass“ gewählt, die Empfehlung. Die Antwort sagte weiter: „Um zoom kommt eine Klammer mit bypass true. Die Kette bleibt, false schaltet wieder ein, und die Balken behalten ihr Gedächtnis, getippt oder geklickt.“ Damit gelten für den Bau S1 bis S7, wie sie unter K1 stehen, und mit ihnen die Ausnahmen R1 und R2. Die einzelnen Sätze standen nicht auf der Karte; sie entscheidet Johannes mit dem Merge.

## Nachtrag vom 22.12.2026, 19:57 UTC: Antwort auf Karte 2

**Karte 2 (K2).** Frage: „Was soll der zweite Klick auf einen überbrückten Knoten tun?“ Johannes hat um 19:54:33 UTC „A: Aus true wird false“ gewählt, die Empfehlung. Die Antwort sagte weiter: „Aus bypass true wird bypass false, die Klammer bleibt stehen. Wirkt sofort, ohne Übersetzen. Wegräumen ist eine eigene Handlung.“ Damit gilt G2 als Vorgabe für die Werkzeuge. Dass dasselbe für `(when false …)` gilt, dass beim Loch der zweite Klick das `if` wegnimmt und was bei einem Control oder einem anderen Ausdruck als Bedingung geschieht, stand nicht auf der Karte; das entscheidet er mit dem Merge.

Beide Karten sind beantwortet.

## Nachtrag vom 23.12.2026, 02:55 UTC: Was der Bau dazu braucht

Johannes hat am 22.12.2026 um 19:56:18 UTC auf „Soll ich "Abschalten und Überbrücken" (PR 416) ins Modell bauen?“ mit „Ja, bauen“ geantwortet. Pull Request 350 (Swap und Übergänge) ist seit dem 23.12. auf `main`; darauf baut dieser Zweig auf. Beim Bauen kamen ein Satz und drei Lesarten dazu. Keine Karte und kein Satz von oben ändert sich.

**Ein neuer Satz, S8.** Für die Zuordnung eines Swaps zählt ein `bypass` nicht zum Text eines Aufrufs oder einer Form.

Der Swap ordnet, was sonst nur eine Nummer unterscheidet, erst über den unveränderten Text zu, dann über die Reihenfolge ([[SWAP-05]], [[SWAP-19]]). Ohne S8 sähe ein Aufruf mit einem überbrückten Argument geändert aus, und sein gleich geschriebener Nachbar bekäme seinen Zustand. S5 sagt das nicht, denn es spricht nur von der Stelle. Beispiel: `(- (hall (* ton 1.0)) (hall (* ton 2.0)))` gibt -8, -4, -2, -1. Kommt nach Tick 2 ein `(bypass false …)` um das erste `(* ton 1.0)`, bleibt es mit S8 dabei; ohne S8 tauschten die beiden Hallen ihren Zustand, und es käme 2, 1 heraus.

**Lesart zu S2 und S3.** `(port i p)`, `(control c)` und `(stored s)` haben keinen ersten Eingang: Was dort vorne steht, ist ein Name und kein Ausdruck. Ein `bypass` darum ist `E-FORM-03`.

**Lesart zu S2.** Eine Kette im `bypass` hat den ersten Eingang des Aufrufs, für den sie steht. Das sagte das Dokument schon unter „Was daraus folgt“.

**Lesart zu R3.** ADR-0132 nimmt kern 7 Nr. 20 in die Liste `outside` und nicht in `covers`: Dass Abschalten und Überbrücken Gesten sind, die Programmtext schreiben, betrifft nur die Werkzeuge (G1 bis G3), und dafür ist `outside` da ([[ADR-0106]]).

## Nachtrag vom 23.12.2026, 03:10 UTC: Ein Knoten, an dem die Klammer mit `false` stehen bleibt (Karte 3)

Eine Probe des Baus hat um Aufrufe in allen Beispielen der Spezifikation ein `(bypass false …)` gelegt und verglichen. Dabei kam eine Folge von S1 heraus, die dieses Dokument nicht nannte. Nach K2 A bleibt die Klammer nach dem zweiten Klick stehen, und der Zweig, den sie schreibt, ist ein eigener Kontext für `(entered?)` ([[ENTER-01]], [[ENTER-02]]). Kommt eine Szene wieder, tritt der Zweig der Szene ein, der Zweig in der Klammer aber nicht, denn er lief immer, wenn die Szene lief. Ein Knoten, der bei jedem Auftritt neu beginnt, tut es nach zwei Klicks nicht mehr, bis jemand die Klammer wegräumt. Auf der Bühne sieht man das; deshalb bekommt der Punkt eine Karte ([[ADR-0079]] Satz 1).

**K3. Soll ein Knoten nach zwei Klicks genau so laufen wie vorher?** Die Szene läuft in den Ticks 1 und 2, pausiert in Tick 3 und kommt in Tick 4 wieder. `frisch` ist der Hall, der bei jedem Eintritt neu beginnt:

```fuga
(defop frisch [(x Float)] -> Float
  (reset-when (entered?)
    (let [s (max x (* 0.5 (prev s 0.0)))] s)))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (if (= t 3) 0.0 (bypass false (frisch ton))))
```

| | Tick 1 bis 6 |
| --- | --- |
| nie geklickt, ohne Klammer | 8, 4, 0, 0, 0, 0 |
| A, mit der Klammer | 8, 4, 0, 0, 0, 0 |
| B, mit der Klammer | 8, 4, 0, 2, 1, 0.5 |

- **A (Empfehlung): Ja, die Klammer mit `false` ändert nichts.** Dafür braucht es einen neuen Satz, **S9**: Im Zweig eines `bypass` ist `(entered?)` wahr, wenn der Aufruf bei der vorigen Aktivierung des Kontexts darum überbrückt war, und sonst, was es ohne das `bypass` wäre. Das Wiedereinschalten ist weiter ein Eintritt, wie in den Tabellen zu K1. S9 ist eine Ausnahme von [[ENTER-01]] und [[ENTER-02]]: Für die Zahlen ist ein `bypass` dann nicht mehr in jedem Fall das `if`, für das es steht.
- **B: Nein, sie verhält sich wie das `if`, für das sie steht.** Es bleibt bei S1 bis S8, ohne Ausnahme. In Tick 4 blitzt der alte Hall auf, obwohl `frisch` gerade dafür geschrieben ist, dass er es nicht tut.

Ich empfehle A, weil man der Klammer nicht ansieht, dass sie etwas ändert, und weil R1 dasselbe schon für das Anlegen und Entfernen sagt. Dagegen spricht ein weiterer Satz, den man kennen muss, um `bypass` als Umschreibung zu verstehen. Der erste Teil von S6 folgt aus S9; S6 bleibt trotzdem, wie es ist. Bis zur Antwort baue ich A.

Mit A gilt auch: Ein `reset-when` um ein `bypass` ist für das `(entered?)` darin kein Eintritt, wenn es ohne das `bypass` keiner wäre.

**Eine Folge ohne Karte.** S1 gibt dem ersten Eingang und dem Ergebnis denselben Typ. Steht vorne eine Zahl ohne Punkt und das Ergebnis ist ein `Float`, ist die Zahl im `bypass` ein `Float` ([[NUM-08]]). Meist ist das dasselbe. Bei `(random 7)` nicht: `(bypass false (random 7))` rechnet mit 7.0 als Samen und gibt eine andere Zahl als `(random 7)`, dieselbe wie `(random 7.0)`.

## Nachtrag vom 23.12.2026, 03:45 UTC: Was die Durchsicht des Baus geändert hat

Eine Durchsicht mit frischem Kontext hat den Bau gegen die Sätze gehalten. Die Karten bleiben, wie sie sind. Zwei Sätze bekommen einen engeren Wortlaut, und fünf Punkte werden genauer.

**S9, genauer.** Ist der Zweig eines `bypass` der Kontext eines `(entered?)`, ist es wahr, wenn der Aufruf bei der vorigen Aktivierung des Kontexts darum überbrückt war, und sonst, was es ohne das `bypass` wäre. Der erste Wortlaut sagte „Im Zweig eines `bypass`“ und traf damit auch ein `(entered?)`, das in einem eigenen Zweig im Aufruf steht. Für das gilt [[ENTER-01]] wie immer: `(bypass (= t 3) (+ 0 (if (< 0 t) (if (entered?) 1 0) 0)))` gibt 1, 0, 0, 0, 0.

**S6 wird zu zwei Sätzen**, weil man seine Hälften einzeln ändern und verletzen kann:

- **S6.** Legt ein Swap ein `bypass` um einen Ausdruck, übernimmt dessen Zweig das Bit für `(entered?)` vom Kontext darum.
- **S10.** Entfernt ein Swap ein `bypass`, ist das Bit seines Zweigs kein Verlust.

**Ob ein `bypass` neu ist, entscheidet der Aufruf.** S6 und S9 sprechen vom Aufruf, um den das `bypass` steht. Der Swap findet ihn wie eine Instanz ([[SWAP-04]], [[SWAP-05]]) und nicht über die Reihenfolge der `bypass`. War in einer Kette ein Knoten überbrückt und kommt eine Klammer mit `false` um einen anderen, tritt der andere nicht ein. Stehen mehrere `bypass` um einen Aufruf, zählt, ob eines ihn überbrückt hat.

**Ein Reset vergisst nicht, dass der Aufruf überbrückt war.** Schaltet das Programm ihn im Tick des Resets wieder ein, tritt er ein. S9 macht damit auch eine Ausnahme von [[ENTER-06]].

**Auch `Save`, `fired?` und `output` haben keinen ersten Eingang.** Vorne steht in ihnen ein Name, wie in `port`, `control` und `stored`. Bindet ein Programm einen dieser Namen selbst, ist es ein Aufruf wie jeder andere und hat einen.

**Eine dritte Folge ohne Karte.** Der erste Eingang rechnet in jedem Tick, auch neben einem überbrückten Aufruf. Ein `readback` als Aufruf unterbricht einen Kreis, weil es seinen Wert erst später liest ([[GPU-49]]); in einem `bypass` steht der Wert daneben noch einmal ohne diese Verzögerung. Der Kreis ist dann einer im selben Tick, `E-KAUSAL-01`, auch mit `false`. Ein solches `readback` lässt sich nicht überbrücken.

**Wo ein `bypass` nicht sein `let` und `if` ist.** kern 1.2 sagt: „Eine Umschreibung hat keine eigene Bedeutung; sie steht für Kernformen und Operatoren.“ S5, S6, S8, S9 und S10 geben `bypass` eine: für die Stelle und die Aufrufstelle, für die Zuordnung eines Swaps und für `(entered?)`. Für alles andere gilt der Satz weiter. Sonst zählt der Zweig, den ein `bypass` schreibt, wie der eines `if`, auch für die Warnung, auf die der Kasten `instances` wartet ([[DEFOP-04]]).

## Nachtrag vom 23.12.2026, 12:58 UTC: Die Antwort auf Karte 3

Johannes hat am 23.12.2026 um 12:55:23 UTC auf „Überbrücken, zweimal geklickt: Soll der Knoten danach genau laufen wie vorher?“ mit „A: Ja, genau wie vorher“ geantwortet. Damit gilt S9 in der Fassung des Nachtrags von 03:45 UTC. Der Satz selbst stand nicht auf der Karte; ihn entscheidet der Merge des Pull Requests, wie S1 bis S8 und S10. Gebaut war schon diese Antwort, am Modell ändert sich nichts.
