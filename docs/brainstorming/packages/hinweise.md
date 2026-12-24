# Zuordnungshinweise: welcher Node in der neuen Fassung welcher war

Paket Zuordnungshinweise, [Issue #542](https://github.com/fugator/fugator/issues/542). Geschrieben am 23. und 24.12.2026, gerechnet auf dem Stand von Pull Request 537 (0b6fcdfe). Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit ([[ADR-0043]] Satz 5).

## Kurz

1. Vier Gesten im Graph lassen heute einen Node sein Gedächtnis verlieren, obwohl der Editor genau weiß, welcher Node welcher war: umbenennen, gruppieren, eine Definition auflösen und einen zweiten Draht aus einem Aufruf ziehen, der noch keinen Namen hat. Der Swap wird abgelehnt, bis du den Verlust bestätigst.
2. Entschieden ist seit dem 01.12.2026, dass der Editor es dem Swap sagen darf (E16) und wie es vorläufig heißt, `(Moved alt neu)` (N8). Das Modell hält daran am Kasten `hints` an. Dieses Paket baut `Moved`. Mit ihm behält jede der vier Gesten jede Zelle. Was ein `every-when` hält, bleibt dabei auch stehen, mit den vier Ausnahmen, die unter K2 stehen.
3. Zwei Punkte bekommen eine Karte:
   - **K1, wie man es schreibt.** Ich empfehle, bei der vorläufigen Schreibweise zu bleiben: `(Moved [main env] [main pegel])`.
   - **K2, ob Umbenennen einen gehaltenen Wert neu holt.** Hält `(every-when bild merker)` einen Wert bis zum nächsten Bild und du nennst `merker` um, holt der Swap ihn nach dem Wortlaut von heute sofort neu. Ich empfehle, dass er bis zum Bild stehen bleibt.
4. Alles andere entscheidet dein Merge des Pull Requests: achtzehn Sätze, unten je mit einem Beispiel, und ihre Folgen für entschiedenen Text in einem eigenen Abschnitt.
5. Eines bleibt, wie es ist, obwohl man es sieht: `random` gibt nach dem Umbenennen seiner Bindung andere Zahlen, denn [[RAND-02]] macht den Namen zum Teil der Aufrufstelle. Das ist eine eigene Frage für danach.

## Worum es geht

**Anlass.** Johannes schrieb am 23.12.2026 um 21:47:24 UTC: „Können wir noch mehr jetzt schon machen .... Haben gerade Tokens“, und um 22:07:44 UTC „Ja“ auf die Frage, ob vier Teile vor dem Januar beginnen sollen. Dieser ist der vierte: dass ein Node sein Gedächtnis behält, wenn du ihn umbenennst oder gruppierst. Die Gesten hat der Thread „Oberfläche und Zeichnen für Januar planen“ aufgeschrieben, 31 Stück, je mit dem Text davor und danach; vier davon brauchen einen Zuordnungshinweis.

**Der entschiedene Text.**

- N8 (`nd-abschluss.md`): „`:was` und `:keep` stehen an einer Definition und gelten für alle ihre Instanzen. `(Moved alt neu)` und `(Keep stelle)` sind Deklarationen und nennen eine einzelne Stelle; sie werden gebraucht, wo es um eine bestimmte Instanz geht oder um eine Zelle in einem Operator, den man nicht selbst schreibt. `Moved` wirkt in dem Swap, der es einführt, und wird danach als entfernbar gemeldet (wie `:was`, B2 Regel 6). Eine Stelle ist ein Vektor von Segmenten in dieser Reihenfolge: Island, Bindung, Operator (mit Nummer, wo nötig), Element-Schlüssel, Zweig, Schritt, Name. `frame`, `reset-when` und `every-when` sind keine Segmente; das Format trägt eine Version. Vorläufige Schreibweise: `[main level glow g]`, Zweig als Fall `(Sturm)`, Nummer als `(glow 2)`, Element als `(key 7)`. Die endgültige Zeichenfolge legt Stufe 0 am Testkorpus aus Fassungspaaren fest.“
- E16 (`korpus/befunde.md`): „**Hinweise** kommen auf zwei Wegen: im Quelltext (`:id`, `:was`) und am Swap selbst (was Editor oder LLM beim Umbenennen wissen, `(Moved alt neu)`); letztere stehen im Journal.“
- Schritt 1 der Zuordnung (`nd-abschluss.md`): „Hinweise: `Moved`, `:was`, der Name aus `:keep`.“ Er kommt vor allen anderen. Dahinter: „Bewusst nicht von selbst zugeordnet: eine Zelle, die in einen neuen Operator herausgezogen wird (A4), eine umbenannte Bindung, eine umbenannte und zugleich geänderte Zelle (`dots` in `20b`). Dort fragt der Plan, oder das Werkzeug liefert den Hinweis.“
- [[REWRITE-02]]: „Stellen werden am umgeschriebenen Baum gebildet (`|>`, `when`, `every`, `xfade`, `derive`)“.

**Das Wort.** `nd-abschluss.md` hat für eine Angabe, die der Zuordnung hilft, den Begriff „Zuordnungshinweis“ festgelegt, weil „Hinweis“ schon die leiseste Meldung des Prüfers ist. Dieses Dokument hält sich daran.

**Wer ihn schreibt.** Meist niemand: Der Editor kennt die Geste und schickt den Zuordnungshinweis mit dem Swap; im Text steht nichts, und im Journal steht er. Wer im Text umbenennt oder ein LLM umbauen lässt, schreibt ihn als `Moved` dazu und löscht ihn danach. Das Modell kennt nur den Weg über den Text; was gilt, ist auf beiden Wegen dasselbe.

**Wie gerechnet.** Der Koordinator bat, im Modell zu beginnen; der Code steht deshalb schon im Branch. Jeder Wert unten ist vom Modell gerechnet und an den Sätzen nachgeprüft; die Werte unter B von K2 gibt das Modell, wenn es die Texte ohne H16 vergleicht. Ein Swap, der etwas verlöre, ist abgelehnt, und die alte Fassung läuft weiter ([[SWAP-01]]).

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Art | spürbar ([[ADR-0079]] Satz 1)? | Karte |
| --- | --- | --- | --- |
| K1 Schreibweise (H1, H4, H6, H7, H9, H10) | Konflikt mit N8: „Die endgültige Zeichenfolge legt Stufe 0 […] fest“ | ja, beim Schreiben: dieselbe Zeile ist unter einer Antwort ein Fehler | ja |
| K2 Umbenennen und gehaltene Werte (H16) | Konflikt mit [[EVERY-20]], [[STEP-34]], [[STEP-55]], [[SWAP-05]] und [[SWAP-19]], die den Text vergleichen | ja: SZ-02 zeigt einen Klick ein Bild zu früh | ja |
| R1 `Moved` gilt für jede Instanz und jedes Element (H5, H11, H12) | Konflikt mit N8 | nein: Ohne das schickte der Editor je Instanz einen, mit demselben Ergebnis | nein |
| R2 was eine Stelle nennen kann, und in welcher Folge (H6, H9) | Konflikt mit N8 | nein: Dass der zweite Draht sein Gedächtnis behält, ist der Auftrag | nein |
| R3 was eine Nummer zählt, und die Bindung vor dem Aufruf (H7, H8) | Zweifel: N8 sagt nur „mit Nummer, wo nötig“ | nein: Der Editor rechnet die Nummer aus | nein |
| R4 Warnung, Hinweis oder Fehler (H15, H18) | Konflikt mit E16, das für `:was` nur „entfernbar“ sagt | nein: Abgelehnt wird der Swap so oder so, wenn etwas verloren geht | nein |
| R5 die Version des Formats | Zweifel | nein | nein |
| R6 Zellen, die denselben Wert halten (H17) | Zweifel: kein entschiedener Text | nein: Ohne den Satz verlöre das Gruppieren den Stand, den es nach dem Auftrag behält | nein |
| H1 bis H4, H10, H13, H14 | Folgen von N8 und Schritt 1 | nein | nein |

Verlangst du für einen Punkt eine Karte, bekommt er eine ([[ADR-0079]] Satz 5).

## K1 Wie schreibt man einen Zuordnungshinweis?

SZ-02, „Klang treibt Bild“: Die Hüllkurve steigt, solange eine Taste gedrückt ist, und fällt danach.

```
(defop huelle [(gate Bool) (an Float) (ab Float)] -> Float
  (let [lvl (if gate
              (let [x (+ (prev lvl 0.0) an)] (if (< 1.0 x) 1.0 x))
              (let [x (- (prev lvl 0.0) ab)] (if (< x 0.0) 0.0 x)))]
    lvl))
(let [t    (+ (prev t 0) 1)
      gate (if (< t 3) false (< t 9))
      env  (huelle gate 0.25 0.125)]
  env)
```

Die Taste liegt in Tick 3 bis 8. Nach Tick 5, mitten im Anstieg, nennst du `env` in `pegel` um:

| | Tick 1 bis 9 |
| --- | --- |
| heute, mit bestätigtem Verlust | 0.0 0.0 0.25 0.5 0.75 **0.25 0.5 0.75 0.625** |
| mit Zuordnungshinweis | 0.0 0.0 0.25 0.5 0.75 1.0 1.0 1.0 0.875 |

Der Ton knackt nicht mehr, und das Bild fällt nicht mehr ins Dunkel. Die Frage ist nur, was da steht, wenn es jemand schreibt oder im Journal liest.

**A: wie in N8 (empfohlen).** Eine Stelle ist ein Vektor aus Segmenten. Nur die eckige Klammer, nichts Neues zu lernen, und jedes Segment ist ein Stück, das schon im Programm steht:

```
(Moved [main env] [main pegel])                   ; umbenannt
(Moved [main env] [main ton env])                 ; gruppiert
(Moved [main ton huelle] [main huelle1])          ; zweiter Draht: der Aufruf bekommt einen Namen
(Moved [main bild (Sturm)] [main bild (Orkan)])   ; ein Fall heißt anders
(Moved [main punkte for-each (key 7) n] [main n]) ; ein Element
```

Unter A gilt die Zeichenfolge aus N8 als festgelegt und nicht mehr als vorläufig. Das nimmt vorweg, was N8 der Stufe 0 überlässt; ändern kann sie danach nur eine neue Entscheidung. `(Moved main/env main/pegel)` ist `E-FORM-03`.

**B: als Pfad mit Schrägstrich.** `(Moved main/env main/pegel)`. Kürzer. Aber der Schrägstrich trennt schon Modul und Name (`f/glow`, [[MOD-20]]), und Nummern, Fälle und Schlüssel bräuchten eigene Zeichen, etwa `main/bild/(Sturm)`, das kein Blatt mehr ist. Hier wäre `(Moved [main env] [main pegel])` der Fehler.

**C: am neuen Namen, `:was`.** `(let [pegel :was env (huelle gate 0.25 0.125)] pegel)`. Der Zuordnungshinweis steht, wo man hinsieht. Aber ein `let` hat Paare aus Name und Ausdruck, wo „statt eines Namens […] ein Vektor aus zwei Namen stehen“ darf ([[LET-01]]), und keinen Platz für ein drittes Stück: Heute sind das zwei Bindungen, `pegel` mit dem Wert `:was` und `env` mit der Hüllkurve, und niemand meldet etwas. Ein Aufruf ohne Namen, ein Zweig oder ein Element hat gar keinen Ort dafür, also bräuchte der zweite Draht doch A oder B. N8 sieht `:was` an Definitionen vor; das bleibt möglich und kommt mit einem späteren Paket.

## K2 Holt Umbenennen einen gehaltenen Wert neu?

[[EVERY-20]] sagt: „Ein `every-when`-Körper ist nach einem Swap geändert, wenn der Swap seinen Code ändert: ihn selbst, seine Literale oder etwas, das er aufruft.“ Ein geänderter Körper läuft im nächsten Tick ([[EVERY-16]]). Steht der umbenannte Name in ihm, ist sein Text ein anderer.

SZ-02, „Ein Klick, kürzer als ein Bild“: Der Klick fällt in Tick 4, ein Bild gibt es in jedem dritten Tick, und `merker` hebt den Klick bis dahin auf.

```
(let [t      (+ (prev t 0) 1)
      klick  (= t 4)
      bild   (= (mod t 3) 0)
      merker (if klick true (if (prev bild false) false (prev merker false)))]
  (every-when bild merker))
```

Nach Tick 4 nennst du `merker` in `blitz` um. Ist der Klick im Bild zu sehen?

| Antwort | Tick 1 bis 9 |
| --- | --- |
| A: der gehaltene Wert bleibt stehen (empfohlen) | nein nein nein nein nein **ja ja ja** nein |
| B: er wird neu geholt | nein nein nein nein **ja ja ja ja** nein |

Unter B blitzt es in Tick 5, mitten in einem Bild, das längst steht. Größer sieht man es an einem Balken, der auf jeden vierten Tick die Höhe übernimmt, `(every-when kick hoehe)` mit `hoehe` gleich `(* 10 t)`, wenn du `hoehe` nach Tick 2 umbenennst: A gibt `10 10 10 10 50 50 50 50 90`, B `10 10 30 30 50 50 50 50 90`.

Den Text vergleicht der Swap noch an drei anderen Stellen, und unter B geht dort mehr verloren als ein Wert:

- **Zähler ohne eigenen Namen** ([[SWAP-05]], [[SWAP-19]]). `(zaehler a)` steht für sich, du nennst `a` in `c` um und stellst einen zweiten Zähler davor, `(+ (* 100 (zaehler e)) (zaehler c))`. Unter A findet der alte Stand `(zaehler c)`: `1 2 703 1404`. Unter B steht `(zaehler a)` nirgends mehr, der Swap geht nach der Reihenfolge, und der Stand landet still beim falschen: `1 2 901 1602`.
- **Der laufende Schritt eines Ablaufs.** [[STEP-34]] findet ihn „über gleichen umgeschriebenen Text, der in beiden Fassungen einmal vorkommt“. Heißt darin ein Name anders, sucht der Swap ihn unter B an seinem Platz; nennt ein Schritt davor den Namen auch oder kommt davor einer dazu, ist der Swap abgelehnt. Unter A läuft er mit seiner Restzeit weiter.
- **Die fertigen Teile eines `together`** ([[STEP-55]]). Unter B gilt ein Teil mit umbenanntem Namen als neu und sendet ein zweites Mal.

**A (empfohlen):** Zwei Namen sind für den Vergleich gleich, wenn sie nach einem Zuordnungshinweis dasselbe nennen (H16). **B:** Es bleibt beim Text; H16 fällt weg.

**Was auch unter A neu geholt wird.** H16 vergleicht Namen, sonst nichts. Der Text des Körpers ist trotzdem ein anderer, wenn

- im Körper selbst etwas einen Namen bekommt oder gruppiert wird: Da steht danach ein `let` oder ein Aufruf, der vorher nicht dastand;
- der Körper beim Gruppieren in die neue Definition wandert und dort ein Eingang anders heißt als der Draht, den er vorher las; heißt er gleich, bleibt der Wert stehen;
- der Draht, den der Körper liest, nach der Geste nicht mehr genau den alten Wert hat, etwa weil ein `(* 2 …)` außerhalb der Gruppe geblieben ist;
- der Körper den Fall eines Enums nennt, und der Fall heißt jetzt anders. Ein Zuordnungshinweis nennt den Zweig, nicht den Fall in der Definition des Enums.

Es geht jedes Mal um einen Wert, den der nächste Lauf ohnehin holt, und nie um einen Zustand. Ohne Zuordnungshinweis gilt unter beiden Antworten, was heute gilt.

## Die Sätze

In den Beispielen steht nach `;; === swap 2`, was der Swap nach Tick 2 bringt.

### H1 Was ein Moved sagt

> `(Moved [alt] [neu])` steht auf oberster Ebene der neuen Fassung und ist ein Zuordnungshinweis: Was die Stelle `[alt]` in der alten Fassung nennt, ist das, was die Stelle `[neu]` in der neuen nennt.

```
(let [t (+ (prev t 0) 1)] t)
;; === swap 2
(Moved [main t] [main takt])
(let [takt (+ (prev takt 0) 10)] takt)
```

gibt `1, 2, 12, 22`. Ohne das `Moved` ist der Swap abgelehnt: `1, 2, 3, 4`. Anders geschrieben, etwa mit einer Stelle oder ohne eckige Klammern, ist es `E-FORM-03`; nicht auf oberster Ebene `E-FORM-04`, wie bei einem `defop`.

### H2 Er geht vor

> Ein Zuordnungshinweis geht jedem anderen Schritt der Zuordnung vor: Was er nennt, findet der Swap nur durch ihn.

Zwei Zähler tauschen die Namen. Mit den beiden Zuordnungshinweisen geht `a` an `b`, obwohl es in beiden Fassungen ein `a` gibt:

```
(let [a (+ (prev a 0) 1) b (+ (prev b 0) 100)] (- b a))
;; === swap 2
(Moved [main a] [main b])
(Moved [main b] [main a])
(let [a (+ (prev a 0) 100) b (+ (prev b 0) 2)] (- a b))
```

gibt `99, 198, 296, 394`; ohne sie `99, 198, -100, -2`. Was übrig bleibt, ordnet der Swap zu, als gäbe es das Genannte nicht. Heißen zwei Zellen `n` und bekommt eine davon mit einem Zuordnungshinweis einen neuen Namen, ist das andere `n` danach eindeutig, und [[SWAP-10]] findet es auch unter einer anderen Bindung.

### H3 Was darin steht, geht mit

> Was im Ausdruck einer genannten Stelle steht, geht mit ihr, und der Swap ordnet es darin zu wie in einem zugeordneten Körper.

Der zweite Draht aus `(* 0.5 (huelle gate 0.25 0.125))`: Der Aufruf bekommt den Namen `huelle1`, und die Zelle in `huelle` geht mit, ohne dass sie jemand nennt:

```
(Moved [main ton huelle] [main huelle1])
(let [t       (+ (prev t 0) 1)
      gate    (if (< t 3) false (< t 9))
      huelle1 (huelle gate 0.25 0.125)
      ton     (* 0.5 huelle1)
      hell    huelle1]
  (+ ton hell))
```

Bis Tick 5 gab `ton` `0.0 0.0 0.125 0.25 0.375`; ab Tick 6 steht die Hüllkurve auf 1.0, und die Summe ist `1.5`.

### H4 Womit eine Stelle beginnt

> Eine Stelle ist ein Vektor und beginnt mit `main`, dem Namen einer Island oder dem eines `defop`.

In einer anderen Island als `main`:

```
(defisland a :tick 60 :out [(p Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> p)))
(port a p)
;; === swap 2
(Moved [a n] [a m])
(defisland a :tick 60 :out [(p Int :init 0)]
  (let [m (+ (prev m 0) 1)] (send m -> p)))
(port a p)
```

gibt `0, 1, 2, 3, 4`. Heißen eine Island und ein `defop` gleich, gilt, was von beiden das Genannte hat; haben es beide, nennt die Stelle mehreres (H15).

### H5 Eine Stelle, die mit einem defop beginnt

> Beginnt eine Stelle mit einem `defop`, gilt der Zuordnungshinweis in jeder seiner Instanzen.

`(Moved [zaehler n] [zaehler stand])` behält die Zelle in `(zaehler 1)` und in `(zaehler 10)`. `(Moved [main a zaehler n] [main a zaehler stand])` meint nur die Instanz an `a`; heißt `n` im `defop` anders, verliert jede andere ihre Zelle, und der Swap ist abgelehnt.

### H6 Die Segmente

> Nach dem ersten Segment nennt eine Stelle für jeden Körper auf dem Weg, von außen nach innen, die äußerste Bindung, in deren Ausdruck das Genannte steht, dann die Zweige zu ihm und zuletzt seinen Namen: den einer Bindung oder den Kopf eines Aufrufs oder einer Form.

In `(let [a (let [k (let [n …] n)] k)] a)` heißt `n` `[main a n]`, wie in [[SWAP-08]]; `[main a k n]` nennt nichts. `[main ton huelle lvl]` geht durch den Aufruf von `huelle` in dessen Körper. `[main a prev]` nennt das `prev` im Ausdruck von `a`. Die Bindung steht vor dem Zweig, auch wo im Text der Zweig außen steht: In `(if c (let [a (let [n …] n)] a) 0)` ist `n` `[main a (then) n]`. Der Kopf ist der im umgeschriebenen Baum ([[REWRITE-02]]): `(every 2 k)` heißt `every-when`.

### H7 Nummern

> `(name n)` zählt unter dem, was an derselben Bindung und in denselben Zweigen steht, in der Reihenfolge des umgeschriebenen Textes die Aufrufe und Formen mit diesem Kopf und, wo keine stehen, die Bindungen mit diesem Namen.

In `(+ (zaehler 1) (zaehler 10))` ist der zweite `[main (zaehler 2)]`. In `(let [a (zaehler 1)] (+ a (zaehler 10)))` ist der zweite `[main (zaehler 1)]`, denn der erste steht an `a` und heißt `[main a zaehler]`. Ein `|>` zählt wie die Aufrufe, für die es steht ([[REWRITE-02]]): In `(|> 0 (f 1) (f 100))`, also `(f (f 0 1) 100)`, ist der mit der 1 `[main (f 2)]`. Auch ein Record, der gebaut wird, zählt so: `(Punkt 2)` ist der zweite `Punkt` und kein Fall, denn eine Zahl steht in keinem Muster ([[MATCH-01]]).

### H8 Bindung vor Aufruf

> Nennt ein Name ohne Nummer eine Bindung und einen Aufruf, meint er die Bindung.

In `(+ (zaehler 1) (let [zaehler (+ (prev zaehler 0) 10)] zaehler))` ist `[main zaehler]` die Bindung und `[main (zaehler 1)]` der Aufruf.

### H9 Zweige

> Einen Zweig nennt eine Stelle bei einem `if` mit `(then)` oder `(else)`, bei einem `match` oder einem `xfade` mit seinem Fall oder, wo ihn keiner allein nennt, mit seinem Muster, in dem jeder Name `_` ist.

`(Moved [main (Sturm)] [main (Orkan)])` trägt hinüber, was im Zweig `Sturm` lief, wenn der Fall jetzt `Orkan` heißt: `1, 2, 12, 22` für einen Zähler darin, der nach dem Swap um 10 zählt. Das ist der Preis aus K2 des Pakets „Swap und Übergänge“ ([[ADR-0108]]), den es ohne Zuordnungshinweis weiter kostet. Wer eine Bedingung umdreht, tauscht mit zweien `(then)` und `(else)`. Ein Zweig mit dem Muster `(Sturm (Stark v))` heißt `(Sturm (Stark _))`, wie in [[SWAP-21]], und der hinter `_` heißt `_`. Zwei gleiche Zweige an einer Bindung, etwa von zwei `if` nebeneinander, unterscheidet keine Nummer; dort nennt die Stelle mehreres, und man nennt, was in den Zweigen steht.

### H10 Ein Element

> `(key k)` nach einem `for-each` nennt das Element mit diesem Schlüssel.

`[main for-each (key 2) n]` nennt die Zelle des einen. Hinter dem Schlüssel steht immer noch etwas: `[main for-each (key 2)]` allein nennt nichts. Haben zwei Elemente denselben Schlüssel, ist es das erste ([[EACH-29]]). `k` ist eine Zahl oder ein Text; für einen Schlüssel, der ein Fall eines Enums ist, gibt es noch keine Schreibweise. Ob es das Element gibt, weiß erst der nächste Tick; fehlt es dort, geht der Zustand wie der eines Elements, das verschwindet ([[SWAP-07]]), und niemand fragt.

### H11 Jedes Element

> Steht nach einem `for-each` kein Schlüssel, gilt der Zuordnungshinweis in jedem Element.

```
(for-each [x [1 2]] (let [n (+ (prev n 0) x)] n))
;; === swap 2
(Moved [main for-each n] [main for-each stand])
(for-each [x [1 2]] (let [stand (+ (prev stand 0) x)] stand))
```

gibt `[1 2], [2 4], [3 6], [4 8]`.

### H12 Ein umbenannter defop

> Nennen beide Stellen nur einen `defop`, ist der eine der andere: Der Swap ordnet ihre Aufrufe zu, als hießen sie gleich.

`(Moved [zaehler] [summe])` für `(+ (zaehler 1) (zaehler 10))`, das jetzt `(+ (summe 1) (summe 10))` heißt: `11, 22, 33, 44`. Ohne ihn ist der Swap abgelehnt.

### H13 Er wirkt einmal

> Ein Zuordnungshinweis wirkt nur in dem Swap, der ihn einführt.

Bleibt er im Text stehen, tut er im nächsten Swap nichts, auch wenn es dort wieder ein `a` gibt:

```
(let [a (+ (prev a 0) 1)] a)
;; === swap 2
(Moved [main a] [main b])
(let [b (+ (prev b 0) 1)] b)
;; === swap 3
(Moved [main a] [main b])
(let [b (+ (prev b 0) 1) a (+ (prev a 0) 100)] (+ a b))
```

gibt `1, 2, 3, 104, 205`: `b` zählt weiter, `a` beginnt neu. In einem Neustart (`;; === restart`) bringt keine Fassung einen Lauf mit, und ein `Moved` tut dort nichts; `check` sieht ihn trotzdem durch und warnt vor einem vertippten.

### H14 Wann er weg kann

> Steht ein `Moved` schon in der Fassung, die läuft, gibt `check` den Hinweis `W-HINWEIS-28`, dass es entfernbar ist.

Im Beispiel zu H13 meldet `check` das `Moved` der dritten Fassung mit `W-HINWEIS-28`. War der Swap abgelehnt, der es brachte, läuft die alte Fassung ohne es; im nächsten Swap wirkt es dann erst, und niemand meldet es. In der ersten Fassung eines Programms sagt es nichts, und niemand meldet es: Der Prüfer sieht einer einzelnen Fassung nicht an, ob ein Swap folgt.

### H15 Ohne Wirkung

> Nennt eine der beiden Stellen im Text ihrer Fassung nichts, mehreres oder etwas, das ein Zuordnungshinweis davor schon nennt, oder passen beide nicht zusammen, hat der Zuordnungshinweis keine Wirkung.

`(Moved [main env] [main pegl])`, vertippt für `pegel`: Der Swap ordnet zu, als stünde er nicht da, und weil `env` jetzt verloren wäre, ist er abgelehnt. Zwei Stellen nennen auch dann dasselbe, wenn eine über den Aufruf geht und die andere im `defop` beginnt, wie `[main a z m]` und `[z m]`. Nicht zusammen passen eine Island und ein `defop`, und eine Zelle in jedem Element und eine, die es einmal gibt.

Eine Grenze hat das: Löst du eine einzelne Instanz auf, `[main a z n]` nach `[main c]`, und nennst im selben Swap `n` im `defop` um, `[z n]` nach `[z m]`, nennen beide die Zelle `n` in dieser Instanz, und der zweite wirkt nicht. Das braucht zwei Swaps. Der Editor schickt nach jeder Geste einen.

### H16 Gleiche Namen in beiden Fassungen (K2, Antwort A)

> Vergleicht der Swap den Text beider Fassungen, sind zwei Namen darin gleich, wenn beide nach einem Zuordnungshinweis dasselbe nennen oder etwas, das genau dessen Wert hat, und verschieden, wenn nur einer es tut.

Das gilt für den Körper eines `every-when` ([[EVERY-20]]), den laufenden Schritt eines Ablaufs ([[STEP-34]]), die fertigen Teile eines `together` ([[STEP-55]]), für Aufrufe und Formen ohne eigenen Namen, die der Swap an ihrem Text erkennt ([[SWAP-05]], [[SWAP-19]]), und wo er für die Kapazität oder das `:init` eines Pools den Text nimmt ([[SWAP-28]], [[SWAP-32]]).

Beim Umbenennen heißen beide verschieden und nennen dasselbe. Beim Gruppieren heißen beide gleich: Der Draht `t` ist jetzt der Aufruf der neuen Definition, der Zuordnungshinweis nennt die Zelle darin, und `t` hat genau ihren Wert.

```
(let [t (+ (prev t 0) 1) h (every-when (= t 1) (* 10 t))] h)
;; === swap 2
(Moved [main t] [main t takt wert])
(defop takt [] -> Int (let [wert (+ (prev wert 0) 1)] wert))
(let [t (takt) h (every-when (= t 1) (* 10 t))] h)
```

gibt `10, 10, 10, 10`. Verschieden sind zwei, die gleich geschrieben sind und nicht mehr dasselbe nennen: Wird aus `a` ein `b` und ist das alte `b` weg, ist `(+ b b)` nicht mehr `(+ a b)`, und der Wert wird neu geholt. Unter Antwort B fällt der Satz weg.

### H17 Zellen mit dem Wert des Genannten

> Von den Zellen, die genau den Wert des Genannten halten, geht keine der alten Fassung verloren, in deren Ausdruck es steht, und keine der neuen beginnt von vorn, in deren Ausdruck es steht.

Beim Gruppieren wird aus einer Zelle oft zwei, beim Auflösen aus zweien wieder eine. `tempo` sieht mit `prev` nach, wie weit `ort` gelaufen ist:

```
(let [ort (+ (prev ort 0) 5)
      tempo (- ort (prev ort 0))]
  [ort tempo])
;; === swap 2
(Moved [main ort] [main ort fahrt ort])
(defop fahrt [(v Int)] -> Int
  (let [ort (+ (prev ort 0) v)] ort))
(let [ort (fahrt 7)
      tempo (- ort (prev ort 0))]
  [ort tempo])
```

gibt `[5 5], [10 5], [17 7], [24 7]`. Der Zuordnungshinweis nennt die Zelle in `fahrt`; der Draht `ort` außen hält denselben Wert und geht mit. Begänne er von vorn, spränge `tempo` in Tick 3 auf 17. Genau den Wert hat, wer ihn nur weiterreicht: ein `let` seinen letzten Ausdruck, ein Aufruf den Körper seines `defop`, ein Name seine Bindung. Ein Eingang eines `defop` zählt nicht, denn jeder Aufruf gibt ihm einen anderen. `(* 2 …)` darum herum ist ein anderer Wert. Ein neuer Draht `neu` mit dem Ausdruck `ort` beginnt von vorn wie jeder neue, denn das Genannte steht nicht in ihm.

### H18 Eine Warnung

> Hat ein Zuordnungshinweis keine Wirkung, warnt `check` mit `W-SWAP-01` und sagt, warum.

Beim Beispiel aus H15 mit dem Grund „[main pegl] nennt in der neuen Fassung nichts“.

## Konflikte und Zweifel ohne Karte

**R1 `Moved` für jede Instanz und jedes Element (H5, H11, H12).** N8 trennt: `:was` an der Definition „für alle ihre Instanzen“, `Moved` für „eine einzelne Stelle“. Nennt der Editor in einem `defop` eine Bindung um, müsste er nach N8 `:was` in den Text schreiben, das er danach wieder herausnimmt, oder je Instanz ein `Moved` schicken; für ein `for-each` je Element eines, mit Schlüsseln, die er nicht kennt. Mit H5, H11 und H12 genügt eines, und der Text bleibt, wie er ist. `:was` an Definitionen nimmt das niemandem; wo es steht, sagt weiter ein späteres Paket ([[ADR-0074]]). **Gegenposition:** nur eine Island am Anfang und immer ein Schlüssel, wie N8. Dann gibt es für ein Umbenennen in einem Operator mit hundert Instanzen hundert Zuordnungshinweise.

**R2 Was eine Stelle nennen kann, und in welcher Folge (H6, H9).** N8 endet mit „Name“ und sagt: „`frame`, `reset-when` und `every-when` sind keine Segmente“. Das bleibt so auf dem Weg: `[main farbe n]` geht durch ein `reset-when` hindurch, ohne es zu nennen. Aber der zweite Draht beginnt an etwas, das keinen Namen hat, und dafür ist sein Kopf das Einzige, was im Text steht; darum darf eine Stelle mit einem Aufruf, einer Form oder einem Zweig enden, auch mit `every-when`. Und N8 zählt „Operator“ vor „Zweig“ auf. H6 liest die Folge je Körper: Steht ein Aufruf in einem Zweig, kommt der Zweig vor ihm, `[main bild (Sturm) glow g]`; ein Zweig im Körper von `glow` kommt nach ihm, `[main bild glow (then) g]`. In einer Folge für das Ganze wären die beiden nicht zu unterscheiden. **Gegenposition:** nur Zellen mit Namen, in der Folge aus N8. Dann verliert ein `prev` ohne Namen oder ein `every-when`, das einen Namen bekommt, seinen Wert.

**R3 Was eine Nummer zählt (H7, H8).** N8 sagt „mit Nummer, wo nötig“ und zeigt `(glow 2)`. Es sagt nicht, ob über das ganze Programm, den Körper oder die Bindung gezählt wird. H7 zählt dort, wo sonst dieselbe Stelle stünde; so ändert ein neuer Aufruf an einer anderen Bindung keine Nummer. Es zählt am umgeschriebenen Text, weil [[REWRITE-02]] Stellen dort bildet; wer ein `|>` als Aufrufe schreibt, ändert dann auch keine. H8 ist die Folge daraus, dass eine Bindung heißen darf wie ein Operator ([[LET-08]]): Der Name ohne Nummer ist das, was N8 „Name“ nennt. **Gegenposition:** in beiden Fällen mehreres, also eine Warnung. Dann könnte niemand die Bindung nennen, denn sie hat keine Nummer.

**R4 Warnung, Hinweis oder Fehler (H15, H18).** E16 sagt für das andere Wort: „Ein `:was`, das auf nichts mehr zeigt, meldet der Compiler als entfernbar“, also mit einem Hinweis. Für `Moved` taugt das nur, wenn es schon gewirkt hat (H14). `:was` steht an einer Definition und bleibt stehen; zeigt es auf nichts mehr, hat es seine Arbeit getan. Ein `Moved` ist für genau diesen Swap geschrieben, und nennt es darin nichts, ist es vertippt. Ein Fehler ist es trotzdem nicht: Das Programm rechnet ohne es richtig, und ginge etwas verloren, wäre der Swap abgelehnt. **Gegenposition:** ein Fehler, damit ein Tippfehler nie untergeht. Er hielte auch einen Swap auf, der nichts verliert.

**R5 Die Version des Formats.** N8 verlangt sie für das Journal („das Format trägt eine Version“). Im Text steht keine; ein `Moved` lebt nur bis zum nächsten Swap.

**R6 Zellen, die denselben Wert halten (H17).** N8 und E16 reden von einer Zelle und ihrem neuen Platz. Beim Gruppieren gibt es danach zwei, wenn draußen noch ein `prev` auf den Draht schaut. **Gegenposition:** Der Editor schickt für jede einen Zuordnungshinweis. Dann nennten zwei dieselbe alte Zelle, was H15 verbietet, und ein LLM, das von Hand gruppiert, müsste die zweite selbst sehen.

## Was an entschiedenem Text und an Urteilen anders wird

- [[EVERY-20]], [[STEP-34]], [[STEP-55]], [[SWAP-05]] und [[SWAP-19]] behalten Wortlaut und Beispiele; H16 sagt dazu, wie der Swap vergleicht (nur unter K2 A).
- Programme mit `Moved`, die am Kasten `hints` anhielten, bekommen Werte. [[ADR-0074]] nennt ein solches Beispiel unter „Beispiele“; es geht in den von H1 auf.
- Ein Programm ohne `Moved` rechnet wie vorher, mit einer Ausnahme, einem Fehler des Modells: Gab ein Swap einer Bindung, deren ganzer Wert vorher ein `prev` ohne Namen oder ein `every-when` war, eine Zahl, brach das Modell mit einem Fehler in Python ab. Jetzt ist es ein Verlust nach [[SWAP-18]].
- Der Bericht des schrittweisen Rechnens ([[INCR-01]]) hält einen Ausdruck mit einem umbenannten Namen für geändert und rechnet ihn einmal neu. Das kostet einen Lauf und ändert keinen Wert.

**Zusagen.** [[ZS-26]] bis [[ZS-28]] halten: Ohne `Moved` ändert sich keine Zuordnung, und ein Zuordnungshinweis ordnet jede Zelle höchstens einer zu, denn was er nennt, nimmt an den übrigen Schritten nicht teil (H2), und zwei für dasselbe gibt es nicht (H15). Wo H17 einen Wert an zwei Zellen gibt, ist es in beiden derselbe, den sie auch ohne Swap im selben Tick bekommen hätten. Die Typen prüft [[SWAP-11]] wie sonst.

**Geprüft.** Drei Vergleiche, alle außerhalb von `check`:

- An jedem Beispielprogramm der Spezifikation, das für sich steht, habe ich jede `let`-Bindung umbenannt und jeden Aufruf und jede Form, die eine Stelle von `main` aus nennen kann, an einen neuen Namen gebunden, je mit dem passenden Zuordnungshinweis, und wieder zurück: rund 25 000 Swaps. Keiner verliert etwas, und kein Wert ändert sich, außer durch `random` (unten) und durch das Benennen in einem `every-when`-Körper (K2). Vier halten am Kasten `shapes` an, weil der Ausdruck, der einen Namen bekam, die Kapazität eines Pools gibt. Zwei halten am Kasten `structure` an, weil es an einem Literal hängt, ob es zur Struktur gehört.
- An den 442 Swaps der Beispiele und an rund 5 100 zufälligen habe ich zusätzlich eine Bindung umbenannt und den passenden Zuordnungshinweis dazugeschrieben, zusammen rund 6 450 Mal. Der Swap gibt dasselbe wie ohne das Umbenennen, bis auf 24 Mal, und jedes davon folgt aus den Sätzen: Elfmal steht nur in der Meldung, mit der das Modell anhält, der neue Name. Achtmal tauscht der Swap zwei `for-each`, und der Zuordnungshinweis nennt den ersten den ersten; er geht vor (H2). Dreimal wird ein zweites `n` eindeutig und bleibt erhalten (H2). Einmal nennt er die Zelle eines Operators, der noch nicht lief, und einmal steht im Beispiel schon ein `Moved`.
- An denselben Beispielprogrammen habe ich jede `let`-Bindung von `main`, deren Typen feststehen, in eine neue Definition gruppiert und wieder aufgelöst, einmal mit demselben Namen darin und einmal mit einem anderen, und dazu, wo der Wert ein `Int` ist, ein `prev` von außen auf den Draht schauen lassen: rund 7 200 Swaps. Kein Wert ändert sich, und nichts geht verloren. In zwei Programmen heißt ein Eingang der Definition wie die Bindung darin; dort nennt die Stelle ohne Nummer beide, und `check` warnt (H15).

## Nicht in diesem Paket

- **`random` nach dem Umbenennen.** Nennst du `start` in `(let [start (random3 1)] …)` um, bekommen alle Punkte neue Plätze, mit und ohne Zuordnungshinweis; einen Verlust meldet der Swap nicht, weil keine Zelle verloren geht. [[RAND-02]] ist entschieden, und es zu ändern hieße, die alte Aufrufstelle als Zustand mitzuführen. Auf der Bühne sieht man es, also gehört eine Karte dazu; ich empfehle sie nach diesem Paket.
- **`Keep`, `:was` und `:keep`** an Definitionen und Bindungen. `Keep` hält am Kasten `hints` an; `:was` und `:keep` sind an einem `defop` heute `E-FORM-03`; an einer Bindung liest sie der Prüfer als deren Ausdruck.
- **Ganze Islands**, ein Zuordnungshinweis zwischen zwei Islands (Szenario „Leinwand in eine eigene Island verlegen“ aus `korpus/swap-durchspiel.md`), für Controls und Cues. Das Modell hält am Kasten `hints` an.
- **Schritte.** Für das Segment „Schritt“ gibt N8 keine Schreibweise an. `[main sequence (schritt 2) n]` und was sonst in einen Ablauf hineinzeigt, hält am Kasten `hints` an. `[main n]` für ein `n` in einem Schritt nennt nichts und warnt (H15). Wer in einem Schritt eine Zelle umbenennt, verliert sie weiter, wie heute.
- **Ein Operator in der Schreibweise mit Modul**, `[f/glow n]`: hält am Kasten `hints` an. Einen Operator aus einem Modul nennt man, wie sein `defop` ihn schreibt; haben zwei Module einen mit diesem Namen, nennt die Stelle mehreres (H15).
- **Ein umbenannter Fall, dessen Enum in einer Zelle liegt** oder den ein `xfade` mit `:time` gerade überblendet, wie in SZ-11: Der Zweig findet mit H9 seinen Partner, aber die Zelle hält einen Wert, dessen Fall es nicht mehr gibt. Das hält weiter am Kasten `shapes` an (E17).
- **Der Plan vor dem Swap** und ein Wert auf der GPU (Kasten `gpu-state`).

## Nachtrag 1, 24.12.2026, 13:40 UTC: was die Durchsicht des Baus ergab

K1 ist beantwortet; Johannes wählte am 24.12.2026 um 13:33:02 UTC „A: Eckige Klammern“. K2 steht noch aus; an der Frage, ihrem Beispiel und den Werten unter beiden Antworten ändert dieser Nachtrag nichts. Eine Durchsicht mit frischem Blick hat an zwei Stellen gefunden, dass die Sätze oben nicht halten, was „Kurz“ 2 verspricht.

**Ein Node, der auf seinen Eingang zurückschaut.** `tempo` liest mit `prev`, wo `ort` im letzten Tick war. Gruppierst du nicht `ort`, wie im Beispiel zu H17, sondern `tempo`, steht dieses `prev` in der neuen Definition und schaut auf deren Eingang. Das ist eine neue Zelle, und kein Satz oben gibt ihr einen Wert: `tempo` spränge in Tick 3 von 5 auf 15. Sieht außen niemand mehr zurück, wäre die alte Zelle von `ort` verloren und der Swap abgelehnt. Dazu kommt ein neunzehnter Satz.

### H19 Eingänge

> Geht nur eine der beiden Stellen durch einen Aufruf, gehört zu jedem Eingang dieses Aufrufs, dessen Argument ein Name ist, die Zelle dieses Namens: Der Eingang der neuen Fassung beginnt mit ihrem Wert, und der Wert eines Eingangs der alten geht an sie über.

```
(let [ort (+ (prev ort 0) 5)
      tempo (- ort (prev ort 0))]
  [ort tempo])
;; === swap 2
(Moved [main tempo] [main tempo g tempo])
(defop g [(ort Int)] -> Int
  (let [tempo (- ort (prev ort 0))] tempo))
(let [ort (+ (prev ort 0) 5)
      tempo (g ort)]
  [ort tempo])
```

gibt `[5 5], [10 5], [15 5], [20 5]`, und ebenso der Weg zurück mit `(Moved [main tempo g tempo] [main tempo])`. Der eine Zuordnungshinweis der Geste genügt. Ist das Argument kein Name, etwa bei `(g (* 2 t))`, beginnt der Eingang von vorn; der Editor gibt dem Draht dann zuerst einen Namen, mit einem Swap davor.

Der Punkt ist ein Zweifel ohne Karte wie R6: kein entschiedener Text sagt etwas dazu, und ohne den Satz verlöre das Gruppieren, was es nach dem Auftrag behält. **Gegenposition:** Der Editor nennt den Eingang selbst, `(Moved [main ort] [main tempo g ort])`. Dann ist `ort` außen nach H2 eine neue Zelle und beginnt von vorn, wo noch jemand auf sie zurückschaut.

**H16, neu gefasst.** Der Satz oben nennt zwei Namen „verschieden, wenn nur einer es tut“. Das trifft auch Namen, die niemand angefasst hat. In

```
(let [t (+ (prev t 0) 1) c t h (every-when (= t 1) (* 10 t))] h)
;; === swap 2
(Moved [main c] [main c g c])
(defop g [(t Int)] -> Int (let [c t] c))
(let [t (+ (prev t 0) 1) c (g t) h (every-when (= t 1) (* 10 t))] h)
```

hat das alte `t` genau den Wert des genannten `c`, das neue nach dem Wortlaut nicht, und `h` würde neu geholt, obwohl nur `c` gruppiert ist. Der Satz heißt jetzt:

> Vergleicht der Swap den Text beider Fassungen, bleibt ein Name, der in beiden steht und den kein Zuordnungshinweis nennt, er selbst; zwei andere sind genau dann gleich, wenn beide nach einem Zuordnungshinweis dasselbe nennen oder etwas, das genau dessen Wert hat.

Das Beispiel gibt damit `10, 10, 10, 10`. Alle Beispiele oben bleiben, wie sie sind, auch die unter K2. Nennen zwei Zuordnungshinweise in einer Fassung denselben Wert, wie bei `k` mit dem Ausdruck `ort`, zählen sie für den Vergleich als einer.

**Berichtigt.** Der dritte Vergleich unter „Geprüft“ hat genau die Programme übergangen, in denen ein `prev` in der neuen Definition auf deren Eingang schaut, ohne es zu sagen; „nichts geht verloren“ galt für sie nicht. Er läuft mit H19 noch einmal, mit ihnen.

## Nachtrag 2, 24.12.2026, 14:45 UTC: die zweite Antwort, und eine Geste je Swap

K2 ist beantwortet; Johannes wählte am 24.12.2026 um 13:34:44 UTC „A: Ja, er bleibt stehen“. Nachtrag 1 stand da schon.

**„Heißt er gleich, bleibt der Wert stehen“ gilt für eine Geste je Swap.** Der Satz steht unter „Was auch unter A neu geholt wird“ und meint einen Körper, der beim Gruppieren in die neue Definition wandert. Nennst du im selben Swap auch den Draht um, den er liest, nennt nach H16 ein Zuordnungshinweis diesen Draht, der Eingang gleichen Namens ist ein anderer, und der Körper holt seinen Wert neu. Zwei Swaps nacheinander, erst gruppieren und dann umbenennen, geben `8, 8, 8, 8`:

```
(let [t (+ (prev t 0) 1)
      a (every-when (= t 1) (+ t 7))]
  a)
;; === swap 2
(Moved [main a] [main a g a])
(defop g [(t Int)] -> Int
  (let [a (every-when (= t 1) (+ t 7))] a))
(let [t (+ (prev t 0) 1) a (g t)] a)
;; === swap 3
(Moved [main t] [main takt])
(defop g [(t Int)] -> Int
  (let [a (every-when (= t 1) (+ t 7))] a))
(let [takt (+ (prev takt 0) 1) a (g takt)] a)
```

Dasselbe in einem Swap gibt `8, 8, 10, 10`:

```
(let [t (+ (prev t 0) 1)
      a (every-when (= t 1) (+ t 7))]
  a)
;; === swap 2
(Moved [main a] [main a g a])
(Moved [main t] [main takt])
(defop g [(t Int)] -> Int
  (let [a (every-when (= t 1) (+ t 7))] a))
(let [takt (+ (prev takt 0) 1) a (g takt)] a)
```

Es geht auch hier nur um einen Wert, den der nächste Lauf ohnehin holt, und nie um einen Zustand. Wer ihn halten will, macht aus den zwei Gesten zwei Swaps. **Gegenposition:** H16 sieht den Eingang als den umbenannten Draht an, weil sein Argument der Draht ist. Dann hinge der Vergleich zweier Texte daran, was außen übergeben wird, und ein Eingang mit zwei Aufrufen wäre im einen Aufruf derselbe Name und im anderen nicht.

**Die drei Vergleiche** laufen mit H19 und dem neuen H16 noch einmal, auf dem Stand mit den Pull Requests, die vor diesem auf `main` kommen. Ihre Zahlen stehen in der Entscheidung.

## Nachtrag 3, 24.12.2026, 15:34 UTC: was H19 beim Auflösen offen lässt

**Mehrere Eingänge, ein Draht.** H19 sagt: „der Wert eines Eingangs der alten geht an sie über“. Löst der Editor eine Definition auf, die in einem `for-each` steht, gehen die Eingänge aller Elemente an denselben Draht über. Haben sie alle im letzten Tick gerechnet, halten sie denselben Wert, seinen. Steht der Aufruf in einem Zweig, der in einem Element nicht läuft, hält dieses noch den Wert von damals:

```
(defop g [(p Int)] -> Int (let [d (- p (prev p 0))] d))
(let [t (+ (prev t 0) 1) a (* 2 t)]
  (for-each [x [1 2]] (if (or (= x 2) (< t 2)) (g a) 0)))
;; === swap 4
(Moved [main for-each (then) g d] [main for-each (then) d])
(let [t (+ (prev t 0) 1) a (* 2 t)]
  (for-each [x [1 2]] (if (or (= x 2) (< t 2)) (let [d (- a (prev a 0))] d) 0)))
```

Beim Swap hält das erste Element die 2 aus Tick 1, das zweite die 8 aus Tick 4. Mit der 8 gibt Tick 5 `[0 2]` wie ohne Swap, mit der 2 gibt er `[0 8]`. Welcher Wert gilt, sagt kein entschiedener Text und kein Satz oben. Das bleibt eine offene Frage, NR-208, mit drei Antworten; empfohlen ist der Wert, der zuletzt gerechnet wurde. Bis dahin hält das Modell in diesem Fall an. Dieselbe Frage stellt sich bei H17, wo zwei Zellen, die genau den Wert des Genannten haben, eine werden.

**Ein `for-each` ohne Element.** Gruppierst du in einem `for-each`, das beim Swap kein Element hat, gibt es den neuen Eingang noch nirgends, und die Zelle des Drahts, auf den vorher das `prev` schaute, ist verloren. Der Swap wird abgelehnt und braucht eine Bestätigung ([[SWAP-14]]); es geht der Wert eines Ticks verloren, den kein Element gelesen hätte. **Gegenposition:** Ohne Element liest den Wert niemand, also ist er kein Verlust. Nach [[SWAP-12]] ist aber jede Zelle auf der CPU, die der Swap nicht wiederfindet, ein Verlust, und eine Ausnahme dafür wäre eine neue Regel.

An den Sätzen H1 bis H19 und an beiden Antworten ändert dieser Nachtrag nichts.
