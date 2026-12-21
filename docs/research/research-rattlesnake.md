# rattlesnake: Prüfung für die Engine

Stand: 21.12.2026. Geprüft per Klon von [BastianMIllan/rattlesnake](https://github.com/BastianMIllan/rattlesnake), Commit `e1e64da` vom 18.12.2026, gegen Fugator `main` bei `8445a0d`. Bis `e1e64da` besteht die Historie aus zwei Commits. Danach kamen auf dem Zweig `research/j3` bis zum 21.12.2026 acht weitere dazu, darunter ein Lauf ab beliebigem Zustand und ein bewiesener JIT nach x86-64 (J1 bis J3); diese Notiz sieht sie nicht an.

Nichts in dieser Notiz ist entschieden. Teil 2 ist eine Vorlage für die Arbeit an der Geschwindigkeit der Engine, Teil 3 hält zwei Ideen für später fest, Teil 4 nennt, was Fugator von rattlesnake schon hat.

## 1. Was es ist

rattlesnake ist ein Interpreter für Solana sBPF (Versionen 0 und 3), geschrieben in [Rattle](https://github.com/anthropics/rattle). Seine Einstiegsfunktion `run` trägt einen Satz: Für jedes Programm, jede Eingabe und jedes Budget endet der Interpreter genau dort, wo eine formale Spezifikation von sBPF es sagt, im selben Zustand (ob er endet oder mit welchem Fehler, Register, jedes Byte Speicher, Frames, Compute Units, Log).

| Teil | Umfang | Rolle |
| --- | ---: | --- |
| `vm/specs/Spec.antt` | 898 Zeilen | Spezifikation: ein Schritt, ein Lauf, der Verifier, elf Syscalls |
| `vm/specs/Tests.antt` | 438 Zeilen | kleine Programme, die die Spezifikation beim Prüfen rechnet; ihre erwarteten Werte folgen dem Interpreter von anza-xyz/sbpf |
| `vm/src/lib.rt` | 2312 Zeilen | der Interpreter |
| `vm/proofs/` | 816 Zeilen | Beweise, Schleifen-Invarianten |
| `difftest/`, `agave/` | | Vergleich mit Agave 4.3.2 (Interpreter und JIT) |
| `bench/` | | Messungen, in Runden |

Das Muster ist dasselbe wie bei Fugator: eine Spezifikation, die einen Interpreter beschreibt, und eine Implementierung, die an ihr gemessen wird. rattlesnake beweist, wo Fugator vergleicht ([[ADR-0054]]).

## 2. Vorlage: Geschwindigkeit, ohne die Gleichheit mit der Referenz zu verlieren

### Befund

Die erste bewiesene Fassung war langsam: Jeder Schritt bewegte den ganzen Zustand (Register, Speicher, Frames, Log) mehrfach per Wert. In drei Runden stieg der Durchsatz, und der Beweis hielt in jeder (`bench/README.md`, „Before and after“).

| Programm (Mio. Compute Units/s) | erste Fassung | Runde 1 | Runde 2 | Runde 3 |
| --- | ---: | ---: | ---: | ---: |
| SPL p-token | 44,7 | 124,0 | 131,3 | 138,7 |
| SPL Token-2022 | 35,8 | 92,3 | 113,8 | 118,6 |
| SPL Memo 3 | 38,4 | 188,0 | 267,8 | 286,3 |
| lean-svm Vault | 52,9 | 188,5 | 205,5 | 217,3 |

Nach Runde 3 ist rattlesnake auf allen 12 gemessenen Programmen schneller als Agaves eigener Interpreter (0,72 bis 0,98 seiner Zeit). Gemessen wurde nur die Ausführung (kein Laden, kein Kompilieren, keine Ausgabe), bestes von 7 Wiederholungen. Neben echten Programmen misst `bench/micro.sh` je Art von Instruktion eine Schleife mit 12 Mio. Instruktionen.

### Die vier Mittel

1. **Ein schneller Pfad mit Rückfall, ganz oder gar nicht.** `quick` (`vm/src/lib.rt`) nimmt die häufigen Schritte in place: Arithmetik und Byte-Swaps ohne Fehler, `lddw`, Sprünge, Loads und Stores, die im Speicher landen, Aufrufe und Rücksprünge, die im Programm bleiben. Sein Contract hat zwei Teile: Nimmt er den Schritt, steht der Zustand genau so da, wie `step` der Spezifikation ihn hinterließe, und das Programm läuft weiter. Nimmt er ihn nicht, ist der Zustand unverändert, und `step` nimmt ihn. Alles Seltene (Syscalls, Fehler, das Ende des Programms) geht so über `step`. Der schnelle Pfad muss nie alle Fälle können und hinterlässt nie einen halben Schritt.
2. **Fakten einmal prüfen, dann behalten.** Ob die Schlüssel der Funktionstabelle aufsteigen, prüft `Table::new` einmal (`keys_ascend`) und hält es in einem Ghost-Feld fest. Danach sucht jeder Aufruf per Halbierung: bei Token-2022 mit 499 Funktionen 9 Vergleiche statt bis zu 499. Ebenso liest `fetch_whole` einen Slot ohne Prüfung des Endes, weil sein Contract verlangt, dass der Slot ganz im Programm liegt, und `quick` das vorher mit einem Vergleich in 64 Bit sicherstellt.
3. **Jede Runde schriftlich.** Eine Tabelle vorher und nachher je Programm, darunter jede Änderung in einem Satz und eigens, was versucht und verworfen wurde: das Überspringen der Suche über die 28 Syscall-Schlüssel (kein messbarer Gewinn) und Kopien über `split_at` (richtig, aber nicht schneller als die Schleifen).
4. **Nach jeder Runde der volle Vergleich.** Nach jeder der drei Runden liefen alle Vergleiche mit Agave neu, darunter je 16,5 Mio. neue Läufe der Bug-Jagd, nach Runde 2 und 3 ausdrücklich mit frischen Seeds, jedes Mal ohne Abweichung. Die erzeugten Fälle und die Jagd laufen über `run_table`, also auch durch die neue Suche per Halbierung.

### Übertragen auf Fugator

- **Erst naiv, dann schnell.** Der erste Schritt der Engine ist eine Referenz auf der CPU ([[ADR-0053]]). Dass sie zuerst langsam ist, ist kein Fehler: rattlesnake lag am Anfang bei den vier Programmen der Tabelle bei einem Drittel bis einem Siebtel seines späteren Tempos.
- **Ein schneller Pfad ergibt je Tick dasselbe wie der allgemeine.** Dieselben Werte, Befunde und Wirkungen, auf der CPU auf das Bit; [[ADR-0054]] Satz 2 misst ohnehin je Tick. [[ZS-30]] ist schon eine Zusage dieser Art: Ob die Runtime einen reinen Ausdruck neu rechnet oder stehen lässt, ändert nichts.
- **Ganz oder gar nicht, auch bei Wirkungen.** Bricht ein schneller Pfad ab, steht der Zustand des Ticks wie vorher, und er hat keine Wirkung ([[62-effects]]) ausgelöst, bevor der allgemeine Pfad übernimmt.
- **Beide Pfade prüfen.** Das Modell tut das für [[ZS-30]] schon: `both_runs` in [[71-incremental]] rechnet ein Programm einmal ganz und einmal mit stehen gelassenen Werten und vergleicht jeden Tick. Für die Engine hieße das: Ein schneller Pfad lässt sich abschalten, und der Vergleich mit dem Modell läuft mit und ohne ihn. Ein Test der Engine, dass beide Pfade dieselben Bits ergeben, ist eine Relation im Sinn von `AGENTS.md` Regel 30, keine erwartete Ausgabe.
- **Fakten aus der Prüfung mitnehmen.** Was der Prüfer vor dem Lauf feststellt (Typen, Reinheit, Ort auf CPU oder GPU, Kausalität; Befunde `E-TYP`, `E-REIN`, `E-GPU`, `E-KAUSAL`), kann die Engine in ihren Datenstrukturen festhalten, damit die heiße Schleife es nicht neu prüft. Ohne `unsafe` ([[ADR-0059]] Satz 3) heißt das in Rust meist: einen Bereich einmal prüfen, dann über Slices und Iteratoren gehen.
- **Messen wie dort.** Was gemessen wird, steht vorher fest (nur die Ticks, ohne Lesen und Prüfen). Bestes von N, eine Tabelle je Runde, Verworfenes mit Grund. Als Last taugt nur, wofür das Modell Werte gibt, denn wo es nicht bestimmt ist, gibt auch die Engine keinen Wert; über den Korpus bestimmt das Modell heute fast nichts (`model/drivers/korpus.py`). Naheliegend sind kleine Programme je Form (`fold`, `for-each`, `prev` …) mit großen Sammlungen und vielen Ticks, wie die Schleifen je Instruktion in `bench/micro.sh`. Wo die Messungen liegen, ist offen; die Berichte der Spikes liegen in `docs/research/`.

## 3. Ideen für später

### V1. Eine Bug-Jagd zu dritt, mit Fällen zum Wiederholen

Die Jagd (`difftest/hunt.sh`, `hunt.py`) lässt jeden Fall auf Agaves Interpreter, Agaves JIT und rattlesnake laufen und legt jede Abweichung unter `finds/` als Fall ab, der sich allein wieder ausführen lässt. Bei Fugator wären das später Modell, Engine auf der CPU und Engine auf der GPU. Die kleinen Programme (`model/drivers/small.py`) gehen erschöpfend bis 6 Knoten und 4 Ticks; eine Jagd mit Seeds könnte größere Programme und längere Läufe absuchen. Einen Zufallsgenerator mit Seed gibt es in `model/` heute nicht.

### V2. Beschädigte Texte für das Lesen

Der Lader von rattlesnake, dessen Gleichheit mit Agaves Lader nicht bewiesen ist, wird an 40.730 beschädigten Kopien echter ELF-Dateien gegen Agaves Lader geprüft (`difftest/run-elf.sh`, `elfs.py mutate`). Bei Fugator fehlt eine solche Quelle für das Lesen: Die kleinen Programme entstehen aus Mustern und sind immer lesbar, Befunde `E-READ` kommen nur aus Beispielen von Hand, vor allem in [[10-reading]]. Beschädigte Kopien von Beispielen und Programmen des Korpus (eine Klammer weg, ein Zeichen im Literal geändert, ein Token vertauscht) gäben Fälle, an denen Modell und Engine beim Lesen und Prüfen dieselben Befunde geben müssen ([[ADR-0054]] Sätze 2 und 3).

## 4. Schon vorhanden

- **Zwei Lücken, zwei Prüfungen.** rattlesnake trennt: Der Beweis zeigt, dass der Code der Spezifikation entspricht, der Vergleich mit Agave, dass die Spezifikation Solana entspricht. Fugator hat beides angelegt: [[ADR-0054]] für Engine gegen Modell, und jede Annahme nennt ihre Prüfung gegen die Wirklichkeit ([[AN-01]] je Operator zweimal, [[AN-02]] der Korpus auf zwei Rechnern, [[AN-03]] derselbe Kernel auf zwei GPUs und gegen die CPU).
- **`Float` auf der CPU.** Das Modell rechnet in binary64 und rundet exakt auf binary32; dass das für `+`, `-`, `*` und `/` dieselben Bits gibt wie binary32 direkt, begründet [[NUM-11]] im Code (53 ≥ 2·24 + 2), [[76-camera]] ebenso für die Wurzel. Die Engine wird in binary32 rechnen, also prüft der Vergleich nach [[ADR-0054]] das Modell zugleich gegen die Hardware.
- **Nicht Modelliertes zählen.** rattlesnake beendet einen Lauf an einem nicht modellierten Syscall mit `NotModeled` und zählt ihn gesondert. `small.py` zählt schon, wie sich die kleinen Programme auf die drei Urteile verteilen und an welcher offenen Frage das dritte stoppt.

Offen bleibt hier ein Orakel, das bisher allein im Blueprint steht: hokusai für Brushes nach libmypaint (`blueprint-v4.md`, „Testorakel“). Weitere, die ebenfalls nur dort stehen, nennt sein Abschnitt 16 unter „Orakel und Proben“, etwa „unoptimiert gegen optimiert“ an zufällig erzeugten Patches und „Konformitätssuite, LLM-Korpus“ für Parser, Printer und Typcheck. Kommen Brushes in die Spezifikation, bräuchten sie eine Annahme mit Prüfung wie AN-01 bis AN-03.

## Nicht übernommen

Beweise in AnTT und Rattle selbst (nur x86-64 Linux, nur CPU) sowie alles, was Solana betrifft.

## Quellen

- [README](https://github.com/BastianMIllan/rattlesnake/blob/e1e64da/README.md): der Satz, der Vergleich mit Agave, was trusted ist
- [bench/README.md](https://github.com/BastianMIllan/rattlesnake/blob/e1e64da/bench/README.md): Methode, Runden, Verworfenes
- [difftest/README.md](https://github.com/BastianMIllan/rattlesnake/blob/e1e64da/difftest/README.md): Generatoren, Jagd, `finds/`, beschädigte ELF-Dateien
- [vm/README.md](https://github.com/BastianMIllan/rattlesnake/blob/e1e64da/vm/README.md): Spezifikation, `Tests.antt`, Beweise
- [vm/src/lib.rt](https://github.com/BastianMIllan/rattlesnake/blob/e1e64da/vm/src/lib.rt): `quick`, `fetch_whole`, `Table`, `run`, `run_table`
