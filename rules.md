**Namen und Eigenschaften**

- [[TEXT-01]] Die Namen liegen in `core` (N1; P1):

  > Die Namen für Text und Daten, die die Bibliothek gibt, liegen in `core`.

- [[TEXT-02]] Umgebungsfrei (N2; P1):

  > Die Operatoren für Text und Daten sind umgebungsfrei.

- [[TEXT-03]] Kein Operator außer `at!` scheitert (N3; W5, P1):

  > Kein Operator für Text und Daten außer `at!` scheitert an seinen Argumenten.

- [[TEXT-04]] Deterministisch (N4; P1):

  > Die Operatoren für Text und Daten weisen sich als deterministisch aus.

- [[TEXT-05]] Was in einem GPU-Körper geht (N5; P1):

  > `pair`, `is-none`, `at`, `contains?` und die Instanzen, die `derive` schreibt, gehen auch in einem GPU-Körper.

**Aus Werten einen Text machen**

- [[TEXT-06]] `str` (N6; P2):

  > `(str a …)` hängt die Texte seiner Argumente, eines oder mehr, in ihrer Folge aneinander.

- [[TEXT-07]] Was einen Text hat (N11; P2):

  > Einen Text haben `String`, `Int`, `Float`, `Bool`, `Keyword` und Enums, deren Fälle keinen Payload tragen; ein anderes Argument von `str` und `format` ist `E-TYP-09`.

- [[TEXT-08]] Der Text eines Werts (N12; P2):

  > Der Text eines `String` ist er selbst, der eines `Int` seine Ziffern, mit einem Minus davor unter null, der eines `Bool` `true` oder `false`, der eines `Keyword` das Keyword mit seinem Doppelpunkt und der eines Falls sein Name.

- [[TEXT-09]] Die Ziffern einer `Float` (N13; P4):

  > Der Text einer `Float` ist die Zahl mit den wenigsten gültigen Ziffern, die als `Float` gelesen sie ergibt, unter diesen die nächste und bei zwei gleich nahen die mit gerader letzter Ziffer.

- [[TEXT-10]] Wie eine `Float` geschrieben wird (N14; P4):

  > Der Text einer `Float` steht ohne Exponent, bis zum Punkt mit Nullen aufgefüllt und mit mindestens einer Ziffer vor und nach dem Punkt.

- [[TEXT-11]] NaN und Unendlich als Text (N15; P4):

  > Der Text von NaN ist `NaN`, der von Unendlich `inf` und der von minus Unendlich `-inf`.

- [[TEXT-12]] `format` (N7; P3):

  > `(format muster a …)` ist `muster`, von links gelesen, in dem jedes `{}` durch den Text des nächsten Arguments ersetzt ist.

- [[TEXT-13]] Das Muster steht im Programm (N8; P3):

  > `muster` ist ein String im Text des Aufrufs; ein anderer Ausdruck dort ist `E-FORM-03`.

- [[TEXT-14]] Klammern im Muster (N9; P3, P18, P23):

  > In `muster` stehen `{{` und `}}` für `{` und `}`, und jede andere geschweifte Klammer, die nicht zu einem `{}`, zu einem `{:.n}` mit genau einer Ziffer `n` oder zu einem `{:0n}` mit genau einer Ziffer `n` von 1 bis 9 gehört, ist `E-FORM-03`.

- [[TEXT-15]] So viele Argumente wie Stellen (N10; P3, P18, P23):

  > Stehen hinter einem `muster` ohne falsche Klammer nicht so viele Argumente, wie es Stellen `{}`, `{:.n}` und `{:0n}` hat, ist das `format` `E-AUFRUF-01`.

- [[TEXT-16]] Die Zahl der Stellen (N76; P18):

  > Ein `{:.n}` in `muster`, mit einer Ziffer `n`, wird durch das nächste Argument ersetzt, eine `Float`, gerundet auf `n` Stellen hinter dem Punkt.

- [[TEXT-17]] Wie gerundet wird (N77; P18):

  > Gerundet wird dort der genaue Wert der `Float` zur nächsten Zahl mit so vielen Stellen und bei Gleichstand zu der mit gerader letzter Ziffer.

- [[TEXT-18]] Ohne Stellen kein Punkt (N78; P18):

  > Mit `{:.0}` steht kein Punkt im Text.

- [[TEXT-19]] Eine gerundete Null hat kein Minus (N79; P18):

  > Ist die gerundete Zahl null, steht kein Minus davor.

- [[TEXT-20]] NaN und Unendlich an einer Stelle mit Stellen (N80; P18):

  > NaN und Unendlich stehen an einer Stelle `{:.n}` mit ihrem Text nach N15.

**Mit Texten rechnen**

- [[TEXT-21]] `upper` (N16; P5):

  > `(upper s)` ersetzt jeden Codepunkt von `s` durch seine volle Großschreibung nach Unicode, ohne Rücksicht auf eine Sprache.

- [[TEXT-22]] `trim` (N17; P5):

  > `(trim s)` ist `s` ohne die Codepunkte an Anfang und Ende, die nach Unicode Leerraum sind (White_Space).

- [[TEXT-23]] `join` (N18; P5):

  > `(join xs s)` hängt die Strings der Liste `xs` in ihrer Folge aneinander, mit `s` zwischen je zweien.

- [[TEXT-24]] `split` (N71; P16):

  > `(split s t)` ist die Liste der Teile von `s` vor, zwischen und hinter den Stellen, an denen `t` in `s` steht, von links gesucht und ohne Überlappung, auch der leeren.

- [[TEXT-25]] Ein leerer Trenner (N72; P16):

  > `(split s "")` ist die Liste, in der nur `s` steht.

- [[TEXT-26]] `parse-int` (N73; Karte 7, W7, P17):

  > `(parse-int s)` ist `(Some n)`, wenn `(trim s)` eine Zahl ohne Punkt nach [[READ-06]] ist und `n` ihr Wert, und sonst `(None)`.

- [[TEXT-27]] `parse-float` (N74; Karte 7, W7, P17):

  > `(parse-float s)` ist `(Some x)`, wenn `(trim s)` eine Zahl nach [[READ-06]] ist und `x` ihr Wert nach [[NUM-10]], und sonst `(None)`.

- [[TEXT-28]] Eine Zahl, die nicht hineinpasst (N75; Karte 7, W7, P17):

  > Liegt die Zahl außerhalb des Bereichs von `Int` oder von `Float`, geben `parse-int` und `parse-float` `(None)`.

- [[TEXT-29]] `graphemes` (N19; Karte 4):

  > `(graphemes s)` ist die Zahl der erweiterten Graphem-Cluster von `s` nach Unicode Standard Annex 29.

- [[TEXT-30]] `drop-last-grapheme` (N20; Karte 4):

  > `(drop-last-grapheme s)` ist `s` ohne sein letztes erweitertes Graphem-Cluster und an einem leeren String der leere String.

- [[TEXT-31]] Die Fassung von Unicode (N21; Karte 4, P5):

  > Was die Operatoren für Text von Unicode nehmen, sagt seine neueste Fassung.

- [[TEXT-32]] Gleiche Strings (N22; Karte 5):

  > Zwei Strings sind gleich, wenn sie dieselben Codepunkte in derselben Folge haben.

- [[TEXT-33]] `<` an Strings (N52; Karte 5, P11):

  > `<` ordnet zwei Strings nach dem ersten Codepunkt, in dem sie sich unterscheiden, und stellt einen String vor jeden längeren, der mit ihm beginnt.

- [[TEXT-34]] `chars` (N90; Karte 4, P21):

  > `(chars s)` ist die Liste der erweiterten Graphem-Cluster von `s` nach Unicode Standard Annex 29 in ihrer Folge, jedes ein `String`.

- [[TEXT-35]] `starts-with?` (N91; Karte 5, P21):

  > `(starts-with? s t)` ist wahr, wenn `s` mit den Codepunkten von `t` beginnt, auch mit einem leeren `t`, und sonst falsch.

- [[TEXT-36]] `lower` (N92; P21):

  > `(lower s)` ersetzt jeden Codepunkt von `s` durch seine volle Kleinschreibung nach Unicode, ohne Rücksicht auf eine Sprache und auf die Nachbarn.

- [[TEXT-37]] Führende Nullen (N94; P23):

  > Ein `{:0n}` in `muster`, mit einer Ziffer `n` von 1 bis 9, wird durch das nächste Argument ersetzt, ein `Int`, mit so vielen Nullen vor seinen Ziffern, dass es wenigstens `n` sind.

**Paare**

- [[DATA-01]] Der Typ `Pair` (N23; P7):

  > `(Pair A B)` ist der Typ eines Paars aus einem Wert vom Typ `A` und einem vom Typ `B`.

- [[DATA-02]] `pair` (N24; P7):

  > `(pair a b)` ist das Paar aus `a` und `b`.

- [[DATA-03]] Die Teile eines Paars (N25; Karte 1):

  > Die Teile eines Paars sind seine Felder `first` und `second`.

- [[DATA-04]] Ein Paar zerlegen (N26; Karte 2):

  > Im Binder eines `for-each`, im Vektor eines `let` und an der Stelle eines Parameters eines `fn` darf statt eines Namens ein Vektor aus zwei Teilen stehen, jeder ein Name oder `_`; der Wert dort ist dann ein Paar, und die Namen sind sein erster und sein zweiter Teil.

- [[DATA-05]] Ein anderer Vektor statt eines Namens (N27; Karte 2):

  > Ein anderer Vektor an einer dieser Stellen ist `E-FORM-03`.

- [[DATA-06]] Die Namen eines zerlegten Paars (N28; Karte 2):

  > Die Namen in einem solchen Vektor sind dort gebunden wie jeder andere Name des `for-each`, des `let` oder des `fn`.

- [[DATA-07]] Ein Paar vergleichen, ordnen, mischen (N67; P13):

  > Ein Paar hat `Eq`, `Ord`, `Hash` und `Lerp`, wenn beide Teile es haben, und rechnet damit wie ein Record mit den Feldern `first` und `second`.

**Maps**

- [[DATA-08]] Der Typ `Map` (N29; P8):

  > `(Map K V)` ist der Typ einer Map von Schlüsseln aus `K` zu Werten aus `V`; ist `K` nach [[EACH-21]], [[EACH-24]] und [[LIB-58]] kein Schlüssel, ist es `E-TYP-02`.

- [[DATA-09]] Die Map in geschweiften Klammern (N30; P8):

  > In einem Ausdruck ist `{k v …}` die Map, die zu jedem Schlüssel `k` den Wert `v` dahinter hält.

- [[DATA-10]] Ein Schlüssel ohne Wert (N31; P8):

  > Eine ungerade Zahl von Ausdrücken in `{…}` ist `E-FORM-03`.

- [[DATA-11]] Derselbe Schlüssel zweimal (N32; P8):

  > Kommt in `{…}` ein Schlüssel mehrmals vor, gilt der letzte Wert am Platz des ersten, und die Runtime warnt.

- [[DATA-12]] `get` (N33; P9):

  > `(get m k)` ist `(Some v)` mit dem Wert `v`, den die Map `m` zu `k` hält, und `(None)`, wenn sie keinen hält.

- [[DATA-13]] `entries` (N34; W1, P9):

  > `(entries m)` ist die Liste der Einträge der Map `m`, jeder ein Paar aus Schlüssel und Wert.

- [[DATA-14]] Die Folge der Einträge (N35; Karte 3):

  > Die Einträge einer Map stehen in der Folge, in der ihre Schlüssel zuerst vorkamen.

- [[DATA-15]] `group-by` (N36; P9):

  > `(group-by xs f)` ist die Map, die zu jedem Schlüssel `(f x)` die Liste der Elemente `x` von `xs` mit diesem Schlüssel hält, in der Folge von `xs`.

- [[DATA-16]] Eine Map ist keine Sammlung (N37; W1):

  > Eine Map, wo eine Sammlung erwartet wird, ist `E-TYP-07`, mit dem Vorschlag `(entries m)`.

- [[DATA-17]] `keys` (N87; P20):

  > `(keys m)` ist die Liste der Schlüssel der Map `m`, in der Folge von `(entries m)`.

- [[DATA-18]] `values` (N88; P20):

  > `(values m)` ist die Liste der Werte der Map `m`, in der Folge von `(entries m)`.

- [[DATA-19]] Gleiche Maps (N65; Karte 3, P13):

  > Zwei Maps sind gleich, wenn ihre `entries` gleich sind.

**Eine Map ändern**

- [[DATA-41]] `put` (N93; Karte 8):

  > `(put m k v)` ist die Map `m` mit dem Wert `v` zum Schlüssel `k`, am Platz, den `k` in `m` hat, und sonst am Ende.

- [[DATA-42]] `remove` (N95; P22):

  > `(remove m k)` ist die Map `m` ohne den Eintrag zum Schlüssel `k` und `m` selbst, wenn sie keinen hat.

- [[DATA-43]] `from-entries` (N96; P22):

  > `(from-entries ps)` ist die Map, die zu jedem Paar der Liste `ps` dessen ersten Teil als Schlüssel und dessen zweiten als Wert hält, in der Folge von `ps`.

- [[DATA-44]] Ein Schlüssel mehrmals in `from-entries` (N97; P22):

  > Kommt in `ps` ein Schlüssel mehrmals vor, gilt in `(from-entries ps)` der letzte Wert am Platz des ersten, und die Runtime warnt.

**Listen**

- [[DATA-20]] `sort-by` (N38; P10):

  > `(sort-by xs f)` ist die Liste `xs`, aufsteigend nach `(f x)` geordnet; Elemente, von denen keines vor dem anderen steht, behalten ihre Folge.

- [[DATA-21]] Ein Schlüssel ohne Ordnung (N39; P10):

  > Hat der Typ von `(f x)` kein `Ord`, ist `sort-by` `E-TYP-12`.

- [[DATA-22]] NaN beim Sortieren (N40; P10):

  > Für `sort-by` steht NaN hinter jeder anderen `Float`, auch in einem Teil des Schlüssels.

- [[DATA-23]] `sort` (N81; P19):

  > `(sort xs)` ist `(sort-by xs (fn [x] x))`.

- [[DATA-24]] `reverse` (N82; P19):

  > `(reverse xs)` ist die Liste `xs` in umgekehrter Folge.

- [[DATA-25]] `drop` (N83; P19):

  > `(drop xs n)` ist die Liste `xs` ohne ihre ersten `n` Elemente, leer, wenn sie nicht mehr hat, und ganz, wenn `n` kleiner als 1 ist.

- [[DATA-26]] `at` (N41; W2):

  > `(at xs i)` ist `(Some x)` mit dem Element `x` am Platz `i` der Liste `xs`, von 0 an gezählt, und `(None)`, wenn es den Platz nicht gibt.

- [[DATA-27]] `at` mit einer Randregel (N42; W2):

  > Mit `:edge :clamp` nimmt `at` für einen Platz, den es nicht gibt, den nächsten, den es gibt, und mit `:edge :wrap` zählt es im Kreis.

- [[DATA-28]] `at` an einer leeren Liste (N43; W2):

  > An einer leeren Liste gibt `at` auch mit einer Randregel `(None)`.

- [[DATA-29]] Eine andere Randregel (N44; W2):

  > Eine andere Randregel an `at` als `:clamp` und `:wrap` ist `E-TYP-09`.

- [[DATA-30]] `at!` (N45; W5):

  > `(at! xs i)` ist das Element am Platz `i` der Liste `xs`, von 0 an gezählt, und scheitert, wenn es den Platz nicht gibt.

- [[DATA-31]] `set-at` (N46; P15):

  > `(set-at xs i x)` ist die Liste `xs` mit `x` am Platz `i`.

- [[DATA-32]] `set-at` an einem Platz, den es nicht gibt (N47; P15):

  > Gibt es den Platz `i` nicht, ist `(set-at xs i x)` gleich `xs`, und die Runtime warnt.

- [[DATA-33]] `is-none` (N48; P15):

  > `(is-none o)` ist wahr, wenn die `Option` `o` `(None)` ist, und sonst falsch.

- [[DATA-34]] `contains?` (N84; P20):

  > `(contains? xs x)` ist wahr, wenn ein Element der Liste `xs` gleich `x` ist, und sonst falsch.

- [[DATA-35]] `distinct` (N85; P20):

  > `(distinct xs)` ist die Liste der Elemente von `xs`, vor denen kein gleiches steht, in ihrer Folge.

- [[DATA-36]] Suchen ohne `=` (N86; P20):

  > Hat der Typ der Elemente kein `=`, sind `contains?` und `distinct` `E-TYP-12`.

- [[DATA-37]] Gleiche Listen (N64; P13):

  > Zwei Listen sind gleich, wenn sie gleich viele Elemente haben und jedes gleich dem am selben Platz ist.

- [[DATA-38]] Wann eine Liste oder eine Map ein `=` hat (N66; P13):

  > Hat ein Element einer Liste oder ein Wert einer Map kein `=`, hat die Liste oder die Map kein `=`.

**Kurven**

- [[DATA-39]] `points` (N68; P14):

  > `(points c)` ist die Liste der Eckpunkte der Kurve `c` in ihrer Reihenfolge.

- [[DATA-40]] `length-of` (N69; P14):

  > `(length-of c)` ist die Summe der Längen der geraden Stücke der Kurve `c` nach [[DRAW-15]], vom Anfang an addiert, als `Float`.

**Vergleichen und Ableiten**

- [[IFACE-19]] Die Interfaces, die `derive` schreibt (N49; W3, P12):

  > Die Interfaces, für die `derive` eine Instanz schreibt, sind `Eq`, `Ord`, `Hash` und `Lerp`.

- [[IFACE-20]] Mehrere Interfaces in einem `derive` (N50; P12):

  > `(derive A B … T)` steht für `(derive A T)`, `(derive B T)` und so fort.

- [[IFACE-21]] Was `Ord` von selbst hat (N51; P11):

  > `Int`, `Float`, `String`, `ShowTime` und `Duration` haben `Ord` von selbst.

- [[IFACE-22]] `<` an einem Typ ohne `Ord` (N59; P11):

  > `<` an Werten eines Typs ohne `Ord`, der weder ein Vektor noch `Color` noch `Id` ist, ist `E-TYP-12`.

- [[IFACE-23]] Records ordnen (N53; P11):

  > `(derive Ord T)` ordnet zwei Records nach dem ersten Feld, in dem einer vor dem anderen steht.

- [[IFACE-24]] Enums ordnen (N54; P11):

  > `(derive Ord E)` ordnet zwei Werte eines Enums nach der Folge ihrer Fälle in `defenum` und bei gleichem Fall nach dem Payload wie die Felder eines Records.

- [[IFACE-25]] Was `Hash` von selbst hat (N55; W3):

  > `Hash` haben von selbst die Typen, die [[RAND-05]] als Argumente von `hash` nennt.

- [[IFACE-26]] Wie `hash` einen Wert mit `Hash` nimmt (N56; W3):

  > Nach `(derive Hash T)` nehmen `hash`, `hash-float` und das Salz von `random`, `random2` und `random3` einen Wert von `T` wie die Werte seiner Felder in ihrer Folge, bei einem Enum die Nummer seines Falls ab 0 und dahinter die Werte seines Payloads.

- [[IFACE-27]] Wie `id-of` einen Wert mit `Hash` nimmt (N57; W3):

  > Nach `(derive Hash T)` nehmen `id-of` und `new-id` einen Wert von `T` als einen Wert dieses Typs, verschieden von jedem Wert eines anderen Typs.

- [[IFACE-28]] Records mischen (N58; W4):

  > `(derive Lerp T)` mischt zwei Records Feld für Feld, jedes Feld mit dem `Lerp` seines Typs.

- [[IFACE-29]] Ein Feld ohne das Interface (N60; W3, W4, P12):

  > Hat ein Feld oder ein Payload das Interface nicht, ist das `derive` `E-TYP-12`.

- [[IFACE-30]] Kein `Lerp` für ein Enum (N61; W4):

  > `(derive Lerp E)` für ein Enum `E` ist `E-TYP-12`.

- [[IFACE-31]] `derive` für einen Typ der Bibliothek (N62; P6):

  > Ein `derive` für einen Typ, den das Programm nicht definiert und der das Interface nicht hat, ist `E-TYP-12`.

- [[IFACE-32]] Wer welche Instanz schreibt (N63; W6):

  > Eine `instance` von `Eq`, `Ord` oder `Hash` und ein `derive` mit einem Interface des Programms sind `E-TYP-16`.

**Neuer Wortlaut für entschiedene Regeln**

- [[LET-01]] Schreibweise (N89; Karte 2):

  > Ein `let` hat die Gestalt `(let [name ausdruck …] körper)`: einen Vektor aus Paaren von Name und Ausdruck, danach einen Körper; statt eines Namens darf ein Vektor aus zwei Namen stehen, der ein Paar zerlegt.

- [[GPU-39]] Geometrie im GPU-Körper lesen (N70; Karte 6):

  > In einem GPU-Körper eine Geometrie zu lesen ist ein Fehler, in einem `fn` auf der CPU nicht.
