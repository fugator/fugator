# Abschalten und Überbrücken: Fragen zum Entscheiden

Paket Abschalten und Überbrücken, [Issue #411](https://github.com/fugator/fugator/issues/411). Stand vor der ersten Karte: 22.12.2026, geprüft an `main` bei 83a459c und am Zweig von Pull Request 350 bei d698b70. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Du willst im Graph einen Effekt kurz abschalten, und das Signal läuft durch. Die Bedeutung ist seit dem 03.12. entschieden: Statt des Ausdrucks gilt sein erster Eingang, und was er an Zustand hat, friert ein. Es fehlen die Form, der Name und was das Umschalten mit dem Zustand davor macht.
2. Ich empfehle die Form `(bypass true (zoom …))`: Sie legt sich um den Knoten, steht auch in einer Kette mit `|>`, und `false` schaltet ihn wieder ein.
3. Mit den Formen von heute kostet der erste Klick das Gedächtnis von allem, was im überbrückten Ausdruck links steht. Das habe ich nachgerechnet. Unter der Empfehlung kostet er nichts.
4. Zwei Karten: wie es im Text steht (K1), und was der zweite Klick schreibt (K2).
5. Gebaut wird erst auf dein Wort, und erst nach Pull Request 350 (Swap und Übergänge).

## Worum es geht

**Auftrag.** Johannes hat am 22.12.2026 um 19:13:33 UTC auf die Karte „Soll ich "Native Operatoren" und "Knoten überbrücken" jetzt vorbereiten?“ mit „Ja, beide“ geantwortet. Vorbereiten heißt: dieses Dokument und die Karten.

**Was entschieden ist.** `kern.md` 7 Nr. 20:

> Abschalten und Überbrücken sind Gesten, die Programmtext schreiben (`when` für eine Wirkung oder Ebene; der erste Eingang anstelle eines Ausdrucks gleichen Typs); mit einem Literal als Bedingung ist das Umschalten eine Wertänderung (W8 Regel 2). Der Name der Umschreibung gehört NM.

`nf-abschluss.md`, Abschnitt 5, Punkt 13:

> Abschalten und Überbrücken. Beides sind Gesten, die Programmtext schreiben, mit den Formen, die es gibt. Abschalten gilt für eine Wirkung oder eine Ebene: Sie steht dann in einem Zweig, der nicht läuft (`when`). Überbrücken gilt für einen Ausdruck, dessen Ergebnis denselben Typ hat wie sein erster Eingang: Dann gilt dieser Eingang, und der Ausdruck bleibt im anderen Zweig erhalten. Wo beides nicht passt, entsteht ein Loch (NE 6.1a). Was im abgeschalteten Ausdruck Zustand hat, friert ein (E14). Steht die Bedingung als Literal da, ist das Umschalten eine Wertänderung und braucht kein Übersetzen (W8 Regel 2: beide Zweige sind übersetzt); steht dort ein Control, ist es Bedienung. Der Name der Umschreibung (`bypass`) gehört NM.

[[EFFECT-06]] hat das für Ebenen geändert: „Eine Ebene schaltet man ab, indem man sie in ein `if` stellt, dessen anderer Zweig eine leere Ebene ist.“ `when` gilt seither nur für Wirkungen ([[EFFECT-18]]).

**Stand.** Was „heute“ heißt, hat das Modell gerechnet (`python model/spec.py run`), auf `main` und am Zweig von Pull Request 350 mit demselben Ergebnis. Was unter der Empfehlung herauskäme, habe ich von Hand aus ihren Sätzen gerechnet; `bypass` kennt das Modell nicht. In den Beispielen steht `hall` für einen Operator mit Gedächtnis:

```fuga
(defop hall [(x Float)] -> Float
  (let [s (max x (* 0.5 (prev s 0.0)))] s))
```

`ton` ist 8.0 im ersten Tick und danach 0.0; `(hall ton)` klingt also ab: 8, 4, 2, 1, 0.5.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Art | Karte | warum |
| --- | --- | --- | --- |
| K1 Wie ein überbrückter Knoten im Text steht: S1 bis S7 | Wurzel | ja | man schreibt und liest es, gezeigt an 04-audio |
| K2 Was der zweite Klick schreibt: G2 | hängt an keiner anderen Antwort | ja | man fühlt es auf der Bühne, gezeigt an 04-audio |
| G1 Welchen Text welcher Knoten bekommt | Folge entschiedener Sätze | keine | nf Abschnitt 5 Nr. 13, [[EFFECT-06]] und [[EFFECT-18]] legen es fest |
| G3 Wie es im Graph aussieht | Werkzeug | keine | keine Regel über Fuga; das Bild steht in der Lesefassung |
| R3 Die Liste `covers` | Zählung | keine | kein Programm hängt daran |

Dass Zustand einfriert und dass ohne passenden Eingang ein Loch entsteht, ist entschieden und steht hier nicht zur Wahl. Willst du es anders oder zu einem Punkt ohne Karte doch eine, sag es.

## Wurzeln und Konflikte

**R1. Das `bypass` zählt nicht in der Stelle (S6).** Die Stelle ist die Adresse, unter der ein Swap den Zustand wiederfindet. Drei entschiedene Sätze sagen für eine Umschreibung etwas anderes:

- [[REWRITE-02]]: „Stellen werden am umgeschriebenen Baum gebildet (`|>`, `when`, `every`, `xfade`, `derive`)“
- [[SWAP-09]]: „Die Stelle enthält den Zweig immer; der Zweig eines `match` ist sein Fall, nicht seine Position.“
- [[RAND-02]]: Zur Aufrufstelle gehören „die Namen der `let`-Bindungen und die Zweige“.

Streng danach läge nach dem ersten Klick alles im Ausdruck in einer neuen Bindung oder einem neuen Zweig, und sein Zustand wäre verloren. Ein Vorbild für die Ausnahme ist entschieden (`nd-abschluss.md`, Ergänzung zu N8): „`catch` ist kein Segment der Stelle, wie `reset-when`. Ein `try` um einen Ausdruck zu legen oder zu entfernen ändert keine Stelle der Zellen darin.“ S6 sagt dasselbe für `bypass`. ADR-0132 ergänzt damit [[ADR-0070]], [[ADR-0074]] und [[ADR-0092]], ohne ihren Text zu ändern.

**R2. `bypass` steht in der Kette (S5).** [[DEFOP-32]] sagt: „Andere Formen stehen nicht in der Kette.“ S5 macht für `bypass` eine Ausnahme, wie [[DEFOP-31]] sie für `for-each` hat. Ohne sie müsste die Geste jede Kette umbauen; 48 Dateien des Korpus schreiben `|>`. ADR-0132 ergänzt [[ADR-0063]].

**R3. kern 7 Nr. 20 kommt auf eine Liste.** ADR-0080 sagt unter T3: „kern 7 Nr. 20 zählte nur, weil der alte Wortlaut von [[EVERY-01]] zufällig darin stand, und kommt auf keine Liste.“ Mit diesem Paket tragen Regeln den Satz wirklich. ADR-0132 nimmt ihn deshalb in ihre Liste `covers` und ändert T3 darin.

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

Die Geste zieht die Balken in den Ausdruck hinein und erfindet einen Namen. Im Graph wird aus dem Knoten ein Bereich mit zwei Zweigen. Die Balken bekommen eine neue Stelle: `:smooth` verliert sein Gedächtnis, und sie fangen neu an.

**C: eine Angabe am Aufruf.**

```fuga
(zoom (+ 1.0 (* 0.1 kick)) :bypass true)
```

Kurz, aber jeder Operator bekäme einen Parameter, der nicht in seiner Definition steht. Ein eigener Parameter `:bypass` stieße damit zusammen, und in der Klammer sieht der Schalter aus wie eine Einstellung des Effekts.

**Was der erste Klick kostet**, gerechnet an `(|> (hall ton) (* 3.0) (+ 1.0))`. Nach Tick 2 wird `(* 3.0)` überbrückt:

| Fassung ab Tick 3 | Ticks 1 bis 5 | |
| --- | --- | --- |
| ohne Klick | 25, 13, 7, 4, 2.5 | |
| A `(bypass true (* 3.0))` | 25, 13, 3, 2, 1.5 | der Hall klingt weiter, von Hand nach S1 und S6 |
| B, Verlust angenommen | 25, 13, 1, 1, 1 | der Hall ist weg, vom Modell gerechnet |
| B, Verlust nicht bestätigt | 25, 13, 7, 4, 2.5 | der Swap wird abgelehnt ([[SWAP-14]]) |

In `:develop` gilt ein Verlust als im Voraus bestätigt (NE 6.1a, F5); dort trifft die dritte Zeile zu.

**Die Sätze unter A.**

- **S1.** `(bypass c e)` ist der erste Eingang von `e`, wenn `c` wahr ist, sonst `e`.
- **S2.** Der erste Eingang eines Ausdrucks ist, was `|>` in ihn einsetzt: bei einem Aufruf das erste positionelle Argument, bei `for-each` die Sammlung des ersten Binders.
- **S3.** Der erste Eingang wird in jedem Tick einmal gerechnet; der Rest von `e` ist ein Zweig, der nur läuft, wenn `c` falsch ist.
- **S4.** `e` hat denselben Typ wie sein erster Eingang, sonst ist es `E-TYP-09`; hat `e` keinen ersten Eingang, ist es `E-FORM-03`.
- **S5.** `(|> a (bypass c (f b)))` ist `(bypass c (f a b))`.
- **S6.** `bypass` ist kein Segment der Stelle und kein Teil der Aufrufstelle; ein `bypass` um einen Ausdruck zu legen oder zu entfernen kostet keinen Zustand.
- **S7.** `bypass` ist der Kopf einer Umschreibung wie `when`; eine Bindung verdeckt ihn.

| Programm | Ergebnis | nach |
| --- | --- | --- |
| `(bypass true (* 3.0 2.0))` | 3.0 | S1, S2 |
| `(bypass false (* 3.0 2.0))` | 6.0 | S1 |
| `(\|> 3.0 (bypass true (* 2.0)) (+ 1.0))` | 4.0 | S5 |
| `(bypass true (for-each [x [1 2]] (* x 2)))` | `[1 2]` | S2 |
| `(bypass true (let [n (+ (prev n 0) 1)] n))` | `E-FORM-03` | S4: ein `let` ist kein Aufruf |
| `(bypass true (< 1 2))` | `E-TYP-09` | S4: `Int` hinein, `Bool` heraus |
| `(bypass (= t 3) (hall ton))`, `t` zählt die Ticks | 8, 4, 0, 2, 1 | S3: In Tick 3 kommt `ton` durch, `hall` steht |

Dieselben Zahlen gibt heute die Schreibweise `(let [x a] (if c x (f x b)))`; `E-TYP-09` ebenso.

**Zustand über alle Klicks.** `(hall ton)`, nach Tick 2 überbrückt, nach Tick 4 wieder eingeschaltet, nach Tick 6 die Hülle entfernt: 8, 4, 0, 0, 2, 1, 0.5, 0.25. Der Hall macht dort weiter, wo er stand. Auf der Bühne heißt das: Überbrückst du `(trails 0.9)` in `26-schwarm` und schaltest es nach einer Minute wieder ein, blitzt die alte Spur kurz auf. Wer das nicht will, schreibt es in den Operator, `(reset-when (entered?) …)`; mit `bypass` in Tick 3 gibt das 8, 4, 0, 0, 0 statt 8, 4, 0, 2, 1.

**Was daraus folgt**, ohne eigenen Satz:

- Überbrückt gilt der Eingang, wie er ist. `(bypass true (resize bild (rel 0.5)))` gibt `bild` in seiner alten Größe. Passt die dahinter nicht, gelten [[RASTER-22]] und [[RASTER-24]].
- Der Rest von `e` sendet nichts und rechnet nichts, solange er überbrückt ist. Der Prüfer meldet Befunde darin trotzdem ([[IF-03]]).
- In `(bypass true (|> a (f b) (g)))` ist nur `g` überbrückt, weil die Kette `(g (f a b))` ist. Jeder Knoten bekommt sein eigenes `bypass`.
- Wieder einzuschalten ist ein Eintritt für jedes `(entered?)` im übersprungenen Teil ([[ENTER-02]]).

**Gegenposition.** A bringt eine Umschreibung mehr, und S6 ist eine Ausnahme von drei Sätzen. B braucht beides nicht und ist, was nf mit „mit den Formen, die es gibt“ sagt. Nur hält B nicht, was derselbe Punkt meint: Das Signal läuft weiter, aber ohne sein Gedächtnis. Andere Namen wären `skip` oder `mute`; `bypass` steht schon in nf und heißt in TouchDesigner und ComfyUI genauso. In TouchDesigner gilt auch derselbe Eingang: „Regardless of how many inputs an operator has, the first input is passed through.“ ([Bypass Flag](https://derivative.ca/UserGuide/Bypass_Flag))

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

Dafür ist jeder Klick eine neue Fassung, die erst übersetzt wird und dann umschaltet.

- **G2** (unter A). Der erste Klick legt die Hülle mit `true` um den Knoten; jeder weitere schaltet das Literal um. Die Hülle zu entfernen ist eine eigene Handlung.

Dasselbe gilt für `(when false …)`. Steht als Bedingung ein Control, bedient der Klick das Control. Steht dort ein anderer Ausdruck, etwa `(> kick 0.5)`, schaltet das Programm selbst, und der Klick ändert nichts.

**Gegenposition.** Unter A sammeln sich Hüllen mit `false` im Text. Unter B bleibt er sauber, und Zustand kostet auch B nichts (S6). Entschieden ist, dass das Umschalten mit einem Literal eine Wertänderung ist; beim ersten Klick und unter B ist es das nicht.

## G1. Welchen Text welcher Knoten bekommt

| Knoten | Beispiel | Text nach dem Klick |
| --- | --- | --- |
| eine Wirkung | `(send hell -> lampe)` | `(when false (send hell -> lampe))` |
| ein Ausdruck, dessen erster Eingang denselben Typ hat | `(zoom bild 1.1)` | `(bypass true (zoom bild 1.1))` |
| eine Ebene, die ganz weg soll | `(funken ps)` | `(if false (funken ps) leer)` |
| sonst | `(rms klang)` | `(if true _ (rms klang))` |

Die letzte Zeile ist das Loch. In `:develop` wartet, was den Wert braucht, und der Rest läuft. In den anderen Modi wird die Geste nicht angenommen, wenn ein Ausgang, eine Wirkung oder ein Port von dem Loch abhängt (NE 6.1a, F1). Im Graph ist deshalb schon vor dem Klick zu sehen, ob Überbrücken geht. Einen Namen für `leer` gibt es noch nicht; er gehört nach [[EFFECT-06]] der Bibliothek, und bis dahin fehlt der Geste diese Zeile.

Für den Bau ist das keine Regel über Fuga. Es ist die erste Zeile der „Liste der Gesten im Graph mit ihrer Textänderung“, die W2 für die Werkzeuge vorgemerkt hat.

## G3. Wie es im Graph aussieht

Der Knoten bleibt an seinem Platz und wird blass, das Kabel läuft sichtbar an ihm vorbei. Seine übrigen Eingänge bleiben angeschlossen. Mit `false` sieht er aus wie jeder andere, mit einem kleinen Zeichen für die Hülle. Eine abgeschaltete Wirkung wird genauso blass, ohne Kabel daran vorbei.

## Zusagen

- [[ZS-26]] (gleichbedeutende Fassung) hält mit S5 und S6: `(bypass c …)` in der Kette und verschachtelt geben dieselbe Stelle.
- [[ZS-27]] und [[ZS-28]] (was ein Swap nicht zuordnet; hin und zurück) halten: S6 ordnet mehr zu, und jede Zelle hat weiter genau eine Stelle, weil der erste Eingang nur einmal dasteht (S3).
- [[ZS-22]] und [[ZS-23]] vergleichen Programme mit `let` und `if`, die niemand als `bypass` geschrieben hat; für sie ändert sich nichts.
- [[ZS-30]] hält: Was überbrückt ist, läuft nicht, wie ein Zweig, der nicht läuft.
- [[ZS-10]] und [[ZS-25]] berührt das Paket nicht. Neue Zusagen und neue Fehlercodes schlage ich nicht vor.

## Nicht in diesem Paket

- Der Name der leeren Ebene (Bibliothek).
- Wie Löcher sich verhalten: Paket Löcher und Fehler, Pull Request 407.
- Das Werkzeug selbst, der Graph und seine Gesten.
- Solo, also alles andere stumm, und mehrere Knoten mit einem Klick.

## Was der Bau ändert

Auf Johannes' Wort und nach Pull Request 350: ein Kapitel `57-bypass` mit den Regeln `BYPASS-01` bis `BYPASS-07`, ihre Beispiele aus den Tabellen oben, die Umschreibung und S6 im Modell, `bypass` als Glied einer Kette ([[DEFOP-32]]), und ADR-0132. Der Pull Request ist heute Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C. G1 bis G3 stehen dann in ADR-0132 als Vorgabe für die Werkzeuge, nicht als Regeln.

## Karten

Beide kommen zusammen, keine hängt an der anderen.

1. K1 „Wie soll ein überbrückter Knoten im Text stehen?“ mit A, B und C.
2. K2 „Was soll der zweite Klick auf den Knoten tun?“ mit A und B.
