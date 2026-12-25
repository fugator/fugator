# engine/package

What makes a folder of the engine that starts on Windows with a double click, and tries it there. Nothing is installed:
one unpacks `Fugator-windows-x64.zip` and opens `Fugator.exe`. Which three programs are in it says `pack.py`; none of
them needs more than a bare Windows of 64 bits with Direct3D 12 or Vulkan.

```
pack.py         builds the programs, and packs them with beispiele/, LIESMICH.txt and the licences of the crates
trial.py        takes the zip on Windows and uses it as someone does who has only that; --defects tries the trial
desktop.py      what trial.py needs of Windows: windows, the mouse, the screen
licences/       texts that a crate asks for and does not carry
LIESMICH.txt    how to start it, in German, as it is for those who use the folder and not for those who build it
beispiele/      programs to begin with, for the same reason in German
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

What `trial.py` cannot see: how smoothly it runs, since the GPU at GitHub is made of software; what Windows says to a
file that comes from the internet; and a file dropped on the window, for which there is no key and no click.
