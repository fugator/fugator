# Typen, Records und `match`: Fragen zum Entscheiden

Paket Typen, Records und `match`, [Issue #189](https://github.com/fugator/fugator/issues/189). Stand vor der ersten Karte: 14.12.2026, geprüft an `main` bei c6635fa. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Worum es geht

**Umfang.** Das Paket ist der Bau, den ADR-0036 („Werte und Typen“) unter „Folgen“ ankündigt: „Der Bau bringt Typen, Records, Enums, `match` und Interfaces in einem Zug ins Modell, mit den Beispielen dieser Regeln, und macht die Sätze von Z11 zu Regeln mit ihrer Quelle in `kern.md`.“ Z11 nennt die Schreibweise aus `kern.md` 2 Nr. 2 bis 6, aus 3 Nr. 4 die Sätze über Funktionstypen, 3 Nr. 5 und 7 und die Regeln 1 bis 7 von K1 (`kern.md` 10.2). Dazu kommt, was ADR-0036 an derselben Stelle sagt: „Die Typen am `defop`, die der Bau von `defop` ausließ, kommen mit dem Bau dieses Bereichs.“ Damit gehören zum Paket:

- die 35 Regeln, die ADR-0036 trägt: TYPE-01 bis TYPE-12, REC-01 bis REC-04, ENUM-01 und ENUM-02, MATCH-01 bis MATCH-08, IFACE-01 bis IFACE-05, IF-04, PREV-07, PREV-08 und FN-10;
- NUM-05 bis NUM-08 aus ADR-0017, deren Beispiele heute an den Signaturen halten;
- die Funktionswerte über den Delegate hinaus (Kasten `function-values` in 50-fn), benannte Parameter und Vorgabewerte (Kasten `parameters` in 52-defop), `:where` (Kasten `options`), Methoden (Kasten `methods` in 53-purity, im Pull Request 166) und `derive` (K5);
- die offenen Fragen NR-39 (ein Typ, den nichts festlegt), NR-44 (`=` an einem Enum, dessen Payload kein `=` hat) und NR-45 (der Typ der Zelle an dem, was ein `prev` schreibt);
- was die Pakete Sammlungen und Raster und GPU an „die Typen“ weitergegeben haben: `with` (K13), der Code für einen Aufruf mit falschen Argumenten, Typen mit Größe (K20) und die Grenze im Typ einer Liste (NR12 in `formal.md`).

**Stand.** Auf `main` bei c6635fa meldet `python model/spec.py check` „Result: ok“. Das Modell prüft keine Typen. Es kennt Zahlen, `Bool`, Listen, Pools, Events, `fn` als Delegate und `defop` ohne benannte Parameter. Zu `(if true 1 0.5)` sagt `spec.py run` `not determined  signatures: die Zweige des if in Zeile 1 haben verschiedene Arten`, zu `(= true false)` `not determined  signatures: = mit true und false`, zu `"abc"` und `:a` `not determined  values: Zeile 1`, und an `defrecord`, `defenum`, `match`, `definterface`, `instance` und `derive` hält es an wie an jedem Kopf, den es nicht kennt (`library`). 161 Beispiele in den Notizen halten am Kasten `signatures`, 3 an `parameters`, 17 an `options` und 20 an `function-values`. `spec.py sources` zählt 35 von 110 nummerierten Sätzen mit Regel; aus `kern.md` 2 Nr. 3 bis 6, 3 Nr. 5 und 7 und 10.2 Nr. 1 bis 6 hat keiner eine.

**So liest du es.** F1 bis F4 bekommen je eine Karte: F1 ist eine Wurzel, F2 und F4 ändern entschiedenen Text, F3 ist zweifelhaft (der nächste Abschnitt, „Einteilung“, sagt warum). Die kleinen Fragen P1 bis P14, die Fragen an die Werkzeuge T1 bis T8, die Folgerungen Z1 bis Z5 und der Wortlaut N1 bis N20 bekommen keine Karte. Du entscheidest sie mit dem Merge des Pull Requests dieses Pakets; die Entscheidung und „For Johannes“ nennen dann jeden einzeln mit den Regeln, in die er eingeht (ADR-0047 Satz 4). Willst du einen davon auf einer Karte, bekommt er eine (ADR-0047 Satz 2). Weil das Modell an Typen, Records, Enums und `match` anhält, habe ich die Werte von Hand aus den Sätzen gerechnet. Wo `spec.py run` heute schon rechnet, steht das dabei. Was ich lese, ohne dass ein Satz es sagt, heißt „Lesart“.

**Was entschieden ist und was du hier siehst.** ADR-0036 ist entschieden und versiegelt; das Paket fragt nichts davon neu. Zu den Folgerungen Z1 bis Z14 hast du am 10.12.2026 auf der Karte gewählt: „Sie werden Regeln mit Beispielen; wortgleiche Sätze bleiben proposed, bis du sie im Bau-PR gesehen hast.“ Dieses Paket ist dieser Bau-PR. Mit seinem Merge werden die 35 Regeln von ADR-0036 und NUM-05 bis NUM-08 `decided`, mit den Beispielen, die das Modell dann rechnet (ADR-0043 Satz 8). Wo ein Beispiel einer dieser Regeln nach dem Bau etwas anderes zeigt, als ihr Text heute sagt, steht es unter „Was der Bau an den Regeln von ADR-0036 ändert“.

**Zusagen.** Typen stehen fest, bevor der erste Tick läuft. Keine Antwort ändert, was ein Programm rechnet, das schon heute bestimmt ist und richtig getypt ist; geändert wird, was heute nicht bestimmt ist oder fälschlich einen Wert hat. ZS-10 (Noch einmal gleich) und ZS-19 (Nie im selben Tick) sprechen über Ticks eines laufenden Programms und bleiben unberührt, wie ADR-0036 unter „Zusagen“ schon sagt. Die fünf Gesetze ZS-20 bis ZS-24 (ADR-0049) sprechen über `every-when`, `reset-when`, einen Namen für den ganzen Ausdruck, `if` und `prev`; das Paket ändert keine dieser Formen, nur welche Programme gültig sind. ZS-23 über `if` legt die Probe des Zweigs, der nicht läuft, nicht fest; F4 betrifft sie also nicht. Eine versiegelte Entscheidung ändert nur F4: ADR-0046.

## Einteilung: welche Punkte eine Karte bekommen

Eine Karte bekommen die Wurzelfragen und die Konflikte, also Punkte, an denen entschiedene Texte einander widersprechen oder an denen die Empfehlung entschiedenen Text ändert, verengt oder eine Ausnahme von ihm macht. Im Zweifel bekommt ein Punkt eine Karte, ebenso, wenn du es verlangst (ADR-0047 Satz 1 und 2). Die Karten kommen erst, wenn du sagst, dass du bereit bist, eine nach der anderen in dieser Reihenfolge.

| Karte | Punkt | Art | entschiedener Text, den er berührt |
| --- | --- | --- | --- |
| 1 | F1 Ein Typ, den nichts festlegt (NR-39) | Wurzel: trägt N1, die Fehler an leeren Werten (PREV-08, COLL-05), den Rest von NR-26 und jede Stelle, an der ein Typ offen bliebe | PREV-08: „ein leerer Startwert braucht seinen Typ, wie `(list Stroke)`“; COLL-05; FN-08: „Ein `fn`, den niemand benutzt, hat noch keine Gestalt, und das ist kein Fehler.“ |
| 2 | F2 `=` an einem Enum, dessen Payload kein `=` hat (NR-44) | Konflikt: Beide Antworten verengen entschiedenen Text, A den Satz über Enums in IFACE-01, B die Schreibweise von `defenum`. | IFACE-01: „Zahlen, `Bool`, `String`, `Keyword`, `Id` und Enums vergleichen von selbst; ein Record erst nach `(derive Eq …)`.“ IFACE-02: „Ein Enum vergleicht Fall und Payload, wenn jeder Payload `=` hat.“ |
| 3 | F3 Größe und Grenze im Typ (K20, NR12) | Zweifel: Kein entschiedener Text sagt, ob ein Typ eine Zahl trägt. Zwei Pakete haben die Frage hierher gegeben, und ein Programm des Korpus wird je nach Antwort ein Fehler. | E10: „Typen: 0 Dimensionen → Wert, 1 → `Array`, Textur → `Image`“; COLL-06: „Eine `Seq` hat den Typ einer Liste“ |
| 4 | F4 Die Probe des Zweigs, der nicht läuft (ADR-0046) | Konflikt: Die Empfehlung ersetzt eine versiegelte Entscheidung, auch wenn diese das selbst ankündigt. | ADR-0046: „Das Modell rechnet den Zweig eines `if`, der nicht läuft, probeweise mit, …“ und „Das Beispiel `(if true 1 false)` von IF-01 ist damit nicht bestimmt.“ |

Ohne Karte bleiben die Punkte, bei denen ich keinen entschiedenen Text fand, den sie ändern oder verengen, und keinen Widerspruch:

- P1 bis P14: Sie beantworten, was kein Text sagt, und folgen dabei entschiedenem Text, meist ADR-0036 oder ADR-0040. P1 beantwortet die offene Frage NR-45 so, wie sie selbst empfiehlt; ihre Empfehlung folgt aus TYPE-02. P2 legt NR-87 als neue Frage an, statt etwas zu wählen.
- T1 bis T8: Sie betreffen nur das Werkzeug, also was das Modell zeigt, wo es anhält und wo eine Regel steht, und sagen nichts über Fuga.
- Z1 bis Z5: Z1 ist entschiedener Text, der wortgleich Regel wird, in 27 Sätzen (Z1.1 bis Z1.27). Z2 bis Z5 folgen aus entschiedenem Text, und ich finde keine zweite Lesart.
- Der Wortlaut N1 bis N20: Er sagt, was die Empfehlungen sagen, zu denen er gehört.

## Was schon gilt

Diese Sätze sind entschieden; das Paket fragt nur, was sie offenlassen.

| Was gilt | Quelle | Regeln |
| --- | --- | --- |
| Typen werden in einem Ausdruck gemeinsam bestimmt und über Bindungen hinweg; ein Name hat einen Typ für alle seine Gebräuche (Hindley-Milner, `let` monomorph); generisch ist nur `defop` | ADR-0036 F1 B | TYPE-01, TYPE-02 |
| Braucht ein Gebrauch einen Namen als `Float` und ein anderer als `Int`, ist das ein Fehler, der beide Stellen nennt; die Zweige von `if` und `match` bekommen ihren Typ mit dem Ausdruck; ein gebundener `fn` mit zwei Typen ist ein Fehler mit dem Vorschlag `defop` | ADR-0036 Z13 | TYPE-03, TYPE-04, FN-10 |
| Der Startwert allein bestimmt den Typ der Zelle; ein leerer Startwert braucht seinen Typ | ADR-0036 F2 A | PREV-07, PREV-08 |
| Zahlen, `Bool`, `String`, `Keyword`, `Id` und Enums vergleichen von selbst, ein Record erst nach `(derive Eq …)`; ein Enum vergleicht Fall und Payload, wenn jeder Payload `=` hat | ADR-0036 F3 A | IFACE-01, IFACE-02 |
| Muster sind Fälle, auch geschachtelt, Namen und `_`; keine Literale; der erste Zweig, der passt, gilt; ein Fall im Muster gehört zum Typ des Werts, sein Payload ist vollständig; ein einzelnes Wort, das wie ein Fall heißt, ist ein Fehler | ADR-0036 F4 A, Z14 | MATCH-01 bis MATCH-05 |
| `:where` nennt, was ein generischer Operator braucht | ADR-0036 F5 A | IFACE-03 |
| ein Typparameter je eigenem Interface; eine Instanz je Interface und Typ; keine Typparameter an `defrecord` und `defenum`; ein Typ enthält sich selbst nur in einer Liste; Keyword und Name eines benannten Parameters sind gleich | ADR-0036 P1 bis P4, P7 | IFACE-04, IFACE-05, TYPE-10, TYPE-11, TYPE-12 |
| Payload ohne Feldnamen; Konstruktor vollständig, auch mit `:else`; ein Funktionsfeld darf im `defrecord` stehen; ein Record nach Feldnamen; ein Fall ohne Payload in Klammern; ein Feldpfad auf ein fehlendes Feld ist ein Fehler | ADR-0036 Z1 bis Z6 | ENUM-01, REC-02, REC-03, REC-01, ENUM-02, REC-04 |
| wo ein Typ erwartet wird; die Bedingung von `if` ist ein `Bool`; ein Loch passt überall; Typvariable klein, Typ groß, ein unbekannter Typ ist ein Fehler; ein `match` ohne alle Fälle hat Löcher | ADR-0036 Z7 bis Z10, Z12 | TYPE-05 bis TYPE-09, IF-04, MATCH-06 bis MATCH-08 |
| Ein Zahlliteral ohne Punkt ist ein `Float`, wo ein `Float` erwartet wird, sonst ein `Int`; `Int` und `Float` mischen sich nicht | ADR-0017 | NUM-05 bis NUM-09 |
| erwartete Befunde im Korpus stehen unter `expects` einer Entscheidung | ADR-0037 | `expects` |
| Funktionen sind Programm, keine Daten; wo ein Funktionswert steht; ein `fn` hat eine Gestalt | `kern.md` 3 Nr. 4, Nachtrag vom 03.12.2026 (`nf-abschluss.md` Abschnitt 3) | FN-01 bis FN-10 |
| `[a b c]` ist eine Liste; eine `Seq` hat den Typ einer Liste; Sammlung statt Element ist `E-TYP-06`, Element statt Sammlung `E-TYP-07` | ADR-0052 | COLL-05, COLL-06 und die Regeln zu Z8 und F4 dort |
| Der Name eines `defop` gilt im ganzen Programm, auch vor seiner Definition; zwei `defop` mit demselben Namen sind `E-NAME-02`; ein `defop` heißt klein und nicht `def…`; er verdeckt einen gleichnamigen Namen der Bibliothek | ADR-0040 | DEFOP-08 bis DEFOP-12 und die übrigen Regeln von ADR-0040 |
| Ein `defop` steht nur auf oberster Ebene | ADR-0024 | DEFOP-06 |
| Das Modell rechnet den Zweig eines `if`, der nicht läuft, probeweise mit | ADR-0046 | IF-01, IF-02 |

Die Regeln von ADR-0036 sind `proposed`, wie Johannes es auf der Karte zu Z1 bis Z14 gesagt hat. Die übrigen Regeln dieser Tabelle sind `proposed` oder `decided`, wie ihre Notizen sagen.

## Wurzelfragen und Konflikte

### F1 Was gilt, wenn nichts den Typ eines Werts festlegt? (NR-39)

**Empfehlung A:** Das ist ein Fehler, `E-TYP-01`, wie am Startwert eines `prev`. Wer einen leeren Wert schreibt, nennt seinen Typ: `(list Float)`. Ausgenommen sind ein Loch (TYPE-06) und ein `fn`, den niemand benutzt (FN-08).

**Warum es offen ist.** NR-39: „Was gilt, wenn nichts den Typ eines Werts festlegt, wie den Elementtyp der leeren Liste in `(count (list))`, sagt der Text nicht.“ Für den Startwert ist es entschieden, PREV-08: „ein leerer Startwert braucht seinen Typ, wie `(list Stroke)`“. Für einen `fn` sagt FN-08 aus ADR-0026: „Ein `fn`, den niemand benutzt, hat noch keine Gestalt, und das ist kein Fehler.“ Ob einer ein Fehler ist, den jemand benutzt, ohne dass sein Gebrauch den Typ festlegt, ließ ADR-0026 offen (NR-26); ADR-0036 sagt, NR-39 „nimmt auch den offenen Rest von [[NR-26]] für einen `fn` auf, den jemand benutzt“. COLL-05 sagt von `[]` nur, es sei die leere Liste; das Modell hält dort heute an NR-39. Die Frage ist eine Wurzel: Ihre Antwort gilt an jeder Stelle, an der ein Typ offen bliebe, nicht nur an Listen, und mit ihr kommt der Code für alle diese Stellen.

**Antworten.**

- **A** Ein Fehler, `E-TYP-01`, wie am Startwert. Ausgenommen sind ein Loch und ein `fn`, den niemand benutzt.
- **B** Kein Fehler, solange der Wert nicht vom Typ abhängt. Hängt er davon ab, wie bei `(sum (list))` (0 oder 0.0), ist es ein Fehler.
- **C** Was nichts festlegt, bekommt einen festen Typ, `Unit`.

**Beispiele.** Unter jeder Antwort bleibt `(let [xs (prev xs (list))] (count xs))` ein Fehler, `E-TYP-01` nach PREV-08, und `(count (list Int))` ergibt 0; das Zweite rechnet `spec.py run` heute schon.

| Programm | A | B | C |
| --- | --- | --- | --- |
| `(count (list))` | `E-TYP-01` | 0 | 0 |
| `(count [])` | `E-TYP-01` | 0 | 0 |
| `(let [f (fn [x] 1)] (f (list)))` | `E-TYP-01` | 1 | 1 |
| `(sum (list))` | `E-TYP-01` | `E-TYP-01`: Der Wert wäre 0 bei `Int` und 0.0 bei `Float` | `E-TYP-09`: `Unit` ist keine Zahl |
| `(let [xs (list)] (count (append xs [1])))` | 1: `append` legt `Int` fest | 1 | 1 |
| `(let [f (fn [x] 1)] 2)` | 2 (FN-08) | 2 | 2 |
| `(defop leer [] -> (List Int) (list))` und `(count (leer))` | 0: Das Ergebnis des `defop` legt den Typ fest | 0 | 0 |

Heute sagt `spec.py run` zu `(count (list))` und `(count [])` `not determined  NR-39: leere Liste ohne Typ in Zeile 1`, zu `(let [f (fn [x] 1)] 2)` `not determined  signatures: niemand benutzt f aus Zeile 1; den Körper rechnet das Modell nie`.

**Gründe für A.**

- Es ist dieselbe Regel wie am Startwert (PREV-08), und der Fehlerkorpus denkt schon so: F05 meldet „Der Startwert (list) hat keinen Elementtyp. Schreibe (list Stroke).“
- Die Engine braucht für jeden Wert eine Gestalt im Speicher. Unter B bräuchte sie eine eigene Darstellung für Werte, deren Typ offen ist.
- Wo B die Grenze zieht, ob der Wert vom Typ abhängt, ist schwer zu sehen: `(count (list))` ginge, `(sum (list))` nicht.

**Gegenposition.** `(count (list))` ist harmlos; sein Wert ist für jeden Typ derselbe. Haskell und OCaml nehmen solche Programme an, Rust und Swift verlangen den Typ. C wählt still einen Typ, und ändert ein späterer Gebrauch ihn, erscheint ein Fehler an anderer Stelle.

**Folgen unter A (die du nicht genannt hast).**

1. `E-TYP-01` meldet jeden Wert, dessen Typ nichts festlegt, nicht nur den Startwert; die Meldung nennt die Stelle und schlägt den Typ in der Schreibweise vor, die sie braucht, etwa `(list Float)`.
2. Ein gebundener `fn`, den jemand benutzt, ohne dass sein Gebrauch einen Parameter festlegt, ist ebenso `E-TYP-01`: `(let [f (fn [x] 1)] (f (list)))`. Damit ist auch der offene Rest von NR-26 beantwortet.
3. In einem generischen `defop` legt jeder Aufruf die Typvariablen fest (Z4); eine Typvariable im Körper ist also nie „offen“ im Sinn von A.
4. NR-39 wird beantwortet (`answers` der Entscheidung).

### F2 Was ist `=` an einem Enum, dessen Payload kein `=` hat? (NR-44)

**Empfehlung A:** Dann hat das Enum kein `=`. `=` zwischen zwei seiner Werte ist `E-TYP-12`, mit dem Vorschlag, dem Payload `=` zu geben, etwa `(derive Eq Dot)`; auch `(= (Nirgends) (Nirgends))`, denn `=` gehört zum Typ und nicht zum einzelnen Wert.

**Warum es offen ist.** IFACE-01: „Zahlen, `Bool`, `String`, `Keyword`, `Id` und Enums vergleichen von selbst; ein Record erst nach `(derive Eq …)`.“ IFACE-02: „Ein Enum vergleicht Fall und Payload, wenn jeder Payload `=` hat.“ Was gilt, wenn ein Payload kein `=` hat, etwa ein Record ohne `(derive Eq …)`, sagt keiner der beiden Sätze (NR-44). Es ist ein Konflikt, weil jede Antwort einen entschiedenen Satz enger macht: A den Teil „und Enums vergleichen von selbst“ in IFACE-01, B die Schreibweise von `defenum` aus kern 2 Nr. 4, die keinen Payload ausschließt.

**Antworten.**

- **A** Das Enum hat dann kein `=`; der Fehler steht dort, wo jemand vergleicht. So halten es Rust (`#[derive(PartialEq)]`) und Haskell (`deriving Eq`): Die Instanz verlangt `Eq` für jedes Feld.
- **B** Schon `defenum` ist ein Fehler, mit dem Vorschlag `(derive Eq Dot)`. Dann hat jedes Enum `=`, wie IFACE-01 es ohne Bedingung sagt.

**Beispiele.** Vor jedem Programm stehen diese zwei Zeilen; `Dot` hat kein `=`:

```
(defrecord Dot (id Int))
(defenum Spur (Bei Dot) (Nirgends))
```

| Programm, ab Zeile 3 | A | B |
| --- | --- | --- |
| `(= (Bei (Dot :id 1)) (Bei (Dot :id 1)))` | `E-TYP-12` in Zeile 3, Vorschlag `(derive Eq Dot)` | `E-TYP-12` in Zeile 2, ebenso |
| `(= (Nirgends) (Nirgends))` | `E-TYP-12` in Zeile 3 | `E-TYP-12` in Zeile 2 |
| `(match (Bei (Dot :id 7)) ((Bei d) d.id) ((Nirgends) 0))` | 7 | `E-TYP-12` in Zeile 2 |
| `(derive Eq Dot)` und dann `(= (Bei (Dot :id 1)) (Bei (Dot :id 1)))` | `true` | `true` |

**Gründe für A.**

- Das „wenn“ in IFACE-02 liest sich als Bedingung dafür, dass ein Enum vergleicht.
- Der Fehler steht dort, wo jemand vergleicht; ein Enum, das niemand vergleicht, darf jeden Payload tragen.
- An Schlüsseln ändert es nichts: Ein Enum ist ein Schlüssel nur, wenn jeder Payload ein Schlüssel ist (P5 von ADR-0052), und ein Record ist keiner.

**Gegenposition.** Unter B bleibt IFACE-01 wörtlich wahr, und jedes Enum ist vergleichbar; dafür kann ein Enum keinen Record ohne `=` tragen, auch wenn niemand es vergleicht.

**Folgen unter A (die du nicht genannt hast).** IFACE-01 gilt für Enums nur, wenn jeder Payload `=` hat. NR-44 wird beantwortet.

### F3 Tragen Typen eine Größe oder eine Grenze? (K20, NR12)

**Empfehlung A:** Eine Größe im Typ gibt es nur bei Typen der Bibliothek, die eine brauchen, als ganze Zahl im Text, etwa `(Array Float 8)` und `(Block Float 512)`; zwei Größen sind zwei Typen. Der Typ einer Liste trägt weder Größe noch Grenze. `(List Emitter :max 8)` ist `E-TYP-03`, mit dem Vorschlag, die Liste am Aufruf mit `(bounded … 8)` zu begrenzen.

**Warum es offen ist.** Kein entschiedener Text sagt, ob ein Typ eine Zahl trägt. Der Befund K20 nennt „Typen `(Block Float 512)` und `(Array Float 8)` mit Größe im Typ“; er hat das Gewicht B und ist nicht entschieden. E10 sagt vom `readback` „1 → `Array`“, ohne Größe. `ne-abschluss.md` (Abschnitt 7) nennt „kleine Arrays fester Größe“. `formal.md` fragt in NR12: „Gibt es die Grenze im Typ noch (`(List Emitter :max 8)` in `17`), oder nur `(bounded liste n)`?“ Das Paket Sammlungen gab `(Array T n)` weiter: „Raster und GPU (E10); die Typen mit Größe mit K20“. Das Paket Raster und GPU gibt `(Array T n)`, Typen mit Größe und „eine Grenze im Typ wie `(List Emitter :max 8)` oder `(Seq T :max n)` (N26.2)“ weiter an „Typen (K20), wie das Paket Sammlungen es schon dorthin gab“. Dort empfiehlt P10 schon, dass eine Liste wechselnder Länge in einem GPU-Körper nur über `bounded` lesbar ist: „ihr Typ `(List T)` nennt keine Länge“. Diese Empfehlung ist noch nicht entschieden; sie wird es mit dem Merge von Pull Request 181. Die Frage ist zweifelhaft, weil keine Lesart aus entschiedenem Text folgt und `17-rauch` je nach Antwort ein Fehler wird.

**Antworten.**

- **A** Größe nur bei Typen der Bibliothek, die eine brauchen, als ganze Zahl im Text; keine Größe und keine Grenze am Typ einer Liste.
- **B** Kein Typ trägt eine Zahl: `(Array Float)`, `(Block Float)`; die Größe ist eine Eigenschaft des Werts, wie die Länge einer Liste.
- **C** Wie A, und eine Liste darf eine Grenze tragen, `(List T :max n)`: Eine längere Liste wird an dieser Stelle nach n Elementen abgeschnitten, und die Runtime warnt, wie bei `bounded`.

**Beispiele.** `Volume`, `Emitter`, `Array` und `Block` kennt das Modell nicht (Kasten `library`); was an ihnen hängt, gilt nach dem Bau, sobald die Bibliothek sie bringt. Die Zeilen mit `(List Float :max 4)` rechnet das Modell nach dem Bau selbst.

| Schreibweise | A | B | C |
| --- | --- | --- | --- |
| `(defop splat [(dens (Volume Float)) (es (List Emitter :max 8))] -> (Volume Float) …)` in `17-rauch` Zeile 54 | `E-TYP-03`, Vorschlag `(bounded es 8)` am Aufruf | `E-TYP-03` | gültig |
| `(defop summe [(xs (List Float :max 4))] -> Float (fold 0.0 xs (fn [a x] (+ a x))))` und `(summe (list 1.0 2.0 3.0 4.0 5.0))` | `E-TYP-03` | `E-TYP-03` | 10.0, und die Runtime warnt |
| `(defop summe [(xs (List Float))] -> Float (fold 0.0 xs (fn [a x] (+ a x))))` und `(summe (bounded (list 1.0 2.0 3.0 4.0 5.0) 4))` | 10.0, und die Runtime warnt | ebenso | ebenso |
| `(defop f [(b (Array Float 8))] -> (Array Float 9) b)` | `E-TYP-09`: `(Array Float 8)` ist nicht `(Array Float 9)` | `E-TYP-03` an beiden Typen | wie A |
| `(defop f [(b (Array Float))] -> Float …)` | `E-TYP-03`: Der Typ braucht eine Größe | gültig | wie A |
| `:in [(mic (Block Float 512) :from line-in)]` in `04-audio` | gültig | `E-TYP-03` | gültig |

**Gründe für A.**

- Ein Array fester Größe ist ein Wert fester Größe: Er passt in eine Zelle, einen Uniform und einen Port, wie `ne-abschluss.md` es für „kleine Arrays fester Größe“ annimmt. WGSL schreibt die Größe eines Arrays in den Typ.
- Eine Grenze am Typ der Liste wiederholte `bounded`, das E11 schon als Quelle einer `Seq` entschieden hat; mit A gibt es dafür einen Weg statt zwei, und das Paket Raster und GPU liest es unter P10 schon so.
- `17-rauch` braucht die Grenze nur, um eine Liste auf die GPU zu bringen; das leistet `bounded` am Aufruf.

**Gegenposition.** Unter C steht die Grenze an der Signatur, wo sie jeder sieht, der den Operator aufruft, und `17-rauch` bleibt gültig. Unter B gibt es keine Zahlen im Typ, und ein Operator über `Array` nimmt jede Länge; dafür müsste jede Rechnung über zwei Arrays zur Laufzeit prüfen, ob ihre Längen passen.

**Folgen unter A (die du nicht genannt hast).**

1. `17-rauch` Zeile 54 wird ein Fehler. Die Entscheidung führt ihn nach ADR-0037 unter `expects`, sobald der Prüfer die Stelle liest; die Datei bleibt, wie sie ist.
2. NR12 aus `formal.md` ist beantwortet: nur `bounded`.
3. Was die Zahl in `(Array T n)` beim `readback` ist, sagt das Paket Raster und GPU; welche Typen der Bibliothek eine Größe brauchen, sagt die Bibliothek (NM). Hier gilt nur, dass sie dann im Typ steht.
4. `33-schritte` sendet eine Liste an einen Port vom Typ `(Array Vec2 40)`. Unter jeder Antwort ist eine Liste kein `Array`; ob `send` eine Liste zu einem Array macht, sagt kein Text. Das gehört zu den Ports (Paket Islands, Pull Request 165) und zur Bibliothek; bis dahin hält das Modell am Kasten `library` an, weil es `Array` nicht kennt.

### F4 Was wird aus der Probe des Zweigs, der nicht läuft? (ADR-0046)

**Empfehlung A:** Die Probe fällt weg, wie ADR-0046 es unter „Folgen“ ankündigt. Das Modell prüft beide Zweige an ihren Typen und rechnet nur den, der läuft. Die Entscheidung dieses Pakets löst ADR-0046 ab (`supersedes`).

**Warum es offen ist.** ADR-0046 ist versiegelt und sagt: „Das Modell rechnet den Zweig eines `if`, der nicht läuft, probeweise mit, und der Tick behält davon nichts außer den Arten, die die Probe einem `fn` gibt. Hat die Probe einen Wert anderer Art als der Zweig, der läuft, oder scheitert sie an den Signaturen, ist das Programm nicht bestimmt. Hält die Probe an etwas anderem an, gilt der Wert des Zweigs, der läuft. Das Beispiel `(if true 1 false)` von IF-01 ist damit nicht bestimmt.“ Unter „Folgen“ steht: „Mit dem Bau der Typen ([[ADR-0036]]) fällt die Probe weg. [[IF-01]] meldet dann einen Befund, wo das Modell heute anhält, und sein Beispiel `(if true 1 false)` ändert sich noch einmal.“ Mit dem Bau stimmt der vierte Satz nicht mehr, unter jeder Antwort. Einen versiegelten Satz ändert nur eine neue Entscheidung, und die Empfehlung ändert ihn; deshalb bekommt der Punkt eine Karte, obwohl ADR-0046 ihn selbst ankündigt.

**Antworten.**

- **A** Die Probe fällt weg; die neue Entscheidung löst ADR-0046 ganz ab.
- **B** Die Probe bleibt neben den Typen; die neue Entscheidung ersetzt nur den vierten Satz von ADR-0046. Das ändert kein Urteil, denn was die Probe fände, findet die Prüfung der Typen vorher, und es kostet in jedem Tick die Rechnung des zweiten Zweigs.

**Beispiele.**

| Programm | heute | A | B |
| --- | --- | --- | --- |
| `(if true 1 false)` | nicht bestimmt (`signatures`) | `E-TYP-09` in Zeile 1: Die Zweige haben nicht denselben Typ (IF-01, TYPE-04) | ebenso |
| `(if true 1 0.5)` | nicht bestimmt (`signatures`) | 1.0 (TYPE-04) | ebenso |
| `(+ (if true 1 0.5) 0.5)` | nicht bestimmt (`signatures`) | 1.5 | ebenso |
| `(if true 1 (let [a 1.5 b (prev a 0)] b))` | 1, ein bekannter Mangel der Probe | `E-TYP-05` in Zeile 1 (P1) | ebenso |
| `(if true 1 x)` mit einem freien Namen `x` | 1, ein bekannter Mangel der Probe | nicht bestimmt (`library`): Den Typ von `x` kennt das Modell nicht | ebenso |

**Gründe für A.** Was die Probe leisten sollte, zwei Zweige mit verschiedenen Arten zu erkennen, leistet die Prüfung der Typen ohne Rechnung, an beiden Zweigen und auch in einem Zweig, der nie läuft. Beide bekannten Mängel der Probe, die ADR-0046 nennt, verschwinden.

**Gegenposition.** B hält ADR-0046 bis auf einen Satz, falls die Prüfung der Typen eine Lücke hat; die Probe wäre dann ein zweites Netz. Dafür rechnet das Modell in jedem Tick Zweige, deren Wert niemand braucht.

**Folgen unter A (die du nicht genannt hast).** IF-01 und IF-02 verlieren den Code der Probe; IF-01 meldet `(if true 1 false)` mit `E-TYP-09`. Die Erläuterungen, die ADR-0046 in IF-03, NUM-05, TYPE-04, FN-06 und im Kasten `signatures` geändert hat, sagen wieder, was die Typen tun. `(if true 1 x)` ergibt nicht mehr 1, sondern ist nicht bestimmt; das ist ein Urteil, das sich ändert, und gehört zur Klasse des Pull Requests.

## Kleine Fragen

Jede dieser Fragen hat eine Antwort, die ich empfehle, und keine bekommt eine Karte: Keine ändert oder verengt entschiedenen Text, und für keine fand ich eine zweite Lesart, die ein entschiedener Text stützt. Du entscheidest sie mit dem Merge; willst du eine davon auf einer Karte, bekommt sie eine (ADR-0047 Satz 2). Den Wortlaut, der Regel wird, nennt die Tabelle am Ende (N5 bis N20).

| Nr | Frage | Empfehlung |
| --- | --- | --- |
| P1 | Wird an dem, was ein `prev` in seine Zelle schreibt, der Typ der Zelle erwartet? (NR-45) | ja, wie an einem Parameter; so empfiehlt es NR-45 selbst |
| P2 | Was darf ein Vorgabewert sein? | ein Literal oder ein Funktionswert rechnet das Modell; was darüber hinausgeht, wird die neue Frage NR-87 |
| P3 | Sind zwei Records mit gleichen Feldern ein Typ? | nein, der Name zählt |
| P4 | Was tut `with`? | es ersetzt die genannten Felder eines Records |
| P5 | Welcher Code gilt, wenn die Argumente nicht zu den Parametern passen? | immer `E-AUFRUF-01`, auch an den Operatoren über Sammlungen |
| P6 | Darf ein eigener `defop` beliebig viele Argumente nehmen? | nein, es gibt keine Schreibweise dafür |
| P7 | Was muss eine Instanz enthalten? | jede Methode genau einmal, mit der richtigen Zahl von Parametern ohne Typ |
| P8 | Wie heißt eine Methode? | wie ein `defop` (ADR-0040) |
| P9 | Welche Instanz nimmt ein Aufruf einer Methode? | die für den Typ an der Stelle des Typparameters |
| P10 | Wo stehen die Definitionen von Typen? | nur auf oberster Ebene, wie `defop` |
| P11 | Wie heißen Typen, Fälle und Interfaces, und wo gelten ihre Namen? | großgeschrieben, im ganzen Programm |
| P12 | Darf ein Name zweimal in einem Muster stehen? | nein, `E-NAME-02` |
| P13 | Hat `Unit` ein `=`? | nein |
| P14 | Was ist `(list T)` mit einem Typ `T`? | die leere Liste aus `T`, für jeden Typ |

Wo die Beispiele einen Record oder ein Enum brauchen, stehen diese Zeilen davor:

```
(defrecord Dot (id Int) (x Float))
(defenum Form (Kreis (r Float)) (Punkt))
(defop wackeln [(x Float) :wobble (wobble Float :default 0.0)] -> Float
  (+ x wobble))
```

### P1 Der Typ der Zelle an dem, was in sie kommt (NR-45)

**Empfehlung:** An dem Ausdruck, dessen Wert ein `prev` in seine Zelle schreibt, wird der Typ der Zelle erwartet, wie an einem Parameter. Hat er ihn nicht, ist es `E-TYP-05`.

**Warum ohne Karte.** NR-45 fragt es: „Ob an dem Ausdruck, dessen Wert ein `prev` in seine Zelle schreibt, der Typ der Zelle erwartet wird, sagt der Text nicht.“ Die Frage empfiehlt diese Antwort selbst: „Nach F1 B legt jeder Gebrauch den Typ eines Namens mit fest, und eine Zelle mit festem Typ ist ein Gebrauch wie ein Parameter.“ Die andere Antwort machte das `prev` zur einzigen Stelle, an der ein Name seinen Typ nicht von seinem Gebrauch bekommt, gegen TYPE-02. Der Startwert bleibt nach PREV-07 die eine Stelle, an die nichts zurückwirkt.

| Programm | Ergebnis |
| --- | --- |
| `(let [x 1 y (prev x 0.5)] y)` | 0.5, 1.0, 1.0, 1.0: `x` ist ein `Float`, also auch die `1` (NUM-08) |
| `(let [x 1.0 y (prev x 0.5)] y)` | 0.5, 1.0, 1.0, 1.0; das rechnet `spec.py run` heute schon |
| `(let [a 1.5 b (prev a 0)] b)` | `E-TYP-05` in Zeile 1, mit dem Vorschlag `0.0` |
| `(let [x 1 y (prev x true)] y)` | `E-TYP-05` in Zeile 1 |

Heute sagt `spec.py run` zum ersten Programm `not determined  signatures: eine Zelle ist einmal ein Float, einmal ein Int`. Der Code ist der der Probe: Dort meldet `E-TYP-05`, dass der neue Wert einer Zelle nicht den Typ ihres Startwerts hat (F53).

### P2 Vorgabewerte

**Empfehlung:** Nennt ein Aufruf einen benannten Parameter nicht, gilt sein Vorgabewert. Das Modell rechnet Vorgabewerte, die ein Literal oder ein Funktionswert sind. An jedem anderen Ausdruck hinter `:default` hält es an der neuen Frage NR-87.

**Warum ohne Karte.** K1 Regel 6 zeigt nur ein Literal: „Ein benannter Parameter ist Pflicht, außer er trägt einen Vorgabewert: `:wobble (wobble Float :default 0.0)` (N11).“ `kern.md` 3 Nr. 4 erlaubt einen Funktionswert „als Vorgabe eines Parameters“. Ob ein Ausdruck wie `(* 2.0 x)` dort stehen darf, ob er andere Parameter sieht und wo er rechnet, sagt kein Text. Ich wähle das nicht, sondern lege die Frage an (AGENTS.md Regel 5). Im Korpus stehen hinter `:default` an einem `defop` nur Literale (`F42`).

| Programm, nach den Zeilen oben | Ergebnis |
| --- | --- |
| `(wackeln 1.0)` | 1.0 |
| `(wackeln 1.0 :wobble 0.5)` | 1.5 |
| `(defop g [(x Float) :k (k Float :default (* 2.0 x))] -> Float k)` und `(g 1.0)` | nicht bestimmt (NR-87) |

NR-87 hätte drei Antworten: nur Literale und Funktionswerte, sonst ein Fehler; jeder umgebungsfreie Ausdruck, der die Parameter davor sieht und am Aufruf rechnet; jeder Ausdruck, als stünde er am Aufruf. Ich empfehle die erste, weil sie die engste ist und sich später ohne Bruch erweitern lässt.

### P3 Records sind nominal

**Empfehlung:** Zwei Records oder zwei Enums mit verschiedenen Namen sind verschiedene Typen, auch wenn ihre Felder und Fälle gleich sind.

**Warum ohne Karte.** `kern.md` 1.4 sagt von Deklarationen: „der Kopf ist der Record-Typ“; ein Record heißt wie sein Typ. E17 Regel 3 behandelt einen umbenannten Record beim Swap als „folgenlos“, weil Werte dort über Feldnamen abgeglichen werden; das gilt für gespeicherte und lebende Werte über einen Swap hinweg, nicht im Programm. F53 im Fehlerkorpus erwartet einen Fehler, wo `Boid` und `Boid2` sich nur in einem Feld unterscheiden. Ich fand keinen Text, der zwei Typen gleichsetzt, weil ihre Felder gleich sind.

| Programm | Ergebnis |
| --- | --- |
| `(defrecord A (x Float))`, `(defrecord B (x Float))`, `(defop lies [(a A)] -> Float a.x)` und `(lies (B :x 0.5))` | `E-TYP-09` in Zeile 4: ein `B`, wo ein `A` erwartet wird |
| dasselbe mit `(lies (A :x 0.5))` | 0.5 |

### P4 `with`

**Empfehlung:** `(with r :feld wert …)` ist der Wert des Records `r` mit neuen Werten für die genannten Felder. Ein Feld, das der Record nicht hat, und ein Feld zweimal sind `E-TYP-04`, wie im Konstruktor; ist `r` kein Record, ist es `E-TYP-09`.

**Warum ohne Karte.** `kern.md` 1.3 führt `with` unter den eingebauten Operatoren, mit K13: „Record-Update: `(with p :pos … :age …)` statt den ganzen Record neu zu bauen.“ Das Paket Sammlungen gab `with` an „Records, NM“ weiter. Eine zweite Lesart fand ich nicht.

| Programm, nach den Zeilen oben | Ergebnis |
| --- | --- |
| `(let [d (Dot :id 1 :x 0.5) e (with d :x 2.0)] (+ d.x e.x))` | 2.5 |
| `(let [d (Dot :id 1 :x 0.5)] (with d :farbe 2))` | `E-TYP-04` in Zeile 5 |
| `(let [d (Dot :id 1 :x 0.5)] (with d :x 1.0 :x 2.0))` | `E-TYP-04` in Zeile 5 |
| `(with 1 :x 2.0)` | `E-TYP-09` in Zeile 5 |

### P5 Wenn die Argumente nicht zu den Parametern passen

**Empfehlung:** Passen die Argumente eines Aufrufs nicht zu den Parametern, ist es `E-AUFRUF-01`: Ein positionelles Argument fehlt oder ist zu viel, ein Keyword ist kein Parameter, ein benannter Parameter steht zweimal, oder ein benannter Parameter ohne Vorgabe fehlt. Das gilt auch für die Operatoren über Sammlungen. An einem solchen Aufruf meldet der Prüfer nur diesen Fehler, nicht dazu die Typen seiner Argumente.

**Warum ohne Karte.** K1 Regeln 1, 2 und 6 sagen, wie Argumente stehen; welcher Code gilt, wenn nicht, sagt kein entschiedener Text. Die Probe hat `E-AUFRUF-01` dafür (F42). COLL-01 sagt von den Operatoren über Sammlungen: „Weicht ein Aufruf davon ab, sagen die Typen, was gilt“, und unter Z13 von ADR-0052: „Der Code für die unbekannte Angabe `:empty` kommt mit den Signaturen.“

| Programm, nach den Zeilen oben | Ergebnis |
| --- | --- |
| `(wackeln 1.0 :wobble 0.5 :wobble 0.2)` | `E-AUFRUF-01` in Zeile 5 |
| `(wackeln 1.0 :wackel 0.5)` | `E-AUFRUF-01` in Zeile 5 |
| `(wackeln)` | `E-AUFRUF-01` in Zeile 5 |
| `(wackeln 1.0 2.0)` | `E-AUFRUF-01` in Zeile 5 |
| `(defop f [(x Float) :k (k Float)] -> Float (+ x k))` und `(f 1.0)` | `E-AUFRUF-01` in Zeile 2 |
| dasselbe mit `(f 1.0 :k 0.5)` | 1.5 |
| `(range 0 6)` (COLL-01, `09-licht` Zeile 17) | `E-AUFRUF-01` in Zeile 1 |
| `(count (list 1 2) :empty 0)` (COLL-01) | `E-AUFRUF-01` in Zeile 1 |

### P6 Eigene Operatoren haben eine feste Zahl positioneller Parameter

**Empfehlung:** Ein `defop` hat eine feste Zahl positioneller Parameter.

**Warum ohne Karte.** K1 Regel 3 erlaubt „am Ende beliebig viele“ und nennt nur eingebaute Operatoren (`+`, `and`, `list`, `format`, `vec3`). DEFOP-01 zeigt die Schreibweise `(defop name [(p Typ) …] -> Typ körper)`, und keine entschiedene Schreibweise sagt, wie ein `defop` am Ende beliebig viele nimmt. Ohne Schreibweise gibt es keinen solchen `defop`. Wer sie will, schlägt sie als neue Entscheidung vor.

### P7 Eine Instanz ist vollständig

**Empfehlung:** Eine Instanz definiert jede Methode ihres Interfaces genau einmal, mit so vielen Parametern, wie die Methode hat, und ohne Typen; sonst ist es `E-TYP-16`.

**Warum ohne Karte.** `kern.md` 2 Nr. 6 schreibt `(instance Lerp Float (lerp [a b w] …))`: die Parameter ohne Typ, so viele wie in `(lerp [(a t) (b t) (w Float)] -> t)`. Ihre Typen folgen aus dem Interface und dem Typ der Instanz. Was gilt, wenn eine Methode fehlt oder doppelt steht, sagt kein Text; eine andere Lesart als den Fehler fand ich nicht, weil ein Aufruf sonst keinen Körper hätte.

| Programm | Ergebnis |
| --- | --- |
| `(definterface Mischen [t] (mischen [(a t) (b t)] -> t))`, `(instance Mischen Float (mischen [a b] (/ (+ a b) 2.0)))` und `(mischen 1.0 2.0)` | 1.5 |
| dieselbe Instanz mit `(mischen [a] a)` | `E-TYP-16` in Zeile 2 |
| dieselbe Instanz ohne Methode: `(instance Mischen Float)` | `E-TYP-16` in Zeile 2 |
| dieselbe Instanz mit `(mischen [(a Float) (b Float)] a)` | `E-TYP-16` in Zeile 2 |

### P8 Der Name einer Methode

**Empfehlung:** Für den Namen einer Methode gilt, was ADR-0040 für den Namen eines `defop` sagt: Er ist kleingeschrieben und beginnt nicht mit `def`, er gilt im ganzen Programm, ein zweiter `defop` oder eine zweite Methode desselben Namens ist `E-NAME-02`, und er verdeckt einen gleichnamigen Namen der Bibliothek.

**Warum ohne Karte.** Eine Methode wird aufgerufen wie ein `defop`, `(mischen 1.0 2.0)`, und ihr Name steht am selben Ort wie der Name eines `defop`. ADR-0040 sagt es für `defop`; für Methoden sagt es kein Text. Eine zweite Lesart fand ich nicht: Gälte für Methoden etwas anderes, sähe ein Aufruf anders aus, je nachdem, ob er einen `defop` oder eine Methode nennt.

| Programm, nach den Zeilen von P7 | Ergebnis |
| --- | --- |
| dazu `(defop mischen [(x Float)] -> Float x)` | `E-NAME-02` |
| dazu `(definterface Mengen [t] (mischen [(a t)] -> t))` | `E-NAME-02` |
| `(definterface Mischen [t] (Mische [(a t) (b t)] -> t))` | `E-NAME-04` in Zeile 1 |

### P9 Welche Instanz ein Aufruf nimmt

**Empfehlung:** Ein Aufruf einer Methode nimmt die Instanz für den Typ, der an der Stelle des Typparameters steht; gibt es keine, ist es `E-TYP-12`. In einem generischen `defop` sagt `:where`, dass es sie gibt (IFACE-03).

**Warum ohne Karte.** K1 Regel 4 sagt: „Ein Name hat eine Signatur; Überladung nach Typ geht nur über Interfaces.“ IFACE-05 sagt, dass es je Interface und Typ höchstens eine Instanz gibt. Welche ein Aufruf findet, folgt daraus; was gilt, wenn keine da ist, sagt kein Text, und eine andere Lesart als den Fehler fand ich nicht.

| Programm, nach den Zeilen von P7 | Ergebnis |
| --- | --- |
| `(mischen 1.0 2.0)` | 1.5 |
| `(mischen 1 2)` | `E-TYP-12` in Zeile 3: An `t` wird kein `Float` erwartet, die Literale sind also `Int` (NUM-08), und es gibt keine Instanz `(Mischen Int)` |
| `(mischen true false)` | `E-TYP-12` in Zeile 3: keine Instanz `(Mischen Bool)` |

### P10 Definitionen von Typen nur auf oberster Ebene

**Empfehlung:** `defrecord`, `defenum`, `definterface`, `instance` und `derive` stehen nur auf oberster Ebene; anderswo ist es `E-FORM-04`, wie bei einem `defop` (ADR-0024, DEFOP-06).

**Warum ohne Karte.** `kern.md` 1.1 führt die fünf mit `defop` als Definitionen, und TICK-03 zählt sie nicht zu `main`. Für `defop` hat ADR-0024 entschieden, dass er nur auf oberster Ebene steht; für die übrigen Definitionen sagt es kein Text. Ein Typ, der nur in einem Zweig gälte, bräuchte Regeln dafür, wo sein Name gilt; ADR-0024 hat das für `defop` verworfen.

| Programm | Ergebnis |
| --- | --- |
| `(let [a 1] (defrecord P (x Float)) a)` | `E-FORM-04` in Zeile 1 |

### P11 Namen von Typen, Fällen und Interfaces

**Empfehlung:** Der Name eines Records, eines Enums, eines Falls und eines Interfaces beginnt mit einem Großbuchstaben; sonst ist es `E-NAME-04`. Er gilt im ganzen Programm, auch vor seiner Definition, und zwei Definitionen desselben Namens sind `E-NAME-02`. Ob ein solcher Name einen Namen der Bibliothek oder einen Fall eines anderen Enums verdecken darf (H8), gehört zum Namensraum (NH); dort hält das Modell an einem neuen Kasten `type-names`.

**Warum ohne Karte.** `kern.md` 2 Nr. 4 sagt „Fälle großgeschrieben“, TYPE-08 macht einen kleingeschriebenen Namen an der Stelle eines Typs zur Typvariable, und alle Interfaces im Korpus heißen groß. Für `defop` sagt ADR-0040, dass sein Name im ganzen Programm gilt und zwei `E-NAME-02` sind; für Typen sagt es kein Text, und die Gründe von ADR-0040 gelten ebenso.

| Programm | Ergebnis |
| --- | --- |
| `(defop f [(p P)] -> Float p.x)`, `(defrecord P (x Float))` und `(f (P :x 0.5))` | 0.5: `P` gilt schon vor seiner Definition |
| `(defrecord P (x Float))` und `(defenum P (A) (B))` | `E-NAME-02` |
| `(defrecord punkt (x Float))` | `E-NAME-04` in Zeile 1 |
| `(defenum Ampel (Rot) (Gruen))` und `(defenum Farbe (Rot) (Blau))` | nicht bestimmt (`type-names`, H8) |

### P12 Ein Name zweimal in einem Muster

**Empfehlung:** Ein Name zweimal in einem Muster ist `E-NAME-02`, wie im `let` und im `fn` (FN-07).

**Warum ohne Karte.** MATCH-02 sagt: „Ein Name bindet den Wert an seiner Stelle“; zwei Stellen mit demselben Namen bänden zwei Werte an einen Namen. Für `let` und `fn` ist das schon `E-NAME-02`. Die andere Lesart, dass das Muster dann nur passt, wenn beide Werte gleich sind, schlösse ein Literal durch die Hintertür ein, was MATCH-01 ausschließt.

| Programm | Ergebnis |
| --- | --- |
| `(defenum Paar (P (a Float) (b Float)))` und `(match (P 1.0 2.0) ((P x x) x))` | `E-NAME-02` in Zeile 2 |

### P13 `Unit` hat kein `=`

**Empfehlung:** `Unit` hat kein `=`; `=` zwischen zwei Werten vom Typ `Unit` ist `E-TYP-12`.

**Warum ohne Karte.** IFACE-01 zählt auf, was von selbst vergleicht, und `Unit` steht nicht darin. Für Typen der Bibliothek wie Listen sagt die Bibliothek, ob sie `=` haben (NM); `Unit` gehört zum Kern (`kern.md` 2 Nr. 12). Ein Vergleich zweier Wirkungen hat keinen Sinn, den ich finde.

| Programm | Ergebnis |
| --- | --- |
| `(= (nothing) (nothing))` | `E-TYP-12` in Zeile 1; heute `not determined  signatures: = mit () und ()` |

### P14 `(list T)` mit einem Typ

**Empfehlung:** `(list T)` mit einem Typ `T` ist die leere Liste aus `T`, für jeden Typ, auch `(List Int)` und eigene Records.

**Warum ohne Karte.** PREV-08 schreibt `(list Stroke)`, COLL-05 erklärt `(list Int)` als „eine leere Liste aus `Int`“. Heute rechnet das Modell es nur für `Int`, `Float` und `Bool` und hält bei `(list (List Int))` am Kasten `library` an (`library: Operator List in Zeile 1`). Ein Name an dieser Stelle ist ein Typ, wenn er groß geschrieben ist (TYPE-08); eine Liste aus einem einzelnen Wert schreibt man ohnehin `(list x)` mit einem kleingeschriebenen Namen oder einem Literal.

| Programm | Ergebnis |
| --- | --- |
| `(count (list (List Int)))` | 0 |
| `(defrecord Stroke (x Float))` und `(count (append (list Stroke) (list (Stroke :x 0.5))))` | 1 |

## Fragen an die Werkzeuge

Diese Punkte sagen nichts über Fuga, nur was das Modell zeigt, wo es anhält und wo eine Regel steht. Keiner bekommt eine Karte; keiner ändert einen entschiedenen Satz. Wo ein Beispiel einer Regel von ADR-0036 danach anders aussieht, als es heute dasteht, nennt es der Abschnitt „Was der Bau an den Regeln von ADR-0036 ändert“ einzeln.

| Nr | Punkt | Empfehlung |
| --- | --- | --- |
| T1 | Wo ein Fehler der Typen steht | in der Zeile der Stelle, an der der Typ nicht passt; bei zwei Gebräuchen mit zwei Typen (TYPE-03, FN-10) in der Zeile des späteren, und die Meldung nennt beide Zeilen |
| T2 | Wie das Modell neue Werte zeigt | ein Record als `(Dot :id 1 :x 0.5)` mit den Feldern in der Reihenfolge seiner Definition, ein Fall als `(Kreis 2.0)` oder `(Punkt)`, ein String als `"abc"`, ein Keyword als `:a`; Listen und Pools wie heute |
| T3 | Ein großgeschriebener Name an der Stelle eines Typs, den das Programm nicht definiert und den der Kern nicht kennt | das Modell hält am Kasten `library` an, wie an einem Operator der Bibliothek: Es kann nicht wissen, ob die Bibliothek ihn bringt (NM). Nur `Op` ist `E-TYP-03`, weil `kern.md` 3 Nr. 4 sagt: „Einen zweiten Typ gibt es nicht.“ Die Typen des Kerns sind `Int`, `Float`, `Bool`, `String`, `Keyword`, `Unit`, `(List T)` und `(Fn [A] B)` |
| T4 | Ein Record oder ein Fall, den ein Beispiel auf oberster Ebene baut | er ist nach `kern.md` 1.4 und TICK-05 eine Deklaration und gehört nicht zu `main`. Die Beispiele von ADR-0036, die so stehen, bauen ihn im Bau in einem `let`; ihr Ergebnis bleibt, nur ihre Form ändert sich. Was eine Deklaration mit dem Kopf eines eigenen Records oder eines Falls bedeutet, gehört zu NK; dort hält das Modell an, wie TICK-05 es für jede Deklaration sagt |
| T5 | Wo TYPE-12 steht | in `52-defop`, mit seiner Kennung: Der Satz spricht über die Parameter eines `defop`, und der Code dafür steht in diesem Kapitel, das vor `54-types` kommt |
| T6 | Erwartete Fehler im Korpus | die Entscheidung des Pakets führt sie nach ADR-0037 unter `expects`, und die Regeln, deren Einträge sie trägt, nennen sie unter `decisions`. Die Liste steht unter der Tabelle |
| T7 | Was aus den Kästen wird | `signatures` löst sich auf: Was dort an Typen hängt, wird ein Befund; was an einer Signatur der Bibliothek hängt, hält an `library`. Ganz weg fallen `records`, `enums`, `patterns`, `interfaces`, `parameters`, `function-values` und `methods`; `options` verliert `:where`, `rewrites` verliert `derive` und `\|>`, `values` verliert Strings, Keywords, Records und Feldpfade (Maps bleiben). Neu ist `type-names` (P11) |
| T8 | Muster für die kleinen Programme | keine in diesem Paket. Welche Muster dazukommen, behält ADR-0052 dir vor, und das Issue #169 bringt sie nach ADR-0061. Die vorhandenen kleinen Programme bekommen trotzdem viele neue Urteile, weil `signatures` wegfällt: `(+ 1 0.5)` ergibt dann 1.5 statt anzuhalten |

**Zu T6, die Einträge.** Der Treiber des Korpus meldet jedes Programm, das einen Fehler bekommt, und jeden Fehlerfall, der etwas anderes bekommt als seinen Code oder „nicht bestimmt“ (ADR-0037). Nach dem Bau sind das nach meiner Durchsicht diese Stellen; welche der Prüfer wirklich erreicht, zeigt erst der Bau, weil er an Namen der Bibliothek davor anhalten kann. Jede Abweichung von dieser Liste nennt der Pull Request.

| Datei und Zeile | Code | Regel | Grund |
| --- | --- | --- | --- |
| `probe/v2/neu/gut/G06-enum-und-record.fuga` Zeile 11 | `E-TYP-04` | REC-02 | `width` fehlt im Konstruktor; ADR-0036 sagt unter Z2, dass G06 irrt |
| `probe/v2/neu/fehler/F68-funktionstyp-im-record.fuga` | keiner | REC-03 | der Record mit Funktionsfeld allein ist gültig; ADR-0036 sagt unter Z3, dass F68 irrt |
| `korpus/31-daten.fuga` Zeile 35 | `E-TYP-09` | NUM-05 | `(* 0.5 (- i 1))` mit einem `Int` `i` |
| `korpus/24-delegates.fuga` Zeile 51 | `E-TYP-09` | NUM-05 | `(+ 2.0 x)`; `x` ist ein `Int`, weil `tiles` in Zeile 34 `(Fn [Int Int] …)` verlangt |
| `korpus/25-szene3d.fuga` Zeile 27 | `E-TYP-09` | NUM-05 | `(/ i 24.0)` mit einem `Int` `i` |
| `korpus/33-schritte.fuga` Zeile 17 | `E-TYP-09` | NUM-05 | `(* 0.02 i)` mit einem `Int` `i` aus `(range 40)` |
| `korpus/31-daten.fuga` Zeile 22 | `E-AUFRUF-02` | Z1.24 (K1 Regel 7) | `(Branch :len …)` baut einen Fall nach Namen; `kern.md` 10.4 nennt die Stelle |
| `korpus/09-licht.fuga` Zeilen 17 und 18, `korpus/projekt/licht.fuga` Zeilen 5 und 6 | `E-AUFRUF-01` | Z1.19 (K1 Regel 4) | `(range 0 6)` und `(range 6 12)`; `kern.md` 10.4 nennt die Stellen |
| `korpus/17-rauch.fuga` Zeile 54 | `E-TYP-03` | N4 (F3) | `(List Emitter :max 8)`, nur unter F3 A |
| `korpus/22-pga.fuga` Zeile 18 | `E-FORM-03` | IFACE-04 | `(definterface Mul [a b -> c] …)` hat drei Typparameter |
| `korpus/20b-hotswap-nachher.fuga` Zeile 10 | `E-FORM-03` | Z1.2 (`kern.md` 2 Nr. 3) | `(hue Float :default 0.0)`: am Feld gibt es `:else`, nicht `:default` (E17 Regel 4) |
| `korpus/01-julia.fuga` Zeile 44, `korpus/15-strich-leben.fuga` Zeile 63, `korpus/18-klang.fuga` Zeile 63, `korpus/projekt/welt.fuga` Zeile 22 | `E-TYP-07` | die Regel von ADR-0052 zu `append` | ADR-0052 schob sie auf: „Die Einträge kommen mit einer späteren Entscheidung, sobald das Modell diese Befunde meldet“ |
| `korpus/26-schwarm.fuga` Zeilen 36 und 37 | `E-SAMMLUNG-07`, `E-SAMMLUNG-01` | die Regeln von ADR-0052 zu Aggregaten | ebenso; der Prüfer liest `26-schwarm` heute nur bis zu `spatial-grid` und `neighbours` |

Die Fehlerfälle F22 bis F27, F42 bis F44 und F53 der Probe und F05 und F15 des Korpus bekommen ihren Code, soweit der Prüfer die Stelle erreicht; sie brauchen keinen Eintrag.

## Folgerungen zum Bestätigen

Z1 ist entschiedener Text, der wortgleich Regel wird, wie ADR-0036 unter Z11 und „Folgen“ es ankündigt. Z2 bis Z5 folgen aus entschiedenem Text, und ich fand keine zweite Lesart. Keine bekommt eine Karte; du bestätigst sie mit dem Merge.

### Die wortgleichen Sätze (Z1)

Z11 von ADR-0036 nennt „die Schreibweise aus kern 2 Nr. 2 bis 6“, aus kern 3 Nr. 4 „keine Typvariable steht für einen“ Funktionstyp und „Funktionen lassen sich nicht vergleichen und erfüllen kein Interface“, kern 3 Nr. 5 und 7 und „K1 Regeln 1 bis 7“. kern 2 Nr. 2 ist mit DEFOP-01 schon Regel, der erste Satz von K1 Regel 7 mit FN-01. Über Z11 hinaus nehme ich vier Sätze aus kern 3 Nr. 4 dazu (Z1.9 ganz, Z1.10 bis Z1.12), weil die Typen von Funktionswerten mit dem Kasten `function-values` in dieses Paket kommen, dazu NF Abschnitt 3 Punkt 10 Satz 3 (Z1.13), K5 (Z1.25) und K2 (Z1.26, Z1.27), weil `derive` und `|>` Umschreibungen sind, die das Modell ohne Typen nicht auflösen kann. Ein Satz, der zwei Sätze hat, wird zwei Regeln (AGENTS.md Regel 8).

| Nr | Satz | Quelle | Kapitel |
| --- | --- | --- | --- |
| Z1.1 | `(defrecord Dot (id Int) (pos Vec2))`, Felder ohne Vektor. | kern 2 Nr. 3, Satz 1 | 56-records |
| Z1.2 | Angaben am Feld: `:else wert`, `:was [alt …]`; am Record `:version n` (W10, E17). | kern 2 Nr. 3, Satz 2 | 56-records |
| Z1.3 | `(defenum CanvasCmd (Clear) (Erase (id StrokeId)))`, Fälle großgeschrieben. | kern 2 Nr. 4, Satz 1 | 56-records |
| Z1.4 | `Ok`, `Err`, `Some`, `None` ebenso (W10). | kern 2 Nr. 4, Satz 2 | 56-records |
| Z1.5 | `(match wert ((Show l) ausdruck) (_ ausdruck))`: Zweige sind Paare (W10). | kern 2 Nr. 5 | 58-match |
| Z1.6 | `(definterface Lerp [t] (lerp [(a t) (b t) (w Float)] -> t))`, `(instance Lerp Float (lerp [a b w] …))`, `(derive Lerp Look)` (W10). | kern 2 Nr. 6 | 59-interfaces |
| Z1.7 | Eine Typvariable steht für jeden Typ, auch für eine Liste (W4). | kern 3 Nr. 5 | 54-types |
| Z1.8 | Der Startwert eines `prev` bestimmt den Typ der Zelle (E1). | kern 3 Nr. 7 | 40-state |
| Z1.9 | Funktionstypen stehen nur in Signaturen und in Feldern von Deklarationen; keine Typvariable steht für einen; Funktionen lassen sich nicht vergleichen und erfüllen kein Interface. | kern 3 Nr. 4, Nachtrag vom 03.12.2026 | 50-fn |
| Z1.10 | Der Typ ist `(Fn [A] B)`. | ebenda | 50-fn |
| Z1.11 | Eine Form liefert nie eine Funktion, außer `let` und `fn`. | ebenda | 50-fn |
| Z1.12 | Einen zweiten Typ gibt es nicht. | ebenda; der Satz ersetzt „Ein zweiter Typ `Op` für übergebene Operatoren mit Zustand ist Sache von NF“ | 50-fn |
| Z1.13 | Ein benannter Operator passt an einen Funktionsparameter, wenn er rein ist, seine positionellen Parameter passen und alle benannten eine Vorgabe haben. | `nf-abschluss.md` Abschnitt 3 Punkt 10, Satz 3 | 50-fn |
| Z1.14 | Im Parametervektor sind Einträge ohne Keyword positionell und Pflicht, in dieser Reihenfolge. | K1 Regel 1, Satz 1 | 52-defop |
| Z1.15 | Ein Eintrag mit vorangestelltem Keyword ist benannt: `:wobble (wobble Float)`. | K1 Regel 1, Satz 2 | 52-defop |
| Z1.16 | Beim Aufruf stehen zuerst die positionellen Argumente, vollständig, danach die benannten als Paare in beliebiger Reihenfolge. | K1 Regel 2, Satz 1 | 52-defop |
| Z1.17 | Was ein Paar ist, sagt die Signatur: Nach den positionellen Argumenten ist jedes Keyword ein Parametername; davor ist es ein Wert (`(= l.betrieb :closed)`, `(tonemap pic :aces)`). | K1 Regel 2, Satz 2 | 52-defop |
| Z1.18 | Ein Operator hat entweder eine feste Zahl positioneller Parameter oder am Ende beliebig viele (`+`, `and`, `list`, `format`, `vec3`); dann hat er keine benannten. | K1 Regel 3 | 52-defop |
| Z1.19 | Es gibt keine Überladung nach der Anzahl der Argumente. | K1 Regel 4, Satz 1, ohne das vorangestellte „Ergänzung:“ | 52-defop |
| Z1.20 | Ein Name hat eine Signatur; Überladung nach Typ geht nur über Interfaces. | K1 Regel 4, Satz 2 | 52-defop |
| Z1.21 | `\|>` setzt in den ersten positionellen Parameter ein. | K1 Regel 5 | 52-defop |
| Z1.22 | Ein benannter Parameter ist Pflicht, außer er trägt einen Vorgabewert: `:wobble (wobble Float :default 0.0)` (N11). | K1 Regel 6 | 52-defop |
| Z1.23 | Records werden nach Feldnamen gebaut, vollständig (E17). | K1 Regel 7, Satz 2 | 56-records |
| Z1.24 | Der Payload eines Enum-Falls ist positionell, im Muster ebenso (W10). | K1 Regel 7, Satz 3 | 56-records |
| Z1.25 | `derive` ist eine Umschreibung auf `instance`, feldweise, für eine feste Menge von Interfaces der Bibliothek (`Lerp`, `Eq`, `Hash`, `Ord`, …). | K5, Satz 1, ohne die Auszeichnung in Fett | 59-interfaces |
| Z1.26 | `(\|> a (f b))` ist `(f a b)`; `(\|> xs (for-each [x] k))` ist `(for-each [x xs] k)`, der eingesetzte Wert wird die Sammlung des ersten Binders, der keine hat. | K2, Satz 2 | 52-defop |
| Z1.27 | Andere Formen stehen nicht in der Kette. | K2, Satz 3 | 52-defop |

Ohne Regel bleiben: K1 Regel 7 Satz 4 und 5 („Ergänzung: `31` baut einen Fall nach Namen …“ ist eine Notiz zum Korpus, die T6 aufnimmt; ob ein Record führende positionelle Felder erklären darf, „entscheidet NK (X5)“), K1 Regel 8 („Stilregel …, kein Fehler“), der zweite Satz von K5 („Die Menge und die Regel für diskrete Felder gehören zu NM“), K2 Satz 1 und 4 (die Überschrift und „Der Kern hat damit 16 Formen“, eine Zählung, die LET-10 schon auf siebzehn Formen gebracht hat).

### Die übrigen Folgerungen

| Nr | Satz | Grund |
| --- | --- | --- |
| Z2 | `(derive Eq T)` gibt `T` ein `=`, das Feld für Feld vergleicht; hat ein Feld kein `=`, ist das `derive` `E-TYP-12`. | K5 („feldweise“), IFACE-01 |
| Z3 | Ein Feldpfad auf einen Wert, dessen Typ eine Typvariable ist, ist `E-TYP-11`. | kern 3 Nr. 5: Die Typvariable steht für jeden Typ, auch für einen ohne das Feld; der Körper eines generischen `defop` wird für jeden Typ geprüft, nicht je Aufruf, so wie IFACE-03 `:where` an der Definition verlangt |
| Z4 | Jeder Aufruf eines generischen `defop` legt dessen Typvariablen für sich fest. | TYPE-01 („in den Argumenten eines Aufrufs, auch eines generischen“), ADR-0036 F1 B („Generisch ist nur `defop`“) |
| Z5 | Strings und Keywords sind Werte der Typen `String` und `Keyword`. | IFACE-01 nennt beide Typen; K1 Regel 2 nennt ein Keyword vor den benannten Argumenten „einen Wert“ |

### Beispiele zu den Folgerungen

Von Hand gerechnet; wo es `spec.py run` heute schon rechnet, steht es dabei. `Dot`, `Form` und `wackeln` sind die Zeilen vor den kleinen Fragen.

| Nr | Programm | Ergebnis |
| --- | --- | --- |
| Z1.1 | `(defrecord Dot (id Int) (x Float))` und `(let [d (Dot :id 1 :x 0.5)] d.x)` | 0.5 |
| Z1.1 | `(defrecord Dot [(id Int) (x Float)])` | `E-FORM-03` in Zeile 1 |
| Z1.2 | `(defrecord Dot :version 2 (id Int) (x Float :else 0.0 :was [px]))` und `(let [d (Dot :id 1 :x 0.5)] d.x)` | 0.5; die Angaben wirken nur beim Swap (ND) |
| Z1.2 | `(defrecord Dot (id Int) (x Float :default 0.0))` | `E-FORM-03` in Zeile 1, wie in `20b` (T6) |
| Z1.3 | `(defenum Modus (ruhe) (Wild))` | `E-NAME-04` in Zeile 1 |
| Z1.4 | `(Some 1)` | nicht bestimmt (`library`): `Option` gehört zur Bibliothek (NM) |
| Z1.5 | `(match (Punkt) ((Kreis r) r) ((Punkt) 0.0))` | 0.0 |
| Z1.5 | `(match (Punkt) ((Punkt) 0.0 1.0))` | `E-FORM-03` |
| Z1.6 | die Zeilen von P7 und `(mischen 1.0 2.0)` | 1.5 |
| Z1.7 | `(defop erstes [(x t)] -> t x)` und `(count (erstes (list 1 2)))` | 2 |
| Z1.8 | `(let [x (+ (prev x 0) 1)] x)` | 1, 2, 3, 4; das rechnet `spec.py run` heute schon |
| Z1.9 | `(defop behalte [(x t)] -> t x)` und `(behalte (fn [a] (* a 2.0)))` | `E-FUNKTION-03` in Zeile 2 (wie F25) |
| Z1.9 | `(let [f (fn [x] x) g (fn [x] x)] (= f g))` | `E-FUNKTION-04` in Zeile 1 (wie F26) |
| Z1.10 | `(defop zweimal [(f (Fn [Float] Float)) (x Float)] -> Float (f (f x)))` und `(zweimal (fn [v] (* v 2.0)) 1.0)` | 4.0 |
| Z1.11 | `(let [f (if true (fn [x] x) (fn [x] x))] (f 1))` | `E-FUNKTION-01` in Zeile 1 (wie F22) |
| Z1.12 | `(defop je [(f (Op [Float] Float))] -> Float 1.0)` | `E-TYP-03` in Zeile 1 (wie F27) |
| Z1.13 | `zweimal` wie oben, `(defop mal [(x Float) :k (k Float :default 3.0)] -> Float (* x k))` und `(zweimal mal 1.0)` | 9.0 |
| Z1.13 | dasselbe mit `(k Float)` ohne Vorgabe | `E-TYP-09`: `mal` passt nicht an `(Fn [Float] Float)` |
| Z1.14 | `(defop minus [(a Float) (b Float)] -> Float (- a b))` und `(minus 3.0 1.0)` | 2.0 |
| Z1.15 | `(wackeln 1.0 :wobble 0.5)` | 1.5 |
| Z1.16 | `(defop mische [(a Float) (b Float) :gewicht (gewicht Float :default 0.5)] -> Float (+ (* a (- 1.0 gewicht)) (* b gewicht)))` und `(mische 0.2 :gewicht 0.3)` | `E-AUFRUF-01` (wie F42) |
| Z1.17 | `(defrecord Lage (betrieb Keyword))` und `(let [l (Lage :betrieb :closed)] (= l.betrieb :closed))` | `true` |
| Z1.18 | `(count (list 1 :k 2))` | `E-TYP-09`: `:k` ist ein Wert, und eine Liste aus `Int` hat kein Keyword |
| Z1.19 | `(range 0 6)` | `E-AUFRUF-01` |
| Z1.20 | `(defop f [(x Float)] -> Float x)` und `(defop f [(x Int)] -> Int x)` | `E-NAME-02` (ADR-0040) |
| Z1.20 | `(definterface Groesse [t] (groesse [(x t)] -> Float))`, Instanzen für `Float` mit `x` und für `Int` mit `1.0`, dann `(+ (groesse 2.0) (groesse 3))` | 3.0 |
| Z1.21 | `(\|> 1.0 (wackeln :wobble 0.5))` | 1.5 |
| Z1.22 | `(defop f [(x Float) :k (k Float)] -> Float (+ x k))` und `(f 1.0)` | `E-AUFRUF-01` |
| Z1.23 | `(Dot :id 1)` in einem `let` | `E-TYP-04` (wie F44) |
| Z1.23 | `(Dot 1 0.5)` in einem `let` | `E-TYP-04` |
| Z1.24 | `(defenum Tree (Leaf) (Branch (len Float) (turn Float)))` und `(let [t (Branch :len 1.0 :turn 0.2)] 1)` | `E-AUFRUF-02` (wie F43) |
| Z1.24 | `(match (Kreis 2.0) ((Kreis :r r) r) (_ 0.0))` | `E-MUSTER-02` |
| Z1.25 | `(derive Eq Dot)` und `(= (Dot :id 1 :x 0.5) (Dot :id 1 :x 0.5))` | `true` |
| Z1.25 | `(defrecord Look (hell Float))` und `(derive Lerp Look)` | nicht bestimmt (`library`): welche Interfaces `derive` kennt, sagt die Bibliothek (K5) |
| Z1.26 | `(\|> (list 1 2 3) (for-each [x] (* x 2)))` | `[2 4 6]` |
| Z1.27 | `(\|> true (if 1 2))` | `E-FORM-03` |
| Z2 | `(defrecord Paar (a Dot))` und `(derive Eq Paar)`, ohne `(derive Eq Dot)` | `E-TYP-12` am `derive` |
| Z2 | dasselbe mit `(derive Eq Dot)` davor und `(= (Paar :a (Dot :id 1 :x 0.5)) (Paar :a (Dot :id 1 :x 0.5)))` | `true` |
| Z3 | `(defop lage [(x t)] -> Float x.pos)` | `E-TYP-11` in Zeile 1 |
| Z4 | `(defop gleich [(x t)] -> t x)` und `(if (gleich true) (gleich 1) 2)` | 1; bei einem gebundenen `fn` wäre es nach FN-10 ein Fehler |
| Z5 | `(= "a" "a")`, `(= :a :b)` und `"abc"` | `true`, `false` und `"abc"`; heute `not determined  values: Zeile 1` |

## Was der Bau an den Regeln von ADR-0036 ändert

Die Notizen dieser 35 Regeln und von NUM-05 bis NUM-08 sagen in ihrem Text schon, was jedes Beispiel ergeben soll; heute halten die Beispiele an Kästen. Nach dem Bau rechnet das Modell sie, und der Block jedes Beispiels nennt den Wert oder den Befund, den sein Text sagt. Diese Regeln ändern sich darüber hinaus nicht, außer an den Stellen dieser Tabelle. Die Codes stehen unter „Neue Codes und Fragen“.

| Regel | Was sich ändert |
| --- | --- |
| TYPE-01, TYPE-02, TYPE-05 | Die Beispiele mit `rgb`, `lerp` und `Control` halten weiter an `library`: Die Operatoren gehören der Bibliothek (NM), `Control` dem Paket Islands. Jede dieser Regeln behält mindestens ein Beispiel, das das Modell rechnet. `(Punkt :x 1)` und `(Kreis 1)` in TYPE-05 stehen auf oberster Ebene und kommen in ein `let` (T4) |
| TYPE-06, TYPE-07, MATCH-06 bis MATCH-08 | Ihre Beispiele mit einem Loch oder einem fehlenden Zweig halten weiter an `holes`, `(rgb _ 0 0)` in TYPE-06 an `library` und die Beispiele mit `output` in MATCH-08 an `outputs` (62-effects): Was ein Loch und ein fehlender Zweig bedeuten, gehört zu NE. TYPE-06 behält damit kein Beispiel, das das Modell rechnet; `(let [p 1] p.farbe)` in TYPE-07 zeigt `E-TYP-11` |
| TYPE-08, TYPE-09 | Das Beispiel mit `T` und das mit `Flaot` halten an `library` statt einen Fehler zu zeigen (T3); der Text sagt dann, warum. Die Beispiele mit einem kleingeschriebenen Typ in `defrecord` und `defenum` zeigen `E-TYP-03` |
| TYPE-12 | zieht nach `52-defop` (T5) |
| REC-01 | Die zwei Beispiele mit `(Dot …)` auf oberster Ebene kommen in ein `let` (T4) |
| IFACE-01 | `(= (id-of 1) (id-of 1))` hält weiter an `library` |
| IFACE-03 | Alle drei Beispiele mit `smooth` brauchen `exp`, `seconds`, `tick-dt`, `lerp` und `Lerp` und halten weiter an `library`. Dazu kommen drei Beispiele mit `Mischen` aus P7, die die Regel zeigen: `(defop mitte [(x t) (y t)] -> t (mischen x y))` ohne `:where` ist `E-TYP-13` in der Zeile von `mitte`, mit dem Vorschlag `:where [(Mischen t)]`; mit `:where` ergibt `(mitte 1.0 2.0)` 1.5; `(defop glatt [(x t)] -> t (mitte x x))` ohne `:where` ist ebenso `E-TYP-13` |
| IFACE-05 | Das Beispiel mit `(derive Lerp Look)` hält an `library` (Z1.25); die vier übrigen zeigen die Regel |
| PREV-08 | Zwei Beispiele hängen mit `append` ein einzelnes `Stroke` an. Nach ADR-0052 ist das `E-TYP-07` (`append` hängt eine Sammlung an). Im Bau stehen sie als `(append … (list (Stroke :x 0.5)))`, damit sie zeigen, was ihr Text sagt: `E-TYP-01` ohne Typ, 1, 2, 3, 4 mit `(list Stroke)` |
| NUM-05, NUM-06 | Die Erläuterungen zur Probe und zu `one_kind` fallen unter F4 A weg. Die Beispiele mit `ticks=2` geben Werte, soweit sie nicht am Kasten `non-finite` halten, etwa `(let [c (not (prev c true))] (if c 1 0.5))` 0.5, 1.0 |
| IF-01, IF-02, IF-03, FN-06 | Unter F4 A verlieren IF-01 und IF-02 den Code der Probe; die Erläuterungen, die ADR-0046 in IF-03 und FN-06 geändert hat, sagen wieder, was die Typen tun |
| COLL-01 (ADR-0052, entschieden) | Die drei Beispiele an `signatures` zeigen `E-AUFRUF-01` (P5) |
| COLL-05 (ADR-0052, entschieden) | `(count [])` zeigt `E-TYP-01` (F1 A), `(let [xs (prev xs [])] xs)` ebenso, `(count [1 2.0])` ergibt 2: Die `1` ist ein `Float` (TYPE-01, NUM-08) |

## Neue Codes und Fragen

Von der Probe (`probe/v2/fuga_check.py`) übernehme ich `E-TYP-01`, `E-TYP-03`, `E-TYP-04`, `E-TYP-05`, `E-AUFRUF-01`, `E-AUFRUF-02` und `E-FUNKTION-01` bis `E-FUNKTION-04` mit der Bedeutung, die sie dort haben. Neu oder weiter gefasst:

| Code | Wann | zu |
| --- | --- | --- |
| `E-TYP-01` | auch jeder andere Wert, dessen Typ nichts festlegt, und ein gebundener `fn`, dessen Gebrauch einen Parameter nicht festlegt | F1, N1 |
| `E-TYP-03` | auch ein kleingeschriebener Typ in `defrecord` und `defenum` und eine Grenze am Typ einer Liste | TYPE-09, N4 |
| `E-TYP-04` | auch ein Feld zweimal, ein unbekanntes Feld und ein Feld mit `:else`, das im Konstruktor fehlt; auch an `with` | REC-01, REC-02, P4 |
| `E-TYP-05` | auch was ein `prev` in seine Zelle schreibt, wenn es nicht den Typ der Zelle hat | P1, N5 |
| `E-TYP-09` | ein Wert hat nicht den Typ, der an seiner Stelle erwartet wird | IF-04, NUM-05, NUM-06, TYPE-05, P3, P4 |
| `E-TYP-10` | ein Name, den zwei Gebräuche mit zwei Typen brauchen; bei einem gebundenen `fn` mit dem Vorschlag `defop` | TYPE-03, FN-10 |
| `E-TYP-11` | ein Feldpfad auf ein Feld, das der Typ nicht hat, auch auf eine Typvariable | REC-04, Z3 |
| `E-TYP-12` | `=` ohne `=`, und ein Aufruf einer Methode ohne Instanz | IFACE-01, F2, P9, P13, Z2 |
| `E-TYP-13` | ein generischer `defop` braucht ein Interface, das sein `:where` nicht nennt | IFACE-03 |
| `E-TYP-14` | eine zweite Instanz für dasselbe Interface und denselben Typ | IFACE-05 |
| `E-TYP-15` | ein Typ enthält sich selbst, nicht nur in einer Liste | TYPE-11 |
| `E-TYP-16` | eine Instanz, der eine Methode fehlt oder die eine doppelt oder in falscher Gestalt hat | P7 |
| `E-AUFRUF-01` | auch ein benannter Parameter zweimal, ein benannter Parameter ohne Vorgabe, der fehlt, und die Operatoren über Sammlungen | P5 |
| `E-AUFRUF-02` | auch ein Fall ohne Klammern, wo ein Wert steht | ENUM-02 |
| `E-MUSTER-01` | ein Literal als Muster | MATCH-01 |
| `E-MUSTER-02` | ein Fall eines anderen Typs im Muster, oder ein Payload, der nicht vollständig ist | MATCH-04, Z1.24 |
| `E-MUSTER-03` | ein einzelnes Wort im Muster, das wie ein Fall des Typs heißt | MATCH-05 |
| `E-FORM-03` | auch die Schreibweisen dieses Pakets: Typparameter an `defrecord` und `defenum`, mehr als ein Typparameter an einem eigenen Interface, ein Keyword, das nicht wie sein Name heißt, eine Angabe am Feld, die es nicht gibt, ein Zweig von `match`, der kein Paar ist, eine Form in einer Kette von `\|>` | TYPE-10, IFACE-04, TYPE-12, Z1.2, Z1.5, Z1.27 |
| `E-FORM-04` | auch die Definitionen von Typen außerhalb der obersten Ebene | P10 |
| `E-NAME-02` | auch zwei Typen, Fälle oder Methoden desselben Namens und ein Name zweimal in einem Muster | P8, P11, P12 |
| `E-NAME-04` | auch ein Typ, ein Fall oder ein Interface, das klein heißt, und eine Methode, die groß heißt | P8, P11 |

Fragen:

| Frage | Kapitel | was geschieht |
| --- | --- | --- |
| NR-39 | 54-types | beantwortet mit F1 |
| NR-44 | 59-interfaces | beantwortet mit F2 |
| NR-45 | 54-types | beantwortet mit P1 |
| NR-87 | 52-defop | neu: was ein Vorgabewert sein darf, der weder ein Literal noch ein Funktionswert ist, und wo er rechnet (P2) |

Neuer Kasten: `type-names` in `56-records`, für Namen von Typen und Fällen, die einen Namen der Bibliothek oder einen Fall eines anderen Enums treffen (NH, H8; P11). Er nimmt den Satz über H8 aus dem Kasten `enums` auf.

## Nicht in diesem Paket

| Was | wohin | wo das Modell hält |
| --- | --- | --- |
| Typen und Interfaces der Bibliothek: `Option`, `Result`, `Vec2`, `Color`, `Id`, `Lerp`, `Ord`, `Hash`, `=` an Listen, `derive` für andere Interfaces als `Eq` und mehrere in einem (`(derive Eq Hash Besuch)` in `31-daten`, N31.4) | NM | `library` |
| welche Typen der Bibliothek eine Größe tragen, etwa `(Array T n)` und `(Block T n)` (F3) | NM, Raster und GPU, Islands | `library` |
| welche eingebauten Operatoren beliebig viele Argumente nehmen und in welcher Reihenfolge sie rechnen, etwa `(+ 1 2 3)` | NM | `library` |
| Löcher, fehlende Werte, `:develop` (TYPE-06, TYPE-07, MATCH-06 bis MATCH-08) | NE | `holes` |
| NR-40 und NR-42 (Stellen nach N8) | ND | bei den Fragen |
| NR-41 (mehrere Typparameter an einem eigenen Interface) und Instanzen für generische Typen | NJ | bei der Frage |
| Maps | NM | `values` |
| was `:else`, `:was` und `:version` beim Swap tun | ND | das Modell kennt keinen Swap |
| Namen von Typen gegen die Bibliothek und gegen Fälle anderer Enums (H8) | NH | `type-names` |
| `_` an der Stelle eines Parameters im `defop` (NR-48) | Namen | bei der Frage |
| Records mit führenden positionellen Feldern, und was eine Deklaration mit eigenem Record oder Fall als Kopf bedeutet (T4) | NK | `library` |
| eine Liste an einem Port vom Typ `(Array Vec2 40)` in `33-schritte` | Islands, NM | `library` |
| Rekursion | Pull Request 166 | `recursion` |
| Muster für die kleinen Programme (T8) | Issue #169 | |

## Überschneidungen mit offenen Pull Requests

- **Pull Request 166 (Reinheit, ADR-0042).** Er bringt die Methoden in `53-purity` (PURE-22 bis PURE-24: eine Methode ist umgebungsfrei, ein Fehler in ihr steht in der Instanz), engt den Kasten `options` auf `:where` und `:gpu` ein und nimmt die Kästen `context`, `derived` und `recursion` aus dem Modell; dazu fragt er NR-70, wo die Angaben eines `defop` enden. Dieses Paket baut `:where` und die Methoden auf dem, was 166 bringt. 166 sollte vor dem Bau auf `main` sein; sonst baut dieses Paket auf seinem Branch auf, und wer als zweiter landet, gleicht die Haken an.
- **Pull Request 165 (Islands, ADR-0056).** Ports und Controls tragen Typen, `(Block Float 512)` in `04-audio` und `(Array Vec2 40)` in `33-schritte`. Unter F3 A bleibt die Schreibweise mit Größe gültig; unter F3 B ändert sich, was die Beispiele von 165 schreiben dürfen. Die Beispiele von 165 mit Typen der Bibliothek halten an `library`, wie heute.
- **Pull Request 181 (Raster und GPU).** Er gibt die Typen mit Größe und die Grenze im Typ einer Liste hierher (F3) und empfiehlt unter seinem P10 `bounded` als einzigen Weg, eine Liste wechselnder Länge in einen GPU-Körper zu bringen; F3 A passt dazu, F3 C nicht. Texel-Typen und Records aus Texeln für Pools und Raster sind seine; dieses Paket ändert sie nicht.
- **Pull Request 188 (Eintrag zu ADR-0061).** Er legt fest, wie die kleinen Programme wachsen. Dieses Paket fügt keine Muster hinzu (T8), ändert aber viele Urteile über die vorhandenen.
- **ADR-0052 (Sammlungen, entschieden).** Dieses Paket bringt die Einträge unter `expects`, die ADR-0052 verschoben hat (T6), und ändert die Beispiele von COLL-01 und COLL-05 an `signatures` und `NR-39`. Das ist Klasse C.

## Belege

- `python model/spec.py check` an `main` bei c6635fa: „Result: ok“ (1 min 58 s), 485 Notizen, 1637 Beispiele, 57 von 57 Siegeln. `python model/spec.py sources`: 35 von 110 Sätzen mit Regel; ohne Regel aus diesem Bereich `kern.md` 2 Nr. 3 bis 6, 3 Nr. 5 und 7 und 10.2 Nr. 1 bis 6. Mit dem Paket kämen 12 Sätze dazu, also 47 von 110.
- Beispiele an Kästen in den Notizen, gezählt an c6635fa: `library` 165, `signatures` 161, `values` 20, `function-values` 20, `options` 17, `holes` 12, `parameters` 3, `NR-39` 3.
- `spec.py run` an c6635fa, wörtlich (die Ausgabe nach dem Programm): `(count (list))` und `(count [])` `not determined  NR-39: leere Liste ohne Typ in Zeile 1`; `(let [f (fn [x] 1)] 2)` `not determined  signatures: niemand benutzt f aus Zeile 1; den Körper rechnet das Modell nie`; `(if true 1 0.5)` `not determined  signatures: die Zweige des if in Zeile 1 haben verschiedene Arten`; `(= true false)` `not determined  signatures: = mit true und false`; `(= (nothing) (nothing))` `not determined  signatures: = mit () und ()`; `(let [x 1 y (prev x 0.5)] y)` `not determined  signatures: eine Zelle ist einmal ein Float, einmal ein Int`; `(let [xs (prev xs [])] xs)` `not determined  signatures: leerer Startwert ohne Typ in Zeile 1`; `(count [1 2.0])` `not determined  signatures: die Liste in Zeile 1 hat Elemente verschiedener Art`; `(if true 1 x)` und `(if true 1 (let [a 1.5 b (prev a 0)] b))` `values   1, 1, 1, 1`; `(count (list Int))` `values   0, 0, 0, 0`; `(count (list (List Int)))` `not determined  library: Operator List in Zeile 1`; `(defenum Form (Kreis (r Float))) (Kreis 1)` `not determined  library: Operator Kreis in Zeile 1`; `"abc"` und `:a` `not determined  values: Zeile 1`.
- Korpus: In den 161 Dateien unter `korpus/` und `probe/v2/neu/` stehen außerhalb von Kommentaren 56 `defrecord`, 23 `defenum`, 3 `definterface`, 4 `instance`, 2 `derive`, 41 `match`, 22 `with` und 45 Ketten mit `|>`; die Stellen in T6 habe ich einzeln gelesen. G06, F27, F42 bis F44, F53 und F68 nennen ihre Codes in der Zeile `;; ERWARTET:` und ihre Meldungen in `;; MELDUNG:`.
- Codes der Probe: `probe/v2/fuga_check.py`, Regeln `E-TYP-01`, `E-TYP-03`, `E-TYP-04`, `E-TYP-05`, `E-AUFRUF-01`, `E-AUFRUF-02`, `E-FUNKTION-01` bis `E-FUNKTION-04`.
- Rust und Haskell zu F2: `#[derive(PartialEq)]` und `deriving Eq` verlangen die Instanz für jedes Feld; so steht es schon in NR-44.

## Was danach passiert

Nach den Karten baut derselbe Pull Request: die Entscheidung ADR-0063 mit deinen Antworten und den Sätzen dieses Dokuments, die Regeln mit ihren Beispielen und den Code des Modells (ADR-0043 Satz 6). Unter F4 A löst ADR-0063 ADR-0046 ab; sie beantwortet NR-39, NR-44 und NR-45 und legt NR-87 an. Mit deinem Merge sind die 35 Regeln von ADR-0036, NUM-05 bis NUM-08 und alle neuen Regeln `decided` (ADR-0043 Satz 8). Die Kästen aus T7 sind dann zu, und was dieses Paket nicht bringt, hält an den Kästen aus „Nicht in diesem Paket“. Der Pull Request ist Klasse C und kommt auf keine Merge-Liste; er wird nur auf dein „merge PR <n>“ gemergt.

## Wortlaut der neuen Sätze

Jeder Satz wird eine Regel und sagt nur, was die Empfehlung sagt; so zitiert ihn die Entscheidung im Pull Request des Pakets. Der Wortlaut bekommt keine eigene Karte (ADR-0047 Satz 2). Wählst du auf einer Karte eine andere Antwort, steht der neue Wortlaut in einem Nachtrag am Ende, bevor gebaut wird. F4 bringt keinen Satz: Was dort gilt, sagen IF-01 und TYPE-04 schon, und die Entscheidung löst nur ADR-0046 ab. Die Spalte „mehr als in der Empfehlung“ nennt, was ein Satz darüber hinaus festlegt; die letzte Spalte ein Beispiel mit Ergebnis, von Hand gerechnet. Die Sätze von Z1 bis Z5 stehen schon in ihren Tabellen.

| Nr | zu | Satz | mehr als in der Empfehlung | Beispiel |
| --- | --- | --- | --- | --- |
| N1 | F1 | Legt nichts fest, welchen Typ ein Wert hat, ist das `E-TYP-01`, außer bei einem Loch und bei einem `fn`, den niemand benutzt. | gilt auch für einen gebundenen `fn`, dessen Gebrauch einen Parameter nicht festlegt | `(count (list))` ist `E-TYP-01` in Zeile 1 |
| N2 | F2 | Hat ein Payload eines Enums kein `=`, hat das Enum kein `=`. | der Fehler steht am Vergleich, `E-TYP-12` | die Tabelle unter F2 |
| N3 | F3 | Eine Größe steht nur im Typ der Bibliothek, der eine braucht, als ganze Zahl im Text, und zwei Größen sind zwei Typen. | welche Typen das sind, sagt die Bibliothek | `(Array Float 8)`, wo `(Array Float 9)` erwartet wird, ist `E-TYP-09` |
| N4 | F3 | Der Typ einer Liste trägt weder Größe noch Grenze. | der Vorschlag `bounded` in der Meldung | `(defop summe [(xs (List Float :max 4))] -> Float …)` ist `E-TYP-03` |
| N5 | P1 | An dem Ausdruck, dessen Wert ein `prev` in seine Zelle schreibt, wird der Typ der Zelle erwartet. | der Code `E-TYP-05` | `(let [x 1 y (prev x 0.5)] y)` ergibt 0.5, 1.0, 1.0, 1.0 |
| N6 | P2 | Nennt ein Aufruf einen benannten Parameter nicht, gilt sein Vorgabewert. | was ein Vorgabewert sein darf, fragt NR-87 | `(wackeln 1.0)` ergibt 1.0 |
| N7 | P3 | Zwei Records oder zwei Enums mit verschiedenen Namen sind verschiedene Typen, auch wenn ihre Felder und Fälle gleich sind. | | `(lies (B :x 0.5))` ist `E-TYP-09` |
| N8 | P4 | `(with r :feld wert …)` ist der Wert des Records `r` mit neuen Werten für die genannten Felder. | | `(+ d.x e.x)` ergibt 2.5 |
| N9 | P4 | Ein Feld, das der Record nicht hat, und ein Feld zweimal sind an `with` `E-TYP-04`. | ist `r` kein Record, ist es `E-TYP-09` | `(with d :farbe 2)` ist `E-TYP-04` |
| N10 | P5 | Passen die Argumente eines Aufrufs nicht zu den Parametern, ist es `E-AUFRUF-01`: ein positionelles Argument fehlt oder ist zu viel, ein Keyword ist kein Parameter, ein benannter Parameter steht zweimal, oder ein benannter Parameter ohne Vorgabe fehlt. | auch an den Operatoren über Sammlungen; nur dieser Befund an diesem Aufruf | `(range 0 6)` ist `E-AUFRUF-01` |
| N11 | P6 | Ein `defop` hat eine feste Zahl positioneller Parameter. | | `(minus 3.0 1.0 2.0)` ist `E-AUFRUF-01` |
| N12 | P7 | Eine Instanz definiert jede Methode ihres Interfaces genau einmal, mit so vielen Parametern, wie die Methode hat, und ohne Typen; sonst ist es `E-TYP-16`. | | `(instance Mischen Float (mischen [a] a))` ist `E-TYP-16` |
| N13 | P8 | Für den Namen einer Methode gilt, was für den Namen eines `defop` gilt. | ein `defop` und eine Methode desselben Namens sind `E-NAME-02` | `(defop mischen [(x Float)] -> Float x)` neben `Mischen` ist `E-NAME-02` |
| N14 | P9 | Ein Aufruf einer Methode nimmt die Instanz für den Typ an der Stelle des Typparameters; gibt es keine, ist es `E-TYP-12`. | | `(mischen 1.0 2.0)` ergibt 1.5, `(mischen 1 2)` ist `E-TYP-12` |
| N15 | P10 | `defrecord`, `defenum`, `definterface`, `instance` und `derive` stehen nur auf oberster Ebene; anderswo ist es `E-FORM-04`. | | `(let [a 1] (defrecord P (x Float)) a)` ist `E-FORM-04` |
| N16 | P11 | Der Name eines Records, eines Enums, eines Falls und eines Interfaces beginnt mit einem Großbuchstaben; sonst ist es `E-NAME-04`. | | `(defrecord punkt (x Float))` ist `E-NAME-04` |
| N17 | P11 | Ein solcher Name gilt im ganzen Programm, auch vor seiner Definition, und zwei Definitionen desselben Namens sind `E-NAME-02`. | Namen der Bibliothek und Fälle anderer Enums: NH, Kasten `type-names` | `(defrecord P (x Float))` neben `(defenum P (A) (B))` ist `E-NAME-02` |
| N18 | P12 | Ein Name zweimal in einem Muster ist `E-NAME-02`. | | `((P x x) x)` ist `E-NAME-02` |
| N19 | P13 | `Unit` hat kein `=`. | der Code `E-TYP-12` | `(= (nothing) (nothing))` ist `E-TYP-12` |
| N20 | P14 | `(list T)` mit einem Typ `T` ist die leere Liste aus `T`, für jeden Typ. | | `(count (list (List Int)))` ergibt 0 |
