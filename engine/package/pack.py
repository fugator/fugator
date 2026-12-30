"""Builds the folder that starts with a double click on Windows, and zips it.

    python engine/package/pack.py OUT [--target x86_64-pc-windows-msvc]

writes OUT/Fugator/ and OUT/Fugator-windows-x64.zip; OUT must not hold them yet. In it lie the window, the commands,
programs to open, the nodes that come with Fugator as files of Fuga, a folder for one's own, the sentences with which the
window explains, a text on how to start it, and the licences of all that others wrote and that is in the programs.
Python 3.11 or newer, standard library only. It runs where Cargo can build for the target.
"""
import argparse
import html
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import zipfile

HERE = pathlib.Path(__file__).resolve().parent
ENGINE = HERE.parent
# The workspace under engine/, what Cargo calls the program there, and what it is called in the folder. Windows does not
# tell Fugator.exe and fugator.exe apart, so the commands lie in a folder of their own.
PROGRAMS = [
    ('window', 'fugator-window', 'Fugator'),
    ('.', 'fugator', 'befehle/fugator'),
    ('gpu', 'fugator-gpu', 'befehle/fugator-gpu'),
]
LICENCE = re.compile(r'(un)?licen[cs]e|copying|copyright|notice', re.I)
# The crates that carry no text of their licence. Someone has read the code of each for notices of others: all of them
# allow Apache-2.0, whose text names nobody, and what more has to stand beside a program lies in licences/<name>.txt.
BARE = {'accesskit', 'dasp_sample', 'ecolor', 'egui', 'egui-winit', 'egui_tiles', 'emath', 'epaint',
        'nokhwa-bindings-linux', 'nokhwa-bindings-macos', 'nokhwa-bindings-windows', 'nokhwa-core', 'profiling', 'spirv'}
# The crates that carry no text of their licence either, but whose repository has it: that text lies in licences/<name>.txt.
ELSEWHERE = {'ufbx'}
APACHE = re.compile(r'Apache License\s+Version 2\.0, January 2004.*END OF TERMS AND CONDITIONS', re.S)


def main():
    args = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    args.add_argument('out', type=pathlib.Path)
    args.add_argument('--target', default='x86_64-pc-windows-msvc')
    args = args.parse_args()
    folder = args.out.resolve() / 'Fugator'
    zipped = args.out.resolve() / 'Fugator-windows-x64.zip'
    if folder.exists() or zipped.exists():
        sys.exit(f'{folder} or {zipped.name} is there already')
    (folder / 'befehle').mkdir(parents=True)
    commit = state()
    crates = {}
    for workspace, program, name in PROGRAMS:
        built = build(ENGINE / workspace, program, args.target, commit)
        shutil.copyfile(built, folder / f'{name}.exe')
        crates |= crates_of(ENGINE / workspace, args.target)
    for name in ('beispiele', 'beispiele-nodes', 'nodes', 'my-nodes'):
        shutil.copytree(HERE / name, folder / name)
    # What the window explains is in the program, too. These copies go before that, so that one can change a sentence.
    shutil.copytree(ENGINE.parent / 'docs' / 'texts', folder / 'texte')
    text = (HERE / 'LIESMICH.txt').read_text(encoding='utf-8').replace('COMMIT', commit)
    (folder / 'LIESMICH.txt').write_text(text, encoding='utf-8', newline='\r\n')
    (folder / 'LIZENZEN.txt').write_text(licences(crates, args.target), encoding='utf-8', newline='\r\n')
    with zipfile.ZipFile(zipped, 'w', zipfile.ZIP_DEFLATED, compresslevel=9) as into:
        for file in sorted(folder.rglob('*')):
            into.write(file, file.relative_to(folder.parent))
    print(f'{zipped}: {zipped.stat().st_size / 1e6:.1f} MB, {commit}, {len(crates)} crates')


def state():
    """The commit it is built from, with its day; a + where something was changed since."""
    def git(*what):
        return subprocess.run(['git', *what], cwd=ENGINE, check=True, capture_output=True, text=True).stdout.strip()
    changed = '+' if git('status', '--porcelain', '--untracked-files=no', '.', '../docs/texts') else ''
    return git('log', '-1', '--format=%h') + changed + git('log', '-1', '--format=, %cs')


def build(workspace, program, target, commit):
    # With the C runtime in the program it needs nothing that a bare Windows lacks. Because the target is named, the
    # flags do not reach what runs while it is built.
    env = os.environ | {'RUSTFLAGS': '-C target-feature=+crt-static', 'FUGATOR_COMMIT': commit}
    call = ['cargo', 'build', '--release', '--locked', '--bin', program, '--target', target, '--message-format=json']
    done = subprocess.run(call, cwd=workspace, env=env, stdout=subprocess.PIPE, text=True, encoding='utf-8')
    if done.returncode:
        sys.exit(f'{program} does not build')
    files = [json.loads(line).get('executable') for line in done.stdout.splitlines() if line.startswith('{')]
    return next(file for file in reversed(files) if file)


def crates_of(workspace, target):
    """The crates from outside that are in the programs of a workspace: {(name, version): what Cargo says of it}."""
    call = ['cargo', 'metadata', '--format-version', '1', '--locked', '--filter-platform', target]
    said = subprocess.run(call, cwd=workspace, check=True, stdout=subprocess.PIPE, text=True, encoding='utf-8').stdout
    said = json.loads(said)
    packages = {package['id']: package for package in said['packages']}
    needs = {node['id']: [of['pkg'] for of in node['deps'] if any(kind['kind'] is None for kind in of['dep_kinds'])]
             for node in said['resolve']['nodes']}
    seen, ahead = set(), [said['resolve']['root']]
    while ahead:
        if (package := ahead.pop()) not in seen:
            seen.add(package)
            ahead += needs[package]
    return {(packages[of]['name'], packages[of]['version']): packages[of] for of in seen if packages[of]['source']}


def licences(crates, target):
    """The licences of all that others wrote and that is in the programs, each text once."""
    texts = {}                                              # text: whose it is
    def holds(text, whose):
        texts.setdefault('\n'.join(line.rstrip() for line in text.strip().splitlines()), []).append(whose)
    apache = []                                             # whose text of Apache-2.0 has to come from another crate
    for (name, version), crate in sorted(crates.items()):
        folder = pathlib.Path(crate['manifest_path']).parent
        # Where a crate leaves the choice, the GPL is not the one taken (../deny.toml).
        files = sorted(file for file in folder.iterdir()
                       if file.is_file() and LICENCE.match(file.name) and 'GPL' not in file.name)
        for file in files:
            holds(file.read_text(encoding='utf-8'), f'{name} {version}')
        if not files and name not in ELSEWHERE:
            if name not in BARE or 'Apache-2.0' not in (crate['license'] or '').split(' OR '):
                sys.exit(f'{name} {version} ({crate["license"]}) carries no licence; read it, then see BARE')
            apache.append(f'{name} {version}')
        if (more := HERE / 'licences' / f'{name}.txt').exists():
            holds(more.read_text(encoding='utf-8'), f'{name} {version}')
    texts[next(text for text in texts if APACHE.search(text))] += apache
    asked = subprocess.run(['rustc', '--print', 'sysroot'], cwd=ENGINE, check=True, capture_output=True, text=True)
    library = pathlib.Path(asked.stdout.strip(), 'share', 'doc', 'rust', 'COPYRIGHT-library.html')
    holds(plain(library.read_text(encoding='utf-8')), 'Rust, die Standardbibliothek')
    holds((ENGINE / 'src' / 'unicode' / 'LICENSE').read_text(encoding='utf-8'), 'Daten von Unicode')
    holds((ENGINE / 'media' / 'font' / 'OFL.txt').read_text(encoding='utf-8'), 'Inter')
    listed = [f'{name} {version}: {crate["license"]}, {crate["repository"] or crate["source"]}'
              for (name, version), crate in sorted(crates.items())]
    listed.append('Dazu Inter 4.001, die Schrift für Texte ohne eigene, mit einem leeren Kästchen für ein Zeichen, das ihr '
                  'fehlt: OFL-1.1, https://github.com/rsms/inter')
    if target.endswith('msvc'):
        listed.append('Dazu die Laufzeit von C aus Visual Studio, von Microsoft.')
    parts = ['In den Programmen dieses Ordners steckt, was andere geschrieben haben. Hier steht, was, und darunter\n'
             'die Lizenzen.', '\n'.join(listed)]
    parts += [f'{"=" * 100}\n{", ".join(whose)}\n{"=" * 100}\n\n{text}' for text, whose in texts.items()]
    return '\n\n'.join(parts) + '\n'


def plain(page):
    """The text of a page of HTML."""
    page = re.sub(r'(?s)<(style|script|head).*?</\1>', '', page)
    page = re.sub(r'</(p|li|h\d|div|pre|summary|details)>|<br */?>', '\n', page)
    page = html.unescape(re.sub(r'<[^>]*>', '', page))
    return re.sub(r'\n\s*\n+', '\n\n', page)


if __name__ == '__main__':
    main()
