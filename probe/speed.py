"""speed.py TRIAL_FOLDER ZIP...: how often the picture changes on the screen, for each zip in turn, three times over."""
import pathlib, sys, tempfile, time, zipfile
sys.path.insert(0, sys.argv[1])
import desktop
desktop.sized(1920, 1080)
root = pathlib.Path(tempfile.mkdtemp())
folders = []
for k, z in enumerate(sys.argv[2:]):
    zipfile.ZipFile(z).extractall(root / str(k)); folders.append(root / str(k) / 'Fugator')
pictures = pathlib.Path('speed'); pictures.mkdir(exist_ok=True)

def changes(area, seconds, drags=None):
    end, n, last, k = time.time() + seconds, 0, None, 0
    while time.time() < end:
        now = desktop.Shot(*area).bits
        n += last is not None and now != last
        last = now; k += 1
        if drags:
            desktop.USER.SetCursorPos(drags[0] + 3 * (k % 60), drags[1])
        time.sleep(0.004)
    return round(n / seconds, 1), round(k / seconds)
for turn in range(3):
    for k, folder in enumerate(folders):
        p = desktop.open_as_a_click(folder / 'Fugator.exe', folder / 'beispiele' / '1-ringe.fuga')
        w = None
        while not w:
            w = next((o for o in desktop.windows(p) if o.place[2] - o.place[0] > 200), None); time.sleep(0.05)
        left, top, width, height = desktop.inside(w)
        area = left + width // 4, top + height // 3, 64, 64
        said = [changes(area, 1) for _ in range(6)]
        moved = [changes(area, 1, (left + 100, top + 200)) for _ in range(3)]
        print(turn, folder.parent.name, sys.argv[2 + k], 'calm', said, 'mouse', moved, flush=True)
        if turn == 0:
            (pictures / f'speed-{k}.png').write_bytes(desktop.Shot(left, top, width, height).png())
        desktop.close(w); print('   ended', desktop.ended(p, 10), flush=True)
