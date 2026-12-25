"""damage.py: copies of a program with one thing broken, for the source `damaged` of model.py, and of what stands in a
file, for its source `files`.

A text half written is the normal case in live coding, and hardly an example is one. So each program is copied
once per kind of damage in KINDS, with one thing gone, changed, doubled or swapped. The model and the engine must
say the same to the copy as to any other program (ADR-0054); this file says nothing about what that is.

Where the damage falls is drawn from the seed, the round, its kind and the text of the program, and from nothing
else: the same commit gives the same copies on every machine, and a new example or a new kind of damage changes
no copy of another.
"""
import random
import re

SEED = 1                        # the copies every run of the comparison sees; another seed gives others, for a hunt
ROUNDS = 1                      # copies per kind of damage and program
ROUNDS_OF_A_FILE = 20           # the same for what stands in a file, for each of the ROUNDS

OPENING, CLOSING = '([{', ')]}'
BLANK = ' \t\r\n'               # what stands between tokens; written out, as Python's isspace grows with Unicode
# What a changed character becomes: digits and signs of numbers, what separates, brackets, quotes and letters, and
# beyond ASCII a letter, a minus, a digit and a space.
CHARACTERS = '0123456789.-+eE_:/?!<>"\\;()[]{}, \t\r\n\'#@aBz\u00e9\u2212\u0663\u00a0'


def tokens(text):
    """(kind, start, end) of every bracket, string and leaf of the text, without its comments."""
    out, i = [], 0
    while i < len(text):
        c, start = text[i], i
        i += 1
        if c in OPENING + CLOSING:
            out.append(('bracket', start, i))
        elif c == ';':
            while i < len(text) and text[i] != '\n':
                i += 1
        elif c == '"':
            while i < len(text) and text[i] != '"':
                i += 2 if text[i] == '\\' else 1
            i = min(i + 1, len(text))
            out.append(('string', start, i))
        elif c not in BLANK:
            while i < len(text) and text[i] not in BLANK + OPENING + CLOSING + '";':
                i += 1
            out.append(('leaf', start, i))
    return out


def is_literal(token, text):
    kind, start, end = token
    return kind == 'string' or bool(re.match(r'[-+.]?[0-9]|:', text[start:end]))


def without(text, token):
    return text[:token[1]] + text[token[2]:]


def changed(text, at, draw):
    return text[:at] + draw([c for c in CHARACTERS if c != text[at]]) + text[at + 1:]


def swapped(text, one, other):
    (_, a, b), (_, c, d) = one, other
    return text[:a] + text[c:d] + text[b:c] + text[a:b] + text[d:]


def bracket_gone(text, found, draw):
    return without(text, draw([t for t in found if t[0] == 'bracket']))


def bracket_changed(text, found, draw):
    at = draw([t for t in found if t[0] == 'bracket'])[1]
    return text[:at] + draw([c for c in OPENING + CLOSING if c != text[at]]) + text[at + 1:]


def literal_changed(text, found, draw):
    _, start, end = draw([t for t in found if is_literal(t, text)])
    return changed(text, draw(range(start, end)), draw)


def leaf_changed(text, found, draw):
    _, start, end = draw([t for t in found if t[0] != 'bracket'])
    return changed(text, draw(range(start, end)), draw)


def leaf_gone(text, found, draw):
    return without(text, draw([t for t in found if t[0] != 'bracket']))


def leaf_doubled(text, found, draw):
    _, start, end = draw([t for t in found if t[0] != 'bracket'])
    return text[:end] + ' ' + text[start:end] + text[end:]


def neighbours_swapped(text, found, draw):
    return swapped(text, *draw(list(zip(found, found[1:]))))


def two_swapped(text, found, draw):
    first = draw(range(len(found)))
    second = draw([k for k in range(len(found)) if k != first])
    return swapped(text, found[min(first, second)], found[max(first, second)])


def character_gone(text, found, draw):
    at = draw(range(len(text)))
    return text[:at] + text[at + 1:]


def character_added(text, found, draw):
    at = draw(range(len(text) + 1))
    return text[:at] + draw(CHARACTERS) + text[at:]


def a_stretch(text, draw):
    """(where a short stretch of the text begins, where it ends)."""
    start = draw(range(len(text)))
    return start, min(len(text), start + 1 + draw(range(8)))


def stretch_doubled(text, found, draw):
    start, end = a_stretch(text, draw)
    return text[:end] + text[start:end] + text[end:]


def stretch_gone(text, found, draw):
    start, end = a_stretch(text, draw)
    return text[:start] + text[end:]


def any_changed(text, found, draw):
    return changed(text, draw(range(len(text))), draw)


KINDS = (bracket_gone, bracket_changed, literal_changed, leaf_changed, leaf_gone, leaf_doubled, neighbours_swapped,
         two_swapped, character_gone, character_added)


def breakable(text):
    """(what may be damaged, what stays): in a block of modules or versions only what stands before its first line
    `;; ---` or `;; ===` and the line end before that, in a block with a script `;; @` nothing. These lines are no
    Fuga: the tool that reads the block rejects one that does not fit the rest, so such a copy would be no program."""
    lines = text.splitlines(keepends=True)
    if any(line.split()[:2] == [';;', '@'] for line in lines):
        return '', text
    first = next((k for k, line in enumerate(lines) if line.strip().startswith((';; ---', ';; ==='))), len(lines))
    before, after = ''.join(lines[:first]), ''.join(lines[first:])
    whole = len(before.rstrip('\r\n')) if after else len(before)
    return before[:whole], before[whole:] + after


def copies(program, seed=SEED, rounds=ROUNDS):
    """The damaged copies of a program, each another text than the program."""
    text, rest = breakable(program)
    if not text:
        return                                         # a script, say: not even a character in front of it
    for copy in broken(text, tokens(text), KINDS, f'{seed}', program, rounds):
        yield copy + rest


def copies_of_a_file(content, seed=SEED, rounds=ROUNDS):
    """The same of what stands in a file that a program reads; it is no Fuga, so any character of it may break."""
    kinds = (character_gone, character_added, any_changed, stretch_doubled, stretch_gone)
    for copy in broken(content, [], kinds, f'{seed}', content, ROUNDS_OF_A_FILE * rounds):
        if not re.search('[eE][-+]?[0-9]{4}', copy):   # the model writes out all the digits of such a number
            yield copy


def broken(text, found, kinds, seed, name, rounds):
    for k in range(rounds):
        for kind in kinds:
            rnd = random.Random(f'{seed} {k} {kind.__name__} {name}')
            try:
                copy = kind(text, found, lambda things, rnd=rnd: things[rnd.randrange(len(things))])
            except ValueError:                         # nothing there to draw from: a program without a literal
                continue
            if copy != text:
                yield copy
