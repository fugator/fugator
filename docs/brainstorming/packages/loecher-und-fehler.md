# Löcher und Fehler: Fragen zum Entscheiden

Paket Löcher und Fehler, [Issue #404](https://github.com/fugator/fugator/issues/404). Stand vor der ersten Karte: 22.12.2026, geprüft an `main` bei bc2cdbd. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Was ein Loch (`_`) und ein Fehler zur Laufzeit in einem Programm tun, hast du am 2. Dezember entschieden: Was keinen Wert hat, lässt nur das aussetzen, was seinen Wert braucht; alles andere läuft. Dieses Paket fragt das nicht noch einmal. Es macht daraus Regeln, die das Modell rechnet.
2. Bis heute hält das Modell an jedem `_`, das als Ausdruck steht, und an `raise`, `catch` und `try` an. Mit dem Bau rechnet es sie.
3. **Zwei Karten** sind offen, beide beim Schreiben zu spüren: wie man den Typ `Result` schreibt (Karte 1) und ob ein eigener Operator ein `!` im Namen braucht, wenn darin etwas scheitern kann (Karte 2).
4. An sechs Stellen passen entschiedene Texte nicht ganz zusammen, oder die Empfehlung macht eine Ausnahme von einem (W1 bis W6). Sie bekommen nach [[ADR-0079]] keine Karte, stehen aber für sich, damit du sie siehst.
5. Alles Übrige ist klein und bekommt keine Karte: wie man in einer Liste das Kaputte weglässt, was in einem Fehler steht, die Schreibweise von `try`, die Hinweise von `check`, die Tiefe der Rekursion und wie ein Beispiel „kein Wert“ schreibt.
6. Gebaut wird erst, wenn du es auf einer eigenen Karte sagst.

## Auf einen Blick

| | Punkt | Empfehlung | Karte |
| --- | --- | --- | --- |
| P1 | Wie viele Typen `Result` nennt | einen oder zwei: `(Result Wetter)` heißt `(Result Wetter Error)` | **1** |
| P2 | `!` im Namen eines eigenen Operators | nein; `check` zeigt, was scheitern kann | **2** |
| P3 | Gescheiterte Elemente weglassen | `(oks (for-each [x xs] (catch (f x))))` | keine |
| P4 | Was ein Loch ist und welchen Typ es hat | wie entschieden; dazu ein Loch am Kopf eines Aufrufs und unter `prev` | keine |
| P5 | Was ohne Wert bleibt | wie entschieden, die zehn Regeln vom 2. Dezember; dazu ein fehlender Schlüssel | keine |
| P6 | `raise` | nimmt einen Text oder reicht einen Fehler weiter | keine |
| P7 | Was in einem Fehler steht | `Error` mit `text` und `unfinished` | keine |
| P8 | `catch`, `try … :else`, `try … :hold` | wie entschieden; andere Schreibweisen sind `E-FORM-03` | keine |
| P9 | Operatoren dazu | `or-else` und `and-then` über `Result`, `first!`, `last!`, `get!` | keine |
| P10 | Hinweise von `check` | die vom 2. Dezember, dazu einer für ein `raise`, das nichts anhält | keine |
| P11 | Wie tief Rekursion geht | 1000 Aufrufe, wenn die Island nichts anderes sagt | keine |
| P12 | Wie ein Beispiel „kein Wert“ schreibt | `value=1,_,3`; `unfinished=` für Löcher | keine |
| P13 | Eine neue Zusage | fangen und weiterreichen ändert nichts | keine |
| W1 | Reset im selben Tick wie ein fehlender Wert | der Zustand beginnt neu | keine |
| W2 | `prev` nach einem Tick ohne Wert | der letzte Wert, den es gab | keine |
| W3 | `(entered?)` in einem Operator, dem beim Eintritt ein Argument fehlt | der Eintritt ist vorbei | keine |
| W4 | `raise`, wo nichts den Typ festlegt | `E-TYP-01`, wie bei jedem anderen Ausdruck | keine |
| W5 | Ein Name über zwei Typen: `or-else`, `and-then`, `raise` | eingebaute Ausnahmen, wie die Rechenzeichen | keine |
| W6 | `every-when`, dessen erster Lauf scheitert | der Körper läuft, bis es einen Wert zu halten gibt | keine |

## Worum es geht

**Umfang.** Löcher und Fehler zur Laufzeit als Teil von Fuga: `_` als Ausdruck, `raise`, `catch`, `try`, `Result` und was mit dem Rest eines Programms geschieht, wenn an einer Stelle ein Wert fehlt. Du hast es am 22.12.2026 um 18:38:21 UTC so gewollt: „Ja, beide“ auf die Karte „Soll ich 'Löcher und Fehler' und 'Geräte und Ausgänge' jetzt vorbereiten?“.

**Stand.** „Heute“ heißt: das Urteil des Modells auf `main` bei bc2cdbd, nachgerechnet mit `python model/spec.py run`. An jedem Beispiel dieses Dokuments mit `_`, `raise`, `catch`, `try`, `Ok`, `Err` oder einem Namen mit `!` hält es an einem Kasten an (`holes`, `library`, `failure`, `depth`). Was unter der Empfehlung herauskommt, habe ich von Hand aus den Sätzen gerechnet. Wo in den Tabellen Werte je Tick stehen, habe ich sie zusätzlich mit einem Wegwerf-Versuch verglichen, der die Regeln vom 2. Dezember über das Modell legt; er liegt nicht im Repository und ist kein Teil des Baus. Ausgenommen sind die Zeilen mit Ports, Maps und Rastern und die mit dem Swap; sie sind nur von Hand gerechnet. Was der Prüfer meldet, ist nur von Hand gerechnet.

**So liest du es.** `_` in einer Reihe von Werten heißt: kein Wert in diesem Tick. `1, _, 3` heißt also: im ersten Tick 1, im zweiten nichts, im dritten 3. Entschiedenen Text zitiere ich wörtlich mit seiner Stelle; „5.2b“ ist der Abschnitt in `ne-abschluss.md`, den du am 02.12.2026 bestätigt hast. Die Sätze, die Regeln würden, heißen S1a, S1b und so weiter; ihre Nummern vergibt der Bau im neuen Kapitel `88-failure`.

**Zusagen.** [[ZS-10]] (Noch einmal gleich) hält: Ob etwas scheitert, folgt aus dem Programm, seinen Eingängen und seinem Zustand, nie aus der Zeit, die das Rechnen braucht ([[PURE-48]]), und welcher von zwei Fehlern gilt, sagt S7c. Die Gesetze [[ZS-20]] bis [[ZS-23]] halten, auch wo `p` in einem Tick keinen Wert hat: Dann hat die Hülle auch keinen; der Wegwerf-Versuch gibt an den Beispielen aus P5 dasselbe. [[ZS-24]] spricht nur über ein `p`, das „in jedem Tick einen Wert“ gibt, und bleibt, wie es ist. [[ZS-30]] (Gehalten gleich) hält, weil [[INCR-25]] schon sagt, dass Fehler nicht stehen bleiben. Die Zusagen zum Swap, [[ZS-26]] bis [[ZS-29]], berührt nur eins: `:hold` bringt eine Zelle mit; sie wird zugeordnet wie jede andere (S8d). Mit dem Bau wird der Pull Request Klasse C, weil Programme, die heute anhalten, ein Ergebnis bekommen; heute ist er Klasse A.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Art | Karte | warum |
| --- | --- | --- | --- |
| P1 `Result` | Lücke: 5.2b schreibt zwei Typen, der Korpus einen | 1 | `34-protokolle` Zeile 28 bekommt unter B einen Fehler, unter A und C nicht ([[ADR-0079]] Satz 1) |
| P2 `!` im eigenen Namen | Lücke: 5.2b Folge 2 und `kern.md` 9.4 lassen beide Lesarten zu | 2 | `27-bloom` bekommt unter B einen Fehler, unter A und C nicht (Satz 1) |
| P3 Element weglassen | am 02.12. ausdrücklich an später gegeben | keine | in keinem Programm des Korpus oder eines Szenarios scheitert ein Element einer Liste (Satz 1 und 4) |
| P4, P5 | entschieden, werden Regeln; drei Sätze sind neu: S4c, S4d, S5j | keine | in keinem Programm des Korpus trifft einer der drei zu (Satz 1 und 4) |
| P6 bis P9 | Folgerungen und Schreibweisen | keine | die Programme des Korpus (`19`, `34`, `35`, `39`) laufen unter der Empfehlung, wie sie dastehen; eine andere sinnvolle Antwort bräuchte dort keine andere Zeile (Satz 1 und 4) |
| P10 | entschieden, eine Folgerung dazu | keine | ein Hinweis ist kein Fehler (Satz 1) |
| P11 | Zahl offen gelassen | keine | kein Programm geht tiefer als zehn Aufrufe (`31-daten` acht, `g10-quicksort` fünf); jede großzügige Zahl gibt dasselbe (Satz 1) |
| P12, P13 | Werkzeug und Zusage | keine | kein Programm sieht sie |
| W1 bis W6 | Konflikte und Ausnahmen | keine | in keinem Programm des Korpus oder eines Szenarios trifft der Fall ein (Satz 4) |

Gesucht habe ich in allen Programmen unter `docs/brainstorming/korpus/` und `docs/brainstorming/probe/`, in den Szenarien `docs/product/SZ-*.md` und in den zwanzig Programmen aus PR 395 (`docs/brainstorming/allgemeine-sprache/` auf dessen Zweig; noch nicht auf `main`). Kein Programm schreibt `raise` oder `catch`. `try` steht dreimal: in `19` und `21`, wo es nach 5.2b Folge 4 und 6 wegfällt, und im Fehlerfall F47 (`docs/brainstorming/probe/v2/neu/fehler/`), der zu P8 passt. Willst du zu einem Punkt ohne Karte doch eine, bekommt er eine (Satz 5).

## Wurzeln und Konflikte

Die Wurzel des Pakets ist entschieden: 5.2b Regel 1, „Ein Ausdruck hat in einem Tick einen Wert oder keinen. Er hat keinen, wenn er scheitert oder wenn ihm ein Wert fehlt, den er braucht.“ An ihr hängt alles andere. Sechs Stellen brauchen trotzdem deinen Blick.

### W1 Ein Reset im selben Tick wie ein fehlender Wert

**Der Konflikt.** 5.2b Regel 6: „Eine Zelle, deren neuer Wert fehlt, behält den alten.“ [[RESET-02]]: „In einem Tick mit `c` wahr beginnt aller Zustand im Körper neu“. Trifft beides zusammen, sagt der eine Satz „behält“ und der andere „beginnt neu“.

**Empfehlung.** Der Reset gewinnt. Der alte Wert ist in diesem Tick schon verworfen, also gibt es nichts zu behalten; die Zelle ist danach leer, und der nächste Lauf nimmt den Startwert.

> W1: Fehlt einer Zelle in einem Tick, in dem ein `reset-when` um sie auslöst, der neue Wert, ist sie danach leer.

| Programm | W1 | wer „behält“ liest |
| --- | --- | --- |
| `(let [t (+ (prev t 0) 1)] (reset-when (= t 3) (let [n (+ (prev n 10) (if (= t 3) (raise "x") 1))] n)))` | 11, 12, _, 11, 12, 13 | 11, 12, _, 13, 14, 15 |

**Warum.** Wer zurücksetzt, will das Alte los sein; ein Fehler im selben Tick soll das nicht aufheben. Ohne den Satz bliebe eine Szene, die beim Eintritt zurückgesetzt wird, nach einem Fehler von einem Tick auf dem Stand von gestern.

### W2 `prev` nach einem Tick ohne Wert

**Der Konflikt.** [[PREV-01]]: „`(prev e start)` ist der Wert von `e` bei der vorigen Aktivierung des Kontexts, in dem `e` berechnet wird; beim ersten Mal und nach einem Reset ist es `start`.“ Hatte `e` bei der vorigen Aktivierung keinen Wert, gibt es den nicht, den der Satz nennt. 5.2b Regel 6 sagt, was die Zelle dann hält: den alten.

**Empfehlung.** Regel 6 gilt, und der Satz sagt es für `prev`. Er verengt [[PREV-01]] nicht dort, wo `e` einen Wert hatte.

> W2: Hatte `e` bei der vorigen Aktivierung keinen Wert, ist `(prev e start)` der letzte Wert, den `e` seit dem Anfang oder dem letzten Reset hatte, und ohne einen solchen `start`.

| Programm | Werte |
| --- | --- |
| `(let [t (+ (prev t 0) 1) x (if (= t 3) (raise "x") t)] (prev x 0))` | 0, 1, 2, 2, 4, 5 |
| `(let [t (+ (prev t 0) 1) x (if (< t 3) (raise "x") t)] (prev x 7))` | 7, 7, 7, 3, 4, 5 |

### W3 `(entered?)` in einem Operator, dem beim Eintritt ein Argument fehlt

**Die Stelle.** 5.2b Regel 5 nimmt nur Zweige und Elemente aus, die selbst nicht liefen: „Für `(entered?)` zählt ein Tick nicht, in dem ein Zweig oder ein Element nur deshalb nicht lief, weil ein Wert fehlte“. Ein Operator ist kein eigener Kontext ([[ENTER-02]]: „für einen Operator die Aufrufstelle“). Läuft ein Zweig, fehlt darin aber einem Operator im Tick des Eintritts ein Argument, dann läuft der Operator erst später zum ersten Mal, und für ihn ist der Eintritt vorbei.

**Empfehlung.** Es bleibt beim Text; es kommt keine Regel dazu. Als Beispiel steht es im Kapitel, weil man hineinfallen kann:

```fuga
(defop blende [(farbe Int)] -> Int (if (entered?) 0 farbe))
(let [t (+ (prev t 0) 1) an (< 1 t)]
  (if an (blende (if (= t 2) (raise "x") t)) -1))
```

Der Zweig beginnt in Tick 2; dort fehlt die Farbe. Wert: -1, _, 3, 4. Hielte der Eintritt für den Operator, bis er läuft, käme -1, _, 0, 4.

**Warum.** Der gewohnte Weg ist davon nicht betroffen: In `(reset-when (entered?) (drop-bild farbe hell (alter)))` aus SZ-01 steht `(entered?)` im Zweig selbst und nicht im Operator, und mit W1 beginnt das Bild auch dann neu, wenn ihm im ersten Tick etwas fehlt. Die andere Antwort bräuchte je Aufruf eine weitere Zelle. Aufgefallen ist mir nur eine Folge für das Modell: Es schreibt das Bit der obersten Ebene bisher erst, wenn ein `(entered?)` es liest ([[ENTER-03]], Abschnitt „Modell“); mit fehlenden Werten muss es das in jedem Tick tun, sonst wäre `(entered?)` dort später noch wahr.

### W4 `raise`, wo nichts den Typ festlegt

**Der Konflikt.** NE3 Punkt 1: „`(raise text)` scheitert immer und passt an jede Stelle.“ [[TYPE-13]]: „Legt nichts fest, welchen Typ ein Wert hat, ist das `E-TYP-01`, außer bei einem Loch und bei einem `fn`, den niemand benutzt.“ Ein `raise`, an dessen Stelle niemand einen Typ erwartet, ist weder ein Loch noch ein `fn`.

**Empfehlung.** Beides gilt: `raise` nimmt den Typ an, den seine Stelle erwartet; erwartet sie keinen, ist es `E-TYP-01`. Ein Loch heißt „fehlt noch“ und darf ohne Typ bleiben, ein `raise` steht in fertigem Text. Als Ausnahme neben dem Loch müsste es in [[TYPE-13]] stehen, einem entschiedenen Satz.

**Was sich dafür ändert.** Ein entschiedenes Beispiel: [[EFFECT-12]] zeigt seinen Satz an `(let [x (raise "kaputt")] (send x -> p) (send 1 -> q) 2)` und erwartet keinen Befund. Dort legt nichts den Typ von `x` fest, und mit W4 wäre es `E-TYP-01`, wie heute mit `(list)` an derselben Stelle. Der Bau schreibt dort `(+ 0 (raise "kaputt"))`; der Satz der Regel bleibt, und das Ergebnis ist das erwartete: 2, und an `q` geht 1. Willst du das Beispiel behalten, wie es ist, wird `raise` stattdessen die dritte Ausnahme in [[TYPE-13]].

> W4: `(raise e)` hat den Typ, den seine Stelle erwartet; legt nichts ihn fest, ist es `E-TYP-01`.

| Programm | Befund oder Werte |
| --- | --- |
| `(if (< 1 2) 1 (raise "x"))` | 1 |
| `(+ 1 (raise "x"))` | kein Befund, kein Wert |
| `(raise "x")` | `E-TYP-01@1` |
| `(let [x (raise "x")] 1)` | `E-TYP-01@1`, wie bei `(let [xs (list)] 1)` |
| `(let [x (+ 0 (raise "kaputt"))] (send x -> p) (send 1 -> q) 2)` | 2, und nur `1->q` |
| `(let [x _] 1)` | 1 |

### W5 Ein Name über zwei Typen

**Der Konflikt.** `kern.md` K1 Regel 4: „Ein Name hat eine Signatur; Überladung nach Typ geht nur über Interfaces.“ NE3 Punkt 7 will `or-else` und `and-then` für `Result`, und [[LIB-45]] hat `or-else` schon für `Option`. Und `raise` nimmt nach NE3 Punkt 1 einen Text; ob es auch einen Fehlerwert nehmen darf, lässt `kern.md` 10.3 offen, und P6 empfiehlt es.

**Empfehlung.** `or-else` und `and-then` gelten über `Option` und `Result`, `raise` nimmt einen `String` oder einen `Error`. Das sind Ausnahmen, die in der Sprache eingebaut sind, wie bei den Rechenzeichen, die auch über Vektoren, Farben und Raster gehen. Ein eigener `defop` kann das weiter nur über ein Interface. Zwei Namen je Sache (`or-else` und `or-else-result`) hielten die Regel ohne Ausnahme, müsste man sich aber merken. Die Sätze stehen in P6 und P9. Steht links ein Ausdruck, dessen Typ offen ist, wie in `(or-else _ 0)`, entscheidet wie bei `+` eine andere Stelle, welcher der Typen gemeint ist; tut es keine, gilt [[TYPE-13]].

### W6 `every-when`, dessen erster Lauf scheitert

**Der Konflikt.** [[EVERY-02]]: „Der Körper läuft bei der ersten Aktivierung und in jedem Tick, in dem `c` wahr ist; dazwischen hält der Wert.“ Scheitert der erste Lauf, gibt es keinen Wert, der halten könnte. Wörtlich gelesen läuft der Körper trotzdem erst wieder, wenn `c` wahr ist, und so sagt es `nf-abschluss.md` 3 Punkt 12: „`(every-when c körper)` hält genau, auch Kleines: Der Körper läuft nur, wenn `c` wahr ist.“ [[INCR-25]] sagt: „Fehler bleiben nicht stehen: Worin beim letzten Mal etwas ohne Wert blieb, auch gefangen, das wird beim nächsten Bedarf neu gerechnet.“

**Empfehlung.** Die erste Aktivierung dauert, bis es einen Wert gibt. Das ist eine Ausnahme vom Wortlaut von [[EVERY-02]], und nur für diesen Fall.

> W6: Solange ein `every-when` keinen Wert zu halten hat, läuft sein Körper in jedem Tick, in dem die Bedingung einen Wert hat.

| Programm | W6 | EVERY-02 wörtlich |
| --- | --- | --- |
| `(let [t (+ (prev t 0) 1)] (every-when false (if (< t 3) (raise "x") t)))` | _, _, 3, 3, 3 | _, _, _, _, _ |
| `(let [t (+ (prev t 0) 1)] (every-when (= t 5) (if (< t 3) (raise "x") t)))` | _, _, 3, 3, 5 | _, _, _, _, 5 |
| `(let [t (+ (prev t 0) 1)] (every-when (if (= t 1) (raise "x") false) t))` | _, 2, 2, 2, 2 | _, _, _, _, _ |
| `(let [t (+ (prev t 0) 1)] (every-when false (send t -> p) (if (< t 3) (raise "x") t)))` | _, _, 3, 3, 3; an `p` gehen 1, 2, 3 | _, _, _, _, _; an `p` geht 1 |

**Warum.** Ein `every-when` hat keinen Startwert, weil sein Körper beim ersten Mal immer läuft ([[EVERY-02]], Erläuterung zu E14). Der erste Lauf ist also dafür da, dass es etwas zu halten gibt. Wörtlich gelesen bliebe `(every-when false …)`, die Schreibweise für „einmal rechnen“, nach einem Fehler von einem Tick für immer ohne Wert. **Was es kostet.** Was der Körper sendet, geht in diesen Ticks noch einmal hinaus, obwohl `c` falsch ist; das zeigt die letzte Zeile. Hatte die Form schon einen Wert, ändert sich nichts: Nach einem gescheiterten Lauf hält sie den alten (P5).


## Die zwei Karten

### P1 Karte 1: Wie viele Typen nennt `Result`?

**Woher.** 5.2b Regel 7: „`(catch e)` hat immer einen Wert, ein `(Result T Fehler)`“. Das sind zwei Typen: was bei Erfolg darin steht und was bei einem Fehler. `34-protokolle` Zeile 28 schreibt einen: `(antwort (Events (Result Wetter)) :from wetter)`. Wie man den Typ schreibt, sagt kein entschiedener Text.

**Das Programm** (`34-protokolle`, das Wetter aus dem Netz; gekürzt):

```fuga
(defisland welt :tick 60
  :in  [(antwort (Events (Result Wetter)) :from wetter)]
  :out [(wetter Wetter)]
  (let [w (fold (prev w (Wetter :temp 15.0 :wind 0.0)) antwort
            (fn [last r] (match r ((Ok v) v) ((Err _) last))))]
    (send w -> wetter)))
```

**A (Empfehlung): einen oder zwei.** Steht nur einer da, ist der Fehler ein `Error` (P7): `(Result Wetter)` heißt `(Result Wetter Error)`. Wer eigene Gründe hat, nennt sie als zweiten Typ: `(Result Wetter Grund)` mit `(defenum Grund (KeinNetz) (KeinSensor))`.

**B: immer zwei**, wie `(Result T Fehler)` in 5.2b. Dann heißt es überall `(Result Wetter Error)`.

**C: immer einer.** Der Fehler ist immer ein `Error`, also ein Text. Wer eigene Gründe unterscheiden will, baut ein eigenes Enum und verzichtet auf `or-else`, `and-then` und `oks`.

| Zeile | A | B | C |
| --- | --- | --- | --- |
| `34` Zeile 28, `(Events (Result Wetter))` | gilt | `E-TYP-03`, bis `Error` dazusteht | gilt |
| `(defop messen [] -> (Result Float Grund) …)` | gilt | gilt | `E-TYP-03` |
| `(match r ((Ok v) v) ((Err e) …))` über `(Result Wetter)` | `e.text` ist ein Text | – | `e.text` ist ein Text |
| `(let [x (Ok 1)] x)`, nichts nennt den Typ des Fehlers | `(Ok 1)` | `E-TYP-01` | `(Ok 1)` |
| `(Events (Result))`, `(Events (Result Int Int Int))` | je `E-TYP-03` | je `E-TYP-03` | je `E-TYP-03` |

**Warum A.** Fast jedes `Result` kommt von `catch`, aus dem Netz oder aus einer Datei, und dort ist der Fehler immer ein `Error`. Der kurze Name sagt dann alles. Wer mehr braucht, bekommt es, ohne auf die Operatoren der Bibliothek zu verzichten. **Was A kostet.** `Result` ist der einzige Typ, bei dem man etwas weglassen darf. Und es weicht von der Schreibweise in 5.2b ab, wo beide Typen stehen; der Typ selbst ist derselbe.

> S1a: `Result` ist ein eingebautes Enum mit den Fällen `(Ok v)` und `(Err e)`; `(Result T E)` nennt die Typen von `v` und `e`, und `(Result T)` heißt `(Result T Error)`.
>
> S1b: `Result` mit keinem oder mit mehr als zwei Typen ist `E-TYP-03`.
>
> S1c: Legt nichts den Typ des Fehlers in einem `Result` fest, ist er `Error`.

S1c sagt für Werte, was S1a für den Namen sagt. Ohne ihn wäre `(let [x (Ok 1)] x)` nach [[TYPE-13]] ein `E-TYP-01`, und dieses Programm ist das Beispiel von [[ENUM-04]], das keinen Befund erwartet; auch `(with (Ok 1) :x 2.0)` ([[REC-11]]) und `(match (Ok 1) …)` ([[58-match]]) berührt es. Den Typ des Werts ersetzt nichts: `(let [x (Err "x")] x)` bleibt `E-TYP-01`.

Unter B fällt in S1a der letzte Halbsatz weg, S1b sagt „mit anderem als zwei Typen“, S1c entfällt, und die drei Beispiele bekommen einen Typ dazu; unter C nennt S1a nur `T`, `e` ist immer ein `Error`, S1b sagt „mit anderem als einem Typ“, und S1c braucht es nicht.

`E-TYP-03` heißt „ist kein Typ“; der Prüfer meldet es heute an `(List)` und an `(List Int Int)`. An `(Option Int Int)` hält er noch an.

### P2 Karte 2: Braucht ein eigener Operator ein `!` im Namen, wenn darin etwas scheitern kann?

**Woher.** 5.2b Folge 2: „`(raise text)`; Operatoren, die laut Beschreibung scheitern können, tragen `!`; das ist eine abgeleitete Eigenschaft wie "hat Zustand", `check` zeigt sie“. „Operatoren“ kann alle meinen oder nur die der Bibliothek. `kern.md` 9.4 führt „kann scheitern“ unter den abgeleiteten Eigenschaften, abgeleitet aus „`!` und `raise` (NE 5.2b)“, je „Ausprägung“, und als Zusage am `defop` steht dort: „keine“. Das spricht gegen eine Pflicht, sagt es aber nicht.

**Das Programm** (`27-bloom`, gekürzt; statt `scan` steht hier `iterate-all`, wie der Operator nach `kern.md` heute heißt). `last!` nimmt das letzte Bild einer Liste und scheitert an einer leeren:

```fuga
(defop bloom [(src (Texture Color)) (threshold Float) (levels Int)] -> (Texture Color)
  (let [hell   (max (- src threshold) 0.0)
        runter (iterate-all hell levels (fn [t i] (downsample t)))
        hinauf (fold (last! runter) (reverse (drop-last runter 1)) …)]
    (+ src (upsample hinauf (size-of src)))))

(output main (mix pic (bloom pic (control schwelle) (control stufen)) (control staerke)))
```

**A (Empfehlung): nein.** `bloom` heißt `bloom`. `check` zeigt an ihm „kann scheitern, an `last!` in Zeile 29“, so wie es „hat Zustand“ zeigt.

**B: ja, sonst ist es ein Fehler.** Der Operator muss `bloom!` heißen, und jeder eigene Operator, der `bloom!` aufruft und nichts fängt, bekommt auch ein `!`.

**C: ja, aber nur als Hinweis.** `bloom` läuft; `check` rät zu `bloom!`.

| Programm | A | B | C |
| --- | --- | --- | --- |
| `27-bloom`, wie oben | gilt | `E-NAME-08` am `defop` | gilt, ein Hinweis |
| `(defop erster [(xs (List Int))] -> Int (at! xs 0))` | gilt | `E-NAME-08` | gilt, ein Hinweis |
| `(defop erster [(xs (List Int))] -> Int (try (at! xs 0) :else 0))` | gilt | gilt | gilt |
| `(defop paar! [(a Int)] -> Int (+ a a))`, nichts darin scheitert | gilt | `E-NAME-08` | gilt, ein Hinweis |

(`E-NAME-08` wäre ein neuer Code; die Nummer vergäbe der Bau.) `27-bloom` ist das einzige Programm des Korpus mit einem `!` in einem `defop`; in `korpus/neu/` steht nur ein `at!`, und das in einer Island (`33-schritte`).

**Warum A.** Ein `!` tief unten benennt sonst alles darüber um: Baust du in einen kleinen Baustein ein `at!` ein, ändern sich unter B die Namen aller Operatoren, die ihn benutzen, bis zur Szene. Und ob ein Operator scheitern kann, hängt am Aufruf, wenn er eine Funktion bekommt: `(summe (fn [x] (at! xs x)))` kann scheitern, `(summe (fn [x] x))` nicht; ein Name könnte nur eines davon sagen. **Was A kostet.** Du siehst dem Namen `bloom` nicht an, dass er scheitern kann; das sagen `check` und der Graph.

> S2a: Ein Aufruf kann scheitern, wenn sein Operator ein `!` der Bibliothek oder `raise` ist, wenn im Körper seines `defop` ein Ausdruck steht, der scheitern kann, oder wenn eine Funktion, die er bekommt, es kann. Was in `catch` steht oder zwischen `try` und seinem `:else` oder `:hold`, zählt dabei nicht.
>
> S2b: Der Name eines `defop` sagt darüber nichts: Er darf auf `!` enden und muss es nicht.
>
> S2c: In der Bibliothek endet ein Name genau dann auf `!`, wenn sein Operator an seinen Argumenten scheitern kann; `raise` hat keines, und Größen, die erst zur Laufzeit feststehen, und Grenzen zählen dabei nicht.

Zu S2c: `at!` scheitert an einem Platz, den es nicht gibt, und trägt das `!`; `at` gibt dort `(None)` und trägt keines. `+` scheitert an zwei Rastern verschiedener Größe ([[RASTER-24]]) und behält seinen Namen.

Unter B sagt S2b: „Kann der Körper eines `defop` scheitern, endet sein Name auf `!`, und sonst nicht; anderes ist `E-NAME-08`.“ Unter C steht statt „ist `E-NAME-08`“ „dazu gibt `check` einen Hinweis“.

Ein Loch, eine Rekursion und zwei Raster, deren Größe erst zur Laufzeit feststeht, zählen in S2a nicht mit. Für das Loch sagt es F2 in `ne-abschluss.md` 6.1a: „die abgeleitete Eigenschaft "kann scheitern" (5.2b, Folge 2) zählt sie nicht mit“. Für die beiden anderen folgt es aus `kern.md` 9.4, das nur `!` und `raise` nennt. Zeigen muss `check` sie trotzdem; das steht in P10.

## Ohne Karte

### P3 Gescheiterte Elemente weglassen

**Woher.** 5.2b Regel 4: „Fehlt das Ergebnis des Körpers für ein Element, fehlt das Ergebnis des `for-each`“ ([[EACH-37]]). Ein kaputtes Element nimmt also die ganze Liste mit. In 5.2a steht unter den Wahlen an der Stelle „in Sammlungen das gescheiterte Element überspringen“ mit dem Urteil „ja, als Formen“, und: „Das Überspringen eines Elements braucht eine Kurzform (an NM).“ Diese Kurzform fehlt.

**Empfehlung.** Ein Operator der Bibliothek, `oks`. Er nimmt eine Liste von Ergebnissen und behält, was gelungen ist. Gefangen wird mit `catch`, der Form, die es schon gibt, an der Stelle, an der etwas scheitern kann.

> S3: `(oks xs)` ist über einer Liste `xs` vom Typ `(List (Result T E))` die Liste der `v` aller `(Ok v)` in ihrer Folge, vom Typ `(List T)`.

Am nächsten kommt dem `g09-csv`, eines der zwanzig Programme aus PR 395; es liest eine Datei mit Namen und Punkten. Seine Datei ist heil. Für das Beispiel habe ich eine Zeile kaputt gemacht: `Anna;12`, `Ben`, `Cem;31`. Bei „Ben“ gibt es keinen zweiten Teil, `(at! teile 1)` scheitert, und die Tafel zeigt nichts Neues. Mit `lies` als Operator für eine Zeile:

```fuga
(oks (for-each [z (split (stored daten) "\n")]
       (catch (lies z))))
```

Dann steht auf der Tafel `Cem: 31, Anna: 12`.

| Programm | Wert |
| --- | --- |
| `(oks (for-each [x [1 2 3]] (catch (if (= x 2) (raise "x") (* x 10)))))` | [10, 30] |
| `(oks (list (Result Int)))` | [] |

**Die anderen Wege.** Eine Angabe am `for-each`, `(for-each [z zeilen :on-error :skip] (lies z))`, wäre kürzer. 5.2a will die Wahl aber „als Formen an der Stelle statt als Angabe am Node“, und sie würfe alles weg, was im Körper scheitert, auch wo man es nicht erwartet hat. Ein drittes Wort an `try`, `(try (lies z) :skip)`, wäre eine Form an der Stelle und läge damit am nächsten am Text. Es wirkt aber über seine Klammer hinaus: Ein `:skip` tief im Körper nimmt ein Element aus der Liste, und außerhalb eines `for-each` heißt es nichts. `oks` braucht dagegen keine neue Regel für `for-each` und `try` und geht auch dort, wo die Ergebnisse schon als `Result` kommen. **Was es kostet.** Zwei Wörter statt einem, und man muss `catch` kennen.

### P4 Was ein Loch ist

**Entschieden.** `kern.md` 2 Nr. 13: „`_` ist ein Loch, wo ein Ausdruck oder das Feld einer Deklaration stehen müsste: "fehlt noch". In einem Muster heißt `_` "egal" (Nummer 5). Ein Loch hat nie einen Wert und folgt damit den Regeln für fehlende Werte (1.1, Nachtrag); es ist keine Kernform und kein Fehler.“ Den Typ regeln [[TYPE-06]], [[TYPE-07]] und [[TYPE-13]], fehlende Fälle eines `match` [[MATCH-06]] und [[MATCH-07]], den GPU-Körper [[GPU-20]]. Zur Anzeige sagt F2 in `ne-abschluss.md` 6.1a: „`check` führt sie als unfertig, mit dem erwarteten Typ.“

**Sätze.**

> S4a: Ein Loch hat nie einen Wert und folgt damit den Regeln für fehlende Werte. (wörtlich, `kern.md` 2 Nr. 13)
>
> S4b: `check` führt jedes Loch als unfertig, mit seiner Zeile und dem erwarteten Typ, und jeden Fall, der einem `match` oder einem `xfade` fehlt; das ist weder ein Fehler noch ein Hinweis.
>
> S4c: Ein Loch steht überall, wo ein Ausdruck stehen darf, auch am Kopf eines Aufrufs und als Ziel eines `prev`; der Aufruf hat dann keinen Wert, und seine Argumente werden gerechnet.
>
> S4d: Ein `prev` über einem Loch hat in jedem Tick den Wert seines Startwerts; es legt keine Zelle an, und `check` hat an ihm keinen Befund.

S4c und S4d sind nicht wörtlich entschieden; S4c folgt aus S4a und [[INCR-03]], der erste Teil von S4d aus W2. Der Kopf kommt im Graph vor: ein Node, dessen Operator noch nicht gewählt ist. Heute hält das Modell an `(_ 1 2)` am Kasten `values` an.

| Programm | Werte | unfertig |
| --- | --- | --- |
| `(let [a 1 b (+ a _) c (* a 2)] c)` | 2, 2, 2 | Zeile 1, `Int` |
| `(let [a 1 b (+ a _)] b)` | _, _, _ | Zeile 1, `Int` |
| `(if (< 1 2) 1 _)` | 1, 1, 1 | Zeile 1, `Int` |
| `(try _ :else 5)` | 5, 5, 5 | Zeile 1, `Int` |
| `(prev _ 7)` | 7, 7, 7 | Zeile 1, `Int` |
| `(let [a 1] (prev a (prev _ 0)))` | 0, 1, 1 | Zeile 1, `Int` |
| `(let [f (fn [x] (prev _ 0))] (f 1))` | 0, 0, 0 | Zeile 1, `Int` |
| `(+ 1 (_ 2 3))` | _, _, _ | Zeile 1, ein Operator, dessen Aufruf ein `Int` ist |
| `(xfade l :time 1.0 ((Hell) 1.0))` über einem Enum mit `Hell` und `Dunkel` | ein Wert, bis `Dunkel` ein Gewicht bekommt ([[FADE-12]]) | Zeile 1, der Fall `Dunkel` |

[[PREV-05]] lässt offen, ob `(prev _ 0)` den Hinweis `W-ZUSTAND-03` bekommt: Das Loch „kann auch ein Name sein“. S4d sagt nein, und auch keinen Fehler für eigenen Zustand in einem Startwert, einem `fn` oder dem `:init` eines Lesers ([[PREV-06]], [[FN-02]], [[PORT-31]]). Ein offener Eingang im Graph soll an anderer Stelle nichts auslösen; F3 in `ne-abschluss.md` 6.1a sagt es für Baustellen, sie melden „keine Folgefehler“. Die Beispiele dieser vier Notizen bleiben ohne Befund und bekommen ihre Werte. Setzt man einen Ausdruck ohne Namen ein, kommt der Hinweis von selbst.

### P5 Was ohne Wert bleibt

**Entschieden.** Die zehn Regeln in 5.2b. Vier Sätze zum `for-each` und `fold` sind schon Regeln ([[EACH-35]] bis [[EACH-38]], [[COLL-35]]), ebenso, dass ein Operator alle seine Argumente braucht ([[INCR-03]]), dass eine Wirkung ohne Wert ausbleibt ([[EFFECT-12]]) und dass Fehler nicht stehen bleiben ([[INCR-25]]). Sie bekommen Code. Regel 8, „Ein Name, dessen Wert fehlt und den in diesem Tick niemand braucht, stört nichts.“, folgt aus S5b und [[INCR-04]] und bekommt nur Beispiele. Die übrigen werden zu neuen Regeln, alle wörtlich:

> S5a: Ein Ausdruck hat in einem Tick einen Wert oder keinen. (Regel 1)
>
> S5b: Er hat keinen, wenn er scheitert oder wenn ihm ein Wert fehlt, den er braucht. (Regel 1)
>
> S5c: Fehlt eines, läuft seine Instanz in diesem Tick nicht, und ihre Zellen behalten ihren Wert: Pause wie in einem inaktiven Zweig (E14), die Zeit steht dort. (Regel 2, von einem Operator und seinen Argumenten)
>
> S5d: Scheitert etwas im Körper eines Operators, gilt Regel 1 dort für jeden Ausdruck einzeln; der Aufruf hat einen Wert, wenn sein Ergebnis einen hat. (Regel 2)
>
> S5e: Eine Form braucht ihre Bedingung: `if`, `match`, `every-when`, `reset-when`. (Regel 3)
>
> S5f: Fehlt sie, hat die Form in diesem Tick keinen Wert; kein Zweig und kein Körper läuft, und nichts wird zurückgesetzt. (Regel 3)
>
> S5g: Eine Zelle, deren neuer Wert fehlt, behält den alten. (Regel 6)
>
> S5h: Ein Wert-Port behält seinen Wert, ein Event-Port sendet nichts. (Regel 6)
>
> S5i: Fehlt beim ersten Mal der Startwert eines `prev`, hat es in diesem Tick keinen Wert. (Regel 10)

Wo ein Satz mit „Fehlt eines“ oder „Fehlt sie“ beginnt, setzt der Bau das Gemeinte ein, damit die Regel für sich steht, wie in [[EACH-36]]; hier steht es, wie du es bestätigt hast.

| Programm | Werte |
| --- | --- |
| `(let [t (+ (prev t 0) 1)] (if (= t 3) (raise "x") t))` | 1, 2, _, 4, 5 |
| `(let [t (+ (prev t 0) 1) z (+ (prev z 0) (if (= t 3) (raise "x") 1))] z)` | 1, 2, _, 3, 4 |
| `(let [t (+ (prev t 0) 1) an (if (= t 3) (raise "x") true)] (if an (if (entered?) 100 t) 0))` | 100, 2, _, 4, 5 |
| `(let [t (+ (prev t 0) 1) c (if (= t 3) (raise "x") false)] (reset-when c (let [n (+ (prev n 0) 1)] n)))` | 1, 2, _, 3, 4 |
| `(let [t (+ (prev t 0) 1)] (for-each [x [1 2]] (let [n (+ (prev n 0) 1)] (if (and (= x 1) (= t 3)) (raise "x") n))))` | [1, 1], [2, 2], _, [4, 4], [5, 5] |
| `(let [t (+ (prev t 0) 1)] (for-each [x (if (= t 3) (raise "x") [1 2])] (let [n (+ (prev n 0) 1)] n)))` | [1, 1], [2, 2], _, [3, 3], [4, 4] |
| `(let [t (+ (prev t 0) 1) w (prev w (if (= t 1) (raise "x") 5))] w)` | _, 5, 5, 5, 5 |
| `(let [t (+ (prev t 0) 1) z (at! [1] t)] t)` | 1, 2, 3, 4, 5 |
| `(defisland a :tick 60 :out [(n Int :init 0)] (let [t (+ (prev t 0) 1)] (send (if (= t 2) (raise "x") t) -> n))) (port a n)` | 0, 1, 1, 3, 4 |
| `(defisland a :tick 60 :out [(e (Events Int))] (let [t (+ (prev t 0) 1)] (send (if (= t 2) (raise "x") t) -> e))) (let [c (fold (prev c 0) (port a e) (fn [n _] (+ n 1)))] c)` | 0, 1, 1, 2, 3 |

In der dritten Zeile kommt in Tick 4 kein zweiter Eintritt (Regel 5). Ein Operator, dem ein Argument fehlt, und einer, in dem etwas scheitert, sind zweierlei (S5c und S5d). In der oberen Zeile steht der Zähler in Tick 3, in der unteren läuft er weiter:

| Programm | Werte |
| --- | --- |
| `(defop z [(x Int)] -> Int (let [n (+ (prev n 0) 1)] (+ (* 10 x) n))) (let [t (+ (prev t 0) 1)] (z (if (= t 3) (raise "x") 0)))` | 1, 2, _, 3, 4 |
| `(defop z [(x Int)] -> Int (let [n (+ (prev n 0) 1)] (if (= x 3) (raise "x") n))) (let [t (+ (prev t 0) 1)] (z t))` | 1, 2, _, 4, 5 |

Wirkungen bleiben einzeln aus; was daneben steht, wird gesendet. In `(let [t (+ (prev t 0) 1)] (send (at! [1 2] (- t 1)) -> p) (send t -> q) t)` sendet Tick 1 `1->p` und `1->q`, Tick 2 `2->p` und `2->q`, ab Tick 3 nur noch `t->q`, und der Wert ist immer `t`.

**Was daraus folgt und keine eigene Regel braucht, aber ein Beispiel im Kapitel:**

- **`every-when`.** Scheitert ein Lauf, hat die Form in diesem Tick keinen Wert und danach wieder den gehaltenen von vorher (S5g). `(let [t (+ (prev t 0) 1)] (every-when (= (mod t 2) 1) (if (= t 3) (raise "x") t)))` gibt 1, 1, _, 1, 5. Wer das Loch dazwischen nicht will, setzt das `try` in den Körper. Hatte er noch nie einen Wert, gilt W6.
- **`fold` über Events.** Scheitert ein Schritt, fehlt der ganze `fold` ([[COLL-35]]), und die Events dieses Ticks sind für ihn verloren; der alte Stand bleibt. Wer nur das eine Event verlieren will, schreibt `(try (schritt s e) :else s)` in den Schritt; das Rezept ist von mir. Dass Events verloren gehen, sagt Grenze 2 in `ne-abschluss.md` 6.1a; ob sie dort von sich aus gefangen oder nachgeholt werden, gibt sie an NG.
- **`and` und `or` schützen nichts.** Beide rechnen jedes Argument ([[LIB-05]], [[LIB-06]]). `(and (< i 3) (= (at! xs i) 0))` hat also keinen Wert, wenn es den Platz nicht gibt, auch wenn die erste Bedingung falsch ist. Der Weg ist `(if (< i 3) (= (at! xs i) 0) false)`. Dasselbe gilt für `(or-else o (raise "x"))`: Das hat nie einen Wert; gemeint ist ein `match`.
- **`xfade`** braucht seine Gewichte und, solange er überblendet, beide Bilder. Scheitert die Szene, die gerade geht, fehlt das gemischte Bild, bis sie fertig ausgeblendet ist. Wer das nicht will, fängt in der Szene.
- **Ein `_` als Parameter.** `(defop f [(_ Int)] -> Int 1)` braucht sein Argument nicht ([[DEFOP-36]]) und läuft, auch wenn es fehlt.
- **Eingefangenes.** Fehlt einer Funktion ein Wert von außen, läuft der Operator nicht, der sie bekommt ([[FN-03]] und kern 3 Nr. 4), auch über einer leeren Liste: `(let [a _] (filter (fn [x] (< x a)) (list Int)))` hat keinen Wert.
- **Ein Schlüssel, der scheitert.** Fehlt für ein Element der Wert hinter `:key`, weiß niemand, welches Element es ist; der `for-each` läuft in diesem Tick nicht, wie ohne Sammlung.

Der letzte Punkt steht in keinem entschiedenen Text; er wird ein Satz:

> S5j: Fehlt einem `for-each` der Schlüssel eines Elements, gilt dasselbe wie ohne Sammlung: Kein Element läuft, und alle bleiben bestehen.

`(let [t (+ (prev t 0) 1)] (for-each [x [1 2] :key (if (= t 3) (raise "x") x)] (let [n (+ (prev n 0) 1)] n)))` gibt [1, 1], [2, 2], _, [3, 3], [4, 4].

### P6 `raise`

**Entschieden.** NE3 Punkt 1: „`(raise text)` scheitert immer und passt an jede Stelle.“ Offen steht in `kern.md` 10.3: „ob `raise` einen Fehlerwert weiterreichen darf“.

**Empfehlung.** Ja. Wer einen Fehler fängt, nachsieht und ihn doch nicht behandeln will, muss ihn weiterreichen können, ohne dass dabei verloren geht, ob der Ursprung ein Loch war. Eine Skizze dazu, `((Err f) (raise f))`, steht nur im Anhang von `ne-abschluss.md` (A1), in der Fassung von 6.2, die du verworfen hast; sie ist kein Beleg.

> S6a: `(raise e)` hat nie einen Wert. `e` ist ein `String`, dann scheitert es mit diesem Text, oder ein `Error`, dann reicht es ihn unverändert weiter.
>
> S6b: Steht hinter `raise` etwas anderes, ist es `E-TYP-09`.

| Programm | Ergebnis |
| --- | --- |
| `(match (catch (if (< 1 2) (raise "leer") 1)) ((Ok v) "ok") ((Err f) f.text))` | "leer" |
| `(match (catch (match (catch (at! [1 2] 5)) ((Ok v) v) ((Err f) (raise f)))) ((Ok v) "ok") ((Err f) f.text))` | "at!" |
| `(+ 1 (raise 3))` | `E-TYP-09@1` |

Fünf Beispiele entschiedener Regeln schreiben `raise` mit einer Zahl oder `try` ohne `:else`, weil das Modell sie noch nicht kannte: [[EACH-37]] und [[COLL-35]] `(raise x)`, [[COLL-51]] `(raise 0)`, [[GPU-18]] `(raise 1.0)` und `(try (div! 1.0 p.uv.x))`. Unter S6b und S8e bekämen sie einen zweiten Befund. Der Bau schreibt dort `(raise "x")` und `(try … :else 0.0)`; der Satz der Regel bleibt.

### P7 Was in einem Fehler steht

**Entschieden.** NE3 Punkt 3: „"Fehler" ist ein eingebauter Record“. F2 in 6.1a: „`catch` und `try` fangen eine Baustelle wie jeden fehlenden Wert (der Fehlerwert sagt "unfertig")“. NE3 Punkt 3 verweist für den Inhalt auf den Entwurf in Abschnitt 4: Art, Text, Ausdruck, Ursache und die Liste dessen, was aussetzt. Das ist nicht entschieden, und für die Meldung hat Abschnitt 9 es ersetzt. `35-speichern` und `39-kalibrierung` lesen `e.text`.

**Empfehlung.** Zwei Felder, mehr nicht. Was im Entwurf sonst noch steht, gehört in die Meldung an den Menschen. Die Zeile zum Beispiel gehört in die Meldung, nicht in den Wert: Stünde sie im Wert, änderte eine Leerzeile weiter oben, was ein Programm rechnet, und ein Swap ohne Änderung wäre keiner mehr.

> S7a: `Error` ist ein eingebauter Record mit den Feldern `text` vom Typ `String` und `unfinished` vom Typ `Bool`; `unfinished` ist wahr, wenn der Wert an einem Loch fehlt, und sonst falsch.
>
> S7b: Scheitert ein Operator der Bibliothek mit `!`, ist `text` sein Name; an einem Loch ist es `"_"`, an der Grenze der Tiefe `"depth"`, an zwei Rastern verschiedener Größe `"size"`.
>
> S7c: Fehlen einem Ausdruck mehrere Werte, gilt der Fehler dessen, der im Text zuerst steht; ein Name zählt dort, wo er benutzt wird.
>
> S7d: Fehlt in einem `for-each` mehreren Elementen das Ergebnis, gilt der Fehler des ersten in der Reihenfolge der Sammlung.

S7b bis S7d müssen feststehen, weil ein Programm den Text anzeigen kann und die Engine dann dasselbe zeigen muss wie das Modell. Bei `|>` ist die Reihenfolge vor und nach dem Umschreiben dieselbe, denn der Wert kommt an die erste Stelle ([[DEFOP-31]]).

| Programm | Ergebnis |
| --- | --- |
| `(match (catch (+ 1 (raise "a") (raise "b"))) ((Ok v) "ok") ((Err f) f.text))` | "a" |
| `(match (catch (let [a (raise "a") b (raise "b")] (+ 0 b a))) ((Ok v) "ok") ((Err f) f.text))` | "b" |
| `(match (catch (for-each [x ["a" "b"]] (+ 0 (raise x)))) ((Ok v) "ok") ((Err f) f.text))` | "a" |
| `(match (catch (tief 1000)) ((Ok v) "ok") ((Err f) f.text))` mit `tief` aus P11 | "depth" |
| `(let [k 0.25] (match (catch (+ (generate (rel k) (fn [p] 1.0)) (generate (rel 0.5) (fn [p] 1.0)))) ((Ok v) "ok") ((Err f) f.text)))` | "size" |
| `(match (catch (+ 1 _)) ((Ok v) false) ((Err f) f.unfinished))` | true |
| `(match (catch (at! [1 2] 5)) ((Ok v) false) ((Err f) f.unfinished))` | false |

### P8 `catch` und `try`

**Entschieden.** 5.2b Regel 7: „Nur `catch` und `try` fangen. `(catch e)` hat immer einen Wert“, und „`(try e :else y)` ist die Umschreibung auf `catch` und `match`: `e` oder, wenn `e` keinen Wert hat, `y`; `y` wird nur dann gerechnet und ist ein Zweig.“ 5.2a zu `(try e :hold start)`: „Der Wert ist `e`, sonst der letzte Wert, den `e` hatte, anfangs `start`.“ Dass beide in einem GPU-Körper `E-GPU-05` sind, sagt [[GPU-18]].

> S8a: `(catch e)` hat immer einen Wert: `(Ok v)`, wenn `e` den Wert `v` hat, und sonst `(Err f)` mit dem Fehler `f`; sein Typ ist `(Result T Error)`.
>
> S8b: `(try e :else y)` steht für `(match (catch e) ((Ok v) v) ((Err _) y))`.
>
> S8c: `(try e :hold start)` steht für `(let [h (match (catch e) ((Ok v) v) ((Err _) (prev h start)))] h)`, mit einem Namen für `h`, der im Programm nicht vorkommt.
>
> S8d: `catch` ist kein Kontext für `(entered?)` und kein Segment der Stelle; `y` ist ein Zweig.
>
> S8e: Ein `catch` ohne genau einen Ausdruck und ein `try` ohne genau einen Ausdruck und danach entweder `:else` oder `:hold` mit ihrem Ausdruck sind `E-FORM-03`.
>
> S8f: Nur `catch` und `try` fangen. (wörtlich, Regel 7)

Das Wort `:hold` ließ 5.2a offen („Wort offen: `:keep` ist vergeben (N7), `hold` passt zu `hold-when` (E14).“); ich empfehle, es zu behalten. Weil `:hold` eine Zelle ist, darf es nicht in einem `fn` und nicht in einem Startwert stehen: Dort melden es die Codes, die für ein `prev` gelten, wie F47 im Fehlerkorpus es erwartet (`E-REIN-01`). Dass `catch` und `try` keine Funktion liefern, sagt [[FN-29]] für jede Form außer `let` und `fn`: `E-FUNKTION-01`.

| Programm | Werte |
| --- | --- |
| `(let [t (+ (prev t 0) 1)] (try (if (= t 3) (raise "x") t) :else 0))` | 1, 2, 0, 4, 5 |
| `(let [t (+ (prev t 0) 1)] (try (if (= t 3) (raise "x") t) :hold 0))` | 1, 2, 2, 4, 5 |
| `(let [t (+ (prev t 0) 1)] (try (if (= t 1) (raise "x") t) :hold 7))` | 7, 2, 3, 4, 5 |
| `(let [t (+ (prev t 0) 1) z (+ (prev z 0) (if (= t 3) (raise "x") 1))] (try z :else 0))` | 1, 2, 0, 3, 4 |
| `(let [t (+ (prev t 0) 1)] (try (if (= t 2) (raise "x") t) :else (let [n (+ (prev n 0) 1)] n)))` | 1, 1, 3, 4, 5 |
| `(try (at! [1 2] 5) :else (at! [1 2] 6))` | _, _, _ |
| `(let [t (+ (prev t 0) 1)] (if (< 1 t) (try (if (entered?) 100 t) :else 0) 0))` | 0, 100, 3, 4, 5 |
| `(let [t (+ (prev t 0) 1)] (try (if (< t 3) t (raise "x")) :else (if (entered?) 100 t)))` | 1, 2, 100, 4, 5 |
| `(let [n (+ (prev n 0) 1)] n)`, nach Tick 2 getauscht gegen `(try (let [n (+ (prev n 0) 1)] n) :else 0)` | 1, 2, 3, 4 |
| `(or-else (if (< 1 2) (raise "x") (Some 1)) 0)` | _, _, _ |
| `(let [f (try (fn [x] x) :else (fn [x] 0))] (f 1))` | `E-FUNKTION-01@1` |
| `(try 1)`, `(try 1 :else 2 :hold 3)`, `(catch)`, `(catch 1 2)` | je `E-FORM-03@1` |

Die Zeile mit `or-else` zeigt S8f: `or-else` ersetzt ein `(None)`, aber keinen Fehler. Dasselbe gilt für jedes `:else` an einem Aggregat ([[COLL-51]]), einer Quelle oder einem Feld. Die vierte Zeile zeigt: Ein `try` fängt auch einen Wert, der weiter oben unter einem Namen fehlt. Ein `try` nimmt nichts zurück, was in ihm schon geschah: In `(try (do (send 1 -> p) (raise "x")) :else (nothing))` wird 1 gesendet (S5d).

### P9 Operatoren dazu

**Entschieden.** NE3 Punkt 7: „`Result` wird mit `match`, `or-else` und `and-then` weitergereicht“. [[LIB-45]] verschiebt `or-else` über `Result` hierher. `last!` steht in NE3 und in `27-bloom`; `at!` bringt das Paket Text und Daten (PR 374), das Scheitern dieses.

> S9a: `(or-else r x)` ist über einem `Result` der Wert in `(Ok v)` und sonst `x`; `x` wird immer gerechnet.
>
> S9b: `(and-then r f)` ist für `(Ok v)` der Wert von `(f v)`, selbst ein `Result` mit demselben Fehlertyp, und für `(Err e)` wieder `(Err e)`; über einer `Option` ebenso mit `(Some x)` und `(None)`.
>
> S9c: `(first! xs)`, `(last! xs)` und `(get! m k)` sind der Wert `x`, wo `first`, `last` und `get` `(Some x)` geben, und scheitern, wo sie `(None)` geben.

| Programm | Ergebnis |
| --- | --- |
| `(or-else (catch (at! [1 2] 5)) 0)` | 0 |
| `(or-else (catch (at! [1 2] 1)) 0)` | 2 |
| `(match (and-then (Some 3) (fn [x] (if (< x 5) (Some (* x 2)) (None)))) ((Some y) y) ((None) 0))` | 6 |
| `(last! [1 2 3])` | 3 |
| `(try (last! (list Int)) :else 0)` | 0 |
| `(first! [1 2 3])`, `(try (first! (list Int)) :else 0)` | 1 und 0 |
| `(get! {"a" 1} "a")`, `(try (get! {"a" 1} "b") :else 0)` (Maps bringt PR 374) | 1 und 0 |
| `(match (and-then (catch (at! [1 2] 1)) (fn [x] (Ok (* x 10)))) ((Ok v) v) ((Err _) -1))` | 20 |
| `(match (and-then (catch (at! [1 2] 5)) (fn [x] (Ok (* x 10)))) ((Ok v) v) ((Err _) -1))` | -1 |

Dass `or-else` und `and-then` damit über zwei Typen gehen, steht unter W5.

### P10 Hinweise von `check`

**Entschieden.** 5.2a, „`check` dazu“, Punkte 1 bis 4, und der Hinweis zu `:hold` an einem `send` für Events. Offen ließ `ne-abschluss.md` Abschnitt 10 zu N19.5, „ob `check` einen Hinweis gibt, wenn ein Muster den Fehlerwert mit `_` fallen lässt“.

> S10a: Kann an einer Stelle etwas scheitern, ein Aufruf (S2a) oder die Verknüpfung zweier Raster, deren Größe erst zur Laufzeit feststeht, und bliebe dann eine Zelle, eine Wirkung, ein Ausgang oder ein Port ohne Wert, gibt `check` dort einen Hinweis und nennt, was ohne Wert bliebe.
>
> S10b: Steht in einem `try` oder `catch` nichts, was scheitern kann, kein Loch, keine Rekursion, keine Größe, die erst zur Laufzeit feststeht, und kein Name, dessen Wert fehlen kann, gibt `check` einen Hinweis.
>
> S10c: Geht der Ersatz eines `try` in einer Island mit `:exact` in eine Zelle, gibt `check` einen Hinweis.
>
> S10d: Geht ein `try` mit `:hold` in ein `send` an einen Port für Events, gibt `check` einen Hinweis.
>
> S10e: Steht ein `raise` vor dem letzten Ausdruck eines Körpers, allein oder als Zweig eines `if` oder `when`, gibt `check` einen Hinweis: Es hält nichts an.

S10e ist neu. Wer aus anderen Sprachen kommt, schreibt `(when kaputt (raise "kaputt"))` vor ein `(send 1 -> p)` und erwartet, dass nichts gesendet wird. Nach S5d wird 1 gesendet, und das `raise` ist folgenlos.

**Rekursion.** `ne-abschluss.md` 6.2 sagt: „`check` nennt je Ausgang, woran er stehen kann“, und zu einem Programm ohne `!` und `raise`: „entweder "kann nur durch einen Defekt stehen", oder die Liste der Stellen“. Zu dieser Liste gehört auch die Grenze der Rekursion. Einen Hinweis an jedem Operator, der sich selbst aufruft, will S10a nicht; fast keiner kommt je an die Grenze, und der Hinweis stünde dann in jedem solchen Programm. Die Rekursion steht in der Liste je Ausgang, und die kommt mit den Ausgängen und dem Preflight („Nicht in diesem Paket“).

Zu N19.5 empfehle ich keinen Hinweis: `19` und `34` schreiben `((Err _) last)`, und wer `_` schreibt, sagt damit, dass er den Fehler fallen lässt. Ob die Runtime zählt, wie oft es geschieht, gehört zu den Meldungen.

| Programm | Hinweis |
| --- | --- |
| `(let [i (+ (prev i 0) 1)] (send (at! [1 2] i) -> p))` | S10a am `at!`: die Wirkung an `p` |
| `(let [x (at! [1 2] 1)] x)` | keiner; der Wert von `main` ist nur ein Blick ([[20-expressions]]) |
| `(let [i (+ (prev i 0) 1)] (send (try (at! [1 2] i) :else 0) -> p))` | keiner |
| `(try (+ 1 2) :else 0)` | S10b |
| `(try _ :else 0)` | keiner |
| `(let [t (+ (prev t 0) 1) z (+ (prev z 0) (at! [1 2] t))] (try z :else 0))` | S10a am `at!`: die Zelle `z`; keiner am `try` |
| `(+ a b)` aus [[RASTER-24]], gesendet an einen Port | S10a am `+`: der Port |
| `(defisland licht :tick 4 :replicate :exact :out [(n Int)] (let [i (+ (prev i 0) 1) s (+ (prev s 0) (try (at! [1 2] i) :else 0))] (send s -> n)))` | S10c am `try` |
| `(defisland a :tick 60 :out [(e (Events Int))] (let [i (+ (prev i 0) 1)] (send (try (at! [1 2] i) :hold 0) -> e)))` | S10d am `try` |
| `(let [t (+ (prev t 0) 1)] (when (< t 3) (raise "x")) (send t -> p) t)` | S10e am `raise`; gesendet wird in jedem Tick |

### P11 Wie tief Rekursion geht

**Entschieden.** [[PURE-46]], [[PURE-47]] und [[PURE-30]]: Die Tiefe ist begrenzt, eine erreichte Grenze ist ein Fehler, „ihre Vorgabe ist großzügig, und die Island kann sie ändern“. Eine Zahl fehlt; das Modell hält deshalb beim fünften Aufruf an (Kasten `depth`), und `g10-quicksort` lässt sich nicht rechnen.

**Empfehlung.** 1000. Das ist gut hundertmal so viel, wie das tiefste Programm im Korpus braucht (`31-daten`, acht Aufrufe), und das Modell kann es rechnen: `(tief 999)` braucht im Wegwerf-Versuch rund sechs Sekunden, zehnmal so tief wäre etwa hundertmal so lang. Wer eine lange Liste durchgeht, nimmt `fold` oder `for-each`; die haben keine Grenze.

> S11: Ohne Angabe an der Island liegt die Grenze der Rekursionstiefe bei 1000 Aufrufen, die ineinander offen sind; der 1001. scheitert.

| Programm mit `(defop tief [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))` | Wert |
| --- | --- |
| `(tief 999)` | 999 |
| `(tief 1000)` | _ |
| `(try (tief 100000) :else -1)` | -1 ([[PURE-29]]) |

Das Wort an der Island kommt mit den anderen Grenzen, wie [[PURE-30]] sagt.

### P12 Wie ein Beispiel „kein Wert“ schreibt

Das betrifft nur das Werkzeug (`area: tooling`, [[ADR-0126]] im Bau). Die Beispiele nennen je Tick einen Wert, `value=1,2,3`; für „keinen“ gibt es kein Zeichen.

> S12a: In `value=` steht `_` für einen Tick, in dem das Programm keinen Wert hat.
>
> S12b: `unfinished=` nennt die Zeilen der Löcher eines Programms und der `match` und `xfade`, denen Fälle fehlen, wie `finding=` die der Befunde; hat ein Programm welche und nennt sein Block sie nicht, ist das ein Fehler von `check`.

Beispiel: ein Block mit `(let [a 1 b (+ a _) c (* a 2)] c)` heißt `fuga clean value=2,2,2 unfinished=1`. Zu jedem der beiden Sätze bekommt `model/selftest.py` einen Defekt, den `check` melden muss (`AGENTS.md` Regel 18): ein `_` in `value=`, wo ein Wert herauskommt, und ein Loch, das `unfinished=` nicht nennt.

### P13 Eine neue Zusage

> ZS-31 (Vorschlag): Für jeden Ausdruck `p`, der weder Definition noch Deklaration ist, keine Funktion liefert, dessen Typ feststeht und der weder selbst noch über etwas, das er aufruft, `random` oder `new-id` aufruft, gibt `(match (catch p) ((Ok v) v) ((Err f) (raise f)))` in jedem Tick denselben Wert oder keinen wie `p`.

Fangen und unverändert Weiterreichen ist also dasselbe wie nichts zu tun: `(let [t (+ (prev t 0) 1) p (if (= t 2) (raise "x") t)] p)` gibt 1, _, 3, 4, und mit der Hülle um das `if` ebenso. Ein `p`, dessen Typ nichts festlegt, wie ein `_` allein, nimmt der Satz aus, weil `(raise f)` dort nach W4 `E-TYP-01` ist. Das prüft `catch`, `raise`, S5 und S7 auf einmal über die kleinen Programme. Die Befunde nimmt der Satz nicht auf: S10b gibt an der Hülle einen Hinweis, den `p` nicht hat, und Hinweise zählen bei den Gesetzen nicht.
## Nicht in diesem Paket

- **Wann ein Swap ein unfertiges Programm annimmt**, was ein Übersetzungsfehler im Graph tut und was in `:show` gilt (`ne-abschluss.md` 6.1a F1, F3 bis F10; [[MATCH-08]]). Das Modell kennt keine Modi. Es rechnet mit diesem Paket ein Programm mit Löchern; ob es laufen darf, ist eine andere Frage.
- **Die Liste je Ausgang**, woran er stehen kann, und ihre Warnung im Preflight (`ne-abschluss.md` 6.2, Punkt 2 der Entscheidung): Sie kommt mit den Ausgängen und den Modi. S10a nennt dieselben Stellen am Ort, bis auf die Rekursion (P10).
- **Events, die ankommen, während etwas ohne Wert ist**: Ob sie gefangen oder nachgeholt werden, gehört NG (P5, `fold` über Events).
- **Meldungen zur Laufzeit** (`(port system errors)`, das Pult, der Zähler gefangener Fehler, ob ein `try` seine Warnung unterdrückt) und der Rückfall nach einem Fehler (NE5). Der Kasten `warnings` bleibt. 5.2b Regel 9, was „ungefangen“ heißt, benutzt hier nur S10a.
- **`_` in Feldern von Geräten**, was ein Ausgang oder ein Gerät ohne Wert zeigt oder sendet, und `:fallback`: Paket „Geräte und Ausgänge“.
- **Eine Region, die nach einem anhaltenden Fehler von selbst neu beginnt** (`ne-abschluss.md` 6.2 Teil B): Mit `catch`, `prev` und `reset-when` geht es; eine Kurzform kommt später.
- **Weitere Namen mit `!`** (`div!`, `mod!`, Fließkomma nach `Int`), `parse-json` und `oks` über Events: Kein Programm braucht sie heute.
- **Defekte** (nativer Code, GPU) und die **Größengrenze** eines Werts: Sie folgen denselben Regeln, sobald das Modell sie kennt.
- **`:hold` an Klang**: Der Hinweis dazu kommt mit dem Klang.

## Was der Bau ändert

- Neues Kapitel `88-failure` mit den Sätzen oben als Regeln; die Kästen `holes`, `failure`, `missing-value-entry` und `depth` fallen weg, aus `library` fallen `raise`, `catch`, `try`, `Result`, `Ok`, `Err`, `Error`, `first!`, `last!`, `get!`, `oks` und `and-then`. Ihre Beispiele halten heute an und bekommen ein Ergebnis in [[ENUM-04]], [[REC-11]], [[EFFECT-12]], [[COLL-35]], [[COLL-51]], [[MATCH-06]], [[MATCH-07]], [[FADE-12]], [[TYPE-06]], [[TYPE-07]], [[PREV-05]], [[PREV-06]], [[LET-09]], [[LET-15]], [[FN-02]], [[FN-24]], [[PORT-31]], [[DEFOP-38]], [[PURE-02]], [[PURE-25]], [[PURE-29]] bis [[PURE-32]], [[PURE-46]], [[PURE-47]], [[GPU-18]] bis [[GPU-20]], [[RASTER-23]], [[RASTER-24]], [[RASTER-35]] und [[RASTER-57]], dazu in den Kapiteln [[20-expressions]], [[53-purity]], [[58-match]] und [[63-transitions]]; wo dort noch ein anderer Kasten steht, bleibt der. [[EACH-17]] und [[EACH-35]] bis [[EACH-38]] und [[INCR-25]] bekommen neue Beispiele, weil ihre heutigen an Geräten oder nativen Operatoren anhalten, die dieses Paket nicht bringt.
- Im Modell muss jede Form, die mehrere Argumente rechnet, alle rechnen, bevor sie wegen eines fehlenden aufgibt: Sonst liefe in `(+ (raise "x") (zaehler))` der Zähler nicht weiter.
- Der Bau beginnt nach PR 374 (`at!`, Paare) und nach PR 366 (Befunde bei mehreren Fehlern), auf deren Stand er aufsetzt.
- Vorgemerkte Nummern: ADR-0125 für die Entscheidung, ADR-0126 für P12, NR-165 bis NR-174 für Fragen, die der Bau findet, Hinweise ab der nächsten freien Nummer.

## Karten

Noch keine gestellt. Die Antworten stehen, sobald sie da sind, im Text des Pull Requests und in einem Nachtrag hier.

## Nachtrag vom 22.12.2026, 19:26 UTC: Antwort auf Karte 1

Die beiden Karten gingen am 22.12.2026 um 19:24 UTC an Johannes, zum Stand des Dokuments bei 61c3039.

**Karte 1 (P1).** Frage: „Schreibt man bei Result (Wert oder Fehler) auch den Typ des Fehlers hin?“ Johannes hat um 19:26:53 UTC „A: Nur, wenn man will“ gewählt, die Empfehlung. Damit gelten für den Bau S1a, S1b und S1c, wie sie unter P1 stehen: `(Result Wetter)` heißt `(Result Wetter Error)`, eigene Gründe stehen als zweiter Typ dabei, `(Result Wetter Grund)`. Auf der Karte stand nur der Name des Typs; S1c, der Typ des Fehlers bei einem Wert wie `(Ok 1)`, folgt daraus und war nicht einzeln genannt.

## Nachtrag vom 22.12.2026, 19:27 UTC: Antwort auf Karte 2

**Karte 2 (P2).** Frage: „Braucht ein eigener Operator ein ! im Namen, wenn darin etwas scheitern kann?“ Johannes hat um 19:27:10 UTC „A: Nein“ gewählt, die Empfehlung. Damit gelten für den Bau S2a, S2b und S2c, wie sie unter P2 stehen: `bloom` heißt `bloom`, und `check` zeigt an ihm, dass er scheitern kann und woran. Auf der Karte standen nur der Name und die Anzeige; wann ein Aufruf scheitern kann (S2a) und wie die Bibliothek ihre Namen schreibt (S2c), war nicht einzeln genannt.

Damit sind beide Karten beantwortet. Die übrigen Punkte, W1 bis W6 und P3 bis P13, entscheidet der Merge des Pull Requests.

## Nachtrag vom 22.12.2026, 20:03 UTC: P14, was ein Ausgang ohne Wert zeigt (`:fallback`)

**Woher.** Dieses Dokument gab `:fallback` an „Geräte und Ausgänge“ (PR 403), und jenes gab es an dieses. Es kommt hierher, weil es zu den Fehlern gehört. Diese Einteilung ist von Claude, nicht von dir. Unter „Nicht in diesem Paket“ gilt der Punkt über Geräte damit nur noch für `_` in Feldern von Geräten und für das, was ein Gerät ohne `:fallback` tut; das zweite steht in PR 403 (dort N63, N64, N69 und N88).

**Keine Karte.** Kein Programm des Korpus, keines der Szenarien und keines der zwanzig Programme aus PR 395 schreibt `:fallback` ([[ADR-0079]] Satz 1 und 4). Entschieden hast du die Sache am 02.12.2026 in `ne-abschluss.md` 6.3; offen sind nur Schreibweisen und zwei Zahlen. Sie entscheidet dein Merge, und willst du zu einer eine Karte, bekommst du sie (Satz 5).

**Entschieden (6.3).**

- „Eine Regel für jede Ursache. Es zählt nur, seit wann der Ausgang kein neues Bild bekommen hat.“ (Punkt 1)
- „`:fallback` am Ausgang (in der Venue) ist eine Kette aus Schritten mit Dauer: `:last-frame t`, `(still datei)`, `:black`; der letzte Schritt gilt ohne Ende. Übergänge blenden (Vorgabe eine halbe Sekunde). Die Kette gilt in `:rehearsal`, `:show` und `:installation` gleich; in `:develop` hält der Ausgang immer, damit beim Patchen kein Notbild aufspringt.“ (Punkt 3)
- „die Vorgabe dort ist also die Kette `[:last-frame 30.0 :black]`“ (Punkt 2, von `:installation`)
- „Kommt wieder ein Bild, blendet der Ausgang zurück (W9), kein harter Schnitt.“ (Punkt 4)
- „Andere Senken tragen dasselbe Wort `:fallback` an ihrer Deklaration.“ (Punkt 7) Offen blieb dazu die „Schreibweise der Kette an Geräten“.

**So steht es im Programm.**

```fuga
(Venue Foyer
  (Output wand :display 1
    :fallback [:last-frame 2.0 (still "pause.png") :black]))

(DmxOut buehne :universe 0
  :in [(nebel    Float :at 40 :fallback [:hold 2.0 (value 0.0)])
       (notlicht Float :at 41 :fallback [:hold 5.0 (value 1.0)])])
```

Bekommt die Wand kein neues Bild, steht zwei Sekunden lang das letzte, dann blendet `pause.png` ein. Fehlt die Datei, wird die Wand schwarz. Der Nebel geht nach zwei Sekunden aus, das Notlicht nach fünf Sekunden an.

**Sätze.**

> S14a: `:fallback` steht an einem `Output` in der `Venue` oder an einem Eintrag unter `:in` eines Geräts der Art `DmxOut`; dahinter steht eine Kette, ein Vektor aus mindestens einem Schritt.
>
> S14b: Ein Schritt eines `Output` ist `:last-frame`, `(still datei)` oder `:black`, ein Schritt eines Eintrags `:hold` oder `(value x)`.
>
> S14c: Hinter einem Schritt darf seine Dauer in Sekunden stehen, eine Zahl über 0; ohne sie gilt er ohne Ende.
>
> S14d: Es zählt nur, seit wann der Ausgang kein neues Bild oder der Eintrag keinen neuen Wert bekommen hat, gleich aus welchem Grund.
>
> S14e: Gab es noch kein Bild, ist `:last-frame` schwarz, und gab es noch keinen Wert, ist `:hold` aus (0, bei `Color` schwarz).
>
> S14f: Lässt sich die Datei eines `(still datei)` nicht zeigen, gilt an seiner Stelle der nächste Schritt, und nach dem letzten Schwarz.
>
> S14g: Von einem Schritt zum nächsten blendet ein `Output` eine halbe Sekunde; ein Eintrag springt.
>
> S14h: Kommt wieder ein Bild, blendet der `Output` zurück, so lange, wie er ohne Bild war, höchstens eine halbe Sekunde.
>
> S14i: In `:develop` hält ein `Output` immer sein letztes Bild; in `:installation` gilt ohne Angabe `[:last-frame 30.0 :black]`.
>
> S14j: Die Kette eines Eintrags gilt in jedem Modus.
>
> S14k: `x` in `(value x)` hat den Typ des Eintrags, bei `:count` den einer Lampe, und ist umgebungsfrei wie ein `:init` im Kopf einer Island ([[PORT-22]]).
>
> S14l: Steht hinter `:fallback` etwas anderes, ist es `E-GERAET-02`.
>
> S14m: Sendet eine Island an ein Gerät der Art `MidiOut` und rechnet sie eine Sekunde lang nicht, oder fehlt ihrem `send` so lange der Wert, endet dort jede gehaltene Note.

| Kette | nach 1 s | nach 10 s | nach 60 s |
| --- | --- | --- | --- |
| `[:last-frame 2.0 (still "pause.png")]` | letztes Bild | `pause.png` | `pause.png` |
| `[:last-frame 2.0 (still "pause.png") 30.0 :black]` | letztes Bild | `pause.png` | schwarz |
| `[:last-frame 2.0 (still "pause.png") :black]`, die Datei fehlt | letztes Bild | schwarz | schwarz |
| keine, in `:show` | letztes Bild | letztes Bild | letztes Bild |
| keine, in `:installation` | letztes Bild | letztes Bild | schwarz |
| `[:last-frame 2.0 :black]`, in `:develop` | letztes Bild | letztes Bild | letztes Bild |
| `[:hold 2.0 (value 0.0)]` am Nebel, in jedem Modus | letzter Wert | 0.0 | 0.0 |

| Was dasteht | Befund |
| --- | --- |
| `:fallback []`, `:fallback :black`, `[:last-frame -1.0 :black]`, `[(still 3)]`, `[:hold 2.0]` an einem `Output` | je `E-GERAET-02` |
| `(nebel Float :at 40 :fallback [:hold 2.0 (value (rgb 1.0 0.0 0.0))])` | `E-TYP-09` |
| `(nebel Float :at 40 :fallback [:hold 2.0 (value (control dunst))])` | `E-FREI-01` |

**Was davon neu ist und warum.**

- **Die Dauer hinter jedem Schritt (S14c, S14f).** In 6.3 steht eine Dauer nur bei `:last-frame`. `[:last-frame 2.0 (still "notbild.png") :black]` aus v0.2 lässt offen, wann das Schwarz kommt. Unter S14f kommt es, wenn das Standbild nicht zu zeigen ist. So liest es auch Punkt 9: Nach einem Absturz zeigt der Fallback-Prozess „das Standbild oder Schwarz aus der Kette“.
- **`:hold` und `(value x)` an einer Lampe (S14b).** 6.3 skizziert `[(hold 5.0) (scene notlicht)]` mit „Schreibweise offen“. Eine Szene kennt erst die Show-Engine; ein Wert genügt für Nebel und Notlicht. Die Angabe steht am Eintrag und nicht am Gerät, weil der sichere Wert je Lampe ein anderer ist.
- **Das Zurückblenden (S14h).** Eine feste halbe Sekunde legte nach jedem Fehler von einem Tick das alte Bild über das laufende. So lange, wie das Bild fehlte, ist nach einem Tick nicht zu sehen und nach einem langen Ausfall weich.
- **Eine halbe Sekunde auch in `:installation` (S14g, S14i).** Punkt 2 sagt „blendet dann langsam nach Schwarz“, nennt die Vorgabe aber eine Kette, und für deren Übergänge sagt Punkt 3 eine halbe Sekunde. Ich nehme die Zahl. Die 30 Sekunden sind in 6.3 vorläufig und bleiben es.
- **Die Lampe auch in `:develop` (S14j).** 6.3 nimmt `:develop` aus, „damit beim Patchen kein Notbild aufspringt“. An einer Nebelmaschine wäre Halten dort so falsch wie in der Show.
- **Eine Sekunde für MIDI-Noten (S14m).** 6.3 sagt „nach kurzer Zeit "alle Noten aus"“ und nennt keine Zahl.

**Zusagen.** Das Programm sieht nicht, was die Kette tut; kein Wert und keine Wirkung eines Ticks hängt an ihr. [[ZS-10]] und die Gesetze berührt sie nicht.

**Nicht dabei.** Die Ausgangsstufe von Hand (Punkt 5), der Prozess für den Absturz (Punkte 8 und 9), der Hinweis zu den Zeiten der Leiter (Punkt 10), die Hinweise im Preflight (Punkte 11 b und 12), eine Form für unabhängige Ebenen und ein Film als Schritt (NK). Eine Ebene einzeln fangen kann man mit P8: `(over hintergrund (try funken :else leer))`. Laser, Motoren und andere gefährliche Geräte müssen nach Punkt 7 einen sicheren Zustand nennen; das kommt mit diesen Arten. Was an einem DMX-Kanal hängt, kann `check` nicht wissen; dort musst du die Kette selbst hinschreiben. An den übrigen Arten hält das Modell an `:fallback` weiter an.

**Bau.** Mit dem Thread von PR 403 ist abgestimmt, wo die Angabe steht: Sein Bau nimmt `:fallback` an beiden Stellen an und hält dort an einem eigenen Kasten, `fallback`; diesen füllt P14. P14 baut auf den Regeln aus PR 403 auf, also auf `Output`, `DmxOut` und `MidiOut`. Dieser Pull Request geht deshalb erst nach PR 366, PR 374 und PR 403 auf `main`. Welcher Schritt wann gilt, rechnet das Modell mit einer kleinen Funktion aus Kette, Sekunden und Modus; das Blenden selbst ist Sache des Hosts und steht nur als Satz da.

## Nachtrag vom 24.12.2026, 00:10 UTC: Was der Bau anders macht

Gebaut ist auf dem Stand von PR 537, der die Pakete Text und Daten (374), Geräte (403), Dateien (423) und Abläufe (431) schon hat. Die Regeln heißen `FAIL-01` bis `FAIL-41`, `HOLE-01` bis `HOLE-04` und `FALLBACK-01` bis `FALLBACK-13`, die Hinweise aus S10a bis S10e `W-HINWEIS-30` bis `W-HINWEIS-34`. Welcher Satz welche Regel ist, steht in [[ADR-0125]].

**Vier Sätze kommen dazu.** Der Bau brauchte sie, und kein entschiedener Text sagt sie.

> S15a: Müssen zwei Stellen denselben Typ haben und steht an der einen ein Loch, wird dort der Typ der anderen erwartet, am Startwert eines `prev` der Typ dessen, was es schreibt.
>
> S15b: Steht ein Ablauf vor einem Loch, paart ein Swap das Loch zuerst mit dem Schritt an seiner Stelle, gleich welcher Art er ist, wenn vor ihm in beiden Fassungen dasselbe steht; sonst gilt für das Loch, was [[STEP-34]] für einen Warteschritt sagt.
>
> S15c: Fehlt in einem Tick der Wert von `c` oder die Zeit eines Warteschritts, endet er in diesem Tick dadurch nicht.
>
> S15d: Kommt ein Ablauf an einem `repeat` an und fehlt die Zahl hinter `:times`, gilt, was an einer Bedingung gilt.

| Programm | Werte, Wirkungen oder Befund |
| --- | --- |
| `(size-of (if true 1 _))` | `E-TYP-09`, denn das `if` ist ein `Int`; ohne S15a sagte der Prüfer nichts, und der Lauf bräche ab |
| `(sequence (send 1 -> p) _)`, nach zwei Ticks getauscht gegen `(sequence (send 1 -> p) (send 3 -> p) _)` | `1->p`, nichts, `3->p`: Wer vor dem Loch weiterschreibt, sieht es sofort |
| `(let [n (+ (prev n -1) 1)] (sequence (wait-for (if (< n 3) _ (> n 3))) (send 1 -> p)))` | nichts, nichts, nichts, nichts, `1->p` |
| `(let [n (+ (prev n -1) 1)] (sequence (repeat :times (if (< n 2) _ 2) (stay n :for 0.02)) (stay 8)))` | _, _, 2, 3, 8, 8 |

S15b geht an einem Loch [[STEP-34]] und [[STEP-42]] vor: Dort zählt der Text vor der Stelle, und ein Schritt findet nur einen derselben Art. Nach dem Text wäre im zweiten Programm das alte Loch das neue, und die 3 käme nie.

**Sieben Sätze sind anders gefasst**, sechs davon nur, damit jeder für sich steht:

- S5b beginnt mit „Ein Ausdruck“ statt „Er“, S5c mit „Fehlt einem Operator in einem Tick ein Argument“ statt „Fehlt eines“, S5f mit „Fehlt einer Form ihre Bedingung“ statt „Fehlt sie“ und S5h mit „Fehlt einem `send` sein Wert, behält ein Wert-Port …, und ein Event-Port“. S5d nennt FAIL-02 statt „Regel 1“, S10a FAIL-34 statt „S2a“.
- S7b nennt noch `"blend"`. Seit PR 374 scheitert ein `draw`, dessen Art zu mischen erst im Lauf feststeht und die es nicht gibt ([[DRAW-96]]); der Fehler braucht einen Text.

**S11 wird keine neue Regel.** [[PURE-59]] sagt seit [[ADR-0129]] dasselbe.

**Zwei Beispiele stehen anders da.** In `(filter (fn [x] (< x a)) (list Int))` (P5) war die Folge der Argumente falsch; es heißt `(filter (list Int) (fn [x] (< x a)))`, und der Wert fehlt wie beschrieben. `(let [x (raise "kaputt")] …)` aus [[EFFECT-12]] steht wie unter W4 gesagt mit `(+ 0 (raise "kaputt"))` da.

**Ein Kasten bleibt.** `holes` steht weiter für ein Loch in einer Deklaration, etwa `(Control c :default _)`, und `device-entries` für ein Gerät, dessen Einträge noch fehlen. Dieses Dokument gibt beides an „Geräte und Ausgänge“, jenes gab es hierher; kein Satz sagt es, und das Modell hält dort an.

**Wie der Bau einzelne Sätze liest.** Was hier steht, folgt für mich aus den Sätzen, aber keiner sagt es wörtlich.

1. Ein `raise` neben einer Zahl hat den Typ der Zahl. Neben einem Vektor steht der Typ nicht fest, denn auch eine Zahl passte; das ist `E-TYP-01` (W4).
2. `Error` hat `=` erst, wenn das Programm `(derive Eq Error)` schreibt, wie jeder Record ([[IFACE-01]]). `(= (Ok 1) (Ok 1))` ist deshalb `E-TYP-12`.
3. `Result`, `Error`, `Ok` und `Err` sind eingebaut; wer einen eigenen Typ oder Fall so nennt, bekommt `E-NAME-02` ([[MOD-31]]). Eine Datei gibt in `(Err …)` jetzt einen `Error` statt eines Texts ([[FILE-46]]), und den Fehlertyp darf man dort mitschreiben, wenn es `Error` ist.
4. Fehlt einem `every` die Bedingung, zählt die Zeit seit dem letzten Lauf weiter ([[EVERY-07]]).
5. Ein Loch in einem GPU-Körper gilt für den ganzen Aufruf, auch wenn kein Texel es erreicht; das sagt [[GPU-20]] schon.
6. Ein `match` über einem `Float` mit Mustern eines Enums steht auch in der Liste der unfertigen Stellen.
7. Eine Handlung, der im Inneren ihres Körpers ein Loch einen Wert nimmt, wartet als Ganze; nichts von ihr geschieht vorher ([[STEP-31]]).
8. Zustand in einer Bedingung, die ein Ablauf im nächsten Tick wieder fragt, beginnt dabei jedes Mal neu ([[STEP-18]], [[STEP-30]]).
9. Legt ein Swap ein `try … :hold` um ein anderes, hält das Modell an [[NR-124]] an, wie bei `hold-when`; Regel S8c macht beide gleich.
10. Zu den Hinweisen: In einem `defop` zählt für `W-HINWEIS-30` nur, was sein Körper selbst hält; was sein Ergebnis angeht, zählt der Aufruf. An einem `fold` mit einer Funktion, die scheitern kann, steht der Hinweis am `fold`. `W-HINWEIS-31` schweigt, sobald irgendetwas in dem `try` scheitern kann, auch wenn es darin schon gefangen wird. Der Ersatz eines `try … :hold` in seiner eigenen Zelle bekommt keinen `W-HINWEIS-32`. Zwei Raster haben für den Prüfer dieselbe Größe, wenn der Text es zeigt, auch durch Namen, Aufrufe und ein `prev` hindurch.
11. Eine Kette `:fallback` zählt vom Beginn der Show an, wenn noch nie etwas kam; an einem Kanal, für den es eine gibt, geht sie [[DEVICE-69]] und [[DEVICE-88]] vor, die ohne Kette gelten. Ihr letzter Schritt gilt ohne Ende, auch wenn eine Dauer dahinter steht. S14g, S14h und S14m sind Sätze für den Host; im Modell haben sie keinen Code.
12. `check` und `run` zeigen neben den Befunden, was unfertig ist und welcher `defop` scheitern kann (S4b, S2a), und ebenso der Dienst für Sprachmodelle ([[ADR-0120]]). Damit der Treiber der kleinen Programme bis zur Grenze der Rekursion kommt, rechnet er mit fünf Aufrufen statt 1000.
13. Legt ein Swap ein `repeat :times` um den laufenden Schritt und fehlt die Zahl, geht die laufende Runde weiter, und die Zahl wird in jedem Tick wieder gefragt; kommt sie bis zum Ende der Runde nicht, geht der Ablauf dahinter weiter ([[STEP-44]], [[STEP-58]]).

## Nachtrag vom 24.12.2026, 01:20 UTC: Was viele veränderte Programme gezeigt haben

In rund 25 000 Programmen aus den Beispielen der Spezifikation hat der Bau je einen Ausdruck durch ein Loch oder ein `raise` ersetzt. Wo der Prüfer dann einen Fehler meldete, den das Loch nur nach sich zog, oder das Modell abbrach, ist das behoben. Kein Satz ändert sich. Was hier steht, folgt für mich aus den Sätzen, aber keiner sagt es wörtlich; die Zählung geht weiter.

14. Ersetzt man in einem laufenden Programm etwas durch ein Loch, bleibt der Stand eines Namens, den ein `prev` liest. Den Typ der Zelle sagt der Startwert allein ([[PREV-07]]), und der neue Wert fehlt nur ([[FAIL-07]]). Füllt man das Loch, geht es von dort weiter:

| Programm | Werte |
| --- | --- |
| `(let [x (+ (prev x 0) 1)] x)`, nach zwei Ticks getauscht gegen `(let [x (+ (prev x 0) _)] x)`, nach vier gegen `(let [x (+ (prev x 0) 10)] x)` | 1, 2, _, _, 12, 22 |

    Ebenso bei einem `send`, dessen Wert zum Loch wird, während Nachrichten unterwegs sind: Der Typ des Ports ist der, den das `:init` des Lesers sagt, und was unterwegs ist, kommt an ([[SWAP-11]]).
15. Hält eine Zelle etwas, dessen Typ kein Startwert sagt, etwa die eines `every-when`, und steht dort nach dem Swap ein Loch, hält das Modell am Kasten `shapes` an. `ne-abschluss.md` 6.1a F4 sagt, dass sie einfriert; das gehört zu der Frage, wann ein Swap ein unfertiges Programm annimmt, die dieses Dokument unter „Nicht in diesem Paket“ nennt.
16. Welche Instanz einer Methode gilt, sagt der Typ ihres Arguments. Lässt ein Loch ihn offen, hat der Aufruf keinen Wert, und dass eine Instanz fehlt, ist kein Befund ([[HOLE-01]]).
17. Verlangt eine Form eine Zahl, einen Text oder einen Typ, der im Programm steht, ist dort kein Ausdruck gemeint und ein Loch deshalb ein Fehler wie jeder andere Ausdruck: `(every _ e)`, `:phase _`, `(format _ x)`, `(pool _ :capacity 4)`, `:delay _`.
18. Ein Name, dessen Typ nichts festlegt, bekommt `E-TYP-01`, auch wenn daneben ein Loch steht, in dem man ihn brauchen will: `(let [xs []] _)`. Das ist [[TYPE-13]] wörtlich; `(list Int)` statt `[]` hilft.
19. Scheitert der `:default` eines `Control`, liest der Leser nichts, bis der Fader sich bewegt; ein `:init` am Leser gilt trotzdem ([[PORT-29]]). Fehlt `:slew` der Wert, von dem es ausgeht, oder eine seiner Angaben, sendet `show` nichts ([[SRC-24]]).
20. Setzt ein Swap neben den laufenden Schritt eines Ablaufs einen Teil mit einem Loch, wartet der Ablauf auch dort ([[STEP-55]]). Füllt er ein Loch mit einer Gruppe, in die er den anderen laufenden Schritt mit hineinzieht, ist die Stelle verloren ([[STEP-52]]).
21. Eine Vorgabe eines Parameters zählt für „kann scheitern“ zu einem Aufruf nur, wenn er sie braucht ([[FAIL-34]]), und für das, was an einen Parameter `_` geht, gibt es keinen Hinweis.
22. `(raise "x")` in einem GPU-Körper bekommt zwei Meldungen, eine für das `raise` und eine für den Text ([[GPU-18]], [[GPU-41]]). Beide Sätze sagen es so.

## Nachtrag vom 24.12.2026, 01:55 UTC: In welchem Modul die Namen liegen

Ein Satz kommt dazu, den jedes Paket der Bibliothek hat und dieses vergessen hatte. Wo `or-else` liegt, sagt schon [[LIB-02]]:

> S15e: `raise`, `oks`, `and-then`, `first!`, `last!` und `get!` liegen in `core`; `Result`, `Ok`, `Err`, `Error`, `catch` und `try` sind eingebaut und liegen in keinem Modul.

| Programm | Ergebnis |
| --- | --- |
| `(use core :as c)`, `(c/last! [1 2])` | 2 |
| `(use core :as c)`, `(c/catch 1)` | `E-NAME-07` |

Dazu zwei Lesarten; die Zählung geht weiter:

23. Weiß der Prüfer den Typ eines Arguments nicht, sagen ihn die anderen, gleich in welcher Folge sie stehen ([[TYPE-34]]). Das gilt auch, wo kein Loch steht, sondern ein Name, den erst eine spätere Bibliothek kennt. Deshalb sieht er in `korpus/14-kamera.fuga` jetzt einen Fehler, den die Datei schon hatte: `(at past 29)` in Zeile 18 ist ein `(Option …)` ([[DATA-26]]), und `(mix keyed old …)` in Zeile 19 damit kein Bild für einen Ausgang ([[DEVICE-67]]), `E-TYP-09`. `(at! past 29)` hilft.
24. Ein Zahlliteral, dessen Typ nur das Loch sagen könnte, ist ein `Int` ([[TYPE-04]]). Deshalb ist `(+ 3000000000 _)` `E-TYP-09`, bis dort ein `Float` steht oder jemand `3000000000.0` schreibt.

## Nachtrag vom 24.12.2026, 02:08 UTC: Ein Loch hinter `wait-for` mit einer Frist

Eine zweite Runde mit noch einmal so vielen veränderten Programmen hat zwei Fehler des Modells gezeigt, die behoben sind, und eine Lesart; die Zählung geht weiter. Kein Satz ändert sich.

25. Mit `:timeout` antwortet ein `wait-for` mit einem `Bool` oder einer `Option`, je nachdem, worauf es wartet ([[STEP-14]]). Steht dort ein Loch, sagt der Gebrauch der Antwort, welches von beiden sie ist; läuft die Frist ab, ist sie `false` oder `(None)` ([[STEP-57]]):

| Programm | Wirkung an `p` |
| --- | --- |
| `(sequence (if (wait-for _ :timeout 0.02) (send 1 -> p) (send 2 -> p)))` | 2, sobald die Frist um ist |
| `(sequence (let [e (wait-for _ :timeout 0.02)] (match e ((Some x) (send x -> p)) ((None) (send 0 -> p)))))` | 0, sobald die Frist um ist |

## Nachtrag vom 24.12.2026, 03:05 UTC: Was die Prüfung des Baus geändert hat

Eine Prüfung mit frischem Kontext hat den Bau gegen die Sätze gehalten (16 Einwände, 11 davon zwingend). Ein Satz kommt dazu, eine Lesart fällt weg, eine Frage bleibt offen, und zwei Stellen waren falsch dargestellt.

**Ein Loch, wo eine Zahl im Programm stehen muss: ein Satz statt Lesart 17.** Lesart 17 sagte, in `(every _ e)` sei das Loch ein Fehler. Das widerspricht dem entschiedenen Text: „Ein Loch … ist … kein Fehler“ (`kern.md` 2 Nr. 13), und F3 in `ne-abschluss.md` 6.1a sagt, was dort gilt: „Steht die Baustelle, wo die Struktur von ihr abhängt (Größe, Takt, Typ; …), ist das Kleinste, das sich noch übersetzen lässt, entsprechend größer: der Aufruf, …; ihre Zellen frieren dann ein“. Lesart 17 gilt nicht mehr. Dafür kommt ein Satz dazu:

> S4e: Steht ein Loch, wo eine Form eine Zahl, einen Text oder einen Typ im Programm verlangt, ist der ganze Aufruf unfertig: Er hat keinen Wert, und nichts in ihm läuft.

| Programm | Ergebnis |
| --- | --- |
| `(every _ 1)`, `(format _ 0.5)`, `(pool _ :capacity 4)`, `(pulse-every 2 :phase _)` | kein Wert, unfertig, kein Fehler |
| `(+ _ (do (send 1 -> p) 2))` | kein Wert; an `p` geht in jedem Tick eine 1 |
| `(history (do (send 1 -> p) 2) :depth _)` | kein Wert; an `p` geht nichts |
| `(let [n (every 2 (+ (prev n 0) 1))] n)`, nach zwei Ticks getauscht gegen `(every _ …)`, nach vier zurück | 1, 1, _, _, 2, 2 |
| `(let [n 2] (every n 1))` | `E-FORM-03`, wie bisher |

**Ein Loch in einer Deklaration.** Nachtrag 4 schrieb: „kein Satz sagt es“. Das stimmt nicht. G5 in `ne-abschluss.md` 6.1b sagt es: „Fehlt eine Angabe, die nur den Host betrifft (Adresse, Port, Pfad, Name der Quelle), ist das Gerät "nicht eingerichtet": Es wird nicht geöffnet, und für das Programm ist es ein Gerät, das nicht da ist … Fehlt eine Angabe, die den Typ bestimmt …, ist die Deklaration eine Baustelle; was sie liest, wartet, ohne Folgefehler“. Das Modell rechnet das noch nicht; es gehört in ein eigenes Issue. Neu ist, dass es jedes Loch in einer Deklaration als unfertig führt, an ihm keinen Fehler meldet und dann am Kasten `holes` anhält, auch in `(OscIn s :port _ …)`, an einem Eintrag, an einem Typ und hinter `:fallback`. Vorher fehlte es an manchen Stellen in der Liste, und an anderen war es ein Fehler.

**Eine offene Frage.** Was leuchtet eine Lampe, wenn `x` in ihrem `(value x)` selbst keinen Wert hat, etwa in `[:hold 2.0 (value (at! [1.0] 3))]`? Kein Satz sagt es. Das steht als [[NR-165]]; das Modell hält dort an. Was das Programm rechnet, hängt nicht daran.

**Wo P14 vom entschiedenen Text abweicht.** Nachtrag 3 nannte das unter „Was davon neu ist und warum“, aber nicht als Ausnahme. Es sind zwei:

- `ne-abschluss.md` 6.3 Punkt 3: „in `:develop` hält der Ausgang immer, damit beim Patchen kein Notbild aufspringt“, und Punkt 7: „Andere Senken tragen dasselbe Wort `:fallback`“. Nach S14j gilt die Kette einer Lampe auch in `:develop`. Nur der `Output` hält dort.
- Punkt 3: „Übergänge blenden (Vorgabe eine halbe Sekunde)“. Nach S14g springt eine Lampe von einem Schritt zum nächsten.

Dazu drei Zahlen und Fristen, die 6.3 offen lässt oder weicher sagt: Die halbe Sekunde gilt auch in `:installation`, wo Punkt 2 „langsam nach Schwarz“ sagt (S14g, S14i). Zurück blendet ein `Output` so lange, wie das Bild fehlte, höchstens eine halbe Sekunde (S14h). Für Noten ist die „kurze Zeit“ eine Sekunde (S14m).

**Lesarten; die Zählung geht weiter.**

26. Ein Schritt `_` in einer Kette ist ein Aufruf, dessen Operator fehlt: `(|> x _ (* 3))` rechnet `x` und hat keinen Wert ([[HOLE-03]]).
27. Ist der Körper eines `for-each` ein Loch, kann es noch eine Wirkung werden. Vor dem letzten Ausdruck eines Körpers ist `(for-each [x xs] _)` deshalb kein Fehler ([[TYPE-07]]).
28. Ein `:init` eines Ports, eines Eingangs oder eines Geräts und der `:default` eines `Control` können scheitern; dann bleibt der Port ohne Wert, und der Hinweis `W-HINWEIS-30` steht an der Deklaration ([[FAIL-37]]). Ein `try` um den Leser hat dann etwas zu fangen, und `W-HINWEIS-31` schweigt ([[FAIL-38]]).
29. S15b meint einen Schritt, der selbst `_` ist. Fehlt nur der Wert einer Handlung, wie in `(send _ -> p)`, findet der Swap sie wie jede andere über ihren Text ([[STEP-56]]).

Behoben, ohne dass ein Satz sich ändert: Ein eigener Typ namens `Result`, den das Programm benutzt, ließ den Prüfer abstürzen und bekommt jetzt `E-NAME-02`; ein Zweig für einen Typ, den es bei einem Aufruf nicht gibt, zählte bei der Tiefe der Rekursion mit; an einem Port fehlte der erwartete Typ eines Lochs; ein `raise` in einem Startwert neben einem bekannten Typ war `E-TYP-01`; und 1000 Aufrufe durch einen übergebenen Operator reichten für einen Absturz.

## Nachtrag vom 24.12.2026, 03:23 UTC: Zwei Folgefehler und eine Lesart

Kein Satz ändert sich. Veränderte Programme haben zwei Stellen gezeigt, an denen ein Loch in einer Deklaration noch einen Fehler nach sich zog. Hinter `(File a … :type (List _) :else [])` meldete der Prüfer am `:else`, dass nichts den Typ festlegt (`E-TYP-01`). Und an einem `CsvLog` mit `:time _` meldete er die zweite Spalte `time` (`E-DATEI-01`), obwohl dort noch `false` stehen kann. Beides ist behoben ([[FILE-41]], [[FILE-79]]).

30. An der Stelle eines Typs in einer Definition, etwa in `(defop f [(x _)] …)` oder `(defrecord R (a _))`, ist `_` kein Loch, sondern kein Typ, und das ist wie bisher `E-TYP-03` ([[HOLE-01]]). Ein Loch steht nach `kern.md` 2 Nr. 13, „wo ein Ausdruck oder das Feld einer Deklaration stehen müsste“, und eine Definition ist nach 1.4 keine Deklaration. S4e meint die Aufrufe, die eine Zahl, einen Text oder einen Typ im Programm verlangen.

## Nachtrag vom 24.12.2026, 03:46 UTC: Was die zweite Prüfung geändert hat

Eine zweite, kurze Prüfung hat nur angesehen, was nach der ersten geändert wurde (9 Einwände, 2 davon zwingend). S4e wird enger gefasst und nennt seine Ausnahmen, drei Lesarten kommen dazu, und ein Kasten bleibt.

**S4e gilt dem Aufruf.** In Nachtrag 8 stand „wo eine Form … verlangt“. Eine Form ist auch `defop` und `defisland`, und dort ist es anders. Der Satz heißt jetzt:

> S4e: Steht ein Loch, wo ein Aufruf eine Zahl, einen Text oder einen Typ im Programm verlangt, ist der ganze Aufruf unfertig: Er hat keinen Wert, und nichts in ihm läuft.

Nachtrag 8 hatte F3 gekürzt. Ganz heißt es: „Steht die Baustelle, wo die Struktur von ihr abhängt (Größe, Takt, Typ; die Strukturstellen aus W8 Regel 4), ist das Kleinste, das sich noch übersetzen lässt, entsprechend größer: der Aufruf, die Definition, im äußersten Fall die Island; ihre Zellen frieren dann ein (F4), Wert-Ports behalten ihren Wert.“ Eine Baustelle ist dort nicht nur ein Loch, sondern auch „ein Übersetzungsfehler“ (6.1a). Im Kopf einer Definition oder einer Island ist `_` nach Lesart 30 kein Loch, sondern so ein Fehler, wie bisher: `(defop f [(x _)] …)` und `(defrecord R (a _))` sind `E-TYP-03`, `:tick _`, `:max-dt _` und ein ganzer Eintrag `_` unter `:in` oder `:out` sind `E-FORM-03`, und `:from _` ist `E-PORT-03`. Dass dann die Definition oder die Island die Baustelle ist und alles andere weiterläuft, sagt F3; es gehört zu der Frage, wann ein Swap ein Programm mit Fehlern annimmt (F1), und die lässt dieses Dokument draußen. Wer `_` dort als Loch haben will, das ohne Meldung wartet, braucht einen neuen Satz.

**Wovon S4e eine Ausnahme macht.** [[EVERY-21]], [[EVERY-24]], [[STATE-31]], [[STATE-35]], [[TEXT-13]], [[TIME-46]], [[GPU-43]], [[GPU-56]] und [[RASTER-78]] sagen, dass alles andere an so einer Stelle ein Fehler ist. Ein Loch ist es dort jetzt nicht mehr, weil es nach `kern.md` 2 Nr. 13 „kein Fehler“ ist. Und `history`, `format` und `pool` sind Operatoren, deren Argumente nach `kern.md` 1.1 „immer berechnet werden“ ([[INCR-03]]); in `(format _ (do (send 1 -> p) 0.5))` geht trotzdem nichts an `p`, weil es ohne das Muster den Aufruf noch nicht gibt (F3).

**Lesarten; die Zählung geht weiter.**

31. In einem generischen `defop` kann der Aufruf einer Methode jede Instanz meinen. Führt eine davon in den Operator zurück, liegt er für die Tiefe in einem Kreis, auch wenn dieser Aufruf eine andere nimmt ([[PURE-31]]).
32. Ruft ein Operator nur eine Funktion auf, die er als Argument bekommt, liegt er deshalb in keinem Kreis, auch wenn sie zu dem zurückführt, der ihn aufrief. [[PURE-25]] zählt einen Operator, der einen Namen benutzt; hier benutzt ihn, wer die Funktion schreibt ([[PURE-31]]).
33. Auch ein `Stored` und ein `File` haben einen Ausgang: `kern.md` 1.3 nennt unter den „Ausgängen von Deklarationen“ `Stored` und Inhalte. Kann ihr `:else` scheitern, steht dort deshalb `W-HINWEIS-30`, wie nach Lesart 28 an einem `:init` und an einem `:default` ([[FAIL-37]]). Am `File` stand er schon, am `Stored` fehlte er.

**Der Kasten `depth` bleibt, viel enger.** Tausend Aufrufe ineinander rechnet das Modell nur, solange zwischen je zweien davon wenige andere stehen. Bei dreißig brach es mit einem Fehler von Python ab; jetzt hält es am Kasten `depth` an ([[53-purity]]).

**Genauer als in Nachtrag 8.** „Jedes Loch in einer Deklaration“ meint eine Deklaration, die das Modell kennt. An `Preset`, `Test` und `Stream` hält es am Kasten `library` an, wie vorher.

Behoben, ohne dass ein Satz sich ändert: Am `:init` eines Eingangs von `main` fehlte der erwartete Typ des Lochs, und wo etwas im Text stehen muss, sagt `check` jetzt, was, etwa „Int im Text“ ([[HOLE-02]]). Hinter `:resize` war ein Loch, zu dem ein Name führt, noch ein Fehler ([[RASTER-78]]). Und ein `for-each`, dessen Körper kein Loch hat, dessen Typ der Prüfer aber nicht kennt, galt durch Lesart 27 als offen; einem Programm der Probe (`G08`) fehlte dadurch ein Fehler ([[TYPE-07]]).

## Nachtrag vom 24.12.2026, 13:13 UTC: Was das neue main ändert

Kein Satz des Pakets ändert sich. Der Zweig hat jetzt main mit dem fünften gemeinsamen Lauf (`71cfd355`), PR 631 mit 588 bis 591, 594, 608, 616, 623, 624 und 628, und PR 421, das `cond` ([[ADR-0135]]). Dadurch treffen Löcher und Fehler auf Formen, die es beim Bau nicht gab. [[ADR-0125]] war da schon versiegelt. Auf die Karte „Darf ich die Entscheidung zu „Löcher und Fehler“ (ADR-0125) neu versiegeln?“ antwortete Johannes am 24.12.2026 um 13:05:32 UTC „Ja, auch bei weiterem main“; die Beispiele stehen deshalb auch dort.

**Was dort noch am Kasten `holes` hielt, rechnet.** Fehlt einem `match` über einem Control ein Fall, hat `check` keinen Befund und nennt die Zeile als unfertig; das Programm rechnet, solange der Fall nicht kommt ([[NR-137]], [[SRC-25]]). Im `:default` eines Control mit `:range` ist es ebenso kein Fehler ([[SRC-12]]). Und `(cond (true 1) :else _)` ergibt 1 ([[COND-02]]).

**Lesarten; die Zählung geht weiter.**

34. An `delay` steht die Zeit im Text, oder die Zahl hinter `:max`. Steht dort `_`, gilt S4e: Der ganze Aufruf wartet, und nichts in ihm läuft. Steht `:max` da, ist die Zeit daneben ein gewöhnliches Argument, und ein Loch dort hält die anderen nicht an. S4e macht damit auch von [[NATIVE-12]] und [[NATIVE-14]] eine Ausnahme ([[HOLE-05]]).
35. Fehlt in einem Tick, was `delay` bekommt, hat der Aufruf dort keinen Wert, und der Tick zählt nicht mit, denn der Aufruf rechnet in ihm nicht ([[FAIL-03]], [[NATIVE-08]]).
36. Zum Kernel gehört auch eine Methode, die über ein Raster angehoben ist, und eine Instanz von `Lerp`, mit der die Bibliothek je Texel mischt. Steht darin ein Loch, hat das ganze Raster keinen Wert, auch wenn kein Texel es erreicht ([[GPU-20]]). Auf der CPU rechnet dieselbe Instanz bis an das Loch.
37. Ist das Argument einer Methode ein Loch, steht nicht fest, welche Instanz der Aufruf nimmt ([[HOLE-03]]). Keine von ihnen bekommt dafür einen Befund, und eine Island erreicht dadurch keine ([[66-gpu]], [[67-rasters]]).
38. Tausend Aufrufe ineinander gelten auch für eine Instanz von `Lerp`, die durch `mix` wieder sich selbst ruft ([[PURE-31]]). PR 631 hielt dort bei 20 an.
39. Ein Aggregat über einem Loch, wie `(count _)`, gibt eine Zahl, auf der CPU oder auf der GPU. Offen ist nur, wo sie liegt; passt keine Zahl dorthin, wo sie gebraucht wird, ist es ein Fehler ([[TYPE-07]]).
40. Ein `cond` rechnet auch mit Löchern und Fehlern wie seine Treppe aus `if` ([[COND-04]]): Fehlt der Wert einer Bedingung, an die es kommt, hat es keinen, und alle seine Fälle setzen aus ([[FAIL-06]]). An der Stelle eines Falls steht ein Paar und kein Ausdruck; dort ist `_` kein Loch, sondern `E-FORM-03` wie bisher ([[COND-05]]).

Eine Zeile des Drehbuchs, deren Wert scheitert, wie `;; @ 1 c (at! [1.0] 5)`, ist ein Fehler des Drehbuchs und kein Fehlen im Programm ([[72-sources]]).

Behoben, ohne dass ein Satz sich ändert: Eine Kette `|>` und ein `hold-when` in einem `try` schrieb der Leser mit PR 594 und 628 nicht mehr aus. Und ein Absturz, den main schon hatte: ein `fn`, das ein generischer `defop` nur bindet und nicht benutzt, sobald ein GPU-Körper diesen `defop` ruft ([[GPU-80]]).
