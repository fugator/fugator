# Rust-Ökosystem für eine Lisp-artige GPU-Live-Coding-Sprache: Landscape-Recherche

Stand: 23. November 2026

## Methodik und Verifikationsgrad

- Versionen, Release-Daten und Lizenzen stammen, wo nicht anders vermerkt, direkt aus der crates.io-API (`https://crates.io/api/v1/crates/<name>`), abgefragt am 23.11.2026. Lizenzangaben beziehen sich auf die neueste veröffentlichte Version.
- Feature-Aussagen stammen aus READMEs, Changelogs und Release-Notes, die ebenfalls am 23.11.2026 abgerufen wurden (Quellen am Ende).
- Die GitHub-API war nur teilweise erreichbar. Bei einigen Repos ließ sich der Archiv-Status deshalb nicht prüfen.

Markierungen in der Spalte „Stand":

| Marke | Bedeutung |
|---|---|
| **[V]** | verifiziert (crates.io-API bzw. Primärquelle heute gelesen) |
| **[T]** | teilweise verifiziert (Version/Datum verifiziert, Feature-Aussagen aus README oder ohne vollständige Prüfung) |
| **[U]** | unsicher bzw. aus Vorwissen, heute nicht geprüft; vor einer Entscheidung nachprüfen |

Empfehlungen: **Nutzen** (als Dependency), **Ideen** (Konzepte oder Code übernehmen bzw. forken), **Referenz** (nur lesen), **Meiden**.

---

## 1. GPU-Compiler & Shader-Toolchain

| Name | Was es ist | Stand Nov 2026 | Lizenz | Passung | Empfehlung |
|---|---|---|---|---|---|
| **wgpu** | Plattformübergreifende GPU-API (Vulkan, Metal, DX12, GL, WebGPU) | v30.0.2 (12.11.2026). v30.0.0 erschien am 01.07.2026, v29.0.0 am 18.03.2026. Sehr aktiv. [V] | MIT OR Apache-2.0 | Kern des Hosts. **Mesh Shaders**: DX12 seit v29, Metal vollständig seit v30, granulare Limits. **Ray Tracing**: Ray Queries vorhanden. Initiale RT-*Pipelines* gibt es seit v29 (WGSL), SPIR-V-Out und prozedurale AABB-BLAS seit v30. Unreleased: Hit Objects/Invocation Reorder, `hit_barycentrics`. **Bindless**: Binding Arrays (`enable wgpu_binding_array;`), Buffer Binding Arrays auf Metal (v30), TLAS-Binding-Arrays. Außerdem Cooperative Matrix, `i16`, Per-Vertex-Attribute, NV12/P010-Plane-Copies (Video), HDR-Surface. Viele dieser Features sind „experimental" und feature-gated. [V] | **Nutzen** (Kern) |
| **naga** | Shader-IR, Validator und Übersetzer (WGSL/SPIR-V/GLSL → SPIR-V/MSL/HLSL/WGSL) | 30.0.2 (12.11.2026), im wgpu-Monorepo [V] | MIT OR Apache-2.0 | Wir können naga-IR direkt erzeugen, statt WGSL-Text zu emittieren. Das spart den Parse-Roundtrip beim Hot-Swap und liefert die Validierung gleich mit. v30 hat ein separates `naga-types`-Crate. [V] | **Nutzen** (IR-Ziel oder Validator) |
| **wesl** (wesl-rs) | Compiler für WESL (WGSL-Superset: Imports, `@if`/`@elif`/`@else`, Cargo-Shader-Packages) | 0.4.4 (23.08.2026), regelmäßige Releases im Sommer 2026 [V] | MIT OR Apache-2.0 | WESL 0.2 ist stabil. Experimentell sind Eval/Execution von WGSL, Const-Lowering und Validierung. Generics, Namespaces und Auto-Bindings sind geplant, aber noch nicht umgesetzt. **Bevy 0.20 hat seine Shader auf WESL umgestellt und den alten naga_oil-Dialekt entfernt.** Lygia enthält WESL-Module (`lygia::color::space::hsl2rgb`). [V] | **Nutzen** (Shader-Modulsystem, Lygia-Anbindung) |
| **naga_oil** | Bevys bisheriger Shader-Composer (`#import`, `#ifdef` auf naga-IR) | 0.23.0 (14.07.2026) [V] | MIT OR Apache-2.0 | Mit Bevy 0.20 abgelöst, also ein Auslaufmodell. [V] | **Meiden** (nur Referenz) |
| **rust-gpu** (spirv-std / spirv-builder) | Rust → SPIR-V als Shader-Sprache | spirv-std 0.11.0 (13.10.2026) und 0.10.0 (01.10.2026), Community-gepflegt seit dem Embark-Rückzug 2024 [V] | MIT OR Apache-2.0 | Laut README „early stage, not production-ready", ohne Kompatibilitätsgarantien. Interessant für `#[node]`-Pakete, deren GPU-Teil in Rust geschrieben wird. Für unseren Compiler-Pfad (Graph → WGSL/naga) aber nicht nötig. [T] | **Referenz** (später optional) |
| **CubeCL** (Tracel/Burn) | Rust-Spracherweiterung und JIT für Compute-Kernel (`#[cube]`), Backends: wgpu (WGSL/SPIR-V/MSL), CUDA, HIP, CPU (LLVM) | 0.11.3 (22.10.2026). Laut README „alpha", die API bricht zwischen Minor-Versionen. [V] | MIT OR Apache-2.0 | Sehr gute Vorlage für **Comptime-Spezialisierung, Autotuning (Ergebnisse gecacht) und JIT mit Kernel-Cache**. Standalone ohne Burn nutzbar. Als Hauptcompiler passt es nicht (anderes Frontend), für schwere Compute-/ML-Nodes ist es eine Option. [V] | **Ideen** (optional Nutzen für ML-Nodes) |
| **Burn** (Fusion) | DL-Framework; `burn-fusion` zeichnet Tensor-Op-Streams lazy auf und fusioniert sie per CubeCL-JIT | 0.22.1 (20.10.2026), 0.23.0-pre.2 (09.11.2026) [V] | MIT OR Apache-2.0 | Fusion ist dokumentiert: Elementwise-Ops werden automatisch fusioniert, bei Compute-Ops (Matmul, Reduce) über **fuse-on-read/fuse-on-write**. Dazu kommt die Unterscheidung virtueller und materialisierter Tensoren. Für Fusion über Views oder mehrere Compute-Ops gelten Grenzen. Ein direktes Vorbild für unsere Fusion-Pässe. [V] | **Referenz** (Fusion-Design) |
| **luminal** | Graph-Compiler für ML-Inferenz mit suchbasierter Optimierung (15 Primitive, e-graph/egglog im Pipeline-Teil) | GitHub aktiv (letzter Push 19.11.2026). Auf crates.io liegt nur 0.2.0 von 2024. [V] | Apache-2.0 / MIT (laut README) | Zeigt, wie ein kleiner Primitiv-Satz plus Suche Fusionen wie Flash Attention selbst findet. Backends sind CUDA und Metal, kein wgpu. [T] | **Referenz** |
| **krnl** | GPGPU-Kernel in Rust (Vulkan) | 0.1.1 (28.05.2024), eingeschlafen [V] | MIT OR Apache-2.0 | Kein Mehrwert gegenüber CubeCL. [V] | **Meiden** |
| **shader-slang** (slang-rs) | Rust-Bindings für den Slang-Compiler | Ein einziges Release, 0.1.0 (23.07.2025) [V] | MIT OR Apache-2.0 | Slang bietet Autodiff, Generics und Module, die Bindings sind aber dünn. Als Ziel nicht nötig, weil naga/WESL reichen. [T] | **Referenz** |
| **Shader-Hot-Reload** | Kein eigenständiges, verbreitetes Crate gefunden | – [U] | – | Der Mechanismus ist trivial: `create_shader_module` → Pipeline neu bauen → Pipeline-Cache. Der schwierige Teil ist die *State-Migration* von GPU-Buffern bei geänderten Layouts, und dafür gibt es nichts. | **Selbst bauen** |

**Einschätzung.** wgpu 30 plus naga deckt unsere GPU-Prioritäten (Compute, Indirect, Mesh Shader, Ray Queries, Binding Arrays) inzwischen weitgehend ab. Ein Teil davon ist experimentell und nicht auf allen Backends verfügbar, Mesh Shader zum Beispiel nicht im Web. WESL ist durch Bevys Umstieg in 0.20 de facto zum Standard-Modulsystem geworden. Unser Compiler sollte daher WESL-kompatible Module erzeugen bzw. konsumieren (Lygia!) und intern auf naga-IR zielen. Ein Rust-Projekt, das einen *allgemeinen Creative-Coding-Datenflussgraphen* zu Compute-Kerneln fusioniert, gibt es nicht. Burn/CubeCL und luminal tun das nur für Tensor-Graphen, ihre Fusion-Strategien sind aber gut übertragbar.

---

## 2. Compiler-Infrastruktur

| Name | Was es ist | Stand Nov 2026 | Lizenz | Passung | Empfehlung |
|---|---|---|---|---|---|
| **salsa** | Framework für inkrementelle Berechnung (Queries, Memoization, Revisionen) | 0.28.6 (22.11.2026), regelmäßige Releases [V] | Apache-2.0 OR MIT | Genau das gewünschte „salsa-artige" Fundament für Typcheck und Diagnostics. Bewährt in rust-analyzer, laut Vorwissen auch in Astrals `ty` [U]. | **Nutzen** |
| **rowan** | Lossless-CST (Green/Red-Trees) aus rust-analyzer | 0.17.0 (02.08.2026), 0.18.0-alpha.2 (21.10.2026) [V] | MIT OR Apache-2.0 | Fehlertolerantes Parsen, Trivia-Erhalt und ein Printer, der Kommentare bewahrt. Für S-Expressions ideal. | **Nutzen** |
| **cstree** | rowan-Fork mit Interning und Thread-Safety | 0.14.0 (22.04.2026) [V] | MIT OR Apache-2.0 | Alternative zu rowan, falls Send/Sync-Syntaxbäume nötig werden, etwa bei Engine und Editor in getrennten Threads. | **Referenz** (Alternative) |
| **logos** | Lexer-Generator | 0.16.1 (30.01.2026) [V] | MIT OR Apache-2.0 | Schneller Lexer vor einem handgeschriebenen S-Expr-Parser. | **Nutzen** |
| **chumsky** | Parser-Kombinatoren mit Error Recovery | 0.14.2 (17.11.2026), Repo nach **Codeberg** umgezogen [V] | MIT | Für S-Expressions überdimensioniert. Ein handgeschriebener Recursive-Descent-Parser auf rowan ist einfacher und toleranter. Die Recovery-Strategien lohnen trotzdem einen Blick. | **Ideen** |
| **tree-sitter** | Inkrementeller Parser-Generator | 0.27.2 (07.11.2026) [V] | MIT | Eine tree-sitter-Grammatik für unsere Sprache bringt Highlighting in Fremd-Editoren und ist Voraussetzung für mergiraf und difftastic. Nicht als Haupt-Parser. | **Nutzen** (Grammatik für externe Tools) |
| **ariadne** | Hübsche Diagnose-Ausgabe | 0.6.0 (28.10.2025) [V] | MIT | CLI-Renderer für unsere Diagnostics. | **Nutzen** (CLI) |
| **miette** | Diagnostic-Trait und Renderer | 7.6.0 (27.04.2025), seit 2025 ruhig [V] | Apache-2.0 | Ist eher auf Error-Handling ausgelegt. Unsere Diagnostics sollen Daten sein (mit Fixes als Deltas), deshalb passt das nicht gut. | **Referenz** |
| **codespan-reporting** | Diagnose-Renderer | 0.13.1 (22.10.2025) [V] | Apache-2.0 | Alternative zu ariadne. | **Referenz** |
| **tower-lsp-server** | LSP-Server-Framework (Community-Fork von tower-lsp) | 0.24.0-rc.1 (11.09.2026) [V] | MIT OR Apache-2.0 | LSP für Fremd-Editoren (VS Code, Helix), aufgesetzt auf salsa. | **Nutzen** |
| **ena** | Union-Find und Unifikationstabellen (aus rustc) | 0.14.4 (10.02.2026) [V] | MIT OR Apache-2.0 | Unifikationskern für Hindley-Milner, inklusive Snapshots und Rollback für spekulative Inferenz. | **Nutzen** |
| **polytype** | Kleines HM-Typsystem-Crate | 7.0.1 (15.12.2023), eingeschlafen [V] | MIT | Zu klein, keine Typklassen. | **Meiden** |
| **typechecker-zoo** (Stephen Diehl) | Buch mit Rust-Implementierungen: Algorithm W, **Type Classes**, System F/Fω, **Row Polymorphism**, **Row Effects**, CBPV u. a. | Online, Datum nicht angegeben [T] | MIT | Kompakte Referenzimplementierungen genau der Bausteine, die wir brauchen: HM, Typklassen, Rows. | **Referenz** (sehr relevant) |
| **chalk** | Ehemaliger Trait-Solver für rustc/rust-analyzer | chalk-solve 0.104.0 (06.08.2025). Das README sagt: **„sunset in favor of the next-generation trait solver"** [V] | MIT OR Apache-2.0 | Tot. Wer Trait-/Typklassen-Auflösung studieren will, liest den neuen rustc-Trait-Solver [U]. | **Meiden** |
| **Gleam-Compiler** | Statisch typisierte BEAM-Sprache, Compiler in Rust (HM-Inferenz, LSP) | v1.19.0 (05.10.2026, „Gleam doesn't compile to Erlang source anymore"), monatliche Releases [V] | Apache-2.0 [U] | Beste Rust-Referenz für einen produktiven HM-Typchecker mit LSP, Fehlermeldungen und BEAM-Codegen, also auch für unser späteres BEAM-Backend. Typklassen hat Gleam nicht. | **Referenz** |
| **egg** | E-Graph-Bibliothek | 0.11.0 (04.12.2025) [V] | MIT | Aus dem Kern entfernt (Designentscheidung). Für Offline-Tests von Rewrite-Regeln noch brauchbar. | **Referenz** |
| **egglog** | Datalog + E-Graphs | 3.0.0 (19.08.2026) [V] | MIT | Wie egg. Denkbar als *Offline*-Werkzeug, um die Regeln des Hash-Consing-Optimierers auf Konfluenz und Korrektheit zu prüfen. | **Referenz** |
| **Cranelift** (codegen + ISLE) | Codegenerator mit ægraph-Mid-End; ISLE ist eine DSL für Lowering-Regeln | cranelift-codegen 0.137.1 / cranelift-isle 0.138.0 (20.11.2026) [V] | Apache-2.0 WITH LLVM-exception | Die ægraph-Optimierung (Hash-Consing plus Rewrites beim Einfügen, Elaboration zurück in den CFG) ist die Blaupause für unseren Optimierer [U: Details nicht heute geprüft]. Die Idee einer Regel-DSL à la ISLE lässt sich übernehmen, das Crate selbst ist zu eng an Cranelift gekoppelt. | **Ideen / Referenz** |
| **hashconsing** | Hash-Consing-Bibliothek | 1.8.0 (08.10.2026) [V] | MIT/Apache-2.0 | Klein. Ein eigener Arena-Interner (`hashbrown` + Index-Typen) wird besser zu salsa und GPU-Lowering passen. | **Ideen** |
| **topiary-core** | tree-sitter-basierter Formatter | 0.8.0 (03.10.2026) [V] | MIT | Unseren kanonischen Printer schreiben wir selbst (deterministisch, ohne Konfiguration). Topiary taugt als Referenz für Query-basiertes Formatieren. | **Referenz** |
| **mergiraf** | Syntax-bewusster Git-Merge-Driver (tree-sitter) | 0.20.0 (26.09.2026), Codeberg [V] | **GPL-3.0-only** | Mit einer tree-sitter-Grammatik für unsere Sprache bekämen wir strukturelles Mergen fast geschenkt. Wegen der GPL nur als *externes Tool* (eigener Prozess) einbinden, nicht linken. | **Nutzen (extern) / Ideen** |
| **difftastic** | Syntax-bewusstes Diff (tree-sitter) | heute nicht geprüft [U] | MIT [U] | Wie mergiraf, für `git diff`. | **Referenz** [U] |
| **Roc-Compiler** | Früher großer Rust-Compiler mit HM-Inferenz | Wird bzw. wurde nach **Zig** umgeschrieben (mehrere Berichte 2025/26) [T] | – | Als Rust-Referenz damit nicht mehr aktuell. | **Meiden** |

**Einschätzung.** Für das Frontend gibt es einen bewährten Stapel: salsa + rowan + logos + ena + tower-lsp-server ist der rust-analyzer-Weg. Den S-Expr-Parser und den kanonischen Printer schreiben wir selbst, das sind jeweils wenige hundert Zeilen. Eine fertige Rust-Bibliothek für *HM + Typklassen + Row-Types, inkrementell* gibt es nicht. Wir bauen sie auf salsa/ena und orientieren uns an typechecker-zoo, Gleam und gluon (Abschnitt 3). Für den Optimierer ist Cranelifts ægraph die richtige Referenz. egg/egglog bleiben als Offline-Regelprüfer nützlich.

---

## 3. Lisps & eingebettete Sprachen

| Name | Was es ist | Stand Nov 2026 | Lizenz | Passung | Empfehlung |
|---|---|---|---|---|---|
| **Steel** | Einbettbares Scheme mit Bytecode-VM, `syntax-rules` und `syntax-case`, Racket-artige Module, Higher-Order Contracts, LSP, REPL, Package Manager „forge" | steel-core 0.8.3 (20.08.2026), pre-1.0 [V]. Die Helix-Plugin-Integration (PR #8675) ist **noch Draft, nicht gemerged** [V] | MIT OR Apache-2.0 | Das reifste Lisp in Rust. Für uns zählt vor allem der **hygienische Makro-Expander** (syntax-case) samt Modulsystem und REPL-Design. Die Semantik passt dagegen nicht: dynamisch typisiert, VM statt GPU-Compiler. Als Skriptsprache für Showbook-Zellen oder die Control-Plane denkbar. | **Ideen** (Makros, Module), optional Nutzen |
| **Glicol** | Graph-orientierte Live-Coding-Sprache für Audio (`>>`-Ketten, `~ref`), Engine in Rust | crates.io 0.13.5 (23.04.2024), letzter Push 06.04.2025, also eingeschlafen [V] | MIT (GitHub) [V] | **Konzeptionell sehr relevant**: Code-Änderungen werden per **LCS-Diff** auf den laufenden Audio-Graphen angewendet, ohne Glitch. Bei Laufzeitfehlern spielt die alte Version weiter. Das ist genau unser Hot-Swap-Problem. | **Ideen** |
| **gluon** | Statisch typisiertes, einbettbares FP-Lisp-Geschwister (HM-artige Inferenz, Implicit Arguments als Typklassen-Ersatz) | 0.18.3 und 0.18.4 (Juli/Aug 2026) nach einer Pause seit 2023 [V] | MIT | Eine der wenigen Rust-Implementierungen von *typisierter* Inferenz mit typklassenähnlichem Mechanismus und Rust-Embedding [Feature-Details U]. | **Referenz** |
| **Rune** | Dynamische, Rust-ähnliche Skriptsprache | 0.14.2 (22.05.2026) [V] | MIT OR Apache-2.0 | Nicht Lisp, nicht typisiert. | **Referenz** |
| **Rhai** | Einbettbare Skriptsprache, sehr verbreitet | 1.27.0 (21.10.2026) [V] | MIT OR Apache-2.0 | Höchstens für Nutzer-Skripte in Nischen. | **Meiden** (Kern) |
| **Koto** | Leichte Skriptsprache | 0.16.1 (05.01.2026) [V] | MIT | Laut Vorwissen für Creative/Audio-Anwendungen entstanden [U]. | **Referenz** |
| **Ketos** | Lisp in Rust | 0.12.0 (25.12.2019), tot [V] | MIT/Apache-2.0 | – | **Meiden** |
| **lexpr** | S-Expression-Datentypen und Parser | 0.2.7 (16.03.2023), eingeschlafen [V] | MIT OR Apache-2.0 | Keine Positionen und Trivia, kein CST. Unbrauchbar für tolerantes Parsen. | **Meiden** |
| **bevy_mod_scripting** | Lua/Rhai-Scripting in Bevy über Reflection | 0.24.0 (12.11.2026) [V] | MIT OR Apache-2.0 | Referenz dafür, wie Bevy-Reflection-Typen automatisch in eine Sprache gebunden werden (wichtig für `#[node]`). | **Referenz** |

**Einschätzung.** Kein bestehendes Rust-Lisp passt als Fundament, weil keines statisch typisiert ist und auf GPU kompiliert. Übernehmen sollten wir Steels Makro-Expander und Modulsystem (Konzept, eventuell Code), Glicols LCS-basiertes Live-Update laufender Graphen und gluons Ansatz für Typklassen. Den Parser schreiben wir ohnehin selbst (CST-pflichtig). Steel ist der einzige ernsthafte Kandidat, falls wir für Showbook oder Control-Plane früh eine dynamische Skriptebene wollen. Außerhalb von Rust ist **Extempore** (Scheme plus typisiertes, LLVM-kompiliertes xtlang für Live-Coding) die engste Verwandtschaft [U: Status 2026 nicht geprüft].

---

## 4. Actors & OTP in Rust, Rust ↔ BEAM

| Name | Was es ist | Stand Nov 2026 | Lizenz | Passung | Empfehlung |
|---|---|---|---|---|---|
| **ractor** | Actor-Framework nach Erlangs `gen_server` | 0.16.6 (06.11.2026), aktiv [V] | MIT | **Am nächsten an OTP.** Supervision über Links (jedes Actor kann Supervisor sein), Supervision-Events (Start, Tod, Panic), optionales `monitors`-Feature, benannte **Registry**, **`pg`-Prozessgruppen** wie Erlangs `pg`, RPC, Timer und Signal-Prioritäten (Kill > Stop > Supervision > Message). Läuft auf normalem Tokio. Basis von Metas Thrift-Overload-Protection. [V] | **Nutzen** (Actor-Kern) bzw. Ideen |
| **ractor_cluster** | Verteilung für ractor (NodeServer, NodeSession, Auth, Remote-Actors, PG-Sync, EPMD-ähnlich) | 0.16.5 (07.08.2026) [V] | MIT | README: **„shouldn't be considered production ready"**, aber „relatively stable". TCP, untypisierte RemoteActors mit `BytesConvertable`-Serialisierung. [V] | **Ideen** (Protokoll eigenständig bauen) |
| **kameo** | Actor-Framework mit Supervision und Remote-Actors über **libp2p** | 0.22.2 (18.07.2026) [V] | MIT OR Apache-2.0 | Bietet Supervision-Strategien, Remote-Messaging (TCP, QUIC, WS über libp2p), `register`/`lookup` per Name, ein PubSub-Actor-Beispiel und bounded Mailboxes mit Back-Pressure. Links und Monitors erwähnt die Landing-Page nicht [U]. libp2p ist für einen LAN-Showcluster schwergewichtig. [T] | **Referenz / Alternative** |
| **actix** | Klassisches Actor-Framework | 0.13.6 (08.11.2026). Das erste Release seit Juni 2024, also Wartungsmodus [V] | MIT OR Apache-2.0 | Keine echte Supervision-Hierarchie, keine Verteilung. | **Meiden** |
| **elfo** | Verteiltes Actor-Framework mit Fokus auf Observability, Topologie und Supervision | 0.2.0-alpha.21 (27.03.2026) [V] | MIT | Konzepte wie deklarative Topologie und eingebaute Telemetrie/Dumps passen gut zu Showbook-Live-Ansichten. Noch Alpha. [T] | **Ideen** |
| **coerce** | Actors mit Clustering und Sharding | 0.8.11 (16.10.2023), eingeschlafen [V] | Apache-2.0 | Sharding- und Clusterkonzepte als Lektüre. | **Referenz** |
| **xtra** | Kleines Actor-Framework | 0.6.0 (02.02.2024) [V] | MPL-2.0 | – | **Meiden** |
| **bastion** | „Highly-available Distributed Fault-tolerant Runtime" | crates.io 0.4.5 (07.01.2022), letzter Push 22.04.2023. Nicht archiviert, aber tot [V] | Apache-2.0/MIT | – | **Meiden** |
| **lunatic** | Erlang-artige Runtime auf WASM (Prozesse als WASM-Instanzen) | Runtime-Changelog: v0.13.0 (03.05.2023). lunatic-rs 0.14.1 (09.08.2023). Eingeschlafen [V] | Apache-2.0/MIT | Die Idee „Prozess = isolierte WASM-Instanz mit Preemption" ist interessant für sandboxed Plugin-Actors. Das Projekt selbst ist nicht nutzbar. | **Referenz** |
| **Rustler** | Erlang/Elixir-NIFs in Rust | 0.39.0 (12.10.2026) [V] | MIT/Apache-2.0 | Brücke für ein späteres BEAM-Backend: Rust-Engine (Islands, GPU) als NIF bzw. Dirty-NIF unter einer BEAM-Actor-Ebene. | **Nutzen** (später) |
| **erl_dist** | Erlang-Distribution-Protokoll in Rust | 0.8.0 (20.03.2026) [V] | MIT | Lässt einen Rust-Knoten einem echten Erlang-Cluster beitreten (C-Node-artig). Damit können unsere Actors mit einem BEAM-Backend interoperieren, auch ohne NIF. | **Ideen / Nutzen** (später) |
| **Firefly** (früher Lumen) | AOT-Compiler für Erlang/Elixir in Rust (nativ/WASM) | **Archiviert am 10.06.2024** [V] | Apache-2.0 [U] | – | **Meiden** (Referenz) |
| **Gleam** | Typisierte BEAM-Sprache (Compiler in Rust) | v1.19.0 (05.10.2026) [V] | Apache-2.0 [U] | Mögliches Ziel oder Vorbild für das BEAM-Backend: Typen auf BEAM, OTP-Interop. | **Referenz** |
| **chitchat** (Quickwit) | Cluster-Membership per Gossip mit **Scuttlebutt**-Reconciliation und replizierten Key-Value-Zuständen pro Knoten | 0.14.0 (05.11.2026) [V] | MIT | Die eventual-consistent Key-Value-States pro Knoten sind fast ein fertiges **Presence**-Primitiv (wer ist da, mit welcher Rolle und Metadaten). Dazu Failure Detection. | **Nutzen** (Membership/Presence) |
| **foca** | SWIM-Membership | 2.0.0 (02.08.2026) [V] | MPL-2.0 | Schlanke Alternative zu chitchat (I/O-agnostisch). | **Nutzen** (Alternative) |

**Einschätzung.** ractor kommt OTP lokal am nächsten (gen_server, Links, Monitors, Registry, pg). Echte **verteilte** OTP-Semantik bietet kein Rust-Projekt: Supervision-Bäume über Knotengrenzen, Links/Monitors über Netz mit `nodedown`, `global`-Registry mit Konfliktauflösung, Phoenix.PubSub, Phoenix.Presence (CRDT). ractor_cluster ist ausdrücklich nicht produktionsreif, kameos libp2p-Weg ist schwer und für ein LAN-Showsystem überdimensioniert. Empfehlung: ractor als lokale Semantik-Vorlage (oder Dependency) und ein **eigenes Distributions-Protokoll über quinn**. Membership und Presence liefert chitchat oder foca. Registry und PubSub bauen wir selbst, Presence als CRDT-Map über chitchat. Für das BEAM-Backend sind Rustler und erl_dist die Brücken. Firefly ist tot.

---

## 5. Verteilung, Replikation, Netzwerk

| Name | Was es ist | Stand Nov 2026 | Lizenz | Passung | Empfehlung |
|---|---|---|---|---|---|
| **openraft** | Raft-Implementierung (async, Databend) | **0.10.0 (10.11.2026)** und 0.10.1 (19.11.2026) nach langer Alpha-Phase [V] | MIT OR Apache-2.0 | Für **Server-Failover/Standby**: Leader-Wahl, Cluster-Konfiguration, persistenter Show-State. Laut Vorwissen mit Learners (nicht stimmberechtigte Replikate) als Standby oder Viewer [U]. Das Tick-Log mit 120 Hz sollte *nicht* durch Raft-Konsens laufen, sondern vom Leader gestreamt werden, mit Raft nur für Leadership und Epochen. | **Nutzen** (Control-Plane) |
| **quinn** | QUIC-Implementierung | 0.11.12 (14.09.2026) [V] | MIT OR Apache-2.0 | Basis-Transport: Reliable Streams plus **Unreliable Datagrams** (RFC 9221) [U: Datagram-API heute nicht geprüft]. Für Tick-Log, Actor-Messages und Interpolationsdaten. | **Nutzen** |
| **iroh** | P2P-QUIC mit NAT-Traversal und Relays | **1.x**: 1.0.0-rc.1 (27.05.2026), aktuell 1.5.0 (19.11.2026) [V] | MIT OR Apache-2.0 | Für Editor- und Desktop-Verbindungen über das Internet (Remote-Proben, Julia zu Hause). Im LAN genügt quinn direkt. Weitere iroh-Protokolle wie Gossip und Blobs nicht geprüft [U]. | **Nutzen** (WAN) |
| **zenoh** | Pub/Sub/Query-Protokoll (Robotik, Edge) | 1.10.1 (07.09.2026) [V] | EPL-2.0 OR Apache-2.0 | Interessant für die Input/Sensor-Rolle (Zero-Copy, Discovery). Als Haupt-Bus aber eine Konkurrenz zum eigenen Actor-Protokoll. | **Referenz / optional** |
| **libp2p** (rust-libp2p) | Modularer P2P-Stack | 0.57.1 (15.10.2026) [V] | MIT | Schwergewichtig, nur über kameo relevant. | **Meiden** |
| **GGRS** | Rollback-Netcode (GGPO-Modell) | 0.13.0 (26.06.2026) [V] | MIT OR Apache-2.0 | Ideen für deterministische Islands: Input-basierte Replikation, Checksummen und Desync-Erkennung, Input Delay. | **Ideen** |
| **backroll** | Rollback-Netcode | 0.6.0 (13.11.2022), tot [V] | ISC | – | **Meiden** |
| **lightyear** | Bevy-Netcode: Client Prediction mit Rollback, **Snapshot Interpolation**, Input Delay/Buffering, Host-Client, Channels, Lag Compensation | 0.31.0 (21.10.2026) [V] | MIT OR Apache-2.0 | Die Interpolation zwischen Takten auf Viewern und Input-Buffering lassen sich direkt übertragen. Repliziert per bevy_replicon (serverautoritativ). Transporte: UDP, WebTransport, WebSocket, Steam. | **Ideen** (optional Nutzen) |
| **bevy_replicon** | Serverautoritative ECS-Replikation für Bevy | 0.45.5 (31.10.2026) [V] | MIT OR Apache-2.0 | Nur relevant, falls Viewer eine Bevy-Welt replizieren statt das Tick-Log deterministisch nachzurechnen. | **Referenz** |
| **naia** | Netzwerk-Engine für Spiele | 0.25.0 (12.05.2026), zuvor 12/2024 [V] | MIT OR Apache-2.0 | Weniger aktiv als lightyear. | **Referenz** |
| **matchbox** | WebRTC-P2P (auch WASM) | 0.15.0 (29.10.2026) [V] | MIT OR Apache-2.0 | Transport für WASM-Editoren im Browser (Data Channels). Alternativ WebTransport. | **Nutzen** (Web-Editor) |
| **Loro** | CRDT-Bibliothek (Text, List, Map, Tree) | 1.18.0 (16.11.2026), sehr aktiv [V] | MIT | Erste Wahl für kollaboratives Editieren von Patches. Laut Vorwissen mit **Movable-Tree-CRDT**, gut für Region-Verschachtelung [U]. | **Nutzen** (Kollaboration) |
| **Automerge** | JSON-CRDT | 0.12.0 (16.09.2026) [V] | MIT | Ausgereift, gute Sync-Protokolle. | **Alternative** |
| **yrs** (Y-CRDT) | Rust-Port von Yjs | 0.28.2 (19.11.2026) [V] | MIT | Stark bei Text, Interop mit JS-Yjs-Ökosystem. | **Alternative** |
| **statime** | PTP (Precision Time Protocol) | 0.4.0 (13.03.2025) [V] | Apache-2.0 OR MIT | Taktsynchronisation zwischen Viewern bzw. Projektoren (Frame-Lock, Genlock-Ersatz). | **Ideen / optional Nutzen** |
| **Hydro / DFIR** | Verteilte Datenfluss-Programmierung in Rust (Berkeley) | dfir_rs 0.17.0-alpha.7 (20.11.2026) [V] | Apache-2.0 | Sprachdesign-Referenz für verteilte, sprachintegrierte Nebenläufigkeit (Lattices, Stratifizierung, Placement). | **Referenz** |

**Einschätzung.** Für die Transportschicht ist alles vorhanden: quinn im LAN, iroh im WAN, matchbox oder WebTransport im Browser. openraft ist mit 0.10 endlich stabil und passt für Failover. Ein *Replicated-State-Machine-Framework für deterministische Echtzeit-Islands mit festem Takt, Late Join (Snapshot plus Log-Replay), Recording/Replay und Interpolation* gibt es nicht. GGRS und lightyear liefern Bausteine und Ideen, sind aber auf Spiele mit Spieler-Inputs zugeschnitten. Für Kollaboration ist Loro die beste Wahl. Unsere Delta-Ops über stabile Node-IDs lassen sich darauf gut abbilden: Graph = Map(NodeId → Node) + Map(EdgeId → Edge) + Tree für Regions.

---

## 6. Medien-Pipelines

| Name | Was es ist | Stand Nov 2026 | Lizenz | Passung | Empfehlung |
|---|---|---|---|---|---|
| **gstreamer-rs** | Rust-Bindings für GStreamer | 0.25.4 (21.09.2026) [V] | MIT OR Apache-2.0 (GStreamer selbst LGPL) | Das reifste Pipeline-Modell mit Pads, Caps-Negotiation, Back-Pressure, Clocks und HW-Decode. Konzeptionell ist es Membrane am nächsten, als C-Kern. | **Nutzen** (für Decode, Capture, Streaming) |
| **gst-plugin-ndi** (gst-plugins-rs) | NDI-Source/Sink für GStreamer | 0.15.4 (22.09.2026) [V] | MPL-2.0 | NDI innerhalb von GStreamer-Pipelines. | **Nutzen** |
| **grafton-ndi** | Bindings für das NDI-6-SDK | **1.0.0 (15.06.2026)** [V] | Apache-2.0 (das NDI-SDK selbst ist proprietär) | Direkter NDI-Zugriff ohne GStreamer, also schlanker für die Viewer-Rolle. | **Nutzen** |
| **gpu-video** (früher `vk-video`, Software Mansion) | **Hardware-Video-De/Encoding über Vulkan Video mit wgpu-Integration** | 0.4.0 (12.05.2026) [V] | MIT | Der Schlüsselbaustein für Video-Decode direkt in wgpu-Texturen, ohne CPU-Roundtrip. Nur Vulkan, nicht Metal/DX12 [U: Plattformdetails]. | **Nutzen** |
| **Smelter** (Software Mansion, früher live_compositor) | Echtzeit-Video/Audio-Compositor in Rust (wgpu), React-gesteuert, Membrane-Plugin vorhanden | aktiv [T] | **Eigene restriktive Lizenz**: Echtzeitnutzung frei nur für Organisationen mit max. 50 Mitarbeitenden, unter 10.000 gleichzeitigen Zuschauern und max. 50 Maschinen. Bündeln in verteilte Apps nur mit kommerzieller Lizenz (ab 1.000 $/Monat) [V] | Architektonisch hochrelevant (wgpu-Compositing, Membrane-Kopplung), als Dependency lizenzrechtlich aber problematisch. | **Referenz** (Code nicht übernehmen) |
| **ffmpeg-next** | FFmpeg-Bindings | 9.1.0 (11.11.2026) [V] | WTFPL (FFmpeg: LGPL/GPL) | Software-Decode, Container, Codecs, wo Vulkan Video fehlt. | **Nutzen** (Fallback) |
| **rsmpeg** | Alternative FFmpeg-Bindings | 0.18.0 (24.08.2025) [V] | MIT | – | **Alternative** |
| **wgpu Video-Interop** | NV12/P010-Plane-Copies (v30), `create_texture_from_hal` mit Initial-State (v29, Zero-Copy-Import). Unreleased: `import_external_texture` im Web | [V] | MIT OR Apache-2.0 | Für den Import von HW-dekodierten Frames. | **Nutzen** |
| **nokhwa** | Kamera-Capture | 0.10.11 (15.05.2026) [V] | Apache-2.0 | Webcams und USB-Kameras. | **Nutzen** |
| **cpal** | Audio-I/O | 0.18.2 (16.08.2026) [V] | Apache-2.0 | Standard. | **Nutzen** |
| **Firewheel** | Audio-Graph-Engine „for games and other applications" | 0.14.0 (05.09.2026) [V] | MIT OR Apache-2.0 | Kandidat für die Audio-Island bzw. das Audio-Backend (Graph-basiert, Echtzeit-sicher) [Feature-Details U]. | **Nutzen / prüfen** |
| **fundsp** | DSP-Bibliothek mit Graph-Notation | 0.23.0 (07.01.2026) [V] | MIT OR Apache-2.0 | DSP-Node-Implementierungen. | **Nutzen** (Nodes) |
| **knyst** | Echtzeit-Audio-Graph | 0.5.1 (25.11.2024), ruhig [V] | MIT OR Apache-2.0 | – | **Referenz** |
| **symphonia** | Audio-Decoder in reinem Rust | 0.6.1 (13.08.2026) [V] | MPL-2.0 | Audio-Dateien. | **Nutzen** |
| **midir** | MIDI-I/O | 0.11.1 (10.10.2026) [V] | MIT | – | **Nutzen** |
| **rosc** | OSC | 0.11.4 (23.03.2025) [V] | MIT/Apache-2.0 | Klein und stabil. | **Nutzen** |
| **sacn** | sACN (E1.31) | 0.11.1 (04.01.2026) [V] | MIT OR Apache-2.0 | DMX über Netzwerk. | **Nutzen** |
| **artnet_protocol** | Art-Net | 0.4.4 (04.10.2025) [V] | MIT | Klein, gegebenenfalls forken. | **Nutzen** |
| **ltc** / **timecode-coder** | LTC-Decoding bzw. -Encoding | ltc 0.2.0 (2020), timecode-coder 0.3.0 (2022), beide tot [V] | BSD-3 / MIT | Unzureichend. | **Selbst bauen** (oder libltc portieren) |
| **dora-rs** | Verteilter Low-Latency-Datenfluss (Robotik), Zero-Copy Shared Memory | 1.1.0 (08.10.2026), 1.0 im Sept. 2026 [V] | Apache-2.0 | Referenz für Pipelines über Prozess- und Rechnergrenzen (Shared-Memory-Transport, Deklaration als Graph). | **Ideen** |

**Einschätzung.** Die Bausteine sind gut: GStreamer (inklusive NDI), grafton-ndi, gpu-video für HW-Decode direkt in wgpu, cpal/Firewheel/fundsp für Audio und die Show-Protokolle MIDI/OSC/sACN/Art-Net. Ein **Membrane-artiges Framework in reinem Rust** gibt es nicht, also Elemente/Bins/Pipelines als supervidierte Actors mit Demand-basierter Flow-Control (Auto-Demand) und Pad-Negotiation. Die `defpipeline`-Ebene bauen wir selbst als dünne Schicht über unsere Actors, mit GStreamer als „Element-Backend" für Decode und Capture. Smelter zeigt, wie wgpu-Compositing mit Membrane zusammenspielt, ist aber wegen der Lizenz nur Lektüre. LTC fehlt.

---

## 7. Node-Graph-Editoren & verwandte Systeme

| Name | Was es ist | Stand Nov 2026 | Lizenz | Passung | Empfehlung |
|---|---|---|---|---|---|
| **Graphite / Graphene** | Prozeduraler 2D-Editor mit Node-Graph-Kern | Alpha-4-Serie („latest-stable", Pre-Release, 04.02.2026), Desktop-Apps im RC, 27,1k Stars, aktiv [V] | Apache-2.0 [V] | Pipeline (laut Doku): Document-Network → `flatten` → Proto-Network → `BorrowTree` → Konstruktoren aus einer **Node-Registry**. Nodes sind Rust-Funktionen mit Makros, Werte laufen als `Box<dyn DynAny>`, generische Nodes brauchen in der Registry vorab gelistete konkrete Signaturen. Die Ausführung ist interpretiert mit Branch-Caching. JIT und Kompilierung zu Standalone-Programmen sind „future". GPU dient nur zum Rendern (Vello/WGSL), Nodes laufen auf der CPU. [T] | **Referenz / Ideen** (Registry, Caching, Grenzen von `dyn Any`) |
| **egui-snarl** | Node-Graph-Widget für egui (typisierte Node-Daten, `SnarlViewer`-Trait, beliebige UI in Pins, serde) | 0.12.0 (26.08.2026), aktiv [V] | MIT OR Apache-2.0 | Guter Startpunkt. Laut README aber **keine Groups, Regions oder Subgraphs**, und das Skalieren erzeugt Artefakte. VL-artige Regions müssten wir ergänzen. | **Ideen / Fork** (oder als Prototyp nutzen) |
| **egui_node_graph** | Älteres Node-Graph-Widget | **Alle Versionen auf crates.io am 14.08.2025 gelöscht (yanked)**, letztes Release 0.4.0 (2022) [V] | MIT | Tot. | **Meiden** |
| **egui_node_graph2** | Fork davon | 0.7.0 (03.11.2024), ruhig [V] | MIT | – | **Meiden** |
| **egui / bevy_egui** | Immediate-Mode-UI bzw. Bevy-Integration | egui 0.37.0 (15.10.2026), bevy_egui 0.43.1 (10.10.2026) [V] | MIT OR Apache-2.0 / MIT | UI-Basis wie geplant. | **Nutzen** |
| **nannou** | Creative-Coding-Framework | **0.20.0 (20.06.2026): kompletter Neubau als Bevy-Plugin** (Bevy 0.19, wgpu 29), neue Crates `nannou_video`, `nannou_webcam`, `nannou_midi`, Compute-API [V] | MIT OR Apache-2.0 | Zeigt, wie eine Creative-Coding-API auf Bevy sitzt. Die Video- und Webcam-Crates lohnen einen Blick. | **Referenz** (eventuell einzelne Crates nutzen) |
| **Bevy Editor** | Offizieller Editor | **Nicht veröffentlicht** (Stand 0.20). Vorhanden sind Feathers-Widgets, BSN, Transform-Gizmo und Infinite Grid. Geplant sind `.bsn`-Assets und ein Remote-Inspector [V] | MIT OR Apache-2.0 | Nicht darauf warten. Feathers und BSN beobachten. | **Referenz** |
| **rerun** | Logging, Visualisierung und Timeline-Viewer (egui + wgpu) | 0.42.0 (04.11.2026), sehr aktiv [V] | MIT OR Apache-2.0 | Architektur: Arrow-**Chunks**, Entity-Paths, mehrere **Timelines**, `re_chunk_store` (In-RAM-Store), Query-APIs, `.rrd`-Recordings als Message-Sequenz, gRPC-Transport, Blueprint-Datenmodell für Layout, Web-Viewer als WASM. Sehr nah an Showbook-Live-Ansichten und Recording/Replay mit Scrubbing. Als **eingebettetes Debug-Tool** direkt nutzbar. | **Ideen** (Architektur), **Nutzen** (Debug-Viewer) |
| **vello** | GPU-Compute-2D-Renderer | 0.12.0 (11.11.2026) [V] | Apache-2.0 OR MIT | Für 2D-Vektor-Nodes (Painting!) und eventuell ein hochwertiges Editor-Canvas. | **Nutzen** (2D-Nodes) |

**Einschätzung.** Graphite ist das relevanteste Rust-Nachbarprojekt. Es zeigt, wie weit man mit einem interpretierten `dyn Any`-Node-Runtime plus Registry kommt, und wo die Grenzen liegen: Generics erfordern vorab instanziierte Signaturen, und JIT oder Kompilierung sind seit Jahren „future". Das bestätigt unseren Ansatz mit eigener Sprache, HM und Monomorphisierung. Einen Editor mit VL-artigen Regions gibt es in egui nicht. egui-snarl ist eine solide Basis zum Forken. rerun ist die beste Vorlage für Timeline, Recording und Live-Datenansichten.

---

## 8. Notebook, REPL, Hot-Reload, Plugins

| Name | Was es ist | Stand Nov 2026 | Lizenz | Passung | Empfehlung |
|---|---|---|---|---|---|
| **subsecond** (Dioxus) | Runtime-Hotpatching von Rust über eine Jump-Table | 0.8.0-alpha.3 (16.10.2026) [V] | MIT OR Apache-2.0 | **Bevy hat seit 0.19 einen `HotPatchPlugin` in `bevy_app`**, der sich über `dioxus_devtools` mit der Dioxus-CLI verbindet und `HotPatched`-Messages auslöst (nicht im Web) [V]. Ideal für den Entwicklungs-Workflow von `#[node]`-Paketen. Für das Laden von Plugins im Showbetrieb ungeeignet, weil die dx-CLI und Build-Infrastruktur nötig sind. | **Nutzen** (Dev-Time) |
| **hot-lib-reloader** | Dylib-Reload | 0.8.2 (11.08.2025) [V] | MIT | Ein einfacher dylib-Ansatz, Referenz für unseren eigenen Plugin-Loader. | **Referenz** |
| **stabby** | Stabile ABI für Rust (auch Sum-Types) | 72.1.16 (20.07.2026) [V] | EPL-2.0 OR Apache-2.0 | Für **native Node-Pakete als dylib** mit stabiler Schnittstelle (zusammen mit `libloading`). Damit werden Compiler-Versionskopplung und Reload sicherer. | **Nutzen** |
| **wasmtime** | WASM-Runtime (Component Model) | 51.0.0 (20.11.2026) [V] | Apache-2.0 WITH LLVM-exception | Sandboxed CPU-Nodes oder Actors (Hot-Reload trivial, Isolation). Der GPU-Zugriff über die WASM-Grenze ist der Knackpunkt, deshalb nur für CPU-Logik. | **Nutzen** (optional, CPU-Plugins) |
| **extism** | Plugin-Framework auf WASM | 1.41.0 (09.10.2026) [V] | BSD-3-Clause | Bequemer als wasmtime pur, aber eine zusätzliche Schicht. | **Alternative** |
| **evcxr** | Rust-REPL und Jupyter-Kernel | 0.22.0 (18.08.2026) [V] | MIT OR Apache-2.0 | Referenz für REPL-State über Zellen hinweg. Für unsere Sprache nicht nötig, da wir einen eigenen Interpreter bzw. JIT haben. | **Referenz** |
| **jupyter-protocol** (runtimed) | Jupyter-Messaging-Strukturen | 2.0.2 (27.06.2026) [V] | BSD-3-Clause | Falls wir zusätzlich einen Jupyter-Kernel anbieten wollen (VS Code und JupyterLab kostenlos). | **Optional Nutzen** |
| **Livebook** (Elixir, extern) | Notebook, verbunden mit laufenden BEAM-Knoten; Kino-Widgets, Smart Cells | [U: Stand 2026 nicht geprüft] | Apache-2.0 [U] | **Direktes Vorbild für Showbook**: „attached runtime" an einen Cluster, reaktive Widgets und Smart Cells (UI erzeugt Code). | **Referenz** |

**Einschätzung.** Für Hot-Reload ergibt sich eine klare Dreiteilung. Im Entwicklungsalltag subsecond bzw. Bevys HotPatchPlugin. Im Showbetrieb versionierte dylibs mit stabby-ABI, State-Serialisierung und Swap an Tick-Grenzen. Für sandboxed, netzwerkfähige CPU-Plugins optional WASM (wasmtime). Ein Notebook, das an einen laufenden Rust-Cluster angebunden ist, gibt es nicht. Showbook bauen wir selbst, nach dem Vorbild Livebook plus rerun.

---

## 9. Bevy-Ökosystem

| Name | Was es ist | Stand Nov 2026 | Lizenz | Passung | Empfehlung |
|---|---|---|---|---|---|
| **Bevy** | Game-Engine | **0.20.1 (28.10.2026)**. 0.20.0 erschien am 08.10.2026, 0.19.0 am 19.06.2026 [V] | MIT OR Apache-2.0 | **0.19**: BSN (Szenen-Notation per `bsn!`), **Render Graph durch ECS-Schedules ersetzt** (Render-Passes sind Systeme in `Core3d`/`Core2d`), Partial Bindless, Solari-Verbesserungen, Render Recovery, HotPatchPlugin. **0.20**: Solari-Pathtracing jetzt auch auf macOS/Metal (ohne eingebauten Denoiser), DLSS-RR 4.5, ReSTIR standardmäßig aus, **WESL-Shader** (eigener WGSL-Dialekt entfernt), **Mesh Shaders** integriert in den Pipeline-Cache (Task/Mesh-Stage, nicht im Web, noch ohne StandardMaterial-Integration), BSN-Verbesserungen. [V] | **Nutzen** (Adapter, wie geplant) |
| **Meshlets** (Virtual Geometry) | GPU-getriebenes Rendering großer High-Poly-Meshes | In 0.20.1 weiterhin unter `bevy_pbr::experimental::meshlet`. Benötigt `TEXTURE_INT64_ATOMIC` u. a., läuft nur auf Vulkan und Metal, ohne MSAA, mit höherem Grundoverhead [V] | MIT OR Apache-2.0 | Als Node exponierbar, aber experimentell. | **Nutzen** (experimentell) |
| **Solari** | Echtzeit-Pathtracer von Bevy | in 0.20, siehe oben [V] | MIT OR Apache-2.0 | Als „Renderer-Node" im DAG nutzbar. Noch begrenzte Lichttypen (Directional, Emissive, Environment; Point/Spot/Rect geplant). | **Nutzen** |
| **bevy_hanabi** | GPU-Partikelsystem | 0.20.0 (01.11.2026) [V] | MIT OR Apache-2.0 | Hanabi baut aus einem Modifier- und Expression-Graphen WGSL zusammen [U: Details nicht geprüft]. Damit ist es ein Mini-Vorbild für unseren Graph-zu-WGSL-Compiler und kurzfristig als Partikel-Node nutzbar. | **Nutzen / Ideen** |
| **bevy_mod_scripting** | Lua/Rhai-Scripting | 0.24.0 (12.11.2026) [V] | MIT OR Apache-2.0 | Referenz für Reflection-Bindings. | **Referenz** |
| **lightyear / bevy_replicon** | Netcode | siehe Abschnitt 5 [V] | – | – | – |

**Einschätzung.** Bevy 0.19/0.20 kommt dem Projekt stark entgegen. Der Render Graph als ECS-Schedules macht es leichter, eigene, aus unserem Graph generierte Passes einzuhängen. WESL vereinheitlicht die Shader-Module, Mesh Shaders und Solari liefern Prioritäten aus dem Wunschzettel, Partial Bindless ist da. Die Bevy-Versionen bleiben aber eine Bruchquelle mit zwei Major-Releases pro Jahr. Deshalb ist es richtig, Bevy nur als Adapter zu behandeln und wgpu als Kern.

---

## 10. Ergänzende Bereiche (nicht in der Aufgabe gelistet)

| Name | Bereich | Stand | Lizenz | Notiz | Empfehlung |
|---|---|---|---|---|---|
| **chitchat / foca** | Membership/Presence | siehe Abschnitt 4 [V] | MIT / MPL-2.0 | Fehlte in der Liste, ist aber zentral für Presence und Failover-Erkennung. | **Nutzen** |
| **statime** | Zeit-Synchronisation (PTP) | 0.4.0 (2025) [V] | Apache-2.0 OR MIT | Viewer-Frame-Sync. | **Ideen** |
| **mergiraf / tree-sitter** | Git-Merge-/Diff-Treiber | siehe Abschnitt 2 [V] | GPL-3.0 / MIT | Kurzer Weg zum strukturellen Merge. | **Nutzen (extern)** |
| **Hydro, dora-rs** | Verteilte Datenflusssysteme in Rust | siehe Abschnitte 5 und 6 [V] | Apache-2.0 | Sprach- und Runtime-Referenzen für GALS. | **Referenz** |
| **erl_dist** | BEAM-Interop | siehe Abschnitt 4 [V] | MIT | Für das spätere BEAM-Backend. | **Ideen** |

---

## Die 10 wichtigsten Funde

1. **wgpu 30 + naga 30**: Mesh Shaders (DX12, Metal, Vulkan), RT-Pipelines und Ray Queries, Binding Arrays inklusive Metal-Buffer-Arrays, Cooperative Matrix, NV12/P010. Der Kern ist für unsere GPU-Prioritäten 2026 tragfähig. Experimentelle Features sind sauber gegated, und naga-IR kann direkt als Compiler-Ziel dienen.
2. **WESL (wesl-rs) als De-facto-Standard**: Bevy 0.20 hat komplett auf WESL umgestellt, Lygia liefert WESL-Module, Cargo-Shader-Packages funktionieren. Unser Compiler sollte WESL-Module erzeugen und einbinden. Damit sind Lygia und Bevy-Shader direkt als Nodes nutzbar.
3. **salsa + rowan + logos + ena + tower-lsp-server**: Der komplette inkrementelle, fehlertolerante Frontend-Stack von rust-analyzer ist aktiv gepflegt (salsa 0.28.6 vom 22.11.2026). So bleibt die Eigenleistung auf den Typchecker begrenzt.
4. **ractor**: die OTP-nächste Rust-Bibliothek (gen_server, Links, Monitors, Registry, `pg`), produktiv bei Meta. Gute Basis bzw. Semantikvorlage für `defactor`. ractor_cluster ist eine Vorlage für das Distributionsprotokoll, aber nicht produktionsreif.
5. **chitchat (oder foca)**: Gossip-Membership mit replizierten Key-Value-States pro Knoten, ein fast fertiges Presence- und Failure-Detection-Fundament für die Rollen server/viewer/editor/sensor.
6. **openraft 0.10 + quinn (+ iroh 1.x)**: Raft ist nach Jahren der Alpha jetzt stabil (Nov. 2026) und passt für Leader-Wahl und Standby. quinn liefert Reliable Streams und Datagrams im LAN, iroh 1.x Verbindungen über NAT und WAN.
7. **gpu-video (Vulkan Video → wgpu) + grafton-ndi 1.0 + gstreamer-rs**: HW-Video-Decode direkt in wgpu-Texturen und NDI 6 in Rust. Damit steht die Medienseite der Pipelines. Achtung: Smelter (gleicher Hersteller) hat eine restriktive Lizenz, gpu-video ist dagegen MIT.
8. **Graphite/Graphene (+ Glicol)**: das nächstverwandte Rust-Node-System. Es zeigt die Grenzen eines `dyn Any`-Interpreters mit vorab registrierten Generics und bestätigt damit unseren Ansatz mit HM und Monomorphisierung. Glicol liefert die LCS-basierte, glitchfreie Live-Änderung laufender Graphen.
9. **rerun**: Arrow-Chunks, mehrere Timelines, Chunk-Store, `.rrd`-Recordings, Blueprint-Layout, egui+wgpu-Viewer inklusive WASM. Die beste Architekturvorlage für Showbook-Live-Ansichten, Recording/Replay und Timeline-Scrubbing, als Debug-Viewer sofort nutzbar.
10. **Bevy 0.19/0.20 (Render Graph als Schedules, Mesh Shaders, Solari auch auf Metal, HotPatchPlugin) + subsecond + stabby**: Integration eigener Passes und Hot-Reload von Rust-Nodes sind deutlich einfacher geworden. Für den Showbetrieb kommen dylibs mit stabby-ABI dazu.

Weitere wichtige Funde: **Loro** (CRDT für kollaborative Patches), **typechecker-zoo** (Rust-Referenz für HM, Typklassen und Rows), **Burn-Fusion** (fuse-on-read/write als Fusion-Vorlage), **Cranelift ægraph** (Optimierer-Vorlage), **erl_dist/Rustler** (BEAM-Brücken), **Steel** (Makro-Expander).

---

## Lücken: Was wir selbst bauen müssen

1. **Graph → WGSL/naga-Compiler mit Kernel-Fusion für allgemeine Creative-Coding-Datenflüsse** (Felder, Partikel, Bilder, Geometrie, Spreads mit Modulo-Lifting). Was existiert, ist tensorzentriert (Burn/CubeCL, luminal) oder ein Mini-Spezialfall (Hanabi).
2. **Typchecker mit HM, Typklassen, Row-Types, Monomorphisierung, inkrementell auf salsa, mit Diagnostics als Fix-Deltas.** Es gibt nur Referenzen (typechecker-zoo, Gleam, gluon, rustc), keine Bibliothek.
3. **Hash-Consing-IR mit Rewrite-Regeln beim Einfügen** (ægraph-artig) sowie eine kleine Regel-DSL. Cranelift dient als Lektüre, nicht als Dependency.
4. **GALS-Laufzeit: deterministische Islands mit festem Takt als Replicated State Machine.** Dazu gehören Tick-Log-Streaming, Snapshots für Late Join, Recording/Replay, Interpolation auf Viewern und Desync-Checksummen. GGRS, lightyear und openraft liefern nur Teile.
5. **Verteilte OTP-Semantik**: Links und Monitors über Knotengrenzen, verteilte Supervision, globale Registry mit Konfliktauflösung, PubSub-Topics, Presence (CRDT über chitchat), Failover-fähige Rollen. ractor deckt das lokal ab, verteilt fehlt das meiste.
6. **Membrane-artige Pipeline-Ebene in Rust** mit Demand-basierter Back-Pressure, Pads und Caps sowie supervidierten Elementen. GStreamer dient nur als Element-Backend.
7. **Node-Editor mit VL-Regions** (for-each, if/match, repeat, loop) auf egui, mit Top-down-Fluss, Auto-Layout und der Kopplung von Graph und Text über sichtbare Node-IDs. Gegebenenfalls als Fork von egui-snarl.
8. **Hot-Swap von GPU-State** (Buffer- und Texture-Migration bei geänderten Layouts, Swap an Tick-Grenzen) und von Process-Node-State bei Codeänderungen, also Glicol-Prinzip plus VL-Prinzip auf der GPU.
9. **Kanonisches Text-Format, Delta/Edit-Format, Undo, git-Merge-Treiber.** Für Merge gibt es eine Abkürzung über eine tree-sitter-Grammatik plus mergiraf (extern, GPL).
10. **Showbook**: Notebook, das an einen laufenden Cluster angebunden ist, mit Live-Ansichten, Controls und LLM-Zellen. Vorbilder sind Livebook und rerun, eine Rust-Lösung gibt es nicht.
11. **Kleinkram ohne brauchbare Crates**: LTC-Timecode (Decode/Encode), eventuell Genlock und Frame-Sync über PTP auf Basis von statime.

---

## Konzeptionell nächstverwandte Projekte (auch außerhalb von Rust)

| Projekt | Was es ist | Was wir lernen |
|---|---|---|
| **vvvv gamma / VL** | Visuelle .NET-Sprache mit Regions, Process-Nodes und Live-Kompilierung | Regions als stärkstes Feature, die Trennung von Operation und Process, Live-Kompilierung mit State-Erhalt. Unsere Referenz für Editor-UX und Semantik. |
| **Elixir/OTP + Livebook + Membrane + Phoenix (PubSub/Presence)** [U: Stand 2026 nicht geprüft] | BEAM-Ökosystem | Fast eins zu eins unsere Ebenen 2 und 3 plus Showbook. Supervision-Bäume, Presence als CRDT, Membranes Demand-basierte Flow-Control, Livebooks attached runtime und Smart Cells. |
| **Croquet / Multisynq** [U: Stand 2026 nicht geprüft] | Replizierte, deterministische Berechnung über einen „Reflector", der nur zeitgestempelte Events verteilt (in älteren Croquet-Versionen hießen die replizierten Einheiten *Islands*) | Genau unsere Island-Ebene: Determinismus statt State-Replikation, Reflector als Taktgeber, Late Join über Snapshots, Trennung von Model (repliziert) und View (lokal, interpoliert). |
| **Graphite / Graphene** (Rust) | Node-Runtime für 2D | Registry, Caching und Proto-Network-Pipeline. Lehre: ohne echten Typchecker und Monomorphisierung bleiben Generics und Kompilierung Baustellen. |
| **Extempore** [U] | Scheme plus typisiertes, LLVM-kompiliertes xtlang für Live-Coding (Audio/Grafik) | Das nächste Vorbild für eine *typisierte, kompilierte Lisp-Sprache für Live-Performance*, inklusive Hot-Swap kompilierter Funktionen zur Laufzeit. |
| **Glicol** (Rust) | Graph-Live-Coding für Audio | LCS-Diff zwischen alter und neuer Graphversion, glitchfreies Update, Weiterlaufen bei Fehlern. |
| **Enso** [U: Status 2026 nicht geprüft] | Sprache mit gleichwertiger Graph- und Textdarstellung | Die Dualität Graph und Text mit stabilen IDs. Lehre: Layout-Metadaten getrennt vom kanonischen Text halten. |
| **Unison** [U] | Content-addressed Code | Stabile Identitäten statt Namen machen Refactoring, Merge und Verteilung von Code robust. Relevant für sichtbare Node-IDs und das Code-Shipping im Cluster. |
| **Hazel** [U] | Strukturierter Editor mit typisierten Holes | Fehlertolerante Typisierung unvollständiger Programme: jeder Editierzustand hat eine Bedeutung, passend zur Modulo-/No-Exception-Philosophie. |
| **Halide / Futhark** [U] | Algorithmus/Schedule-Trennung bzw. Fusion für GPU-Arrays | Fusion- und Scheduling-Strategien für den Graph-zu-Kernel-Compiler. |
| **Gleam** (Compiler in Rust) | Typisierte BEAM-Sprache | HM in Rust produktiv mit LSP, BEAM-Codegen (seit 1.19 nicht mehr über Erlang-Quelltext). Vorlage für das spätere BEAM-Backend. |
| **rerun** (Rust) | Multimodaler Timeline-Viewer | Datenmodell für Live-Ansichten, Recording/Replay und Scrubbing über mehrere Timelines (Tick, Wall-Clock, Frame). |
| **Hydro** (Rust) | Verteilte Datenfluss-Sprache | Sprachintegrierte Verteilung (Placement, Lattices) als akademische Referenz für das GALS-Sprachdesign. |
| **TouchDesigner / Notch** | Industrie-Standards für Medien-Live-Systeme | Feature-Erwartungen (TOP/CHOP/SOP-Domänen, Perform-Mode, Timecode). Abgrenzung: Verteilung und Nebenläufigkeit sind dort angeflanscht. |

---

## Quellen (abgerufen am 23.11.2026)

- crates.io-API pro Crate: `https://crates.io/api/v1/crates/<name>` für alle mit [V] markierten Versionen, Daten und Lizenzen (wgpu, naga, wesl, naga_oil, spirv-std, cubecl, burn, luminal, krnl, shader-slang, salsa, rowan, cstree, chumsky, logos, tree-sitter, ariadne, miette, codespan-reporting, tower-lsp-server, ena, polytype, chalk-solve, egg, egglog, cranelift-codegen, cranelift-isle, hashconsing, topiary-core, mergiraf, steel-core, ketos, rune, rhai, gluon, koto, glicol, lexpr, bevy_mod_scripting, ractor, ractor_cluster, kameo, actix, coerce, xtra, bastion, elfo, lunatic, rustler, erl_dist, chitchat, foca, openraft, iroh, quinn, zenoh, libp2p, ggrs, backroll, lightyear, bevy_replicon, naia-shared, matchbox_socket, automerge, yrs, loro, statime, dfir_rs, dora-node-api, gstreamer, gst-plugin-ndi, ffmpeg-next, rsmpeg, grafton-ndi, vk-video, gpu-video, cpal, fundsp, firewheel, knyst, symphonia, midir, rosc, sacn, artnet_protocol, ltc, timecode-coder, nokhwa, egui, bevy_egui, egui-snarl, egui_node_graph, egui_node_graph2, nannou, rerun, vello, bevy, bevy_hanabi, evcxr, subsecond, hot-lib-reloader, wasmtime, extism, stabby, jupyter-protocol)
- wgpu-Changelog: https://raw.githubusercontent.com/gfx-rs/wgpu/trunk/CHANGELOG.md
- Bevy 0.20: https://bevy.org/news/bevy-0-20/ ; Bevy 0.19: https://bevy.org/news/bevy-0-19/
- Bevy HotPatchPlugin: https://docs.rs/crate/bevy_app/0.19.0/source/src/hotpatch.rs
- Bevy Meshlets (0.20.1): https://docs.rs/bevy_pbr/latest/src/bevy_pbr/meshlet/mod.rs.html
- wesl-rs README: https://raw.githubusercontent.com/wgsl-tooling-wg/wesl-rs/main/README.md
- Lygia WESL: https://cdn.jsdelivr.net/npm/lygia@1.4.1/README_WESL.md
- CubeCL README: https://raw.githubusercontent.com/tracel-ai/cubecl/main/README.md
- Burn Kernel Fusion: https://burn.dev/books/burn/performance/good-practices/kernel-fusion.html
- luminal README und GitHub-API: https://raw.githubusercontent.com/luminal-ai/luminal/main/README.md
- rust-gpu README: https://raw.githubusercontent.com/Rust-GPU/rust-gpu/main/README.md
- chalk (Sunset-Hinweis): https://github.com/rust-lang/chalk
- typechecker-zoo: https://sdiehl.github.io/typechecker-zoo/
- Gleam News: https://gleam.run/news/
- Steel README: https://raw.githubusercontent.com/mattwparas/steel/master/README.md ; Helix-PR: https://github.com/helix-editor/helix/pull/8675
- Glicol README und GitHub-API: https://raw.githubusercontent.com/chaosprint/glicol/main/README.md
- ractor README: https://raw.githubusercontent.com/slawlor/ractor/main/README.md
- kameo README und Doku: https://raw.githubusercontent.com/tqwewe/kameo/main/README.md , https://docs.rs/kameo/latest/kameo/
- Firefly (archiviert): https://github.com/GetFirefly/firefly
- bastion (GitHub-API): https://api.github.com/repos/bastion-rs/bastion
- lunatic-Changelog: https://raw.githubusercontent.com/lunatic-solutions/lunatic/main/CHANGELOG.md
- lightyear README: https://raw.githubusercontent.com/cBournhonesque/lightyear/main/README.md
- Smelter README und LICENSE: https://raw.githubusercontent.com/software-mansion/smelter/master/README.md , https://raw.githubusercontent.com/software-mansion/smelter/master/LICENSE
- Graphite: https://github.com/GraphiteEditor/Graphite , https://github.com/GraphiteEditor/Graphite/releases , https://graphite.art/ , https://www.graphite.art/volunteer/guide/graphene , https://github.com/GraphiteEditor/Graphite/blob/master/node-graph/README.md
- egui-snarl README: https://raw.githubusercontent.com/zakarumych/egui-snarl/main/README.md
- nannou-Changelog: https://guide.nannou.cc/changelog
- rerun ARCHITECTURE.md: https://raw.githubusercontent.com/rerun-io/rerun/main/ARCHITECTURE.md
- Roc Rust→Zig (Suchtreffer, nicht im Detail gelesen): https://weeklyrust.substack.com/p/why-roc-is-moving-away-from-rust

## Offene Prüfpunkte vor Entscheidungen

- quinn-Datagram-API und iroh-Protokolle (Gossip) im Detail prüfen.
- openraft 0.10: Learner- und Membership-API prüfen.
- kameo: Links und Monitors prüfen (in der Doku-Startseite nicht erwähnt).
- Loro: Status des Movable-Tree-CRDT prüfen.
- Firewheel: Echtzeit-Garantien und Bevy-Integration (bevy_seedling) prüfen.
- gpu-video: Plattformabdeckung (Vulkan-only?) und Codec-Liste prüfen.
- bevy_hanabi: Expression-Graph-zu-WGSL-Mechanik im Code lesen.
- Cranelift-ægraph: Design-Doku und den RFC von Chris Fallin lesen.
- Lizenzen von Gleam, Firefly und difftastic gegenprüfen.
- Aktuellen Stand von Extempore, Enso, Croquet/Multisynq und Livebook prüfen.
