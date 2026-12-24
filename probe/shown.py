"""Writes pictures into the log, because this cloud cannot fetch the files of a run."""
import base64, pathlib, sys
for file in sorted(pathlib.Path(sys.argv[1]).glob('*.png')):
    print('@@BEGIN', file.name)
    text = base64.b64encode(file.read_bytes()).decode()
    for i in range(0, len(text), 4000):
        print('@@', text[i:i + 4000])
    print('@@END', file.name)
