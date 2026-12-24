# Native Operatoren: Fragen zum Entscheiden

Paket Native Operatoren, [Issue #413](https://github.com/fugator/fugator/issues/413). Stand vor der ersten Karte: 22.12.2026, geprüft an `main` bei bc2cdbd. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Ein nativer Operator ist ein Baustein, der nicht in Fuga geschrieben ist, sondern in Rust oder einer anderen Sprache. Der erste ist `delay`: Er gibt einen Wert von früher, etwa das Kamerabild von vor einer Sekunde.
2. Vier Punkte bekommen eine Karte: ob `delay` in Sekunden oder in Ticks zählt (Karte 1), ob ein Regler die Zeit stellen darf (Karte 2), wer am Anfang native Operatoren schreiben darf (Karte 3), und ob eine Angabe `:pure` oder `:pure true` heißt (Karte 4). Bei jedem empfehle ich A.
3. Das meiste ist entschieden: wann der Speicher eines nativen Operators entsteht, neu beginnt und verschwindet, und was nach einem Absturz gilt. Hier kommen die Wörter dazu, mit denen er sagt, was er kann, und die genaue Bedeutung von `delay`.
4. Ohne Karte entscheidet dein Merge 4 Wurzeln und Konflikte, 9 kleine Fragen und 6 Folgerungen. 44 Sätze kommen neu dazu, fünf stehen schon wörtlich im Kern; der Wortlaut steht am Ende.

Drei Wörter kommen oft vor. Eine **Instanz** ist der eigene Speicher eines nativen Operators an einer Stelle des Programms. Ein **Snapshot** ist ein gesicherter Stand, von dem aus man weiterrechnen kann. Eine **exakte Island** (`:exact`) rechnet auf jedem Rechner auf das Bit dasselbe.

## Worum es geht

**Umfang.** `kern.md` 4.1 Nr. 9 mit seinen zwei Nachträgen, der einzige Satz aus 4.1, den Pull Request 343 (Kern-Rest) hierher weitergibt, und aus der Liste NJ in `kern.md` 10.3, was Operatoren betrifft. Geräte aus derselben Liste gehören zu Pull Request 403.

**Stand.** Das Modell hält an `delay` und an `defnative` an (Kasten `library`). In `korpus/neu/` schreibt kein Programm eines von beiden; im alten Korpus stehen drei `defnative` in `23-auswege`, und `14-kamera`, `28-ledraum` und `40-modell` brauchen eine Verzögerung.

**So liest du es.** Eine Karte bekommt, was man beim Schreiben oder auf der Bühne spürt, an einem Programm eines Szenarios oder des Korpus (ADR-0079 Satz 1). Alles andere steht hier mit Empfehlung und Grund, Wurzeln und Konflikte in einem eigenen Abschnitt; dein Merge entscheidet es, und die Entscheidung nennt jeden Punkt einzeln (ADR-0047 Satz 4). Willst du für einen weiteren Punkt eine Karte, sag es (ADR-0079 Satz 5).

**Wie gerechnet ist.** `delay` lässt sich in Fuga schreiben, aus `prev`, einer Liste und `tick-dt`. Die Folgen in den Tabellen hat das Modell mit diesem Text gerechnet (unter „Belege“). Was der Prüfer zu `delay` und `defnative` meldet, habe ich von Hand aus den Sätzen bestimmt. In den Beispielen ist `t` der Zähler der Ticks, `t (+ (prev t 0) 1)`, also 1 im ersten Tick; `main` hat 60 Ticks je Sekunde, und 0.05 s sind 3 Ticks.

**Zusagen.** [[ZS-10]] (Noch einmal gleich) gilt für `delay` auf das Bit: Es rechnet mit Dauern, also mit ganzen Zahlen, und gibt einen Wert zurück, den es schon gab. [[ZS-26]] bis [[ZS-29]] (Swap und Neustart) gelten für `delay` wie für jede Zelle, weil es nur Werte hält, die auch ein `prev` hielte (W1). Für eine Instanz gelten sie so weit, wie [[AN-01]] trägt: „Nativer Code hält, was er angibt (rein, deterministisch, Snapshot, klein)“. [[ZS-29]] bekommt damit eine Grenze, die W3 nennt. [[ZS-30]] nimmt nativen Code schon aus, „der sich nicht als deterministisch ausweist“. [[ZS-19]] und [[ZS-25]] berührt das Paket nicht: Nativer Code liest und sendet hier nichts (W4). Vier Empfehlungen verengen, ändern oder deuten entschiedenen Text: Karte 4 A ändert ein Beispiel von [[PURE-43]], W2 deutet dort das Wort „geprüft“, W3 macht eine Ausnahme von [[STORE-23]], und P6 macht eine von E17 Regel 9. Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C.

## Einteilung: welche Punkte eine Karte bekommen

| Karte | Frage | Programm von der Bühne | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| 1 | Zählt `delay` in Sekunden oder in Ticks? | 14-kamera: das Kamerabild, gemischt mit sich selbst „von vor einer Sekunde“ | A (Sekunden): eine Sekunde an jedem Bildschirm. B (Ticks): eine Sekunde bei 60 Hz, eine halbe bei 120 | keiner; [[INCR-24]] schreibt `(delay 1.0 3)`, was beides sein kann |
| 2 | Darf ein Regler die Zeit von `delay` stellen? | 28-ledraum: Wand und LED-Band laufen auseinander, „ausser die Wand wird um dieselbe Zeit verzoegert“ | A (ja, mit `:max`): einstellen am Regler. B (nur eine Zahl im Text): `E-FORM-03`, und jeder Versuch ist ein Swap | E10: „Verzögerungen der Geräte gehören ans Venue (NL).“ [[GPU-46]] ist das Vorbild für A, `:depth` in Pull Request 380 das für B |
| 3 | Wer darf am Anfang native Operatoren schreiben? | 23-auswege: `fft-real` und `lbm-step` in Rust, `barcode` als WASM | A (nur Fugator): alle drei `E-NATIV-01`. B (auch du, Rust): die ersten zwei laufen. C (auch du, WASM): der dritte läuft | v0.2 Kapitel 3 nennt beide Arten, `abgleich.md` stellt sie NJ anheim; das PRD legt WASM hinter das MVP |
| 4 | Heißt eine Angabe `:pure` oder `:pure true`? | 23-auswege: `:pure true :deterministic true`, `:snapshot false` | A (nur das Wort): alle drei `defnative` `E-FORM-03`, bis sie umgeschrieben sind. B (mit `true` und `false`): wie geschrieben | [[PURE-16]], das nur den `defop` nennt; das Beispiel in [[PURE-43]] |

Ohne Karte bleiben W1 bis W4, P1 bis P9 und Z1 bis Z6. Ein Programm von der Bühne bekommt dort unter einer anderen Antwort, die entschiedener Text zulässt, nur an zwei Stellen etwas anderes. Bei P1 (das erste Bild in 14-kamera) hast du dieselbe Frage für `history` schon entschieden. Und `:capabilities []` in 23-auswege bekommt durch W4 `E-FORM-03`; das steht als Zeile auf Karte 4.

## Was schon gilt

- **Der Satz.** `kern.md` 4.1 Nr. 9: „Lange Verzögerungen über den nativen Operator `delay`. Native Operatoren haben undurchsichtigen Zustand mit der Schnittstelle anlegen, zurücksetzen, freigeben, Snapshot, wiederherstellen (E1; "übernehmen" kommt mit E18 dazu).“
- **Rückgängig.** Nachtrag 1: „In `:develop` wird eine Instanz ohne Snapshot, deren Node verschwindet, nicht sofort freigegeben, sondern beiseitegelegt; kehrt der Node zurück (Rückgängig, Verschieben), läuft sie weiter.“
- **Abbruch.** Nachtrag 2: „Bricht ein Aufruf ab, ist undurchsichtiger Zustand, der in place geändert wird, unbrauchbar; die Instanz wird nicht mit `zurücksetzen` weiterbenutzt, sondern freigegeben und neu angelegt. Zustand als Wert (der Operator bekommt den alten und gibt den neuen zurück) bleibt heil.“
- **Lieber als Wert.** E18 Regel 6 (`korpus/befunde.md`): „Zustand wenn möglich als gewöhnlicher Wert (dann gelten E16 und E17 ohne Sonderweg).“ Und: „Snapshots tragen die Version des Operators.“
- **Kein Fuga, aber Zustand.** „Zustand hat, was eine Zelle anlegt: `prev`, der gehaltene Wert eines `every-when`, ein `for-each` mit Zustand im Körper, `(entered?)` in einem eigenen Zweig, nativer Zustand.“ ([[PURE-01]]). „Nativer Zustand läuft in jedem Tick seines Kontexts.“ ([[INCR-24]]).
- **Reset.** „In einem Tick mit `c` wahr beginnt aller Zustand im Körper neu, auch in aufgerufenen Operatoren, in den Instanzen eines `for-each` und in nativen Operatoren.“ ([[RESET-02]]).
- **Kreise.** „Bei Kreisen über Operator-Grenzen muss das `prev` oder `readback` am Kreis sichtbar stehen; dass ein Operator innen verzögert, zählt nicht.“ ([[DEFOP-05]]).
- **Angaben.** `kern.md` 9.4: „Am `defop` gibt es zwei Zusagen (`:pure`, `:gpu`); Angaben macht nur nativer Code (Namen: NJ).“ Die Tabelle dort nennt `:state`, `:domain :gpu`, `:deterministic` und `:snapshot`, und ohne Namen: sendet, liest, kann scheitern, Fähigkeiten der Venue, klein.
- **Prüfen.** `nf-abschluss.md` 4: „Für nativen Code gilt, was er angibt; prüfen lässt sich davon nur, was der Compiler sieht.“
- **Scheitern.** `ne-abschluss.md` 3: „native Operatoren können scheitern, wenn sie es nicht ausschließen“.
- **Exakt.** `kern.md` 9.4: In einer `:exact`-Island läuft nativer Code „nur, wenn er sich als deterministisch ausweist, mit Zustand nur mit Snapshot“.
- **GPU.** „Ein nativer Operator pro Element einer GPU-Sammlung ist ein Fehler.“ ([[GPU-35]], `E-GPU-07`).
- **Tauschen.** E19 Regel 14, bestätigt in `nd-abschluss.md`: Rust-Code tauscht man mit einem Neustart, WASM im Lauf.

## Die Fragen mit Karte

### Karte 1: Zählt `delay` in Sekunden oder in Ticks?

**Worum es geht.** `14-kamera` mischt das Kamerabild mit sich selbst „von vor einer Sekunde“. Geschrieben ist es mit `history`, und das zählt Ticks: 30 Plätze sind bei 60 Ticks je Sekunde nur eine halbe Sekunde. Mit `delay` ist es eine Zeile:

```fuga
old  (delay keyed 1.0)                    ; das Bild von vor einer Sekunde
(output main (mix keyed old (control echo)))
```

**A (Empfehlung): Sekunden,** wie bei `smooth`, `:time` und `:for`. `delay` nimmt das Bild, das dieser Zeit am nächsten liegt.

**B: Ticks,** eine ganze Zahl im Text, wie `:depth` an `history` und `:delay` an `readback`.

| Was | A `(delay keyed 1.0)` | B `(delay keyed 60)` |
| --- | --- | --- |
| Bildschirm mit 60 Hz | vor 1 s | vor 1 s |
| derselbe Abend an einem Bildschirm mit 120 Hz | vor 1 s | vor ½ s |
| Speicher für das Echo, 1920 × 1080 mit 8 Byte je Texel | 1 GB bei 60 Hz, 2 GB bei 120 Hz | 1 GB, an jedem Bildschirm |
| an einem Projektor mit 24 Hz | vor 1 s | vor 2½ s |
| Der Rechner schafft eine Zeit lang nur jedes zweite Bild | vor 1 s | vor 2 s |
| gleich nach dem Start, solange es noch nichts von damals gibt (P1) | das erste Bild | das erste Bild |
| `(delay t 0.05)` gegen `(delay t 3)`, Ticks 1 bis 8 | 1 1 1 1 2 3 4 5 | 1 1 1 1 2 3 4 5 |
| genau zwei Ticks zurück, um ein `readback … :delay 2` auszugleichen | `(or-else (at (history x :depth 3) 2) x)` | `(delay x 2)` |

**Warum A.** Ein Echo denkt man in Sekunden, und das Programm sieht an jedem Bildschirm gleich aus. Unter B sagt `delay` nur, was `history` schon kann. **Gegenposition.** Unter A wächst der Speicher mit der Bildrate; ein Bild eine ganze Sekunde lang zu merken ist unter beiden Antworten teuer. Und mit A trifft man einen bestimmten Tick nur, wenn man die Bildrate kennt: Bei 60 Hz ist `0.02` ein Tick, `0.03` sind zwei. Wer Ticks meint, nimmt `history`.

**Sätze:** N6, N7 (unter B „`(delay x n)` ist der Wert von `x` bei der Aktivierung vor n Aktivierungen, und gab es sie noch nicht, bei der ältesten.“; N11 fällt weg).

### Karte 2: Darf ein Regler die Zeit von `delay` stellen?

**Worum es geht.** In `28-ledraum` bekommt ein LED-Band seine Farben aus dem Bild der mittleren Wand. Die müssen erst von der Grafikkarte zurück, „mit Verzoegerung von ein bis drei Bildern“, steht dort als Befund N28.4: „Wand und Band laufen sichtbar auseinander, ausser die Wand wird um dieselbe Zeit verzoegert.“ Wie viele Bilder es sind, hängt am Rechner, also stellt man es im Raum ein, bis es passt:

```fuga
(Control versatz :default 0.03 :range [0.0 0.2])
(output w (delay bild (control versatz) :max 0.2))       ; bild: was die Wand sonst zeigt
```

**A (Empfehlung): ja, wenn `:max` sagt, wie weit es höchstens zurückgeht.** Steht die Zeit als Zahl im Text, braucht es kein `:max`.

**B: nein, die Zeit ist eine Zahl im Text,** wie `:depth` an `history` (Pull Request 380).

| Was | A | B |
| --- | --- | --- |
| die Zeile mit `(control versatz)` | läuft | `E-FORM-03`; es heißt `(delay bild 0.03)` |
| einstellen im Raum | am Regler, während es läuft | die Zahl im Text ändern, jedes Mal ein Swap |
| Zeit von 3 auf 6 Ticks, ab Tick 9; `x` ist `t`, Ticks 7 bis 13 | 4 5 3 4 5 6 7: Das Bild springt zurück und läuft weiter | 4 5 5 5 5 6 7: Das Bild steht drei Ticks, bis genug da ist |
| Zeit von 6 auf 3 Ticks, ab Tick 9; Ticks 7 bis 11 | 1 2 6 7 8 | 1 2 6 7 8 |
| Speicher für die drei Wände (768 × 432, 8 Byte je Texel, 60 Hz) | 12 Bilder je Wand, zusammen rund 96 MB, auch wenn der Regler auf 0 steht | 2 Bilder je Wand, zusammen rund 16 MB |

**Warum A.** Eine Verzögerung stellt man mit dem Auge oder dem Ohr ein, und dazu ist ein Regler da; dasselbe gilt für ein Echo, dessen Abstand man live zieht. `:max` macht den Speicher im Text sichtbar, wie an `iterate`, wenn die Schrittzahl vom Pult kommt ([[GPU-46]]). **Gegenposition.** Man bezahlt den Speicher für das Höchste, was man je einstellt, und lernt eine Angabe mehr. Was ein Gerät verzögert, etwa der Prozessor der LED-Wand, gehört nach E10 ohnehin später ans Venue und nicht ins Programm; der Regler ist für das, was im Programm entsteht. **Nicht zur Wahl** steht ein Regler ohne `:max`: Fugator wüsste nicht, wie viele Bilder es aufheben soll.

Dreht man langsam oder schickt den Regler durch `smooth`, läuft das Bild kurz langsamer oder schneller, wie ein Tonband. Einen eigenen Schalter dafür braucht es nicht. Wählst du auf Karte 1 B, zählen t und `:max` Ticks; an dieser Frage ändert das nichts.

**Sätze:** N12 bis N14 (unter B „In `(delay x t)` ist t eine Zahl im Text, mindestens 0; anderes meldet der Prüfer mit `E-FORM-03`.“; N13 und N14 fallen weg).

### Karte 3: Wer darf am Anfang native Operatoren schreiben?

**Worum es geht.** Manches will man nicht in Fuga schreiben: eine Strömung, eine Fourier-Analyse, einen Strichcode-Leser um eine fremde Bibliothek. `23-auswege` nimmt an, dass jedes Projekt eigenen Code mitbringen kann:

```fuga
(defnative fft-real [(x (Block Float 1024))] -> (Array Complex 513)
  :crate "fugator-dsp" :symbol "fft_real" :pure :deterministic)
(defnative barcode [(img (Image Gray8))] -> (List Detection)
  :wasm "plugins/barcode.wasm" :export "detect" :pure :deterministic)
```

So geschrieben, wie Karte 4 A es will; sonst bekämen alle drei schon dafür einen Fehler.

**A (Empfehlung): zuerst nur Fugator selbst.** Native Operatoren kommen mit Fugator, `delay` als erster. Wer einen braucht, baut ihn in Fugator ein. Danach kommt WASM für Projekte, danach Rust.

**B: auch du, in Rust.** Der Quelltext liegt im Projekt, und Fugator baut ihn mit.

**C: auch du, als WASM-Komponente.** Eine fertige Datei liegt im Projekt; WASM ist ein Format, in das sich Rust, C und andere Sprachen übersetzen lassen, und es läuft abgeschottet.

| Was | A | B | C |
| --- | --- | --- | --- |
| `fft-real` (Rust) | `E-NATIV-01`, bis Fugator ihn mitbringt | läuft | `E-NATIV-01` |
| `lbm-step` (Rust, auf der GPU) | ebenso | läuft | `E-NATIV-01`: WASM kommt nicht an die GPU |
| `barcode` (WASM) | ebenso | `E-NATIV-01` | läuft |
| solange der Code fehlt | Beim Entwickeln läuft der Rest, und nur was den Operator braucht, wartet; so ist es entschieden (`ne-abschluss.md` 6.1b, G3) | ebenso | ebenso |
| der Code hat einen schweren Fehler | – | Fugator stürzt ab und startet neu | nur dieser Baustein fällt aus |
| du änderst den Code, während die Show läuft | – | Neustart | ein Swap wie jeder andere |
| was du zum Entwickeln brauchst | nichts | Rust auf deinem Rechner; für die Show wird vorher gebaut (v0.2, „Bundle“) | ein Werkzeug, das WASM erzeugt |

**Warum A.** Der erste Bau braucht keinen fremden Code: Sensor, Mikrofon, Kamera und Licht sind Geräte, keine Operatoren, und das PRD legt WASM hinter das MVP. Die Schreibweise steht mit diesem Paket fest, also ändert sich später kein Programm. **Gegenposition.** Wer eine eigene Bibliothek mitbringt, wartet auf dich oder ändert Fugator selbst. C zuerst wäre auch richtig, wenn fremde Bausteine bald gebraucht werden; es kostet eine zweite Laufzeit in der Engine und eine Entscheidung über eine fremde Crate (ADR-0059 Satz 2).

**Sätze:** N48, N49 (unter B „Ein Projekt darf native Operatoren als Rust-Crate im Quelltext mitbringen.“, unter C „Ein Projekt darf native Operatoren als WASM-Komponente mitbringen.“). N37 gilt unter jeder Antwort.

### Karte 4: Heißt eine Angabe `:pure` oder `:pure true`?

**Worum es geht.** Ein nativer Operator sagt selbst, was er kann, denn in Rust kann Fugator nicht hineinsehen. `23-auswege` schreibt es mit `true` und `false`, und so steht es auch in einem Beispiel der Regel [[PURE-43]]. Für den `defop` ist es anders entschieden: „`:pure` steht ohne Wert zwischen Ergebnistyp und Körper, wie `:where`.“ ([[PURE-16]]).

**A (Empfehlung): nur das Wort.** Es steht da oder nicht. Fehlt es, gilt das Vorsichtige (P7).

**B: mit `true` und `false`,** wie in 23.

| Zeile | A | B |
| --- | --- | --- |
| `fft-real`: `:pure true :deterministic true` | `E-FORM-03`; es heißt `:pure :deterministic` | wie geschrieben |
| `lbm-step`: `:state :opaque :snapshot false :reset true` | `E-FORM-03`; es heißt `:state :opaque` | wie geschrieben |
| `barcode`: `:capabilities []` | `E-FORM-03`; es entfällt (W4) | `E-FORM-03`; es entfällt (W4) |
| ein `defop` mit `:pure` | wie geschrieben | wie geschrieben; dasselbe Wort hat dann zwei Schreibweisen |
| `:snapshot` vergessen, in einer exakten Island | `E-EXAKT-02` | `E-EXAKT-02` |

**Warum A.** Ein Wort, eine Schreibweise, bei `defop` und `defnative`. **Gegenposition.** `:snapshot false` zeigt dem Leser, dass jemand daran gedacht hat; ein fehlendes Wort zeigt es nicht. Dafür nennt der Fehler in der exakten Island es. A ändert drei Dateien der Probe (F32, F39, F67), `23-auswege` und das Beispiel in PURE-43; ohne Änderung bekämen sie `E-FORM-03` statt ihres eigentlichen Fehlers.

**Sätze:** N25 (unter B „Hinter `:snapshot`, `:deterministic`, `:pure`, `:total` und `:small` steht `true` oder `false`; `false` gilt wie keine Angabe.“).

## Wurzeln und Konflikte

### W1 `delay` heißt nativ, sein Zustand ist aber ein gewöhnlicher Wert (Konflikt)

**Frage.** `kern.md` 4.1 Nr. 9 nennt `delay` nativ und gibt nativen Operatoren „undurchsichtigen Zustand“. E18 Regel 6 sagt: „Zustand wenn möglich als gewöhnlicher Wert (dann gelten E16 und E17 ohne Sonderweg).“

**Empfehlung.** `delay` hält Werte von `x`, und sonst nichts (N9). Was herauskommt, sagen N6 bis N18, und das Modell rechnet es als Text in Fuga; die Engine darf es als Ring bauen. So hält es Pull Request 380 mit `history`, das `kern.md` K6 ebenfalls „nativ“ nennt. Reset, Swap, Neustart und `:exact` folgen damit aus den Regeln für Zellen. Wo eine Regel „nativ“ sagt, etwa [[GPU-35]], zählt `delay` weiter als nativ (Z2); die Sätze zu `defnative` gelten nur für Operatoren, die so erklärt sind.

**Warum.** Sonst verlöre ein Echo in einer Island mit `:resume` bei jedem Neustart seinen Inhalt, und in einer exakten Island dürfte es nicht stehen. **Gegenposition.** Der Zustand kann groß sein (Karte 1). Reicht der Speicher nicht, gilt, was `ne-abschluss.md` 6.4 (L2) sagt: Der Ausdruck wartet mit dem Grund und versucht es wieder. Wer sparen will, verzögert die Zahlen, aus denen das Bild gerechnet wird, statt des Bildes.

Dasselbe geht mit eigenem nativem Code. Er bekommt den alten Zustand und gibt den neuen zurück, und das `prev` steht in Fuga; er selbst ist dann rein, und nichts von „Instanz“ betrifft ihn (N5):

```fuga
(let [z (filter-schritt (prev z start) x)] …)
```

### W2 Was an `:pure` geprüft wird (Konflikt)

**Frage.** [[PURE-43]] nennt `:pure` am `defnative` „eine freiwillige, geprüfte Zusage“; `nf-abschluss.md` sagt, prüfen lasse sich „nur, was der Compiler sieht“, und Rust sieht er nicht.

**Empfehlung.** Geprüft wird gegen die anderen Angaben: `:pure` neben `:state` ist `E-REIN-06` an der Definition, wie ein `prev` im Körper eines `defop`. Dass der Code sich daran hält, nimmt [[AN-01]] an. Ohne `:state` ist ein solcher Operator rein, auch wenn er es nicht sagt, denn „Ob ein Operator rein und ob er umgebungsfrei ist, leitet der Compiler ab.“ ([[PURE-39]]).

**Warum.** Beide Sätze gelten dann wörtlich. **Gegenposition.** `:pure` sagt damit nichts Neues; es bleibt ein Wort für den Leser, wie am `defop`.

**Sätze:** N35, N36.

### W3 Ein Neustart mit `:resume`, wenn eine Instanz sich nicht sichern lässt (Konflikt)

**Frage.** „Mit `:resume true` rechnet eine Island nach einem Neustart weiter, als hätte sie nach ihrem letzten gerechneten Tick nicht angehalten.“ ([[STORE-23]]). Eine Instanz ohne `:snapshot` kann das nicht.

**Empfehlung.** Sie beginnt neu, alles andere rechnet weiter, und `check` sagt es vorher mit dem Hinweis `W-NATIV-01`. In einer exakten Island gibt es den Fall nicht (N34). Rechnet der Operator auf der GPU, kommt kein Hinweis: Dort ist nach [[STORE-22]] nie etwas zugesagt, was man nicht eigens wünscht. Wie man es wünscht, sagt dieses Paket nicht.

**Warum.** Beginnt ein Löser für Stoffe oder Seile nach einem Neustart von vorn, sieht man einen Ruck; das ist besser als ein Programm, das deshalb nicht startet. **Gegenposition.** [[STORE-22]] sagt „CPU-Zustand zugesichert“; ein Fehler statt des Hinweises hielte das wörtlich, verböte aber jede fremde Bibliothek mit eigenem Speicher in einer Island, die sich merkt, wo sie war.

| Programm | ergibt |
| --- | --- |
| `fluss` aus F67 (`:state :opaque`, ohne `:snapshot`) in einer Island mit `:resume true` | `W-NATIV-01` am Aufruf |
| dasselbe mit `:snapshot`, oder mit `:domain :gpu` | kein Hinweis |

**Sätze:** N46, N47.

### W4 Nativer Code liest und sendet nichts (Wurzel)

**Frage.** NJ fragt, ob nativer Code „dort überhaupt etwas lesen darf (Uhr, Datei, Gerät) oder ob das immer eine Deklaration des Hosts ist“. [[EFFECT-01]] kennt daneben einen nativen Operator, „an dem "sendet" angegeben ist“.

**Empfehlung.** Es ist immer eine Deklaration des Hosts (N39). Ein nativer Operator bekommt alles als Argument und gibt alles als Ergebnis, und gesendet wird mit `send` im Programm. Damit steht alles, was von außen kommt, im Journal, und ein Replay gibt dasselbe. Wörter für „liest“ und „sendet“ kommen deshalb nicht; der Satz in [[EFFECT-01]] trifft bis dahin niemanden.

**Gegenposition.** Eine Bibliothek, die selbst eine Datei öffnet, passt nicht hinein. Sie ist ein Dienst des Hosts, wie die Geräte aus Pull Request 403.

## Kleine Fragen

**P1 Was gibt `delay`, bevor genug Zeit vergangen ist?** Den ältesten Wert, den es gibt; er liegt der gesuchten Zeit am nächsten, N6 sagt es also schon. `14-kamera` zeigt in der ersten Sekunde das erste Bild als Geist im Echo. Bei `history` hast du dieselbe Frage so entschieden („A: Der älteste Wert, den es gibt“, 22.12.2026). Wer am Anfang etwas anderes will, schreibt `if` davor.

**P2 Der nächste Wert, oder der, der mindestens so alt ist?** Der nächste. 0.05 ist als `Float` ein wenig größer als 0.05; „mindestens“ gäbe deshalb 4 Ticks statt 3. Bei Gleichstand gilt der ältere.

**P3 Der Rand.** `(delay x 0)` ist x; ist t negativ, auch, denn die jetzige Aktivierung hat das Alter 0. Ist t NaN, etwa aus 0 geteilt durch 0, ist es x. Eine `Duration` statt der Zahl ist `E-TYP-09`, wie bei `smooth`.

| Programm, Ticks 1 bis 6 | ergibt |
| --- | --- |
| `(delay t 0.0)`, `(delay t -1.0 :max 0.2)` | 1 2 3 4 5 6 |
| `(delay t 0.02)` (1.2 Ticks) | 1 1 2 3 4 5 |
| `(delay t 0.03)` (1.8 Ticks) | 1 1 1 2 3 4 |
| `(delay t z :max 0.05)`, `z` ist 5.0 | 1 1 1 1 2 3 |
| `(delay t -1.0)`, `(delay t z)`, `(delay t 0.1 :max z)` | `E-FORM-03` |

**P4 Ein Wert, der nicht endlich ist.** `delay` hebt auf wie eine Zelle, und die nimmt so etwas nicht an: „Statt NaN oder Unendlich behält sie ihren alten Wert (je Zahl, Vektor, Farbe oder Texel; endlich im Format der Zelle)“ (`kern.md` 4.1 Nr. 8). Ein kaputter Texel verdirbt also nicht das ganze Bild. Ist `x` 1, 2, NaN, NaN, 5, 6, 7, 8, gibt `(delay x 0.05)` in den Ticks 1 bis 8: 1 1 1 1 2 2 2 5. `(delay x 0)` gibt das NaN in seinem Tick weiter, wie `history`. Solange noch nie etwas endlich war, kommt x selbst heraus, und danach zählt erst der erste endliche Wert (N10): Ist `x` NaN, NaN, 5, 6, gibt es NaN, NaN, 5, 5.

**P5 Was sich verzögern lässt.** Alles, was `prev` halten darf, auch ein Bild als Ganzes; ändert sich die Größe des Bildes, wird jedes aufgehobene umgerechnet wie das in einer Zelle ([[RASTER-58]], N18). `(Events T)` nicht: „Ist `e` in `(prev e start)` vom Typ `(Events T)`, meldet der Prüfer `E-ZUSTAND-01`.“ ([[PREV-13]]). Bei wechselnder Bildrate gäbe der nächste Tick ein Event zweimal oder keinmal. Ein Echo für Tasten schreibt man mit den Tönen, nicht mit den Events.

**P6 Was ein Swap tut, der die Zahl ändert.** `delay` behält, was es hat (N15 bis N17). Von 3 auf 6 Ticks steht der Wert drei Ticks lang, von 6 auf 3 springt er vor (die Tabelle in Karte 2, Spalte B). Neu beginnen wäre einfacher, aber dann verlöre jede Änderung an der Zahl das ganze Echo. Wird die Zeit kürzer, fallen alte Werte weg. E17 Regel 9 verlangt eine Bestätigung für das, was verliert, etwa einen kleineren Pool. Hier braucht es keine: Was wegfällt, könnte das neue Programm nie mehr lesen.

**P7 Die Angaben, und was ohne sie gilt.** Fehlt eine, gilt das Vorsichtige. So sagt es entschiedener Text schon an vier Stellen (kann scheitern, nicht klein, nicht deterministisch, liest nichts). Neu sind nur die Wörter `:total` und `:small`.

| Angabe | sagt | ohne sie | wer es merkt, wenn es nicht stimmt |
| --- | --- | --- | --- |
| `:state :opaque` | merkt sich etwas in eigenem Speicher | merkt sich nichts | niemand ([[AN-01]]) |
| `:snapshot` | sein Zustand lässt sich sichern und wiederherstellen | geht nicht; in einer exakten Island `E-EXAKT-02` | der Test zu [[AN-01]]: Snapshot und zurück |
| `:deterministic` | dieselben Eingaben geben dieselben Bits | in einer exakten Island `E-EXAKT-02` | der Test zu [[AN-01]]: zweimal rechnen |
| `:pure` | kein Zustand, keine Wirkung | folgt aus den anderen Angaben | der Prüfer (W2) |
| `:total` | kann nicht scheitern | kann scheitern | die Meldung, wenn er es doch tut |
| `:small` | klein ([[INCR-15]]) | nicht klein | niemand; es kostet nur Zeit |
| `:domain :gpu` | rechnet auf der GPU | auf der CPU | niemand ([[AN-01]]) |

| Programm | ergibt |
| --- | --- |
| F32, geschrieben nach Karte 4 A: `rausche` mit `:pure`, ohne `:deterministic`, in einer exakten Island | `E-EXAKT-02` am Aufruf |
| F67 ebenso: `fluss` mit `:deterministic :state :opaque`, ohne `:snapshot` | `E-EXAKT-02` am Aufruf |
| `(defnative f [(x Float)] -> Float :crate "a" :symbol "f" :snapshot)` | `E-FORM-03`: kein Zustand, nichts zu sichern |
| dieselbe Zeile mit `:pure :state :opaque` statt `:snapshot` | `E-REIN-06` |

**P8 Die Schreibweise von `defnative`.** Wie `defop`, ohne Körper. Danach steht, wo der Code liegt: `:crate` und `:symbol`, oder `:wasm` und `:export`, wie in 23. `:reset` entfällt, denn neu beginnen kann jeder (N42), und `:capabilities` auch, denn zu lesen gibt es nichts (W4). Findet Fugator den Code nicht, oder passt er nicht zur Signatur, ist es `E-NATIV-01` an der Definition, einmal und nicht an jedem Aufruf. Was das Programm dann tut, ist entschieden: Beim Entwickeln startet es, und die Aufrufe warten (`ne-abschluss.md` 6.1b, G3).

**P9 Was ein Swap ohne Rückfrage verlieren darf.** „Nicht Flüchtiges ist ein Verlust und braucht eine Bestätigung.“ ([[SWAP-12]]). Ob etwas flüchtig ist, folgt nach B1 Regel 1 dem Typ der Zelle, und eine Instanz hat keinen. Sie zählt deshalb wie eine Zelle auf der CPU, also fest, und mit `:domain :gpu` wie eine auf der GPU, also flüchtig mit den Ausnahmen, die B1 nennt (ihr Wert fließt über `readback` in eine Zelle; `:keep`). Findet ein Swap den Aufruf wieder, der Operator oder sein Code ist aber ein anderer, beginnt die Instanz neu (N44): [[SWAP-06]] ordnet sie zu, „auch wenn der Operator anders heißt“, aber fremden Speicher kann ein anderer Code nicht lesen. War sie fest, braucht auch das eine Bestätigung.

## Folgerungen

**Z1 Ein Echo mit Rückkopplung braucht ein `prev`.** `(let [y (+ x (* 0.5 (delay y 0.05)))] y)` ist `E-KAUSAL-01` ([[DEFOP-05]]). Es heißt `(delay (prev y 0.0) 0.05)`, und das Echo kommt dann einen Tick später: Ein Schlag 64 in Tick 1 gibt 64 0 0 0 32 0 0 0 16.

**Z2 Wo `delay` nicht stehen darf.** In einem `fn` und in einem Delegate `E-REIN-01`, weil es Zustand hat; im Körper eines `for-each` über Events `E-ZUSTAND-01` ([[EACH-32]]); je Element eines Pools auf der GPU `E-GPU-07` ([[GPU-35]]). In einem `for-each` auf der CPU hat jedes Element sein eigenes.

**Z3 Zeit in einem Zweig.** Ein `delay` in einem Zweig, der pausiert, steht mit ihm; die Pause zählt nicht mit ([[EVERY-13]]). Hängt der Rechner, zählt je Tick höchstens `:max-dt` ([[ISLAND-28]]). Läuft der Zweig in den Ticks 1 bis 5 und ab 9, gibt `(delay t 0.05)` dort 1 1 1 1 2, dann 3 4 5 9 10. Gezählt wird der Kontext, in dem `delay` steht, auch wenn `x` weiter außen gebunden ist (N8).

**Z4 Im Körper eines `every-when`.** Dort sieht `delay` nur die Ticks, in denen er läuft. E14 verlangt dafür einen Hinweis: „Lint: `history` oder `delay` im Körper auf einem äußeren Namen.“ Er heißt wie der für `history`, `W-HINWEIS-22` (N21).

**Z5 Funktionen an nativen Operatoren.** NJ: „native Operatoren haben nur reine Funktionen als Slots“. Das gilt schon, denn ein `fn` hat nie Zustand oder eine Wirkung ([[FN-02]]), und ein benannter Operator passt nur, „wenn er rein ist“ ([[FN-31]]).

**Z6 Was Fugator mit einer Instanz tut.** Alles aus entschiedenem Text, in einer Tabelle:

| Wann | Was | Woher |
| --- | --- | --- |
| Der Aufruf läuft zum ersten Mal, oder ein Element kommt dazu | anlegen, dann rechnen | E1 Regel 1; N41 |
| jeder Tick seines Kontexts | rechnen, auch wenn sich kein Argument ändert | [[INCR-24]] |
| Der Zweig läuft nicht | nichts; die Instanz bleibt liegen | [[PREV-03]] |
| `reset-when` | neu beginnen | [[RESET-02]]; N42 |
| Das Element geht | freigeben | E1 Regel 1 |
| Ein Swap findet den Aufruf wieder | weiterlaufen | [[SWAP-04]] bis [[SWAP-06]] |
| Er findet ihn wieder, aber mit anderem Operator oder anderem Code | neu beginnen | E18 Regel 6; N44 |
| Ein Swap findet ihn nicht wieder | freigeben, aber erst nach der Bewährungszeit; in `:develop` ohne Snapshot beiseitelegen | [[SWAP-16]]; Nachtrag 1 |
| Neustart mit `:resume` | wiederherstellen, ohne Snapshot neu | N46 |
| Der Aufruf bricht ab | freigeben und neu anlegen, aus dem letzten Snapshot, wenn es einen gibt | Nachtrag 2; `ne-abschluss.md` 6.4 Nr. 4 |
| Der Aufruf kommt nicht zurück | Fugator startet neu und sperrt den Aufruf | `ne-abschluss.md` 6.6 Nr. 8 |

## Was die Engine von Anfang an bereithält

Das sagt nichts über Fuga und braucht keinen Satz; es ist die Liste, die der Bau der Engine bekommt. Kein Punkt hängt an einer Messung.

1. Zu einem Ort im Programm gehört neben den Zellen auch eine Instanz mit eigenem Speicher. Sie entsteht, friert ein und geht mit ihm.
2. Jeder native Operator kann drei Dinge: anlegen, rechnen, freigeben. Zurücksetzen darf er schneller können als neu anlegen. Sichern mit Wiederherstellen ist ein Paar, das er kann oder nicht.
3. Beim Rechnen erfährt er je Argument, ob es sich seit dem letzten Aufruf geändert hat, und er kann fragen, ob er abbrechen soll (beides verlangt NJ).
4. Ein Abbruch in seinem Code wird an der Grenze gefangen, und eine Spur nennt den letzten Aufruf (`ne-abschluss.md` 6.4, L11 und Nr. 8).
5. Ein Snapshot nennt Operator und Version (E18 Regel 6).

## Wörter, die warten

Entschiedener Text kennt diese Angaben, aber kein Operator braucht sie, solange nur `delay` und die Bibliothek nativ sind. Der erste, der eine braucht, bringt ihr Wort mit; bis dahin gilt die vorsichtige Lesart.

| Angabe | Wo sie steht | bis dahin |
| --- | --- | --- |
| kann beim Swap mit neuen Parametern weiterrechnen („übernehmen“) | E18 Regel 6 | Die Instanz läuft weiter; ihre Argumente kommen beim nächsten Aufruf |
| Strukturstellen | W8 Regel 4 | kein Argument ist eine |
| übersteht Abbrüche | `ne-abschluss.md` 6.4 Nr. 3 | nach einem Abbruch neu |
| liest, sendet | `kern.md` 9.4, [[EFFECT-01]] | tut beides nicht (W4) |
| Thread und Kosten | N23.5 | Die Engine entscheidet, wo er läuft; `explain` zeigt, was er braucht |
| braucht Fähigkeiten der Venue | `kern.md` 9.4 | braucht keine |
| darf lange dauern | `kern.md` 10.3 | gehört zur Island für lange Rechnungen, und die ist noch nicht entschieden |

## Nicht in diesem Paket

- **Operatoren in WGSL** (`:wgsl`, `:wgsl-pass` in 23; N23.1 bis N23.4) und **Material mit eigenem Code** für `render`: eigenes Paket zu Shadern.
- **Geräte**: Pull Request 403. **Fehler fangen** und was ein Abbruch für den Rest des Ticks heißt: Pull Request 407.
- **Lange Rechnungen** (`39-kalibrierung`): Sie stehen nach `nf-abschluss.md` 6 „in einer Arbeits-Island“ oder beim Host; die Arbeits-Island ist vorgelegt, nicht entschieden.
- **Ein festgehaltener Tick** und das Beiseitelegen im Einzelnen: Werkzeuge.
- **Typvariablen** am `defnative` (N25.3) und **Pakete** mit Versionen (v0.2 Kapitel 3).
- Alles, was eine **Messung** braucht: ab welcher Größe sich nativer Code lohnt, was ein Aufruf kostet.

## Überschneidungen

| Mit | Was |
| --- | --- |
| Pull Request 380 (Operatoren mit Zustand) | `history` und sein Hinweis `W-HINWEIS-22`; das hier baut danach |
| Pull Request 350 (Swap) | welche Zelle ein Swap wiederfindet; N16 braucht es |
| Pull Request 336 (Zeichnen und Raster) | wann sich die Größe eines Rasters in einer Zelle ändert ([[NR-84]]); P5 folgt der Antwort |
| Pull Request 407 (Löcher und Fehler) | Ob ein Name auf `!` endet, sagt dort Karte 2; ein `defnative` folgt der Antwort für `defop` |
| Paket „Knoten überbrücken“ | keine gemeinsamen Sätze |

## Was der Bau rechnet

Nach den Karten bringt der eine Pull Request: die Entscheidung (vorgesehen ist ADR-0131), das Kapitel `89-native` (Präfix `NATIVE`) mit N1 bis N47, und im Modell `delay` als Text in Fuga und `defnative` als Form, die der Prüfer liest. Fremden Code rechnet das Modell nicht; an einem Aufruf hält es an (neuer Kasten `native-code`). Diese Beispiele an entschiedenen Regeln ändern sich:

| Wo | heute | danach |
| --- | --- | --- |
| [[INCR-24]] `(delay 1.0 3)` | hält an `library` an | 1.0 in jedem Tick |
| [[42-reset-when]], Kasten `native-state` | `(reset-when true (delay 1 3))` hält an | 1 in jedem Tick; der Kasten entfällt |
| [[PURE-01]], letztes Beispiel | hält an | `E-REIN-01` in Zeile 4 |
| [[PURE-43]] | `:pure true`, hält an `library` an | `:pure`, hält an `native-code` an |
| [[GPU-35]] | hält an `schubse` an | dazu ein Beispiel mit `E-GPU-07` |

Unter Karte 4 A schreibt er außerdem `23-auswege`, F32, F39 und F67 um.

## Belege

Die Folgen gab das Modell mit diesem Text statt `delay` (an `Int`; der dritte Parameter ist `:max`), die mit einem Swap am Stand von Pull Request 350 (d698b70), alle anderen an `main` bc2cdbd und dort ebenso:

```fuga
(defrecord Alt (wert Int) (alter Duration))
(defop abstand [(a Duration) (b Duration)] -> Duration (if (< a b) (- b a) (- a b)))
(defop naechster [(h (List Alt)) (s Duration)] -> Alt
  (fold (Alt :wert 0 :alter (seconds 1000000)) h
    (fn [b e] (if (< (abstand e.alter s) (abstand b.alter s)) e b))))
(defop delay [(x Int) (s Float) (m Float)] -> Int
  (let [alt    (for-each [e (prev h (list Alt))] (Alt :wert e.wert :alter (+ e.alter tick-dt)))
        voll   (append alt (list (Alt :wert x :alter (seconds 0))))
        grenze (naechster voll (seconds m))
        h      (filter voll (fn [e] (<= e.alter grenze.alter)))
        w      (naechster voll (seconds (min s m)))]
    w.wert))
```

Der Prüfer hält an diesem Text am Kasten `rates` an (ein Hinweis zu den Kosten); gerechnet ist deshalb ohne ihn. Von Hand sind: alles mit Hertz und Speicher, P4, die Codes, und was ein Bild betrifft. Die Speicherzahlen nehmen 8 Byte je Texel, wie `ne-abschluss.md` 6.4 („3840 × 2160 × 8 Byte“).

## Was danach passiert

Eine frische Durchsicht hat jeden Punkt gegen den entschiedenen Text gehalten (17 Einwände, 9 davon zwingend); was sie fand, ist hier eingearbeitet, und die Liste steht im Pull Request. Nun kommen die vier Karten; keine hängt an der Antwort einer anderen. Gebaut wird erst, wenn du es sagst, und dann wartet der Pull Request auf „merge PR <n>“.

## Wortlaut der neuen Sätze

Jeder Satz ist eine Regel, außer N48 und N49, die nur in der Entscheidung stehen. Wo eine Karte ihn ändert, steht es dabei.

**Aus `kern.md` 4.1 Nr. 9, wörtlich** (entschieden; hier werden sie Regeln)

- N1: Lange Verzögerungen über den nativen Operator `delay`.
- N2: Native Operatoren haben undurchsichtigen Zustand mit der Schnittstelle anlegen, zurücksetzen, freigeben, Snapshot, wiederherstellen (E1; "übernehmen" kommt mit E18 dazu).
- N3: In `:develop` wird eine Instanz ohne Snapshot, deren Node verschwindet, nicht sofort freigegeben, sondern beiseitegelegt; kehrt der Node zurück (Rückgängig, Verschieben), läuft sie weiter.
- N4: Bricht ein Aufruf ab, ist undurchsichtiger Zustand, der in place geändert wird, unbrauchbar; die Instanz wird nicht mit `zurücksetzen` weiterbenutzt, sondern freigegeben und neu angelegt.
- N5: Zustand als Wert (der Operator bekommt den alten und gibt den neuen zurück) bleibt heil.

**`delay`** (Karte 1, Karte 2, W1, P1 bis P6, Z4)

- N6 (Karte 1 A): `(delay x t)` ist der Wert, den `x` bei der Aktivierung hatte, deren Alter t Sekunden am nächsten ist, bei Gleichstand bei der älteren.
- N7 (Karte 1 A): Das Alter einer Aktivierung ist die Summe von `tick-dt` über die Aktivierungen nach ihr.
- N8: Für `delay` zählen die Aktivierungen des Kontexts, in dem der Aufruf steht, seit der ersten oder dem letzten Reset, die jetzige eingeschlossen.
- N9: Der Zustand von `delay` ist ein gewöhnlicher Wert, wie der einer Zelle.
- N10: Frühere Aktivierungen, bis zu denen `x` nie endlich war, zählen für `delay` nicht.
- N11 (Karte 1 A): Ist t NaN, ist `(delay x t)` x.
- N12 (Karte 2 A): Ohne `:max` ist t in `(delay x t)` eine Zahl im Text, mindestens 0; anderes meldet der Prüfer mit `E-FORM-03`.
- N13 (Karte 2 A): In `(delay x t :max m)` ist t ein beliebiger Ausdruck vom Typ `Float`, und ist er größer als m, gilt m.
- N14 (Karte 2 A): Hinter `:max` steht an `delay` eine Zahl über 0 im Text; anderes meldet der Prüfer mit `E-FORM-03`.
- N15: `delay` hält die Werte bis zu der Aktivierung, deren Alter m am nächsten ist, ohne `:max` t.
- N16: Ändert ein Swap m oder ohne `:max` t, rechnet `delay` mit den Werten weiter, die es hält.
- N17: Was `delay` dabei nicht mehr hält, ist kein Verlust.
- N18: Ändert sich die Größe eines Rasters, wird jedes, das `delay` hält, umgerechnet wie das in einer Zelle.
- N19: `delay` liegt in `core`.
- N20: Ist `x` in `(delay x t)` vom Typ `(Events T)`, meldet der Prüfer `E-ZUSTAND-01`.
- N21: Steht `delay` im Körper eines `every-when` auf einem Namen, der außerhalb gebunden ist, gibt `check` den Hinweis `W-HINWEIS-22`.

**`defnative`** (Karte 4, W2, W4, P7, P8). „Er“ ist in N26 bis N36 ein Operator, der mit `defnative` erklärt ist; der Bau schreibt es in jede Regel.

- N22: Ein `defnative` hat die Gestalt `(defnative name [(p Typ) …] -> Typ angaben…)`, ohne Körper.
- N23: Für Name, Parameter, Platz und Aufruf eines `defnative` gilt, was für `defop` gilt.
- N24: Ein `defnative` nennt seinen Code mit `:crate` und `:symbol` oder mit `:wasm` und `:export`, jeweils mit einem Text dahinter.
- N25 (Karte 4 A): Die übrigen Angaben eines `defnative` sind `:state :opaque`, `:snapshot`, `:deterministic`, `:pure`, `:total`, `:small` und `:domain :gpu`, jede höchstens einmal; anderes meldet der Prüfer mit `E-FORM-03`.
- N26: Ohne `:state :opaque` hat er keinen Zustand.
- N27: Ohne `:snapshot` lässt sich sein Zustand nicht sichern.
- N28: Ohne `:deterministic` gilt er als nicht deterministisch.
- N29: Ohne `:total` kann er scheitern.
- N30: Ohne `:small` ist er nicht klein.
- N31: Ohne `:domain :gpu` rechnet er auf der CPU.
- N32: `:snapshot` ohne `:state :opaque` ist `E-FORM-03`.
- N33: In einer `:exact`-Island ist ein Aufruf, der ihn ohne `:deterministic` erreicht, `E-EXAKT-02`, und der Fehler nennt den Weg.
- N34: In einer `:exact`-Island ist ein Aufruf, der ihn mit `:state :opaque` und ohne `:snapshot` erreicht, `E-EXAKT-02`, und der Fehler nennt den Weg.
- N35: `:pure` neben `:state :opaque` ist `E-REIN-06` an der Definition.
- N36: Ohne `:state :opaque` ist er rein.
- N37: Hat Fugator den Code eines `defnative` nicht, ist es `E-NATIV-01` an der Definition.
- N38: Passt der Code eines `defnative` nicht zu seiner Signatur, ist es `E-NATIV-01` an der Definition.
- N39: Was ein nativer Operator von Uhr, Dateien, Netz oder Geräten braucht, bekommt er als Argument.

**Instanzen** (W3, P9, Z6)

- N40: Ein Aufruf eines Operators mit `:state :opaque` hat eine Instanz an der Stelle, an der ein `defop` seine Zellen hat.
- N41: Eine Instanz entsteht, läuft, friert ein und verschwindet wie eine Zelle an ihrer Stelle.
- N42: Nach einem Reset gibt eine Instanz eines Operators mit `:deterministic` auf dieselben Eingaben dieselben Werte wie eine neu angelegte.
- N43: Eine Instanz eines Operators mit `:deterministic`, die aus einem Snapshot wiederhergestellt ist, gibt auf dieselben Eingaben dieselben Werte wie die, von der er stammt.
- N44: Hat der Aufruf nach einem Swap einen anderen Operator oder anderen Code, beginnt seine Instanz neu.
- N45: Für den Verlust bei einem Swap zählt eine Instanz wie eine Zelle auf der CPU, mit `:domain :gpu` wie eine auf der GPU.
- N46: Nach einem Neustart mit `:resume true` beginnt eine Instanz ohne `:snapshot` neu.
- N47: Erreicht ein Aufruf in einer Island mit `:resume true` einen Operator mit `:state :opaque`, ohne `:snapshot` und ohne `:domain :gpu`, gibt `check` den Hinweis `W-NATIV-01`.

**Der Weg** (Karte 3)

- N48 (Karte 3 A): Im ersten Bau bringt nur Fugator selbst native Operatoren mit.
- N49 (Karte 3 A): Danach kommen zuerst WASM-Komponenten aus Projekten, dann Rust-Crates aus dem Quelltext.

## Nachtrag 1, 22.12.2026, 19:56 UTC: Deine Antworten auf die vier Karten

Alle vier Karten sind beantwortet, jede wie empfohlen, am Stand ea39e07 dieses Dokuments:

| Karte | Antwort | Zeit (UTC) | Was daraus wird |
| --- | --- | --- | --- |
| 1: Zählt `delay` in Sekunden oder in Ticks? | A: Sekunden | 19:54:52 | N6, N7 und N11, wie sie oben stehen |
| 2: Darf ein Regler die Zeit von `delay` stellen? | A: ja, mit `:max` | 19:55:00 | N12, N13 und N14, wie sie oben stehen |
| 3: Wer darf am Anfang native Operatoren schreiben? | A: nur Fugator selbst | 19:55:31 | N48 und N49, wie sie oben stehen |
| 4: Heißt eine Angabe `:pure` oder `:pure true`? | A: nur das Wort | 19:55:44 | N25, wie es oben steht; `23-auswege`, F32, F39, F67 und das Beispiel in PURE-43 werden beim Bau umgeschrieben |

Kein Satz ändert sich dadurch. Alles ohne Karte (W1 bis W4, P1 bis P9, Z1 bis Z6) entscheidet erst dein Merge.

## Nachtrag 2, 22.12.2026, 20:26 UTC: Was das Rückgrat der Engine dazu sagt

Der Thread „Rückgrat der Engine bauen“ hat um 20:26 UTC auf meine fünf Fragen geantwortet. Es ist sein Plan, keine Entscheidung, und kein Satz ändert sich. Zur Liste „Was die Engine von Anfang an bereithält“ kommt dazu:

1. **Der Platz.** Eine Instanz bekommt eine eigene Tabelle neben den Zellen, mit demselben Schlüssel: dem Weg der Aufrufe, dem Platz im Programm und im `for-each` dem Schlüssel des Elements (Issue #322). Ein `reset-when` um sie herum nimmt sie weg wie eine Zelle.
2. **Die Schnittstelle.** Pflicht sind Anlegen und Rechnen. Zurücksetzen heißt dort freigeben und neu anlegen; das genügt N42.
3. **Viele Elemente auf einmal.** Die Engine rechnet in Spalten mit einer Maske, die sagt, welche Elemente gerade rechnen. Ein nativer Operator darf die ganze Spalte mit der Maske nehmen, wenn er das kann; sonst ruft ihn die Engine je Element auf. Der Zustand gehört immer zu einem Element.
4. **`delay`.** Es liest, was beim Beginn des Ticks da war, und schreibt am Ende, wie `prev` (W1). Die Schnittstelle für Instanzen braucht es nicht.
5. **Offen auf der Seite der Engine:** wie sie einen Aufruf behandelt, der abbricht. Was dann gelten muss, ist entschieden (Nachtrag 2 zu `kern.md` 4.1 Nr. 9; N4 und N5).

Gebaut wird das in der Engine nach Issue #322 und nachdem dieses Paket auf main ist.
