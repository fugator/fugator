#!/usr/bin/env python3
"""spec.py: load the Fuga specification from the notes of the vault and check it.

The vault (docs/) is the source. A note is a Markdown file with properties in its
front matter. The property `type` says what kind of note it is:

    chapter     a map: prose, scaffolding code and, in reading order, embeds (![[LET-02]])
                of the notes that belong to it; `needs` links the chapters whose names it uses
    rule        one rule in one file: the wording as a quote, then examples and code;
                `status` is proposed (the wording stands in decided text, the note waits for Johannes),
                decided, interpretation (no decided text says it) or dropped
    question    something the text does not answer; the model stops there
    guarantee   a statement about all programs or runs, with `assumptions` and `grade`
    assumption  a statement about the world outside the rules
    decision    a decision record; `status` is draft, proposed, decided, rejected or superseded;
                while it is draft or proposed it may carry changed code and its examples (--with);
                once decided it carries a `seal` over its text; a typo or a wrong reference in that
                text is corrected by entries under `errata`, outside the seal (ADR-0044)
    term, page  further notes; only their properties and links are checked

Fenced blocks in chapters and in the notes a chapter embeds:

    ```python   model code; a chapter and the notes it embeds form one module, each
                file compiled under its own name and with its own line numbers
    ```pycon    a Python session, run as a doctest
    ```fuga     a Fuga program; the info string says what is expected:
                clean (no finding), finding=CODE[@LINE][,CODE…], value=V[,V] (one per tick,
                _ for a tick without a value, ADR-0126), unfinished=LINE[,LINE…] (each hole and
                each missing case of the program; without it the program must have none, ADR-0126),
                open=ID (the model must answer "not determined" with this question; beside an error
                under finding= the checker must stop there too, for such a program does not run, ADR-0110),
                ticks=N (how long to run when value does not say it),
                size=BxH (the size of the device main writes to, ADR-0062)
    ```small    patterns of small programs the chapter hands to the drivers, one per line;
                {} stands for an expression
    ```small top
                a definition the drivers put on the top level before the expression, in the first
                line; the lines after it are patterns only that expression uses
    ```small N, ```small top N
                the same, but the drivers use its patterns only in programs of at most N nodes;
                small stands right after the backticks and a space after it: a block whose first word
                after the backticks begins with small, in capitals or not, and that is not read as a
                block of the language small, such as ```small5 or ``` small 5, is reported (ADR-0066)

A box `> [!missing] word` in a chapter names a part of the language the model does not
contain yet; what follows it, up to the next box, embed or heading, belongs to it.

    python model/spec.py check    [--vault DIR] [--with NOTE ...] [--sources DIR] [--no-drivers] [--no-examples]
                                  [--examples-in NOTE ...] [-v]
                                  --no-examples runs neither the examples nor the count of the lines they reach; the
                                  self-test uses it where a copy has the model code and examples of one it ran (ADR-0102)
                                  --examples-in NOTE, once for each note, runs only the examples of these notes, in
                                  seconds, and does not count which lines they reach (ADR-0185)
                                  --share FILE, once for each of the N files `share` wrote, takes what the drivers
                                  spread over the cores from there; exit code 2 where one is missing or what the
                                  drivers read has changed since (ADR-0142)
    python model/spec.py share K/N [--vault DIR]        the K-th of N shares of what the drivers spread over the cores,
                                  as JSON on standard output, so that N computers work on it at once (ADR-0142)
    python model/spec.py queue    [--vault DIR]         what waits for a decision
    python model/spec.py register [--vault DIR]         every rule, question, guarantee and assumption
    python model/spec.py sources  [--vault DIR] [--sources DIR]
    python model/spec.py seal     [--vault DIR] NOTE    the seal over the text of a decision
    python model/spec.py vendor   [--vault DIR]         record the sums of the skills taken from others
    python model/spec.py run      [--vault DIR] [--ticks N] [--with NOTE ...] PROGRAM
                                  what checker and model say to one program; PROGRAM is a file,
                                  `-` for standard input, or the program text itself
    python model/spec.py gaps     [--vault DIR] [--sources DIR]   what the specification still lacks
    python model/spec.py risk     --base REF [--vault DIR] [--no-verdicts]
                                  the class of a change (A, B or C) against a git ref or a folder:
                                  what it touches that is decided, and which verdicts it changes
    python model/spec.py unchanged --base REF [--vault DIR]
                                  whether what the drivers, mutation.py and the verdicts of risk read is
                                  the same as at a git ref or a folder; exit code 0 if it is (ADR-0101)

Run from the repository root. Standard library only; Python 3.11 or newer, CPython or PyPy.
Nothing is written to disk.
"""
import sys

sys.dont_write_bytecode = True

import _thread        # noqa: E402
import ast            # noqa: E402
import contextlib     # noqa: E402
import dis            # noqa: E402
import doctest        # noqa: E402
import functools      # noqa: E402
import hashlib        # noqa: E402
import io             # noqa: E402
import json           # noqa: E402
import multiprocessing    # noqa: E402
import os             # noqa: E402
import re             # noqa: E402
import runpy          # noqa: E402
import signal         # noqa: E402
import subprocess     # noqa: E402
import tarfile        # noqa: E402
import tempfile       # noqa: E402
import threading      # noqa: E402
import time           # noqa: E402
import types          # noqa: E402
from concurrent.futures import ProcessPoolExecutor    # noqa: E402
from dataclasses import dataclass, field    # noqa: E402
from pathlib import Path                    # noqa: E402
try:
    import resource                         # noqa: E402
except ImportError:                         # Windows has none
    resource = None

ROOM = 255 * 2**20                          # bytes of stack for 1000 calls of a program inside each other (PURE-59; with_room); Python takes less than 256 MiB on Windows
if resource:                                # PyPy gives no thread more than the limit of the process, as it is when the next line runs
    most = resource.getrlimit(resource.RLIMIT_STACK)[1]
    resource.setrlimit(resource.RLIMIT_STACK, (ROOM if most == resource.RLIM_INFINITY else min(ROOM, most), most))
sys.setrecursionlimit(50_000)               # the model needs a dozen calls of Python and more for one of a program
PYPY = sys.implementation.name == 'pypy'    # it takes the limit for 768 bytes of stack each, and on Windows ends at some 2900 calls whatever the limit (ADR-0187)
COUNTS = hasattr(sys, 'monitoring')         # whether the lines that the examples reach can be counted (traced)

LEFT_OUT = ('brainstorming', 'research', '_templates', '.obsidian', '.trash')
KINDS = {'rule': 'rules', 'interpretation': 'interpretations', 'guarantee': 'guarantees', 'assumption': 'assumptions',
         'open': 'open questions', 'answered': 'answered questions', 'missing': 'missing parts'}
BOX = re.compile(r'^> \[!missing\]\s+(\S+)\s*(.*)$')
FENCE = re.compile(r'^```(\w*)[ \t]*(.*)$')
EMBED = re.compile(r'^!\[\[([^\]|#]+)(#[^\]|]*)?\]\]\s*$')
LINK = re.compile(r'\[\[([^\]|#]+)(?:#[^\]|]*)?(?:\|[^\]]*)?\]\]')
SHAPES = {'rule': r'[A-Z]+-\d\d', 'question': r'NR-[1-9]?\d\d', 'guarantee': r'ZS-\d\d', 'assumption': r'AN-\d\d', 'decision': r'ADR-\d{4}'}
STATUS = {'rule': ('proposed', 'decided', 'interpretation', 'dropped'), 'question': ('open', 'answered'),
          'guarantee': ('proposed', 'decided'), 'assumption': ('proposed', 'decided'),
          'decision': ('draft', 'proposed', 'decided', 'rejected', 'superseded'), 'chapter': ('draft', 'accepted')}
NEEDED = {'chapter': ('title', 'status', 'needs'), 'rule': ('id', 'title', 'status'), 'question': ('id', 'title', 'status'),
          'guarantee': ('id', 'title', 'status', 'assumptions', 'grade'), 'assumption': ('id', 'title', 'status'),
          'decision': ('id', 'title', 'status', 'date', 'area'), 'term': ('in_code',), 'page': ('title',)}
HOMED = ('rule', 'question', 'guarantee', 'assumption')       # embedded by one chapter, and lying in its folder
WAITING = ('proposed', 'interpretation', 'open')              # a status that waits for a decision
SEALED = ('decided', 'rejected', 'superseded')                # a decision whose text no longer changes
CORPUS = ('korpus', 'probe/v2/neu')                          # the folders of the corpus under brainstorming/ (ADR-0010 sentence 3)
EXPECTS = re.compile(r'^(\S+) (?:none|(E-[A-Z]+-\d+)@([1-9]\d*)) \[\[([^\]|#\s]+)\]\]$')   # an entry under expects (ADR-0037 sentence 2)
COVERS = re.compile(r'^kern (\d+(?:\.\d+)?) Nr\. ([1-9]\d*)((?: \[\[[^\]|#\s]+\]\])+)$')   # an entry under covers (ADR-0078 sentence 1) or outside (ADR-0106 W1)
CARRIERS = ('rule', 'guarantee', 'assumption')                 # what may carry a sentence of kern.md (ADR-0078 sentence 3)
ERRATUM = re.compile(r'^(\d{4}-\d\d-\d\d), (.+?): statt „(.+?)“ lies „(.*)“$')   # an entry under errata (ADR-0044 sentence 2)
ALLOWED_IMPORTS = {'dataclasses', 'typing', 'math', 'struct', 'itertools', 'functools'}
REFERENCES = {'open_question': ('open', 0), 'not_modelled': ('missing', 0), 'leave_open': (None, 1),
              'rule': ('rule', 0), 'guarantee': ('guarantee', 0)}
ATTRIBUTES = {'clean', 'finding', 'value', 'effects', 'open', 'ticks', 'size', 'unfinished'}
SIZE = re.compile(r'([1-9][0-9]*)x([1-9][0-9]*)')      # size=BxH: the size of the device main writes to (ADR-0062)
COMMANDS = ('check', 'queue', 'register', 'sources', 'seal', 'run', 'gaps', 'risk', 'verdicts', 'vendor', 'unchanged')

# ---- what a change may touch: the classes of `risk` ---------------------------------------------------------
TRACKED = ('docs', 'model', 'engine', 'spikes', '.claude', '.github', 'AGENTS.md', 'CLAUDE.md', 'README.md', 'THIRD-PARTY.md', '.gitattributes',
           '.gitignore')
HISTORY = ('docs/brainstorming/', 'docs/research/')            # never removed
PACKAGES = 'docs/brainstorming/packages/'                      # the documents of topic packages: on main they only grow at their end (ADR-0043)
JUDGE = ('model/', '.claude/', '.github/', 'AGENTS.md', 'CLAUDE.md', 'README.md', 'THIRD-PARTY.md', '.gitattributes', '.gitignore',
         'docs/conventions.md', 'docs/index.md', 'docs/_views/', 'docs/_templates/')    # class B
OWNED = ('docs/product/', 'docs/glossary/')                    # class C: what the product is for, and its words
ENGINE = 'engine/'                                             # the engine, judged by the model (ADR-0060)
COMPARISON = 'engine/conformance/'                             # its comparison with the model (ADR-0060 sentence 1)
STOPS = 'engine/conformance/stops.txt'                         # the list of its reasons to stop, one line each (ADR-0054 sentence 6)
ENGINE_CODE = {'src', 'tests', 'benches', 'examples'}          # the folders where Cargo looks for the Rust code of a crate
SPIKES = 'spikes/'                                             # the spikes, not judged by the model (ADR-0084, ADR-0087)
BUILT = {('engine', 'target'), ('spikes', 'target')}           # what Cargo builds: risk does not see it, as git does not
FINAL = ('decided', 'rejected', 'superseded', 'answered', 'accepted', 'dropped')    # a status only Johannes gives
ORDER = ('A', 'B', 'C', 'STOP')


@dataclass
class Block:
    lang: str
    attrs: str
    line: int             # line of the first content line (1-based)
    text: str
    note: object
    owner: object = None  # the Entry this block belongs to, or None (scaffolding)

    def want(self):
        return dict(a.partition('=')[::2] for a in self.attrs.split())


@dataclass
class Entry:
    kind: str             # rule | interpretation | guarantee | assumption | open | missing
    ident: str
    title: str
    line: int
    note: object
    wording: str = ''
    blocks: list = field(default_factory=list)

    def get(self, key):
        return self.note.meta.get(key) if self.kind != 'missing' else None


@dataclass
class Note:
    path: Path
    name: str
    meta: dict
    lines: list
    start: int = 0                                 # index of the line that closes the front matter
    blocks: list = field(default_factory=list)
    boxes: list = field(default_factory=list)      # the [!missing] boxes in this note
    embeds: list = field(default_factory=list)     # (line, name of the embedded note)
    links: list = field(default_factory=list)      # (line, name of the linked note or file)
    wording: str = ''
    entry: object = None                           # for rule, question, guarantee, assumption
    home: object = None                            # the chapter that embeds this note
    module: object = None                          # for chapters and decisions loaded with --with

    @property
    def type(self):
        return self.meta.get('type', '')

    @property
    def status(self):
        return self.meta.get('status', '')


# ---- reading a note ---------------------------------------------------------------------

def unquote(value):
    value = value.strip()
    if len(value) >= 2 and value[0] == value[-1] and value[0] in '"\'':
        value = value[1:-1]
        return value.replace('\\"', '"').replace('\\\\', '\\') if '\\' in value else value
    return value


def parse_meta(lines):
    """Front matter as Obsidian writes it: 'key: value', inline lists [a, b] and lists of '- item' lines."""
    meta, end, key = {}, 0, None
    if not lines or lines[0].strip() != '---':
        return meta, 0
    for end in range(1, len(lines)):
        line = lines[end]
        if line.strip() == '---':
            break
        item = re.match(r'^\s+-\s+(.*)$', line)
        if item and key is not None:
            if not isinstance(meta[key], list):
                meta[key] = []
            meta[key].append(unquote(item.group(1)))
            continue
        pair = re.match(r'^([A-Za-z_][\w-]*):\s*(.*)$', line)
        if pair:
            key, value = pair.group(1), pair.group(2).strip()
            if value.startswith('[') and value.endswith(']') and not value.startswith('[['):
                meta[key] = [unquote(v) for v in value[1:-1].split(',') if v.strip()]
            else:
                meta[key] = unquote(value)
    return meta, end


def small_shape(block):
    """What the words after `small` say: (marked top, the number of nodes or None); None where a word is neither
    `top`, first, nor a number of nodes, last (ADR-0061)."""
    words = block.attrs.split()
    top = words[:1] == ['top']
    number = words[1:] if top else words
    if len(number) > 1 or (number and not re.fullmatch('[1-9][0-9]*', number[0])):
        return None
    return top, int(number[0]) if number else None


def kind_of(note):
    if note.type == 'rule':
        return 'interpretation' if note.status == 'interpretation' else 'rule'
    return {'question': 'open', 'guarantee': 'guarantee', 'assumption': 'assumption'}.get(note.type)


def parse_note(path, text=None):
    lines = (path.read_text(encoding='utf-8') if text is None else text).split('\n')
    meta, start = parse_meta(lines)
    note = Note(path, path.stem, meta, lines, start)
    if kind_of(note):
        note.entry = Entry(kind_of(note), meta.get('id', note.name), meta.get('title', ''), 1, note)
    for n in range(1, start):                            # links in the properties
        note.links += [(n + 1, m.group(1).strip()) for m in LINK.finditer(lines[n])]
    owner, quote, i = note.entry, [], start + 1 if start else 0
    while i < len(lines):
        line = lines[i]
        m = FENCE.match(line)
        if m:
            j = i + 1
            while j < len(lines) and lines[j].strip() != '```':
                j += 1
            block = Block(m.group(1), m.group(2).strip(), i + 2, '\n'.join(lines[i + 1:j]), note, owner)
            note.blocks.append(block)
            if owner is not None:
                owner.blocks.append(block)
            i = j + 1
            continue
        embed = EMBED.match(line)
        if embed:
            target = embed.group(1).strip()
            if '.' not in target:                        # a note; ![[x.base]] and pictures are only links
                note.embeds.append((i + 1, target))
            owner = note.entry
        note.links += [(i + 1, m.group(1).strip()) for m in LINK.finditer(re.sub(r'`[^`]*`', '', line))]    # not inside `code`
        if line.startswith('#'):
            owner = note.entry
        box = BOX.match(line)
        if box:
            owner = Entry('missing', box.group(1), box.group(2).strip(), i + 1, note)
            note.boxes.append(owner)
            i += 1
            while i < len(lines) and lines[i].startswith('>'):
                owner.wording = (owner.wording + ' ' + lines[i][1:].strip()).strip()
                i += 1
            continue
        if line.startswith('>') and not note.wording and not line.startswith('> [!'):
            while i < len(lines) and lines[i].startswith('>'):
                quote.append(lines[i][1:].strip())
                i += 1
            note.wording = ' '.join(q for q in quote if q)
            continue
        i += 1
    if note.entry is not None:
        note.entry.wording = note.wording
    return note


def python_tree(note):
    """The python blocks of a note as one syntax tree, with the line numbers of the note."""
    out = [''] * len(note.lines)
    for b in note.blocks:
        if b.lang == 'python':
            for k, text in enumerate(b.text.split('\n')):
                out[b.line - 1 + k] = text
    return ast.parse('\n'.join(out), str(note.path))


def listed(value):
    """A property as a list of its values."""
    return value if isinstance(value, list) else [value] if value else []


def links_of(value):
    """The names of the notes a property links to."""
    return [m.group(1).strip() for v in listed(value) for m in LINK.finditer(str(v))]


def by_number(name):
    """A key that orders the numbers in a name by their value: NR-100 after NR-99 (ADR-0095 sentence 3)."""
    return [int(part) if i % 2 else part for i, part in enumerate(re.split(r'([0-9]+)', name))]


def sections(note):
    """(the text of a heading, that text and the text below it up to the next heading) for each heading outside a block."""
    out, block = [], False
    for line in note.lines[note.start + 1:]:
        if block or FENCE.match(line):
            block = not (block and line.strip() == '```')
        elif line.startswith('#'):
            title = line.lstrip('#').strip()
            out.append((title, [title]))
            continue
        if out:
            out[-1][1].append(line)
    return [(title, '\n'.join(lines)) for title, lines in out]


def errata_problems(note):
    """ADR-0044 sentences 2 and 6: (line, problem) for each entry under errata that is wrong."""
    out, items, inside = [], [], False
    for n in range(1, note.start):
        line = note.lines[n]
        pair = re.match(r'^([A-Za-z_][\w-]*):\s*(.*)$', line)
        if pair:
            inside = pair.group(1) == 'errata'
            if inside and pair.group(2).strip() not in ('', '[]'):
                out.append((n + 1, 'errata stand as a list with one entry per line (ADR-0044 sentence 2)'))
            continue
        item = re.match(r'^\s+-\s+(.*?)\s*$', line)
        if inside and item:
            items.append((n + 1, item.group(1)))
        elif inside and line.strip():
            out.append((n + 1, f'errata: the line {line.strip()} is no indented entry of the list (ADR-0044 sentence 2)'))
    found = sections(note)

    def plain(text):
        return ' '.join(text.replace('[[', '').replace(']]', '').split())

    for n, value in items:
        m = ERRATUM.match(unquote(value)) if len(value) > 1 and value[0] == value[-1] == '"' else None
        if not m:
            out.append((n, f'errata entry {value} is not "<date>, <section>: statt „<stands>“ lies „<right>“" (ADR-0044 sentence 2)'))
            continue
        bodies = [body for title, body in found if title == m.group(2)]
        if len(bodies) != 1:
            out.append((n, f'errata entry {value}: the heading {m.group(2)} stands {len(bodies)} times in the decision, not once'))
            continue
        text, part = plain(bodies[0]), ' '.join(m.group(3).split())
        count, at = 0, text.find(part)
        while at >= 0:
            count, at = count + 1, text.find(part, at + 1)
        if count != 1:
            out.append((n, f'errata entry {value}: „{m.group(3)}“ stands {count} times from the heading {m.group(2)} to the next, not once'))
    return out


def seal_of(note):
    """A short hash over the text below the properties; spaces at line ends and the kind of line end do not count."""
    body = '\n'.join(line.rstrip() for line in note.lines[note.start + 1:]).strip('\n')
    return 'sha256-' + hashlib.sha256(body.encode('utf-8')).hexdigest()[:16]


# ---- the specification as a whole -------------------------------------------------------

class Spec:
    def __init__(self, vault, overlays=()):
        self.vault = Path(vault)
        self.problems = []           # (path, line, text)
        self.notes = {}
        for path in sorted(self.vault.rglob('*.md'), key=lambda p: [by_number(part) for part in p.parts]):
            if any(part in LEFT_OUT for part in path.relative_to(self.vault).parts):
                continue
            note = parse_note(path)
            if note.name in self.notes:
                self.problems.append((path, 1, f'the name {note.name} exists already: {self.notes[note.name].path}'))
                continue
            self.notes[note.name] = note
        self.files = {p.name for p in self.vault.rglob('*') if p.is_file()}
        self.digest = hashlib.sha256('\0'.join(f'{name}\0' + '\n'.join(note.lines)
                                                for name, note in sorted(self.notes.items())).encode('utf-8')).hexdigest()
        self.chapters = sorted((n for n in self.notes.values() if n.type == 'chapter'), key=lambda n: n.name)
        self.overlays = []
        for name in overlays:
            note = self.notes.get(Path(name).stem)
            if note is None:
                self.problems.append((self.vault, 0, f'--with: there is no note {name}'))
            else:
                self.overlays.append(note)
        self.executable = {}         # path -> lines that hold code
        self.executed = {}           # path -> lines that ran
        self.ns = {}                 # all public names of all chapters
        self.references = []         # (note, line, function, ident)
        self.loaded = []             # notes whose code and examples take part, in order
        self.cases = {}              # guarantee id -> [cases seen, cases that failed, cases not compared]
        self.share, self.shared = None, []      # (K, N): spread works on the K-th of N shares only, and what it gave
        self.worked = None           # for check --share: what each call of spread gave, as shares_of() read it from the files

    # ---- loading ----
    def needed(self, ch, seen=None):
        seen = [] if seen is None else seen
        for n in links_of(ch.meta.get('needs')):
            dep = self.notes.get(n)
            if dep is None or dep.type != 'chapter':
                self.problems.append((ch.path, 1, f"needs: there is no chapter '{n}'"))
            elif dep not in seen:
                self.needed(dep, seen)
                seen.append(dep)
        return seen

    def units(self, ch):
        """The pieces of code of a chapter in the order they run: (note, first line, last line)."""
        out, start = [], 1
        for line, target in ch.embeds:
            note = self.notes.get(target)
            if note is None:
                self.problems.append((ch.path, line, f'embeds {target}; there is no such note'))
                continue
            if note.embeds:
                self.problems.append((note.path, note.embeds[0][0], 'an embedded note does not embed notes itself'))
            if note.home is not None and note.home is not ch:
                self.problems.append((ch.path, line, f'{target} is already embedded in {note.home.name}'))
                continue
            if note.home is ch and note in self.loaded:
                self.problems.append((ch.path, line, f'{target} is embedded twice in this chapter'))
                continue
            note.home = ch
            self.loaded.append(note)
            out += [(ch, start, line - 1), (note, 1, len(note.lines))]
            start = line + 1
        return out + [(ch, start, len(ch.lines))]

    def run_units(self, mod, units):
        trees = {}
        for note, first, last in units:
            try:
                tree = trees.get(note.name) or trees.setdefault(note.name, python_tree(note))
                body = [s for s in tree.body if first <= s.lineno <= last]
                if not body:
                    continue
                code = compile(ast.Module(body, []), str(note.path), 'exec')
                self.executable.setdefault(str(note.path), set()).update(code_lines(code))
                exec(code, mod.__dict__)
            except Exception as e:                       # noqa: BLE001 (any failure is a finding)
                line = getattr(e, 'lineno', None) or tb_line(e, note.path)
                self.problems.append((note.path, line, f'does not load: {type(e).__name__}: {e}'))

    def load(self):
        for ch in self.chapters:
            deps = self.needed(ch)
            for dep in deps:
                if self.chapters.index(dep) >= self.chapters.index(ch):
                    self.problems.append((ch.path, 1, f"needs: '{dep.name}' does not come before this chapter"))
            mod = self.module_for(ch)
            for dep in deps:
                if dep.module is not None:
                    mod.__dict__.update({k: v for k, v in dep.module.__dict__.items() if not k.startswith('_')})
            self.loaded.append(ch)
            self.run_units(mod, self.units(ch))
            self.ns.update({k: v for k, v in mod.__dict__.items() if not k.startswith('_')})
        for note in self.overlays:                       # a proposal sees everything and comes last
            mod = self.module_for(note)
            mod.__dict__.update(self.ns)
            self.loaded.append(note)
            self.run_units(mod, [(note, 1, len(note.lines))])
            self.ns.update({k: v for k, v in mod.__dict__.items() if not k.startswith('_')})
        for note in self.loaded:
            for b in note.blocks:
                if b.lang == 'python':
                    self.lint_block(note, b)
        return self

    def module_for(self, note):
        mod = types.ModuleType('fuga_spec_' + re.sub(r'\W', '_', note.name))
        mod.__file__ = str(note.path)
        sys.modules[mod.__name__] = mod                  # dataclasses look their module up here
        note.module = mod
        return mod

    def lint_block(self, note, b):
        try:
            tree = ast.parse(b.text)
        except SyntaxError as e:
            self.problems.append((note.path, b.line + (e.lineno or 1) - 1, f'the block is not valid Python on its own: {e.msg}'))
            return
        for node in ast.walk(tree):
            if isinstance(node, (ast.Import, ast.ImportFrom)):
                names = [a.name for a in node.names] if isinstance(node, ast.Import) else [node.module or '']
                for n in names:
                    if n.split('.')[0] not in ALLOWED_IMPORTS:
                        self.problems.append((note.path, b.line + node.lineno - 1, f"import '{n}' is not allowed in the model"))
            if isinstance(node, ast.Call) and isinstance(node.func, ast.Name) and node.func.id in REFERENCES:
                pos = REFERENCES[node.func.id][1]
                if len(node.args) > pos and isinstance(node.args[pos], ast.Constant):
                    self.references.append((note, b.line + node.lineno - 1, node.func.id, node.args[pos].value))

    # ---- examples ----
    def examples(self, only=()):
        """The examples in the order they run, or those in the notes named: (note, block)."""
        return [(note, b) for note in self.loaded for b in note.blocks if b.lang in ('pycon', 'fuga') and (not only or note.path.stem in only)]

    def run_example(self, note, b):
        """(verdict, detail) of one example."""
        room = sys.getrecursionlimit()
        if PYPY and b.lang == 'fuga' and b.want().get('open') == 'depth':    # it stops at the end of the stack, which reaches far once PyPy is warm (ADR-0187)
            sys.setrecursionlimit(2_000)
        try:
            return self.run_doctest(note, b) if b.lang == 'pycon' else self.run_fuga(b)
        finally:
            sys.setrecursionlimit(room)

    def run_doctest(self, note, b):
        mod = (note.home or note).module
        test = doctest.DocTestParser().get_doctest(b.text, dict(mod.__dict__), note.name, str(note.path), b.line - 1)
        out = io.StringIO()
        runner = doctest.DocTestRunner(checker=Checker(), verbose=False, optionflags=doctest.ELLIPSIS | doctest.NORMALIZE_WHITESPACE)
        runner.run(test, out=out.write, clear_globs=False)
        return ('FAIL', out.getvalue().strip()) if runner.failures else ('ok', '')

    def run_fuga(self, b):
        want = b.want()
        if not want:
            return 'no expectation', ''
        if set(want) - ATTRIBUTES:
            return 'FAIL', f'unknown attribute {sorted(set(want) - ATTRIBUTES)}'
        if 'check_text' not in self.ns or 'run_text' not in self.ns:
            return 'FAIL', 'no chapter defines check_text and run_text'
        size = size_of(want)
        if size is False:
            return 'FAIL', f"size={want['size']} is not written as BxH, such as size=4x2"
        given = (size or (),)                            # the size of the device of main; () where the example names none (ADR-0062)
        text = as_block(self.ns, b.text)
        try:
            findings, open_ = self.ns['check_text'](text, *given)
        except Exception as e:                           # noqa: BLE001
            return 'CRASH', f'check_text: {type(e).__name__}: {e} ({tb_where(e)})'
        codes = sorted(f.code for f in findings)
        wrong = []
        if 'clean' in want and codes:
            wrong.append(f'expected no finding, got {codes}')
        if 'finding' in want:
            expected = sorted(want['finding'].split(','))
            got = sorted(f'{f.code}@{f.line}' if any(x.startswith(f.code + '@') for x in expected) else f.code for f in findings)
            if got != expected:
                wrong.append(f"expected {','.join(expected)}, got {','.join(got) or 'no finding'}")
        if 'unfinished_text' in self.ns:                 # the lines of its holes, one for each, as finding= names findings (ADR-0126)
            holes = ','.join(str(line) for line, what in self.ns['unfinished_text'](text))
            if holes != want.get('unfinished', ''):
                wrong.append(f"expected unfinished={want.get('unfinished', '')}, got unfinished={holes}")
        questions = [q.split(':')[0] for q in open_]
        errors = [f.code for f in findings if self.ns['is_error'](f)]
        if 'open' in want and 'finding' not in want and errors:
            wrong.append(f"expected not determined because of {want['open']} and no error, got {','.join(errors)}")
        if not wrong and ({'value', 'effects'} & set(want) or 'open' in want and not errors):
            expected = {name: want[k].split(',') for k, name in (('value', 'values'), ('effects', 'effects')) if k in want}
            ticks = int(want.get('ticks', max(map(len, expected.values()), default=1)))
            try:
                seen = self.ns['run_text'](text, ticks, *given)
                got = {'values': [self.ns['show_value'](v) for v, _ in seen], 'effects': [shown_effects(self.ns, e) for _, e in seen]}
            except self.ns['Unspecified'] as e:
                questions.append(e.question)
                got = None
            except Exception as e:                       # noqa: BLE001
                return 'CRASH', f'run_text: {type(e).__name__}: {e} ({tb_where(e)})'
            if 'open' not in want and got is not None:
                wrong += [f"expected the {k} {','.join(v)}, got {','.join(got[k])}" for k, v in expected.items() if got[k] != v]
        if 'open' in want:
            if want['open'] not in questions:
                wrong.append(f"expected not determined because of {want['open']}, got {questions or 'a verdict'}")
        elif questions:
            wrong.append(f'not determined: {open_ or questions}')
        return ('FAIL', '; '.join(wrong)) if wrong else ('ok', '')

    # ---- the notes of the vault ----
    def entries(self):
        for note in self.notes.values():
            if note.entry is not None:
                yield note.entry
            yield from note.boxes

    def check_vault(self):
        """Properties, names and links of every note; what a note of its type must have."""
        embedded = {}
        for ch in self.chapters:
            for line, target in ch.embeds:
                embedded.setdefault(target, []).append(ch)
        for note in self.notes.values():
            kind, where = note.type, note.path
            if not kind:
                self.problems.append((where, 1, 'has no property type'))
                continue
            if kind not in NEEDED:
                self.problems.append((where, 1, f'there is no type {kind}'))
                continue
            for key in NEEDED[kind]:
                if key not in note.meta:
                    self.problems.append((where, 1, f'has no property {key}'))
            if kind in SHAPES:
                if note.meta.get('id') != note.name:
                    self.problems.append((where, 1, f"id {note.meta.get('id')} is not the file name"))
                if not re.fullmatch(SHAPES[kind], note.name):
                    self.problems.append((where, 1, f'the name does not have the form {SHAPES[kind]}'))
            if kind in STATUS and note.status not in STATUS[kind]:
                self.problems.append((where, 1, f"a {kind} has no status {note.status}; possible: {', '.join(STATUS[kind])}"))
            for line, target in note.links:
                if target not in self.notes and target not in self.files:
                    self.problems.append((where, line, f'the link [[{target}]] has no target'))
            if kind in HOMED and note.status != 'dropped':
                homes = embedded.get(note.name, [])
                if len(homes) != 1:
                    self.problems.append((where, 1, f'is embedded in {len(homes)} chapters instead of one'))
                elif note.path.parent != homes[0].path.parent / homes[0].name:
                    self.problems.append((where, 1, f'does not lie in the folder of its chapter {homes[0].name}'))
            if kind == 'decision':
                self.check_decision(note)
        for note in self.notes.values():
            for target in links_of(note.meta.get('decisions')):
                other = self.notes.get(target)
                if other is not None and other.status in ('superseded', 'rejected') and note.status != 'dropped':
                    self.problems.append((note.path, 1, f'still names {target} under decisions, which is {other.status}'))
        for entry in self.expected():
            if entry[5]:
                self.problems.append((entry[0].path, 1, entry[5]))
        for listing in ('covers', 'outside'):
            for note, key, links, defect in self.covered(listing=listing):
                if defect:
                    self.problems.append((note.path, 1, defect))
        for note in self.notes.values():
            for b in note.blocks:
                if b.lang == 'small' and small_shape(b) is None:
                    self.problems.append((note.path, b.line - 1, f'the block small {b.attrs.strip()} holds a word spec.py does not '
                                                                  'know; after small come only top and then a number of nodes'))
                first = b.lang or (b.attrs.split() or [''])[0]
                if first.lower().startswith('small') and b.lang != 'small':
                    shown = f'{b.lang} {b.attrs}'.strip() if b.lang else f' {b.attrs}'
                    self.problems.append((note.path, b.line - 1, f'the fence ```{shown} opens no block of the language small: write '
                                                                  'small in small letters right after the backticks, then a space '
                                                                  'before its words, or give the block another language'))
        self.check_conventions()
        return {t for n in self.overlays for t in links_of(n.meta.get('changes'))}

    def check_decision(self, note):
        where = note.path
        for target in links_of(note.meta.get('superseded_by')):
            other = self.notes.get(target)
            if other is not None and note.name not in links_of(other.meta.get('supersedes')):
                self.problems.append((where, 1, f'superseded_by {target}, but {target} does not name this decision under supersedes'))
        if note.status == 'superseded' and not note.meta.get('superseded_by'):
            self.problems.append((where, 1, 'superseded, but superseded_by is missing'))
        if any(b.lang == 'python' for b in note.blocks) and note.status not in ('draft', 'proposed'):
            self.problems.append((where, 1, 'code stands only in a decision that is draft or proposed; after that it moves into the rules'))
        seal = note.meta.get('seal')
        if note.status in SEALED and not seal:
            self.problems.append((where, 1, f'is {note.status} but not sealed; `python model/spec.py seal {note.name}` prints the seal'))
        elif note.status in SEALED and seal != seal_of(note):
            self.problems.append((where, 1, f'its text was changed after it was sealed (the seal says {seal}, the text gives {seal_of(note)})'))
        elif note.status not in SEALED and seal:
            self.problems.append((where, 1, f'carries a seal but is {note.status}'))
        for line, problem in errata_problems(note):
            self.problems.append((where, line, problem))

    def expected(self):
        """ADR-0037 sentences 1 to 3: every entry under expects of a decided decision, as
        (decision, file, code, line, rule, defect); code and line are None for none, defect is '' when it is none."""
        home = self.vault / 'brainstorming'
        names = {p.relative_to(home).as_posix() for folder in CORPUS for p in (home / folder).rglob('*.fuga')}
        out = []
        for note in self.notes.values():
            if note.type != 'decision' or note.status != 'decided':
                continue
            for value in listed(note.meta.get('expects')):
                m = EXPECTS.match(str(value))
                if not m:
                    out.append((note, None, None, None, None,
                                f'expects "{value}", which is neither "<file> <E-CODE>@<line> [[<rule>]]" nor "<file> none [[<rule>]]"'))
                    continue
                file, code, line, link = m.group(1), m.group(2), int(m.group(3)) if m.group(3) else None, m.group(4)
                rule, defect = self.notes.get(link), ''
                if file not in names:
                    defect = f'expects something of {file}, which is no file of the corpus as the corpus driver names it'
                elif rule is None or rule.type != 'rule' or note.name not in links_of(rule.meta.get('decisions')):
                    defect = f'expects something of {file} from {link}, which is no rule that names {note.name} under decisions'
                elif code and code != rule.meta.get('diagnostic'):
                    defect = f'expects {code} from {link}, whose diagnostic is {rule.meta.get("diagnostic") or "none"}'
                out.append((note, file, code, line, link, defect))
        kinds = {}                                       # none and a code for one file and rule: every entry with the form counts
        for note, file, code, line, link, defect in out:
            if file:
                kinds.setdefault((file, link), set()).add(code is None)

        def against(note, file, code, line, link, defect):
            if defect or not file or len(kinds[(file, link)]) < 2:
                return defect
            if code is None:
                return f'expects of {file} from {link} no error, and another entry expects an error'
            return f'expects {code} in line {line} of {file} from {link}, and another entry expects no error'
        return [e[:5] + (against(*e),) for e in out]

    def covered(self, items=None, listing='covers'):
        """ADR-0078 sentences 1 and 3: every entry under covers of a decision, whatever its status, as
        (decision, (section, number), the names it links to, defect); defect is '' when there is none. Without
        items, the numbered sentences of brainstorming/kern.md; where there are none, no entry is a defect for its sentence.
        With listing outside, the entries under outside (ADR-0106 W1 and W3): also a defect where covers names the sentence."""
        if items is None:
            items = kern_items(self.vault / 'brainstorming' / 'kern.md')
        listed_too = set()
        if listing == 'outside':
            listed_too = {key for _, key, _, _ in self.covered(items) if key is not None}
        out = []
        for note in self.notes.values():
            if note.type != 'decision':
                continue
            seen = set()
            for value in listed(note.meta.get(listing)):
                m = COVERS.match(str(value))
                if not m:
                    out.append((note, None, [], f'{listing} "{value}", which is not "kern <X> Nr. <N> [[<rule>]] …"'))
                    continue
                key, links = (m.group(1), int(m.group(2))), [link.strip() for link in LINK.findall(m.group(3))]
                where = f'{listing} kern {key[0]} Nr. {key[1]}'
                defect = ''
                if items and key not in items:
                    defect = f'{where}, which is no numbered sentence of kern.md'
                elif key in seen:
                    defect = f'{where} a second time'
                elif key in listed_too:
                    defect = f'{where}, which covers names too'
                else:
                    for link in links:
                        other = self.notes.get(link)
                        if other is None or other.type not in CARRIERS or other.status not in ('decided', 'proposed'):
                            what = 'no note' if other is None else f'a {other.type} that is {other.status}'
                            defect = f'{where} with {link}, which is {what}, not a rule, guarantee or assumption that is decided or proposed'
                            break
                seen.add(key)
                out.append((note, key, links, defect))
        return out

    def expectations(self):
        """ADR-0037 sentence 4: file -> the entries that are no defect, as (code, line, rule, decision)."""
        out = {}
        for note, file, code, line, link, defect in self.expected():
            if not defect:
                out.setdefault(file, []).append((code, line, link, note.name))
        return out

    def check_conventions(self):
        """The page that describes the vault names every type, status and required property the tool knows."""
        page = self.notes.get('conventions')
        if page is None:
            return
        text = '\n'.join(page.lines)
        words = set(NEEDED) | {s for group in STATUS.values() for s in group} | {k for group in NEEDED.values() for k in group}
        for word in sorted(words):
            if f'`{word}`' not in text:
                self.problems.append((page.path, 1, f'does not name `{word}`, which the tool knows'))

    def waiting(self):
        """What waits for a decision: (status, type, name, title)."""
        return sorted(((n.status, n.type, n.name, n.meta.get('title', '')) for n in self.notes.values() if n.status in WAITING),
                      key=lambda row: (row[0], row[1], by_number(row[2]), row[3]))

    def register(self):
        """Rows (entry, notes); notes say what a rule, question, guarantee or assumption still lacks."""
        rows = []
        known = {(e.kind, e.ident) for e in self.entries()}
        referenced = {(REFERENCES[fn][0], ident) for _, _, fn, ident in self.references}
        seen = {}
        for e in self.entries():
            notes = []
            if e.kind == 'missing':
                if e.ident in seen:
                    notes.append(f'the name stands already in {seen[e.ident]}')
                seen[e.ident] = f'{e.note.path.name}:{e.line}'
            if e.kind in ('open', 'missing'):
                if not e.wording and not (e.kind == 'open' and len(e.note.lines) > 8):
                    notes.append('no text')
                rows.append((e, notes))
                continue
            if e.note.status == 'dropped':
                continue
            if not e.wording:
                notes.append('no wording')
            if not e.get('source') and not e.get('decisions'):
                notes.append('neither source nor decisions')
            if e.kind == 'assumption':
                rows.append((e, notes))
                continue
            has_code = any(b.lang == 'python' for b in e.blocks)
            if not has_code and not e.get('implementation'):
                notes.append('neither code nor implementation')
            if not [b for b in e.blocks if b.lang == 'pycon' or (b.lang == 'fuga' and b.attrs)]:
                notes.append('no example')
            if e.get('diagnostic'):
                code = e.get('diagnostic').split()[0]
                wants = [b.want() for b in e.blocks if b.lang == 'fuga']
                if not any(code in [x.split('@')[0] for x in w.get('finding', '').split(',')] for w in wants):
                    notes.append(f'no example that triggers {code}')
                if not any('clean' in w for w in wants):
                    notes.append('no example that stays clean')
                if ('rule', e.ident) not in referenced and not e.get('implementation'):
                    notes.append('no function with @rule for it')
            if e.kind == 'guarantee' and ('guarantee', e.ident) not in referenced:
                notes.append('no function with @guarantee for it')
            rows.append((e, notes))
        for note, line, fn, ident in self.references:
            kind = REFERENCES[fn][0]
            kinds = {'rule': ('rule', 'interpretation'), None: ('open', 'missing')}.get(kind, (kind,))
            if not any((k, ident) in known for k in kinds):
                self.problems.append((note.path, line, f"{fn}('{ident}') without a note or box {ident}"))
        for note in self.loaded:
            for b in note.blocks:
                ident = b.want().get('open') if b.lang == 'fuga' else None
                if ident and ('open', ident) not in known and ('missing', ident) not in known:
                    self.problems.append((note.path, b.line, f'open={ident} without a note or box'))
        return rows

    def wording(self, folder):
        """Decided sentences whose wording does not stand word for word in their source: (rows, number checked).

        A source "kern 4.1 Nr. 5" is looked up in that numbered sentence of kern.md; otherwise the
        decisions the note links to; otherwise all Markdown files under the folder but the documents
        of topic packages under packages/ (ADR-0043 sentence 10)."""
        home = Path(folder)
        files = sorted(f for f in home.rglob('*.md') if f.relative_to(home).parts[0] != 'packages') if home.is_dir() else []
        if not files:
            return None, 0
        flat = ' '.join(' '.join(f.read_text(encoding='utf-8').split()) for f in files)
        items = kern_items(Path(folder) / 'kern.md')
        rows, checked = [], 0
        for e in self.entries():
            if e.kind in ('open', 'missing') or e.note.status not in ('decided', 'proposed'):
                continue
            checked += 1
            source = e.get('source') or ''
            cited = [(sec, int(nr)) for sec, nr in re.findall(r'kern (\d+(?:\.\d+)?) Nr\. (\d+)', source)]
            decisions = [self.notes[t] for t in links_of(e.get('decisions')) if t in self.notes]
            if cited:
                where = ' '.join(items.get(key, '') for key in cited)
            elif decisions and not source:
                where = ' '.join(' '.join(' '.join(d.lines).split()) for d in decisions)
            else:
                where = flat
            own = unquoted(e.wording, where)
            if own:
                rows.append((e, own))
        return rows, checked

    def uncovered(self, replaced=()):
        rows = []
        for note in self.loaded:
            missing = self.executable.get(str(note.path), set()) - self.executed.get(str(note.path), set())
            for b in note.blocks:
                lines = sorted(n for n in missing if b.line <= n < b.line + len(b.text.split('\n')))
                if b.lang == 'python' and lines and note.name not in replaced:
                    rows.append((note, b.owner.ident if b.owner else 'scaffolding', lines))
        return rows

    def small(self):
        """The patterns of small programs the chapters hand to the drivers, in the order of loading, each with the number
        of its block, or None where the block names none (ADR-0061)."""
        return [(line.strip(), shape[1]) for note in self.loaded for b in note.blocks if b.lang == 'small'
                for shape in [small_shape(b)] if shape and not shape[0] for line in b.text.split('\n') if line.strip()]

    def small_top(self):
        """Per block marked top: the number of the block or None, the definition, then the patterns only the expression
        after it uses."""
        return [[shape[1]] + [line.strip() for line in b.text.split('\n') if line.strip()]
                for note in self.loaded for b in note.blocks if b.lang == 'small'
                for shape in [small_shape(b)] if shape and shape[0]]

    def api(self):
        """What a driver is given: the public names of the model, the patterns of small programs, the corpus with what
        is expected of it, the key that orders names by the value of their numbers, and every guarantee, counted on
        the way."""
        api = types.SimpleNamespace(**self.ns, SMALL=self.small(), SMALL_TOP=self.small_top(), CORPUS=CORPUS,
                                    EXPECTS=self.expectations(), by_number=by_number)
        guarantees = dict(self.ns.get('GUARANTEES', {}))

        def counted(ident, about, holds):
            def check(*case):
                self.cases[ident][0] += 1
                result = holds(*case)
                if result is None and about == 'program':  # not compared: no violation, counted apart
                    self.cases[ident][2] += 1
                    return True
                if not result:
                    self.cases[ident][1] += 1
                return result
            return check

        for ident, (about, holds) in guarantees.items():
            self.cases[ident] = [0, 0, 0]
            guarantees[ident] = (about, counted(ident, about, holds))
        api.GUARANTEES = guarantees
        return api

    def run_drivers(self, folder):
        """Drivers put cases before the guarantees; every guarantee is counted on the way."""
        api = self.api()
        for path in sorted(Path(folder).glob('*.py')):
            api.spread = functools.partial(self.spread, str(path), api)
            try:
                driver = runpy.run_path(str(path))
                for verdict, text in driver['run'](api):
                    yield path.name, verdict, text
            except ShareCrashed as e:                    # the line was written where it happened (driver_part)
                yield path.name, 'CRASH', str(e)
            except Exception as e:                       # noqa: BLE001
                yield path.name, 'CRASH', f'{type(e).__name__}: {e} ({tb_where(e)})'

    def spread(self, path, api, part, items):
        """api.spread(part, items) of the driver at this path: part, a function at the top of that driver, works on
        the items split over the cores, the k-th share holding every n-th item from the k-th on, each share in a
        process of its own, also with one core, so that there is a clock over every item (Clocked). What each share
        returns comes back as JSON gives it back, in the order of the shares. Every process is started the way Windows
        starts one, on every system, so it loads the vault itself (driver_part); the cases of the guarantees it counts
        are added to those counted here, also when it crashes. A crash is raised here with the line the process wrote
        about it; when more than one share crashes, that of the first. With `share` several computers each do so with
        their share of the items, and check --share takes what all of them returned from their files, share after
        share: a report must not depend on the order of what comes back (ADR-0142)."""
        if not items:
            return [json.loads(json.dumps(part(api, items)))]
        call = [Path(path).name, part.__name__, hashlib.sha256(repr(items).encode('utf-8')).hexdigest()]
        if self.worked is not None:
            if not self.worked or self.worked[0][0] != call:
                raise RuntimeError('the shares hold other cases than the driver spreads here; run check without --share')
            done = self.worked.pop(0)[1]
        else:
            if self.share:
                items = items[self.share[0] - 1::self.share[1]]
            n = min(cores(), len(items), 61 if sys.platform == 'win32' else cores())    # Windows takes at most 61 processes
            state = (self.digest, hashlib.sha256(Path(path).read_bytes()).hexdigest())
            overlays = [note.name for note in self.overlays]
            with ProcessPoolExecutor(max(n, 1), mp_context=multiprocessing.get_context('spawn')) as pool:
                done = list(pool.map(driver_part, [str(self.vault)] * n, [overlays] * n, [path] * n, [part.__name__] * n,
                                     [items[k::n] for k in range(n)]))
            if any(seen != state for _, _, _, seen in done):
                raise RuntimeError('the notes or the driver changed while the drivers ran; run check again')
            if self.share:
                self.shared.append((call, done))
        for _, cases, _, _ in done:
            for ident, counts in cases.items():
                self.cases[ident] = [a + b for a, b in zip(self.cases[ident], counts)]
        crashed = [crash for _, _, crash, _ in done if crash]
        if crashed:
            raise ShareCrashed(crashed[0])
        return [json.loads(result) for result, _, _, _ in done]


class ShareCrashed(Exception):
    """A share of a driver crashed in its own process; the text is the line that process wrote about it."""


def cores():
    """How many cores this process may use."""
    return len(os.sched_getaffinity(0)) if hasattr(os, 'sched_getaffinity') else os.cpu_count() or 1


LONG = 120                                           # seconds a driver may work on one item; the slowest takes some 4 (ADR-0188)


class Clocked(list):
    """The items of a share under a clock while it is entered: when the driver has worked on one of them for LONG seconds,
    the main thread of the process is interrupted, as at the keyboard, and `over` says so. The clock counts its own
    seconds, so that a machine that stands still does not end anything. It reaches loops in Python, not one long call
    into C."""

    def __init__(self, items):
        super().__init__(items)
        self.at, self.now, self.over = 0, None, False
        self.left, self.clock = threading.Event(), threading.Thread(target=self.watch, daemon=True)

    def __iter__(self):
        for self.at, self.now in enumerate(super().__iter__(), 1):
            yield self.now
        self.at = 0

    def __enter__(self):
        signal.signal(signal.SIGINT, signal.default_int_handler)    # started in the background, a process ignores the interrupt
        self.clock.start()
        return self

    def __exit__(self, *_):
        self.left.set()
        self.clock.join()                                # it has rung in here or never rings

    def watch(self):
        at, seconds = 0, 0
        while not self.left.wait(1):
            before, at = at, self.at
            seconds = seconds + 1 if at and at == before else 0
            if seconds >= LONG:
                self.over = True
                return _thread.interrupt_main()


def watched(check_text):
    """The function check_text of the model, and a list that holds the text of its last call."""
    last = ['']

    @functools.wraps(check_text)
    def check(text, *rest, **named):
        last[0] = text
        return check_text(text, *rest, **named)
    return check, last


def driver_part(vault, overlays, path, name, items):
    """One share of the work of a driver, in a process of its own (Spec.spread): the vault loaded again, the same
    decisions on top, the function of the driver by its name, a clock over its items. It sends back what that returns as
    JSON, the cases of the guarantees counted on the way, the line of its crash or None, and what it read, so that a
    change is noticed."""
    spec = Spec(vault, overlays)
    seen, items = (spec.digest, hashlib.sha256(Path(path).read_bytes()).hexdigest()), Clocked(items)
    try:
        spec.load()
        api = spec.api()
        api.check_text, last = watched(api.check_text)
        with items:
            return json.dumps(runpy.run_path(path)[name](api, items)), spec.cases, None, seen
    except KeyboardInterrupt as e:
        if not items.over:                               # somebody at the keyboard
            raise
        return None, spec.cases, f'no end within {LONG} s at {items.now}, the program checked last: {last[0]} ({tb_where(e)})', seen
    except Exception as e:                               # noqa: BLE001
        return None, spec.cases, f'{type(e).__name__}: {e} ({tb_where(e)})', seen


class Checker(doctest.OutputChecker):
    """Exceptions of the chapters print without the name of the chapter's module."""

    def check_output(self, want, got, optionflags):
        return super().check_output(want, re.sub(r'\bfuga_spec_\w+\.', '', got), optionflags)


def kern_items(path):
    """The numbered sentences of kern.md: (section, number) -> text."""
    items, section = {}, ''
    if not path.is_file():
        return items
    for line in path.read_text(encoding='utf-8').split('\n'):
        h = re.match(r'^#{2,3} (\d+(?:\.\d+)?) ', line)
        if h:
            section = h.group(1)
        n = re.match(r'^(\d+)\. ', line)
        if n and section:
            items[(section, int(n.group(1)))] = ' '.join(line.split())
    return items


def unquoted(wording, where):
    """The sentences of a wording that do not stand word for word in a text, up to white space and the point at their end."""
    return [s for s in re.split(r'(?<=[.;])\s+(?=[A-ZÄÖÜ`(])', wording) if ' '.join(s.split()).rstrip('.;') not in where]


def numbered_sources(text):
    """The numbered rules of decided texts that a text names, as in E9 Regel 11, E9 Regeln 7 bis 9 und 13 or
    ne-abschluss.md 5.2b Regel 4: {('E9', 11), ('ne-abschluss.md 5.2b', 4), ...}."""
    found = set()
    for source, numbers in re.findall(r'((?:[\w.\-]+ )?\d[\w.]*|\b[A-Z]+\d+) Regeln? (\d+(?:(?:, | und | bis )\d+)*)', text.replace('`', '')):
        for part in re.split(r', | und ', numbers):
            first, _, last = part.partition(' bis ')
            found |= {(source, n) for n in range(int(first), int(last or first) + 1)}
    return found


def kern_rules(spec, items):
    """Which rules each numbered sentence of kern.md has (ADR-0072): by name, where a source reads kern X Nr. N; through its
    sources, where a rule names as its source a numbered rule of a decided text that the sentence names in its parentheses,
    or where every sentence of a rule's wording stands in it word for word. Through its sources count only the notes whose
    wording check reads: those with the status decided or proposed."""
    named, through = {}, {}
    for e in spec.entries():
        for sec, nr in re.findall(r'kern (\d+(?:\.\d+)?) Nr\. (\d+)', e.get('source') or ''):
            named.setdefault((sec, int(nr)), []).append(e.ident)
    rules = [e for e in spec.entries() if e.kind not in ('open', 'missing') and e.note.status in ('decided', 'proposed')]
    for key, text in items.items():
        cited = numbered_sources(' '.join(re.findall(r'\(([^()]*)\)', text)))
        for e in rules:
            if cited & numbered_sources(e.get('source') or '') or e.wording and not unquoted(e.wording, text):
                through.setdefault(key, []).append(e.ident)
    return named, through


def kern_covered(spec, items, listing='covers'):
    """Which numbered sentences of kern.md an entry under covers of a decided decision names, with no defect (ADR-0078
    sentence 2), or with listing outside an entry under outside (ADR-0106 W2): (section, number) -> the decisions."""
    out = {}
    for note, key, links, defect in spec.covered(items, listing):
        if note.status == 'decided' and key in items and not defect:
            out.setdefault(key, []).append(note.name)
    return out


def code_lines(code):
    lines = {line for _, line in dis.findlinestarts(code) if line}
    for const in code.co_consts:
        if isinstance(const, types.CodeType):
            lines |= code_lines(const)
    return lines


def tb_line(e, path):
    tb, line = e.__traceback__, 0
    while tb is not None:
        if tb.tb_frame.f_code.co_filename == str(path):
            line = tb.tb_lineno
        tb = tb.tb_next
    return line


def tb_where(e):
    tb, where = e.__traceback__, '?'
    while tb is not None:
        name = tb.tb_frame.f_code.co_filename
        if name.endswith('.md') or name.endswith('.py'):
            where = f'{Path(name).name}:{tb.tb_lineno}'
        tb = tb.tb_next
    return where


def traced(spec, fn):
    """Run fn and note which lines of the notes executed, where Python has sys.monitoring (3.12 and newer). Each place is
    reported the first time it runs and then no more, so that counting costs once per line. Python 3.11 and PyPy have
    only a trace function, which costs at every step and which Python takes away where an example ends at the end of the
    stack; there no lines are counted (ADR-0187)."""
    if not COUNTS:
        return fn()
    names = {str(n.path) for n in spec.notes.values()}
    watch = sys.monitoring
    tool = watch.COVERAGE_ID

    def line(code, number):
        if code.co_filename in names:
            spec.executed.setdefault(code.co_filename, set()).add(number)
        return watch.DISABLE                             # once is enough to count; elsewhere it is not needed at all

    watch.use_tool_id(tool, 'spec.py')
    watch.register_callback(tool, watch.events.LINE, line)
    watch.set_events(tool, watch.events.LINE)
    watch.restart_events()
    try:
        return fn()
    finally:
        watch.set_events(tool, 0)
        watch.register_callback(tool, watch.events.LINE, None)
        watch.free_tool_id(tool)


def checked(vault, overlays=(), only=()):
    """The loaded vault and (note, block, verdict, detail) of its examples, or of those in the notes named, in the order
    they stand in, with the lines they reach counted. Where there are more cores than one, they split the notes with
    examples among them, each in a process of its own that loads the vault itself; the examples of one note run in one
    process, in their order."""
    spec = Spec(vault, overlays)
    traced(spec, spec.load)
    chosen = spec.examples(only)
    n = min(cores(), len({note.name for note, _ in chosen}), 61 if sys.platform == 'win32' else cores())    # Windows takes at most 61 processes
    if n <= 1:
        return spec, traced(spec, lambda: [(note, b) + spec.run_example(note, b) for note, b in chosen])
    with ProcessPoolExecutor(n, mp_context=multiprocessing.get_context('spawn')) as pool:
        done = list(pool.map(examples_part, [str(vault)] * n, [tuple(overlays)] * n, [tuple(only)] * n, range(n), [n] * n))
    if any(seen != spec.digest for _, _, seen in done):
        raise RuntimeError('the notes changed while their examples ran; run check again')
    verdicts = {}
    for found, executed, _ in done:
        verdicts.update(found)
        for path, lines in executed.items():
            spec.executed.setdefault(path, set()).update(lines)
    return spec, [(note, b) + verdicts[i] for i, (note, b) in enumerate(chosen)]


def examples_part(vault, overlays, only, k, n):
    """The verdicts on the examples of every n-th note with one, from the k-th on, by their place among all that run,
    the lines they reach and what was read, in a process of its own (checked)."""
    spec = Spec(vault, overlays)

    def work():
        spec.load()
        chosen = spec.examples(only)
        order = {name: i for i, name in enumerate(dict.fromkeys(note.name for note, _ in chosen))}
        return {i: spec.run_example(note, b) for i, (note, b) in enumerate(chosen) if order[note.name] % n == k}

    return with_room(traced, spec, work), {path: sorted(lines) for path, lines in spec.executed.items()}, spec.digest


# ---- the instructions for agents ----------------------------------------------------------

SKILL_NAME = r'[a-z0-9]+(?:-[a-z0-9]+)*'
MODELS = ('sonnet', 'opus', 'haiku', 'fable', 'inherit')       # what a role definition may name
VENDORED = '.claude/skills/vendored.json'                      # what was taken from others: source, state, licence, a sum per file


def sum_of(path):
    """The sum of one file as it lies in git, that is with plain line ends."""
    return 'sha256-' + hashlib.sha256(path.read_bytes().replace(b'\r\n', b'\n')).hexdigest()


def vendored(root):
    """(packages, problems): what vendored.json records; ({}, []) when there is no such file."""
    path = Path(root) / VENDORED
    if not path.is_file():
        return {}, []
    try:
        return json.loads(path.read_text(encoding='utf-8')), []
    except ValueError as error:
        return {}, [(path, 0, f'is not JSON: {error}')]


def check_vendored(root, skills):
    """Skills taken from others are copies: every file has the sum that was recorded, none is added or
    missing, and THIRD-PARTY.md names where each came from. Returns (names of those skills, problems)."""
    packages, problems = vendored(root)
    foreign = set()
    notice = Path(root) / 'THIRD-PARTY.md'
    told = notice.read_text(encoding='utf-8') if notice.is_file() else ''
    for package, entry in packages.items():
        for skill, sums in entry.get('skills', {}).items():
            foreign.add(skill)
            folder = skills / skill
            there = {p.relative_to(folder).as_posix(): p for p in folder.rglob('*') if p.is_file()} if folder.is_dir() else {}
            for rel in sorted(set(sums) | set(there)):
                if rel not in there:
                    problems.append((folder, 0, f'lacks {rel}, which vendored.json records'))
                elif rel not in sums:
                    problems.append((there[rel], 0, 'is a file vendored.json does not record; a skill taken from others is not edited here'))
                elif sum_of(there[rel]) != sums[rel]:
                    problems.append((there[rel], 0, 'differs from what vendored.json records; a skill taken from others is not edited here: '
                                                    'change it at its source, copy it again and run python model/spec.py vendor'))
        for key in ('source', 'commit', 'license'):
            if not entry.get(key) or str(entry[key]) not in told:
                problems.append((notice, 0, f'does not name the {key} of {package} as vendored.json records it'))
    return foreign, problems


def check_agents(root, vault):
    """AGENTS.md, the skills and the role definitions: every skill is named, every path and command they
    name exists, every folder of the repository has its line in the map, and what only one tool reads
    holds no rules of its own. Returns (skill names, problems) or None."""
    agents, skills, roles = root / 'AGENTS.md', root / '.claude' / 'skills', root / '.claude' / 'agents'
    if not agents.is_file():
        return None
    problems, names = [], []
    text = agents.read_text(encoding='utf-8')
    for folder in sorted(p for p in skills.glob('*') if p.is_dir()) if skills.is_dir() else []:
        skill = folder / 'SKILL.md'
        if not skill.is_file():
            problems.append((folder, 0, 'a skill without SKILL.md'))
            continue
        meta, _ = parse_meta(skill.read_text(encoding='utf-8').split('\n'))
        names.append(folder.name)
        if not re.fullmatch(SKILL_NAME, folder.name) or len(folder.name) > 64:
            problems.append((skill, 1, 'the name must be lower-case letters, digits and single hyphens, at most 64 characters'))
        if meta.get('name') != folder.name:
            problems.append((skill, 1, f"name {meta.get('name')} is not the name of the folder"))
        if not meta.get('description') or len(meta['description']) > 1024:
            problems.append((skill, 1, 'needs a description of at most 1024 characters'))
        if f'| `{folder.name}` |' not in text:
            problems.append((agents, 0, f'does not list the skill {folder.name}'))
    for name in re.findall(r'^\| `(' + SKILL_NAME + r')` \|', text, re.M):
        if name not in names:
            problems.append((agents, 0, f'lists the skill {name}; there is no such folder'))
    foreign, more = check_vendored(root, skills)
    problems += more
    defs = sorted(roles.glob('*.md')) if roles.is_dir() else []
    for path in defs:
        meta, _ = parse_meta(path.read_text(encoding='utf-8').split('\n'))
        if meta.get('name') != path.stem:
            problems.append((path, 1, f"name {meta.get('name')} is not the name of the file"))
        if not meta.get('description'):
            problems.append((path, 1, 'needs a description'))
        if meta.get('model') not in MODELS:
            problems.append((path, 1, f"model {meta.get('model')} is none of {', '.join(MODELS)}"))
        preloaded = meta.get('skills', [])
        for skill in preloaded if isinstance(preloaded, list) else [preloaded]:
            if skill not in names:
                problems.append((path, 1, f'preloads the skill {skill}; there is no such skill'))
        if f'`.claude/agents/{path.name}`' not in text:
            problems.append((agents, 0, f'does not name the role definition .claude/agents/{path.name}'))
    named = ('docs/', 'model/', 'engine/', '.claude/', '.github/', 'spikes/')
    for path in [agents] + [skills / n / 'SKILL.md' for n in names if n not in foreign] + defs:    # what others wrote names paths of its own
        for n, line in enumerate(path.read_text(encoding='utf-8').split('\n'), 1):
            for quoted in re.findall(r'`([^`]+)`', line):
                words = quoted.split()
                for k, word in enumerate(words):
                    if not word.startswith(named) or any(c in word for c in '<>*…'):
                        continue
                    if word == 'spikes/':                       # the folder comes with the first spike (ADR-0087 sentence 3)
                        continue
                    if not (root / word).exists():
                        problems.append((path, n, f'names {word}; that does not exist'))
                    elif word == 'model/spec.py' and k + 1 < len(words) and re.fullmatch(r'[a-z]+', words[k + 1]) and words[k + 1] not in COMMANDS:
                        problems.append((path, n, f'names the command {words[k + 1]}; spec.py has no such command'))
    folders = [p for p in root.iterdir() if p.is_dir() and (not p.name.startswith('.') or p.name in ('.claude', '.github')) and p.name != '__pycache__']
    folders += [p for p in (root / '.claude').iterdir() if p.is_dir() and p.name != 'worktrees'] if (root / '.claude').is_dir() else []
    folders += [p for p in Path(vault).iterdir() if p.is_dir() and not p.name.startswith('.')]
    found = re.search(r'^## Where things belong$(.*?)(?=^## |\Z)', text, re.M | re.S)  # the map is the table of this section
    if not found:
        problems.append((agents, 0, 'has no section "Where things belong" with the map'))
    cells = re.findall(r'^\|([^|\n]*)\|', found.group(1), re.M) if found else []         # the first column of each row
    mapped = [path for cell in cells for path in re.findall(r'`([^`\s]+)`', cell)]
    for folder in sorted(folders):
        rel = folder.relative_to(root).as_posix()
        if not any(path.startswith(rel + '/') for path in mapped):                       # a path named elsewhere is no line in the map
            problems.append((agents, 0, f'the map does not say what belongs in {rel}/'))
    claude = root / 'CLAUDE.md'
    lines = [line.strip() for line in claude.read_text(encoding='utf-8').split('\n') if line.strip()] if claude.is_file() else None
    if lines is None:
        problems.append((claude, 0, 'is missing; write one line, @AGENTS.md: without it Claude Code skips AGENTS.md as soon as any CLAUDE.md lies in a folder above'))
    elif lines != ['@AGENTS.md']:
        problems.append((claude, 0, 'may hold one line only, @AGENTS.md; what agents must know stands in AGENTS.md'))
    if (root / '.claude' / 'CLAUDE.md').is_file():
        problems.append((root / '.claude' / 'CLAUDE.md', 0, 'is a second instruction file; keep the one line in CLAUDE.md at the root'))
    settings = root / '.claude' / 'settings.json'
    if settings.is_file():
        try:
            json.loads(settings.read_text(encoding='utf-8'))
        except ValueError as error:
            problems.append((settings, 0, f'is not JSON: {error}'))
    mirror = root / '.agents' / 'skills'
    if mirror.exists() and mirror.resolve() != skills.resolve():
        ours = {p.relative_to(skills).as_posix(): p.read_bytes() for p in skills.rglob('*') if p.is_file()}
        theirs = {p.relative_to(mirror).as_posix(): p.read_bytes() for p in mirror.rglob('*') if p.is_file()}
        if ours != theirs:
            problems.append((mirror, 0, 'is a copy of .claude/skills that differs from it; make it a link or copy again'))
    return names, problems


# ---- commands ---------------------------------------------------------------------------

def print_waiting(spec):
    rows = spec.waiting()
    print(f'Waiting for a decision: {len(rows)}')
    for status, kind, name, title in rows:
        print(f'  {status:14} {kind:10} {name:10} {title}')


def cmd_check(args):
    if args['no_examples'] and args['with']:
        print('--no-examples and --with do not go together: --with compares what the examples give')
        return 2
    if args['examples_in'] and (args['no_examples'] or args['with']):
        print('--examples-in goes neither with --no-examples nor with --with: it runs the examples of the notes it names, and no others')
        return 2
    if args['share'] and args['with']:
        print('--share and --with do not go together: a share holds what the drivers give without a proposal')
        return 2
    worked, why = shares_of(args['share'], state_of(args)) if args['share'] else (None, '')
    if why:
        print(why)
        return 2
    if args['no_examples']:                          # the model is loaded, for its errors and the drivers, and nothing runs
        spec, results = Spec(args['vault']), None
        spec.load()
    else:
        spec, results = checked(args['vault'], args['with'], args['examples_in'])
    missing = sorted(set(args['examples_in']) - {note.path.stem for note in spec.notes.values()})
    if missing:
        print('--examples-in names a note the vault does not have: ' + ', '.join(missing))
        return 2
    spec.worked = worked
    replaced = spec.check_vault()
    rows = spec.register()
    ok = True
    count_types = {}
    for note in spec.notes.values():
        count_types[note.type] = count_types.get(note.type, 0) + 1
    print(f"Vault: {len(spec.notes)} notes (" + ', '.join(f'{n} {t or "without type"}' for t, n in sorted(count_types.items())) + ')')
    def counted(e):                                    # a question counts by its status: open or answered (ADR-0080)
        return 'answered' if e.kind == 'open' and e.note.status == 'answered' else e.kind
    count = {k: sum(1 for e, _ in rows if counted(e) == k) for k in KINDS}
    print('Specification: ' + ', '.join(f'{count[k]} {label if count[k] != 1 else label[:-1]}' for k, label in KINDS.items()))
    print_waiting(spec)
    for path, line, text in spec.problems:
        ok = False
        print(f'  ERROR {Path(path).name}:{line}: {text}')
    tally = {}
    for note, b, verdict, detail in results or []:
        tally[verdict] = tally.get(verdict, 0) + 1
        if verdict != 'ok' or args['verbose']:
            print(f"  {verdict:8} {note.path.name}:{b.line} [{b.owner.ident if b.owner else '-'}] {detail}")
        ok = ok and verdict in ('ok', 'no expectation')
    named = f"only those in {', '.join(args['examples_in'])} (--examples-in)" if args['examples_in'] else ''
    print('Examples: ' + (', '.join(([f'{n} {v}' for v, n in sorted(tally.items())] or ['none']) + [named] * bool(named)) if results is not None
                          else 'not run (--no-examples)'))
    for e, notes in rows:
        for n in notes:
            ok = False
            print(f'  LACKS {e.note.path.name}:{e.line} {e.ident}: {n}')
    own, total = spec.wording(args['sources'])
    if own is None:
        print(f"Wording: not checked, there is no {args['sources']} here")
    else:
        print(f'Wording: {total - len(own)} of {total} sentences that name a source stand in it word for word')
        for e, sentences in own:
            ok = False
            print(f"  WORDING {e.note.path.name} {e.ident}: not in the source like this: {' | '.join(sentences)}")
    with_source = [e for e, _ in rows if e.kind == 'rule']
    print(f"Decisions: {sum(1 for e in with_source if e.get('decisions'))} of {len(with_source)} rules name a decision in the vault; "
          'the others only their old source')
    sealed = [n for n in spec.notes.values() if n.type == 'decision' and n.status in SEALED]
    print(f"Seals: {sum(1 for n in sealed if n.meta.get('seal') == seal_of(n))} of {len(sealed)} decided decisions are sealed and unchanged")
    uncounted = '--no-examples' if results is None else '--examples-in' if named else '' if COUNTS else 'this Python has no sys.monitoring'
    holes = [] if uncounted else spec.uncovered(replaced)
    total = sum(len(v) for v in spec.executable.values())
    print(f'Code: {total} lines, ' + (f'which of them the examples reach is not counted ({uncounted})' if uncounted else
                                      f'{sum(len(l) for _, _, l in holes)} of them reached by no example'))
    for note, ident, lines in holes:
        ok = False
        print(f"  UNREACHED {note.path.name} [{ident}] line {', '.join(map(str, lines))}")
    if not args['no_drivers']:
        for name, verdict, text in spec.run_drivers(args['drivers']):
            ok = ok and verdict not in ('FOUND', 'CRASH')
            print(f'  {verdict:8} {name}: {text}')
        for ident, (seen, failed, apart) in sorted(spec.cases.items(), key=lambda kv: by_number(kv[0])):
            if seen == 0:
                ok = False
                print(f'  FAIL     guarantee {ident}: no driver put a case before it')
            elif apart == seen:
                ok = False
                print(f'  FAIL     guarantee {ident}: {seen} cases, none compared')
            else:
                ok = ok and failed == 0
                uncompared = f', {apart} not compared' if apart else ''
                print(f"  {'ok' if failed == 0 else 'FOUND':8} guarantee {ident}: {seen} cases{uncompared}, {failed} violated")
    agents = check_agents(Path(args['vault']).resolve().parent, Path(args['vault']).resolve())
    if agents is not None:
        names, problems = agents
        root = Path(args['vault']).resolve().parent
        print(f"Agents: AGENTS.md and {len(names)} skills ({', '.join(names)})")
        for path, line, text in problems:
            ok = False
            where = Path(path).relative_to(root).as_posix() if Path(path).is_relative_to(root) else Path(path).name
            print(f'  ERROR {where}:{line}: {text}')
    if args['with']:
        base, base_results = checked(args['vault'])
        before = {(str(note.path), b.line): v for note, b, v, _ in base_results}
        print('What the loaded decisions change:')
        changed = 0
        for note, b, verdict, detail in results:
            old = before.get((str(note.path), b.line))
            if old is not None and old != verdict:
                changed += 1
                print(f'  {note.path.name}:{b.line} [{b.owner.ident if b.owner else "-"}] before {old}, now {verdict}: {detail.splitlines()[0] if detail else ""}')
        print(f'  {changed} examples flip')
    print('Result: ' + ('ok' if ok else 'NOT ok'))
    return 0 if ok else 1


def cmd_share(args):
    """One share of what the drivers spread over the cores, as JSON on standard output, for check --share (ADR-0142).
    What a driver reports about one share of its cases counts for nothing, but a crash ends it with exit code 1: then
    there may be cases nobody looked at."""
    given = re.fullmatch(r'([1-9]\d*)/([1-9]\d*)', ' '.join(args['names']))
    if not given or int(given.group(1)) > int(given.group(2)):
        print('share needs K/N, the K-th of N shares, such as 1/4', file=sys.stderr)
        return 2
    state = state_of(args)
    spec = Spec(args['vault']).load()
    spec.share = int(given.group(1)), int(given.group(2))
    wrong = [f'ERROR {Path(path).name}:{line}: {problem}' for path, line, problem in spec.problems]
    if not wrong:
        wrong = [f'CRASH {name}: {text}' for name, verdict, text in spec.run_drivers(args['drivers']) if verdict == 'CRASH']
    if wrong:
        print('\n'.join(wrong) + '\nNo share: the vault has an error or a driver crashed', file=sys.stderr)
        return 1
    print(json.dumps({'share': spec.share, 'state': state, 'calls': spec.shared}))
    return 0


def state_of(args):
    """What a share rests on, as one sum: what the drivers read of the vault (ADR-0101), the drivers and this file."""
    files = [Path(__file__), *sorted(Path(args['drivers']).glob('*.py'))]
    return hashlib.sha256(repr([inputs(args['vault']), [(f.name, sum_of(f)) for f in files]]).encode('utf-8')).hexdigest()


def shares_of(files, state):
    """What the files that share wrote hold together: for each call of spread, in their order, the call and what every
    process gave, share after share; and '', or None and why they are not the shares of one whole of this state."""
    shares = sorted((json.loads(Path(f).read_text(encoding='utf-8')) for f in files if Path(f).is_file()), key=lambda s: s['share'])
    there = [s['share'] for s in shares]
    if not there or there != [[k + 1, there[0][1]] for k in range(there[0][1])]:
        return None, '--share needs the file of each share once, here are: ' + (', '.join(f'{k}/{n}' for k, n in there) or 'none')
    calls = [[call for call, _ in s['calls']] for s in shares]
    if any(s['state'] != state for s in shares) or any(c != calls[0] for c in calls):
        return None, ('--share needs shares of what is here: what the drivers read, a driver or spec.py is not the same as for these files, '
                      'or they are of other cases than one another')
    return [(call, [one for s in shares for one in s['calls'][i][1]]) for i, call in enumerate(calls[0])], ''


def cmd_queue(args):
    print_waiting(Spec(args['vault']))
    return 0


def cmd_register(args):
    spec = Spec(args['vault'], args['with']).load()    # the table shows nothing an example gives, so none runs
    print('| id | kind | title | chapter | source | decisions | diagnostic |')
    print('| --- | --- | --- | --- | --- | --- | --- |')
    for e, _ in spec.register():
        home = e.note.home.name if e.note.home else e.note.name
        decisions = ', '.join(links_of(e.get('decisions')))
        print(f"| {e.ident} | {e.kind} | {e.title} | {home} | {e.get('source') or ''} | {decisions} | {e.get('diagnostic') or ''} |")
    return 0


def cmd_sources(args):
    """Which numbered sentences of kern.md have a rule, by name, through the sources they name (ADR-0072), through
    a decision that names the rules carrying them (ADR-0078), or whose rest lies outside the model (ADR-0106)."""
    spec = Spec(args['vault'])
    items = kern_items(Path(args['sources']) / 'kern.md')
    named, through = kern_rules(spec, items)
    decided, outside = kern_covered(spec, items), kern_covered(spec, items, 'outside')
    for key in sorted(named):
        if key not in items:
            print(f'  ERROR there is no source kern {key[0]} Nr. {key[1]} ({named[key]})')
    sections = sorted({s for s, _ in items}, key=lambda s: [int(p) for p in s.split('.')])
    print('| section | sentences | with a rule | through its sources | through a decision | outside the model | without a rule |')
    print('| --- | --- | --- | --- | --- | --- | --- |')
    ways = (named, through, decided, outside)

    def counted(keys):
        """Each sentence once, on the first way that counts it."""
        firsts = [[k for k in keys if k in way and not any(k in w for w in ways[:i])] for i, way in enumerate(ways)]
        return firsts, [k for k in keys if not any(k in w for w in ways)]

    for s in sections:
        nrs = sorted(n for sec, n in items if sec == s)
        firsts, rest = counted([(s, n) for n in nrs])
        shown = ', '.join(str(n) for _, n in rest) if any(firsts) else 'all'
        print(f"| {s} | {len(nrs)} | {' | '.join(str(len(f)) for f in firsts)} | {shown} |")
    (have, via, put, out), rest = counted(list(items))
    print(f'{len(have)} of {len(items)} numbered sentences have a rule, {len(via)} more through the sources they name, '
          f'{len(put)} more through a decision, {len(out)} more outside the model; {len(rest)} have none.')
    return 0


def cmd_seal(args):
    spec = Spec(args['vault'])
    names = args['names'] or [n.name for n in spec.notes.values() if n.type == 'decision' and n.status in SEALED]
    for name in names:
        note = spec.notes.get(Path(name).stem)
        if note is None:
            print(f'{name}: there is no such note')
            return 1
        state = {None: 'not sealed yet', seal_of(note): 'sealed, unchanged'}.get(note.meta.get('seal'), 'CHANGED since it was sealed')
        print(f'{note.name}  seal: {seal_of(note)}  ({state})')
    return 0


def cmd_vendor(args):
    """Record the sums of the skills taken from others as they lie here now; run it after copying a newer state."""
    root = Path(args['vault']).resolve().parent
    packages, problems = vendored(root)
    if problems or not packages:
        print(problems[0][2] if problems else f'there is no {VENDORED}')
        return 1
    changed = 0
    for package, entry in packages.items():
        for skill in sorted(entry.get('skills', {})):
            folder = root / '.claude' / 'skills' / skill
            sums = {p.relative_to(folder).as_posix(): sum_of(p) for p in sorted(folder.rglob('*')) if p.is_file()}
            changed += sums != entry['skills'][skill]
            entry['skills'][skill] = sums
            print(f'{skill}: {len(sums)} files from {package}')
    (root / VENDORED).write_text(json.dumps(packages, indent=2, ensure_ascii=False) + '\n', encoding='utf-8')
    print(f'{changed} skills recorded anew; say in THIRD-PARTY.md and in vendored.json which state of the source this is')
    return 0


def cmd_run(args):
    """What the checker and the model say to one program: findings, then values per tick or the question it stops at."""
    if len(args['names']) != 1:
        print('run needs one program: a file, - for standard input, or the text itself')
        return 2
    given = args['names'][0]
    text = sys.stdin.read() if given == '-' else Path(given).read_text(encoding='utf-8') if names_a_file(given) else given
    spec = Spec(args['vault'], args['with']).load()
    for path, line, problem in spec.problems:
        print(f'ERROR {Path(path).name}:{line}: {problem}')
    if spec.problems:
        return 1
    for kind, what in answers(spec.ns, text, args['ticks']):
        if kind == 'finding':
            print(f'finding  {what.code} line {what.line}: {what.text}')
        elif kind == 'unfinished':
            print('unfinished  line {}: {}'.format(*what))
        elif kind == 'can fail':
            print('can fail  line {}: {}'.format(*what))
        elif kind == 'not determined':
            print(f'not determined  {what}')
        elif kind == 'values':
            print('values   ' + ', '.join(what))
        elif any(what):
            print('effects  ' + ', '.join(in_one_tick(effects) for effects in what))
    return 0


def answers(ns, text, ticks=None):
    """What checker and model say to one program, piece by piece, for `run` and for mcp_server.py: each finding, what is
    unfinished, which operators can fail, each question it stops at, then the value and the effects of each tick as the
    vault shows them. Without ticks only the checker."""
    text = as_block(ns, text)
    findings, undetermined = ns['check_text'](text)
    yield from (('finding', f) for f in findings)
    yield from (('unfinished', entry) for entry in ns['unfinished_text'](text))
    yield from (('can fail', entry) for entry in ns['can_fail_text'](text))
    yield from (('not determined', question) for question in undetermined)
    if ticks is None or undetermined or any(ns['is_error'](f) for f in findings):
        return
    try:
        seen = ns['run_text'](text, int(ticks))
        yield 'values', [ns['show_value'](v) for v, _ in seen]
        yield 'effects', [[ns['show_effect'](e) for e in effects] for _, effects in seen]
    except ns['Unspecified'] as stop:
        yield 'not determined', stop


def shown_effects(ns, effects):
    """The effects of one tick as an example names them under effects=: each as the vault shows it, ; between, - for none."""
    return in_one_tick([ns['show_effect'](e) for e in effects])


def in_one_tick(shown):
    return ';'.join(shown) or '-'


def names_a_file(given):
    """Whether a word of the command line names a file. The text of a program may be longer than a file name
    can be or hold characters no file name may hold; then the system refuses to look, and it names no file."""
    try:
        return Path(given).is_file()
    except (OSError, ValueError):
        return False


def cmd_gaps(args):
    """What the specification still lacks; the list work for agents is cut from."""
    spec = Spec(args['vault'])
    items = kern_items(Path(args['sources']) / 'kern.md')
    cited = set().union(*kern_rules(spec, items), kern_covered(spec, items), kern_covered(spec, items, 'outside'))
    rules = [e for e in spec.entries() if e.kind == 'rule' and e.note.status != 'dropped']
    old = [e.ident for e in rules if not e.get('decisions')]
    boxes = [f'{b.ident} ({n.name})' for n in spec.notes.values() for b in n.boxes]
    print('Gaps: what the specification still lacks')
    if items:
        print(f'  {len(set(items) - cited)} of {len(items)} numbered sentences of kern.md have no rule yet (python model/spec.py sources)')
    print(f"  {len(boxes)} parts of the language the model leaves out: {', '.join(boxes)}")
    print(f"  {len(old)} of {len(rules)} rules rest on an old file, not on a decision in the vault: {', '.join(old)}")
    print(f"  {sum(1 for n in spec.chapters if n.status != 'accepted')} of {len(spec.chapters)} chapters are not accepted")
    print_waiting(spec)
    return 0


def examples_of(spec):
    """The blocks fuga and pycon that `check` runs without --with: those of the chapters and of the notes they embed."""
    for ch in spec.chapters:
        for note in [ch] + [spec.notes[name] for _, name in ch.embeds if name in spec.notes]:
            yield from (b for b in note.blocks if b.lang in ('fuga', 'pycon'))


def size_of(want):
    """The size an example names with size=BxH (ADR-0062): (B, H); None without the attribute; False where it is not written so."""
    if 'size' not in want:
        return None
    found = SIZE.fullmatch(want['size'])
    return (int(found.group(1)), int(found.group(2))) if found else False


def sized(fn, size):
    """The size as an argument for a function of a model that takes it: the one the example names, () where it names none (ADR-0062)."""
    code = fn.__code__
    return (size or (),) if 'size' in code.co_varnames[:code.co_argcount] else ()


def as_block(ns, text):
    """The program of an example or of run is a block of modules (ADR-0075 sentence 1); a model that reads modules gets it as one."""
    return ns['Block'](text) if 'Block' in ns else text


ENDS = 30                                            # seconds `risk` gives one program of an example or one input of a session
NO_END = ['open', f'no end within {ENDS} s']         # and what a model says that does not end in them: no verdict, as at a box


class NoEnd(Exception):
    """What ran under in_time did not end."""


@contextlib.contextmanager
def in_time(seconds=ENDS):
    """Interrupt what runs in it after so many seconds and raise NoEnd: a change that repairs an endless loop brings a
    program the model before it never answers (#442). It reaches loops in Python, not one long call into C, and only
    in the main thread of a process that hears an interrupt (cmd_verdicts)."""
    over = []

    def ring():
        over.append(True)
        _thread.interrupt_main()

    clock = threading.Timer(seconds, ring)
    clock.start()
    try:
        try:
            yield
        finally:
            clock.cancel()
            clock.join()                                 # it has rung in here or never rings
    except KeyboardInterrupt:
        if not over:                                     # somebody at the keyboard
            raise
        raise NoEnd from None


def example_verdict(ns, text, ticks, size=None):
    """What the model says to the program of an example at the size it names, in the form of the verdicts of the drivers."""
    text = as_block(ns, text)
    try:
        findings, undetermined = ns['check_text'](text, *sized(ns['check_text'], size))
        codes = [f.code for f in findings]
        if any(ns['is_error'](f) for f in findings):
            return ['error', codes]
        if undetermined:
            return ['open', undetermined[0].split(':')[0]]
        session, trees = ns.get('run_session'), None     # a block with lines ;; === holds runs and versions (ADR-0076)
        if session is None:
            trees = ns['read'](text)
        seen = (session(text, ticks, *sized(session, size)) if session else
                ns['run_ticks'](trees, ticks, *sized(ns['run_ticks'], size)) if 'run_ticks' in ns else [(v, []) for v in ns['run_program'](trees, ticks)])
        verdict = [codes, [ns['show_value'](v) for v, _ in seen]]      # a vault without run_ticks has no effects
        return ['determined', verdict + ([[shown_effects(ns, e) for _, e in seen]] if any(e for _, e in seen) else [])]
    except ns['Unspecified'] as stop:
        return ['open', stop.question]
    except Exception as e:                               # noqa: BLE001 (a crash is a verdict too, as in the drivers)
        return ['crash', f'{type(e).__name__}: {e}']


def session_outcomes(spec, name, text):
    """What each input of a session says under this model, run after the inputs before it as `check` runs them: a result,
    a fault of the program (Rejected, ReadError), a stop at a question or a box (open), or another error of Python."""
    note = spec.notes.get(name)
    home = None if note is None else note.home or note
    globs = dict(home.module.__dict__ if home is not None and home.module is not None else spec.ns)
    faults = tuple(spec.ns[n] for n in ('Rejected', 'ReadError') if n in spec.ns)
    out = []
    for example in doctest.DocTestParser().get_examples(text):
        try:
            with in_time(), contextlib.redirect_stdout(io.StringIO()):
                exec(compile(example.source, '<pycon>', 'single'), globs)
            out.append(['result'])
        except NoEnd:
            out.append(NO_END)
        except spec.ns.get('Unspecified', ()) as stop:
            out.append(['open', stop.question])
        except Exception as e:                           # noqa: BLE001
            out.append(['fault' if isinstance(e, faults) else 'error', type(e).__name__])
    return out


def cmd_verdicts(args):
    """For `risk`: what the model says to every case of every driver that offers them, to every program of an example and
    to every input of a session, one JSON line each (ADR-0033). The examples are those `check` runs here and, with
    --examples-of, in that vault too; a program runs as many ticks as its longest example asks, at least four."""
    signal.signal(signal.SIGINT, signal.default_int_handler)     # started in the background, a process ignores the interrupt
    spec = Spec(args['vault']).load()
    for path, line, problem in spec.problems:
        print(f'ERROR {Path(path).name}:{line}: {problem}', file=sys.stderr)
    if spec.problems:
        return 1
    api = spec.api()
    for path in sorted(Path(args['drivers']).glob('*.py')):
        api.spread = functools.partial(spec.spread, str(path), api)
        driver = runpy.run_path(str(path))
        for case, verdict in driver['verdicts'](api) if 'verdicts' in driver else ():
            print(json.dumps([path.name, case, verdict], ensure_ascii=False))
    programs, sessions = {}, set()
    for vault in [spec] + ([Spec(args['examples_of'])] if args['examples_of'] else []):
        for b in examples_of(vault):
            if b.lang == 'fuga':
                want = b.want()
                asked = want['ticks'] if want.get('ticks', '').isdecimal() else max([len(want[k].split(',')) for k in ('value', 'effects') if k in want], default=0)
                key = (b.text, size_of(want) or None)    # the same program at another size is another case (ADR-0062)
                programs[key] = max(programs.get(key, 4), int(asked))
            else:
                sessions.add((b.note.name, b.text))
    for (text, size), ticks in sorted(programs.items(), key=lambda kv: (kv[0][0], kv[0][1] or ())):
        case = text if size is None else f'size={size[0]}x{size[1]} {text}'
        try:
            with in_time():
                verdict = example_verdict(spec.ns, text, ticks, size)
        except NoEnd:
            verdict = NO_END
        print(json.dumps(['examples', case, verdict], ensure_ascii=False))
    for name, text in sorted(sessions, key=lambda session: (by_number(session[0]), session[1])):
        sources = [e.source.rstrip('\n') for e in doctest.DocTestParser().get_examples(text)]
        for k, outcome in enumerate(session_outcomes(spec, name, text)):
            print(json.dumps(['sessions', '\n'.join([name] + sources[:k + 1]), outcome], ensure_ascii=False))
    return 0


def tree_of(root):
    """Every tracked file under a root: path -> content with plain line ends."""
    files = {}
    for name in TRACKED:
        top = Path(root) / name
        for path in [top] if top.is_file() else sorted(p for p in top.rglob('*') if p.is_file()) if top.is_dir() else []:
            parts = path.relative_to(root).parts
            if any(part in ('__pycache__', '.obsidian', '.trash') for part in parts):
                continue
            if parts[:2] == ('.claude', 'worktrees') or parts[-1] == 'settings.local.json':    # one person's checkouts and settings
                continue
            if parts[:2] in BUILT:
                continue
            files['/'.join(parts)] = path.read_bytes().replace(b'\r\n', b'\n')
    return files


def base_tree(ref, root):
    """The tracked files as they were: in a folder, or at the commit where HEAD left the git ref."""
    if Path(ref).is_dir():
        return tree_of(ref), str(ref)

    def git(*words):
        return subprocess.run(['git', '-C', str(root), *words], capture_output=True, check=True).stdout

    base = git('merge-base', ref, 'HEAD').decode().strip()
    files = {}
    with tarfile.open(fileobj=io.BytesIO(git('archive', '--format=tar', base))) as tar:
        for member in tar:
            if member.isfile() and (member.name in TRACKED or member.name.split('/')[0] in TRACKED):
                files[member.name] = tar.extractfile(member).read().replace(b'\r\n', b'\n')
    return files, f'{ref} ({base[:10]})'


def note_class(old, new):
    """The class of a change to a note of the specification or to a decision."""
    if old is None:
        return ('C', f'a new note that is already {new.status}') if new.status in FINAL else ('A', f'new, {new.status or new.type}')
    if new is None:
        if old.meta.get('id'):
            return 'STOP', 'a note is never removed; give it the status dropped or rejected'
        return ('C' if old.status in FINAL else 'B'), 'a chapter or page was removed or renamed'
    if (old.type, old.meta.get('id')) != (new.type, new.meta.get('id')):
        return 'STOP', 'the type or the id of a note changed'
    was = listed(old.meta.get('errata'))
    if listed(new.meta.get('errata'))[:len(was)] != was:
        return 'STOP', 'an entry under errata changed or went; entries only come at the end of the list (ADR-0044 sentence 6)'
    if old.type == 'decision' and old.status in SEALED and (seal_of(old) != seal_of(new) or old.meta.get('seal') != new.meta.get('seal')):
        return 'STOP', 'the text or the seal of a decided decision changed'      # also when its status changes with it
    if old.status != new.status and (old.status in FINAL or new.status in FINAL):
        return 'C', f'status {old.status} -> {new.status}'
    if old.type == 'decision' and old.status in SEALED:
        return 'C', 'the properties of a decided decision changed'
    if old.status not in FINAL:
        return 'A', f'{old.status or old.type}, not decided'
    if old.type == 'chapter':
        return 'B', 'an accepted chapter changed'
    if old.type == 'question':
        return 'C', 'an answered question changed'
    if old.wording != new.wording:
        return 'C', 'the wording of a decided note changed'
    for key in ('decisions', 'source', 'diagnostic', 'assumptions', 'grade'):
        if old.meta.get(key) != new.meta.get(key):
            return 'C', f'{key} of a decided note changed'

    def examples(note):
        return {(b.lang, ' '.join(b.attrs.split()), b.text.strip()) for b in note.blocks if b.lang in ('fuga', 'pycon')}

    lost = examples(old) - examples(new)
    if lost:
        return 'C', f'{len(lost)} example(s) of a decided note changed or were removed'
    return 'A', 'code, explanation or further examples of a decided note'


def path_class(rel, old, new):
    """(class, reason) for one changed file; old or new is None when the file is new or gone."""
    if rel.startswith(HISTORY):
        if new is None:
            return 'STOP', 'the history is never removed'
        if old is not None and rel.startswith(PACKAGES) and not new.startswith(old):
            return 'STOP', 'the document of a topic package changed other than by text at its end (ADR-0043 sentence 10)'
        return ('A', 'a new working file') if old is None else ('B', 'an existing file of the history changed')
    if any(rel == j or (j.endswith('/') and rel.startswith(j)) for j in JUDGE):
        return 'B', 'the judge and the rules of work'
    if rel.startswith(OWNED):
        return 'C', 'what the product is for and its terms'
    if rel.startswith(ENGINE):
        return engine_class(rel, old, new)
    if rel.startswith(SPIKES):
        return spike_class(rel)
    if rel.startswith(('docs/spec/', 'docs/decisions/')) and rel.endswith('.md'):
        return note_class(*(None if text is None else parse_note(Path(rel), text.decode('utf-8')) for text in (old, new)))
    return 'B', 'a path the classes do not know'


def engine_class(rel, old, new):
    """(class, reason) for one changed file under engine/ (ADR-0060)."""
    if rel == STOPS and old is not None and new is not None:
        left = iter(old.split(b'\n'))
        if all(line in left for line in new.split(b'\n')):          # what stays, in its order: only lines went
            return 'A', 'the engine stops for fewer reasons (ADR-0060 sentence 3)'
        return 'B', 'the engine stops for a reason more or another (ADR-0060 sentence 4)'
    if rel.startswith(COMPARISON):
        return 'B', 'the comparison of the engine with the model (ADR-0060 sentence 4)'
    *folders, name = rel.split('/')
    if name == 'README.md' or (name.endswith('.rs') and ENGINE_CODE & set(folders)):
        return 'A', 'code or a README of the engine (ADR-0060 sentence 2)'
    return 'B', 'what the engine is judged against or built from (ADR-0060 sentence 4)'


def spike_class(rel):
    """(class, reason) for one changed file under spikes/ (ADR-0087)."""
    *folders, name = rel.split('/')
    if name == 'README.md' or (name.endswith('.rs') and ENGINE_CODE & set(folders)):
        return 'A', 'code or a README of a spike (ADR-0087 sentence 1)'
    return 'B', 'what a spike is built from, or a file the classes of the spikes do not know (ADR-0087 sentence 2)'


def fingerprint(vault, drivers, other):
    """What the model under a vault says to every case of the drivers, to the programs of the examples and to the inputs
    of the sessions of both vaults, or None if it cannot say."""
    out = subprocess.run([sys.executable, '-I', __file__, 'verdicts', '--vault', str(vault), '--drivers', str(drivers),
                          '--examples-of', str(other)], capture_output=True, text=True, encoding='utf-8')
    if out.returncode != 0:
        return None
    return {(driver, case): verdict for driver, case, verdict in map(json.loads, out.stdout.splitlines())}


def cmd_risk(args):
    """The class of the change between a base and the files here.

    Verdicts count for the cases of the drivers, each side judging its own, and for every program of an example that
    `check` runs on either side, judged by the model before and by the model after (ADR-0033).

    A: growth. Nothing decided is touched, and no verdict the model already gave changes; programs the
       model did not contain yet, that stopped at a box, or that it did not end within ENDS seconds, may get a verdict.
    B: the judge and the rules of work change, or a verdict already given changes.
    C: something decided is touched, a status is given that only Johannes gives, a program that
       stopped at an open question gets a verdict, or an input of a session that stopped at an open
       question gets a result or a fault of the program.
    STOP: something that never happens: history or a note removed, the text of a decided decision changed,
          the document of a topic package changed other than at its end, an entry under errata changed or removed.

    Under engine/ (ADR-0060), Rust code in a folder src, tests, benches or examples and a README.md are A, outside the
    comparison with the model under engine/conformance/; so is a change after which the list of reasons to stop only lacks
    lines. Every other change there is B. Under spikes/ (ADR-0087), Rust code in such a folder and a README.md are A, every
    other change there is B. What Cargo builds into engine/target/ and spikes/target/ is not seen."""
    root = Path(args['vault']).resolve().parent
    if not args['base']:
        print('risk needs --base: a git ref such as origin/main, or a folder')
        return 2
    old, name = base_tree(args['base'], root)
    new = tree_of(root)
    def ident(rel, files):
        found_id = re.search(rb'^id: (\S+)\s*$', files[rel], re.M) if rel.startswith(('docs/spec/', 'docs/decisions/')) else None
        return found_id.group(1) if found_id else None

    arrived = {ident(rel, new): rel for rel in new if rel not in old and ident(rel, new)}
    found = []
    for rel in sorted(set(old) | set(new)):
        if old.get(rel) == new.get(rel):
            continue
        if rel not in new and ident(rel, old) in arrived:                # the same id lives on under another path
            there = arrived[ident(rel, old)]
            was, now = parse_note(Path(rel), old[rel].decode('utf-8')), parse_note(Path(there), new[there].decode('utf-8'))
            moved, changed = 'C' if was.status in FINAL else 'A', note_class(was, now)    # a move hides no stop
            found.append((changed[0], f'moved to {there}; {changed[1]}', rel) if ORDER.index(changed[0]) > ORDER.index(moved)
                         else (moved, f'moved to {there}', rel))
            continue
        found.append(path_class(rel, old.get(rel), new.get(rel)) + (rel,))
    lines = []
    if not args['no_verdicts']:
        with tempfile.TemporaryDirectory(prefix='fugator-base-') as tmp:
            for rel, content in old.items():
                if rel.startswith(('docs/', 'model/')) and not rel.startswith(HISTORY):
                    (Path(tmp) / rel).parent.mkdir(parents=True, exist_ok=True)
                    (Path(tmp) / rel).write_bytes(content)
            drivers = root / 'model' / 'drivers'
            before = fingerprint(Path(tmp) / 'docs', drivers, root / 'docs')
            after = fingerprint(root / 'docs', drivers, Path(tmp) / 'docs')
        if before is None or after is None:
            found.append(('B', 'the model does not load or a driver crashes on one side, so verdicts cannot be compared', 'model'))
        else:
            endless = [[case for case, v in side.items() if v == NO_END] for side in (before, after)]
            questions = {Path(rel).stem for rel, text in old.items()
                         if rel.startswith('docs/spec/') and rel.endswith('.md') and re.search(rb'^type: question\s*$', text, re.M)}
            inputs = {case: v for case, v in before.items() if case[0] == 'sessions'}      # sentence 3: only their stops count
            before = {case: v for case, v in before.items() if case[0] != 'sessions'}
            given = {case: v for case, v in before.items() if v[0] != 'open'}
            changed = [case for case, v in given.items() if after.get(case, ['open'])[0] != 'open' and after[case] != v]
            withdrawn = [case for case in given if after.get(case, ['open'])[0] == 'open']
            new_given = [case for case, v in after.items() if case[0] != 'sessions' and v[0] != 'open' and case not in given]
            answered = [case for case in new_given if before.get(case, ['open', ''])[1] in questions]
            told = [case for case, v in inputs.items() if v[0] == 'open' and v[1] in questions
                    and after.get(case, ['open'])[0] in ('result', 'fault')]
            examples = sum(1 for case in after if case[0] == 'examples')
            cases = sum(1 for case in after if case[0] not in ('examples', 'sessions'))
            lines.append(f'Verdicts: {cases} cases of the drivers, {examples} programs of examples, {len(inputs)} inputs of sessions; '
                         f'{len(new_given)} newly given, {len(changed)} changed, {len(withdrawn)} withdrawn')

            def shown(case):
                if case[0] == 'sessions':
                    note, *so_far = case[1].split('\n')               # its note, then its inputs up to this one
                    return f'{note}: {so_far[-1]}'
                return ' '.join(str(case[1]).split())

            if any(endless):
                lines.append(f'  {NO_END[1]}: {len(endless[0])} before, {len(endless[1])} now')
                lines += [f'    {side}: {shown(case)}' for side, found_there in zip(('before', 'now'), endless) for case in found_there]
            for case in (answered + told + changed + withdrawn)[:5]:
                lines.append(f'  {shown(case)}: before {json.dumps(inputs.get(case, before.get(case, ["open"])), ensure_ascii=False)}, '
                             f'now {json.dumps(after.get(case, ["open"]), ensure_ascii=False)}')
            if answered:
                stops = sorted({before[case][1] for case in answered}, key=by_number)
                found.append(('C', f"{len(answered)} programs that stopped at an open question ({', '.join(stops)}) now get a verdict; "
                                   'a question is answered by a decision', 'model'))
            if told:
                stops = sorted({inputs[case][1] for case in told}, key=by_number)
                found.append(('C', f"{len(told)} inputs of sessions that stopped at an open question ({', '.join(stops)}) now give a "
                                   'result or a fault of the program; a question is answered by a decision', 'model'))
            if changed or withdrawn:
                found.append(('B', f'{len(changed) + len(withdrawn)} verdicts the model already gave change', 'model'))
    worst = max((c for c, _, _ in found), key=ORDER.index, default='A')
    print(f'Risk against {name}: {len(found)} findings')
    for cls, reason, rel in sorted(found, key=lambda f: (-ORDER.index(f[0]), by_number(f[2]))):
        if cls != 'A' or args['verbose']:
            print(f'  {cls:4} {rel}: {reason}')
    quiet = sum(1 for c, _, _ in found if c == 'A')
    if quiet and not args['verbose']:
        print(f'  A    {quiet} changes that touch nothing decided (-v lists them)')
    for line in lines:
        print(line)
    print(f'Class: {worst}')
    return 1 if worst == 'STOP' else 0


INPUTS = ('model code and examples', 'small programs', 'corpus', 'expectations', 'tools')
UNREAD = ('model/selftest.py', 'model/mcp_server.py')    # under model/, but neither the drivers nor mutation.py nor a verdict reads them (ADR-0185)


def tool_files(root):
    """The files under model/ which the drivers, mutation.py and the verdicts of risk read, by their path."""
    return {path.relative_to(root).as_posix(): path.read_bytes().replace(b'\r\n', b'\n') for path in sorted((root / 'model').rglob('*'))
            if path.is_file() and '__pycache__' not in path.parts and path.relative_to(root).as_posix() not in UNREAD}


def inputs(vault):
    """What the drivers, mutation.py and the verdicts of risk read, as one sum per part (ADR-0101): every block of
    python, pycon or fuga of every note with its attributes, and what each chapter needs and embeds; every block
    small; the files of the corpus; the expectations of decided decisions; every file under model/ beside the vault but
    those in UNREAD.
    The wording, the status and every other line of a note are not in it, nor are the notes without such blocks:
    neither the model nor a driver reads them."""
    spec = Spec(vault)
    root = Path(vault).resolve().parent
    sums = {part: hashlib.sha256() for part in INPUTS}

    def add(part, *words):
        for word in words:
            sums[part].update((word if isinstance(word, bytes) else str(word).encode('utf-8')) + b'\0')

    for name, note in sorted(spec.notes.items()):
        if note.type == 'chapter':                      # its blocks and embeds in their order, which is the order they load in
            order = sorted([(b.line, 'block', i) for i, b in enumerate(note.blocks) if b.lang in ('python', 'pycon', 'fuga')]
                           + [(line, 'embed', target) for line, target in note.embeds], key=lambda entry: entry[0])
            add('model code and examples', 'chapter', name, links_of(note.meta.get('needs')), [entry[1:] for entry in order])
        for b in note.blocks:
            if b.lang in ('python', 'pycon', 'fuga'):
                add('model code and examples', name, note.type, b.lang, b.attrs, b.text)
            elif b.lang == 'small':
                add('small programs', name, b.attrs, b.text)
    home = spec.vault / 'brainstorming'
    for folder in CORPUS:
        for path in sorted(p for p in (home / folder).rglob('*') if p.is_file()):
            add('corpus', path.relative_to(home).as_posix(), path.read_bytes().replace(b'\r\n', b'\n'))
    add('expectations', sorted(spec.expectations().items()))
    for rel, content in tool_files(root).items():
        add('tools', rel, content)
    return {part: s.hexdigest() for part, s in sums.items()}


def cmd_unchanged(args):
    """Whether what the drivers, mutation.py and the verdicts of risk read is the same as at a base (ADR-0101). The model
    and the drivers are determined, so where it is the same, they give what they gave at the base. Exit code 0 if it is
    the same, 1 if a part changed or the base cannot be read."""
    root = Path(args['vault']).resolve().parent
    if not args['base']:
        print('unchanged needs --base: a git ref such as origin/main, or a folder')
        return 2
    old, name = base_tree(args['base'], root)
    with tempfile.TemporaryDirectory(prefix='fugator-base-') as tmp:
        for rel, content in old.items():
            if rel.startswith(('docs/', 'model/')):
                (Path(tmp) / rel).parent.mkdir(parents=True, exist_ok=True)
                (Path(tmp) / rel).write_bytes(content)
        (Path(tmp) / 'docs').mkdir(exist_ok=True)
        before = inputs(Path(tmp) / 'docs')
    after = inputs(args['vault'])
    changed = [part for part in INPUTS if before[part] != after[part]]
    print(f'Base: {name}')
    print('Inputs of the drivers, mutation and the verdicts of risk: ' + (f"changed: {', '.join(changed)}" if changed else 'the same'))
    return 1 if changed else 0


def with_room(fn, *args):
    """What fn(*args) gives, computed in a thread with ROOM bytes of stack: the main thread of Windows has too little for
    1000 calls inside each other."""
    out = []

    def work():
        try:
            out.append((fn(*args), None))
        except BaseException as e:                       # noqa: BLE001 (raised again below)
            out.append((None, e))

    before = threading.stack_size(ROOM)
    thread = threading.Thread(target=work, daemon=True)
    thread.start()
    threading.stack_size(before)
    thread.join()
    if out[0][1] is not None:
        raise out[0][1]
    return out[0][0]


def main(argv):
    cmd = argv[1] if len(argv) > 1 and not argv[1].startswith('-') else 'check'
    valued = ('--vault', '--drivers', '--sources', '--with', '--ticks', '--base', '--examples-of', '--examples-in', '--share')    # each takes the word after it
    switches = valued + ('--no-verdicts', '--no-drivers', '--no-examples', '-v')    # only these: a program may begin with -

    def option(name, default):
        return argv[argv.index(name) + 1] if name in argv else default

    vault = option('--vault', 'docs')
    taken = {i + 1 for i, a in enumerate(argv) if a in valued}
    args = {'vault': vault, 'drivers': option('--drivers', str(Path(__file__).resolve().parent / 'drivers')),
            'sources': option('--sources', str(Path(vault) / 'brainstorming')),
            'with': [argv[i + 1] for i, a in enumerate(argv) if a == '--with'],
            'share': [argv[i + 1] for i, a in enumerate(argv) if a == '--share'],
            'examples_in': [argv[i + 1] for i, a in enumerate(argv) if a == '--examples-in'],
            'names': [a for i, a in enumerate(argv) if i >= 2 and i not in taken and a not in switches],
            'ticks': option('--ticks', '4'), 'base': option('--base', ''), 'examples_of': option('--examples-of', ''),
            'no_verdicts': '--no-verdicts' in argv,
            'no_drivers': '--no-drivers' in argv, 'no_examples': '--no-examples' in argv, 'verbose': '-v' in argv}
    commands = {'check': cmd_check, 'queue': cmd_queue, 'register': cmd_register, 'sources': cmd_sources, 'seal': cmd_seal,
                'run': cmd_run, 'gaps': cmd_gaps, 'risk': cmd_risk, 'verdicts': cmd_verdicts, 'vendor': cmd_vendor,
                'unchanged': cmd_unchanged, 'share': cmd_share}
    if cmd not in commands:
        print(__doc__)
        return 2
    return cmd_verdicts(args) if cmd == 'verdicts' else with_room(commands[cmd], args)    # in_time interrupts the main thread only


if __name__ == '__main__':
    sys.stdout.reconfigure(encoding='utf-8', errors='replace')    # a Windows console may not be UTF-8
    sys.exit(main(sys.argv))
