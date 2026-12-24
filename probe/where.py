"""where.py EXE PROGRAM: where the time of a frame stays, for several ways to start the window."""
import os, subprocess, sys, time
exe, program = sys.argv[1:3]
print('cores', os.cpu_count(), os.environ.get('PROCESSOR_IDENTIFIER'))
names = 'picture desk textures acquire paint present'.split()
for name, more, options in [('as it is', {}, []), ('small picture', {}, ['--size', '320x180']), ('engine on the CPU', {'FCPU': '1'}, ['--size', '320x180']),
                            ('no vsync', {'FNOVSYNC': '1'}, []), ('two frames ahead', {'FLATENCY': '2'}, []), ('as it is, again', {}, [])]:
    with open('out.txt', 'w') as out:
        p = subprocess.Popen([exe, program, *options], stderr=out, env=os.environ | more)
        time.sleep(9); p.kill(); p.wait()
    lines = open('out.txt', encoding='utf-8', errors='replace').read().splitlines()
    draws = [l.split() for l in lines if l.startswith('DRAW')]
    late = [[float(x) for x in of[2:]] for of in draws[len(draws) // 3:] if of[1] == 'true']
    print(f'{name}: {len(draws)} draws, {sum(of[1] != "true" for of in draws)} without a frame;', [l for l in lines if not l.startswith('DRAW')][:3])
    for k, part in enumerate(names):
        of = sorted(x[k] for x in late if len(x) > k)
        if of: print(f'    {part:9} middle {of[len(of) // 2]:7.1f} ms  most {of[-1]:7.1f}')
