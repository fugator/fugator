# engine/package

What makes a folder of the engine that starts on Windows with a double click, and tries it there. Nothing is installed:
one unpacks `Fugator-windows-x64.zip` and opens `Fugator.exe`. Which three programs are in it says `pack.py`; none of
them needs more than a bare Windows of 64 bits with Direct3D 12 or Vulkan.

```
pack.py         builds the programs, and packs them with the folders below, LIESMICH.txt and the licences of the crates
trial.py        takes the zip on Windows and uses it as someone does who has only that; --defects tries the trial
desktop.py      what trial.py needs of Windows: windows, the mouse, the screen
licences/       texts that a crate asks for and does not carry
LIESMICH.txt    how to start it, in German, as it is for those who use the folder and not for those who build it
beispiele/      programs to begin with, for the same reason in German, and a film for one of them
nodes/          effects, simulations and figures as ordinary files of Fuga, which every program finds (../README.md):
                one module per file, named as the file, with a comment above each node, which the list of nodes in the
                window shows; nothing is declared in them, as such a name holds in the whole program (MOD-15)
beispiele-nodes/  a small program for each of them, which shows every node in it
my-nodes/       the folder for modules that every program finds (../README.md), with a text on what it is for
```

`.github/workflows/engine-package.yml` runs both at GitHub and keeps the zip there, under "Artifacts" of the run. It is
no release, and it carries no signature: Windows warns before it opens it for the first time (`LIESMICH.txt`).

On a computer with Windows, Rust and the build tools of Visual Studio,

```
python engine/package/pack.py ../out
```

writes the folder and the zip into `../out`. With `--target x86_64-pc-windows-gnu` Linux can build it too, which is
enough to see whether it packs; the programs then ask for other libraries, and it is not what one hands on.

`pack.py` fails at a crate that carries no text of its licence, unless someone has read that crate and named it in
`BARE`. `licences/accesskit.txt` is the notice of Chromium that the code of accesskit names and its package leaves out;
it comes from the package `accesskit` 0.7.0 on PyPI. Which licences a crate may carry says `../deny.toml`.

`beispiele/6-film.mp4` is made by FFmpeg 6.1 alone, picture and sound, so it is nobody else's:

```
ffmpeg -f lavfi -i "gradients=s=640x360:r=30:d=8:speed=0.02:type=spiral:n=6:c0=#ff5533:c1=#1133aa:c2=#ffcc44:c3=#22aa88:c4=#dd3377:c5=#113344:seed=3" \
  -f lavfi -i "aevalsrc='(0.5+0.5*sin(2*PI*t/4-PI/2))*(0.16*sin(2*PI*110*t)+0.1*sin(2*PI*165*t)+0.07*sin(2*PI*220.5*t)+0.04*sin(2*PI*330*t))':s=48000:d=8" \
  -t 8 -c:v libx264 -preset slow -crf 26 -g 30 -pix_fmt yuv420p -c:a aac -b:a 96k -map_metadata -1 \
  -fflags +bitexact -flags:v +bitexact -flags:a +bitexact -movflags +faststart 6-film.mp4
```

What `trial.py` cannot see: how smoothly it runs, since the GPU at GitHub is made of software; what Windows says to a
file that comes from the internet; and a file dropped on the window, for which there is no key and no click.
