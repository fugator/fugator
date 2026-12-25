"""How long the frames of several versions of the window take on this computer."""
import os, pathlib, re, shutil, subprocess, sys, tempfile, time
sys.path.insert(0, 'engine/package')
import desktop, trial
desktop.sized(*trial.SCREEN)
def logs():
    return max(pathlib.Path(tempfile.gettempdir()).glob('probe-*.txt'), key=lambda p: p.stat().st_mtime)
def numbers(lines, name):
    return sorted(int(m[1]) for line in lines if (m := re.search(f' {name} (\\d+)', line)))
def says(lines):
    for name in ['ui', 'wait', 'paint', 'light', 'drawn']:
        of = numbers(lines, name)
        if of:
            print(f'    {name:6} {len(of)} frames, median {of[len(of) // 2]}, most {of[-1]}, sum {sum(of)} ms')
for exe in sys.argv[1:]:
    for polls in [False, True]:
        os.environ.pop('FUGATOR_PROBE_POLL', None)
        if polls:
            os.environ['FUGATOR_PROBE_POLL'] = '1'
        folder = pathlib.Path(tempfile.mkdtemp(prefix='probe'))
        shutil.copyfile(exe, folder / 'Fugator.exe')
        shutil.copytree('engine/package/beispiele', folder / 'beispiele')
        w = trial.Window(folder)
        t = time.time()
        w.starts(w.program)
        time.sleep(9)
        print(f'##### {exe} polls {polls}', flush=True)
        lines = [line for line in logs().read_text(encoding='utf-8', errors='replace').splitlines() if ' frame ' in line]
        says(lines[1:])
        for line in lines[-6:]:
            print('   ', line)
        desktop.to_the_front(w.window)
        for name in ['fill', 'leave']:
            t = time.time()
            desktop.press(trial.F11)
            whole = (0, 0, *desktop.screen())
            while time.time() - t < 40 and (desktop.inside(w.window) == whole) != (name == 'fill'):
                time.sleep(0.05)
            print(f'    {name}: {time.time() - t:.1f} s', flush=True)
            time.sleep(2)
        t = time.time()
        desktop.close(w.window)
        print(f'    ended with {desktop.ended(w.process, 40)} after {time.time() - t:.1f} s', flush=True)
        w.ends()
