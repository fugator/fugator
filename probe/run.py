"""Uses the window as trial.py does and prints what the log of its frames says."""
import base64, pathlib, shutil, sys, tempfile, time
sys.path.insert(0, 'engine/package')
import desktop, trial
exe = sys.argv[1]
folder = pathlib.Path(tempfile.mkdtemp(prefix='probe'))
shutil.copyfile(exe, folder / 'Fugator.exe')
shutil.copytree('engine/package/beispiele', folder / 'beispiele')
w = trial.Window(folder, folder / 'pictures')
desktop.sized(*trial.SCREEN)
began = time.time()
def logs():
    return max(pathlib.Path(tempfile.gettempdir()).glob('probe-*.txt'), key=lambda p: p.stat().st_mtime)
def step(name, do):
    t = time.time()
    try:
        says = 'ok ' + str(do())
    except trial.Failed as why:
        says = 'FAILED ' + str(why)
    print(f'##### {name}: {says} ({time.time() - t:.1f} s), window at {w.window and desktop.inside(w.window)}', flush=True)
def small(name):
    shot = desktop.Shot(0, 0, *desktop.screen())
    bits, width, height = shot.bits, shot.width, shot.height
    out = bytearray()
    for y in range(0, height - 1, 2):
        row = bits[4 * y * width:4 * (y + 1) * width]
        for x in range(0, width - 1, 2):
            out += row[4 * x:4 * x + 4]
    shot.bits, shot.width, shot.height = bytes(out), width // 2, height // 2
    text = base64.b64encode(shot.png()).decode()
    for k in range(0, len(text), 3000):
        print(f'PNG {name} {text[k:k + 3000]}')
for name, do in [('is_given', w.is_given), ('moves', w.moves), ('saves', w.saves), ('fills', w.fills), ('closes', w.closes)]:
    step(name, do)
    small(name)
    lines = logs().read_text(encoding='utf-8', errors='replace').splitlines()
    print(f'  {len(lines)} lines in the log; the last 45:')
    for line in lines[-45:]:
        print('   ', line)
    sys.stdout.flush()
