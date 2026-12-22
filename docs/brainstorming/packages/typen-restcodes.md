# Typen-Restcodes: Fragen zum Entscheiden

Paket Typen-Restcodes, [Issue #315](https://github.com/fugator/fugator/issues/315). Stand vor der ersten Karte: 21.12.2026, geprüft an `main` bei 8445a0d. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Sieben offene Fragen sind vom Bau der Typen ([[ADR-0063]]) übrig. Meist geht es nur darum, welcher Code an einer Stelle gilt, die ohnehin ein Fehler ist. Das Modell hält heute an jeder von ihnen an.
2. Bei sechs empfehle ich, was die Frage selbst empfiehlt, ihre Antwort 1.
3. Bei [[NR-87]] (was hinter `:default` stehen darf) empfehle ich eine neue Antwort: **Ein Vorgabewert ist eine Konstante.** Er liest nichts, auch nicht über einen Aufruf, hat keinen Zustand und sieht keinen Parameter. Die Antwort 1 der Frage verböte sonst auch `:default (Fein)` oder einen Record als Vorgabewert. Dafür wird ein Vorgabewert, der heute liest, ein Fehler.
4. Bei [[NR-95]] kostet die Empfehlung etwas, das du sehen sollst: Ein generischer `defop` mit `<=` oder `>=` braucht `:where [(Ord t) (Eq t)]`, beide.
5. Ein Punkt kommt dazu, P8: zwei Parameter desselben Namens in einer Methode. Dort rät das Modell heute, welcher gilt; unter der Empfehlung ist es `E-NAME-02`.
6. Keine Karte. Bei keinem Programm des Korpus oder eines Szenarios hängt an der Antwort, ob es einen Fehler bekommt oder wie es läuft ([[ADR-0079]] Satz 1). Willst du zu einem Punkt doch eine Karte, bekommt er eine (Satz 5).
7. Beim Prüfen fiel auf: 17-rauch hält heute fälschlich an [[NR-96]] an, weil das Modell in `(Volume t)` die Typvariable `t` nicht findet. Die Frage trifft das Programm gar nicht; der Bau repariert das.

## Die acht auf einen Blick

| | Frage | Empfehlung |
| --- | --- | --- |
| P1 | [[NR-87]] Was ein Vorgabewert sein darf | neue Antwort: umgebungsfrei, sieht keinen Parameter |
| P2 | [[NR-90]] Der Name eines Records ohne Klammern | `E-AUFRUF-02`, wie bei einem Fall |
| P3 | [[NR-92]] Der Code für ein zu großes `Int`-Literal | `E-TYP-09` |
| P4 | [[NR-93]] Eine Funktion als Wert von `main` | `E-FUNKTION-02` |
| P5 | [[NR-94]] Ein Feld zweimal in einem Record | `E-NAME-02` |
| P6 | [[NR-95]] `=` und `<` an einer Typvariable | `E-TYP-13`, mit dem Vorschlag `:where [(Eq t)]` oder `:where [(Ord t)]` |
| P7 | [[NR-96]] Eine Typvariable, die nur `:where` nennt | `E-FORM-03` an der Definition |
| P8 | neu: ein Parameter zweimal in einer Methode | `E-NAME-02` |

## Worum es geht

**Umfang.** Die sieben offenen Fragen [[NR-87]], [[NR-90]] und [[NR-92]] bis [[NR-96]], dazu P8, der beim Prüfen auffiel und über das Issue hinausgeht. Johannes hat es am 21.12.2026 um 19:33 UTC so gewollt: „Ja“ auf den Vorschlag des Koordinators, die Pakete „Typen-Restcodes“ und „Ports und Controls“ über Nacht gesammelt vorzubereiten. [[NR-41]] (mehrere Typparameter eines eigenen Interfaces) gehört nicht hierher: Die Antwort hängt an der Bibliothek.

**Stand.** Was „heute“ heißt, ist das Urteil des Modells auf `main` bei 8445a0d, nachgerechnet mit `python model/spec.py run`. Was unter einer Antwort herauskäme, habe ich von Hand aus ihrem Satz gerechnet; Code dafür gibt es noch nicht.

**So liest du es.** Zu jedem Punkt: die Frage, woher sie kommt, Beispiele mit ihrem Ergebnis unter jeder Antwort, die Empfehlung mit dem Satz, der eine Regel würde, und warum keine Karte. Entschiedenen Text zitiere ich wörtlich mit seiner Stelle. Die Nummern der neuen Regeln vergibt erst der Bau; hier heißen die Sätze S1a, S1b, S2 und so weiter. In den neuen Sätzen heißt ein kleingeschriebener Name an der Stelle eines Typs „Typvariable“, wie in [[TYPE-08]]; [[IFACE-03]] nennt dasselbe „Typparameter“.

**Zusagen.** [[ZS-10]] (Noch einmal gleich) hält: Kein Satz hier hängt an Zeit oder Zufall, und P1 nimmt einem Vorgabewert gerade das Lesen. Von den Gesetzen berührt nur P4 eines: Unter der Empfehlung geben `p` und `(let [w p] w)` beide `E-FUNKTION-02`, wo `p` eine Funktion ist, also hält [[ZS-22]]; [[ZS-20]], [[ZS-21]] und [[ZS-23]] nehmen ein `p`, das eine Funktion liefert, ohnehin aus (Karte F5 bei [[ADR-0063]]). Die Zusagen zum Swap, [[ZS-26]] bis [[ZS-30]], und [[ZS-25]] zu den Nachrichten berührt kein Punkt: Unter P1 hat ein Vorgabewert keine Zelle und sendet nichts, und sonst geht es um Befunde des Prüfers. Keine Empfehlung ändert den Text einer versiegelten Entscheidung. Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Art | Karte | warum |
| --- | --- | --- | --- |
| P1 [[NR-87]] | kleine Frage, mit einer neuen Antwort; verengt [[FN-02]] und Punkt P2 von [[ADR-0063]] (siehe „Wurzeln und Konflikte“) | keine | hinter `:default` an einem `defop` steht im Korpus und in den Szenarien nur ein Literal, einmal: `:gewicht (gewicht Float :default 0.5)` in F42; jede Antwort gibt dort dasselbe (Satz 1 und 4) |
| P2 [[NR-90]] | kleine Frage | keine | kein Programm schreibt den Namen eines Records ohne Klammern an die Stelle eines Werts, nur an die Stelle eines Typs, etwa `(list Stroke)`, wo keine Antwort etwas ändert (Satz 1) |
| P3 [[NR-92]] | kleine Frage | keine | unter jeder Antwort ein Fehler, nur der Code ist anders; kein Programm schreibt ein solches Literal (Satz 1) |
| P4 [[NR-93]] | kleine Frage | keine | in keinem Programm ist der Wert von `main` eine Funktion (Satz 1) |
| P5 [[NR-94]] | kleine Frage, mit Vorbildern | keine | kein Record hat ein Feld zweimal (Satz 1) |
| P6 [[NR-95]] | kleine Frage; Antwort 3 widerspräche [[IFACE-01]] und [[IFACE-08]] | keine | kein `defop` vergleicht Werte einer Typvariable, auch nicht mit `>`, `<=` oder `>=`; `:where` steht nur in 08-smooth und 17-rauch, beide mit `Lerp` (Satz 1 und 4) |
| P7 [[NR-96]] | kleine Frage | keine | 17-rauch hält heute an der Frage an, aber nur, weil das Modell `t` in `(Volume t)` nicht findet; `t` steht dort im Typ eines Parameters, und keine Antwort ändert etwas (Satz 1) |
| P8 neu | kleine Frage, mit Vorbildern | keine | keine Methode hat einen Parameter zweimal (Satz 1) |

Gesucht habe ich in allen Programmen unter `docs/brainstorming/korpus/` (mit `neu/`, `fehler/` und `projekt/`) und `docs/brainstorming/probe/v2/neu/`, wie der Treiber des Korpus sie liest, und in den Fuga-Blöcken der Szenarien `docs/product/SZ-*.md`; jedes Programm lief mit `python model/spec.py run`. An einer der sieben Fragen halten nur `korpus/17-rauch.fuga` (Zeile 25) und `korpus/neu/17-rauch.fuga` (Zeile 26) an, beide an [[NR-96]].

Eine Wurzel hat das Paket nicht: Keine Antwort trägt die Regeln eines anderen Punkts.

## Wurzeln und Konflikte

**P1 verengt, was ein Funktionswert als Vorgabewert darf.** Drei entschiedene Texte berührt die Empfehlung:

- [[FN-02]]: „Ein `fn` definiert keinen Zustand und sendet nicht; er darf im Tick feste Werte lesen und `prev` auf äußere Namen.“ Ein `fn` als Vorgabewert darf unter S1a nichts lesen.
- [[FN-05]] zählt „der bloße Name eines reinen Operators“ zu den Funktionswerten, die „als Vorgabe eines Parameters“ stehen. Ein Operator, der liest, ist rein („Lesen macht einen Operator nicht unrein“, `kern.md` 3 Nr. 1); als Vorgabewert wird sein Name unter S1a `E-FREI-01`. Und ein Funktionsparameter kann unter S1b nicht Vorgabewert eines anderen Parameters sein. [[FN-05]] sagt nur, wo ein Funktionswert stehen darf, nicht, dass jede Art an jedem dieser Orte steht; der Satz bleibt wahr, aber weniger geht.
- Punkt P2 von [[ADR-0063]], den dein Merge entschieden hat: „Das Modell rechnet Vorgabewerte, die ein Literal oder ein Funktionswert sind.“ Unter S1a rechnet es einen Funktionswert, der liest, nicht mehr, sondern meldet ihn.

Ausnahmen von [[FN-02]] gibt es schon: [[PURE-21]] macht Lesen in Delegates von `Test … :expect` zu `E-FREI-01`, und [[PURE-58]] ebenso in Delegates einer Deklaration, die der Host außerhalb eines Ticks auswertet. Das Modell gibt heute für den `fn`, der liest, einen Wert (Beispiel P1-h); unter der Empfehlung wird daraus ein Fehler. Nach [[ADR-0079]] Satz 4 ist das keine Karte, aber du sollst es sehen.

## Die acht Punkte

### P1 [[NR-87]] Was ein Vorgabewert sein darf

> Was hinter `:default` an einem benannten Parameter stehen darf, außer einem Literal und einem Funktionswert, und wo es rechnet, sagt der Text nicht.

**Woher.** [[DEFOP-30]] (K1 Regel 6): „Ein benannter Parameter ist Pflicht, außer er trägt einen Vorgabewert: `:wobble (wobble Float :default 0.0)` (N11).“ [[DEFOP-33]]: „Nennt ein Aufruf einen benannten Parameter nicht, gilt sein Vorgabewert.“ [[FN-05]] erlaubt einen Funktionswert „als Vorgabe eines Parameters“. N11 in `nd-abschluss.md` gibt dem Wort eine Bedeutung für drei Stellen: „`:default`: was gilt, solange nichts angegeben ist. Control ohne Beitrag, `Content` ohne Inhalt, benannter Parameter ohne Argument (K1 Regel 6).“

**Die Antworten der Frage** sind: 1 nur ein Literal oder ein Funktionswert (dort empfohlen); 2 jeder umgebungsfreie Ausdruck, der die Parameter davor sieht und am Aufruf rechnet; 3 jeder Ausdruck, als stünde er am Aufruf. Ich schlage eine vierte vor, zwischen 1 und 2:

> S1a: Ein Vorgabewert ist umgebungsfrei: Gelesenes, Zustand und Wirkung in ihm, in seinen Delegates und in dem, was er aufruft oder als Funktion nennt, sind `E-FREI-01`.

> S1b: Ein Name in einem Vorgabewert, der wie ein Parameter seines Operators heißt, und ein Feldpfad, der auf ihn verweist, sind `E-NAME-01`, außer der Vorgabewert bindet den Namen selbst.

Wo er rechnet, braucht keinen eigenen Satz: [[DEFOP-33]] lässt ihn an jedem Aufruf gelten, der den Parameter nicht nennt, und weil er nichts liest und keinen Parameter sieht, hat er an jedem Aufruf denselben Wert. Umgebungsfrei heißt nach `kern.md` 3 Nr. 1: „sein Ergebnis hängt nur an den Argumenten und am Programm“; ein Vorgabewert hat keine Argumente. Den Befund meldet der Prüfer am Vorgabewert, auch ohne Aufruf. `E-NAME-01` ist der Code für einen Namen, dessen Bindung die Stelle zwar umfasst, dort aber nicht sichtbar ist, wie in [[LET-03]] und [[LET-08]].

**Beispiele.** Unter jedem Programm das Ergebnis: A1 bis A3 für die Antworten der Frage, E für die Empfehlung. Antwort 1 nennt keinen Code für ihren Fehler; dort steht darum nur „Fehler“.

a. Ein Literal, wie in [[DEFOP-33]]:

```
(defop wackeln [(x Float) :wobble (wobble Float :default 0.0)] -> Float (+ x wobble))
(wackeln 1.0)
```

A1, A2, A3, E: `1.0`. Heute: `1.0`.

b. Ein Fall eines Enums:

```
(defenum Stufe (Grob) (Fein))
(defop schritt [(x Float) :stufe (stufe Stufe :default (Fein))] -> Float
  (match stufe ((Grob) x) ((Fein) (* x 0.5))))
(schritt 2.0)
```

A1: Fehler in Zeile 2. A2, A3, E: `1.0`. Heute: hält an [[NR-87]].

c. Ein Record:

```
(defrecord Punkt (x Float) (y Float))
(defop schieb [(d Float) :p (p Punkt :default (Punkt :x 0.0 :y 0.0))] -> Float (+ p.x d))
(schieb 1.0)
```

A1: Fehler in Zeile 2. A2, A3, E: `1.0`. Heute: hält an [[NR-87]].

d. Der Aufruf eines Operators, der nichts liest:

```
(defop halb [(v Float)] -> Float (* v 0.5))
(defop g [(x Float) :k (k Float :default (halb 3.0))] -> Float (+ x k))
(g 1.0)
```

A1: Fehler in Zeile 2. A2, A3, E: `2.5`. Heute: hält an [[NR-87]].

e. Der Name eines Operators, der nichts liest:

```
(defop doppelt [(v Float)] -> Float (* v 2.0))
(defop anwenden [(x Float) :f (f (Fn [Float] Float) :default doppelt)] -> Float (f x))
(anwenden 1.0)
```

A1, A2, A3, E: `2.0`. Heute: hält an [[NR-87]], obwohl [[FN-05]] den Namen erlaubt.

f. Ein Parameter davor:

```
(defop g [(x Float) :k (k Float :default (* 2.0 x))] -> Float k)
(g 1.0)
```

A1: Fehler in Zeile 1. A2, A3: `2.0`. E: `E-NAME-01` in Zeile 1. Heute: hält an [[NR-87]].

g. Ein Feldpfad auf einen Parameter:

```
(defrecord Punkt (x Float) (y Float))
(defop g [(p Punkt) :k (k Float :default p.x)] -> Float k)
(g (Punkt :x 1.0 :y 2.0))
```

A1: Fehler in Zeile 2. A2, A3: `1.0`. E: `E-NAME-01` in Zeile 2. Heute: hält an [[NR-87]].

h. Ein Funktionsparameter als Vorgabewert eines anderen:

```
(defop f [(x Float) (g (Fn [Float] Float)) :h (h (Fn [Float] Float) :default g)] -> Float (h x))
(f 1.0 (fn [v] (* v 2.0)))
```

A1, A2, A3: `2.0`. E: `E-NAME-01` in Zeile 1. Heute: hält an [[NR-87]].

i. Ein `fn`, der seinen Parameter so nennt wie den des Operators:

```
(defop anwenden [(x Float) :f (f (Fn [Float] Float) :default (fn [x] (* x 2.0)))] -> Float (f x))
(anwenden 1.0)
```

A1, A2, A3, E: `2.0`; der `fn` bindet `x` selbst (S1b). Heute: `2.0`.

j. Lesen, direkt:

```
(defop takt [(x Float) :r (r Float :default tick-rate)] -> Float (* x r))
(takt 1.0)
```

A1: Fehler in Zeile 1. A2: `E-FREI-01` in Zeile 1. A3: `60.0`, gelesen am Aufruf in `main`. E: `E-FREI-01` in Zeile 1, auch ohne die Zeile `(takt 1.0)`. Heute: hält an [[NR-87]].

k. Lesen in einem `fn`:

```
(defop anwenden [(x Float) :f (f (Fn [Float] Float) :default (fn [v] (* v tick-rate)))] -> Float (f x))
(anwenden 1.0)
```

A1: `60.0`. A2: `E-FREI-01` in Zeile 1. A3: `60.0`. E: `E-FREI-01` in Zeile 1. Heute: `60.0`.

l. Lesen über einen Aufruf:

```
(defop rate [] -> Float tick-rate)
(defop takt [(x Float) :r (r Float :default (rate))] -> Float (* x r))
(takt 1.0)
```

A1: Fehler in Zeile 2. A2: `E-FREI-01` in Zeile 2. A3: `60.0`. E: `E-FREI-01` in Zeile 2. Heute: hält an [[NR-87]].

m. Lesen über den Namen eines Operators:

```
(defop skal [(v Float)] -> Float (* v tick-rate))
(defop anwenden [(x Float) :f (f (Fn [Float] Float) :default skal)] -> Float (f x))
(anwenden 1.0)
```

A1: `60.0`. A2: `E-FREI-01` in Zeile 2. A3: `60.0`. E: `E-FREI-01` in Zeile 2. Heute: hält an [[NR-87]].

n. Zustand:

```
(defop zaehl [(x Int) :n (n Int :default (let [c (+ (prev c 0) 1)] c))] -> Int (+ x n))
(zaehl 0)
```

A1: Fehler in Zeile 1. A2: `E-FREI-01` in Zeile 1. A3: `1`, `2`, `3`, … E: `E-FREI-01` in Zeile 1. Heute: hält an [[NR-87]].

Was das Modell heute schon rechnet: a, i und k so wie oben. Für b, c, d und g habe ich denselben `defop` ohne `:default` geschrieben und das Argument am Aufruf genannt; das Modell gibt `1.0`, `1.0`, `2.5` und `1.0`. Für e und m gibt `(anwenden 1.0 :f doppelt)` mit der Vorgabe aus i `2.0`, mit `skal` `60.0`; `(* 1.0 tick-rate)` gibt in `main` `60.0`.

**Gegenposition.**

1. Antwort 1 der Frage. Sie ist die engste und lässt sich ohne Bruch erweitern. Aber sie verbietet b, c und d: einen Fall eines Enums, einen Record und den Aufruf eines reinen Operators. Das sind Konstanten wie `0.0`, und genau so etwas steht beim `:default` eines Controls (dort im Korpus Literale, `rgb`, `vec2`, `vec3` und Fälle eines Enums), für das N11 dasselbe Wort gebraucht.
2. Antwort 2 der Frage. Sie erlaubt alles, was die Empfehlung erlaubt, und dazu f, g und h: Der Vorgabewert rechnet mit den Parametern davor. Das ist bequem, macht aber den Wert vom Aufruf abhängig, und die Reihenfolge der Parameter bekommt eine Bedeutung, die sie sonst nicht hat.
3. Lesen erlauben, wie beim Startwert eines `prev` („rein; Lesen ist erlaubt“, `kern.md` 9.1). Dann ergäben j, k, l und m `60.0`, gelesen am Kontext des Aufrufs ([[DEFOP-03]]: „Der Kontext eines Parameters ist die Aufruf-Instanz.“). Dagegen spricht, dass ein Operator dann über seine Signatur liest, wo der Leser es nicht vermutet, und dass der `:default` eines Controls nach der Empfehlung im Paket „Ports und Controls“ (dort F3 zu [[NR-73]]) gerade nicht lesen darf.

**Empfehlung: S1a und S1b.** Ein Vorgabewert ist, was gilt, wenn nichts angegeben ist (N11); das ist eine Konstante. Die Empfehlung erlaubt jede Konstante, auch b bis e, und nichts, was vom Aufruf abhängt. Den Vergleich mit `:else` ziehe ich selbst: `kern.md` 9.1 verlangt umgebungsfrei für „`:else` an einem Feld (`defrecord`, `defenum`) und an `Stored`“, was gilt, wenn nichts vorhanden ist; N11 nennt `:default` und `:else` zwar „drei Wörter für drei Dinge“, aber beide sind ein Ersatz für Fehlendes. Die Empfehlung hält auch das Wort `:default` an beiden Stellen gleich, wenn du F3 bei „Ports und Controls“ so entscheidest wie dort empfohlen: Am Control und am Parameter darf es nicht lesen. Entscheidest du F3 anders, fällt dieser Grund weg; die übrigen bleiben. Wie Antwort 1 lässt sich die Empfehlung später ohne Bruch erweitern: Wer eines Tages die Parameter davor sehen will (Antwort 2), macht aus dem Fehler in f, g und h einen Wert, und kein Programm, das dann gilt, ändert sich. Das leistet S1b: Ohne ihn hieße `x` in f, was `x` außerhalb meint, etwa einen Namen der Bibliothek, und eine spätere Antwort 2 änderte, was ein gültiges Programm rechnet. Was es kostet: k gibt heute `60.0` und wird ein Fehler, m ebenso, wo heute das Modell anhält, und h geht nicht mehr (siehe „Wurzeln und Konflikte“).

**Karte: keine.** Im Korpus und in den Szenarien steht hinter `:default` an einem `defop` nur `0.5` in F42; das Programm bekommt unter jeder Antwort denselben Befund wie heute ([[ADR-0079]] Satz 1).

### P2 [[NR-90]] Der Name eines Records ohne Klammern

> Was der Name eines Records bedeutet, wenn er ohne Klammern dort steht, wo ein Wert steht, sagt der Text nicht.

**Woher.** [[ENUM-02]] sagt es für einen Fall: „Ein Fall ohne Payload steht in Klammern, beim Bauen wie im Muster: `(Clear)`, `((Clear) …)`.“ [[ADR-0063]] gibt dafür `E-AUFRUF-02`. Für einen Record sagt [[REC-01]]: „Ein eigener Record wird nach Feldnamen gebaut, die Paare in beliebiger Reihenfolge; ein unbekanntes Feld und ein Feld zweimal sind Fehler.“ An der Stelle eines Typs steht der Name ohne Klammern, etwa in `(list Dot)` ([[COLL-60]]).

**Beispiele.** A1: ein Fehler wie bei einem Fall. A2: ein Record ohne Felder ist sein eigener Wert, mit Feldern ist es ein Fehler (die Antwort nennt keinen Code). A3: der Name ist eine Funktion, die den Record baut.

| Programm | A1 | A2 | A3 | heute |
| --- | --- | --- | --- | --- |
| `(defrecord Dot (id Int) (x Float))` `(let [d Dot] 1)` | `E-AUFRUF-02` in Zeile 2 | Fehler in Zeile 2 | `1` | hält an [[NR-90]] |
| `(defrecord Leer)` `(let [l Leer] 1)` | `E-AUFRUF-02` in Zeile 2 | `1` | `1` | hält an [[NR-90]] |
| `(defrecord Leer)` `(let [l (Leer)] 1)` | `1` | `1` | `1` | `1` |
| `(defenum Modus (Ruhe) (Wild))` `(let [m Ruhe] 1)` | `E-AUFRUF-02` in Zeile 2 | ebenso | ebenso | `E-AUFRUF-02` in Zeile 2 |
| `(defrecord Dot (id Int) (x Float))` `(count (list Dot))` | `0` | `0` | `0` | `0` |

Unter A3 hätte `Dot` eine Signatur mit benannten Parametern, die ein `fn` nicht hat ([[FN-01]]); was ein solcher Wert ist, sagte dann erst ein neuer Satz.

**Gegenposition.** Statt `E-AUFRUF-02` den Code für einen falschen Bau, `E-TYP-04`: `(defrecord Dot (id Int) (x Float))` mit `(let [d (Dot)] 1)` gibt heute `E-TYP-04` („Dot wird nach Feldnamen gebaut, jedes Feld genau einmal“, [[REC-07]]). Dagegen spricht: Ohne Klammern fehlt nicht ein Feld, sondern der Aufruf selbst, und beim Record ohne Felder gäbe es gar kein Feld, das fehlt.

**Empfehlung: Antwort 1.**

> S2: Steht der Name eines Records ohne Klammern an der Stelle eines Werts, ist das `E-AUFRUF-02`.

Ein Record und ein Fall werden gleich gebaut, in Klammern; wer die Klammern vergisst, bekommt an beiden denselben Code. Ein Record ohne Felder ist mit `(Leer)` zu haben. Die Stelle eines Typs bleibt, wie sie ist.

**Karte: keine.** Kein Programm schreibt den Namen eines Records ohne Klammern an die Stelle eines Werts; an der Stelle eines Typs (`(list Stroke)`, `(pool …)`, `(parse-json s Wetter)`) ändert keine Antwort etwas (Satz 1).

### P3 [[NR-92]] Der Code für ein zu großes `Int`-Literal

> Mit welchem Code der Prüfer ein Zahlliteral vom Typ `Int` außerhalb von −2147483648 bis 2147483647 meldet, sagt der Text nicht.

**Woher.** [[NUM-12]] ([[ADR-0017]]): „Ein Zahlliteral vom Typ `Int` außerhalb von −2147483648 bis 2147483647 ist ein Fehler.“ [[NUM-08]]: „Ein Zahlliteral ohne Punkt ist ein `Float`, wo ein `Float` erwartet wird, und sonst ein `Int`.“ Für einen Wert, der nicht zum Typ an seiner Stelle passt, gibt [[ADR-0063]] `E-TYP-09`, etwa für `2.5`, wo ein `Int` erwartet wird ([[NUM-06]]: „Ein `Float`, wo ein `Int` erwartet wird, ist ein Fehler.“).

**Beispiele.** A1: `E-TYP-09`. A2: ein eigener Code, etwa `E-ZAHL-01`. A3: `E-READ-01`, der Prüfer liest das Literal nicht.

| Programm | A1 | A2 | A3 | heute |
| --- | --- | --- | --- | --- |
| `2147483648` | `E-TYP-09` in Zeile 1 | `E-ZAHL-01` in Zeile 1 | `E-READ-01` | hält an [[NR-92]] |
| `-2147483649` | `E-TYP-09` in Zeile 1 | `E-ZAHL-01` | `E-READ-01` | hält an [[NR-92]] |
| `-2147483648` | `-2147483648` | ebenso | ebenso | `-2147483648` |
| `(if false 2147483648 0)` | `E-TYP-09` in Zeile 1, auch im Zweig, der nie läuft ([[ADR-0019]]) | `E-ZAHL-01` | `E-READ-01` | hält an [[NR-92]] |
| `(- 0 2147483648)` | `E-TYP-09` in Zeile 1, obwohl das Ergebnis passte | `E-ZAHL-01` | `E-READ-01` | hält an [[NR-92]] |
| `(+ 2147483648 0.0)` | `2147483648.0` | `2147483648.0` | `E-READ-01` | `2147483648.0` |

Und mit dem Literal in Zeile 2:

```
(let [a 1
      b 2147483648]
  (+ a b))
```

A1: `E-TYP-09` in Zeile 2, am Literal. Heute: hält an [[NR-92]] (Zeile 2).

**Gegenposition.** A2: Ein eigener Code sagt genauer, was los ist, und der Fehler hängt am Text des Literals. A3 liest das Literal gar nicht und widerspricht damit [[NUM-08]], wie die letzte Zeile der Tabelle zeigt.

**Empfehlung: Antwort 1.**

> S3: Den Fehler aus [[NUM-12]] meldet der Prüfer mit `E-TYP-09` am Literal.

Der Fehler entsteht erst mit dem Typ: Dasselbe Literal ist an einer anderen Stelle ein gültiger `Float`. Dann gilt der Code, den jeder Wert bekommt, der nicht zu seinem Typ passt. Ein eigener Code brächte einen Code mehr für denselben Fall.

**Karte: keine.** Unter jeder Antwort ist es ein Fehler, nur sein Code ist anders, und kein Programm schreibt eine so große ganze Zahl (Satz 1). Das Paket „Ports und Controls“ erwähnt, dass `(every n k)` mit einem solchen `n` den Code bekommt, den diese Frage gibt.

### P4 [[NR-93]] Eine Funktion als Wert von `main`

> Ob der letzte Ausdruck von `main` eine Funktion sein darf und welcher Code dort gilt, wenn nicht, sagt der Text nicht.

**Woher.** [[FN-05]] (`kern.md` 3 Nr. 4): „Ein Funktionswert (ein `fn`, der bloße Name eines reinen Operators, ein Funktionsparameter) steht nur an einem Namen, als Argument, als Vorgabe eines Parameters, als Ergebnis eines Operators oder eines `fn` und in einem Eintrag einer Deklaration.“ Der Wert von `main` ist keiner dieser Orte. [[FN-27]] (Code `E-FUNKTION-02`): „Funktionstypen stehen nur in Signaturen und in Feldern von Deklarationen; keine Typvariable steht für einen; Funktionen lassen sich nicht vergleichen und erfüllen kein Interface.“ So ist eine Funktion in einer Zelle oder als Element einer Liste `E-FUNKTION-02`.

**Beispiele.** A1: `E-FUNKTION-02`. A2: erlaubt, kein Befund; der Wert von `main` ist dann eine Funktion. A3: ein eigener Code.

| Programm | A1 | A2 | A3 | heute |
| --- | --- | --- | --- | --- |
| `(fn [x] (not x))` | `E-FUNKTION-02` in Zeile 1 | kein Befund | ein neuer Code in Zeile 1 | hält an [[NR-93]] |
| `(let [f (fn [x] (not x))]` `  f)` | `E-FUNKTION-02` in Zeile 1 | kein Befund | ein neuer Code | hält an [[NR-93]] |
| `(defop d [(x Int)] -> Int x)` `d` | `E-FUNKTION-02` in Zeile 2 | kein Befund | ein neuer Code | hält an [[NR-93]] |
| `(defop mach [] -> (Fn [Float] Float) (fn [v] v))` `(mach)` | `E-FUNKTION-02` in Zeile 2 | kein Befund | ein neuer Code | hält an [[NR-93]] |
| `(let [f (fn [x] (* x 2.0))]` `  (f 1.0))` | `2.0` | `2.0` | `2.0` | `2.0` |

Der Befund steht in der Zeile, in der der letzte Ausdruck von `main` beginnt; beim `let` ist das Zeile 1, nicht die Zeile von `f`.

**Gegenposition.** A2: Den Wert von `main` sieht nur das Werkzeug ([[90-program]]), und die Sprache muss dort nichts verlangen. Aber ein Programm, dessen Wert eine Funktion ist, zeigt nichts, und die Aufzählung in [[FN-05]] ist abschließend („nur“).

**Empfehlung: Antwort 1.**

> S4: Ist der Wert von `main` eine Funktion, ist das `E-FUNKTION-02` in der Zeile seines letzten Ausdrucks.

[[FN-05]] zählt die Orte abschließend auf, und eine Funktion außerhalb davon ist schon heute `E-FUNKTION-02`, in einer Zelle wie in einer Liste. Unter A2 bräuchte das Werkzeug eine Art, eine Funktion zu zeigen, die es sonst nirgends braucht.

**Karte: keine.** In keinem Programm des Korpus oder eines Szenarios ist der Wert von `main` eine Funktion (Satz 1). Die kleinen Programme von `check` treffen die Frage oft (unter „Was der Bau ändert“); das sind keine Programme der Bühne.

### P5 [[NR-94]] Ein Feld zweimal in einem Record

> Was gilt, wenn ein `defrecord` zwei Felder desselben Namens hat, sagt der Text nicht.

**Woher.** Jede andere Stelle, an der ein Name zweimal gebunden wird, ist `E-NAME-02`: [[LET-02]] („Jeder Name wird in einem `let` genau einmal gebunden.“), [[FN-07]] und [[DEFOP-10]] (zwei Parameter eines `fn` oder `defop`), [[MATCH-10]] („Ein Name zweimal in einem Muster ist `E-NAME-02`.“), [[EACH-40]] (zwei Binder eines `for-each`, gemeldet „am zweiten“) und [[REC-14]]: „…zwei Records, Enums oder Interfaces desselben Namens und zwei Fälle desselben Namens in einem Enum sind `E-NAME-02`.“ Beim Bauen ist ein Feld zweimal schon ein Fehler ([[REC-01]]).

**Beispiele.** A1: `E-NAME-02`. A2: das zweite Feld verdeckt das erste. A3: ein eigener Code.

| Programm | A1 | A2 | A3 | heute |
| --- | --- | --- | --- | --- |
| `(defrecord Dot (x Float) (x Float))` `1` | `E-NAME-02` in Zeile 1 | `1` | ein neuer Code in Zeile 1 | hält an [[NR-94]] |
| `(defrecord Dot (x Float) (x Int))` `(let [d (Dot :x 1)] d.x)` | `E-NAME-02` in Zeile 1 | `1` | ein neuer Code in Zeile 1 | hält an [[NR-94]] |
| `(defrecord Dot (x Float) (y Float))` `1` | `1` | `1` | `1` | `1` |

Und über mehrere Zeilen:

```
(defrecord Dot
  (x Float)
  (x Float))
1
```

A1: `E-NAME-02` in Zeile 3, am zweiten Feld. Heute: hält an [[NR-94]] (das Modell nennt Zeile 1).

**Empfehlung: Antwort 1.**

> S5: Zwei Felder desselben Namens in einem `defrecord` sind `E-NAME-02` am zweiten.

Jede Stelle, an der ein Name zweimal gebunden wird, hält es so; ein Feld ist ein solcher Name. A2 machte aus einem Tippfehler stillschweigend einen anderen Record.

**Karte: keine.** Kein Record des Korpus oder eines Szenarios hat ein Feld zweimal (Satz 1).

### P6 [[NR-95]] `=` und `<` an einer Typvariable

> Welcher Befund gilt, wenn ein `defop` `=` oder `<` auf Werte eines Typparameters anwendet und sein `:where` für diesen Typparameter weder `Eq` noch `Ord` nennt, sagt der Text nicht.

**Woher.** [[IFACE-01]]: „Zahlen, `Bool`, `String`, `Keyword`, `Id` und Enums vergleichen von selbst; ein Record erst nach `(derive Eq …)`.“ [[IFACE-03]]: „Braucht ein Operator ein Interface für einen Typparameter, selbst oder über einen Aufruf, nennt `:where` es; sonst ist es ein Fehler an der Definition, mit dem Vorschlag.“ Der Code dort ist `E-TYP-13` in der Zeile des `defop`. Ob `=` das Interface `Eq` braucht und `<` das Interface `Ord`, sagt kein Satz. Die anderen Vergleiche führt die Bibliothek auf diese zwei zurück ([[ADR-0088]]): [[LIB-11]] „`(> a b)` ist `(< b a)`.“, [[LIB-12]] „`(<= a b)` ist `(or (< a b) (= a b))`.“, [[LIB-13]] „`(>= a b)` ist `(or (< b a) (= a b))`.“

**Beispiele.** A1: `E-TYP-13` an der Definition, mit Vorschlag. A2: `E-TYP-12` am Vergleich. A3: kein Befund; was der Vergleich dort tut, sagt die Bibliothek.

a. `=` ohne `:where`:

```
(defop gleich [(x t) (y t)] -> Bool
  (= x y))
(gleich 1 2)
```

A1: `E-TYP-13` in Zeile 1, Vorschlag „`=` braucht `(Eq t)`; schreibe `:where [(Eq t)]`“. A2: `E-TYP-12` in Zeile 2. A3: kein Befund. Heute: hält an [[NR-95]].

b. `<` ohne `:where`: wie a, mit `(< x y)`. A1: `E-TYP-13` in Zeile 1, Vorschlag `:where [(Ord t)]`. A2: `E-TYP-12` in Zeile 2. A3: kein Befund. Heute: hält an [[NR-95]].

c. `>` ohne `:where`: wie a, mit `(> x y)`. A1: `E-TYP-13` in Zeile 1, Vorschlag `:where [(Ord t)]`, denn `>` ist `<` ([[LIB-11]]). A2: `E-TYP-12` in Zeile 2. A3: kein Befund. Heute: hält an [[NR-95]] (`<`).

d. `<=` ohne `:where`: wie a, mit `(<= x y)`. A1: `E-TYP-13` in Zeile 1, Vorschlag `:where [(Ord t) (Eq t)]`, denn `<=` ist `<` oder `=` ([[LIB-12]]). A2: `E-TYP-12` in Zeile 2. A3: kein Befund. Heute: hält an [[NR-95]], für `<` und für `=`.

e. `<=` mit `Ord`:

```
(defop f [(x t) (y t)] -> Bool :where [(Ord t)]
  (<= x y))
(f 1 2)
```

A1: `E-TYP-13` in Zeile 1, Vorschlag `:where [(Eq t)]`. A2: `E-TYP-12` in Zeile 2. A3: hält am Kasten `library` an. Heute: hält an `library` (das Interface `Ord`) und an [[NR-95]] (`=`).

f. `=` mit `Eq`:

```
(defop gleich [(x t) (y t)] -> Bool :where [(Eq t)]
  (= x y))
(gleich 1 2)
```

A1, A2, A3: hält am Kasten `library` an, denn `Eq` gehört der Bibliothek. Heute: ebenso.

g. Ein Record ohne `(derive Eq …)`:

```
(defrecord D (id Int))
(defop gleich [(x t) (y t)] -> Bool
  (= x y))
(gleich (D :id 1) (D :id 1))
```

A1: `E-TYP-13` in Zeile 2. A2: `E-TYP-12` in Zeile 3. A3: kein Befund, obwohl `(= (D :id 1) (D :id 1))` allein `E-TYP-12` ist. Heute: hält an [[NR-95]].

Ob `Ord` auch `Eq` mitbringt, sagt kein Text; die Empfehlung nimmt es nicht an, darum d und e. Sagte die Bibliothek es später, würde aus dem Fehler in e ein gültiges Programm, ohne Bruch.

**Gegenposition.** A2 meldet am Vergleich, nicht an der Definition, und ohne Vorschlag; für `<` ruhte sie auf keinem Satz, denn [[IFACE-01]] spricht nur von `=`. A3 öffnet eine Hintertür: Ein Record ohne `(derive Eq …)` hat kein `=`, käme über `gleich` aber doch zu einem Vergleich (g), gegen [[IFACE-01]] und [[IFACE-08]].

**Empfehlung: Antwort 1.**

> S6a: Für [[IFACE-03]] braucht `=` an Werten einer Typvariable das Interface `Eq`.

> S6b: Für [[IFACE-03]] braucht `<` an Werten einer Typvariable das Interface `Ord`.

[[IFACE-03]] nennt Ort und Code schon, und `(derive Eq …)` zeigt, dass `=` an einem Record über `Eq` kommt. Was es kostet: Jeder `defop`, der Werte einer Typvariable vergleicht, schreibt das Interface in sein `:where`, und für `<=` und `>=` braucht `:where` beide, `(Ord t)` und `(Eq t)`.

**Karte: keine.** Kein `defop` im Korpus oder in einem Szenario vergleicht Werte einer Typvariable, mit keinem der vier Vergleiche; `:where` steht nur in 08-smooth und 17-rauch, beide mit `(Lerp t)` (Satz 1).

### P7 [[NR-96]] Eine Typvariable, die nur `:where` nennt

> Was gilt, wenn `:where` eine Typvariable nennt, die weder ein Parameter noch das Ergebnis des `defop` hat, sagt der Text nicht.

**Woher.** [[TYPE-08]]: „Ein kleingeschriebener Name an der Stelle eines Typs ist in der Signatur eines `defop` oder Interfaces eine Typvariable, ein großgeschriebener ein Typ.“ [[TYPE-16]]: „Eine Typvariable steht für jeden Typ, auch für eine Liste (W4).“ Steht sie nur im `:where`, legt kein Aufruf fest, wofür sie steht, und der Prüfer hat nichts, an dem er die Instanz suchen könnte. [[TYPE-13]] („Legt nichts fest, welchen Typ ein Wert hat, ist das `E-TYP-01`, …“) spricht vom Typ eines Werts; einen Wert dieses Typs gibt es hier nicht.

**Beispiele.** Alle mit `(definterface Mischen [t] (mische [(a t)] -> t))` in Zeile 1. A1: `E-FORM-03` an der Definition. A2: `E-TYP-01` am Aufruf. A3: kein Befund.

| Programm ab Zeile 2 | A1 | A2 | A3 | heute |
| --- | --- | --- | --- | --- |
| `(defop f [(x Int)] -> Int :where [(Mischen q)] x)` `(f 1)` | `E-FORM-03` in Zeile 2 | `E-TYP-01` in Zeile 3 | `1` | hält an [[NR-96]] |
| `(defop f [(x q)] -> q :where [(Mischen q)] x)` `(f 1)` | `E-TYP-12` in Zeile 3: keine Instanz `(Mischen Int)` | ebenso | ebenso | ebenso |
| `(instance Mischen Int (mische [a] a))` `(defop f [(xs (List q))] -> Int :where [(Mischen q)] (count xs))` `(f (list 1 2))` | `2` | `2` | `2` | `2` |

Über mehrere Zeilen und ohne Aufruf:

```
(definterface Mischen [t] (mische [(a t)] -> t))
(defop f [(x Int)] -> Int
  :where [(Mischen q)]
  x)
1
```

A1: `E-FORM-03` in Zeile 2, in der Zeile des `defop`, wie `E-TYP-13` nach [[IFACE-03]]. A2: `1`, denn ohne Aufruf legt nichts etwas fest. A3: `1`. Heute: hält an [[NR-96]] (das Modell nennt Zeile 3).

Und aus dem Korpus, `17-rauch.fuga` Zeile 24 und 25:

```
(defop advect [(q (Volume t)) (vel (Volume Vec3)) (dt Float)] -> (Volume t)
  :where [(Lerp t)]                                   ; sample filtert trilinear, braucht Lerp
```

Hier steht `t` in `(Volume t)`, im Typ eines Parameters und im Ergebnis; die Frage stellt sich nicht, unter keiner Antwort. Das Modell hält heute trotzdem an [[NR-96]] an: `Volume` gehört der Bibliothek (`library: Typ (Volume t) in Zeile 24`), und solch einen Typ liest das Modell nicht weiter, findet also auch `t` darin nicht. Der Bau sucht die Typvariablen im geschriebenen Typ, auch wo der Typ der Bibliothek gehört, wie heute schon in `(List q)`. Danach bleibt bei 17-rauch, was es unter jeder Antwort hat: `E-TYP-03` in Zeile 54 und Halte am Kasten `library`, etwa an `(Volume Vec3)` und `(Volume Float)`, wie heute.

**Gegenposition.** A2 meldet erst am Aufruf, und ohne Aufruf ist der `defop` kein Fehler; [[TYPE-13]] spricht vom Typ eines Werts. A3 lässt einen Tippfehler wie `(Mischen q)` statt `(Mischen t)` durch.

**Empfehlung: Antwort 1.**

> S7: Nennt `:where` eine Typvariable, die in keinem Typ eines Parameters und nicht im Ergebnis steht, ist das `E-FORM-03` in der Zeile des `defop`.

Der Fehler steht an der Definition, wo er geschrieben ist, und schon ohne Aufruf; `E-FORM-03` ist der Code für ein `:where`, das nicht so geschrieben ist, wie [[IFACE-06]] es zeigt.

**Karte: keine.** Die einzigen Programme, die heute an der Frage anhalten, die zwei Fassungen von 17-rauch, trifft sie gar nicht, und unter jeder Antwort ändert sich an ihnen nichts (Satz 1).

### P8 neu: Ein Parameter zweimal in einer Methode

Keine Frage im Vault; beim Prüfen von P5 aufgefallen, und über die sieben Fragen des Issues hinaus. Das Modell rät heute, statt anzuhalten.

**Woher.** [[FN-07]]: „Zwei Parameter eines `fn` mit demselben Namen meldet der Prüfer mit `E-NAME-02`, wie einen doppelten Namen im `let`.“ [[DEFOP-10]] sagt dasselbe für einen `defop`. Für die Parameter einer Methode, in `definterface` wie in `instance`, sagt es kein Satz. [[IFACE-09]]: „Eine Instanz definiert jede Methode ihres Interfaces genau einmal, mit so vielen Parametern, wie die Methode hat, und ohne Typen; sonst ist es `E-TYP-16`.“

**Beispiele.** E: die Empfehlung. G: die Gegenposition, kein Befund.

| Programm | E | G | heute |
| --- | --- | --- | --- |
| `(definterface Mischen [t] (mische [(a t) (a t)] -> t))` `1` | `E-NAME-02` in Zeile 1 | `1` | `1` |
| `(definterface Mischen [t] (mische [(a t) (b t)] -> t))` `(instance Mischen Int (mische [a a] a))` `(mische 1 2)` | `E-NAME-02` in Zeile 2 | welches `a` gilt, sagt kein Satz | `2`: das Modell nimmt das zweite |
| `(definterface Mischen [t] (mische [(a t) (b t)] -> t))` `(instance Mischen Int (mische [a b] a))` `(mische 1 2)` | `1` | `1` | `1` |

Über mehrere Zeilen:

```
(definterface Mischen [t] (mische [(a t) (b t)] -> t))
(instance Mischen Int
  (mische [a a] a))
(mische 1 2)
```

E: `E-NAME-02` in Zeile 3, am zweiten `a`. Heute: `2`.

**Empfehlung.**

> S8: Zwei Parameter desselben Namens in einer Methode eines Interfaces oder einer Instanz sind `E-NAME-02` am zweiten.

Eine Methode hat Parameter wie ein `defop` oder ein `fn`, und für beide gilt schon `E-NAME-02`; dieselbe Regel für ihre Parameter liegt am nächsten ([[IFACE-10]], „Für den Namen einer Methode gilt, was für den Namen eines `defop` gilt.“, spricht nur vom Namen der Methode). Das ändert zwei Urteile, die das Modell heute gibt: die ersten zwei Zeilen der Tabelle, heute `1` und `2`. Wenn du den Punkt nicht in diesem Paket willst, wird er eine Frage im Vault, und das Modell hält dort an, statt zu raten.

**Karte: keine.** Keine Methode im Korpus oder in einem Szenario hat einen Parameter zweimal (Satz 1).

## Was der Bau ändert

- Neu: die Entscheidung `docs/decisions/ADR-0100.md`, mit den Sätzen S1a bis S8, jeder Punkt einzeln (ADR-0047 Satz 4), gesiegelt zuletzt. Sie beantwortet [[NR-87]], [[NR-90]] und [[NR-92]] bis [[NR-96]]; die sieben Fragen werden `answered`.
- Neue Regeln, je ein Satz: S1a und S1b in [[52-defop]], S2 und S5 in [[56-records]], S3 in [[20-expressions]], S4 in [[50-fn]], S6a, S6b, S7 und S8 in [[59-interfaces]]. Die Nummern vergibt der Bau.
- Code im Modell: die Prüfung des Vorgabewerts (`default` in [[54-types]]) prüft umgebungsfrei und die Namen der Parameter, statt anzuhalten; `bare_name` in [[56-records]] meldet den Record wie den Fall; das Literal, die Felder eines Records, der Wert von `main`, `=` und `<` an Typvariablen, `:where` und die Parameter einer Methode melden ihren Code; die Typvariablen eines `defop` liest der Prüfer aus dem geschriebenen Typ, auch aus einem Typ der Bibliothek wie `(Volume t)`.
- Die Beispiele, die heute mit `open=` oder in einer Python-Sitzung an einer der Fragen anhalten, bekommen ihr Urteil: in den sieben Fragen selbst, in [[NUM-12]] (drei), in [[66-gpu]] (ein `fn` als Wert von `main`) und in der Python-Sitzung von [[LIB-11]] (`>` und `<=` an einer Typvariable).
- Urteile, die das Modell heute gibt und die sich ändern: P1-k (`60.0` wird `E-FREI-01`) und die zwei Methoden aus P8 (`1` und `2` werden `E-NAME-02`). Keines davon steht heute als Beispiel im Vault.
- Die kleinen Programme von `check`: An [[NR-93]] hielten nach dem Beleg von [[ADR-0088]] 1583 von ihnen an; sie bekommen unter S4 `E-FUNKTION-02`.
- Versiegelte Entscheidungen bleiben, wie sie sind.
- `risk` gibt Klasse C: Fragen werden beantwortet, Programme, die an ihnen anhielten, bekommen ein Urteil, und Urteile ändern sich. `mutation.py` und `selftest.py` laufen, weil Code dazukommt.

## Nicht in diesem Paket

| Was | worum es geht | wie weiter |
| --- | --- | --- |
| [[NR-41]] | mehrere Typparameter eines eigenen Interfaces | hängt an der Bibliothek |
| `(instance Mischen Int (mische [_ _] 1))` | `_` als Parameter einer Methode gibt heute `E-TYP-16` („passt nicht zum Interface“), obwohl [[DEFOP-36]] `_` am `defop` erlaubt | ein Fehler des Modells oder eine eigene Frage; ein eigenes Issue |
| zwei Felder desselben Namens im Payload eines Falls, `(defenum Befehl (Setze (x Int) (x Int)))` | das Modell gibt `1`, wo kein Text entscheidet; der Payload ist positionell ([[ENUM-05]]), und ohne Namen ist er auch erlaubt ([[ENUM-01]]) | eine eigene Frage, mit eigenem Issue |
| [[NR-73]] und die übrigen Fragen zu Ports und Controls | ob der `:default` eines Controls lesen darf | das Paket „Ports und Controls“, das daneben vorbereitet wird; P1 empfiehlt für den Parameter dasselbe wie dort F3 für das Control |

## Belege

- `python model/spec.py check --no-drivers` auf `main` bei 8445a0d: `Result: ok`. `python model/spec.py queue`: 50 Punkte, 8 Auslegungen und 42 offene Fragen, darunter die sieben.
- Die Urteile „heute“: mit `python model/spec.py run` auf `main` bei 8445a0d, jedes Programm einzeln. Für P1 b, c, d und g dieselben `defop` ohne `:default`, mit dem Argument am Aufruf: `(schritt 2.0 :stufe (Fein))` gibt `1.0`, `(schieb 1.0 :p (Punkt :x 0.0 :y 0.0))` `1.0`, `(g 1.0 :k (halb 3.0))` `2.5`; `(anwenden 1.0 :f skal)` gibt `60.0`, `(* 1.0 tick-rate)` in `main` `60.0`.
- `17-rauch.fuga` gibt heute `E-TYP-03` in Zeile 54 und hält an `library: Typ (Volume t) in Zeile 24` und an [[NR-96]] an; ohne die Zeile `:where` an `library`, ohne [[NR-96]].
- Gesucht in allen Programmen unter `docs/brainstorming/korpus/` und `docs/brainstorming/probe/v2/neu/` und in den Szenarien `docs/product/SZ-*.md`: hinter `:default` an einem `defop` nur `0.5` (F42); kein Record-Name ohne Klammern an der Stelle eines Werts; keine ganze Zahl über 2147483647; keine Funktion als Wert von `main`; kein Feld und kein Parameter einer Methode zweimal; kein `=`, `<`, `>`, `<=` oder `>=` an Werten einer Typvariable; `:where` nur in 08-smooth und 17-rauch.
- Eine Durchsicht mit frischem Kontext hat das Dokument im Stand d715691 gegen den entschiedenen Text gehalten (13 Einwände, 2 davon Muss); alle sind eingearbeitet, der Pull Request nennt jeden.

## Was danach passiert

Liest du das Dokument und willst zu keinem Punkt eine Karte, baue ich in diesem Pull Request die Entscheidung ADR-0100, die neuen Regeln mit ihren Beispielen und den Code, lasse eine Durchsicht mit frischem Kontext darüber gehen und nenne ihn dir dann für „merge PR“ mit seiner Nummer. Willst du zu einem Punkt eine Karte oder eine andere Antwort, sag welche; das kommt dann als Nachtrag ans Ende. P8 kannst du auch einfach streichen.
