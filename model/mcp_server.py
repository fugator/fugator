#!/usr/bin/env python3
"""mcp_server.py: ask the model of Fuga over MCP, the Model Context Protocol, from any program that speaks it.

    python model/mcp_server.py [--vault DIR] [--limit SECONDS]

A client starts this command and writes one message per line to its standard input; the answers come on standard
output. It needs no package. Such an entry in the settings of a client is enough, with the path of the checkout:

    {"mcpServers": {"fuga": {"command": "python", "args": ["/path/to/fugator/model/mcp_server.py"]}}}

Three tools: `check` and `run` give what `python model/spec.py run` gives, as data; `rule` gives the note of a rule
or a question, what a part is that the model leaves out, or the notes that name a word. The server says nothing about
Fuga by itself and writes nothing to disk.

Every call loads the specification anew in a process of its own. That takes a second or two, and in return an answer
always follows the notes as they lie there now, and a program that never ends or crashes the model costs only its call.

It speaks revision 2026-07-28 of the protocol, in which every request stands alone, and still answers the handshake
`initialize` of older clients.
"""
import sys

sys.dont_write_bytecode = True

import faulthandler                          # noqa: E402
import json                                  # noqa: E402
import os                                    # noqa: E402
import subprocess                            # noqa: E402
import threading                             # noqa: E402
import time                                  # noqa: E402
from concurrent.futures import ThreadPoolExecutor    # noqa: E402
from pathlib import Path                     # noqa: E402

sys.path.insert(0, str(Path(__file__).resolve().parent))
import spec as tool                          # noqa: E402

NOW, BEFORE = '2026-07-28', ('2025-11-25', '2025-06-18')    # what it speaks, and what it still answers after `initialize`
VERSION, SERVER = 'io.modelcontextprotocol/protocolVersion', 'io.modelcontextprotocol/serverInfo'
NAME = {'name': 'fuga-model', 'version': '0.1.0'}
TICKS = 600                                  # the most ticks one call computes
LONGEST = 15000                              # the most characters of a note in one answer; "next" says where the rest begins
MOST = 30                                    # the most notes a search gives
ABOUT = ('The executable specification of the programming language Fuga. Do not guess what a Fuga program gives: check it and '
         'run it. "not_determined" is no error of the program: there the specification does not say, or the model leaves a part '
         'of the language out. The notes are written in German.')
PROGRAM = {'type': 'string', 'description': 'The text of the program.'}
TOOLS = [{'name': name, 'description': says, 'annotations': {'readOnlyHint': True, 'openWorldHint': False},
          'inputSchema': {'type': 'object', 'properties': takes, 'required': [next(iter(takes))], 'additionalProperties': False}}
         for name, says, takes in (
    ('check', 'What the checker says to a Fuga program: "findings" with code, line and text, where "error" tells an error from a '
     'hint, "unfinished", its holes and missing cases, "can_fail", the operators in which something can fail, and '
     '"not_determined", the questions it stops at. The tool rule explains a code or a question.', {'program': PROGRAM}),
    ('run', 'Checks a Fuga program and, if it has no error, computes it: beside what check gives, "ticks" with the value and the '
     'effects of each tick, as Fuga writes them.',
     {'program': PROGRAM, 'ticks': {'type': 'integer', 'minimum': 1, 'maximum': TICKS, 'default': 4}}),
    ('rule', 'Why something holds: the note of a rule (LET-03), a question (NR-60) or a decision (ADR-0052), with wording and '
     'examples; what a part is that the model leaves out (library), as "not_determined" names it before the colon. For any other '
     'word, such as a code (E-NAME-01) or a name of the language: the notes that name it. A long note comes in pieces: where '
     '"next" is a number, ask again with it as "start".',
     {'name': {'type': 'string', 'description': 'The id of a note, the name of a part left out, or a word to look for.'},
      'start': {'type': 'integer', 'minimum': 0, 'default': 0, 'description': 'The character of a note to begin at.'}}))]


# ---- the answers of the model, in a process of their own -------------------------------------------

def said(spec, program, ticks=None):
    """What `run` of spec.py prints, as data."""
    out = {'findings': [], 'unfinished': [], 'can_fail': [], 'not_determined': []}
    for kind, what in tool.answers(spec.ns, program, ticks):
        if kind == 'finding':
            out['findings'].append({'code': what.code, 'line': what.line, 'text': what.text, 'error': bool(spec.ns['is_error'](what))})
        elif kind in ('unfinished', 'can fail'):
            out[kind.replace(' ', '_')].append({'line': what[0], 'text': what[1]})
        elif kind == 'not determined':
            out['not_determined'].append(str(what))
        elif kind == 'values':
            values = what
        else:
            out['ticks'] = [{'value': value, 'effects': effects} for value, effects in zip(values, what)]
    return out


def rule(spec, name, start):
    """The note of this name, the box of a part the model leaves out, or the notes that name the word: first those whose
    title, wording or code of a finding does."""
    note = spec.notes.get(name)
    if note:
        text = '\n'.join(note.lines[note.start + 1:]).strip()
        end = start + LONGEST
        return {**head(note), 'text': text[start:end], 'next': end if end < len(text) else None}
    for box in (box for other in spec.notes.values() for box in other.boxes if box.ident == name):
        return {'name': name, 'type': 'missing part', 'in': box.note.name, 'text': box.wording}
    word = name.lower()
    found = [note for note in spec.notes.values() if note.entry and word in '\n'.join(note.lines).lower()]
    found.sort(key=lambda note: word not in f"{note.meta.get('title')} {note.wording} {note.meta.get('diagnostic')}".lower())
    return {'named_in': [{**head(note), 'wording': note.wording} for note in found[:MOST]], 'notes_left_out': max(0, len(found) - MOST)}


def head(note):
    return {'name': note.name, 'type': note.type, 'title': note.meta.get('title'), 'status': note.meta.get('status')}


def answer(vault, asked):
    """The answer to one call, as (data, whether it is a fault)."""
    name, given = asked['name'], asked['arguments']
    spec = tool.Spec(vault)
    if not spec.chapters:
        return f'there is no specification under {vault}', True
    if name == 'rule':
        return rule(spec, given['name'].strip(), given.get('start', 0)), False
    spec.load()
    if spec.problems:
        problems = '; '.join(f'{Path(path).name}:{line}: {text}' for path, line, text in spec.problems)
        return f'the specification does not load: {problems}', True
    return said(spec, given['program'], given.get('ticks', 4) if name == 'run' else None), False


def compute(vault, limit):
    """The process of one call: reads it, answers it, and ends itself when the time is up, also when nobody waits any more."""
    sys.stderr = sys.stderr or open(os.devnull, 'w')    # a client may start the server without one
    faulthandler.dump_traceback_later(limit, exit=True)
    asked, out = json.loads(sys.stdin.read()), sys.stdout
    sys.stdout = sys.stderr                  # what the model prints belongs to no answer
    try:
        reply = tool.with_room(answer, vault, asked)
    except Exception as e:                   # noqa: BLE001 (whatever the model raises is an answer)
        reply = f'the model crashed, which is a fault of the model and not of the program: {type(e).__name__}: {e}', True
    out.write(json.dumps(reply))
    out.flush()


# ---- the protocol ------------------------------------------------------------------------------------

def wrong(name, given):
    """What is wrong with the arguments of a call, or None."""
    takes = next(t for t in TOOLS if t['name'] == name)['inputSchema']
    text, numbers = takes['required'][0], {key: value for key, value in given.items() if key in ('ticks', 'start')}
    if not isinstance(given.get(text), str) or not given[text].strip():
        return f'{name} needs "{text}", a text that is not empty'
    if set(given) - set(takes['properties']):
        return f"{name} takes only {', '.join(takes['properties'])}"
    if any(type(number) is not int or number < 0 for number in numbers.values()) or not 1 <= numbers.get('ticks', 1) <= TICKS:
        return f'ticks is a whole number from 1 to {TICKS}, start one from 0 on'
    return None


def is_id(value):
    return isinstance(value, (str, int))


class Server:
    def __init__(self, vault, limit):
        self.vault, self.limit = vault, limit
        self.lock, self.running = threading.Lock(), {}    # id of a call -> its process, None before it starts

    def serve(self, lines):
        """Until the client closes the input; the calls it made before still get their answers, each within its limit."""
        with ThreadPoolExecutor(4) as pool:
            for line in lines:
                if line.strip():
                    self.take(line, pool)

    def take(self, line, pool):
        """One line of the client. A notification gets no answer, whatever it holds."""
        try:
            asked = json.loads(line)
        except (ValueError, RecursionError):
            return self.refuse(None, -32700, 'Parse error')
        ident = asked.get('id') if isinstance(asked, dict) else None
        if not isinstance(asked, dict) or not isinstance(asked.get('method'), str) or 'id' in asked and not is_id(ident):
            return self.refuse(ident if is_id(ident) else None, -32600, 'Invalid request')
        params = asked['params'] = asked.get('params') or {}
        sound = isinstance(params, dict) and all(isinstance(params.get(key) or {}, dict) for key in ('_meta', 'arguments'))
        if 'id' in asked:
            return self.handle(asked, pool) if sound else self.refuse(ident, -32602, 'params, _meta and arguments are objects')
        if sound and asked['method'] == 'notifications/cancelled' and is_id(params.get('requestId')):
            self.take_back(params['requestId'])

    def handle(self, asked, pool):
        ident, method, params = asked['id'], asked['method'], asked['params']
        revision = (params.get('_meta') or {}).get(VERSION, NOW)
        if revision != NOW:
            return self.refuse(ident, -32022, 'Unsupported protocol version', {'supported': [NOW], 'requested': revision})
        if method == 'tools/call':
            if params.get('name') not in [t['name'] for t in TOOLS]:
                return self.refuse(ident, -32602, f"Unknown tool: {params.get('name')}")
            with self.lock:
                twice = ident in self.running
                self.running.setdefault(ident)
            if twice:
                return self.refuse(ident, -32600, 'A call with this id is still running')
            pool.submit(self.call, asked)
        elif method == 'tools/list':
            self.result(asked, {'tools': TOOLS})
        elif method == 'server/discover':
            self.result(asked, {'supportedVersions': [NOW], 'capabilities': {'tools': {}}, 'instructions': ABOUT})
        elif method == 'initialize':
            wanted = params.get('protocolVersion')
            self.result(asked, {'protocolVersion': wanted if wanted in BEFORE else BEFORE[0], 'capabilities': {'tools': {}},
                                'serverInfo': NAME, 'instructions': ABOUT})
        elif method == 'ping':
            self.result(asked, {})
        else:
            self.refuse(ident, -32601, f'Method not found: {method}')

    def send(self, ident, reply):
        with self.lock:
            print(json.dumps({'jsonrpc': '2.0', 'id': ident, **reply}), flush=True)

    def refuse(self, ident, code, message, data=None):
        self.send(ident, {'error': {'code': code, 'message': message, **({'data': data} if data else {})}})

    def result(self, asked, data):
        """A request that names its revision gets the fields this revision adds."""
        if VERSION in (asked['params'].get('_meta') or {}):
            data = {'resultType': 'complete', **data, '_meta': {SERVER: NAME}}
            if asked['method'] in ('server/discover', 'tools/list'):
                data.update(ttlMs=3600000, cacheScope='public')
        self.send(asked['id'], {'result': data})

    def call(self, asked):
        """Carry out one call; one that the client took back gets no answer."""
        name, given = asked['params']['name'], asked['params'].get('arguments') or {}
        fault = wrong(name, given)
        data, fault = (fault, True) if fault else self.ask(asked['id'], {'name': name, 'arguments': given})
        with self.lock:
            if self.running.pop(asked['id'], self) is self:
                return
        text = data if fault else json.dumps(data, ensure_ascii=False)
        self.result(asked, {'content': [{'type': 'text', 'text': text}],
                            **({} if fault else {'structuredContent': data}), 'isError': fault})

    def ask(self, ident, question):
        """The answer of a process of its own, as (data, whether it is a fault)."""
        begun = time.monotonic()
        try:
            with self.lock:
                if ident not in self.running:
                    return None, True
                process = self.running[ident] = subprocess.Popen(
                    [sys.executable, '-I', __file__, '--answer', '--vault', self.vault, '--limit', str(self.limit)],
                    stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, encoding='utf-8',
                    creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0))    # Windows would open one for each call
            out, _ = process.communicate(json.dumps(question))
            if out:
                return json.loads(out)
        except Exception as e:               # noqa: BLE001 (every call gets an answer)
            return f'the process of the model gave no answer: {type(e).__name__}: {e}', True
        if time.monotonic() - begun >= self.limit:        # its clock ended it
            return f'no answer within {self.limit:g} seconds: try fewer ticks or a smaller program', True
        return f'the process of the model ended with {process.returncode}; its messages stand on the standard error of the server', True

    def take_back(self, ident):
        with self.lock:
            process = self.running.pop(ident, None)
            if process:
                process.kill()


def main(argv):
    def option(name, default):
        return argv[argv.index(name) + 1] if name in argv else default

    vault, limit = option('--vault', str(Path(__file__).resolve().parent.parent / 'docs')), float(option('--limit', '20'))
    if '--answer' in argv:
        compute(vault, limit)
    else:
        Server(vault, limit).serve(sys.stdin)
    return 0


if __name__ == '__main__':
    sys.stdin.reconfigure(encoding='utf-8', errors='replace')
    sys.stdout.reconfigure(encoding='utf-8', newline='\n')
    sys.exit(main(sys.argv))
