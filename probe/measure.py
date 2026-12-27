"""Scratch: tempo.exe, opened on Windows as at a double click: does it come to its end, and what does it write?

    python probe/measure.py PACKAGE TEMPO.zip PICTURES
"""
import pathlib, sys, tempfile, time, zipfile

sys.path.insert(0, sys.argv[1])
import desktop


def main():
    _, _, zipped, pictures = sys.argv
    pictures = pathlib.Path(pictures)
    pictures.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='Tempo für ', ignore_cleanup_errors=True) as folder:
        zipfile.ZipFile(zipped).extractall(folder)
        file = pathlib.Path(folder, 'tempo-ergebnis.txt')
        began = time.time()
        process = desktop.open_as_a_click(pathlib.Path(folder, 'tempo.exe'))
        code, text = None, ''
        while time.time() < began + 1200:
            code = desktop.ended(process, 2)
            text = file.read_text(encoding='utf-8') if file.exists() else ''
            if code is not None or 'Fertig.' in text:
                break
        print(f'after {time.time() - began:.0f} s: ended with {code}, {len(text.splitlines())} lines')
        (pictures / 'tempo.png').write_bytes(desktop.Shot(0, 0, *desktop.screen()).png())
        print(text)
        if code is None and 'Fertig.' in text:
            desktop.press(0x0D)
            code = desktop.ended(process, 10)
            print('after Enter:', code)
        if code is None:
            desktop.end(process)
        good = 'Fertig.' in text and 'ANDERS' not in text
        print('Result:', 'ok' if good else 'failed')
        return not good


if __name__ == '__main__':
    sys.exit(main())
