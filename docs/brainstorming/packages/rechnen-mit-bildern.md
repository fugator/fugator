# Rechnen mit Bildern: Fragen zum Entscheiden

Paket Rechnen mit Bildern, [Issue #361](https://github.com/fugator/fugator/issues/361). Stand vor der ersten Karte: 22.12.2026, geprüft an `main` bei 7563afa und an den offenen Pull Requests 337 (Zeichnen und Raster), 348 (Gemälde und Animation) und 349 (Rechnen und Farbe). Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Bilder sind in Fuga Werte: `(+ a b)` addiert zwei Bilder Texel für Texel, `prev` merkt sich ein ganzes Bild. Das ist entschieden ([[ADR-0058]]). Was fehlt, ist der Teil darum herum: Der Prüfer kennt den Typ `(Texture Color)` nicht, `max` und `mix` rechnen nicht über Bilder, `xfade` blendet keine zwei Bilder, und `fill` gibt es nicht. Von den 113 Dateien des Korpus halten 47 an einer dieser Stellen an, darunter 13 Dateien der Szenarien.
2. **Vier Karten**, weil Programme der Szenarien oder des Korpus unter den Antworten verschieden ausgehen ([[ADR-0079]] Satz 1):
   - **K1 Ein Wert, der auf der GPU gelesen wird.** SZ-09 schreibt `(defop laplace [(c (Texture Stoffe)) (px IVec2)] -> Stoffe …)`. Unter der Empfehlung stimmt das, unter der anderen Antwort ist es ein Fehler.
   - **K2 Die Namen der Bibliothek über Bildern.** Die Show in `korpus/projekt` lässt Striche nachleuchten, mit `max` über zwei Bilder. Unter der Empfehlung geht das, unter der anderen Antwort nicht.
   - **K3 Zwei Bilder überblenden.** SZ-11 blendet am Ende in drei Sekunden nach Schwarz. Unter der Empfehlung tut `xfade` das, unter der anderen Antwort ist es `E-TYP-12`.
   - **K4 `fill`.** 34 Dateien des Korpus füllen ein Bild mit `(fill größe wert)`. Unter der Empfehlung gibt es das, unter der anderen Antwort schreiben sie `generate`.
3. **Ohne Karte** entscheidet dein Merge: die Typen der Raster und die Liste der Texel-Typen (W1), dass ein Wert auf der GPU außerhalb eines GPU-Körpers keiner der CPU ist (W2), ein Konflikt zwischen [[IFACE-11]] und [[RASTER-32]] (W3), was ein Pool auf der CPU trägt (W4), dass im GPU-Körper kein Raster entsteht (W5), vier kleine Fragen (P1 bis P4) und neun Folgerungen (Z1 bis Z9). Willst du zu einer davon eine Karte, bekommst du sie ([[ADR-0079]] Satz 5).
4. Der Bau bringt die Entscheidung ADR-0111 und 23 neue Regeln (N1 bis N23), aber keinen neuen Fehlercode. Er beginnt erst auf dein Wort und nach den Pull Requests 337 und 349.

## Worum es geht

Alles beginnt mit einem Bild aus zwei Texeln, links 0.25, rechts 0.75. In den Beispielen heißt es `a`; `[0.25 0.75]` ist seine eine Zeile:

```text
(let [a (generate (rel 1.0) (fn [p] p.uv.x))] …)      ; bei 2 × 1: [0.25 0.75]
```

| Du schreibst | heute im Modell | unter den Empfehlungen |
| --- | --- | --- |
| `(+ a 1.0)` | `[1.25 1.75]` | ebenso |
| `(max a 0.5)` | hält an (`library`) | `[0.5 0.75]` (K2) |
| `(< 0.5 a)` | `[false true]` | ebenso |
| `(> a 0.5)` | hält an (`library`) | `[false true]` (K2) |
| `(mix a 1.0 0.5)` | hält an (`library`) | `[0.625 0.875]` (K3) |
| `(fill (rel 1.0) 0.5)` | hält an (`library`) | `[0.5 0.5]` (K4) |
| `(defop heller [(b (Texture Float))] -> (Texture Float) (+ b 1.0))` mit `(heller a)` | hält an (`library`) | `[1.25 1.75]` (W1) |
| `(defop f [] -> Float a)` mit `a` als Bild | rechnet, obwohl es kein `Float` ist | `E-TYP-09` (W1) |
| `(for-each [x [1 2] :key a] x)` | rechnet, obwohl ein Bild kein Schlüssel ist | `E-TYP-02` (Z4) |

**Umfang.** Johannes hat es am 22.12.2026 um 14:34 UTC so gewollt: „Alles drei“ auf drei Vorschläge des Koordinators, deren zweiter hieß „Rechnen mit Bildern vorbereiten? Das ist die größte Lücke für Shows. Du bekommst erst Lesefassung und Karten.“ Vorbereitet ist dieses Dokument; Karten und Bau kommen auf sein Wort. Die Lücke hat das Durchrechnen aller Formen gegeneinander gezeigt (Bericht vom 22.12.2026, nicht im Repository).

**Stand.** Wo das Modell heute anhält, steht in drei Kästen: `raster-signatures` in [[67-rasters]] („Die Typen der Raster … kennt der Prüfer der Typen ([[54-types]]) nicht“), `texel-types` in [[64-collections]] („Was fehlt, ist der Code“) und `library`, wo ein Name der Bibliothek auf ein Raster trifft. Zu Letzterem sagt [[ADR-0088]]: „Ob sie Texel-Operatoren nach [[RASTER-31]] sind, die [[RASTER-30]] über Raster hebt, sagt kein Satz dieses Pakets“.

**So liest du es.** Zuerst die vier Karten, jede mit ihrem Programm, den Antworten und Beispielen unter jeder Antwort. Dann, was ohne Karte entschieden wird. Die Sätze, die Regeln werden sollen, stehen am Ende, N1 bis N23. Entschiedenen Text zitiere ich wörtlich mit seiner Stelle. Die Ergebnisse habe ich von Hand aus den Sätzen gerechnet; wo ein Nachbarprogramm im heutigen Modell dieselbe Rechnung tut, habe ich dort nachgeprüft (Abschnitt „Belege“). Code trägt keine Datei. Eine Farbe steht als `(r g b a)`, vormultipliziert ([[LIB-42]]). „Bild“ meint eine `Texture`, „Raster“ auch Volumen und einzelne Werte auf der GPU, „oberste Ebene“ wie in [[GPU-07]] jede Stelle außerhalb eines GPU-Körpers.

## Entschiedener Text, auf dem alles steht

| Satz | Stelle |
| --- | --- |
| „Ein Raster ist ein Wert in null (`GpuValue`), zwei (`Texture`) oder drei (`Volume`) Dimensionen; die Dimension folgt aus dem Typ der Größe.“ | `kern.md` 6.2 Nr. 1 |
| „Den Ort eines Werts bestimmt sein Typ, den Ort einer Rechnung die Stelle, an der sie steht.“ | [[GPU-01]] |
| „Eine Rechnung auf der GPU bedeutet dieselbe Rechnung auf der CPU, Texel für Texel und Element für Element.“ | [[GPU-16]] |
| „Lifting ist Kurzschreibweise, definiert über `texel`.“ | [[RASTER-29]] |
| „Ein Texel-Operator, der Raster bekommt, bedeutet `generate` über ihre gemeinsame Größe, mit dem Operator auf den Texeln an derselben Stelle; ein Wert der CPU und ein Raster mit null Dimensionen gelten dabei für jeden Texel.“ | [[RASTER-30]] |
| „Über Raster geliftet werden nur Texel-Operatoren: reine Operatoren nur über Texel-Typen (feste Größe aus Zahlen, Enums ohne Payload), ohne Raster-Parameter und ohne Delegates.“ | [[RASTER-31]] |
| „Direkt passende Typen (Instanzen) gehen vor.“ | [[RASTER-32]] |
| „Aggregate liefern das Raster mit null Dimensionen.“ | [[RASTER-33]] |
| „Das Format eines Rasters folgt seinem Texel-Typ: `Color` 16 Bit Float, sonstige Floats 32 Bit, `Int` und Enum 32 Bit Integer, `Bool` 8 Bit, und `:format` überschreibt es.“ | [[RASTER-50]] |
| „Ein Pool trägt Werte fester Größe: im GPU-Pool Texel-Typen und Records daraus, im CPU-Pool auch `Id`.“ | [[COLL-15]] |
| „Ein Aufruf einer Methode nimmt die Instanz für den Typ an der Stelle des Typparameters; gibt es keine, ist es `E-TYP-12`.“ | [[IFACE-11]] |
| „Hat der Typ der Zweige keine Instanz von `Lerp`, ist das `xfade` `E-TYP-12`.“ | [[FADE-20]] |
| „`(over unten oben)` legt `oben` über `unten`, je Kanal oben + unten·(1 − oben.a); über Rastern Texel für Texel.“ | [[DRAW-05]] |
| „Im GPU-Körper etwas anzulegen oder zu speichern, etwa eine `Seq` in ein Feld, ist ein Fehler.“ | [[GPU-29]] |
| „Methoden von Interfaces sind immer rein (W3).“ | `kern.md` 3 Nr. 3 |

## Einteilung

| Punkt | Karte | Warum |
| --- | --- | --- |
| K1 Der Typ eines Werts, der im GPU-Körper gelesen wird (Wurzel) | **ja** | SZ-09 Zeile 16 bekommt unter B einen Fehler, unter A nicht |
| K2 Namen der Bibliothek über Rastern (Wurzel) | **ja** | `projekt/lib/fx.fuga` Zeile 5, `27-bloom` Zeile 15 und `32-scopes` Zeile 24 bekommen unter B einen Fehler |
| K3 `lerp`, `mix` und `xfade` über Rastern (Konflikt mit dem Wortlaut von [[FADE-20]]) | **ja** | SZ-11 Zeile 89, SZ-01 Zeile 18, `07-szenen` Zeile 20, `projekt/show.fuga` Zeile 14, `27-bloom` Zeile 38, `14-kamera` Zeile 19 und `25-szene3d` Zeile 59 bekommen unter B einen Fehler |
| K4 `fill` | **ja** | 34 Dateien bekommen unter B einen Fehler |
| W1 Die Typen der Raster und die Texel-Typen (Wurzel) | keine | Alle Programme schreiben die Typen so, und jeder Typ, den eines als Texel oder in einem Pool schreibt, steht auf der Liste oder kommt aus einem anderen Paket |
| W2 Ein Wert auf der GPU ist auf oberster Ebene keiner der CPU (Wurzel) | keine | folgt aus [[GPU-01]]; kein Programm des Korpus gibt einen solchen Wert dorthin, wo einer der CPU stehen muss, außer in Fehlerfällen |
| W3 Methoden über Rastern (Konflikt [[IFACE-11]] gegen [[RASTER-32]]) | keine | Kein Programm ruft außer `lerp` eine Methode über einem Raster; `lerp` steht in K3 |
| W4 Was ein Pool auf der CPU trägt (Konflikt im Wortlaut von [[COLL-15]]) | keine | Kein Programm legt einen Pool an, der unter den Antworten verschieden ausgeht |
| W5 Ein Raster, das im GPU-Körper entsteht (Konflikt [[GPU-29]] gegen [[GPU-68]]) | keine | Kein Programm legt dort eines an |
| P1 bis P4 | keine | Kein Programm wird unter den Antworten verschieden |
| Z1 bis Z9 | keine | folgen aus entschiedenen Sätzen oder aus den Punkten oben |

## Fragen mit Karte

### K1 Welchen Typ hat, was ein Operator auf der GPU liest?

**Das Programm.** SZ-09 rechnet auf der LED-Wand zwei Stoffe, die sich mischen, 1024 × 1024 Texel, acht Schritte je Bild. Ein Operator liest dafür die Nachbarn eines Texels (`korpus/neu/SZ-09-gpu-simulation.fuga`, Zeile 16, gekürzt), und der Delegate von `generate` in `schritt` ruft ihn für jeden Texel (Zeile 31):

```text
(defop laplace [(c (Texture Stoffe)) (px IVec2)] -> Stoffe
  (let [l (texel c (ivec2 (- px.x 1) px.y) :edge :wrap)
        …
        m (texel c px)]
    (Stoffe :a (- (* 0.25 (+ (+ l.a r.a) (+ o.a u.a))) m.a) …)))
```

`laplace` nimmt ein Bild, wird also nicht geliftet ([[RASTER-31]]). `texel` liest einen Wert, der auf der GPU liegt. Auf oberster Ebene heißt so ein Wert `(GpuValue Stoffe)` (W1). Die Frage ist, ob er im Shader auch so heißt.

- **A: Im GPU-Körper heißt er `Stoffe` (Empfehlung).** Dort liegt alles auf der GPU, also sind `Stoffe` und `(GpuValue Stoffe)` derselbe Typ: im Delegate von `generate`, in einem Slot auf der GPU und in jedem Operator, der dort läuft. Auf oberster Ebene bleiben es zwei. SZ-09 stimmt, wie es dasteht.
- **B: Er heißt überall `(GpuValue Stoffe)`.** Dann passt das Ergebnis von `laplace` nicht: `E-TYP-09` in Zeile 16. SZ-09 schreibt `-> (GpuValue Stoffe)`, und jeder Operator, der im Shader aus einem Bild liest, ebenso; dass `(Stoffe :a …)` Werte auf der GPU als Felder nimmt, brauchte noch einen eigenen Satz.

**Beispiele**, je bei 2 × 1:

| Programm | A | B |
| --- | --- | --- |
| `(defop rechts [(c (Texture Float)) (px IVec2)] -> Float (texel c (ivec2 (+ px.x 1) px.y) :edge :wrap))` in Zeile 1, dann `(let [a (generate (rel 1.0) (fn [p] p.uv.x))] (generate (rel 1.0) (fn [p] (rechts a p.px))))` | `[0.75 0.25]` | `E-TYP-09` in Zeile 1 |
| dasselbe mit `-> (GpuValue Float)` | `[0.75 0.25]` | `[0.75 0.25]` |
| `rechts` mit `-> Float` auf oberster Ebene: `(rechts a (ivec2 0 0))` | `E-TYP-09` am Aufruf, mit dem Weg (N3) | `E-TYP-09` in Zeile 1 |
| `(defop hell [(b (Texture Float))] -> Float (mean b :else 0.0))`, gerufen in `(generate (rel 1.0) (fn [p] (* p.uv.x (hell a))))` | `[0.125 0.375]` | `E-TYP-09` in Zeile 1 |
| `(defop halb [(x Float)] -> Float (* x 0.5))` auf oberster Ebene über einem Wert auf der GPU: `(halb (mean a :else 0.0))` | 0.25 als Wert auf der GPU, denn `halb` wird geliftet ([[RASTER-30]]) | ebenso |
| `(let [f (fn [x] (* x 2.0))] (generate (rel 1.0) (fn [p] (f (texel a p.px)))))` | `[0.5 1.5]` | `[0.5 1.5]` |

**Warum A.** [[RASTER-29]] erklärt Lifting über `texel`: `(halb a)` heißt `(generate … (fn [p] (halb (texel a p.px))))`, und `halb` nimmt dort einen `Float`. A sagt für jeden Operator, was dieser Satz für den gelifteten schon voraussetzt. A passt auch zu [[GPU-01]]: Im GPU-Körper bestimmt die Stelle den Ort, also muss der Typ ihn dort nicht nennen. Gegen A spricht, dass man einem Operator wie `rechts` nicht ansieht, dass er mit `-> Float` nur im GPU-Körper passt; das sagt erst der Fehler am Aufruf. Mit `-> (GpuValue Float)` passt er an beiden Stellen. Kein Programm des Korpus ruft einen solchen Operator an beiden Stellen.

**Sätze:** N1 bis N3. Unter B heißt N1: „Ein Wert auf der GPU mit dem Texel-Typ `T` hat überall den Typ `(GpuValue T)`.“; N2 und N3 fallen weg, und ein Satz sagt, dass ein Konstruktor Werte auf der GPU nimmt.

### K2 Rechnen `max`, `abs`, `length` und die anderen Namen der Bibliothek über Bilder?

**Das Programm.** Die Show in `korpus/projekt` lässt in den Szenen Sturm und Finale die Striche nachleuchten (`lib/fx.fuga`, Zeile 4 und 5):

```text
(defop nachleuchten [(src (Texture Color)) (halt Float)] -> (Texture Color)
  (let [x (max src (* halt (prev x (fill (size-of src) (rgb 0 0 0)))))] x))
```

Je Texel und Kanal bleibt der hellere von beiden: das neue Bild oder das alte, um `halt` dunkler. `*` rechnet heute schon über Bilder, `max` nicht: [[ADR-0088]] hat die Frage offengelassen. Für `over` ist sie entschieden: Es rechnet „über Rastern Texel für Texel“ ([[DRAW-05]]).

- **A: Sie rechnen Texel für Texel (Empfehlung).** Jeder Name der Bibliothek, der rein ist und nur Zahlen, `Bool`, Vektoren, Farben und andere Texel-Typen nimmt und gibt, wird über Raster geliftet, wie `+`, `*` und `over`.
- **B: Sie rechnen nicht über Bilder.** Ein Bild an `max` ist `E-TYP-09`, und man schreibt `(generate (size-of src) (fn [p] (max (texel src p.px) …)))`. Geliftet werden nur die Operatoren des Kerns, eigene `defop` und als Ausnahme `over`. Dann geht `(< 0.5 a)`, `(> a 0.5)` aber nicht, und wer `max` in einen eigenen Operator `heller` steckt, darf es doch.

Ob man zwei Bilder **mischen** darf, mit `lerp`, `mix` und `xfade`, entscheidet allein K3, gleich wie du hier wählst.

**Beispiele:**

| Programm | A | B |
| --- | --- | --- |
| `nachleuchten` bei 1 × 1 mit `halt` 0.5, im ersten Tick ein weißes Bild, danach schwarze | `(1.0 1.0 1.0 1.0)`, dann `(0.5 0.5 0.5 1.0)`, dann `(0.25 0.25 0.25 1.0)` | `E-TYP-09` in Zeile 2 |
| dasselbe mit `halt` 0.9, wie im Sturm | rot, grün und blau je 1.0, 0.89990234375, 0.81005859375, 0.72900390625: Das Bild liegt in 16 Bit ([[RASTER-51]]) | `E-TYP-09` in Zeile 2 |
| `(max a 0.5)` bei 2 × 1 | `[0.5 0.75]` | `E-TYP-09` |
| `(> a 0.5)` bei 2 × 1 | `[false true]` | `E-TYP-09` |
| `(hash a)` bei 2 × 1 | `[779189145 56370892]` | `E-TYP-09` |
| `(length (generate (rel 1.0) (fn [p] (vec2 3.0 4.0))))` bei 2 × 1 | `[5.0 5.0]` | `E-TYP-09` |
| `(/ 0.18 (max (mean a :else 0.0) 0.001))`, die Belichtung aus `32-scopes` Zeile 24 | ein Wert auf der GPU, 0.36000001430511475 | `E-TYP-09` |
| `(seconds a)`: `Duration` ist kein Texel-Typ (W1) | `E-TYP-09` | `E-TYP-09` |

**Welche Namen das sind.** `>`, `<=`, `>=`, `and`, `or`, `min`, `max`, `clamp`, `abs`, `sqrt`, `floor`, `ceil`, `round`, `fract`, `floor-int`, `ceil-int`, `round-int`, `int`, `float`, `vec2`, `vec3`, `ivec2`, `ivec3`, `rgb`, `rgba`, `dot`, `length`, `distance`, `normalize`, `over`, `hash`, `hash-float`, `random`, `random2` und `random3`; dazu aus Pull Request 349 die Funktionen, das Rauschen und die Farboperatoren. `gradient-map` gehört dazu, weil es seit deiner Antwort auf Karte 4 dort (22.12.2026, 14:14 UTC) seine Farben als Argumente nimmt. Gemeint ist der Aufruf, nicht der Name: `hash` nimmt auch einen `String`, und mit einem `String` neben einem Bild wird nicht geliftet. Nicht dabei ist, was eine Liste, eine `Option`, einen `String`, eine `Duration` oder eine `Id` nimmt oder gibt.

**Warum A.** [[RASTER-31]] nennt die Bedingung, rein und nur Texel-Typen, und die Namen erfüllen sie; in einem GPU-Körper rechnen sie nach [[GPU-17]] ohnehin. Unter B hinge an der Herkunft eines Operators, ob er über Bilder geht: aus dem Kern oder aus der Bibliothek, und dort wieder `over` anders als `max`. Das merkt man sich auf der Bühne nicht. Warnungen, die einzelne Texel auslösen, zählt [[GPU-67]] schon zu einer zusammen.

**Satz:** N4. Unter B: „Die Namen der Bibliothek werden nicht über Raster geliftet, außer wo ihre Regel es sagt.“

### K3 Blendet `xfade` zwei Bilder ineinander?

**Das Programm.** SZ-11 blendet am Ende des Stücks in drei Sekunden nach Schwarz (`korpus/neu/SZ-11-timeline-mit-spuren.fuga`, Zeile 89 bis 91):

```text
zeigt   (xfade (teil-bei k) :time 3.0
          ((Ende) (fill (rel 1.0) (rgb 0.0 0.0 0.0)))
          (_      bild))
```

SZ-01, `07-szenen` und `projekt/show.fuga` blenden so zwischen ihren Szenen. Das Paket Übergänge gab die Frage weiter: „`xfade` über Raster: ob `lerp` über ein Raster geliftet wird und `Lerp` für `Color`“ (`docs/brainstorming/packages/uebergaenge.md`, „Nicht in diesem Paket“). `Lerp` für `Color` gibt es seither ([[LIB-40]]); für `(Texture Color)` schreibt niemand eine Instanz, und nach dem Wortlaut von [[FADE-20]] wäre das `xfade` damit `E-TYP-12`.

- **A: Ja, Texel für Texel (Empfehlung).** Hat der Texel-Typ eine Instanz von `Lerp`, genügt sie auch für ein Raster aus ihm. `lerp` und `mix` über zwei Bilder und `xfade` zwischen Bildern mischen Texel für Texel, auch wenn du in K2 B wählst.
- **B: Nein.** `xfade` mischt nur, wofür eine Instanz dasteht. `lerp`, `mix` und `xfade` mit Bildern sind `E-TYP-12`, auch wenn du in K2 A wählst. Wer Bilder blenden will, führt das Gewicht selbst und schreibt ein `generate`.

**Beispiel**, der Schluss von SZ-11 im Kleinen, bei 1 × 1; `:time 0.06666667` macht vier Schritte daraus ([[FADE-32]]):

```text
(defenum Teil (Laeuft) (Ende))
(let [t (+ (prev t 0) 1)
      k (if (< t 3) (Laeuft) (Ende))]
  (xfade k :time 0.06666667
    ((Ende) (generate (rel 1.0) (fn [p] (rgb 0.0 0.0 0.0))))
    (_      (generate (rel 1.0) (fn [p] (rgb 1.0 0.5 0.25))))))
```

| Tick | A | B |
| --- | --- | --- |
| 1 und 2 | `(1.0 0.5 0.25 1.0)` | `E-TYP-12` in Zeile 4 |
| 3 | `(0.75 0.375 0.1875 1.0)` | |
| 4 | `(0.5 0.25 0.125 1.0)` | |
| 5 | `(0.25 0.125 0.0625 1.0)` | |
| ab 6 | `(0.0 0.0 0.0 1.0)` | |

| Programm, bei 2 × 1 | A | B |
| --- | --- | --- |
| `(mix a 1.0 0.5)` | `[0.625 0.875]` | `E-TYP-12` |
| `(mix (rgb 0 0 0) (rgb 1 1 1) a)`: das Gewicht ist selbst ein Bild, eine Maske | `(0.25 0.25 0.25 1.0)` und `(0.75 0.75 0.75 1.0)` | `E-TYP-12` |
| `xfade` zwischen zwei Rastern aus `Int` | `E-TYP-12`, denn `Int` hat keine Instanz | `E-TYP-12` |
| `xfade` zwischen einem Bild aus `(rel 1.0)` und einem aus `(rel 0.5)` | `E-GROESSE-01` ([[RASTER-22]]) | `E-TYP-12` |

**Warum A.** Vier Programme des Korpus blenden so zwischen Bildern, drei mischen Bilder mit `mix`, und ein Szenenwechsel ist der häufigste Handgriff einer Show. Die Rechnung steht schon in [[FADE-17]]; sie läuft nur je Texel. A trägt weiter: `smooth` über einen Wert auf der GPU, wie in `32-scopes` Zeile 22, braucht dieselbe Instanz, und der Befund N32.1 dort fragte danach. A liest [[FADE-20]] neu, ohne den Wortlaut zu ändern: Die Instanz darf vom Texel-Typ kommen. Schreibt ein Programm selbst eine Instanz für `(Texture Color)`, geht sie vor ([[RASTER-32]]); eine zweite Instanz nach [[IFACE-05]] ist das nicht, denn die Bibliothek schreibt keine.

**Sätze:** N5 und N6; N6 hebt `lerp` und mit ihm `mix` ([[LIB-29]]) über Bilder, auch mit einem Bild als Gewicht, und gilt für jede Methode (W3). Unter B: „Ein Raster hat keine Instanz von `Lerp`, außer das Programm schreibt eine.“

### K4 Gibt es `fill`?

**Das Programm.** SZ-10 taucht die Wand in eine Farbe, die mit dem Mikrofon pulst (`korpus/neu/SZ-10-konzerttour.fuga`, Zeile 12):

```text
(output main (fill (rel 1.0) (* hell (rgb 1.0 0.5 0.2))))
```

34 Dateien des Korpus schreiben `fill`, zusammen 47-mal, oft als Startwert eines `prev`, immer mit der Größe zuerst und dem Wert danach. Das Paket Raster und GPU gab den Namen an die Bibliothek ([[ADR-0058]]: „Operatoren der Bibliothek: `fill`, …“), und dort fehlt er noch.

- **A: Ja, `(fill größe wert)` (Empfehlung).** Ein Raster dieser Größe, dessen Texel alle `wert` sind.
- **B: Nein.** `fill` ist ein unbekannter Name, und die 34 Dateien schreiben `(generate (rel 1.0) (fn [p] wert))`.

**Beispiele:**

| Programm | A | B |
| --- | --- | --- |
| `(fill (rel 1.0) 0.5)` bei 2 × 1 | `[0.5 0.5]` | Fehler am Namen `fill` |
| `(fill (vox 2 1 1) (vec3 0 0 0))`, wie in `17-rauch` Zeile 68 | ein Volumen aus zweimal `(0.0 0.0 0.0)` | Fehler am Namen |
| `(fill (size-of a) 0.0)` bei 2 × 1 | `[0.0 0.0]` | Fehler am Namen |
| `(let [x (max a (* 0.5 (prev x (fill (size-of a) 0.0))))] x)` bei 2 × 1 | in jedem Tick `[0.25 0.75]` | Fehler am Namen |
| `(fill (rel 1.0) (mean a :else 0.0))` bei 2 × 1 | `[0.5 0.5]`, ohne `readback` | Fehler am Namen |
| `(fill (rel 1.0) "a")` | `E-TYP-09` (W1) | Fehler am Namen |
| `fill` im Delegate von `generate` | `E-GPU-04` (W5) | Fehler am Namen |

**Warum A.** Ein Bild in einer Farbe ist das Erste, was man schreibt, und der Startwert jedes Nachbilds. Mit `generate` schreibt man dafür einen Delegate, der seinen Parameter nicht liest. Größe und Wert stehen ohne Keyword vorn, wie es die Stilregel in `kern.md` 10.2 (dort K1 Nr. 8) für das vorsieht, „was den Operator ausmacht“.

**Satz:** N7.

## Wurzeln und Konflikte ohne Karte

### W1 Die Typen der Raster, und was ein Texel sein darf (Wurzel)

**Empfehlung.** `(Texture T)`, `(Volume T)` und `(GpuValue T)` sind Typen und dürfen überall stehen, wo ein Typ steht (N9). Zwei sind gleich, wenn Dimension und Texel-Typ gleich sind; die Größe steht nicht darin, sie prüfen [[RASTER-21]] bis [[RASTER-24]] (N10). Texel-Typen sind `Int`, `Float`, `Bool`, `Vec2`, `Vec3`, `IVec2`, `IVec3`, `Color`, Enums ohne Payload und Records, deren Felder alle Texel-Typen sind (N11). Dieselbe Liste gilt für Pools auf der GPU ([[COLL-15]]). Alles andere ist dort `E-TYP-09` (N12): Der Kasten `texel-types` sagt, was fehlt, sei „der Code: Ob ein solcher Typ dort ein Fehler ist und welcher, sagt kein Text“, und die Beispiele von [[COLL-15]] geben für Listen in einem Pool schon `E-TYP-09`.

**Was daran Lesart ist.** [[RASTER-31]] nennt die Texel-Typen in einer Klammer: „feste Größe aus Zahlen, Enums ohne Payload“. `Bool` steht dort nicht, hat aber in [[RASTER-50]] sein Format; Vektoren und Farben haben feste Größe aus Zahlen; Records als Texel nennen [[RASTER-07]] und [[RASTER-08]]. `Duration`, `ShowTime`, `Id` und `Unit` lasse ich auf der GPU weg: Kein Programm schreibt sie dort, und `Id` auf der GPU ist [[NR-13]]. Ein Typ der Bibliothek, der später kommt, etwa `Quat` aus Pull Request 348 oder `Motor` und `Bivector` aus `22-pga`, sagt in seinem Paket, ob er ein Texel-Typ ist.

| Programm | Ergebnis |
| --- | --- |
| `(defop heller [(b (Texture Float))] -> (Texture Float) (+ b 1.0))` mit `(heller a)`, 2 × 1 | `[1.25 1.75]` |
| `(defop f [] -> Float (generate (rel 1.0) (fn [p] 1.0)))` | `E-TYP-09` in Zeile 1; heute rechnet das Modell es |
| `(heller (generate (vox 2 1 1) (fn [p] 1.0)))` | `E-TYP-09`: ein `(Volume Float)` ist keine `(Texture Float)` |
| `(if true a (generate (rel 1.0) (fn [p] (rgb 1.0 0.0 0.0))))` | `E-TYP-09` ([[TYPE-04]]) |
| `(defrecord Teilchen (pos Vec2) (alter Float))` mit `(count (pool Teilchen :capacity 8))` | 0, als Wert auf der GPU |
| `(generate (rel 1.0) (fn [p] (Some 1.0)))` | `E-TYP-09` |
| `(count (pool Id :capacity 4))`, ein Pool auf der GPU | `E-TYP-09`; ein Record mit einem Feld `Id` bleibt `E-GPU-08` ([[GPU-33]]) |
| `(defop f [(b (Texture String))] -> Int 1)` | `E-TYP-09` in Zeile 1 |

**Warum keine Karte.** 20 Dateien schreiben diese Typen, alle so. Jeder Texel und jedes Element eines Pools im Korpus steht auf der Liste, nur `Body` in `22-pga` wartet auf die Typen seiner Felder. Die Größe im Typ hat `27-bloom` schon verworfen: „Der Typ ist gleich, die Groesse nicht: zulaessig, weil Groesse nicht im Typ steht“.

### W2 Auf oberster Ebene ist ein Wert auf der GPU keiner der CPU (Wurzel)

**Empfehlung.** Steht auf oberster Ebene ein `(GpuValue T)`, wo ein `T` erwartet wird, ist es `E-TYP-09`, außer der Operator wird geliftet oder eine Regel nennt einen anderen Code (N14). Die Meldung nennt `readback`. Andere Codes nennen [[RASTER-28]] und [[GPU-27]] (`E-GPU-02` an Größen und Schrittzahlen) und [[RASTER-41]] (`E-LIFT-01` an Bedingungen).

| Programm, `m` ist `(mean a :else 0.0)` | Ergebnis |
| --- | --- |
| `(* m 2.0)` | 1.0, ein Wert auf der GPU: `*` wird geliftet ([[RASTER-30]]) |
| `(defrecord P (hell Float))` mit `(P :hell m)` | `E-TYP-09` |
| `(P :hell (readback m 0.0))` | im ersten Tick `(P :hell 0.0)`, danach `(P :hell 0.5)` ([[GPU-50]]) |
| `(defop dunkler [(b (Texture Float)) (k Float)] -> (Texture Float) (* b k))` mit `(dunkler a m)` | `E-TYP-09`: `dunkler` nimmt ein Bild und wird nicht geliftet; mit `(k (GpuValue Float))` geht es |

**Warum.** „Den Ort eines Werts bestimmt sein Typ“ ([[GPU-01]]), und zurück geht es „nur über `readback`“ (`kern.md` 6.1 Nr. 3). Ein `Float`, der heimlich auf der GPU liegt, bräche beides. SZ-04 und SZ-09 schreiben an dieser Stelle schon `readback`.

### W3 Methoden über Rastern (Konflikt)

[[IFACE-11]] sucht die Instanz „für den Typ an der Stelle des Typparameters“; über einem Bild wäre das `(Texture Float)`, und ohne Instanz ist es `E-TYP-12`. [[RASTER-32]] sagt aber, direkt passende Instanzen „gehen vor“, setzt also voraus, dass sonst geliftet wird, und Methoden sind immer rein (`kern.md` 3 Nr. 3).

**Empfehlung.** Lifting geht nach beiden Sätzen: Gibt es für das Raster keine Instanz, rechnet die Methode mit der des Texel-Typs, Texel für Texel (N6). [[IFACE-11]] gilt dann an jedem Texel, wie [[RASTER-30]] die Rechnung beschreibt. Mit `(definterface Hell [t] (hell [(x t)] -> Float))`, `(instance Hell Float (hell [x] (* x 2.0)))` gibt `(hell a)` bei 2 × 1 `[0.5 1.5]`. Mit einer zweiten Instanz für `(Texture Float)`, die 2.0 gibt, ist es der `Float` 2.0 ([[RASTER-32]]). Unter K3 B gilt der Satz nicht, und `(hell a)` ist `E-TYP-12`. Keine Karte: Kein Programm des Korpus ruft außer `lerp` eine Methode über einem Raster.

### W4 Was ein Pool auf der CPU trägt (Konflikt)

[[COLL-15]] sagt zwei Dinge: „Ein Pool trägt Werte fester Größe“, und dann, was das heißt: „im GPU-Pool Texel-Typen und Records daraus, im CPU-Pool auch `Id`“. Nach dem ersten Halbsatz darf eine `Duration` in einen Pool auf der CPU, nach dem zweiten nicht. [[EFFECT-04]] lässt dort auch `Unit` zu, das der zweite nicht nennt.

**Empfehlung.** Auf der CPU gilt der erste Halbsatz: Ein Pool trägt dort jeden Typ fester Größe (N13). Das sind die Texel-Typen, `Id`, `StrokeId`, `Unit`, `Duration`, `ShowTime` und jedes Enum und jeder Record, dessen Teile alle solche Typen sind, auch `Option`. Ein `String`, eine Liste, ein Raster und ein Typ, der sich selbst enthält, haben keine feste Größe und sind `E-TYP-09`, wie [[COLL-15]] es für Listen schon zeigt.

| Programm | Ergebnis | wenn der zweite Halbsatz gilt |
| --- | --- | --- |
| `(defrecord Teilchen (id Id) (x Float))` mit `(count (pool Teilchen :capacity 4 :domain :cpu))` | 0 ([[GPU-33]]) | 0 |
| `(count (pool Duration :capacity 2 :domain :cpu))` | 0 | `E-TYP-09` |
| `(defenum Wert (Zahl Float) (Leer))` mit `(count (pool Wert :capacity 2 :domain :cpu))` | 0 | `E-TYP-09` |
| `(count (pool String :capacity 2 :domain :cpu))` | `E-TYP-09` | `E-TYP-09` |

Die drei letzten halten heute am Kasten `texel-types` an. Keine Karte: Kein Programm des Korpus legt einen solchen Pool an.

### W5 Ein Raster, das im GPU-Körper entsteht (Konflikt)

[[GPU-29]] verbietet es, im GPU-Körper „etwas anzulegen oder zu speichern“. `generate`, `fill` und jede geliftete Rechnung über ein Bild legen ein Raster an. [[GPU-68]] sagt aber: „Textur pro Element bleibt erlaubt, mit Warnung W03.“, und der Körper eines `for-each` über einen Pool auf der GPU ist ein GPU-Körper ([[GPU-05]]).

**Empfehlung.** Im GPU-Körper gilt [[GPU-29]]: `E-GPU-04` (N8). [[GPU-68]] behält seinen Platz auf oberster Ebene, in einem `for-each` über eine Liste oder einen Pool auf der CPU; über einen Pool auf der GPU sagt es selbst, dass es „dort“ die Warnung nicht gibt. Für `draw` ist es schon so entschieden, mit `E-ZEICHNEN-04` ([[DRAW-45]]), und Pull Request 349 liest [[GPU-29]] für `paper-grain` ebenso.

| Programm, bei 2 × 1 | Ergebnis |
| --- | --- |
| `(generate (rel 1.0) (fn [p] (mean (* a 2.0) :else 0.0)))` | `E-GPU-04`; heute `[1.0 1.0]` |
| `(generate (rel 1.0) (fn [p] (mean (generate (rel 1.0) (fn [q] q.uv.x)) :else 0.0)))` | `E-GPU-04`; heute `[0.5 0.5]` |
| `(let [m (mean (* a 2.0) :else 0.0)] (generate (rel 1.0) (fn [p] m)))`, der Weg | `[1.0 1.0]` |
| `(generate (rel 1.0) (fn [p] (* 2.0 (texel a p.px))))`, der andere Weg | `[0.5 1.5]` |

**Die Gegenposition.** Beides hat eine klare Bedeutung, das Modell rechnet es, und [[GPU-17]] erlaubt, was keine Regel verbietet. Auf einer GPU hieße es aber ein ganzes Bild je Texel, bei 1920 × 1080 zwei Millionen Bilder. Keine Karte: Kein Programm des Korpus tut es, und kein Beispiel einer Regel, das rechnet. Ein Aggregat über ein fertiges Bild, wie `hell` in K1, bleibt erlaubt.

## Kleine Fragen ohne Karte

**P1 Die Komponente eines Bilds.** `t.x` über ein Bild aus `Vec2` ist das Bild der Komponente `x`, und `t.r` über eines aus `Color` sein Rot, wie das Feld eines Rasters aus Records ([[RASTER-08]]). Satz N15. Beispiel: `(let [t (generate (rel 1.0) (fn [p] (vec2 p.uv.x 2.0)))] t.x)` ist bei 2 × 1 `[0.25 0.75]`.

**P2 Was die Formen nehmen und geben.** Sätze N16 bis N21. Ein anderer Typ an ihrer Stelle ist `E-TYP-09`, ein Feld, das `p` nicht hat, `E-TYP-11`, wie bei jedem Wert.

| Programm, bei 2 × 1 | Ergebnis |
| --- | --- |
| `(count a)` | 2, ein `(GpuValue Int)` |
| `(mean (generate (rel 1.0) (fn [p] p.uv)) :else (vec2 0.0 0.0))` | `E-TYP-09`, wie über einer Liste aus `Vec2` |
| `(select true 1.0 2.0)` | 1.0: ohne Raster wählt `select` einen Wert, wie im GPU-Körper |
| `(select (< 0.5 a) 1.0 "x")` | `E-TYP-09` |
| `(generate 3 (fn [p] 1.0))`, `(vox 2.0 1 1)`, `(size-of 3)`, `(readback 1.0 0.0)` | je `E-TYP-09` |
| `(texel a (vec2 0.0 0.0))`, `(sample a (ivec2 0 0))` | je `E-TYP-09`: `texel` zählt Texel, `sample` misst von 0 bis 1 |
| `(rel 1)` | `2x1`: die `1` ist dort ein `Float` ([[NUM-08]]) |
| `(let [k (floor-int 1.0)] (rel k))` | `E-TYP-09`: „ein `Int` als k nehmen die Typen nicht an“ ([[RASTER-18]]) |

**P3 Typvariablen.** `17-rauch` schreibt `(defop advect [(q (Volume t)) …] -> (Volume t) :where [(Lerp t)] …)`. Hinter `Texture`, `Volume` und `GpuValue` steht eine Typvariable für einen Texel-Typ (N23). Allein steht sie „für jeden Typ, auch für eine Liste“ ([[TYPE-16]]), also auch für ein ganzes Raster; ein solcher Operator nimmt nicht nur Texel-Typen und wird nach [[RASTER-31]] nicht geliftet (N22). Beispiel bei 2 × 1: `(defop halbweg [(x t) (y t)] -> t :where [(Lerp t)] (lerp x y 0.5))` mit `(halbweg a a)` ist `[0.25 0.75]`, und `t` ist dabei `(Texture Float)` (N5).

**P4 Wo der Fehler steht.** Bei W1 und W4 am geschriebenen Typ, sonst am `generate`, `fill` oder `pool`. Nennt schon eine andere Regel dort den Fehler, bleibt es bei ihrem Code: `E-GPU-04` für Strings, Maps und Listen im GPU-Körper ([[GPU-41]]), `E-GPU-08` für `Id` im Element eines GPU-Pools ([[GPU-33]]). Das steht in N12.

## Folgerungen

- **Z1 Farben liegen in 16 Bit.** Das ist entschieden ([[RASTER-50]] bis [[RASTER-52]]), das Modell rechnet es bisher nur für Bilder aus `draw`. Nach dem Bau gilt es für jedes Bild: `(generate (rel 1.0) (fn [p] (rgb 0.1 0.2 0.3)))` hält `(0.0999755859375 0.199951171875 0.300048828125 1.0)`, und mal 3.0 gibt das Rot aus dem Beispiel von [[RASTER-51]], 0.2998046875. Im GPU-Körper selbst rechnet `Color` in 32 Bit; gerundet wird, was im Bild liegt.
- **Z2 Zahlen ohne Punkt.** `(+ (generate (rel 1.0) (fn [p] 1)) 0.5)` ist bei 2 × 1 `[1.5 1.5]`, und `(fill (rel 1.0) 0)` neben einem Bild aus `Float` füllt mit 0.0: Der Typ wird gemeinsam bestimmt ([[TYPE-01]], [[TYPE-02]]), wie in `(if c 1 0.5)` ([[TYPE-04]]). Allein ist es ein Raster aus `Int`.
- **Z3 Ein `prev` mit einem Bild braucht ein Bild als Startwert.** `(let [s (+ (prev s 0.0) a)] s)` ist `E-TYP-09`: Die Zelle ist ein `Float` ([[PREV-12]]). Mit `(prev s (fill (size-of a) 0.0))` geht es; im dritten Tick steht dort `[0.75 2.25]`.
- **Z4 Ein Bild ist kein Schlüssel und keine Sammlung.** `(for-each [x [1 2] :key a] x)` ist `E-TYP-02`: „Jeder andere Typ hinter `:key` ist `E-TYP-02`“ ([[EACH-22]]). `(for-each [x a] x)` und `(fold 0.0 a …)` sind `E-TYP-07`, wie über jedem Wert, der keine Sammlung ist ([[RASTER-01]], [[RASTER-02]]).
- **Z5 Ein Operator mit Vektoren wird geliftet.** Vektoren haben eine feste Größe aus Zahlen. `(defop schiebe [(v Vec2)] -> Vec2 (+ v (vec2 0.5 0.5)))` über das Bild aus `p.uv` gibt bei 2 × 1 `(0.75 1.0)` und `(1.25 1.0)`. Bisher liftet das Modell nur `Int`, `Float` und `Bool`.
- **Z6 `mean` ohne `:else` bleibt ein Fehler.** SZ-04 schreibt in Zeile 15 `(readback (mean (luma bild)) 0.0)` und `32-scopes` in Zeile 16 `(mean lum)`. Sobald Pull Request 349 `luma` bringt und K2 es über Bilder hebt, bleibt dort `E-SAMMLUNG-01` stehen ([[RASTER-56]]); mit `(mean (luma bild) :else 0.0)` rechnet SZ-04. Die beiden Zeilen gehören beim Nachziehen des Korpus geändert.
- **Z7 Eine Funktion bekommt das ganze Bild.** [[RASTER-31]] hebt nur Operatoren, und in [[GPU-27]] rechnet `(fn [t] (< (mean t :else 0.0) 0.1))` schon mit dem ganzen Raster `t`. So meint es SZ-09 in Zeile 48: `(fn [c i] (schritt c f k haende))` bekommt das Bild `c`. `(let [f (fn [x] (* x 2.0))] (f a))` ist bei 2 × 1 `[0.5 1.5]`; `(let [f (fn [x] (if (< x 0.5) 0.0 1.0))] (f a))` ist `E-LIFT-01` ([[GPU-30]]), und der Weg ist `select` oder ein `defop`.
- **Z8 Raster stehen in Records, Listen und Zellen.** „Ein Raster ist ein Wert“ (`kern.md` 6.2 Nr. 1), also darf es in ein Feld, eine Nutzlast, eine Liste, eine `Option` und eine Zelle. `17-rauch` hält seinen Rauch so: `(defrecord Fluid (vel (Volume Vec3)) (dens (Volume Float)))`. `(defrecord F (r (Texture Float)))` mit `(let [f (F :r a)] (+ f.r 1.0))` ist bei 2 × 1 `[1.25 1.75]`. Wo eine Regel einen Wert der CPU verlangt, an einer Größe, einer Bedingung oder einem Schlüssel, bleibt es bei ihrem Code.
- **Z9 Ein Raster aus Records rechnet, was der Record rechnet.** „Jede Rechnung … gilt Feld für Feld“ ([[RASTER-08]]) meint die Rechnungen, die der Record hat: „Eine Rechnung auf der GPU bedeutet dieselbe Rechnung auf der CPU, Texel für Texel“ ([[GPU-16]]). Hat `Stoffe` keine Instanz von `Lerp`, ist ein `xfade` zwischen zwei Rastern aus `Stoffe` `E-TYP-12`; mit einer eigenen Instanz mischt es jeden Texel, wie sie es sagt. `(+ c c)` über einem solchen Raster ist `E-TYP-09`, wie über zwei Records.

## Entschiedene Beispiele, die ein Ergebnis bekommen

Diese Beispiele entschiedener Regeln halten heute an den Kästen `raster-signatures` und `texel-types` oder über einem Raster an `library`. Unter den Empfehlungen geben sie:

| Ergebnis | Beispiele |
| --- | --- |
| `E-TYP-07` | [[RASTER-01]] `fold` und [[RASTER-02]] `for-each` über ein Raster |
| `E-TYP-09` | [[RASTER-04]] `(generate 3 …)`; [[RASTER-09]] ein Raster als Texel; [[RASTER-20]] `(vox 2.0 1 1)`; [[RASTER-24]] eine Zelle aus einem Volumen mit einer Textur als Startwert; [[RASTER-31]] `wende`, der Operator mit einem `String` und der mit `Int` über einem Raster aus `Float`; [[RASTER-49]] `sample` mit einem `Vec3` und mit `p.px`; [[GPU-33]] ein Pool auf der GPU aus `Id`, aus `Unit` und aus einem Record mit `Unit`; [[GPU-51]] `(readback 1.0 0.0)`; [[LIB-08]] `(- …)` über `Bool`; [[DRAW-05]] `over` über einem Raster aus `Float` |
| `E-TYP-11` | [[RASTER-10]] `p.tiefe` und `p.px.z`; [[RASTER-11]] `p.uv` im Volumen |
| `E-GPU-04` | [[GPU-68]] ein `generate` im Körper eines `for-each` über einen Pool auf der GPU |
| `E-GPU-14` | [[GPU-40]], [[RASTER-47]] und [[RASTER-49]]: `sample` über ein Raster aus `Int` |
| `E-LIFT-01` und dazu `E-TYP-09` | [[RASTER-34]]: ein Raster neben `0.0` in den Zweigen |
| ein Wert | [[RASTER-06]] bis [[RASTER-08]]: das Raster aus `Punkt`, und `t.hell` ist `[0.5 0.5]`; [[RASTER-09]] das Raster aus `p.uv`, `(0.25 0.5)` und `(0.75 0.5)`; [[RASTER-18]] `(rel 1)`, `4x2`; [[RASTER-31]] ein Raster aus `R`; [[RASTER-32]] 2.0 mit der Instanz für das Raster, `[1.0 1.0]` ohne sie; [[RASTER-35]] 1.0; [[RASTER-50]] bis [[RASTER-52]] die Farben aus Z1; [[GPU-11]] `[0.0 0.0]`; [[GPU-33]] nur noch `E-GPU-08`, ohne Halt am `Vec2`; [[FADE-18]] `[0.5 0.5]`, [[FADE-20]] `[1.0 1.0]`, [[LIB-29]] `[0.5 0.5]` |

Die Beispiele in den Kapiteltexten [[63-transitions]], [[64-collections]], [[66-gpu]], [[67-rasters]] und [[73-library]] folgen denselben Sätzen. Die Beispiele aus [[77-draw]] mit einem falschen `:size` oder `:into` ordnet der Bau nach Pull Request 337 neu. Beispiele mit `(output main (fill …))` halten danach noch an `output` an. Es bleiben am Kasten: `:format` ([[RASTER-50]]) und ein Keyword, das die Form nicht kennt (`:edge :frei` in [[RASTER-42]], `:filter :cubic` in [[RASTER-61]]).

## Zusagen

[[ZS-10]] (Noch einmal gleich) hält: Alle neuen Sätze hängen nur an ihren Argumenten. Die fünf Gesetze [[ZS-20]] bis [[ZS-24]] halten: Ein Typ ändert keinen Wert, und ein Fehler steht in beiden Fassungen eines Programms. [[AN-03]] (wie weit eine GPU bei `Float` abweichen darf) bleibt, wie es ist; das Modell rechnet die Bedeutung. [[ZS-30]] (Gehalten gleich) hält, weil `fill` und die gelifteten Namen rein sind.

An drei Stellen ändert sich ein Urteil, das das Modell schon gab, jedes Mal von einem Wert zu einem Fehler: ein Raster, wo ein Operator einen `Float` verspricht (W1), ein Raster als Schlüssel (Z4) und ein Raster, das im GPU-Körper entsteht (W5).

Ein neuer Fehlercode ist nicht nötig.

## Was der Bau braucht

1. Zuerst müssen Pull Request 337 (ändert [[67-rasters]] und bringt `(pixels x y)`) und Pull Request 349 (Kapitel 78-math) auf `main` sein, und das Bündel der Modellfehler (#351 bis #355), das dieselben Stellen anfasst.
2. Der Prüfer lernt die drei Typen und die Signaturen der Formen (N16 bis N21); der Kasten `raster-signatures` geht bis auf die zwei Reste oben, der Kasten `texel-types` ganz.
3. Der Prüfer hält heute jeden `defop`, der ein Raster bekommt, für geliftet und zählt darum in SZ-09 Zeile 48 das `generate` in `schritt` zu den GPU-Körpern. Mit den Typen sieht er, dass `schritt` ein Bild nimmt und nicht geliftet wird; ohne das wäre es nach N8 ein falscher Fehler.
4. Texel aus Vektoren, Farben, Enums und Records; Farben in 16 Bit gerundet, mit der Rechnung, die `draw` schon benutzt.
5. Lifting für alle Namen aus N4 an einer Stelle der Bibliothek, sodass die Namen aus 78-math es ohne eigene Änderung bekommen; Lifting eines `defop` über alle Texel-Typen; `lerp`, `mix` und `xfade` über Raster; `fill`.
6. Klasse C: Entschiedene Regeln bekommen neue Beispiele, und Programme, die anhielten, bekommen ein Urteil.

Von den 47 Dateien verlieren alle ihre Halte an diesen Stellen, bis auf `Body` in `22-pga` und die Raster zwischen Islands. Die meisten halten danach noch an Geräten und Ausgängen.

## Nicht in diesem Paket

| Was | Wo |
| --- | --- |
| Operatoren, die ein ganzes Bild nehmen: `resize`, `blur`, `mips`, `gradient`, `divergence`, `glow`, `tonemap`, `downsample`, `upsample`, `scan`, `texture` | Bibliothek, ein eigenes Paket nach diesem; jeder nimmt eine Nachbarschaft oder eine Größe und braucht eigene Sätze |
| Raster zwischen Islands und über Ports | Kasten `island-rasters` |
| `mean` und `sum` über Vektoren und Farben | Bibliothek; über Listen ist `mean` von `Vec2` heute `E-TYP-09`, und N18 hält Raster dabei gleich |
| Der Code für ein Keyword, das eine Form nicht kennt | eine eigene Frage: Sie betrifft auch `:domain`, `:overflow` und `:read` |
| Operatoren mit Zustand über einem Wert auf der GPU, etwa `smooth` | Bibliothek Teil 2, Paket 3; K3 A gibt ihnen die Instanz |
| Ein Name für den Typ einer Größe | kein Programm schreibt ihn |
| `:format` außer der Vorgabe | kein Programm schreibt es an einem Raster |

**Wartet auf die Messungen auf einer GPU nach Neujahr:** ob eine echte GPU Farben in 16 Bit rundet wie das Modell oder nur im Rahmen von [[AN-03]]; `Id` auf der GPU ([[NR-13]]); welche Bits `sin`, `exp` und `pow` geben ([[NR-77]]); das Lesen von Volumen ([[NR-78]], [[NR-81]]); Vergleiche nahe einer Schwelle ([[NR-100]]). Kein Punkt oben hängt an einer dieser Antworten: Jeder sagt, was ein Programm bedeutet, nicht, was eine GPU kann.

## Nachbarn

- Pull Request 337 bringt `(pixels x y)` und `sample` über Records Feld für Feld. Nichts davon ändert sich hier; `fill` nimmt jede Größe, auch `(pixels 640 360)`. Seine neue Frage NR-107 (zwei verschiedene Größen aus `pixels`) gilt auch für `fill`.
- Pull Request 349 rechnet `luma`, `smoothstep`, das Rauschen und die Funktionen über einzelne Werte; dass sie über Bilder rechnen, folgert es selbst (dort Z6), und das Modell lernt es hier. Wählst du in K2 B, muss jenes Z6 mit geändert werden. `paper-grain` nimmt ein ganzes Bild und bleibt dort.
- Pull Request 348 bringt `Quat` und `Pose`. Ob sie Texel-Typen sind, sagt jenes Paket, mit einem Satz wie N11.
- Das Paket „Befunde“ ordnet, was geschieht, wenn mehrere Fehler zusammentreffen; P4 gibt nur die Reihenfolge an derselben Stelle.

## Belege

- Gelesen: `kern.md` 2, 3, 6, 8 und 10.2; `korpus/befunde.md` E9 und E10; [[54-types]], [[59-interfaces]], [[63-transitions]], [[64-collections]], [[66-gpu]], [[67-rasters]], [[73-library]] und [[75-identity]] mit ihren Regeln; [[ADR-0058]], [[ADR-0070]], [[ADR-0079]], [[ADR-0080]] und [[ADR-0088]]; die Dokumente der Pull Requests 337, 348 und 349.
- Der Korpus: `python model/spec.py run` über alle 113 Dateien unter `docs/brainstorming/korpus` auf 7563afa. 47 halten hier an: 29 an `fill` (40 Stellen; im Text steht `fill` in 34 Dateien an 47 Stellen, fünf davon halten schon vorher an), 20 an einem Rastertyp (53), 9 an einem Pool aus Vektoren (16), 8 an `raster-signatures` (9). Ein Halt der Bibliothek kann einen anderen verdecken; die Zahlen sind untere Grenzen.
- Am heutigen Modell nachgeprüft, je an einem Nachbarprogramm mit derselben Rechnung: `rechts` als `texel` im Delegate; `hell` als `mean` im Delegate; die fünf Ticks der Blende und das Nachleuchten an einzelnen Farben statt an Bildern; `(length (vec2 3.0 4.0))`; `(/ 0.18 (max 0.5 0.001))`; `(mix (rgb 0 0 0) (rgb 1 1 1) 0.25)`. Heute zu locker rechnet es `(defop f [] -> Float (generate …))`, ein Raster hinter `:key` und die beiden ersten Programme aus W5. Alle Beispiele der Regeln mit einem `generate` habe ich darauf laufen lassen, ob eines ein Raster im GPU-Körper anlegt und rechnet: keines.
- Zahlen in 16 Bit mit Pythons `struct` gerundet (Format `e`).
- Nicht am Modell geprüft, weil es dafür nichts Verwandtes rechnet: alle Fehlercodes in den Spalten der Antworten; sie folgen aus den Sätzen.

## Wortlaut der neuen Sätze

Jeder Satz wird eine Regel, wenn deine Antwort die Empfehlung ist; die Nummern ihrer Präfixe vergibt der Bau.

| Nr. | Punkt | Satz |
| --- | --- | --- |
| N1 | K1 | In einem GPU-Körper sind `T` und `(GpuValue T)` derselbe Typ, auf oberster Ebene sind es zwei. |
| N2 | K1 | Der Körper eines `defop` oder `fn` hat an jedem Aufruf die Typen der Stelle, an der dieser Aufruf läuft. |
| N3 | K1 | Gibt der Körper eines `defop`, der nicht geliftet wird, auf oberster Ebene einen `(GpuValue T)`, wo sein Ergebnis `T` heißt, ist der Aufruf `E-TYP-09`, und die Meldung nennt den Weg. |
| N4 | K2 | Ein reiner Name der Bibliothek außer `lerp` und `mix` wird an einem Aufruf über Raster geliftet, wenn er dort nur Texel-Typen nimmt und gibt. |
| N5 | K3 | Wo ein Typ eine Instanz von `Lerp` braucht, am `xfade`, in `:where` oder an einem Operator der Bibliothek, genügt einem Raster die Instanz seines Texel-Typs, und gemischt wird Texel für Texel. |
| N6 | K3, W3 | Gibt es für ein Raster keine Instanz, wird die Methode über das Raster geliftet, wenn sie mit dessen Texel-Typ ein Texel-Operator ist. |
| N7 | K4 | `(fill größe wert)` ist das Raster dieser Größe, dessen Texel alle `wert` sind; ein Wert auf der GPU gilt dabei als sein Texel. |
| N8 | W5 | `generate`, `fill` und jede geliftete Rechnung über eine Textur oder ein Volumen legen ein Raster an und sind in einem GPU-Körper `E-GPU-04`. |
| N9 | W1 | `(Texture T)`, `(Volume T)` und `(GpuValue T)` sind die Typen der Raster mit zwei, drei und null Dimensionen und dem Texel-Typ `T`. |
| N10 | W1 | Zwei Typen von Rastern sind gleich, wenn ihre Dimension und ihr Texel-Typ gleich sind; die Größe gehört nicht zum Typ. |
| N11 | W1 | Texel-Typen sind `Int`, `Float`, `Bool`, `Vec2`, `Vec3`, `IVec2`, `IVec3`, `Color`, Enums ohne Payload und Records, deren Felder alle Texel-Typen sind. |
| N12 | W1, P4 | Ein Raster und ein Pool auf der GPU aus etwas anderem als Texel-Typen sind `E-TYP-09`, wo keine andere Regel dort einen Code nennt. |
| N13 | W4 | Ein Pool auf der CPU trägt jeden Typ fester Größe: die Texel-Typen, `Id`, `StrokeId`, `Unit`, `Duration`, `ShowTime` und jedes Enum und jeden Record, dessen Teile alle solche Typen sind; jeder andere Typ ist dort `E-TYP-09`. |
| N14 | W2 | Steht auf oberster Ebene ein `(GpuValue T)`, wo ein `T` erwartet wird, ist es `E-TYP-09`, außer der Operator wird geliftet oder eine andere Regel nennt den Code. |
| N15 | P1 | Eine Komponente eines Rasters aus Vektoren oder Farben ist das Raster dieser Komponente. |
| N16 | P2 | `generate` gibt ein Raster aus dem Typ, den sein Delegate gibt, mit der Dimension seiner Größe. |
| N17 | P2 | `texel` nimmt eine Lage aus ganzen Zahlen (`IVec2`, im Volumen `IVec3`), `sample` eine aus Kommazahlen (`Vec2`, im Volumen `Vec3`), und beide geben einen Texel als Wert auf der GPU. |
| N18 | P2 | Ein Aggregat über ein Raster hat den Typ, den es über eine Liste aus dessen Texeln hätte, als Wert auf der GPU. |
| N19 | P2 | `select` ist ein Texel-Operator: Es nimmt ein `Bool` und zwei Werte desselben Texel-Typs und gibt einen Wert dieses Typs. |
| N20 | P2 | `rel` nimmt einen `Float`, `vox` drei `Int` und `size-of` eine Textur oder ein Volumen, und jedes gibt eine Größe. |
| N21 | P2 | Aus einem `(GpuValue T)` und einem Startwert vom Typ `T` gibt `readback` ein `T`. |
| N22 | P3 | Ein Operator, bei dem ein Parameter nur eine Typvariable als Typ hat, wird nicht geliftet; bekommt er ein Raster, steht sie für das ganze Raster. |
| N23 | P3 | Hinter `Texture`, `Volume` und `GpuValue` steht eine Typvariable für einen Texel-Typ. |

## Was danach passiert

Vor der ersten Karte hält eine Durchsicht mit frischem Kontext jeden Punkt gegen den entschiedenen Text (ADR-0043). Dann wartet das Dokument, bis du die Karten willst: K1, K2, K3, K4, eine nach der anderen. Jede Antwort steht sofort im Text des Pull Requests. Gebaut wird danach und erst auf dein Wort; derselbe Pull Request bringt dann ADR-0111, die Regeln mit ihren Beispielen und den Code. Entschieden ist das Paket mit deinem Merge.
