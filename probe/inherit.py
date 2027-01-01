"""Scratch: which ports stay taken after a swap? inherit.py FOLDER_ZIP..."""
import pathlib, subprocess, sys, tempfile, threading, time, zipfile

LIGHT = '''  (let [n (+ 1 (prev n 0))]
    (output lampe.hell (/ (float (mod n 40)) 40.0))))
'''
ART = '(DmxOut lampe :protocol :art-net :universe 0 :in [(hell Float :at 1)])\n(defisland licht :tick 40\n' + LIGHT
SACN = '(DmxOut lampe :universe 1 :in [(hell Float :at 1)])\n(defisland licht :tick 40\n' + LIGHT
OSC = '(OscIn telefon :port 9100 :out [(ort (Events Vec2))])\n'
NONE = '(output main (generate (pixels 16 16) (fn [p] (rgb p.uv.x 0.0 0.0))))\n'


def ports():
    of = subprocess.run('netstat -ano -p udp | findstr "6454 9100"', shell=True, capture_output=True, text=True).stdout
    return ' | '.join(' '.join(line.split()) for line in of.splitlines())


def tries(zipped):
    print('=====', zipped)
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
        zipfile.ZipFile(zipped).extractall(folder)
        exe = next(of for of in pathlib.Path(folder).rglob('*.exe') if of.stem.lower() == 'fugator' and of.parent.name != 'Fugator')
        file = pathlib.Path(folder, 'licht.fuga')
        for name, stages in {'Art-Net, another program, Art-Net': [ART, NONE, ART], 'OSC beside sACN': [OSC + SACN, SACN, OSC + SACN]}.items():
            print('---', name)
            file.write_text(stages[0], encoding='utf-8')
            play = subprocess.Popen([exe, 'play', file, '--quiet', '--confirm'], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                    stderr=subprocess.STDOUT, text=True, encoding='utf-8')
            def reads():
                for line in play.stdout:
                    if not line.startswith('late'):
                        print('    ', line.rstrip()[:230], flush=True)
            threading.Thread(target=reads, daemon=True).start()
            for k, text in enumerate(stages):
                if k:
                    file.write_text(text, encoding='utf-8')
                time.sleep(6)
                print(f'  {k}: {ports()}', flush=True)
            play.kill()
            time.sleep(1)


if __name__ == '__main__':
    for of in sys.argv[1:]:
        tries(of)
