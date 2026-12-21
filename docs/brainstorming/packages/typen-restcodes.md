# Typen-Restcodes: Fragen zum Entscheiden

Paket Typen-Restcodes, [Issue #315](https://github.com/fugator/fugator/issues/315). Stand vor der ersten Karte: 21.12.2026, geprüft an `main` bei 8445a0d. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Sieben offene Fragen sind vom Bau der Typen ([[ADR-0063]]) übrig. Meist geht es nur darum, welcher Code an einer Stelle gilt, die ohnehin ein Fehler ist. Das Modell hält heute an jeder von ihnen an.
2. Bei sechs empfehle ich, was die Frage selbst empfiehlt, ihre Antwort 1.
3. Bei [[NR-87]] (was hinter `:default` stehen darf) empfehle ich eine neue Antwort: **Ein Vorgabewert ist eine Konstante.** Er liest nichts, hat keinen Zustand und sieht keinen Parameter. Die Antwort 1 der Frage verböte sonst auch `:default (Fein)` oder einen Record als Vorgabe.
4. Ein Punkt kommt dazu: zwei Parameter desselben Namens in einer Methode. Dort rät das Modell heute, welcher gilt.
5. Keine Karte. Kein Programm des Korpus oder eines Szenarios bekommt unter den Antworten einen Fehler oder keinen, oder läuft anders ([[ADR-0079]] Satz 1). Willst du zu einem Punkt doch eine Karte, bekommt er eine (Satz 5).
6. Beim Prüfen fiel auf: 17-rauch hält heute fälschlich an [[NR-96]] an, weil das Modell `(Volume t)` nicht liest. Unter jeder Antwort ist das Programm dort kein Fehler; der Bau repariert das.

## Die acht auf einen Blick

| | Frage | Beispiel | Empfehlung |
| --- | --- | --- | --- |
| P1 | [[NR-87]] Was ein Vorgabewert sein darf | `:default (Fein)`, `:default (* 2.0 x)` | neue Antwort: umgebungsfrei, sieht keinen Parameter |
| P2 | [[NR-90]] Der Name eines Records ohne Klammern | `(let [d Dot] 1)` | `E-AUFRUF-02`, wie bei einem Fall |
| P3 | [[NR-92]] Der Code für ein zu großes `Int`-Literal | `2147483648` | `E-TYP-09` |
| P4 | [[NR-93]] Eine Funktion als Wert von `main` | `(fn [x] (not x))` | `E-FUNKTION-02` |
| P5 | [[NR-94]] Ein Feld zweimal in einem Record | `(defrecord Dot (x Float) (x Float))` | `E-NAME-02` |
| P6 | [[NR-95]] `=` und `<` an einem Typparameter | `(defop gleich [(x t) (y t)] -> Bool (= x y))` | `E-TYP-13` mit dem Vorschlag `:where [(Eq t)]` |
| P7 | [[NR-96]] Eine Typvariable, die nur `:where` nennt | `:where [(Mischen q)]`, `q` sonst nirgends | `E-FORM-03` an der Definition |
| P8 | neu: ein Parameter zweimal in einer Methode | `(instance Mischen Int (mische [a a] a))` | `E-NAME-02` |

## Worum es geht

**Umfang.** Die sieben offenen Fragen [[NR-87]], [[NR-90]] und [[NR-92]] bis [[NR-96]], dazu P8, der beim Prüfen auffiel. Johannes hat es am 21.12.2026 um 19:33 UTC so gewollt: „Ja“ auf den Vorschlag des Koordinators, die Pakete „Typen-Restcodes“ und „Ports und Controls“ über Nacht gesammelt vorzubereiten. [[NR-41]] (mehrere Typparameter eines eigenen Interfaces) gehört nicht hierher: Die Antwort hängt an der Bibliothek.

**Stand.** Was „heute“ heißt, ist das Urteil des Modells auf `main` bei 8445a0d, nachgerechnet mit `python model/spec.py run`. Was unter einer Antwort herauskäme, habe ich von Hand aus ihrem Satz gerechnet; Code dafür gibt es noch nicht.

**So liest du es.** Zu jedem Punkt: die Frage, woher sie kommt, eine Tabelle mit Beispielen und ihrem Ergebnis unter jeder Antwort, die Empfehlung mit dem Satz, der eine Regel würde, und warum keine Karte. Entschiedenen Text zitiere ich wörtlich mit seiner Stelle. Die Nummern der neuen Regeln vergibt erst der Bau; hier heißen die Sätze S1a, S1b, S2 und so weiter.

**Zusagen.** [[ZS-10]] (Noch einmal gleich) hält: Kein Satz hier hängt an Zeit oder Zufall, und P1 nimmt einem Vorgabewert gerade das Lesen. Von den Gesetzen berührt nur P4 eines: Unter der Empfehlung geben `p` und `(let [w p] w)` beide `E-FUNKTION-02`, wo `p` eine Funktion ist, also hält [[ZS-22]]; [[ZS-20]], [[ZS-21]] und [[ZS-23]] nehmen ein `p`, das eine Funktion liefert, ohnehin aus (Karte F5 bei [[ADR-0063]]). Die Zusagen zum Swap, [[ZS-25]] bis [[ZS-30]], berührt kein Punkt: Unter P1 hat ein Vorgabewert keine Zelle, und sonst geht es um Befunde des Prüfers. Keine Empfehlung ändert den Text einer versiegelten Entscheidung. Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Art | Karte | warum |
| --- | --- | --- | --- |
| P1 [[NR-87]] | kleine Frage, mit einer neuen Antwort; berührt [[FN-02]] (siehe „Wurzeln und Konflikte“) | keine | hinter `:default` an einem `defop` steht im Korpus und in den Szenarien nur ein Literal, einmal: `:gewicht (gewicht Float :default 0.5)` in F42; jede Antwort gibt dort dasselbe (Satz 1 und 4) |
| P2 [[NR-90]] | kleine Frage | keine | kein Programm schreibt den Namen eines Records ohne Klammern an die Stelle eines Werts, nur an die Stelle eines Typs, etwa `(list Stroke)`, wo keine Antwort etwas ändert (Satz 1) |
| P3 [[NR-92]] | kleine Frage | keine | unter jeder Antwort ein Fehler, nur der Code ist anders; kein Programm schreibt ein solches Literal (Satz 1) |
| P4 [[NR-93]] | kleine Frage | keine | in keinem Programm ist der Wert von `main` eine Funktion (Satz 1) |
| P5 [[NR-94]] | kleine Frage, mit Vorbildern | keine | kein Record hat ein Feld zweimal (Satz 1) |
| P6 [[NR-95]] | kleine Frage; Antwort 3 widerspräche [[IFACE-01]] und [[IFACE-08]] | keine | kein `defop` vergleicht Werte eines Typparameters; `:where` steht nur in 08-smooth und 17-rauch, beide mit `Lerp` (Satz 1 und 4) |
| P7 [[NR-96]] | kleine Frage | keine | 17-rauch hält heute an der Frage an, aber nur, weil das Modell `(Volume t)` nicht liest; `t` steht dort in einem Parameter, und keine Antwort ändert etwas (Satz 1) |
| P8 neu | kleine Frage, mit Vorbildern | keine | keine Methode hat einen Parameter zweimal (Satz 1) |

Gesucht habe ich in `docs/brainstorming/korpus/` mit `neu/` und `fehler/`, in `docs/brainstorming/probe/v2/neu/` und in den Fuga-Blöcken der Szenarien `docs/product/SZ-*.md`, und jedes dieser Programme mit `python model/spec.py run` laufen lassen. An einer der sieben Fragen halten nur `korpus/17-rauch.fuga` (Zeile 25) und `korpus/neu/17-rauch.fuga` (Zeile 26) an, beide an [[NR-96]].

Eine Wurzel hat das Paket nicht: Keine Antwort trägt die Regeln eines anderen Punkts.

## Wurzeln und Konflikte

**P1 und [[FN-02]].** [[FN-02]] ist entschieden: „Ein `fn` definiert keinen Zustand und sendet nicht; er darf im Tick feste Werte lesen und `prev` auf äußere Namen.“ Ein `fn` als Vorgabewert darf unter der Empfehlung nichts lesen. Das ist eine Ausnahme von [[FN-02]] an einer Stelle mehr, wie es sie schon gibt: [[PURE-21]] macht Lesen in Delegates von `Test … :expect` zu `E-FREI-01`, und [[PURE-58]] ebenso in Delegates einer Deklaration, die der Host außerhalb eines Ticks auswertet. Das Modell gibt heute für einen solchen `fn` einen Wert (Beispiel P1-h unten); unter der Empfehlung wird daraus ein Fehler. Nach [[ADR-0079]] Satz 4 ist das keine Karte, aber du sollst es sehen.

**P6, Antwort 3, und P4, Antwort 2.** Antwort 3 zu [[NR-95]] ließe einen Record ohne `(derive Eq …)` über einen `defop` doch vergleichen, gegen [[IFACE-01]]. Antwort 2 zu [[NR-93]] ist kein Widerspruch, erlaubt aber an `main` eine Funktion, die [[FN-05]] dort nicht nennt. Beides sind keine Konflikte der Empfehlung: Sie folgt dem entschiedenen Text.

## Die acht Punkte

### P1 [[NR-87]] Was ein Vorgabewert sein darf

> Was hinter `:default` an einem benannten Parameter stehen darf, außer einem Literal und einem Funktionswert, und wo es rechnet, sagt der Text nicht.

**Woher.** [[DEFOP-30]] (K1 Regel 6): „Ein benannter Parameter ist Pflicht, außer er trägt einen Vorgabewert: `:wobble (wobble Float :default 0.0)` (N11).“ [[DEFOP-33]]: „Nennt ein Aufruf einen benannten Parameter nicht, gilt sein Vorgabewert.“ [[FN-05]] erlaubt einen Funktionswert „als Vorgabe eines Parameters“. N11 in `nd-abschluss.md` gibt dem Wort eine Bedeutung für drei Stellen: „`:default`: was gilt, solange nichts angegeben ist. Control ohne Beitrag, `Content` ohne Inhalt, benannter Parameter ohne Argument (K1 Regel 6).“ Und `kern.md` 9.1 verlangt umgebungsfrei, wo etwas gilt, wenn nichts da ist: „`:else` an einem Feld (`defrecord`, `defenum`) und an `Stored`“.

**Die Antworten der Frage** sind: 1 nur ein Literal oder ein Funktionswert (dort empfohlen); 2 jeder umgebungsfreie Ausdruck, der die Parameter davor sieht und am Aufruf rechnet; 3 jeder Ausdruck, als stünde er am Aufruf. Ich schlage eine vierte vor, zwischen 1 und 2:

> S1a: Ein Vorgabewert ist umgebungsfrei: Gelesenes, Zustand und Wirkung in ihm und in seinen Delegates sind `E-FREI-01`.

> S1b: Ein Name in einem Vorgabewert, der wie ein Parameter seines Operators heißt, ist `E-NAME-01`, außer der Vorgabewert bindet ihn selbst.

Wo er rechnet, braucht keinen eigenen Satz: [[DEFOP-33]] lässt ihn an jedem Aufruf gelten, der den Parameter nicht nennt, und weil er nichts liest und keinen Parameter sieht, hat er an jedem Aufruf denselben Wert. Umgebungsfrei heißt nach `kern.md` 3 Nr. 1: „sein Ergebnis hängt nur an den Argumenten und am Programm“; ein Vorgabewert hat keine Argumente. Den Befund meldet der Prüfer am Vorgabewert, auch ohne Aufruf.

**Beispiele.** Alle mit einem `defop` in Zeile 1 und, wo nicht anders gesagt, dem Aufruf in der letzten Zeile.

| | Programm | Antwort 1 | Antwort 2 | Antwort 3 | Empfehlung S1a, S1b | heute |
| --- | --- | --- | --- | --- | --- | --- |
| a | `(defop wackeln [(x Float) :wobble (wobble Float :default 0.0)] -> Float (+ x wobble))` `(wackeln 1.0)` | `1.0` | `1.0` | `1.0` | `1.0` | `1.0` |
| b | `(defenum Stufe (Grob) (Fein))` `(defop schritt [(x Float) :stufe (stufe Stufe :default (Fein))] -> Float (match stufe ((Grob) x) ((Fein) (* x 0.5))))` `(schritt 2.0)` | ein Fehler in Zeile 2 | `1.0` | `1.0` | `1.0` | hält an [[NR-87]] |
| c | `(defrecord Punkt (x Float) (y Float))` `(defop schieb [(d Float) :p (p Punkt :default (Punkt :x 0.0 :y 0.0))] -> Float (+ p.x d))` `(schieb 1.0)` | ein Fehler in Zeile 2 | `1.0` | `1.0` | `1.0` | hält an [[NR-87]] |
| d | `(defop halb [(v Float)] -> Float (* v 0.5))` `(defop g [(x Float) :k (k Float :default (halb 3.0))] -> Float (+ x k))` `(g 1.0)` | ein Fehler in Zeile 2 | `2.5` | `2.5` | `2.5` | hält an [[NR-87]] |
| e | `(defop doppelt [(v Float)] -> Float (* v 2.0))` `(defop anwenden [(x Float) :f (f (Fn [Float] Float) :default doppelt)] -> Float (f x))` `(anwenden 1.0)` | `2.0` | `2.0` | `2.0` | `2.0` | hält an [[NR-87]], obwohl [[FN-05]] den Namen erlaubt |
| f | `(defop g [(x Float) :k (k Float :default (* 2.0 x))] -> Float k)` `(g 1.0)` | ein Fehler in Zeile 1 | `2.0` | `2.0` | `E-NAME-01` in Zeile 1 | hält an [[NR-87]] |
| g | `(defop takt [(x Float) :r (r Float :default tick-rate)] -> Float (* x r))` `(takt 1.0)` | ein Fehler in Zeile 1 | `E-FREI-01` in Zeile 1 | `60.0` | `E-FREI-01` in Zeile 1 | hält an [[NR-87]] |
| h | `(defop anwenden [(x Float) :f (f (Fn [Float] Float) :default (fn [v] (* v tick-rate)))] -> Float (f x))` `(anwenden 1.0)` | `60.0` | `E-FREI-01` in Zeile 1 | `60.0` | `E-FREI-01` in Zeile 1 | `60.0` |
| i | `(defop zaehl [(x Int) :n (n Int :default (let [c (+ (prev c 0) 1)] c))] -> Int (+ x n))` `(zaehl 0)` | ein Fehler in Zeile 1 | `E-FREI-01` in Zeile 1 | `1`, `2`, `3`, … | `E-FREI-01` in Zeile 1 | hält an [[NR-87]] |
| j | `(defop anwenden [(x Float) :f (f (Fn [Float] Float) :default (fn [x] (* x 2.0)))] -> Float (f x))` `(anwenden 1.0)` | `2.0` | `2.0` | `2.0` | `2.0`: der `fn` bindet `x` selbst (S1b) | `2.0` |

Antwort 1 nennt keinen Code für ihren Fehler; die Tabelle sagt deshalb nur „ein Fehler“. Unter Antwort 3 liest `tick-rate` am Aufruf in `main`, wo es 60.0 ist. Die Werte von a, h und j rechnet das Modell schon heute so; für b, c und d habe ich denselben `defop` ohne Vorgabe geschrieben und das Argument am Aufruf genannt, und das Modell gibt `1.0`, `1.0` und `2.5`; für e gibt `(anwenden 1.0 :f doppelt)` mit der Vorgabe aus j `2.0`.

**Gegenposition.**

1. Antwort 1 der Frage. Sie ist die engste und lässt sich ohne Bruch erweitern. Aber sie verbietet b, c und d: einen Fall eines Enums, einen Record und den Aufruf eines reinen Operators. Das sind Konstanten wie `0.0`, und genau so etwas steht beim `:default` eines Controls (dort im Korpus Literale, `rgb`, `vec2`, `vec3` und Fälle eines Enums), für das N11 dasselbe Wort gebraucht.
2. Antwort 2 der Frage. Sie erlaubt alles, was die Empfehlung erlaubt, und dazu f: Der Vorgabewert rechnet mit den Parametern davor. Das ist bequem, macht aber den Wert vom Aufruf abhängig, und die Reihenfolge der Parameter bekommt eine Bedeutung, die sie sonst nicht hat.
3. Lesen erlauben, wie beim Startwert eines `prev` („rein; Lesen ist erlaubt“, `kern.md` 9.1). Dann ergäbe g `60.0`, gelesen am Kontext des Aufrufs ([[DEFOP-03]]: „Der Kontext eines Parameters ist die Aufruf-Instanz.“). Dagegen spricht, dass ein Operator dann über seine Signatur liest, wo der Leser es nicht vermutet, und dass der `:default` eines Controls nach der Empfehlung im Paket „Ports und Controls“ (dort F3 zu [[NR-73]]) gerade nicht lesen darf.

**Empfehlung: S1a und S1b.** Ein Vorgabewert ist, was gilt, wenn nichts angegeben ist (N11); das ist eine Konstante. Die Empfehlung erlaubt jede Konstante, auch b bis e, und nichts, was vom Aufruf abhängt. Sie hält das Wort `:default` an beiden Stellen gleich: am Control (Ports und Controls, F3) und am Parameter darf es nicht lesen. Wie Antwort 1 lässt sie sich später ohne Bruch erweitern: Wer eines Tages die Parameter davor sehen will (Antwort 2), macht aus dem Fehler in f einen Wert, und kein Programm, das heute gilt, ändert sich. Das leistet S1b: Ohne ihn hieße `x` in f, was `x` außerhalb meint, etwa einen Namen der Bibliothek, und eine spätere Antwort 2 änderte dann, was ein gültiges Programm rechnet. Was es kostet: h gibt heute `60.0` und wird ein Fehler (siehe „Wurzeln und Konflikte“).

**Karte: keine.** Im Korpus und in den Szenarien steht hinter `:default` an einem `defop` nur `0.5` in F42; das Programm bekommt unter jeder Antwort denselben Befund wie heute ([[ADR-0079]] Satz 1).

### P2 [[NR-90]] Der Name eines Records ohne Klammern

> Was der Name eines Records bedeutet, wenn er ohne Klammern dort steht, wo ein Wert steht, sagt der Text nicht.

**Woher.** [[ENUM-02]] sagt es für einen Fall: „Ein Fall ohne Payload steht in Klammern, beim Bauen wie im Muster: `(Clear)`, `((Clear) …)`.“ [[ADR-0063]] gibt dafür `E-AUFRUF-02`. Für einen Record sagt [[REC-01]]: „Ein eigener Record wird nach Feldnamen gebaut, die Paare in beliebiger Reihenfolge; ein unbekanntes Feld und ein Feld zweimal sind Fehler.“ An der Stelle eines Typs steht der Name ohne Klammern, etwa in `(list Dot)` ([[COLL-60]]).

**Beispiele.**

| Programm | Antwort 1 | Antwort 2: ein Record ohne Felder ist sein Wert | Antwort 3: der Name baut den Record | heute |
| --- | --- | --- | --- | --- |
| `(defrecord Dot (id Int) (x Float))` `(let [d Dot] 1)` | `E-AUFRUF-02` in Zeile 2 | ein Fehler in Zeile 2 (die Antwort nennt keinen Code) | `1` | hält an [[NR-90]] |
| `(defrecord Leer)` `(let [l Leer] 1)` | `E-AUFRUF-02` in Zeile 2 | `1` | `1` | hält an [[NR-90]] |
| `(defrecord Leer)` `(let [l (Leer)] 1)` | `1` | `1` | `1` | `1` |
| `(defenum Modus (Ruhe) (Wild))` `(let [m Ruhe] 1)` | `E-AUFRUF-02` in Zeile 2 | ebenso | ebenso | `E-AUFRUF-02` in Zeile 2 |
| `(defrecord Dot (id Int) (x Float))` `(count (list Dot))` | `0` | `0` | `0` | `0` |

Unter Antwort 3 hätte `Dot` eine Signatur mit benannten Parametern, die ein `fn` nicht hat ([[FN-01]]); was ein solcher Wert ist, sagte dann erst ein neuer Satz.

**Empfehlung: Antwort 1.**

> S2: Steht der Name eines Records ohne Klammern an der Stelle eines Werts, ist das `E-AUFRUF-02`.

Ein Record und ein Fall werden gleich gebaut, in Klammern; derselbe Fehler bekommt denselben Code. Ein Record ohne Felder ist mit `(Leer)` zu haben. Die Stelle eines Typs bleibt, wie sie ist.

**Karte: keine.** Kein Programm schreibt den Namen eines Records ohne Klammern an die Stelle eines Werts; an der Stelle eines Typs (`(list Stroke)`, `(pool …)`, `(parse-json s Wetter)`) ändert keine Antwort etwas (Satz 1).

### P3 [[NR-92]] Der Code für ein zu großes `Int`-Literal

> Mit welchem Code der Prüfer ein Zahlliteral vom Typ `Int` außerhalb von −2147483648 bis 2147483647 meldet, sagt der Text nicht.

**Woher.** [[NUM-12]] ([[ADR-0017]]): „Ein Zahlliteral vom Typ `Int` außerhalb von −2147483648 bis 2147483647 ist ein Fehler.“ [[NUM-08]]: „Ein Zahlliteral ohne Punkt ist ein `Float`, wo ein `Float` erwartet wird, und sonst ein `Int`.“ Für einen Wert, der nicht zum Typ an seiner Stelle passt, gibt [[ADR-0063]] `E-TYP-09`, etwa für `2.5`, wo ein `Int` erwartet wird ([[NUM-06]]: „Ein `Float`, wo ein `Int` erwartet wird, ist ein Fehler.“).

**Beispiele.**

| Programm | Antwort 1: `E-TYP-09` | Antwort 2: ein eigener Code | Antwort 3: `E-READ-01` | heute |
| --- | --- | --- | --- | --- |
| `2147483648` | `E-TYP-09` in Zeile 1 | etwa `E-ZAHL-01` in Zeile 1 | `E-READ-01` | hält an [[NR-92]] |
| `-2147483649` | `E-TYP-09` in Zeile 1 | etwa `E-ZAHL-01` | `E-READ-01` | hält an [[NR-92]] |
| `-2147483648` | `-2147483648` | ebenso | ebenso | `-2147483648` |
| `(if false 2147483648 0)` | `E-TYP-09` in Zeile 1, auch im Zweig, der nie läuft ([[ADR-0019]]) | etwa `E-ZAHL-01` | `E-READ-01` | hält an [[NR-92]] |
| `(- 0 2147483648)` | `E-TYP-09` in Zeile 1, obwohl das Ergebnis passte | etwa `E-ZAHL-01` | `E-READ-01` | hält an [[NR-92]] |
| `(+ 2147483648 0.0)` | `2147483648.0` | `2147483648.0` | `E-READ-01` | `2147483648.0` |

**Gegenposition.** Antwort 2: Ein eigener Code sagt genauer, was los ist, und der Fehler hängt am Text des Literals. Antwort 3 liest das Literal gar nicht und widerspricht damit [[NUM-08]], wie die letzte Zeile zeigt.

**Empfehlung: Antwort 1.**

> S3: Den Fehler aus [[NUM-12]] meldet der Prüfer mit `E-TYP-09` am Literal.

Der Fehler entsteht erst mit dem Typ: Dasselbe Literal ist an einer anderen Stelle ein gültiger `Float`. Dann gilt der Code, den jeder Wert bekommt, der nicht zu seinem Typ passt. Ein eigener Code brächte einen Code mehr für denselben Fall.

**Karte: keine.** Unter jeder Antwort ist es ein Fehler, nur sein Code ist anders, und kein Programm schreibt eine so große ganze Zahl (Satz 1). Das Paket „Ports und Controls“ erwähnt, dass `(every n k)` mit einem solchen `n` den Code bekommt, den diese Frage gibt.

### P4 [[NR-93]] Eine Funktion als Wert von `main`

> Ob der letzte Ausdruck von `main` eine Funktion sein darf und welcher Code dort gilt, wenn nicht, sagt der Text nicht.

**Woher.** [[FN-05]] (`kern.md` 3 Nr. 4): „Ein Funktionswert (ein `fn`, der bloße Name eines reinen Operators, ein Funktionsparameter) steht nur an einem Namen, als Argument, als Vorgabe eines Parameters, als Ergebnis eines Operators oder eines `fn` und in einem Eintrag einer Deklaration.“ Der Wert von `main` ist keiner dieser Orte. [[FN-27]] (Code `E-FUNKTION-02`): „Funktionstypen stehen nur in Signaturen und in Feldern von Deklarationen; keine Typvariable steht für einen; Funktionen lassen sich nicht vergleichen und erfüllen kein Interface.“ So ist eine Funktion in einer Zelle oder als Element einer Liste `E-FUNKTION-02`.

**Beispiele.**

| Programm | Antwort 1: `E-FUNKTION-02` | Antwort 2: erlaubt | Antwort 3: ein eigener Code | heute |
| --- | --- | --- | --- | --- |
| `(fn [x] (not x))` | `E-FUNKTION-02` in Zeile 1 | kein Befund; der Wert ist eine Funktion | ein neuer Code in Zeile 1 | hält an [[NR-93]] |
| `(let [f (fn [x] (not x))]` `  f)` | `E-FUNKTION-02` in Zeile 1 | ebenso | ebenso | hält an [[NR-93]] |
| `(defop d [(x Int)] -> Int x)` `d` | `E-FUNKTION-02` in Zeile 2 | ebenso | ebenso | hält an [[NR-93]] |
| `(defop mach [] -> (Fn [Float] Float) (fn [v] v))` `(mach)` | `E-FUNKTION-02` in Zeile 2 | ebenso | ebenso | hält an [[NR-93]] |
| `(let [f (fn [x] (* x 2.0))]` `  (f 1.0))` | `2.0` | `2.0` | `2.0` | `2.0` |

Der Befund steht in der Zeile, in der der letzte Ausdruck von `main` beginnt; beim `let` ist das Zeile 1, nicht die Zeile von `f`.

**Gegenposition.** Antwort 2: Den Wert von `main` sieht nur das Werkzeug ([[TICK-06]]), und die Sprache muss dort nichts verlangen. Aber ein Programm, dessen Wert eine Funktion ist, zeigt nichts, und die Aufzählung in [[FN-05]] ist abschließend („nur“).

**Empfehlung: Antwort 1.**

> S4: Ist der Wert von `main` eine Funktion, ist das `E-FUNKTION-02` in der Zeile seines letzten Ausdrucks.

[[FN-05]] zählt die Orte abschließend auf, und eine Funktion außerhalb davon ist schon heute `E-FUNKTION-02`, in einer Zelle wie in einer Liste. Unter Antwort 2 bräuchte das Werkzeug eine Art, eine Funktion zu zeigen, die es sonst nirgends braucht.

**Karte: keine.** In keinem Programm des Korpus oder eines Szenarios ist der Wert von `main` eine Funktion (Satz 1). Die kleinen Programme von `check` treffen die Frage oft (unter „Was der Bau ändert“); das sind keine Programme der Bühne.

### P5 [[NR-94]] Ein Feld zweimal in einem Record

> Was gilt, wenn ein `defrecord` zwei Felder desselben Namens hat, sagt der Text nicht.

**Woher.** Jede andere Stelle, an der ein Name zweimal gebunden wird, ist `E-NAME-02`: [[LET-02]] („Jeder Name wird in einem `let` genau einmal gebunden.“), [[FN-07]] und [[DEFOP-10]] (zwei Parameter eines `fn` oder `defop`), [[MATCH-10]] („Ein Name zweimal in einem Muster ist `E-NAME-02`.“), [[EACH-40]] (zwei Binder eines `for-each`) und [[REC-14]]: „…zwei Records, Enums oder Interfaces desselben Namens und zwei Fälle desselben Namens in einem Enum sind `E-NAME-02`.“ Beim Bauen ist ein Feld zweimal schon ein Fehler ([[REC-01]]).

**Beispiele.**

| Programm | Antwort 1: `E-NAME-02` | Antwort 2: das zweite verdeckt das erste | Antwort 3: ein eigener Code | heute |
| --- | --- | --- | --- | --- |
| `(defrecord Dot (x Float) (x Float))` `1` | `E-NAME-02` in Zeile 1 | `1` | ein neuer Code in Zeile 1 | hält an [[NR-94]] |
| `(defrecord Dot (x Float) (x Int))` `(let [d (Dot :x 1)] d.x)` | `E-NAME-02` in Zeile 1 | `1` | ein neuer Code in Zeile 1 | hält an [[NR-94]] |
| `(defrecord Dot (x Float) (y Float))` `1` | `1` | `1` | `1` | `1` |

**Empfehlung: Antwort 1.**

> S5: Zwei Felder desselben Namens in einem `defrecord` sind `E-NAME-02` am zweiten.

Jede Stelle, an der ein Name zweimal gebunden wird, hält es so; ein Feld ist ein solcher Name. Antwort 2 machte aus einem Tippfehler stillschweigend einen anderen Record.

**Karte: keine.** Kein Record des Korpus oder eines Szenarios hat ein Feld zweimal (Satz 1).

### P6 [[NR-95]] `=` und `<` an einem Typparameter

> Welcher Befund gilt, wenn ein `defop` `=` oder `<` auf Werte eines Typparameters anwendet und sein `:where` für diesen Typparameter weder `Eq` noch `Ord` nennt, sagt der Text nicht.

**Woher.** [[IFACE-01]]: „Zahlen, `Bool`, `String`, `Keyword`, `Id` und Enums vergleichen von selbst; ein Record erst nach `(derive Eq …)`.“ [[IFACE-03]]: „Braucht ein Operator ein Interface für einen Typparameter, selbst oder über einen Aufruf, nennt `:where` es; sonst ist es ein Fehler an der Definition, mit dem Vorschlag.“ Der Code dort ist `E-TYP-13` in der Zeile des `defop`. Ob `=` das Interface `Eq` braucht und `<` das Interface `Ord`, sagt kein Satz.

**Beispiele.**

| Programm | Antwort 1: `E-TYP-13` an der Definition | Antwort 2: `E-TYP-12` am Vergleich | Antwort 3: kein Befund | heute |
| --- | --- | --- | --- | --- |
| `(defop gleich [(x t) (y t)] -> Bool` `  (= x y))` `(gleich 1 2)` | `E-TYP-13` in Zeile 1, Vorschlag „`=` braucht `(Eq t)`; schreibe `:where [(Eq t)]`“ | `E-TYP-12` in Zeile 2 | kein Befund; was `=` dort tut, sagt die Bibliothek | hält an [[NR-95]] |
| `(defop kleiner [(x t) (y t)] -> Bool` `  (< x y))` `(kleiner 1 2)` | `E-TYP-13` in Zeile 1, Vorschlag `:where [(Ord t)]` | `E-TYP-12` in Zeile 2 | kein Befund; was `<` dort tut, sagt die Bibliothek | hält an [[NR-95]] |
| `(defrecord D (id Int))` `(defop gleich [(x t) (y t)] -> Bool` `  (= x y))` `(gleich (D :id 1) (D :id 1))` | `E-TYP-13` in Zeile 2 | `E-TYP-12` in Zeile 3 | kein Befund, obwohl `(= (D :id 1) (D :id 1))` allein `E-TYP-12` ist | hält an [[NR-95]] |
| `(defop gleich [(x t) (y t)] -> Bool :where [(Eq t)]` `  (= x y))` `(gleich 1 2)` | hält am Kasten `library` an | ebenso | ebenso | ebenso |
| `(defop f [(x t) (y t)] -> Bool :where [(Ord t)]` `  (= x y))` `(f 1 2)` | `E-TYP-13` in Zeile 1, Vorschlag `:where [(Eq t)]` | `E-TYP-12` in Zeile 2 | hält am Kasten `library` an | hält an [[NR-95]] |

Ob `Ord` auch `Eq` mitbringt, sagt kein Text; die Empfehlung nimmt es nicht an, darum die letzte Zeile. Käme es später dazu, würde aus dem Fehler dort ein gültiges Programm, ohne Bruch.

**Gegenposition.** Antwort 2 meldet am Vergleich, nicht an der Definition, und ohne Vorschlag; für `<` ruhte sie auf keinem Satz, denn [[IFACE-01]] spricht nur von `=`. Antwort 3 öffnet eine Hintertür: Ein Record ohne `(derive Eq …)` hat kein `=`, käme über `gleich` aber doch zu einem Vergleich (dritte Zeile), gegen [[IFACE-01]] und [[IFACE-08]].

**Empfehlung: Antwort 1.**

> S6a: Für [[IFACE-03]] braucht `=` an Werten eines Typparameters das Interface `Eq`.

> S6b: Für [[IFACE-03]] braucht `<` an Werten eines Typparameters das Interface `Ord`.

[[IFACE-03]] nennt Ort und Code schon, und `(derive Eq …)` zeigt, dass `=` an einem Record über `Eq` kommt. Was es kostet: Jeder `defop`, der Werte eines Typparameters vergleicht, schreibt das Interface in sein `:where`.

**Karte: keine.** Kein `defop` im Korpus oder in einem Szenario vergleicht Werte eines Typparameters; `:where` steht nur in 08-smooth und 17-rauch, beide mit `(Lerp t)` (Satz 1).

### P7 [[NR-96]] Eine Typvariable, die nur `:where` nennt

> Was gilt, wenn `:where` eine Typvariable nennt, die weder ein Parameter noch das Ergebnis des `defop` hat, sagt der Text nicht.

**Woher.** [[TYPE-08]]: „Ein kleingeschriebener Name an der Stelle eines Typs ist in der Signatur eines `defop` oder Interfaces eine Typvariable, ein großgeschriebener ein Typ.“ [[TYPE-16]]: „Eine Typvariable steht für jeden Typ, auch für eine Liste (W4).“ Steht sie nur im `:where`, legt kein Aufruf fest, wofür sie steht, und der Prüfer hat nichts, an dem er die Instanz suchen könnte. [[TYPE-13]] („Legt nichts fest, welchen Typ ein Wert hat, ist das `E-TYP-01`, …“) spricht vom Typ eines Werts; einen Wert dieses Typs gibt es hier nicht.

**Beispiele.** Alle mit `(definterface Mischen [t] (mische [(a t)] -> t))` in Zeile 1.

| Programm ab Zeile 2 | Antwort 1: `E-FORM-03` an der Definition | Antwort 2: `E-TYP-01` am Aufruf | Antwort 3: kein Befund | heute |
| --- | --- | --- | --- | --- |
| `(defop f [(x Int)] -> Int :where [(Mischen q)] x)` `(f 1)` | `E-FORM-03` in Zeile 2 | `E-TYP-01` in Zeile 3 | `1` | hält an [[NR-96]] |
| `(defop f [(x q)] -> q :where [(Mischen q)] x)` `(f 1)` | `E-TYP-12` in Zeile 3: keine Instanz `(Mischen Int)` | ebenso | ebenso | ebenso |
| `(instance Mischen Int (mische [a] a))` `(defop f [(xs (List q))] -> Int :where [(Mischen q)] (count xs))` `(f (list 1 2))` | `2` | `2` | `2` | `2` |

Und aus dem Korpus, `17-rauch.fuga` Zeile 24 und 25:

```
(defop advect [(q (Volume t)) (vel (Volume Vec3)) (dt Float)] -> (Volume t)
  :where [(Lerp t)]                                   ; sample filtert trilinear, braucht Lerp
```

Hier steht `t` in `(Volume t)`, im Typ eines Parameters und im Ergebnis; die Frage stellt sich nicht, unter keiner Antwort. Das Modell hält heute trotzdem an [[NR-96]] an, weil es die Typen eines Rasters nicht liest (Kasten `raster-signatures`) und `t` darum nicht findet. Der Bau sucht die Typvariablen im geschriebenen Typ, wie heute schon in `(List q)`. Danach hält 17-rauch am Kasten `library` an, beim Typ `(Volume Float)`, wie heute schon, wenn man die Zeile `:where` weglässt.

**Gegenposition.** Antwort 2 meldet erst am Aufruf, und ohne Aufruf ist der `defop` kein Fehler; [[TYPE-13]] spricht vom Typ eines Werts. Antwort 3 lässt einen Tippfehler wie `(Mischen q)` statt `(Mischen t)` durch.

**Empfehlung: Antwort 1.**

> S7: Nennt `:where` eine Typvariable, die in keinem Typ eines Parameters und nicht im Ergebnis steht, ist das `E-FORM-03` an der Definition.

Der Fehler steht, wo er geschrieben ist, und schon ohne Aufruf; `E-FORM-03` ist der Code für ein `:where`, das nicht so geschrieben ist, wie [[IFACE-06]] es zeigt.

**Karte: keine.** Die einzigen Programme, die heute an der Frage anhalten, die zwei Fassungen von 17-rauch, trifft sie gar nicht, und unter jeder Antwort ändert sich an ihnen nichts (Satz 1).

### P8 neu: Ein Parameter zweimal in einer Methode

Keine Frage im Vault; beim Prüfen von P5 aufgefallen. Das Modell rät heute, statt anzuhalten.

**Woher.** [[FN-07]]: „Zwei Parameter eines `fn` mit demselben Namen meldet der Prüfer mit `E-NAME-02`, wie einen doppelten Namen im `let`.“ [[DEFOP-10]] sagt dasselbe für einen `defop`. Für die Parameter einer Methode, in `definterface` wie in `instance`, sagt es kein Satz. [[IFACE-09]]: „Eine Instanz definiert jede Methode ihres Interfaces genau einmal, mit so vielen Parametern, wie die Methode hat, und ohne Typen; sonst ist es `E-TYP-16`.“

**Beispiele.**

| Programm | Empfehlung | Gegenposition: kein Befund | heute |
| --- | --- | --- | --- |
| `(definterface Mischen [t] (mische [(a t) (a t)] -> t))` `1` | `E-NAME-02` in Zeile 1 | `1` | `1` |
| `(definterface Mischen [t] (mische [(a t) (b t)] -> t))` `(instance Mischen Int (mische [a a] a))` `(mische 1 2)` | `E-NAME-02` in Zeile 2 | welches `a`, sagt kein Satz | `2`: das Modell nimmt das zweite |
| `(definterface Mischen [t] (mische [(a t) (b t)] -> t))` `(instance Mischen Int (mische [a b] a))` `(mische 1 2)` | `1` | `1` | `1` |

**Empfehlung.**

> S8: Zwei Parameter desselben Namens in einer Methode eines Interfaces oder einer Instanz sind `E-NAME-02`.

Eine Methode ist ein Operator mit Parametern wie ein `defop` ([[IFACE-10]]: „Für den Namen einer Methode gilt, was für den Namen eines `defop` gilt.“ spricht nur vom Namen); dieselbe Regel für ihre Parameter liegt am nächsten. Wenn du den Punkt nicht in diesem Paket willst, wird er eine Frage im Vault, und das Modell hält dort an, statt zu raten.

**Karte: keine.** Keine Methode im Korpus oder in einem Szenario hat einen Parameter zweimal (Satz 1).

## Was der Bau ändert

- Neu: die Entscheidung `docs/decisions/ADR-0100.md`, mit den Sätzen S1a bis S8, jeder Punkt einzeln (ADR-0047 Satz 4), gesiegelt zuletzt. Sie beantwortet [[NR-87]], [[NR-90]] und [[NR-92]] bis [[NR-96]]; die sieben Fragen werden `answered`.
- Neue Regeln, je ein Satz: S1a und S1b in [[52-defop]], S2 und S5 in [[56-records]], S3 in [[20-expressions]], S4 in [[50-fn]], S6a, S6b, S7 und S8 in [[59-interfaces]]. Die Nummern vergibt der Bau.
- Code im Modell: die Prüfung des Vorgabewerts (`default` in [[54-types]]) prüft umgebungsfrei und die Namen der Parameter, statt anzuhalten; `bare_name` in [[56-records]] meldet den Record wie den Fall; das Literal, die Felder eines Records, der Wert von `main`, `=` und `<` an Typparametern und `:where` melden ihren Code; die Typvariablen eines `defop` liest der Prüfer aus dem geschriebenen Typ, auch aus `(Volume t)`.
- Die Beispiele, die heute mit `open=` an einer der Fragen anhalten, bekommen ihr Urteil: in den sieben Fragen selbst, in [[NUM-12]] (drei) und in [[66-gpu]] (eines, ein `fn` als Wert von `main`).
- Die kleinen Programme von `check`: Die Frage [[NR-93]] trafen beim Bau von [[ADR-0063]] 1848 von ihnen (Beleg dort); sie bekommen unter S4 `E-FUNKTION-02`.
- Versiegelte Entscheidungen bleiben, wie sie sind.
- `risk` gibt Klasse C: Fragen werden beantwortet, Programme, die an ihnen anhielten, bekommen ein Urteil, und das Urteil von P1-h ändert sich. `mutation.py` und `selftest.py` laufen, weil Code dazukommt.

## Nicht in diesem Paket

| Was | worum es geht | warum nicht hier |
| --- | --- | --- |
| [[NR-41]] | mehrere Typparameter eines eigenen Interfaces | hängt an der Bibliothek |
| `(instance Mischen Int (mische [_ _] 1))` | `_` als Parameter einer Methode gibt heute `E-TYP-16` („passt nicht zum Interface“), obwohl [[DEFOP-36]] `_` am `defop` erlaubt | ein Fehler des Modells oder eine eigene Frage; ein eigenes Issue |
| zwei Felder desselben Namens im Payload eines Falls, `(defenum Befehl (Setze (x Int) (x Int)))` | das Modell meldet nichts | der Payload ist positionell ([[ENUM-05]]), niemand liest die Namen, und ohne Namen ist er auch erlaubt ([[ENUM-01]]); ob ein doppelter Name trotzdem ein Fehler ist, wäre eine eigene Frage |
| [[NR-73]] und die übrigen Fragen zu Ports und Controls | ob der `:default` eines Controls lesen darf | das Paket „Ports und Controls“, das daneben vorbereitet wird; P1 empfiehlt für den Parameter dasselbe wie dort F3 für das Control |

## Belege

- `python model/spec.py check --no-drivers` auf `main` bei 8445a0d: `Result: ok`. `python model/spec.py queue`: 50 Punkte, 8 Auslegungen und 42 offene Fragen, darunter die sieben.
- Die Urteile „heute“ in den Tabellen: mit `python model/spec.py run` auf `main` bei 8445a0d, jedes Programm einzeln. Für P1 b, c und d dieselben `defop` ohne `:default`, mit dem Argument am Aufruf: `(schritt 2.0 :stufe (Fein))` gibt `1.0`, `(schieb 1.0 :p (Punkt :x 0.0 :y 0.0))` gibt `1.0`, `(g 1.0 :k (halb 3.0))` gibt `2.5`. `(* 1.0 tick-rate)` gibt in `main` `60.0`.
- Ohne die Zeile `:where` hält `17-rauch.fuga` an `library: Typ (Volume Float)` an.
- Gesucht in `docs/brainstorming/korpus/` mit `neu/` und `fehler/`, `docs/brainstorming/probe/v2/neu/` und den Szenarien `docs/product/SZ-*.md`: hinter `:default` an einem `defop` nur `0.5` (F42); kein Record-Name ohne Klammern an der Stelle eines Werts; keine ganze Zahl über 2147483647; keine Funktion als Wert von `main`; kein Feld und kein Parameter einer Methode zweimal; kein `=` oder `<` an Werten eines Typparameters; `:where` nur in 08-smooth und 17-rauch.

## Was danach passiert

Liest du das Dokument und willst zu keinem Punkt eine Karte, baue ich in diesem Pull Request die Entscheidung ADR-0100, die neuen Regeln mit ihren Beispielen und den Code, lasse eine Durchsicht mit frischem Kontext darüber gehen und nenne ihn dir dann für „merge PR“ mit seiner Nummer. Willst du zu einem Punkt eine Karte oder eine andere Antwort, sag welche; das kommt dann als Nachtrag ans Ende. P8 kannst du auch einfach streichen.
