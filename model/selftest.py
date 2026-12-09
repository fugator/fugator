#!/usr/bin/env python3
"""selftest.py: build one defect at a time into a copy of the repository and see whether check reports it;
then make one change at a time and see whether risk gives it the right class.

A check that never fails shows nothing. Every defect below is something `spec.py check` exists
to find. The self-test fails when check stays silent about one of them, when it complains about
the unchanged copy, or when `spec.py risk` puts a change into the wrong class.

    python model/selftest.py [--sources DIR] [--jobs N] [--only WORD] [-v]

The defects are chosen from whatever the vault holds (the first rule with a diagnostic, the
first sealed decision, …), so they keep working while the specification grows. The copies live
in the temporary folder of the system and are removed afterwards; nothing is written into the
repository. Standard library only.
"""
import sys

sys.dont_write_bytecode = True

import os                                            # noqa: E402
import re                                            # noqa: E402
import shutil                                        # noqa: E402
import stat                                          # noqa: E402
import subprocess                                    # noqa: E402
import tempfile                                      # noqa: E402
import threading                                     # noqa: E402
from concurrent.futures import ThreadPoolExecutor    # noqa: E402
from pathlib import Path                             # noqa: E402

REPO = Path(__file__).resolve().parent.parent
HISTORY = ('brainstorming', 'research')              # never changed by a defect, copied once per worker
FENCE = '`' * 3


class NotApplicable(Exception):
    """The vault holds nothing this defect could be built into."""


# ---- helpers the defects use ----------------------------------------------------------------

def notes(root, kind=None, having=None):
    """Paths of the notes of a type, optionally only those whose text matches a pattern."""
    out = []
    for path in sorted((root / 'docs').rglob('*.md')):
        parts = path.relative_to(root / 'docs').parts
        if any(p in HISTORY or p.startswith(('.', '_')) for p in parts):
            continue
        text = path.read_text(encoding='utf-8')
        if kind and not re.search(rf'^type: {kind}\s*$', text, re.M):
            continue
        if having and not re.search(having, text, re.M):
            continue
        out.append(path)
    return out


def one(root, kind=None, having=None):
    found = notes(root, kind, having)
    if not found:
        raise NotApplicable(f'no {kind or "note"} with {having!r}' if having else f'no {kind}')
    return found[0]


def sub(path, pattern, repl, count=1):
    text = path.read_text(encoding='utf-8')
    new, done = re.subn(pattern, repl, text, count=count, flags=re.M)
    if not done:
        raise NotApplicable(f'{path.name} has no {pattern!r}')
    path.write_text(new, encoding='utf-8')


def append(path, text):
    path.write_text(path.read_text(encoding='utf-8').rstrip('\n') + '\n' + text + '\n', encoding='utf-8')


def drop_blocks(path, info):
    """Remove every fenced block whose first line matches the pattern."""
    sub(path, rf'^{FENCE}{info}[^\n]*\n(?:(?!{FENCE})[^\n]*\n)*{FENCE}\n?', '', count=0)


def chapter_of(root, note):
    for chapter in notes(root, 'chapter'):
        if re.search(rf'^!\[\[{re.escape(note.stem)}\]\]', chapter.read_text(encoding='utf-8'), re.M):
            return chapter
    raise NotApplicable(f'{note.stem} is embedded nowhere')


def after_def(path, decorator, body):
    """Insert lines as the first statements of the function under a decorator; {0} is its first parameter."""
    sub(path, rf'^(@{decorator}\([^\n]*\n(?:@[^\n]*\n)*def \w+\((\w+)[^\n]*:\n)', lambda m: m.group(1) + body.format(m.group(2)))


# ---- the defects: (what is wrong, how to build it in, what check must say, run the drivers?) --------

def unchanged(root):
    pass


def no_title(root):
    sub(one(root, 'rule'), r'^title:[^\n]*\n', '')


def id_differs(root):
    sub(one(root, 'rule'), r'^id: (\S+)', r'id: \g<1>9')


def unknown_status(root):
    sub(one(root, 'rule'), r'^status: \w+', 'status: done')


def no_type(root):
    sub(one(root, 'term'), r'^type:[^\n]*\n', '')


def dead_link(root):
    append(one(root, 'page'), 'Siehe [[NO-SUCH-NOTE]].')


def name_twice(root):
    rule = one(root, 'rule')
    shutil.copy(rule, root / 'docs' / 'glossary' / rule.name)


def embedded_nowhere(root):
    rule = one(root, 'rule')
    sub(chapter_of(root, rule), rf'^!\[\[{re.escape(rule.stem)}\]\]\n', '')


def embedded_twice(root):
    rule = one(root, 'rule')
    home = chapter_of(root, rule)
    other = next((c for c in notes(root, 'chapter') if c != home), None)
    if other is None:
        raise NotApplicable('only one chapter')
    append(other, f'\n![[{rule.stem}]]')


def wrong_folder(root):
    rule = one(root, 'rule')
    other = next((d for d in sorted((root / 'docs' / 'spec').iterdir()) if d.is_dir() and d != rule.parent), None)
    if other is None:
        raise NotApplicable('only one chapter folder')
    shutil.move(str(rule), str(other / rule.name))


def needs_emptied(root):
    chapter = notes(root, 'chapter', r'^needs:\n  - ')[-1:]
    if not chapter:
        raise NotApplicable('no chapter that needs another')
    sub(chapter[0], r'^needs:\n(?:  - [^\n]*\n)+', 'needs: []\n')


def needs_nothing_real(root):
    sub(one(root, 'chapter', r'^needs:\n  - '), r'^needs:\n', 'needs:\n  - "[[99-nothing]]"\n')


def superseded_alone(root):
    sub(one(root, 'decision', r'^status: decided'), r'^status: decided', 'status: superseded')


def superseded_but_named(root):
    rule = one(root, 'rule', r'^decisions:[^\n]*\n?[^\n]*\[\[ADR-\d{4}\]\]')
    name = re.search(r'\[\[(ADR-\d{4})\]\]', rule.read_text(encoding='utf-8')).group(1)
    sub(root / 'docs' / 'decisions' / f'{name}.md', r'^status: \w+', 'status: superseded')


def code_in_decided(root):
    sub(one(root, 'decision', rf'^{FENCE}python'), r'^status: \w+', 'status: decided')


def sealed_text_changed(root):
    append(one(root, 'decision', r'^seal:'), 'Nachtrag.')


def not_sealed(root):
    sub(one(root, 'decision', r'^seal:'), r'^seal:[^\n]*\n', '')


def sealed_too_early(root):
    sub(one(root, 'decision', r'^status: proposed'), r'^status: proposed\n', 'status: proposed\nseal: "sha256-0123456789abcdef"\n')


def value_wrong(root):
    sub(one(root, 'rule', rf'^{FENCE}fuga[^\n]*value='), rf'^({FENCE}fuga[^\n]*value=\S+)', r'\g<1>9')


def line_wrong(root):
    sub(one(root, 'rule', rf'^{FENCE}fuga[^\n]*finding=[\w-]+@\d'), rf'^({FENCE}fuga[^\n]*finding=[\w-]+@)(\d+)', lambda m: m.group(1) + str(int(m.group(2)) + 7))


def unknown_attribute(root):
    sub(one(root, 'rule', rf'^{FENCE}fuga clean'), rf'^{FENCE}fuga clean', f'{FENCE}fuga cleann')


def no_trigger(root):
    rule = one(root, 'rule', r'^diagnostic: \S')
    code = re.search(r'^diagnostic: (\S+)', rule.read_text(encoding='utf-8'), re.M).group(1)
    drop_blocks(rule, rf'fuga[^\n]*finding=[^\n]*{re.escape(code)}')


def no_clean(root):
    drop_blocks(one(root, 'rule', r'^diagnostic: \S'), r'fuga[^\n]*\bclean\b')


def no_origin(root):
    rule = one(root, 'rule', r'^(source|decisions):')
    text = re.sub(r'^source:[^\n]*\n', '', rule.read_text(encoding='utf-8'), flags=re.M)
    rule.write_text(re.sub(r'^decisions:[^\n]*\n(?:  - [^\n]*\n)*', '', text, flags=re.M), encoding='utf-8')


def wording_changed(root):
    sub(one(root, 'rule', r'^status: (decided|proposed)'), r'^(> [^\n]*)', r'\g<1> Immer.')


def interpretation_as_decided(root):
    sub(one(root, 'rule', r'^status: interpretation'), r'^status: interpretation', 'status: proposed')


def source_cites_nothing(root):
    sub(one(root, 'rule', r'^source: "?kern [\d.]+ Nr\. \d+'), r'^(source: "?kern [\d.]+ Nr\. )\d+', r'\g<1>999')


def syntax_error(root):
    sub(one(root, 'rule', r'^def \w+\('), r'^def (\w+)\(', r'def \g<1>((')


def rule_raises(root):
    after_def(one(root, 'rule', r'^@rule\('), 'rule', "    raise KeyError('selftest')\n")


def line_unreached(root):
    after_def(one(root, 'rule', r'^@rule\('), 'rule', '    if {0} is None:\n        return\n')


def forbidden_import(root):
    sub(one(root, 'chapter', rf'^{FENCE}python'), rf'^{FENCE}python\n', f'{FENCE}python\nimport os\n')


def question_deleted(root):
    for note in notes(root, having=r"(open_question\(|leave_open\(\w+, )'NR-\d\d'"):
        ident = re.search(r"(?:open_question\(|leave_open\(\w+, )'(NR-\d\d)'", note.read_text(encoding='utf-8')).group(1)
        for question in notes(root, 'question'):
            if question.stem == ident:
                question.unlink()
                return
    raise NotApplicable('no question the code stops at')


def box_removed(root):
    sub(one(root, 'chapter', r'^> \[!missing\]'), r'^> \[!missing\][^\n]*\n(?:>[^\n]*\n)*', '')


def guarantee_without_function(root):
    sub(one(root, 'guarantee', r'^@guarantee\('), r'^@guarantee\([^\n]*\n', '')


def conventions_forget(root):
    sub(root / 'docs' / 'conventions.md', r'`dropped`', 'dropped', count=0)


def skill_without_file(root):
    (root / '.claude' / 'skills' / 'empty-skill').mkdir(parents=True)


def skill_not_listed(root):
    skills = root / '.claude' / 'skills'
    first = sorted(p for p in skills.iterdir() if p.is_dir())[0]
    shutil.copytree(first, skills / 'extra-skill')
    sub(skills / 'extra-skill' / 'SKILL.md', r'^name: \S+', 'name: extra-skill')


def skill_listed_only(root):
    skills = root / '.claude' / 'skills'
    shutil.rmtree(sorted(p for p in skills.iterdir() if p.is_dir())[0])


def skill_name_differs(root):
    skills = root / '.claude' / 'skills'
    sub(sorted(skills.glob('*/SKILL.md'))[0], r'^name: \S+', 'name: another-name')


def path_does_not_exist(root):
    append(root / 'AGENTS.md', 'See `docs/nowhere/file.md`.')


def command_does_not_exist(root):
    append(root / 'AGENTS.md', 'Run `python model/spec.py frobnicate`.')


def folder_not_in_map(root):
    (root / 'docs' / 'misc').mkdir()


def claude_md_own_text(root):
    append(root / 'CLAUDE.md', 'Always answer in French.')


def claude_md_missing(root):
    (root / 'CLAUDE.md').unlink()


def skills_copy_differs(root):
    shutil.copytree(root / '.claude' / 'skills', root / '.agents' / 'skills')
    append(sorted((root / '.agents' / 'skills').glob('*/SKILL.md'))[0], 'Edited only here.')


def role(root):
    return sorted((root / '.claude' / 'agents').glob('*.md'))[0]


def role_preloads_nothing(root):
    sub(role(root), r'^  - \S+', '  - no-such-skill')


def role_not_named(root):
    first = role(root)
    (first.parent / 'extra.md').write_text(first.read_text(encoding='utf-8').replace(f'name: {first.stem}', 'name: extra'), encoding='utf-8')


def role_unknown_model(root):
    sub(role(root), r'^model: \S+', 'model: strongest')


def settings_broken(root):
    append(root / '.claude' / 'settings.json', '}')


def foreign_skill(root):
    return sorted(p.parent for p in (root / '.claude' / 'skills').glob('obsidian-*/SKILL.md'))[0]


def foreign_skill_edited(root):
    append(foreign_skill(root) / 'SKILL.md', 'Edited here.')


def foreign_skill_grows(root):
    (foreign_skill(root) / 'NOTES.md').write_text('Added here.\n', encoding='utf-8')


def notice_forgets(root):
    sub(root / 'THIRD-PARTY.md', r'[0-9a-f]{40}', 'unknown')


def driver_skips_guarantees(root):
    sub(root / 'model' / 'drivers' / 'small.py', r"about == 'tick'", "about == 'tock'")


def guarantee_fails(root):
    after_def(one(root, 'guarantee', r'^@guarantee\('), 'guarantee', '    return False\n')


def error_everywhere(root):
    after_def(one(root, 'rule', r'^@rule\('), 'rule', "    yield Finding('E-SELFTEST-01', 1, 'selftest')\n")


def other_code(root):
    sub(one(root, 'rule', r"Finding\('E-KAUSAL-01'"), r"Finding\('E-KAUSAL-01'", "Finding('E-KAUSAL-09'")


def corpus_crashes(root):
    sub(one(root, 'chapter', r'^def scan\('), r'^(def scan\([^\n]*\n    """[^\n]*"""\n)',
        lambda m: m.group(1) + "    if is_call(node) and node.items[0].text == 'module':\n        raise KeyError('selftest')\n")


def islands_driver_skips_guarantees(root):
    sub(root / 'model' / 'drivers' / 'islands.py', r"about == 'reading'", "about == 'readings'")


def same_tick_delivery(root):
    sub(one(root, 'rule', r'^def deliver\('), r'<= sent', '< sent')


def islands_driver_crashes(root):
    # take_turn looks for the other island where there is none: the model fails on the first step of every pair
    sub(one(root, 'rule', r'^def take_turn\('), r'sides\[1 - i\]', 'sides[2 - i]')


def islands_stop_removed(root):
    # both stops at NR-16 in the order of reading; the automaton of two islands reaches the second one
    sub(one(root, 'rule', r'^def in_order\('), r"^([ ]+)open_question\(('NR-16')", r"\g<1>(lambda *words: None)(\g<2>", count=0)


DEFECTS = [
    ('the unchanged copy', unchanged, ['Result: ok'], True),
    ('a rule without title', no_title, ['has no property title'], False),
    ('an id that is not the file name', id_differs, ['is not the file name'], False),
    ('a status that does not exist', unknown_status, ['has no status done'], False),
    ('a note without type', no_type, ['has no property type'], False),
    ('a link without target', dead_link, ['has no target'], False),
    ('the same name twice in the vault', name_twice, ['exists already'], False),
    ('a rule no chapter embeds', embedded_nowhere, ['embedded in 0 chapters'], False),
    ('a rule two chapters embed', embedded_twice, ['is already embedded in'], False),
    ('a rule in the folder of another chapter', wrong_folder, ['does not lie in the folder'], False),
    ('a chapter that uses what it does not name under needs', needs_emptied, ['does not load', 'CRASH'], False),
    ('needs names a chapter that does not exist', needs_nothing_real, ['there is no chapter'], False),
    ('superseded without a successor', superseded_alone, ['superseded_by is missing'], False),
    ('a superseded decision a rule still names', superseded_but_named, ['under decisions, which is superseded'], False),
    ('code in a decided decision', code_in_decided, ['code stands only in'], False),
    ('the text of a sealed decision changed', sealed_text_changed, ['was changed after it was sealed'], False),
    ('a decided decision without seal', not_sealed, ['but not sealed'], False),
    ('a seal on a proposal', sealed_too_early, ['carries a seal but is'], False),
    ('a wrong value expected', value_wrong, ['FAIL'], False),
    ('a finding expected in the wrong line', line_wrong, ['FAIL'], False),
    ('an unknown attribute on an example', unknown_attribute, ['unknown attribute'], False),
    ('no example triggers the diagnostic', no_trigger, ['no example that triggers'], False),
    ('no example stays clean', no_clean, ['no example that stays clean'], False),
    ('a rule with neither source nor decision', no_origin, ['neither source nor decisions'], False),
    ('the wording of a rule no longer stands in its source', wording_changed, ['WORDING'], False),
    ('an interpretation passed off as decided text', interpretation_as_decided, ['WORDING'], False),
    ('a source that cites no sentence', source_cites_nothing, ['WORDING'], False),
    ('a syntax error in model code', syntax_error, ['not valid Python', 'does not load'], False),
    ('a rule that raises an error', rule_raises, ['CRASH'], False),
    ('model code no example reaches', line_unreached, ['UNREACHED'], False),
    ('a forbidden import', forbidden_import, ["import 'os' is not allowed"], False),
    ('a question deleted while the code stops at it', question_deleted, ['without a note or box', 'there is no such note'], False),
    ('a box for a missing part removed', box_removed, ['without a note or box'], False),
    ('a guarantee without function', guarantee_without_function, ['no function with @guarantee'], False),
    ('the conventions page forgets a status', conventions_forget, ['does not name `dropped`'], False),
    ('a skill folder without SKILL.md', skill_without_file, ['a skill without SKILL.md'], False),
    ('a skill AGENTS.md does not list', skill_not_listed, ['does not list the skill extra-skill'], False),
    ('a listed skill without folder', skill_listed_only, ['there is no such folder'], False),
    ('a skill whose name is not its folder', skill_name_differs, ['is not the name of the folder'], False),
    ('AGENTS.md names a path that does not exist', path_does_not_exist, ['names docs/nowhere/file.md'], False),
    ('AGENTS.md names a command that does not exist', command_does_not_exist, ['names the command frobnicate'], False),
    ('a folder the map does not mention', folder_not_in_map, ['what belongs in docs/misc/'], False),
    ('a CLAUDE.md with text of its own', claude_md_own_text, ['may hold one line only'], False),
    ('no CLAUDE.md', claude_md_missing, ['is missing; write one line'], False),
    ('a second copy of the skills that differs', skills_copy_differs, ['is a copy of .claude/skills that differs'], False),
    ('a role that preloads a skill that does not exist', role_preloads_nothing, ['there is no such skill'], False),
    ('a role definition AGENTS.md does not name', role_not_named, ['does not name the role definition .claude/agents/extra.md'], False),
    ('a role with a model nobody knows', role_unknown_model, ['is none of'], False),
    ('settings that are not JSON', settings_broken, ['is not JSON'], False),
    ('a skill taken from others was edited', foreign_skill_edited, ['differs from what vendored.json records'], False),
    ('a skill taken from others got a file of ours', foreign_skill_grows, ['is a file vendored.json does not record'], False),
    ('the notice forgets where a skill came from', notice_forgets, ['does not name the commit'], False),
    ('a driver that puts no case before the guarantees', driver_skips_guarantees, ['no driver put a case before it'], True),
    ('a guarantee that does not hold', guarantee_fails, ['FOUND'], True),
    ('a rule that finds an error in every program', error_everywhere, ['a program of the corpus gets an error'], True),
    ('a rule that gives an error case of the corpus another code', other_code, ['an error case of the corpus expects'], True),
    ('the model crashes on a file of the corpus', corpus_crashes, ['crashes on a file of the corpus'], True),
    ('a driver that puts no case before the guarantees about readings', islands_driver_skips_guarantees,
     ['no driver put a case before it'], True),
    ('a delivery to the tick of the receiver at the send time', same_tick_delivery, ['ZS-19 does not hold'], True),
    ('a step of the islands on which the model fails', islands_driver_crashes, ['IndexError with'], True),
]


# ---- changes and the class risk must give them: (what, done on both sides first, the change, class, compare verdicts?) ----

def decide_a_rule(root):
    sub(one(root, 'rule', rf'^status: proposed\n(?:[^\n]*\n)*?{FENCE}fuga[^\n]*value='), r'^status: proposed', 'status: decided')


def decided_rule(root):
    return one(root, 'rule', r'^status: decided')


def new_question(root):
    chapter = one(root, 'chapter', r'^!\[\[')
    folder = chapter.parent / chapter.stem
    folder.mkdir(exist_ok=True)
    (folder / 'NR-99.md').write_text('---\ntype: question\nid: NR-99\ntitle: "Probe"\nstatus: open\n---\n# NR-99 Probe\n\n> Was der Text nicht sagt.\n',
                                     encoding='utf-8')
    append(chapter, '\n![[NR-99]]')


def code_of_proposed(root):
    after_def(one(root, 'rule', r'^status: proposed\n(?:[^\n]*\n)*?@rule\('), 'rule', '    pass\n')


def proposed_becomes_decided(root):
    sub(one(root, 'rule', r'^status: proposed'), r'^status: proposed', 'status: decided')


def example_of_decided(root):
    sub(decided_rule(root), rf'^({FENCE}fuga[^\n]*value=\S+)', r'\g<1>9')


def one_more_example(root):
    append(decided_rule(root), f'\n{FENCE}fuga clean\n(+ 1 1)\n{FENCE}')


def wording_of_decided(root):
    sub(decided_rule(root), r'^(> [^\n]*)', r'\g<1> Immer.')


def code_of_decided(root):
    append(decided_rule(root), f'\n{FENCE}python\nUNUSED = 1\n{FENCE}')


def note_removed(root):
    one(root, 'question').unlink()


def id_changed(root):
    sub(one(root, 'question'), r'^id: (\S+)', r'id: \g<1>9')


def tool_changed(root):
    append(root / 'model' / 'spec.py', '# changed')


def agents_changed(root):
    append(root / 'AGENTS.md', 'One more rule.')


def prd_changed(root):
    append(root / 'docs' / 'product' / 'PRD.md', 'Ein Ziel mehr.')


def history_grew(root):
    (root / 'docs' / 'research').mkdir(parents=True, exist_ok=True)
    (root / 'docs' / 'research' / 'selftest-note.md').write_text('Notiz.\n', encoding='utf-8')


def operator_changed(root):
    sub(one(root, 'chapter', r"whole\(a, '\+'\) \+ whole\(b, '\+'\)"), r"whole\(a, '\+'\) \+ whole\(b, '\+'\)", "whole(a, '+') - whole(b, '+')")


def proposed_moves(root):
    rule = one(root, 'rule', r'^status: proposed')
    other = next(d for d in sorted((root / 'docs' / 'spec').iterdir()) if d.is_dir() and d != rule.parent)
    shutil.move(str(rule), str(other / rule.name))


def decided_moves(root):
    rule = decided_rule(root)
    other = next(d for d in sorted((root / 'docs' / 'spec').iterdir()) if d.is_dir() and d != rule.parent)
    shutil.move(str(rule), str(other / rule.name))


def pattern_removed(root):
    sub(one(root, 'chapter', rf'^{FENCE}small\n'), rf'^({FENCE}small\n(?:[^\n]*\n)*?)\([^\n]*\n({FENCE})', r'\g<1>\g<2>')


def stop_removed(root):
    # in model code, where the call stands indented inside a function; not in an example that shows the call
    sub(one(root, having=r"^[ ]+open_question\('NR-\d\d'"), r"^([ ]+)open_question\(('NR-\d\d')", r"\g<1>(lambda *words: None)(\g<2>")


RISKS = [
    ('nothing changes', None, unchanged, 'A', True),
    ('a new open question', None, new_question, 'A', False),
    ('the code of a proposed rule changes', None, code_of_proposed, 'A', False),
    ('a proposed rule becomes decided', None, proposed_becomes_decided, 'C', False),
    ('an example of a decided rule changes', decide_a_rule, example_of_decided, 'C', False),
    ('the wording of a decided rule changes', decide_a_rule, wording_of_decided, 'C', False),
    ('a decided rule gets one more example', decide_a_rule, one_more_example, 'A', False),
    ('a decided rule gets more code', decide_a_rule, code_of_decided, 'A', False),
    ('the text of a decided decision changes', None, sealed_text_changed, 'STOP', False),
    ('a decided decision loses its seal', None, not_sealed, 'STOP', False),
    ('a note disappears', None, note_removed, 'STOP', False),
    ('the id of a note changes', None, id_changed, 'STOP', False),
    ('the checker changes', None, tool_changed, 'B', False),
    ('AGENTS.md changes', None, agents_changed, 'B', False),
    ('the PRD changes', None, prd_changed, 'C', False),
    ('a new file in the history', None, history_grew, 'A', False),
    ('a file of the history disappears', history_grew, None, 'STOP', False),
    ('a proposed rule moves to another chapter', None, proposed_moves, 'A', False),
    ('a decided rule moves to another chapter', decide_a_rule, decided_moves, 'C', False),
    ('a verdict the model already gave changes', None, operator_changed, 'B', True),
    ('a chapter takes a pattern away from the small programs', None, pattern_removed, 'B', True),
    ('the stop at an open question is removed', None, stop_removed, 'C', True),
    ('the delivery between islands changes', None, same_tick_delivery, 'B', True),
    ('the stop at an open question between islands is removed', None, islands_stop_removed, 'C', True),
]


# ---- running them ------------------------------------------------------------------------------

def clear(path):
    if path.is_symlink() or path.is_file():
        path.unlink()
    elif path.is_dir():
        shutil.rmtree(path, ignore_errors=True)
        if path.exists():                                # files that are read-only, as Windows keeps them
            for inner in path.rglob('*'):
                os.chmod(inner, stat.S_IWRITE | stat.S_IREAD | stat.S_IEXEC)
            shutil.rmtree(path)


def fresh(work, history=True):
    """Bring the copy back to the state of the repository; the history folders are copied only once, or left out."""
    for name in ('AGENTS.md', 'README.md', 'CLAUDE.md', 'CLAUDE.local.md', 'THIRD-PARTY.md', '.gitattributes', '.gitignore',
                 '.agents', '.claude', '.github', 'model'):
        clear(work / name)
    for name in ('AGENTS.md', 'CLAUDE.md', 'README.md', 'THIRD-PARTY.md', '.gitattributes', '.gitignore'):
        if (REPO / name).is_file():
            shutil.copy(REPO / name, work / name)
    for name in ('.claude', '.github', 'model'):
        if (REPO / name).is_dir():
            shutil.copytree(REPO / name, work / name, ignore=shutil.ignore_patterns('__pycache__', 'worktrees', 'settings.local.json'))
    (work / 'docs').mkdir(exist_ok=True)
    for child in (work / 'docs').iterdir():
        if child.name not in HISTORY or not history:
            clear(child)
    for child in (REPO / 'docs').iterdir():
        if child.name.startswith('.') or (child.name in HISTORY and (not history or (work / 'docs' / child.name).exists())):
            continue
        if child.is_dir():
            shutil.copytree(child, work / 'docs' / child.name, symlinks=True)
        else:
            shutil.copy(child, work / 'docs' / child.name)


def main(argv):
    def option(name, default):
        return argv[argv.index(name) + 1] if name in argv else default

    sources, only, verbose = option('--sources', None), option('--only', ''), '-v' in argv
    local = threading.local()
    roots = []

    def trial(defect):
        name, build, expect, drivers = defect
        if not hasattr(local, 'work'):
            local.work = Path(tempfile.mkdtemp(prefix='fugator-selftest-'))
            roots.append(local.work)
        work = local.work
        fresh(work)
        try:
            build(work)
        except NotApplicable as reason:
            return name, 'skipped', str(reason)
        cmd = [sys.executable, '-I', str(REPO / 'model' / 'spec.py'), 'check', '--vault', str(work / 'docs')]
        cmd += ['--drivers', str(work / 'model' / 'drivers')] if drivers else ['--no-drivers']
        cmd += ['--sources', sources] if sources else []
        out = subprocess.run(cmd, capture_output=True, text=True, encoding='utf-8', errors='replace')
        text = out.stdout + out.stderr
        hits = [line.strip() for line in text.split('\n') if any(e in line for e in expect)]
        good = out.returncode == 0 if build is unchanged else out.returncode == 1
        if hits and good:
            return name, 'reported', hits[0]
        return name, 'MISSED', text.strip()[-900:]

    def classed(risk):
        name, both, change, expect, compare = risk
        if not hasattr(local, 'base'):
            local.base, local.head = (Path(tempfile.mkdtemp(prefix='fugator-selftest-')) for _ in range(2))
            roots.extend([local.base, local.head])
        base, head = local.base, local.head
        fresh(base, history=False)                       # two copies without the history: a risk case never touches the real one
        fresh(head, history=False)
        try:
            if both:
                both(base)
                if change:
                    both(head)
            if change:
                change(head)
        except NotApplicable as reason:
            return name, 'skipped', str(reason)
        cmd = [sys.executable, '-I', str(REPO / 'model' / 'spec.py'), 'risk', '--base', str(base), '--vault', str(head / 'docs')]
        out = subprocess.run(cmd + ([] if compare else ['--no-verdicts']), capture_output=True, text=True, encoding='utf-8', errors='replace')
        text = out.stdout + out.stderr
        got = (re.findall(r'^Class: (\S+)', text, re.M) or ['?'])[-1]
        if got == expect:
            return name, 'reported', f'Class: {got}'
        return name, 'MISSED', f'expected class {expect}, got {got}\n' + text.strip()[-900:]

    chosen = [d for d in DEFECTS if only in d[0]]
    risks = [r for r in RISKS if only in r[0]]
    try:
        with ThreadPoolExecutor(int(option('--jobs', '6'))) as pool:
            results = list(pool.map(trial, chosen))
            classes = list(pool.map(classed, risks))
    finally:
        for root in roots:
            clear(root)
    for name, verdict, detail in results:
        if verdict != 'reported' or verbose:
            print(f'{verdict:9} {name}')
            for line in detail.split('\n') if verdict == 'MISSED' else [detail[:200]]:
                print(f'            {line}')
    for name, verdict, detail in classes:
        if verdict != 'reported' or verbose:
            print(f"{'classed' if verdict == 'reported' else verdict:9} {name}")
            for line in detail.split('\n'):
                print(f'            {line[:200]}')
    tally = {v: sum(1 for _, verdict, _ in results if verdict == v) for v in ('reported', 'MISSED', 'skipped')}
    print(f"Self-test of check: {len(results)} defects, {tally['reported']} reported, {tally['MISSED']} missed, {tally['skipped']} skipped")
    right = sum(1 for _, verdict, _ in classes if verdict == 'reported')
    wrong = sum(1 for _, verdict, _ in classes if verdict == 'MISSED')
    print(f'Self-test of risk: {len(classes)} changes, {right} in the right class, {wrong} in the wrong one, {len(classes) - right - wrong} skipped')
    ok = tally['MISSED'] == 0 and wrong == 0
    print('Result: ' + ('ok' if ok else 'NOT ok'))
    return 0 if ok else 1


if __name__ == '__main__':
    sys.stdout.reconfigure(encoding='utf-8', errors='replace')    # a Windows console may not be UTF-8
    sys.exit(main(sys.argv))
