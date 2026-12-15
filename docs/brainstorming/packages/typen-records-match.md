# Typen, Records und `match`: Fragen zum Entscheiden

Paket Typen, Records und `match`, [Issue #189](https://github.com/fugator/fugator/issues/189). Stand vor der ersten Karte: 14.12.2026, geprüft an `main` bei 46fcb5e (mit Pull Request 166), mit den Einwänden eines Reviews eingearbeitet. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Worum es geht

**Umfang.** Das Paket ist der Bau, den ADR-0036 („Werte und Typen“) unter „Folgen“ ankündigt: „Der Bau bringt Typen, Records, Enums, `match` und Interfaces in einem Zug ins Modell, mit den Beispielen dieser Regeln, und macht die Sätze von Z11 zu Regeln mit ihrer Quelle in `kern.md`.“ Z11 nennt die Schreibweise aus `kern.md` 2 Nr. 2 bis 6, aus 3 Nr. 4 die Sätze über Funktionstypen, 3 Nr. 5 und 7 und die Regeln 1 bis 7 von K1 (`kern.md` 10.2). Dazu kommt, was ADR-0036 an derselben Stelle sagt: „Die Typen am `defop`, die der Bau von `defop` ausließ, kommen mit dem Bau dieses Bereichs.“ Damit gehören zum Paket:

- die 35 Regeln, die ADR-0036 trägt: TYPE-01 bis TYPE-12, REC-01 bis REC-04, ENUM-01 und ENUM-02, MATCH-01 bis MATCH-08, IFACE-01 bis IFACE-05, IF-04, PREV-07, PREV-08 und FN-10;
- NUM-05 bis NUM-08 aus ADR-0017, deren Beispiele heute an den Signaturen halten;
- die Funktionswerte über den Delegate hinaus (Kasten `function-values` in 50-fn), benannte Parameter und Vorgabewerte (Kasten `parameters` in 52-defop), `:where` (Kasten `options`), Methoden (Kasten `methods` in 53-purity) und `derive` (K5);
- die offenen Fragen NR-39 (ein Typ, den nichts festlegt), NR-44 (`=` an einem Enum, dessen Payload kein `=` hat) und NR-45 (der Typ der Zelle an dem, was ein `prev` schreibt);
- was die Pakete Sammlungen und Raster und GPU an „die Typen“ weitergegeben haben: `with` (K13), der Code für einen Aufruf mit falschen Argumenten, Typen mit Größe (K20) und die Grenze im Typ einer Liste (NR12 in `formal.md`).

**Stand.** Auf `main` bei 46fcb5e meldet `python model/spec.py check` „Result: ok“. Das Modell prüft keine Typen. Es kennt Zahlen, `Bool`, Listen, Pools, Events, `fn` als Delegate und `defop` ohne benannte Parameter. Zu `(if true 1 0.5)` sagt `spec.py run` `not determined  signatures: die Zweige des if in Zeile 1 haben verschiedene Arten`, zu `(= true false)` `not determined  signatures: = mit true und false`, zu `"abc"` und `:a` `not determined  values: Zeile 1`, und an `defrecord`, `defenum`, `match`, `definterface`, `instance` und `derive` hält es an wie an jedem Kopf, den es nicht kennt (`library`). 160 Beispiele in den Notizen halten am Kasten `signatures`, 20 an `values`, 3 an `parameters`, 6 an `options` und 20 an `function-values`; 45 der Beispiele an `signatures` und `values` gehören zu 29 entschiedenen Regeln (Abschnitt „Was der Bau an entschiedenen Regeln ändert“). `spec.py sources` zählt 38 von 110 nummerierten Sätzen mit Regel; aus `kern.md` 2 Nr. 3 bis 6, 3 Nr. 5 und 7 und 10.2 Nr. 1 bis 6 (K1 Regeln 1 bis 6) hat keiner eine.

**So liest du es.** F1 bis F4 bekommen je eine Karte: F1 ist eine Wurzel, F2 und F4 ändern entschiedenen Text, F3 ist zweifelhaft (der nächste Abschnitt, „Einteilung“, sagt warum). Die kleinen Fragen P1 bis P15, die Fragen an die Werkzeuge T1 bis T8, die Folgerungen Z1 bis Z6, der Wortlaut N1 bis N23 und die neuen Ergebnisse der Beispiele entschiedener Regeln bekommen keine Karte. Du entscheidest sie mit dem Merge des Pull Requests dieses Pakets; die Entscheidung und „For Johannes“ nennen dann jeden einzeln mit den Regeln, in die er eingeht (ADR-0047 Satz 4). Willst du einen davon auf einer Karte, bekommt er eine (ADR-0047 Satz 2). Weil das Modell an Typen, Records, Enums und `match` anhält, habe ich die Werte von Hand aus den Sätzen gerechnet. Wo `spec.py run` heute schon rechnet, steht das dabei. Was ich lese, ohne dass ein Satz es sagt, heißt „Lesart“.

**Was entschieden ist und was du hier siehst.** ADR-0036 ist entschieden und versiegelt; das Paket fragt nichts davon neu. Zu den Folgerungen Z1 bis Z14 hast du am 10.12.2026 auf der Karte gewählt: „Sie werden Regeln mit Beispielen; wortgleiche Sätze bleiben proposed, bis du sie im Bau-PR gesehen hast.“ Dieses Paket ist dieser Bau-PR. Die 35 Regeln von ADR-0036 werden aber nicht mit seinem Merge `decided`. ADR-0043 sagt unter „Zusagen“: „Was Johannes auf den Karten der vier Pakete vom 10.12.2026 wählte, bleibt: Ihre Regeln bringt kein Pull Request eines Themenpakets nach diesen Sätzen, also gilt für sie Satz 8 von [[ADR-0007]] im ersten Teil, und sie bleiben `proposed`, bis er sie gesehen hat, wie die Karten es sagen.“ ADR-0007 Satz 8 lautet: „Eine Regel, deren Wortlaut in entschiedenem Text steht, ist `proposed`, bis Johannes die Notiz mit ihren Beispielen gesehen hat.“ Für NUM-05 bis NUM-08 aus ADR-0017 gilt derselbe Satz. Deshalb lege ich dir nach dem Bau und vor dem Merge eine Lesefassung dieser 39 Notizen vor, mit den Beispielen, die das Modell dann rechnet. Was du darin mit deinen Worten bestätigst, setze ich im Pull Request auf `decided` und schreibe deine Worte mit Datum in seinen Text (Skill `record-decision`, „Proposed rules he has seen“); was du nicht bestätigst, bleibt `proposed`. Dafür gibt es keine Karte, denn der Merge zählt hier nicht als „gesehen“. Wo ein Beispiel einer dieser Regeln nach dem Bau etwas anderes zeigt, als ihr Text heute sagt, steht es unter „Was der Bau an den Regeln von ADR-0036 ändert“.

**Zusagen.** Typen stehen fest, bevor der erste Tick läuft. Geändert wird vor allem, was heute nicht bestimmt ist oder fälschlich einen Wert hat. Eine Ausnahme kenne ich: Unter F4 A wird ein Programm nicht bestimmt, das heute einen Wert hat, wenn dieser Wert am Typ eines Namens hängt, den das Modell nicht kennt; dazu gehören die zwei entschiedenen Beispiele von IF-02 mit `tempo`. Ob es weitere gibt, zeigt erst `risk` am Bau, über alle kleinen Programme. ZS-10 (Noch einmal gleich) und ZS-19 (Nie im selben Tick) sprechen über Ticks eines laufenden Programms und bleiben unberührt, wie ADR-0036 unter „Zusagen“ schon sagt. Die fünf Gesetze ZS-20 bis ZS-24 (ADR-0049) sprechen über `every-when`, `reset-when`, einen Namen für den ganzen Ausdruck, `if` und `prev`; das Paket ändert keine dieser Formen, nur welche Programme gültig sind. ZS-23 über `if` legt die Probe des Zweigs, der nicht läuft, nicht fest; F4 betrifft sie also nicht. Eine versiegelte Entscheidung ändert nur F4: ADR-0046, und mit ihr die Beispiele von IF-02.

## Einteilung: welche Punkte eine Karte bekommen

Eine Karte bekommen die Wurzelfragen und die Konflikte, also Punkte, an denen entschiedene Texte einander widersprechen oder an denen die Empfehlung entschiedenen Text ändert, verengt oder eine Ausnahme von ihm macht. Im Zweifel bekommt ein Punkt eine Karte, ebenso, wenn du es verlangst (ADR-0047 Satz 1 und 2). Die Karten kommen erst, wenn du sagst, dass du bereit bist, eine nach der anderen in dieser Reihenfolge.

| Karte | Punkt | Art | entschiedener Text, den er berührt |
| --- | --- | --- | --- |
| 1 | F1 Ein Typ, den nichts festlegt (NR-39) | Wurzel: trägt N1, die Fehler an leeren Werten (PREV-08, COLL-05), den Rest von NR-26 und jede Stelle, an der ein Typ offen bliebe | PREV-08: „ein leerer Startwert braucht seinen Typ, wie `(list Stroke)`“; COLL-05; FN-08: „Ein `fn`, den niemand benutzt, hat noch keine Gestalt, und das ist kein Fehler.“ |
| 2 | F2 `=` an einem Enum, dessen Payload kein `=` hat (NR-44) | Konflikt: Beide Antworten verengen entschiedenen Text, A den Satz über Enums in IFACE-01, B die Schreibweise von `defenum`. | IFACE-01: „Zahlen, `Bool`, `String`, `Keyword`, `Id` und Enums vergleichen von selbst; ein Record erst nach `(derive Eq …)`.“ IFACE-02: „Ein Enum vergleicht Fall und Payload, wenn jeder Payload `=` hat.“ |
| 3 | F3 Größe und Grenze im Typ (K20, NR12) | Zweifel: Kein entschiedener Text sagt, ob ein Typ eine Zahl trägt. Zwei Pakete haben die Frage hierher gegeben, und ein Programm des Korpus wird je nach Antwort ein Fehler. | E10: „Typen: 0 Dimensionen → Wert, 1 → `Array`, Textur → `Image`“; COLL-06: „Eine `Seq` hat den Typ einer Liste“ |
| 4 | F4 Die Probe des Zweigs, der nicht läuft, und ein Name, den das Modell nicht kennt (ADR-0046) | Konflikt: Die Empfehlung ersetzt eine versiegelte Entscheidung und ändert die zwei entschiedenen Beispiele von IF-02, die du mit ADR-0046 behalten hast. | ADR-0046: „Das Modell rechnet den Zweig eines `if`, der nicht läuft, probeweise mit, …“, „Hält die Probe an etwas anderem an, gilt der Wert des Zweigs, der läuft.“ und „Das Beispiel `(if true 1 false)` von IF-01 ist damit nicht bestimmt.“; IF-02: `(if (< 1 2) 1 tempo)` ergibt 1 |

Ohne Karte bleiben die Punkte, bei denen ich keinen entschiedenen Text fand, den sie ändern oder verengen, und keinen Widerspruch:

- P1 bis P15: Sie beantworten, was kein Text sagt, und folgen dabei entschiedenem Text, meist ADR-0036, ADR-0040 oder ADR-0052. P1 beantwortet die offene Frage NR-45 so, wie sie selbst empfiehlt; ihre Empfehlung folgt aus TYPE-02. P2 legt NR-87 als neue Frage an, statt etwas zu wählen. P5 gibt `E-AUFRUF-01` nur, wo keine Regel einen anderen Code nennt, und lässt so die Codes von ADR-0052 stehen.
- T1 bis T8: Sie betreffen nur das Werkzeug, also was das Modell zeigt, wo es anhält und wo eine Regel steht, und sagen nichts über Fuga.
- Z1 bis Z6: Z1 ist entschiedener Text, der wortgleich Regel wird, in 27 Sätzen (Z1.1 bis Z1.27). Z2 bis Z6 folgen aus entschiedenem Text, und ich finde keine zweite Lesart.
- Der Wortlaut N1 bis N23: Er sagt, was die Empfehlungen sagen, zu denen er gehört.
- Die 45 Beispiele von 29 entschiedenen Regeln, die heute an `signatures` und `values` halten, und die drei mit `defenum` in EACH-21 und EACH-24: Jedes neue Ergebnis folgt aus dem Satz seiner Regel und einem Code dieses Pakets; keines sagt etwas anderes als der Satz. Anders steht es um die zwei Beispiele von IF-02 mit `tempo`: Sie haben heute einen Wert, und was aus ihnen wird, fragt F4.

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
| `[a b c]` ist eine Liste; eine `Seq` hat den Typ einer Liste; eine Sammlung, wo ein Element erwartet wird, ist `E-TYP-06`; ein Element an der Stelle von `ys` in `(append xs ys)` ist `E-TYP-07` | ADR-0052 | COLL-03, COLL-05, COLL-06, COLL-27 |
| Die Operatoren über Sammlungen gehören zur Bibliothek und nehmen die Arten, die kern 5 und E11 ihnen nennen; dass ein Name dort über mehrere Arten geht, ist eine Ausnahme von K1 Regel 4 (P11 von ADR-0052) | ADR-0052 | COLL-01 |
| Ein Aggregat mit Delegate ist `E-SAMMLUNG-07`; `mean`, `min-of` und `max-of` ohne `:else` sind `E-SAMMLUNG-01`; `iterate-until` ohne `:max` ist `E-SCHLEIFE-01`; Schlüssel sind `Int`, `String`, `Id` und Enums, jeder andere Typ ist `E-TYP-02` | ADR-0052 | COLL-42, COLL-46 bis COLL-49, EACH-20 bis EACH-24 |
| Jede Kernform hat genau die Schreibweise, die ihr Kapitel nennt; alles andere ist `E-FORM-03` | ADR-0014 | FORM-01 |
| Der Name eines `defop` gilt im ganzen Programm, auch vor seiner Definition; ein gleichnamiger Name der Bibliothek meint ihn; zwei `defop` mit demselben Namen sind `E-NAME-02`; ein `defop` heißt klein und nicht `def…` | ADR-0040 | DEFOP-07, DEFOP-08, DEFOP-11, DEFOP-12 und die übrigen Regeln von ADR-0040 |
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
| `(let [xs (list)] 2)`: eine Bindung, die niemand braucht | `E-TYP-01`; anders als ein `fn` (FN-08) ist ein leerer Wert nicht ausgenommen | 2 | 2 |
| `(let [f (fn [x] 1)] (f (list)))` | `E-TYP-01` an `(list)` | 1 | 1 |
| `(defop leer [] -> (List t) (list))` und `(count (leer))`: Der Aufruf legt `t` nicht fest | `E-TYP-01` in Zeile 2 | 0 | 0 |
| `(sum (list))` | `E-TYP-01` | `E-TYP-01`: Der Wert wäre 0 bei `Int` und 0.0 bei `Float` | `E-TYP-09`: `Unit` ist keine Zahl |
| `(let [xs (list)] (count (append xs [1])))` | 1: `append` legt `Int` fest | 1 | 1 |
| `(let [f (fn [x] 1)] 2)` | 2 (FN-08) | 2 | 2 |
| `(defop leer [] -> (List Int) (list))` und `(count (leer))` | 0: Das Ergebnis des `defop` legt den Typ fest | 0 | 0 |

Heute sagt `spec.py run` zu `(count (list))`, `(count [])` und `(let [xs (list)] 2)` `not determined  NR-39: leere Liste ohne Typ in Zeile 1`, zu `(let [f (fn [x] 1)] 2)` `not determined  signatures: niemand benutzt f aus Zeile 1; den Körper rechnet das Modell nie`.

**Gründe für A.**

- Es ist dieselbe Regel wie am Startwert (PREV-08), und der Fehlerkorpus denkt schon so: F05 meldet „Der Startwert (list) hat keinen Elementtyp. Schreibe (list Stroke).“
- Die Engine braucht für jeden Wert eine Gestalt im Speicher. Unter B bräuchte sie eine eigene Darstellung für Werte, deren Typ offen ist.
- Wo B die Grenze zieht, ob der Wert vom Typ abhängt, ist schwer zu sehen: `(count (list))` ginge, `(sum (list))` nicht.

**Gegenposition.** `(count (list))` ist harmlos; sein Wert ist für jeden Typ derselbe. Haskell und OCaml nehmen solche Programme an, Rust und Swift verlangen den Typ. C wählt still einen Typ, und ändert ein späterer Gebrauch ihn, erscheint ein Fehler an anderer Stelle.

**Folgen unter A (die du nicht genannt hast).**

1. `E-TYP-01` meldet jeden Wert, dessen Typ nichts festlegt, nicht nur den Startwert; die Meldung nennt die Stelle und schlägt den Typ in der Schreibweise vor, die sie braucht, etwa `(list Float)`.
2. Legt der Gebrauch eines gebundenen `fn` einen Parameter nicht fest, dann legt auch nichts den Typ des Arguments fest, und `E-TYP-01` steht am Argument: `(let [f (fn [x] 1)] (f (list)))`. Das braucht keinen eigenen Satz. Damit ist auch der offene Rest von NR-26 beantwortet.
3. Jeder Aufruf eines generischen `defop` legt dessen Typvariablen für sich fest, soweit seine Argumente und die Stelle des Aufrufs sie festlegen (Z4). Steht eine Typvariable nur im Ergebnis und legt auch der Gebrauch sie nicht fest, wie `t` in `(count (leer))` oben, ist der Aufruf ein Wert, dessen Typ nichts festlegt, und unter A `E-TYP-01`.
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

**Warum es offen ist.** Kein entschiedener Text sagt, ob ein Typ eine Zahl trägt. Der Befund K20 nennt „Typen `(Block Float 512)` und `(Array Float 8)` mit Größe im Typ“; er hat das Gewicht B und ist nicht entschieden. E10 sagt vom `readback` „1 → `Array`“, ohne Größe. `ne-abschluss.md` nennt in Abschnitt 8.2, wo es sagt, welche Werte als leicht zählen, „kleine Arrays fester Größe“. `formal.md` fragt in NR12: „Gibt es die Grenze im Typ noch (`(List Emitter :max 8)` in `17`), oder nur `(bounded liste n)`?“ Das Paket Sammlungen gab `(Array T n)` weiter: „Raster und GPU (E10); die Typen mit Größe mit K20“. Das Paket Raster und GPU gibt `(Array T n)`, Typen mit Größe und „eine Grenze im Typ wie `(List Emitter :max 8)` oder `(Seq T :max n)` (N26.2)“ weiter an „Typen (K20), wie das Paket Sammlungen es schon dorthin gab“. Dort empfiehlt P10 schon, dass eine Liste wechselnder Länge in einem GPU-Körper nur über `bounded` lesbar ist: „ihr Typ `(List T)` nennt keine Länge“. Diese Empfehlung ist noch nicht entschieden; sie wird es mit dem Merge von Pull Request 181. Die Frage ist zweifelhaft, weil keine Lesart aus entschiedenem Text folgt und `17-rauch` je nach Antwort ein Fehler wird.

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

- Ein Array fester Größe ist ein Wert fester Größe: Er passt in eine Zelle, einen Uniform und einen Port, und `ne-abschluss.md` zählt „kleine Arrays fester Größe“ zu den leichten Werten. WGSL schreibt die Größe eines Arrays in den Typ.
- Eine Grenze am Typ der Liste wiederholte `bounded`, das E11 schon als Quelle einer `Seq` entschieden hat; mit A gibt es dafür einen Weg statt zwei, und das Paket Raster und GPU liest es unter P10 schon so.
- `17-rauch` braucht die Grenze nur, um eine Liste auf die GPU zu bringen; das leistet `bounded` am Aufruf.

**Gegenposition.** Unter C steht die Grenze an der Signatur, wo sie jeder sieht, der den Operator aufruft, und `17-rauch` bleibt gültig. Unter B gibt es keine Zahlen im Typ, und ein Operator über `Array` nimmt jede Länge; dafür müsste jede Rechnung über zwei Arrays zur Laufzeit prüfen, ob ihre Längen passen.

**Folgen unter A (die du nicht genannt hast).**

1. `17-rauch` Zeile 54 wird ein Fehler. Die Entscheidung führt ihn nach ADR-0037 unter `expects`, sobald der Prüfer die Stelle liest; die Datei bleibt, wie sie ist.
2. NR12 aus `formal.md` ist beantwortet: nur `bounded`.
3. Was die Zahl in `(Array T n)` beim `readback` ist, sagt das Paket Raster und GPU; welche Typen der Bibliothek eine Größe brauchen, sagt die Bibliothek (NM). Hier gilt nur, dass sie dann im Typ steht.
4. `33-schritte` sendet eine Liste an einen Port vom Typ `(Array Vec2 40)`. Unter jeder Antwort ist eine Liste kein `Array`; ob `send` eine Liste zu einem Array macht, sagt kein Text. Das gehört zu den Ports (Paket Islands, Pull Request 165) und zur Bibliothek; bis dahin hält das Modell am Kasten `library` an, weil es `Array` nicht kennt.

### F4 Was wird aus der Probe des Zweigs, der nicht läuft, und aus einem Namen, den das Modell nicht kennt? (ADR-0046)

**Empfehlung A:** Die Probe fällt weg, wie ADR-0046 es unter „Folgen“ ankündigt. Das Modell prüft beide Zweige an ihren Typen und rechnet nur den, der läuft. Hängt der Typ eines Ausdrucks an einem Namen, den das Modell nicht kennt, etwa an einem Namen der Bibliothek, ist das Programm nicht bestimmt, auch wenn der Name in einem Zweig steht, der nicht läuft. Die zwei Beispiele von IF-02 mit `tempo` werden damit nicht bestimmt. Die Entscheidung dieses Pakets löst ADR-0046 ab (`supersedes`).

**Warum es offen ist.** ADR-0046 ist versiegelt und sagt: „Das Modell rechnet den Zweig eines `if`, der nicht läuft, probeweise mit, und der Tick behält davon nichts außer den Arten, die die Probe einem `fn` gibt. Hat die Probe einen Wert anderer Art als der Zweig, der läuft, oder scheitert sie an den Signaturen, ist das Programm nicht bestimmt. Hält die Probe an etwas anderem an, gilt der Wert des Zweigs, der läuft. Das Beispiel `(if true 1 false)` von IF-01 ist damit nicht bestimmt.“ Unter „Folgen“ steht: „Mit dem Bau der Typen ([[ADR-0036]]) fällt die Probe weg. [[IF-01]] meldet dann einen Befund, wo das Modell heute anhält, und sein Beispiel `(if true 1 false)` ändert sich noch einmal.“ Mit dem Bau stimmt der vierte Satz nicht mehr, unter jeder Antwort.

Mit den Typen kommt eine zweite Frage dazu, die ADR-0046 nicht stellt. IF-02 ist entschieden: „Eine Form braucht ihre Bedingung und nur den Zweig oder Körper, der läuft.“ Seine Beispiele sind `(if (< 1 2) 1 tempo)` mit dem Wert 1 und `(if (< 2 1) tempo 2)` mit dem Wert 2. `tempo` kennt das Modell nicht. Nach TYPE-04 bekommen die Zweige ihren Typ mit dem Ausdruck, und nach NUM-08 ist ein Zahlliteral ohne Punkt ein `Float`, wo ein `Float` erwartet wird. Ist `tempo` ein `Float`, ist der Wert des ersten Beispiels also 1.0, nicht 1; ist es ein `Bool`, ist das Programm ein Fehler nach IF-01. Mit Typen hängt der Wert an etwas, das das Modell nicht weiß. Heute rechnet es 1, weil der dritte Satz von ADR-0046 gilt. Du hast diese Antwort am 10.12.2026 gewählt („Ja, wo es die Art sieht“) und dabei die Gegenposition verworfen, die auch dort anhält, wo das Modell die Art nicht sieht; ADR-0046 nennt als einen ihrer Preise, „die zwei entschiedenen Beispiele von [[IF-02]] ändern sich mit“. Die Empfehlung ändert also eine versiegelte Entscheidung und zwei entschiedene Beispiele. Deshalb bekommt der Punkt eine Karte.

**Antworten.**

- **A** Die Probe fällt weg. Was am Typ eines Namens hängt, den das Modell nicht kennt, ist nicht bestimmt, in jedem Zweig. Die Beispiele von IF-02 mit `tempo` werden nicht bestimmt, und IF-02 bekommt zwei Beispiele, die seinen Satz ohne unbekannten Namen zeigen.
- **B** Die Probe fällt weg. Hält die Prüfung der Typen nur in einem Zweig an, der nicht läuft, und dort nur an einem Namen, den das Modell nicht kennt, gilt der Wert des Zweigs, der läuft, wie heute nach dem dritten Satz von ADR-0046. Die Beispiele von IF-02 bleiben 1 und 2.

**Beispiele.** Die Spalte „heute“ rechnet `spec.py run` an 46fcb5e.

| Programm | heute | A | B |
| --- | --- | --- | --- |
| `(if true 1 false)` (IF-01) | nicht bestimmt (`signatures`) | `E-TYP-09` in Zeile 1: Die Zweige haben nicht denselben Typ (IF-01, TYPE-04) | ebenso |
| `(if true 1 0.5)` (IF-01) | nicht bestimmt (`signatures`) | 1.0 (TYPE-04) | ebenso |
| `(+ (if true 1 0.5) 0.5)` | nicht bestimmt (`signatures`) | 1.5 | ebenso |
| `(if true 1 (let [a 1.5 b (prev a 0)] b))` | 1, ein bekannter Mangel der Probe | `E-TYP-05` in Zeile 1 (P1) | ebenso |
| `(if (< 1 2) 1 tempo)` (IF-02, entschieden) | 1 | nicht bestimmt (`library`): Ist `tempo` ein `Float`, ist der Wert 1.0 | 1 |
| `(if (< 2 1) tempo 2)` (IF-02, entschieden) | 2 | nicht bestimmt (`library`) | 2 |
| `(if true 1 x)` mit einem freien Namen `x` | 1 | nicht bestimmt (`library`) | 1 |
| `(if (< 1 2) 1.0 (/ 1.0 0.0))` | 1.0 | 1.0: Der Zweig mit der Division durch 0.0 wird nicht gerechnet (IF-02) | ebenso |
| `(if (< 2 1) (/ 1.0 0.0) 2.0)` | 2.0 | 2.0 | ebenso |

**Gründe für A.**

- Mit Typen sieht das Modell, dass der Wert von `(if (< 1 2) 1 tempo)` am Typ von `tempo` hängt: 1 bei einem `Int`, 1.0 bei einem `Float`, ein Fehler bei einem `Bool`. Unter B gibt es einen dieser Werte aus, ohne zu wissen, ob er stimmt. Bringt die Bibliothek `tempo` später als `Float`, hätte das Modell 1 gesagt, wo die Engine 1.0 rechnet; nach ADR-0054 richtet sich die Engine aber nach dem Modell.
- Was die Probe leisten sollte, zwei Zweige mit verschiedenen Arten zu erkennen, leistet die Prüfung der Typen ohne Rechnung, an beiden Zweigen und auch in einem Zweig, der nie läuft. Beide bekannten Mängel der Probe, die ADR-0046 nennt, verschwinden.
- Der Satz von IF-02 bleibt wahr und lässt sich ohne unbekannten Namen zeigen, wie die letzten zwei Zeilen der Tabelle.

**Gegenposition.** Unter B bleiben die zwei Beispiele von IF-02, wie sie entschieden sind, und kein Programm, das heute an einem unbekannten Namen in einem Zweig, der nicht läuft, einen Wert hat, verliert ihn; mit diesem Ziel hast du ADR-0046 gewählt. Solange die Bibliothek `tempo` nicht bringt, ist ein solches Programm ohnehin nicht fertig. Die Probe neben den Typen zu behalten, ändert unter keiner der beiden Antworten ein Urteil und kostet in jedem Tick die Rechnung des zweiten Zweigs; deshalb steht es nicht als eigene Antwort da.

**Folgen unter A (die du nicht genannt hast).**

1. IF-01 und IF-02 verlieren den Code der Probe; IF-01 meldet `(if true 1 false)` mit `E-TYP-09`. Die Erläuterungen, die ADR-0046 in IF-03, NUM-05, TYPE-04, FN-06 und im Kasten `signatures` geändert hat, sagen wieder, was die Typen tun.
2. Die zwei Beispiele von IF-02 mit `tempo` erwarten `clean open=library`. Dazu bekommt IF-02 die Beispiele `(if (< 1 2) 1.0 (/ 1.0 0.0))` mit 1.0 und `(if (< 2 1) (/ 1.0 0.0) 2.0)` mit 2.0.
3. `(if true 1 x)` ergibt nicht mehr 1, sondern ist nicht bestimmt. Wie viele kleine Programme so ihren Wert verlieren, zeigt `risk` erst am Bau. Jedes ist ein Urteil, das sich ändert, und gehört zur Klasse des Pull Requests, die ohnehin C ist.

## Kleine Fragen

Jede dieser Fragen hat eine Antwort, die ich empfehle, und keine bekommt eine Karte: Keine ändert oder verengt entschiedenen Text, und für keine fand ich eine zweite Lesart, die ein entschiedener Text stützt. Du entscheidest sie mit dem Merge; willst du eine davon auf einer Karte, bekommt sie eine (ADR-0047 Satz 2). Den Wortlaut, der Regel wird, nennt die Tabelle am Ende (N5 bis N23).

| Nr | Frage | Empfehlung |
| --- | --- | --- |
| P1 | Wird an dem, was ein `prev` in seine Zelle schreibt, der Typ der Zelle erwartet? (NR-45) | ja, wie an einem Parameter; so empfiehlt es NR-45 selbst |
| P2 | Was darf ein Vorgabewert sein? | ein Literal oder ein Funktionswert rechnet das Modell; was darüber hinausgeht, wird die neue Frage NR-87 |
| P3 | Sind zwei Records mit gleichen Feldern ein Typ? | nein, der Name zählt |
| P4 | Was tut `with`? | es ersetzt die genannten Felder eines Records |
| P5 | Welcher Code gilt, wenn die Argumente nicht zu den Parametern passen? | `E-AUFRUF-01`, wo keine Regel einen anderen Code nennt; die Codes von ADR-0052 bleiben |
| P6 | Darf ein eigener `defop` beliebig viele Argumente nehmen? | nein, es gibt keine Schreibweise dafür |
| P7 | Was muss eine Instanz enthalten? | jede Methode genau einmal, mit der richtigen Zahl von Parametern ohne Typ |
| P8 | Wie heißt eine Methode? | wie ein `defop` (ADR-0040) |
| P9 | Welche Instanz nimmt ein Aufruf einer Methode? | die für den Typ an der Stelle des Typparameters |
| P10 | Wo stehen die Definitionen von Typen? | nur auf oberster Ebene, wie `defop` |
| P11 | Wie heißen Typen, Fälle und Interfaces, und wo gelten ihre Namen? | großgeschrieben, im ganzen Programm |
| P12 | Darf ein Name zweimal in einem Muster stehen? | nein, `E-NAME-02` |
| P13 | Hat `Unit` ein `=`? | nein |
| P14 | Was ist `(list T)` mit einem Typ `T`? | die leere Liste aus `T`, für jeden Typ |
| P15 | Welcher Code gilt, wenn ein Element steht, wo eine Sammlung erwartet wird? | `E-TYP-07`, wie an der Stelle von `ys` in `append` |

Wo die Beispiele einen Record oder ein Enum brauchen, stehen diese Zeilen davor:

```
(defrecord Dot (id Int) (x Float))
(defenum Form (Kreis (r Float)) (Punkt))
(defop wackeln [(x Float) :wobble (wobble Float :default 0.0)] -> Float
  (+ x wobble))
```

### P1 Der Typ der Zelle an dem, was in sie kommt (NR-45)

**Empfehlung:** An dem Ausdruck, dessen Wert ein `prev` in seine Zelle schreibt, wird der Typ der Zelle erwartet, wie an einem Parameter. Hat er ihn nicht, heißt der Fehler `E-TYP-05`, auch wo NUM-05 oder NUM-06 ihn begründen; an jeder anderen Stelle heißt ein Wert, der nicht den erwarteten Typ hat, `E-TYP-09`.

**Warum ohne Karte.** NR-45 fragt es: „Ob an dem Ausdruck, dessen Wert ein `prev` in seine Zelle schreibt, der Typ der Zelle erwartet wird, sagt der Text nicht.“ Die Frage empfiehlt diese Antwort selbst: „Nach F1 B legt jeder Gebrauch den Typ eines Namens mit fest, und eine Zelle mit festem Typ ist ein Gebrauch wie ein Parameter.“ Die andere Antwort machte das `prev` zur einzigen Stelle, an der ein Name seinen Typ nicht von seinem Gebrauch bekommt, gegen TYPE-02. Der Startwert bleibt nach PREV-07 die eine Stelle, an die nichts zurückwirkt. Antwort A von NR-45 sagt von `(let [a 1.5 b (prev a 0)] b)`, es sei „ein Fehler nach [[NUM-06]]“. Das bleibt wahr: NUM-06 macht es zum Fehler, und weil die Stelle eine Zelle ist, heißt er `E-TYP-05`, wie in der Probe, wo `E-TYP-05` meldet, dass der neue Wert einer Zelle nicht den Typ ihres Startwerts hat (F53). Einen Code wähle ich damit über NR-45 hinaus; eine zweite Lesart, die ein Text stützt, fand ich nicht.

| Programm | Ergebnis |
| --- | --- |
| `(let [x 1 y (prev x 0.5)] y)` | 0.5, 1.0, 1.0, 1.0: `x` ist ein `Float`, also auch die `1` (NUM-08) |
| `(let [x 1.0 y (prev x 0.5)] y)` | 0.5, 1.0, 1.0, 1.0; das rechnet `spec.py run` heute schon |
| `(let [a 1.5 b (prev a 0)] b)` (wie NUM-06) | `E-TYP-05` in Zeile 1, mit dem Vorschlag `0.0` |
| `(let [x 1 y (prev x true)] y)` | `E-TYP-05` in Zeile 1 |
| `(let [x 1.5] (+ x 1))` | 2.5: Die `1` ist ein `Float` (NUM-07, NUM-08) |
| `(let [x 1.5] (range x))` | `E-TYP-09` in Zeile 1: ein `Float`, wo ein `Int` erwartet wird (NUM-06), an einem Parameter, nicht an einer Zelle |

Heute sagt `spec.py run` zum ersten Programm `not determined  signatures: eine Zelle ist einmal ein Float, einmal ein Int`.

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

**Warum ohne Karte.** `kern.md` 1.4 sagt von Deklarationen: „der Kopf ist der Record-Typ“; ein Record heißt wie sein Typ. E17 Regel 3 behandelt einen umbenannten Record beim Swap als „folgenlos“, weil Werte dort über Feldnamen abgeglichen werden; das gilt für gespeicherte und lebende Werte über einen Swap hinweg, nicht im Programm. Ich fand keinen Text, der zwei Typen gleichsetzt, weil ihre Felder gleich sind.

| Programm | Ergebnis |
| --- | --- |
| `(defrecord A (x Float))`, `(defrecord B (x Float))`, `(defop lies [(a A)] -> Float a.x)` und `(lies (B :x 0.5))` | `E-TYP-09` in Zeile 4: ein `B`, wo ein `A` erwartet wird |
| dasselbe mit `(lies (A :x 0.5))` | 0.5 |

### P4 `with`

**Empfehlung:** `(with r :feld wert …)` ist der Wert des Records `r` mit neuen Werten für die genannten Felder. Ein Feld, das der Record nicht hat, und ein Feld zweimal sind `E-TYP-04`, wie im Konstruktor; ist `r` kein Record, ist es `E-TYP-09` (N21).

**Warum ohne Karte.** `kern.md` 1.3 führt `with` unter den eingebauten Operatoren, mit K13: „Record-Update: `(with p :pos … :age …)` statt den ganzen Record neu zu bauen.“ Das Paket Sammlungen gab `with` an „Records, NM“ weiter. Eine zweite Lesart fand ich nicht.

| Programm, nach den Zeilen oben | Ergebnis |
| --- | --- |
| `(let [d (Dot :id 1 :x 0.5) e (with d :x 2.0)] (+ d.x e.x))` | 2.5 |
| `(let [d (Dot :id 1 :x 0.5)] (with d :farbe 2))` | `E-TYP-04` in Zeile 5 |
| `(let [d (Dot :id 1 :x 0.5)] (with d :x 1.0 :x 2.0))` | `E-TYP-04` in Zeile 5 |
| `(with 1 :x 2.0)` | `E-TYP-09` in Zeile 5 |

### P5 Wenn die Argumente nicht zu den Parametern passen

**Empfehlung:** Passen die Argumente eines Aufrufs nicht zu den Parametern und nennt keine Regel einen anderen Code dafür, ist es `E-AUFRUF-01`: Ein positionelles Argument fehlt oder ist zu viel, ein Keyword ist kein Parameter, ein benannter Parameter steht zweimal oder ohne Wert, oder ein benannter Parameter ohne Vorgabe fehlt. Das gilt für eigene Operatoren, Methoden und die Operatoren der Bibliothek, auch die über Sammlungen. Wo eine entschiedene Regel einen Code nennt, bleibt er: Ein Aggregat mit Delegate ist `E-SAMMLUNG-07` (COLL-47), `mean`, `min-of` und `max-of` ohne `:else` sind `E-SAMMLUNG-01` (COLL-49), und `iterate-until` ohne `:max` ist `E-SCHLEIFE-01` (COLL-42). Andere Befunde am selben Aufruf, etwa zu den Typen seiner Argumente, meldet der Prüfer daneben.

**Warum ohne Karte.** K1 Regeln 1, 2 und 6 sagen, wie Argumente stehen. Welcher Code gilt, wenn sie es nicht tun, sagen entschiedene Texte nur für die drei Fälle aus ADR-0052; das Modell meldet sie heute schon. Die Empfehlung lässt sie stehen und gibt allen übrigen den Code der Probe, `E-AUFRUF-01` (F42). COLL-01 sagt von den Operatoren über Sammlungen: „Weicht ein Aufruf davon ab, sagen die Typen, was gilt“, und Z13 im Dokument des Pakets Sammlungen, das ADR-0052 entschieden hat, sagt: „Der Code für die unbekannte Angabe `:empty` kommt mit den Signaturen.“ Das ist `E-AUFRUF-01`.

| Programm | Ergebnis |
| --- | --- |
| nach den Zeilen oben: `(wackeln 1.0 :wobble 0.5 :wobble 0.2)` | `E-AUFRUF-01` in Zeile 5 |
| nach den Zeilen oben: `(wackeln 1.0 :wackel 0.5)` | `E-AUFRUF-01` in Zeile 5 |
| nach den Zeilen oben: `(wackeln)` | `E-AUFRUF-01` in Zeile 5 |
| nach den Zeilen oben: `(wackeln 1.0 2.0)` | `E-AUFRUF-01` in Zeile 5 |
| für sich: `(defop f [(x Float) :k (k Float)] -> Float (+ x k))` und `(f 1.0)` | `E-AUFRUF-01` in Zeile 2 |
| dasselbe mit `(f 1.0 :k 0.5)` | 1.5 |
| für sich: `(range 0 6)` (COLL-01) | `E-AUFRUF-01` in Zeile 1 |
| für sich: `(count (list 1 2) :empty 0)` (COLL-01) | `E-AUFRUF-01` in Zeile 1 |
| für sich: `(iterate 1 3 (fn [s i] (* s 2)) :max)` (COLL-01) | `E-AUFRUF-01` in Zeile 1: `:max` ohne Wert |
| für sich: `(sum (list 1 2) (fn [x] x))` (COLL-47) | `E-SAMMLUNG-07` in Zeile 1, wie heute; kein `E-AUFRUF-01` |
| für sich: `(mean (list 1.0))` (COLL-49) | `E-SAMMLUNG-01` in Zeile 1, wie heute |
| für sich: `(iterate-until 0 (fn [x i] (+ x 1)) (fn [x] (< 3 x)))` (COLL-42) | `E-SCHLEIFE-01` in Zeile 1, wie heute |
| für sich: `(mean (list 1.0) (fn [x] x) :empty 0.0)`, gebaut wie `26-schwarm` Zeile 36 | `E-SAMMLUNG-07`, `E-SAMMLUNG-01` und für `:empty` `E-AUFRUF-01`, alle in Zeile 1; heute die ersten zwei und dann `not determined  signatures: die Angabe :empty an mean in Zeile 1` |
| für sich: `(defop mische [(a Float) (b Float) :gewicht (gewicht Float :default 0.5)] -> Float (+ (* a (- 1.0 gewicht)) (* b gewicht)))` und `(mische 0.2 :gewicht 0.3)` (wie F42) | `E-TYP-09` und `E-AUFRUF-01` in Zeile 2: Das Keyword steht, bevor die positionellen Argumente vollständig sind, und ist nach K1 Regel 2 ein Wert, ein `Keyword`, wo ein `Float` erwartet wird; die `0.3` ist dann ein drittes positionelles Argument |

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

**Empfehlung:** Für den Namen einer Methode gilt, was ADR-0040 für den Namen eines `defop` sagt: Er ist kleingeschrieben und beginnt nicht mit `def`, er gilt im ganzen Programm, ein zweiter `defop` oder eine zweite Methode desselben Namens ist `E-NAME-02`, und er verdeckt einen gleichnamigen Namen der Bibliothek. Dass ein `defop` und eine Methode desselben Namens `E-NAME-02` sind, folgt aus ADR-0040 nicht, weil dort nur von zwei `defop` die Rede ist; das sagt ein eigener Satz, N22.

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

**Warum ohne Karte.** `kern.md` 1.1 führt `defrecord`, `defenum`, `definterface` und `instance` mit `defop` als Definitionen, und TICK-03 zählt sie nicht zu `main`; `derive` ist nach `kern.md` 1.2 eine Umschreibung auf `instance` und steht deshalb, wo eine `instance` steht. Für `defop` hat ADR-0024 entschieden, dass er nur auf oberster Ebene steht; für die übrigen Definitionen sagt es kein Text. Ein Typ, der nur in einem Zweig gälte, bräuchte Regeln dafür, wo sein Name gilt; ADR-0024 hat das für `defop` verworfen.

| Programm | Ergebnis |
| --- | --- |
| `(let [a 1] (defrecord P (x Float)))` | `E-FORM-04` in Zeile 1, wie `(let [a 1] (defop f [(x Int)] -> Int x))`, das das Modell heute schon so meldet |

### P11 Namen von Typen, Fällen und Interfaces

**Empfehlung:** Der Name eines Records, eines Enums, eines Falls und eines Interfaces beginnt mit einem Großbuchstaben; sonst ist es `E-NAME-04`. Er gilt im ganzen Programm, auch vor seiner Definition. Zwei Records, Enums oder Interfaces desselben Namens sind `E-NAME-02`, ebenso zwei Fälle desselben Namens in einem Enum. Heißt ein Fall wie ein Fall eines anderen Enums (H8) oder wie ein Record, ein Enum oder ein Interface, oder trifft ein solcher Name einen Namen der Bibliothek, gehört das zum Namensraum (NH); dort hält das Modell an einem neuen Kasten `type-names`, wie heute der Kasten `enums` es für H8 sagt.

**Warum ohne Karte.** `kern.md` 2 Nr. 4 sagt „Fälle großgeschrieben“, TYPE-08 macht einen kleingeschriebenen Namen an der Stelle eines Typs zur Typvariable, und alle Interfaces im Korpus heißen groß. Für `defop` sagt ADR-0040, dass sein Name im ganzen Programm gilt und zwei `E-NAME-02` sind; für Typen sagt es kein Text, und die Gründe von ADR-0040 gelten ebenso.

| Programm | Ergebnis |
| --- | --- |
| `(defop f [(p P)] -> Float p.x)`, `(defrecord P (x Float))` und `(f (P :x 0.5))` | 0.5: `P` gilt schon vor seiner Definition |
| `(defrecord P (x Float))` und `(defenum P (A) (B))` | `E-NAME-02` |
| `(defrecord punkt (x Float))` | `E-NAME-04` in Zeile 1 |
| `(defenum Ampel (Rot) (Gruen))` und `(defenum Farbe (Rot) (Blau))` | nicht bestimmt (`type-names`, H8) |
| `(defenum Ampel (Rot) (Rot))` | `E-NAME-02` in Zeile 1 |
| `(defrecord Rot (x Float))` und `(defenum Ampel (Rot) (Gruen))` | nicht bestimmt (`type-names`) |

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

### P15 Ein Element, wo eine Sammlung erwartet wird

**Empfehlung:** Ein Element, wo eine Sammlung erwartet wird, ist `E-TYP-07`.

**Warum ohne Karte.** COLL-03 gibt der einen Richtung einen Code: „Wer eine Sammlung übergibt, wo ein Element erwartet wird, bekommt `E-TYP-06` mit dem Vorschlag `for-each`“. Für die andere nennt COLL-27 `E-TYP-07` nur an der Stelle von `ys` in `(append xs ys)`. Das Dokument des Pakets Sammlungen gab `E-TYP-07` auch einem `fold`, dessen zweites Argument eine Zahl ist: `(fold (list 1 2) 10 (fn [a x] (- a x)))` (ADR-0052, „Ergebnisse, die das Modell nicht zeigt“, Zeile zu P10). Die Empfehlung macht das zur Regel für jede Stelle, an der eine Sammlung erwartet wird; eine Lesart, die einer dieser Stellen einen anderen Code gibt, fand ich nicht.

| Programm | Ergebnis |
| --- | --- |
| `(for-each [x 5] x)` (EACH-05) | `E-TYP-07` in Zeile 1 |
| `(sum 5)` (COLL-46) | `E-TYP-07` in Zeile 1 |
| `(append 1 [2])` (COLL-22) | `E-TYP-07` in Zeile 1 |
| `(append (list 1 2) 3)` (COLL-27) | `E-TYP-07` in Zeile 1, mit dem Vorschlag `(list 3)` |

## Fragen an die Werkzeuge

Diese Punkte sagen nichts über Fuga, nur was das Modell zeigt, wo es anhält und wo eine Regel steht. Keiner bekommt eine Karte; keiner ändert einen entschiedenen Satz. Wo ein Beispiel einer Regel von ADR-0036 danach anders aussieht, als es heute dasteht, nennt es der Abschnitt „Was der Bau an den Regeln von ADR-0036 ändert“ einzeln.

| Nr | Punkt | Empfehlung |
| --- | --- | --- |
| T1 | Wo ein Fehler der Typen steht | in der Zeile der Stelle, an der der Typ nicht passt; bei zwei Gebräuchen mit zwei Typen (TYPE-03, FN-10) in der Zeile des späteren, und die Meldung nennt beide Zeilen |
| T2 | Wie das Modell neue Werte zeigt | ein Record als `(Dot :id 1 :x 0.5)` mit den Feldern in der Reihenfolge seiner Definition, ein Fall als `(Kreis 2.0)` oder `(Punkt)`, ein String als `"abc"`, ein Keyword als `:a`; Listen und Pools wie heute |
| T3 | Ein großgeschriebener Name an der Stelle eines Typs, den das Programm nicht definiert | Das Modell kennt die Typen, die entschiedener Text nennt: `Int` und `Float` (NUM-01, NUM-02), `Bool` (IF-04), `String`, `Keyword` und `Id` (IFACE-01), `Unit` (`kern.md` 2 Nr. 12), `(List T)` (PREV-08, COLL-05), `(Events T)` (EACH-30) und `(Fn [A] B)` (`kern.md` 3 Nr. 4), dazu die Records, Enums und Interfaces des Programms. Werte vom Typ `Id` und Events bringen nur die Bibliothek und die Ports; dort hält das Modell an `library` an. `Op` und `Seq` sind `E-TYP-03`, weil entschiedener Text sagt, dass es sie als Typ nicht gibt: „Einen zweiten Typ gibt es nicht.“ (`kern.md` 3 Nr. 4) und „Eine `Seq` hat den Typ einer Liste“ (COLL-06); das Dokument des Pakets Sammlungen gab `(defop f [(xs (Seq Int))] -> Int (count xs))` den Fehler eines unbekannten Typs. An jedem anderen Namen hält das Modell am Kasten `library` an, weil es nicht wissen kann, ob die Bibliothek ihn bringt (NM). Das sagt, was das Modell kennt, nicht, welche Typen Fuga hat |
| T4 | Woher das Modell die Signaturen der eingebauten Operatoren nimmt | aus den Sätzen, die sie nennen: die Rechenzeichen und Vergleiche aus NUM-05 bis NUM-09, `pool`, `range`, `bounded`, `fold`, `iterate`, die Aggregate und die übrigen Operatoren über Sammlungen aus COLL-01 mit kern 5 und E11. Es trägt die Typen in die Tabelle `OPERATIONS` in 64-collections ein, die heute nur die Zahl der Argumente und die Angaben kennt. Welche Keywords ein Parameter nimmt, der ein Keyword erwartet, wie `:overflow` an `pool`, sagt die Bibliothek: K1 gibt NM vor, „Ein Parameter, der ein Keyword erwartet, nennt die erlaubte Menge“. An einem anderen Keyword als dem, das ein entschiedener Satz nennt, hält das Modell deshalb an `library` an |
| T5 | Wo TYPE-12 steht | in `52-defop`, mit seiner Kennung: Der Satz spricht über die Parameter eines `defop`, und der Code dafür steht in diesem Kapitel, das vor `54-types` kommt |
| T6 | Erwartete Fehler im Korpus | die Entscheidung des Pakets führt sie nach ADR-0037 unter `expects`. Jede Regel, die ein Eintrag nennt, muss ADR-0063 unter `decisions` nennen (ADR-0037); bei den neuen Regeln des Pakets ist das ohnehin so, bei REC-02, REC-03 und NUM-05 kommt ADR-0063 dazu, weil sie festlegt, was ihr Wortlaut im Korpus trifft, und dafür keine eigene Regel hat. So sagt es Schritt 3 des Skills `record-decision` für die enge Lesart von `decisions`, die du am 10.12.2026 gewählt hast. Die Liste steht unter der Tabelle |
| T7 | Was aus den Kästen wird | `signatures` löst sich auf: Was dort an Typen hängt, wird ein Befund oder ein Wert; was an einer Signatur oder einem Typ der Bibliothek hängt, hält an `library`. Ganz weg fallen `records`, `enums`, `patterns`, `interfaces`, `parameters`, `function-values` und `methods`; `options` behält nur `:gpu` (Paket Raster und GPU), `rewrites` verliert `derive` und `\|>`, `values` verliert Strings, Keywords, Records und Feldpfade und behält Maps und einen Feldpfad, vor dessen erstem Punkt kein Name steht (LET-07: „was er ist, sagt erst das Kapitel der Feldpfade“). Neu ist `type-names` (P11) |
| T8 | Muster für die kleinen Programme | keine in diesem Paket, und bisher plant sie niemand: Das Issue #169 ist geschlossen, und Pull Request 188 bringt die 19 Muster von ADR-0061 nur für 30-names, 62-effects und 64-collections. Für `defrecord`, `defenum`, `match`, `definterface`, `instance`, `with` und `\|>` gäbe es damit keine kleinen Programme, und die Zusagen ZS-20 bis ZS-24 sähen diese Formen nicht, obwohl der Skill `extend-model` in Schritt 6 für jede neue Form Muster verlangt. ADR-0052 sagt: „Ob und welche Muster dazukommen, entscheidet Johannes; ein späterer Pull Request bringt sie.“ Ich biete dir dafür nach dem Merge ein eigenes Issue nach ADR-0061 an; dieses Paket bringt keine, damit die Zeit von `check` nicht ohne dein Wort wächst. Die vorhandenen kleinen Programme bekommen trotzdem viele neue Urteile, weil `signatures` wegfällt: `(+ 1 0.5)` ergibt dann 1.5 statt anzuhalten |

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
| `korpus/17-rauch.fuga` Zeile 54 | `E-TYP-03` | N4 (F3) | `(List Emitter :max 8)`, nur unter F3 A |
| `korpus/20b-hotswap-nachher.fuga` Zeile 10 | `E-FORM-03` | Z1.2 (`kern.md` 2 Nr. 3) | `(hue Float :default 0.0)`: am Feld gibt es `:else`, nicht `:default` (E17 Regel 4) |
| `korpus/01-julia.fuga` Zeile 44, `korpus/15-strich-leben.fuga` Zeile 63, `korpus/18-klang.fuga` Zeile 63, `korpus/projekt/welt.fuga` Zeile 22 | `E-TYP-07` | N23 (P15) | `append` mit einem einzelnen Element. ADR-0052 schob diese Einträge auf: „Die Einträge kommen mit einer späteren Entscheidung, sobald das Modell diese Befunde meldet“. COLL-27 sagt dasselbe für genau diese Stelle; die Einträge nennen N23, damit COLL-27, eine entschiedene Regel, ADR-0063 nicht unter `decisions` nennen muss |
| `korpus/26-schwarm.fuga` Zeilen 36 und 37 | `E-SAMMLUNG-07`, `E-SAMMLUNG-01`, `E-AUFRUF-01` | COLL-47, COLL-49, N10 | `(mean nb (fn [o] o.pos) :empty b.pos)`: ein Delegate, kein `:else` und die unbekannte Angabe `:empty` (P5). Nur, wenn der Prüfer die Zeilen erreicht; heute liest er `26-schwarm` nur bis zu `spatial-grid` und `neighbours`, und ein Eintrag, an dem das Programm nicht bestimmt ist, wäre ein Mangel (ADR-0037). Erreicht er sie, nennen COLL-47 und COLL-49 ADR-0063 unter `decisions`; das ändert eine Eigenschaft zweier entschiedener Regeln und steht unter „Was der Bau an entschiedenen Regeln ändert“ |

Keinen Eintrag bekommen zwei Stellen aus der ersten Fassung dieses Dokuments:

- `korpus/22-pga.fuga` Zeile 18, `(definterface Mul [a b -> c] …)`: Nach P1 von ADR-0036 und der offenen Frage NR-41 hält das Modell an mehr als einem Typparameter eines eigenen Interface an; das ist nicht bestimmt und kein Fehler.
- `korpus/09-licht.fuga` Zeilen 17 und 18 und `korpus/projekt/licht.fuga` Zeilen 5 und 6, `(range 0 6)` und `(range 6 12)`: Sie stehen in einer Deklaration auf oberster Ebene, `(Group … (Sel …))`, und dort hält das Modell an (Z6, TICK-05). `kern.md` 10.4 nennt die Stellen; einen Eintrag bekommen sie erst, wenn NK sagt, was eine Deklaration ist.

Die Fehlerfälle F22 bis F27, F42 bis F44 und F53 der Probe und F05 und F15 des Korpus bekommen ihren Code, soweit der Prüfer die Stelle erreicht; sie brauchen keinen Eintrag. F26 bekommt unter F1 A neben `E-FUNKTION-04` auch `E-TYP-01`, weil nichts die Parameter seiner zwei `fn` festlegt, und F42 neben `E-AUFRUF-01` auch `E-TYP-09` (P5); der Treiber nimmt das an, solange der erwartete Code dabei ist.

## Folgerungen zum Bestätigen

Z1 ist entschiedener Text, der wortgleich Regel wird, wie ADR-0036 unter Z11 und „Folgen“ es ankündigt. Z2 bis Z6 folgen aus entschiedenem Text, und ich fand keine zweite Lesart. Keine bekommt eine Karte; du bestätigst sie mit dem Merge.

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
| Z1.25 | `derive` ist eine Umschreibung auf `instance`, feldweise, für eine feste Menge von Interfaces der Bibliothek (`Lerp`, `Eq`, `Hash`, `Ord`, …). | K5, Satz 1, ohne die Auszeichnung in Fett; die Regel nennt die Stelle nicht unter `source` (siehe unten) | 59-interfaces |
| Z1.26 | `(\|> a (f b))` ist `(f a b)`; `(\|> xs (for-each [x] k))` ist `(for-each [x xs] k)`, der eingesetzte Wert wird die Sammlung des ersten Binders, der keine hat. | K2, Satz 2 | 52-defop |
| Z1.27 | Andere Formen stehen nicht in der Kette. | K2, Satz 3 | 52-defop |

Zu einzelnen Sätzen:

- **Z1.9** ist ein Satz mit drei Teilen, und jeder lässt sich für sich verletzen. Er bleibt eine Regel, weil sein zweiter Teil, „keine Typvariable steht für einen“, für sich kein Satz ist und eine Regel ihren Wortlaut wörtlich aus der Quelle nimmt. Jeder Teil bekommt ein eigenes Beispiel (unten).
- **Z1.20** steht neben einer entschiedenen Ausnahme: Auf der Karte zu P11 von ADR-0052 hast du auf „Dürfen filter, fold und die Aggregate unter einem Namen über mehrere Arten gehen?“ „A: ja, als Tabelle der Bibliothek“ gewählt, und COLL-01 sagt: „dass ein Name über mehrere Arten geht, ist hier die Ausnahme, die P11 nennt“. Die Notiz von Z1.20 nennt die Ausnahme, und ihr Code meldet `count` über eine Liste und über einen Pool nicht.
- **Z1.25** steht in `kern.md` mit Fettdruck mitten im Satz: „**K5 `derive` ist eine Umschreibung auf `instance`,** feldweise, …“. Die Prüfung des Wortlauts gleicht nur Leerraum an und fände den Satz ohne die Sterne nicht. Die Regel nennt `kern.md` deshalb nicht unter `source`; sie nennt ADR-0063 unter `decisions`, und ADR-0063 zitiert den Satz mit seiner Stelle.

Ohne Regel bleiben, und die Entscheidung nennt das als Abweichung von Z11 in ADR-0036, nach dem „K1 Regeln 1 bis 7“ wortgleich Regeln werden:

- der dritte Satz von K1 Regel 4, „(Ohne diese Regel wäre Regel 2 nicht eindeutig.)“: Er begründet, sagt aber nichts über ein Programm;
- K1 Regel 7 Satz 4, „Ergänzung: `31` baut einen Fall nach Namen …“: eine Notiz zum Korpus, die T6 als Eintrag zu `31-daten` Zeile 22 aufnimmt;
- K1 Regel 7 Satz 5: Ob ein Record führende positionelle Felder erklären darf, wie es die Deklarationen der Bibliothek tun, „entscheidet NK (X5)“. Für die Records eines Programms gilt Z1.23, also ist `(Dot 1 0.5)` `E-TYP-04`; an Deklarationen der Bibliothek hält das Modell an `library` an. Eine Frage braucht es nicht, weil der Satz die Antwort schon an NK gibt.

Ebenso ohne Regel, aber außerhalb von Z11: K1 Regel 8 („Stilregel …, kein Fehler“), der zweite Satz von K5 („Die Menge und die Regel für diskrete Felder gehören zu NM“), K2 Satz 1 und 4 (die Überschrift und „Der Kern hat damit 16 Formen“, eine Zählung, die LET-10 schon auf siebzehn Formen gebracht hat).

### Die übrigen Folgerungen

| Nr | Satz | Grund |
| --- | --- | --- |
| Z2 | `(derive Eq T)` gibt `T` ein `=`, das Feld für Feld vergleicht; hat ein Feld kein `=`, ist das `derive` `E-TYP-12`. | K5 („feldweise“), IFACE-01 |
| Z3 | Ein Feldpfad auf einen Wert, dessen Typ eine Typvariable ist, ist `E-TYP-11`. | kern 3 Nr. 5: Die Typvariable steht für jeden Typ, auch für einen ohne das Feld; der Körper eines generischen `defop` wird für jeden Typ geprüft, nicht je Aufruf, so wie IFACE-03 `:where` an der Definition verlangt |
| Z4 | Jeder Aufruf eines generischen `defop` legt dessen Typvariablen für sich fest. | TYPE-01 („in den Argumenten eines Aufrufs, auch eines generischen“), ADR-0036 F1 B („Generisch ist nur `defop`“) |
| Z5 | Strings und Keywords sind Werte der Typen `String` und `Keyword`. | IFACE-01 nennt beide Typen; K1 Regel 2 nennt ein Keyword vor den benannten Argumenten „einen Wert“ |
| Z6 | Ein Ausdruck auf oberster Ebene, dessen Kopf ein eigener Record oder ein Fall ist, ist eine Deklaration und gehört nicht zu `main`. | `kern.md` 1.4 („der Kopf ist der Record-Typ“) und TICK-05. Die Beispiele von ADR-0036, die einen Record oder einen Fall auf oberster Ebene bauen, bauen ihn im Bau in einem `let`; ihr Ergebnis bleibt, nur ihre Form ändert sich. Was eine solche Deklaration bedeutet, gehört zu NK; dort hält das Modell an, wie TICK-05 es für jede Deklaration sagt |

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
| Z1.9, erster Teil | `(defenum Regel (Mit (Fn [Float] Float)))` | `E-FUNKTION-02` in Zeile 1: ein Funktionstyp im Payload eines Falls, nicht in einer Signatur und nicht im Feld einer Deklaration; so meldet es auch die Probe. Ein Feld mit Funktionstyp in `defrecord` erlaubt dagegen REC-03 |
| Z1.9, zweiter Teil | `(defop behalte [(x t)] -> t x)` und `(behalte (fn [a] (* a 2.0)))` | `E-FUNKTION-03` in Zeile 2 (wie F25) |
| Z1.9, dritter Teil | `(let [f (fn [x] (* x 2.0)) g (fn [x] (* x 2.0))] (= f g))` | `E-FUNKTION-04` in Zeile 1 (wie F26); die Körper legen die Parameter als `Float` fest, sonst käme unter F1 A `E-TYP-01` dazu |
| Z1.10 | `(defop zweimal [(f (Fn [Float] Float)) (x Float)] -> Float (f (f x)))` und `(zweimal (fn [v] (* v 2.0)) 1.0)` | 4.0 |
| Z1.11 | `(let [f (if true (fn [x] x) (fn [x] x))] (f 1))` | `E-FUNKTION-01` in Zeile 1 (wie F22) |
| Z1.12 | `(defop je [(f (Op [Float] Float))] -> Float 1.0)` | `E-TYP-03` in Zeile 1 (wie F27) |
| Z1.13 | `zweimal` wie oben, `(defop mal [(x Float) :k (k Float :default 3.0)] -> Float (* x k))` und `(zweimal mal 1.0)` | 9.0 |
| Z1.13 | dasselbe mit `(k Float)` ohne Vorgabe | `E-TYP-09`: `mal` passt nicht an `(Fn [Float] Float)` |
| Z1.14 | `(defop minus [(a Float) (b Float)] -> Float (- a b))` und `(minus 3.0 1.0)` | 2.0 |
| Z1.15 | `(wackeln 1.0 :wobble 0.5)` | 1.5 |
| Z1.16 | `(defop mische [(a Float) (b Float) :gewicht (gewicht Float :default 0.5)] -> Float (+ (* a (- 1.0 gewicht)) (* b gewicht)))` und `(mische 0.2 :gewicht 0.3)` | `E-TYP-09` und `E-AUFRUF-01` in Zeile 2 (wie F42; P5) |
| Z1.16 | dasselbe mit `(mische 0.5 1.0 :gewicht 0.25)` | 0.625 |
| Z1.17 | `(defrecord Lage (betrieb Keyword))` und `(let [l (Lage :betrieb :closed)] (= l.betrieb :closed))` | `true` |
| Z1.18 | `(count (list 1 :k 2))` | `E-TYP-09`: `:k` ist ein Wert, und eine Liste aus `Int` hat kein Keyword |
| Z1.19 | `(range 0 6)` | `E-AUFRUF-01` |
| Z1.20 | `(defop f [(x Float)] -> Float x)` und `(defop f [(x Int)] -> Int x)` | `E-NAME-02` (ADR-0040) |
| Z1.20 | `(definterface Groesse [t] (groesse [(x t)] -> Float))`, Instanzen für `Float` mit `x` und für `Int` mit `1.0`, dann `(+ (groesse 2.0) (groesse 3))` | 3.0 |
| Z1.20 | `(count (list 1 2))` und `(count (append (pool Int :capacity 2 :domain :cpu) [1]))` | 2 und 1: `count` geht über eine Liste und über einen Pool, nach der Ausnahme aus P11 von ADR-0052 (COLL-01) |
| Z1.21 | `(\|> 1.0 (wackeln :wobble 0.5))` | 1.5 |
| Z1.22 | `(defop f [(x Float) :k (k Float)] -> Float (+ x k))` und `(f 1.0)` | `E-AUFRUF-01` |
| Z1.23 | `(Dot :id 1)` in einem `let` | `E-TYP-04` (wie F44) |
| Z1.23 | `(Dot 1 0.5)` in einem `let` | `E-TYP-04` |
| Z1.24 | `(defenum Tree (Leaf) (Branch (len Float) (turn Float)))` und `(let [t (Branch :len 1.0 :turn 0.2)] 1)` | `E-AUFRUF-02` (wie F43) |
| Z1.24 | `(match (Kreis 2.0) ((Kreis r s) r) (_ 0.0))` | `E-MUSTER-02` nach MATCH-04: Der Fall hat einen Payload, das Muster zwei |
| Z1.25 | `(derive Eq Dot)` und `(= (Dot :id 1 :x 0.5) (Dot :id 1 :x 0.5))` | `true` |
| Z1.25 | `(defrecord Look (hell Float))` und `(derive Lerp Look)` | nicht bestimmt (`library`): welche Interfaces `derive` kennt, sagt die Bibliothek (K5) |
| Z1.26 | `(\|> (list 1 2 3) (for-each [x] (* x 2)))` | `[2 4 6]` |
| Z1.27 | `(\|> true (if 1 2))` | `E-FORM-03` |
| Z2 | `(defrecord Paar (a Dot))` und `(derive Eq Paar)`, ohne `(derive Eq Dot)` | `E-TYP-12` am `derive` |
| Z2 | dasselbe mit `(derive Eq Dot)` davor und `(= (Paar :a (Dot :id 1 :x 0.5)) (Paar :a (Dot :id 1 :x 0.5)))` | `true` |
| Z3 | `(defop lage [(x t)] -> Float x.pos)` | `E-TYP-11` in Zeile 1 |
| Z4 | `(defop gleich [(x t)] -> t x)` und `(if (gleich true) (gleich 1) 2)` | 1; bei einem gebundenen `fn` wäre es nach FN-10 ein Fehler |
| Z5 | `(= "a" "a")`, `(= :a :b)` und `"abc"` | `true`, `false` und `"abc"`; heute `not determined  values: Zeile 1` |
| Z6 | `(defrecord Dot (id Int) (x Float))` und `(Dot :id 1 :x 0.5)` | nicht bestimmt (`library`): Zeile 2 ist eine Deklaration (NK) |
| Z6 | `(defrecord Dot (id Int) (x Float))` und `(let [d (Dot :id 1 :x 0.5)] d.x)` | 0.5 |

## Was der Bau an den Regeln von ADR-0036 ändert

Die Notizen dieser 35 Regeln und von NUM-05 bis NUM-08 sagen in ihrem Text schon, was jedes Beispiel ergeben soll; heute halten die Beispiele an Kästen. Nach dem Bau rechnet das Modell sie, und der Block jedes Beispiels nennt den Wert oder den Befund, den sein Text sagt. Diese Regeln ändern sich darüber hinaus nicht, außer an den Stellen dieser Tabelle. Die Codes stehen unter „Neue Codes und Fragen“.

| Regel | Was sich ändert |
| --- | --- |
| TYPE-01, TYPE-02, TYPE-05 | Die Beispiele mit `rgb`, `lerp` und `Control` halten weiter an `library`: Die Operatoren gehören der Bibliothek (NM), `Control` dem Paket Islands. Jede dieser Regeln behält mindestens ein Beispiel, das das Modell rechnet. `(Punkt :x 1)` und `(Kreis 1)` in TYPE-05 stehen auf oberster Ebene und kommen in ein `let` (Z6) |
| TYPE-06, TYPE-07, MATCH-06 bis MATCH-08 | Ihre Beispiele mit einem Loch oder einem fehlenden Zweig halten weiter an `holes`, `(rgb _ 0 0)` in TYPE-06 an `library` und die Beispiele mit `output` in MATCH-08 an `outputs` (62-effects): Was ein Loch und ein fehlender Zweig bedeuten, gehört zu NE. TYPE-06 behält damit kein Beispiel, das das Modell rechnet; `(let [p 1] p.farbe)` in TYPE-07 zeigt `E-TYP-11` |
| TYPE-08, TYPE-09 | Das Beispiel mit `T` und das mit `Flaot` halten an `library` statt einen Fehler zu zeigen (T3); der Text sagt dann, warum. Die Beispiele mit einem kleingeschriebenen Typ in `defrecord` und `defenum` zeigen `E-TYP-03` |
| TYPE-12 | zieht nach `52-defop` (T5) |
| REC-01 | Die zwei Beispiele mit `(Dot …)` auf oberster Ebene kommen in ein `let` (Z6) |
| IFACE-01 | `(= (id-of 1) (id-of 1))` hält weiter an `library` |
| IFACE-03 | Alle drei Beispiele mit `smooth` brauchen `exp`, `seconds`, `tick-dt`, `lerp` und `Lerp` und halten weiter an `library`. Dazu kommen drei Beispiele mit `Mischen` aus P7, die die Regel zeigen: `(defop mitte [(x t) (y t)] -> t (mischen x y))` ohne `:where` ist `E-TYP-13` in der Zeile von `mitte`, mit dem Vorschlag `:where [(Mischen t)]`; mit `:where` ergibt `(mitte 1.0 2.0)` 1.5; `(defop glatt [(x t)] -> t (mitte x x))` ohne `:where` ist ebenso `E-TYP-13` |
| IFACE-05 | Das Beispiel mit `(derive Lerp Look)` hält an `library` (Z1.25); die vier übrigen zeigen die Regel |
| PREV-08 | Zwei Beispiele hängen mit `append` ein einzelnes `Stroke` an. Nach ADR-0052 ist das `E-TYP-07` (`append` hängt eine Sammlung an). Im Bau stehen sie als `(append … (list (Stroke :x 0.5)))`, damit sie zeigen, was ihr Text sagt: `E-TYP-01` ohne Typ, 1, 2, 3, 4 mit `(list Stroke)` |
| NUM-05, NUM-06 | Die Erläuterungen zur Probe und zu `one_kind` fallen unter F4 A weg. `(let [n 1] (+ n 0.5))` ergibt 1.5, weil `n` nach NUM-07 und TYPE-02 ein `Float` ist, wie in NUM-07 `(let [n 2] (* n 0.5))`. Die Beispiele mit `ticks=2` geben Werte, soweit sie nicht am Kasten `non-finite` halten, etwa `(let [c (not (prev c true))] (if c 1 0.5))` 0.5, 1.0. Die drei Beispiele von NUM-06 mit `(prev a 0)` zeigen `E-TYP-05` (P1) |
| FN-06 | Unter F4 A sagt die Erläuterung, die ADR-0046 in FN-06 geändert hat, wieder, was die Typen tun |

Die Beispiele der übrigen Regeln, die ADR-0036 nicht trägt, aber deren Beispiele heute an denselben Kästen halten, wie FN-06, FN-08, FN-09, DEFOP-01, DEFOP-02, EFFECT-03, EFFECT-18 und die Kapitel, bekommen ihr Ergebnis ebenso aus ihrem Text; der Pull Request nennt jedes, das sich ändert, unter „For Johannes“.

## Was der Bau an entschiedenen Regeln ändert

Heute halten 45 Beispiele von 29 entschiedenen Regeln an den Kästen `signatures` und `values`, drei weitere mit `defenum` an `library` und eines an `NR-39`. Der Bau gibt jedem ein Ergebnis oder einen anderen Kasten. Ich habe sie von Hand aus dem Satz der Regel und den Codes dieses Pakets gerechnet; wo ein Ergebnis an einer Lesart hängt, steht sie dabei. Keines sagt etwas anderes als der Satz seiner Regel, deshalb bekommt keines eine Karte. Der Text um die Beispiele, der heute sagt, das Modell halte an, sagt dann, was gilt. Die zwei Beispiele von IF-02 mit `tempo`, die heute einen Wert haben, stehen unter F4.

| Regel | Programm | heute | nach dem Bau |
| --- | --- | --- | --- |
| IF-01 | `(if true 1 false)` | `signatures` | `E-TYP-09` in Zeile 1 (F4) |
| IF-01 | `(let [c (not (prev c true))] (if c 1 false))`, in zwei Zeilen | `signatures` | `E-TYP-09` in Zeile 2 |
| IF-01 | `(if true 1 0.5)` | `signatures` | 1.0 (TYPE-04, NUM-08) |
| IF-01 | `(if true 1 (+ true 1))` | `signatures` | `E-TYP-09` in Zeile 1: `+` nimmt keinen `Bool`, und IF-03 verlangt den Befund auch im Zweig, der nie läuft |
| IF-02 | `(if 1 2 3)` | `signatures` | `E-TYP-09` in Zeile 1 (IF-04) |
| IF-03 | `(if true 1 (not 3))` | `signatures` | `E-TYP-09` in Zeile 1 |
| LET-03 | `(let [a (prev p.x 0) p 1] a)`, in drei Zeilen | `values` | `E-TYP-11` in Zeile 1: `p` ist ein `Int` und hat kein Feld `x` (REC-04) |
| PREV-05 | `(let [x (prev .5 0)] x)` | `values` | bleibt `values`: Was ein Feldpfad ist, vor dessen erstem Punkt kein Name steht, sagt erst das Kapitel der Feldpfade (LET-07, T7) |
| EACH-01 | `(* [1 2 3] 2)` | `signatures` | `E-TYP-06` in Zeile 1, mit dem Vorschlag `for-each` (COLL-03) |
| EACH-02 | `(let [xs [1 2]] (for-each [x xs] x (* x 2)))`, in zwei Zeilen | `signatures` | `E-TYP-08` in Zeile 2: Das erste `x` ist ein `Int`, kein `Unit` (LET-12), wie in den zwei Beispielen davor |
| EACH-03 | `(for-each [p (append (pool Int :capacity 2 :domain :cpu) [1])] [p p])` | `signatures` | `E-TYP-09` in Zeile 1: Über einen Pool ist das Ergebnis ein Pool (EACH-03), ein Pool trägt Werte fester Größe (COLL-15), und eine Liste hat keine. Lesart: der Code, denn COLL-15 nennt keinen |
| EACH-03 | `(for-each [x (list Int) :index i] i)` | `signatures` | `[]`: Über eine leere Liste läuft der Körper nie (EACH-02). Sein Typ ist `Int`, weil der Index eine ganze Zahl ist, die bei 0 beginnt (EACH-09); das ist eine Lesart, die das Modell heute schon rechnet |
| EACH-03 | `(let [+ (fn [a b] (nothing))] (for-each [x (list Int)] (+ 1 2)))`, in zwei Zeilen | `signatures` | `()`: `+` ist hier der `fn` (LET-08), der Körper hat den Typ `Unit`, also auch der `for-each` (EFFECT-05) |
| EACH-03 | `(for-each [+ (list Int)] (+ 1 2))` | `signatures` | `E-TYP-09` in Zeile 1: `+` ist das Element, ein `Int`, wie die Notiz selbst sagt, und an der Stelle des Operators wird eine Funktion erwartet |
| EACH-04 | `(for-each [x [1 2] y [3 4] :wrap false] (+ x y))` | `signatures` | `E-FORM-03` in Zeile 1 nach FORM-01: Der Satz schreibt `:wrap true`, wie er `:index i` mit einem Namen und `:key ausdruck` mit einem Ausdruck schreibt. Lesart: `true` gehört zur Schreibweise und ist kein Platz für einen `Bool` |
| EACH-05 | `(for-each [x 5] x)` | `signatures` | `E-TYP-07` in Zeile 1 (P15) |
| EACH-20 | `(for-each [x [5 6] :key "a"] (let [n (+ (prev n 0) x)] n))`, in zwei Zeilen | `values` | `[5\|6]`, `[10\|12]`, `[15\|18]`, `[20\|24]`: Beide Elemente haben den Schlüssel `"a"`; jedes hat einen eigenen Zustand nach seinem Rang (EACH-28), und die Runtime warnt (EACH-27), was das Modell nicht zeigt |
| EACH-21 | `(defenum Farbe (Rot) (Blau))` und `(for-each [x [1 2] :key (if (< x 2) (Rot) (Blau))] (let [n (+ (prev n 0) x)] n))` | `library` | `[1\|2]`, `[2\|4]`, `[3\|6]`, `[4\|8]` |
| EACH-22 | `(for-each [x [true false] :key x] (prev x false))`, in zwei Zeilen | `signatures` | `E-TYP-02` in Zeile 1 |
| EACH-22 | `(for-each [x [1.5 2.5] :key x] (prev x 0.0))`, in zwei Zeilen | `signatures` | `E-TYP-02` in Zeile 1 |
| EACH-24 | `(defenum Ziel (Wand (nr Int)) (Boden))` und `(for-each [x [1 2] :key (Wand x)] (let [n (+ (prev n 0) x)] n))` | `library` | `[1\|2]`, `[2\|4]`, `[3\|6]`, `[4\|8]` |
| EACH-24 | `(defenum Ton (Hz (f Float)))` und `(for-each [x [1.5 2.5] :key (Hz x)] (prev x 0.0))` | `library` | `E-TYP-02` in Zeile 2 |
| COLL-01 | `(range 0 6)` | `signatures` | `E-AUFRUF-01` in Zeile 1 (P5) |
| COLL-01 | `(count [1 2] :empty 0)` | `signatures` | `E-AUFRUF-01` in Zeile 1 |
| COLL-01 | `(iterate 1 3 (fn [s i] (* s 2)) :max)` | `signatures` | `E-AUFRUF-01` in Zeile 1 |
| COLL-02 | `(+ [1 2] 1)` | `signatures` | `E-TYP-06` in Zeile 1, mit dem Vorschlag `for-each` |
| COLL-02 | `(let [xs [1 2]] (* xs 2))`, in zwei Zeilen | `signatures` | `E-TYP-06` in Zeile 2 |
| COLL-03 | `(< (list 0.0 1.0) 0.5)` | `signatures` | `E-TYP-06` in Zeile 1 |
| COLL-04 | `(+ [1 2] [3 4])` | `signatures` | `E-TYP-06` in Zeile 1: `+` nimmt Zahlen und wird über Sammlungen nicht geliftet |
| COLL-05 | `(count [])` | `NR-39` | `E-TYP-01` in Zeile 1 (F1 A) |
| COLL-05 | `(let [xs (prev xs [])] xs)`, in zwei Zeilen | `signatures` | `E-TYP-01` in Zeile 1 (PREV-08) |
| COLL-05 | `(count [1 2.0])` | `signatures` | 2: Die `1` ist ein `Float` (TYPE-01, NUM-08) |
| COLL-06 | `(defop f [(xs (Seq Int))] -> Int (count xs))` und `(f (range 4))` | `signatures` | `E-TYP-03` in Zeile 1 (T3) |
| COLL-10 | `(range 2.5)` | `signatures` | `E-TYP-09` in Zeile 1: ein `Float`, wo ein `Int` erwartet wird (NUM-06) |
| COLL-12 | `(bounded [1 2 3] 1.5)` | `signatures` | `E-TYP-09` in Zeile 1 (NUM-06) |
| COLL-14 | `(count (pool Int :domain :cpu))` | `signatures` | `E-AUFRUF-01` in Zeile 1: `:capacity` hat keine Vorgabe (K1 Regel 6, P5) |
| COLL-14 | `(count (pool Int :capacity 2.5 :domain :cpu))` | `signatures` | `E-TYP-09` in Zeile 1 (NUM-06) |
| COLL-14 | `(count (pool Int :capacity 2 :domain :cpu :overflow :drop))` | `signatures` | bleibt nicht bestimmt, jetzt an `library`: Welche Keywords `:overflow` nimmt, sagt die Bibliothek (T4) |
| COLL-14 | `(count (pool Int :capacity 2 :domain :cpu :init (fn [i] 0.5)))` | `signatures` | `E-TYP-09` in Zeile 1: Der Delegate gibt einen `Float`, der Pool trägt `Int` |
| COLL-22 | `(append 1 [2])` | `signatures` | `E-TYP-07` in Zeile 1 (P15) |
| COLL-22 | `(append (list Int) [1.5])` | `signatures` | `E-TYP-09` in Zeile 1: Die Elemente von `ys` sind `Float`, die von `xs` `Int` |
| COLL-24 | `(append (pool Int :capacity 2 :domain :cpu) [0.5])` | `signatures` | `E-TYP-09` in Zeile 1 |
| COLL-27 | `(append (list 1 2) 3)` | `signatures` | `E-TYP-07` in Zeile 1, mit dem Vorschlag `(list 3)` |
| COLL-34 | `(fold 0 [1 2] 5)` | `signatures` | `E-TYP-09` in Zeile 1: An der Stelle des Delegates steht keine Funktion |
| COLL-40 | `(iterate-until 0 (fn [x i] (+ x 1)) (fn [x] (< 3 x)) :max 2.5)` | `signatures` | `E-TYP-09` in Zeile 1 (NUM-06) |
| COLL-43 | `(iterate 1 2.5 (fn [s i] s))` | `signatures` | `E-TYP-09` in Zeile 1 (NUM-06) |
| COLL-46 | `(sum 5)` | `signatures` | `E-TYP-07` in Zeile 1 (P15) |
| COLL-50 | `(sum (list Bool))` | `signatures` | `E-TYP-09` in Zeile 1: `sum` nimmt Zahlen (T4) |
| COLL-50 | `(sum [1 2] :else 0)` | `signatures` | `E-AUFRUF-01` in Zeile 1 (P5); COLL-50 sagt „diese vier haben kein `:else`“ |

Dazu ändert der Bau Eigenschaften entschiedener Regeln, die außerhalb jedes Siegels stehen. Das ist Klasse C, und jede steht hier einzeln:

- COLL-03 bekommt `diagnostic: E-TYP-06`, COLL-27 `E-TYP-07` und EACH-22 `E-TYP-02`: Ihr Satz nennt den Code schon; heute fehlt die Eigenschaft, weil das Modell ihn nicht meldet.
- COLL-15 bekommt `diagnostic: E-TYP-09` (Lesart, siehe EACH-03 oben).
- COLL-47 und COLL-49 nennen ADR-0063 unter `decisions`, aber nur, wenn der Prüfer `26-schwarm` Zeilen 36 und 37 erreicht (T6).
- IF-01 behält `diagnostic: E-FORM-02`. `E-TYP-09` in seinen Beispielen kommt von TYPE-04, wie `E-FORM-03` in EACH-04 von FORM-01 kommt.

## Neue Codes und Fragen

Von der Probe (`probe/v2/fuga_check.py`) übernehme ich `E-TYP-01`, `E-TYP-03`, `E-TYP-04`, `E-TYP-05`, `E-AUFRUF-01`, `E-AUFRUF-02` und `E-FUNKTION-01` bis `E-FUNKTION-04` mit der Bedeutung, die sie dort haben. Aus ADR-0052 meldet das Modell dann auch `E-TYP-02` (EACH-22), `E-TYP-06` (COLL-03) und `E-TYP-07` (COLL-27), die es heute nicht meldet. Neu oder weiter gefasst:

| Code | Wann | zu |
| --- | --- | --- |
| `E-TYP-01` | auch jeder andere Wert, dessen Typ nichts festlegt, und ein gebundener `fn`, dessen Gebrauch einen Parameter nicht festlegt | F1, N1 |
| `E-TYP-03` | auch ein kleingeschriebener Typ in `defrecord` und `defenum` und eine Grenze am Typ einer Liste | TYPE-09, N4 |
| `E-TYP-04` | auch ein Feld zweimal, ein unbekanntes Feld und ein Feld mit `:else`, das im Konstruktor fehlt; auch an `with` | REC-01, REC-02, P4 |
| `E-TYP-05` | auch was ein `prev` in seine Zelle schreibt, wenn es nicht den Typ der Zelle hat, auch wo NUM-05 oder NUM-06 den Fehler begründen | P1, N5, NUM-06 |
| `E-TYP-07` | jedes Element, wo eine Sammlung erwartet wird; COLL-27 nennt den Code schon für `ys` in `append` | P15, N23, COLL-27 |
| `E-TYP-09` | ein Wert hat nicht den Typ, der an seiner Stelle erwartet wird; an einer Zelle heißt es `E-TYP-05` | IF-04, NUM-05, NUM-06, TYPE-04, TYPE-05, P3, N21, COLL-15 |
| `E-TYP-10` | ein Name, den zwei Gebräuche mit zwei Typen brauchen; bei einem gebundenen `fn` mit dem Vorschlag `defop` | TYPE-03, FN-10 |
| `E-TYP-11` | ein Feldpfad auf ein Feld, das der Typ nicht hat, auch auf eine Typvariable | REC-04, Z3 |
| `E-TYP-12` | `=` ohne `=`, und ein Aufruf einer Methode ohne Instanz | IFACE-01, F2, P9, P13, Z2 |
| `E-TYP-13` | ein generischer `defop` braucht ein Interface, das sein `:where` nicht nennt | IFACE-03 |
| `E-TYP-14` | eine zweite Instanz für dasselbe Interface und denselben Typ | IFACE-05 |
| `E-TYP-15` | ein Typ enthält sich selbst, nicht nur in einer Liste | TYPE-11 |
| `E-TYP-16` | eine Instanz, der eine Methode fehlt oder die eine doppelt oder in falscher Gestalt hat | P7 |
| `E-AUFRUF-01` | auch ein benannter Parameter zweimal oder ohne Wert, ein benannter Parameter ohne Vorgabe, der fehlt, und die Operatoren der Bibliothek, wo keine Regel einen anderen Code nennt | P5, N10 |
| `E-AUFRUF-02` | auch ein Fall ohne Klammern, wo ein Wert steht | ENUM-02 |
| `E-MUSTER-01` | ein Literal als Muster | MATCH-01 |
| `E-MUSTER-02` | ein Fall eines anderen Typs im Muster, oder ein Payload, der nicht vollständig ist | MATCH-04, Z1.24 |
| `E-MUSTER-03` | ein einzelnes Wort im Muster, das wie ein Fall des Typs heißt | MATCH-05 |
| `E-FORM-03` | auch die Schreibweisen dieses Pakets: Typparameter an `defrecord` und `defenum`, ein Keyword, das nicht wie sein Name heißt, eine Angabe am Feld, die es nicht gibt, ein Zweig von `match`, der kein Paar ist, eine Form in einer Kette von `\|>` | TYPE-10, TYPE-12, Z1.2, Z1.5, Z1.27 |
| `E-FORM-04` | auch die Definitionen von Typen außerhalb der obersten Ebene | P10 |
| `E-NAME-02` | auch zwei Records, Enums oder Interfaces desselben Namens, zwei Fälle desselben Namens in einem Enum, zwei Methoden oder ein `defop` und eine Methode desselben Namens und ein Name zweimal in einem Muster; nicht gleiche Fälle in zwei Enums (`type-names`) | P8, N13, N17, N22, P12 |
| `E-NAME-04` | auch ein Typ, ein Fall oder ein Interface, das klein heißt, und eine Methode, die groß heißt | P8, P11 |

Fragen:

| Frage | Kapitel | was geschieht |
| --- | --- | --- |
| NR-39 | 54-types | beantwortet mit F1 |
| NR-44 | 59-interfaces | beantwortet mit F2 |
| NR-45 | 54-types | beantwortet mit P1 |
| NR-87 | 52-defop | neu: was ein Vorgabewert sein darf, der weder ein Literal noch ein Funktionswert ist, und wo er rechnet (P2) |

Neuer Kasten: `type-names` in `56-records`, für einen Fall, der wie ein Fall eines anderen Enums oder wie ein Typ heißt, und für Namen von Typen und Fällen, die einen Namen der Bibliothek treffen (NH, H8; P11). Er nimmt den Satz über H8 aus dem Kasten `enums` auf.

Neue Kennungen: ADR-0063, NR-87, die Codes `E-TYP-09` bis `E-TYP-16` und `E-MUSTER-01` bis `E-MUSTER-03`, der Kasten `type-names`; die Regeln setzen die Kennungen in 54-types, 56-records, 58-match und 59-interfaces fort, dazu FN, DEFOP, PREV und COLL. Keine davon ist auf `main` oder in den Zweigen der Pull Requests 165, 181 und 188 vergeben.

## Nicht in diesem Paket

| Was | wohin | wo das Modell hält |
| --- | --- | --- |
| Typen und Interfaces der Bibliothek: `Option`, `Result`, `Vec2`, `Color`, Werte vom Typ `Id`, `Lerp`, `Ord`, `Hash`, `=` an Listen, `derive` für andere Interfaces als `Eq` und mehrere in einem (`(derive Eq Hash Besuch)` in `31-daten`, N31.4) | NM | `library` |
| welche Typen der Bibliothek eine Größe tragen, etwa `(Array T n)` und `(Block T n)` (F3) | NM, Raster und GPU, Islands | `library` |
| welche eingebauten Operatoren beliebig viele Argumente nehmen und in welcher Reihenfolge sie rechnen, etwa `(+ 1 2 3)` | NM | `library` |
| Löcher, fehlende Werte, `:develop` (TYPE-06, TYPE-07, MATCH-06 bis MATCH-08) | NE | `holes` |
| NR-40 und NR-42 (Stellen nach N8) | ND | bei den Fragen |
| NR-41 (mehrere Typparameter an einem eigenen Interface) und Instanzen für generische Typen | NJ | bei der Frage |
| Maps | NM | `values` |
| ein Feldpfad, vor dessen erstem Punkt kein Name steht, wie `.5` (LET-07) | das Kapitel der Feldpfade | `values` |
| welche Keywords ein Parameter nimmt, der ein Keyword erwartet, wie `:overflow` an `pool` (T4) | NM | `library` |
| `:gpu` an einem `defop` | Raster und GPU | `options` |
| was `:else`, `:was` und `:version` beim Swap tun | ND | das Modell kennt keinen Swap |
| Namen von Typen gegen die Bibliothek und gegen Fälle anderer Enums (H8) | NH | `type-names` |
| `_` an der Stelle eines Parameters im `defop` (NR-48) | Namen | bei der Frage |
| Records mit führenden positionellen Feldern, und was eine Deklaration mit eigenem Record oder Fall als Kopf bedeutet (Z6) | NK | `library` |
| eine Liste an einem Port vom Typ `(Array Vec2 40)` in `33-schritte` | Islands, NM | `library` |
| Muster der kleinen Programme für die Formen dieses Pakets (T8) | ein eigenes Issue, wenn du es willst | |

## Überschneidungen mit offenen Pull Requests

- **Pull Request 166 (Reinheit, ADR-0042), seit 14.12.2026 12:49 UTC auf `main` (46fcb5e).** Er brachte den Kasten `methods` in `53-purity` (PURE-22 bis PURE-24: eine Methode ist umgebungsfrei, ein Fehler in ihr steht in der Instanz), engte den Kasten `options` auf `:where`, `:gpu` und Typvariablen ein und nahm die Kästen `context`, `derived` und `recursion` aus dem Modell; dazu fragt er NR-70, wo die Angaben eines `defop` enden. Dieses Paket baut `:where`, die Typvariablen und die Methoden auf dem, was 166 gebracht hat; der Zweig dieses Pakets hat `main` mit 166 schon aufgenommen.
- **Pull Request 165 (Islands, ADR-0056).** Ports und Controls tragen Typen, `(Block Float 512)` in `04-audio` und `(Array Vec2 40)` in `33-schritte`. Unter F3 A bleibt die Schreibweise mit Größe gültig; unter F3 B ändert sich, was die Beispiele von 165 schreiben dürfen. In 165 hält der Block als Wert am Kasten `values` an (ISLAND-21: „Was ein Block als Wert ist, gehört zu den Typen (K20); das Modell kennt ihn nicht (Kasten `values` in [[20-expressions]]).“). Nach diesem Paket behält `values` nur Maps und Feldpfade ohne Namen (T7), und ein Typ der Bibliothek mit Größe hält an `library` (F3, T3). Landet 165 zuerst, zieht dieser Bau ISLAND-21 auf `library` um; landet dieses Paket zuerst, tut es 165.
- **Pull Request 181 (Raster und GPU).** Er gibt die Typen mit Größe und die Grenze im Typ einer Liste hierher (F3) und empfiehlt unter seinem P10 `bounded` als einzigen Weg, eine Liste wechselnder Länge in einen GPU-Körper zu bringen; F3 A passt dazu, F3 C nicht. Texel-Typen und Records aus Texeln für Pools und Raster sind seine, ebenso `:gpu`; dieses Paket ändert sie nicht.
- **Pull Request 188 (Eintrag zu ADR-0061).** Er bringt die 19 Muster von ADR-0061 für 30-names, 62-effects und 64-collections. Dieses Paket fügt keine Muster hinzu (T8), ändert aber viele Urteile über die vorhandenen kleinen Programme und über die von 188.
- **ADR-0052 (Sammlungen, entschieden).** Dieses Paket bringt die Einträge unter `expects`, die ADR-0052 verschoben hat (T6), gibt 41 Beispielen entschiedener Regeln aus ADR-0052 ein neues Ergebnis und ändert Eigenschaften von COLL-03, COLL-15, COLL-27, EACH-22 und vielleicht COLL-47 und COLL-49 (Abschnitt „Was der Bau an entschiedenen Regeln ändert“). Das ist Klasse C.

## Belege

- `python model/spec.py check` an diesem Zweig (`main` bei 46fcb5e und dieses Dokument): „Result: ok“ (2 min 14 s), 511 Notizen, 1762 Beispiele ok und eines ohne Erwartung, 57 von 57 Siegeln; `python model/spec.py risk --base origin/main`: Klasse A, kein Urteil neu gegeben, geändert oder zurückgezogen. `python model/spec.py sources` an 46fcb5e: 38 von 110 Sätzen mit Regel; ohne Regel aus diesem Bereich `kern.md` 2 Nr. 3 bis 6, 3 Nr. 5 und 7 und 10.2 Nr. 1 bis 6. Mit dem Paket kämen 12 Sätze dazu, also 50 von 110.
- Beispiele an Kästen in den Notizen, gezählt an 46fcb5e: `library` 181, `signatures` 160, `values` 20, `function-values` 20, `holes` 12, `rewrites` 11, `options` 6, `parameters` 3, `NR-39` 3. Davon in Notizen mit `status: decided`: 42 an `signatures`, 3 an `values`, 1 an `NR-39` und 24 an `library`, von denen drei `defenum` brauchen (EACH-21, EACH-24).
- `spec.py run` an 46fcb5e, wörtlich (die Ausgabe nach dem Programm): `(count (list))`, `(count [])` und `(let [xs (list)] 2)` `not determined  NR-39: leere Liste ohne Typ in Zeile 1`; `(let [f (fn [x] 1)] 2)` `not determined  signatures: niemand benutzt f aus Zeile 1; den Körper rechnet das Modell nie`; `(if true 1 0.5)` `not determined  signatures: die Zweige des if in Zeile 1 haben verschiedene Arten`; `(= true false)` `not determined  signatures: = mit true und false`; `(= (nothing) (nothing))` `not determined  signatures: = mit () und ()`; `(let [x 1 y (prev x 0.5)] y)` `not determined  signatures: eine Zelle ist einmal ein Float, einmal ein Int`; `(let [x 1.5] (+ x 1))` `not determined  signatures: + mit 1.5 und 1`; `(let [xs (prev xs [])] xs)` `not determined  signatures: leerer Startwert ohne Typ in Zeile 1`; `(count [1 2.0])` `not determined  signatures: die Liste in Zeile 1 hat Elemente verschiedener Art`; `(if true 1 x)`, `(if (< 1 2) 1 tempo)` und `(if true 1 (let [a 1.5 b (prev a 0)] b))` `values   1, 1, 1, 1`; `(if (< 2 1) tempo 2)` `values   2, 2, 2, 2`; `(if (< 1 2) 1.0 (/ 1.0 0.0))` `values   1.0, 1.0, 1.0, 1.0`; `(count (list Int))` `values   0, 0, 0, 0`; `(count (list (List Int)))` `not determined  library: Operator List in Zeile 1`; `(defenum Form (Kreis (r Float))) (Kreis 1)` `not determined  library: Operator Kreis in Zeile 1`; `"abc"` und `:a` `not determined  values: Zeile 1`; `(mean (list 1.0) (fn [x] x) :empty 0.0)` die Befunde `E-SAMMLUNG-01` und `E-SAMMLUNG-07` und `not determined  signatures: die Angabe :empty an mean in Zeile 1`.
- Korpus: In den 161 Dateien unter `korpus/` und `probe/v2/neu/` stehen außerhalb von Kommentaren 56 `defrecord`, 23 `defenum`, 3 `definterface`, 4 `instance`, 2 `derive`, 41 `match`, 22 `with` und 45 Ketten mit `|>`; die Stellen in T6 habe ich einzeln gelesen. G06, F27, F42 bis F44, F53 und F68 nennen ihre Codes in der Zeile `;; ERWARTET:` und ihre Meldungen in `;; MELDUNG:`.
- Codes der Probe: `probe/v2/fuga_check.py`, Regeln `E-TYP-01`, `E-TYP-03`, `E-TYP-04`, `E-TYP-05`, `E-AUFRUF-01`, `E-AUFRUF-02`, `E-FUNKTION-01` bis `E-FUNKTION-04`.
- Rust und Haskell zu F2: `#[derive(PartialEq)]` und `deriving Eq` verlangen die Instanz für jedes Feld; so steht es schon in NR-44.

## Was danach passiert

Nach den Karten baut derselbe Pull Request: die Entscheidung ADR-0063 mit deinen Antworten und den Sätzen dieses Dokuments, die Regeln mit ihren Beispielen und den Code des Modells (ADR-0043 Satz 6). Unter F4 A löst ADR-0063 ADR-0046 ab; sie beantwortet NR-39, NR-44 und NR-45 und legt NR-87 an. Mit deinem Merge sind alle neuen Regeln des Pakets `decided` (ADR-0043 Satz 8). Die 35 Regeln von ADR-0036 und NUM-05 bis NUM-08 werden es nicht durch den Merge, sondern durch dein Wort zu ihrer Lesefassung vor dem Merge (ADR-0007 Satz 8, siehe „Worum es geht“); was du nicht bestätigst, bleibt `proposed`. Die Kästen aus T7 sind dann zu, und was dieses Paket nicht bringt, hält an den Kästen aus „Nicht in diesem Paket“. Der Pull Request ist Klasse C und kommt auf keine Merge-Liste; er wird nur auf dein „merge PR <n>“ gemergt.

## Wortlaut der neuen Sätze

Jeder Satz wird eine Regel und sagt nur, was die Empfehlung sagt; so zitiert ihn die Entscheidung im Pull Request des Pakets. Der Wortlaut bekommt keine eigene Karte (ADR-0047 Satz 2). Wählst du auf einer Karte eine andere Antwort, steht der neue Wortlaut in einem Nachtrag am Ende, bevor gebaut wird. F4 bringt keinen Satz: Was dort gilt, sagen IF-01 und TYPE-04 schon, und die Entscheidung löst nur ADR-0046 ab. Die Spalte „mehr als in der Empfehlung“ nennt, was ein Satz darüber hinaus festlegt; die letzte Spalte ein Beispiel mit Ergebnis, von Hand gerechnet. Die Sätze von Z1 bis Z6 stehen schon in ihren Tabellen.

| Nr | zu | Satz | mehr als in der Empfehlung | Beispiel |
| --- | --- | --- | --- | --- |
| N1 | F1 | Legt nichts fest, welchen Typ ein Wert hat, ist das `E-TYP-01`, außer bei einem Loch und bei einem `fn`, den niemand benutzt. | nichts: Legt der Gebrauch eines `fn` einen Parameter nicht fest, legt auch nichts den Typ des Arguments fest, und N1 trifft das Argument | `(count (list))` ist `E-TYP-01` in Zeile 1; `(let [f (fn [x] 1)] (f (list)))` ist `E-TYP-01` an `(list)` |
| N2 | F2 | Hat ein Payload eines Enums kein `=`, hat das Enum kein `=`. | der Fehler steht am Vergleich, `E-TYP-12` | die Tabelle unter F2 |
| N3 | F3 | Eine Größe steht nur im Typ der Bibliothek, der eine braucht, als ganze Zahl im Text, und zwei Größen sind zwei Typen. | welche Typen das sind, sagt die Bibliothek | `(Array Float 8)`, wo `(Array Float 9)` erwartet wird, ist `E-TYP-09` |
| N4 | F3 | Der Typ einer Liste trägt weder Größe noch Grenze. | der Vorschlag `bounded` in der Meldung | `(defop summe [(xs (List Float :max 4))] -> Float …)` ist `E-TYP-03` |
| N5 | P1 | An dem Ausdruck, dessen Wert ein `prev` in seine Zelle schreibt, wird der Typ der Zelle erwartet. | der Code `E-TYP-05` für jeden Wert an der Zelle, der ihren Typ nicht hat, auch wo NUM-05 oder NUM-06 den Fehler begründen | `(let [x 1 y (prev x 0.5)] y)` ergibt 0.5, 1.0, 1.0, 1.0; `(let [a 1.5 b (prev a 0)] b)` ist `E-TYP-05` |
| N6 | P2 | Nennt ein Aufruf einen benannten Parameter nicht, gilt sein Vorgabewert. | was ein Vorgabewert sein darf, fragt NR-87 | `(wackeln 1.0)` ergibt 1.0 |
| N7 | P3 | Zwei Records oder zwei Enums mit verschiedenen Namen sind verschiedene Typen, auch wenn ihre Felder und Fälle gleich sind. | | `(lies (B :x 0.5))` ist `E-TYP-09` |
| N8 | P4 | `(with r :feld wert …)` ist der Wert des Records `r` mit neuen Werten für die genannten Felder. | | `(+ d.x e.x)` ergibt 2.5 |
| N9 | P4 | Ein Feld, das der Record nicht hat, und ein Feld zweimal sind an `with` `E-TYP-04`. | | `(with d :farbe 2)` ist `E-TYP-04` |
| N10 | P5 | Passen die Argumente eines Aufrufs nicht zu den Parametern und nennt keine Regel einen anderen Code dafür, ist es `E-AUFRUF-01`: ein positionelles Argument fehlt oder ist zu viel, ein Keyword ist kein Parameter, ein benannter Parameter steht zweimal oder ohne Wert, oder ein benannter Parameter ohne Vorgabe fehlt. | auch an den Operatoren der Bibliothek; die Codes von COLL-42, COLL-47 und COLL-49 bleiben | `(range 0 6)` ist `E-AUFRUF-01`, `(sum (list 1 2) (fn [x] x))` bleibt `E-SAMMLUNG-07` |
| N11 | P6 | Ein `defop` hat eine feste Zahl positioneller Parameter. | | `(minus 3.0 1.0 2.0)` ist `E-AUFRUF-01` |
| N12 | P7 | Eine Instanz definiert jede Methode ihres Interfaces genau einmal, mit so vielen Parametern, wie die Methode hat, und ohne Typen; sonst ist es `E-TYP-16`. | | `(instance Mischen Float (mischen [a] a))` ist `E-TYP-16` |
| N13 | P8 | Für den Namen einer Methode gilt, was für den Namen eines `defop` gilt. | | zwei Methoden `mischen` in zwei Interfaces sind `E-NAME-02` |
| N14 | P9 | Ein Aufruf einer Methode nimmt die Instanz für den Typ an der Stelle des Typparameters; gibt es keine, ist es `E-TYP-12`. | | `(mischen 1.0 2.0)` ergibt 1.5, `(mischen 1 2)` ist `E-TYP-12` |
| N15 | P10 | `defrecord`, `defenum`, `definterface`, `instance` und `derive` stehen nur auf oberster Ebene; anderswo ist es `E-FORM-04`. | | `(let [a 1] (defrecord P (x Float)))` ist `E-FORM-04` |
| N16 | P11 | Der Name eines Records, eines Enums, eines Falls und eines Interfaces beginnt mit einem Großbuchstaben; sonst ist es `E-NAME-04`. | | `(defrecord punkt (x Float))` ist `E-NAME-04` |
| N17 | P11 | Ein solcher Name gilt im ganzen Programm, auch vor seiner Definition; zwei Records, Enums oder Interfaces desselben Namens und zwei Fälle desselben Namens in einem Enum sind `E-NAME-02`. | gleiche Fälle in zwei Enums, ein Fall wie ein Typ und Namen der Bibliothek: NH, Kasten `type-names` | `(defrecord P (x Float))` neben `(defenum P (A) (B))` ist `E-NAME-02`; `(defenum Ampel (Rot) (Gruen))` neben `(defenum Farbe (Rot) (Blau))` ist nicht bestimmt |
| N18 | P12 | Ein Name zweimal in einem Muster ist `E-NAME-02`. | | `((P x x) x)` ist `E-NAME-02` |
| N19 | P13 | `Unit` hat kein `=`. | der Code `E-TYP-12` | `(= (nothing) (nothing))` ist `E-TYP-12` |
| N20 | P14 | `(list T)` mit einem Typ `T` ist die leere Liste aus `T`, für jeden Typ. | | `(count (list (List Int)))` ergibt 0 |
| N21 | P4 | Ist das erste Argument von `with` kein Record, ist es `E-TYP-09`. | | `(with 1 :x 2.0)` ist `E-TYP-09` |
| N22 | P8 | Ein `defop` und eine Methode desselben Namens sind `E-NAME-02`. | | `(defop mischen [(x Float)] -> Float x)` neben `Mischen` ist `E-NAME-02` |
| N23 | P15 | Ein Element, wo eine Sammlung erwartet wird, ist `E-TYP-07`. | | `(for-each [x 5] x)` und `(sum 5)` sind `E-TYP-07` |

## Nachtrag vom 14.12.2026, 17:35 UTC

**Neuer Punkt F5 mit Karte: drei Gesetze und ein `p`, das eine Funktion liefert.** Beim Bau fand der Treiber der kleinen Programme Programme, an denen drei Gesetze von ADR-0049 scheitern: ZS-20 (`every-when true`), ZS-21 (`reset-when false`) und ZS-23 (`if true p p`). Bei allen, die ich mir angesehen habe, liefert `p` eine Funktion. Z1.11 („Eine Form liefert nie eine Funktion, außer `let` und `fn`.“, kern 3 Nr. 4, Regel FN-29) macht dann `(every-when true p)`, `(reset-when false p)` und `(if true p p)` zu einem Fehler, `E-FUNKTION-01`, den `p` allein nicht hat. ADR-0049 sagt in Satz 2, 3 und 5, dass diese Programme dieselben Werte und Fehler geben wie `p`. Beides ist entschieden, und kein Text sagt, was gilt; ADR-0049 sagt selbst: „scheitert einer an einem Programm, stimmen zwei Regeln oder Kapitel nicht zusammen, oder der Satz ist falsch.“ Das ist ein Konflikt nach ADR-0047 Satz 1, und er bekommt eine Karte. Bis zu diesem Bau hielt das Modell an jeder Funktion als Wert am Kasten `function-values` an; darum fiel er nicht auf. Satz 4 (`(let [w p] w)`) trifft er nicht, weil `let` eine Funktion liefern darf, und Satz 6 nicht, weil er nur über `Int`, `Float` und `Bool` spricht.

Was das Modell nach dem Bau sagt (`spec.py run`):

| Programm | Ergebnis |
| --- | --- |
| `(fn [x] (+ x true))` | `E-TYP-09` in Zeile 1 |
| `(every-when true (fn [x] (+ x true)))` | `E-FUNKTION-01` und `E-TYP-09` in Zeile 1 |
| `(reset-when false (fn [x] (+ x true)))` | `E-FUNKTION-01` und `E-TYP-09` in Zeile 1 |
| `(if true (fn [x] (+ x true)) (fn [x] (+ x true)))` | `E-FUNKTION-01` und `E-TYP-09` in Zeile 1 |
| `(let [w (fn [x] (+ x true))] w)` | `E-TYP-09` in Zeile 1 |
| `(fn [x] (* x 2.0))` | nicht bestimmt, NR-93 (eine Funktion als Wert von `main`) |
| `(every-when true (fn [x] (* x 2.0)))` | `E-FUNKTION-01` in Zeile 1 |

Das erste Programm hat einen Fehler, jede der drei Hüllen einen zweiten; daran scheitern Satz 2, 3 und 5 heute. Das sechste wird heute nicht verglichen, aber keine Antwort auf NR-93 hilft ihm: Darf `main` eine Funktion als Wert haben, hat `p` einen Wert und die Hülle einen Fehler; ist es ein Fehler, hat die Hülle `E-FUNKTION-01` dazu.

**F5 Gelten die Gesetze für `every-when`, `reset-when` und `if` auch, wo `p` eine Funktion liefert?**

- **A (empfohlen): Nein, ein solches `p` ist ausgenommen**, wie eine Definition. Satz 2, 3 und 5 von ADR-0049 bekommen den Zusatz „keine Funktion liefert“; ADR-0063 schränkt sie damit ein, ADR-0049 bleibt versiegelt, und seine anderen Sätze gelten unverändert. Die drei Sätze lauten dann:
  - „Für jeden Ausdruck `p`, der weder Definition noch Deklaration ist, keine Funktion liefert und weder selbst noch über etwas, das er aufruft, Events liest oder `random` oder `new-id` aufruft, gibt `(every-when true p)` dieselben Werte und Fehler wie `p`.“
  - „Für jeden Ausdruck `p`, der weder Definition noch Deklaration ist, keine Funktion liefert und weder selbst noch über etwas, das er aufruft, `random` oder `new-id` aufruft, gibt `(reset-when false p)` dieselben Werte und Fehler wie `p`.“
  - „Für jeden Ausdruck `p`, der weder Definition noch Deklaration ist, keine Funktion liefert und weder selbst noch über etwas, das er aufruft, `random` oder `new-id` aufruft, gibt `(if true p p)` dieselben Werte und Fehler wie `p`.“

  ZS-20, ZS-21 und ZS-23 nennen dann ADR-0063 unter `decisions`, und ihre Funktion vergleicht nicht, wo der Prüfer der Typen an `p` eine Funktion findet. Beispiele: `(fn [x] (+ x true))` und `(fn [x] (* x 2.0))` werden für die drei Gesetze nicht verglichen. `(let [f (fn [x] (* x 2.0))] (f 1.0))` liefert keine Funktion, sondern 2.0, und `(every-when true (let [f (fn [x] (* x 2.0))] (f 1.0)))` ergibt ebenso 2.0: Das Gesetz vergleicht und hält. FN-29 und der Fehlerfall F22 bleiben, wie sie sind. Grund: kern 3 Nr. 4 ist ein Satz der Sprache, die Gesetze sind Zusagen, die aus den Regeln folgen sollen, und ADR-0049 entstand, als das Modell an jeder Funktion als Wert anhielt.
- **B: Offen lassen.** Die Sätze von ADR-0049 bleiben, wie sie sind; eine neue Frage hält fest, dass Satz 2, 3 und 5 und kern 3 Nr. 4 bei einem `p`, das eine Funktion liefert, nicht zusammenpassen. Bis sie beantwortet ist, vergleichen die drei Gesetze dort nicht. Im Modell ergibt das dieselben Urteile wie A, nur ist nichts entschieden, und die Frage wartet in der Queue.

Eine dritte Antwort, kern 3 Nr. 4 für `every-when`, `reset-when` und `if` zu öffnen, biete ich nicht an: Für `if` widerspräche sie dem Fehlerfall F22, `(let [f (if true (fn [x] x) (fn [x] x))] (f 1))` mit `E-FUNKTION-01`, und ein `every-when` hält seinen Wert zwischen zwei Läufen wie eine Zelle, in der keine Funktion stehen darf (`E-FUNKTION-02`).

## Nachtrag vom 14.12.2026, 17:58 UTC

Die Überschrift des Nachtrags zu F5 nennt 17:35 UTC. Eingetragen wurde er mit Commit `3912fa9` um 17:28:24 UTC, die Karte 5 kam um 17:28:38 UTC, und Johannes wählte auf ihr um 17:58:31 UTC „A: Nein, ausgenommen“. Unter seiner Wahl stand also der Nachtrag zu F5, wie er oben steht. Dieser Nachtrag ändert sonst nichts; er kam nach der letzten Wahl.
