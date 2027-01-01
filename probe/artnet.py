"""Scratch: who hears Art-Net where the address of a program that runs goes away. artnet.py PACKAGE FOLDER_ZIP..."""
import pathlib, subprocess, sys, tempfile, threading, time, zipfile

sys.path.insert(0, str(pathlib.Path(__file__).parent))
import show

PROGRAM = '''(DmxOut lampe :protocol :art-net :universe 0{} :in [(hell Float :at 1)])
(defisland licht :tick 40
  (let [n (+ 1 (prev n 0))]
    (output lampe.hell (/ (float (mod n 40)) 40.0))))
'''


def ports():
    of = subprocess.run('netstat -ano -p udp | findstr 6454', shell=True, capture_output=True, text=True).stdout
    for line in of.splitlines():
        number = line.split()[-1]
        name = subprocess.run(f'tasklist /fi "PID eq {number}" /fo csv /nh', shell=True, capture_output=True, text=True)
        print('   ', line.strip(), name.stdout.strip()[:60], flush=True)


def tries(zipped):
    print('=====', zipped)
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
        zipfile.ZipFile(zipped).extractall(folder)
        exe = next(of for of in pathlib.Path(folder).rglob('*.exe') if of.stem.lower() == 'fugator' and of.parent.name != 'Fugator')
        print(exe)
        file = pathlib.Path(folder, 'licht.fuga')
        for first in ('', ' :address "127.0.0.2"'):
            file.write_text(PROGRAM.format(first), encoding='utf-8')
            before = time.time()
            play = subprocess.Popen([exe, 'play', file, '--quiet'], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                    stderr=subprocess.STDOUT, text=True, encoding='utf-8')
            def reads():
                for line in play.stdout:
                    print(f'  {time.time() - before:5.1f}  {line.rstrip()[:200]}', flush=True)
            threading.Thread(target=reads, daemon=True).start()
            box = show.Box()
            stages = [first, ' :address "127.0.0.2"' if not first else '', first]
            for k, more in enumerate(stages):
                if k:
                    file.write_text(PROGRAM.format(more), encoding='utf-8')
                begin = time.time()
                while time.time() < begin + 15:
                    if not more:
                        box.answers()
                    time.sleep(1)
                heard = box.since(begin + 8)
                print(f'{"ok " if len(heard) > 10 else "NOT"} {k} with {more or "no address"}: {len(heard)} packets in the last 7 s', flush=True)
                ports()
            play.kill()
            box.light.close()
            time.sleep(1)


if __name__ == '__main__':
    for of in sys.argv[2:]:
        tries(of)
