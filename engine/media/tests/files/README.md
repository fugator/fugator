# Test files

Small files that the tests of `fugator-media` read. FFmpeg 6.1 made those with pictures and sound, with
`B="-map_metadata -1 -fflags +bitexact -flags:v +bitexact -flags:a +bitexact"`.

## Films

64 x 48 texels, 25 pictures in a second. Picture N is grey, with the brightness 20 + 4 N of 16 to 235; its upper left
quarter is white.

`G="geq=lum='if(lt(X,W/2)*lt(Y,H/2),235,20+4*N)':cb=128:cr=128"`,
`X="-c:v libx264 -preset slow -crf 12 -bf 3 -g 12 -keyint_min 12 -sc_threshold 0 -pix_fmt yuv420p"`, and
`I="-f lavfi -i color=black:size=64x48:rate=25"`.

| File | What it is | Made with |
| --- | --- | --- |
| `steady.mp4` | 50 pictures | `$I -t 2 -vf "$G" $X $B` |
| `turned.mp4` | the same, to be turned by a quarter | `-display_rotation -90 -i steady.mp4 -c copy $B` |
| `cut.mp4` | the same from 0.8 s on, by its list of edits | `-ss 0.8 -i steady.mp4 -c copy $B` |
| `uneven.mp4` | each fifth picture is missing | `$I -t 2 -vf "$G,select='not(eq(mod(n,5),2))'" -fps_mode vfr $X $B` |
| `blocks.mov` | HAP, 12 pictures, not packed any further | `$I -frames:v 12 -vf "$G" -c:v hap -format hap -compressor none $B` |
| `differences.mov` | HAP Q, 12 pictures | `$I -frames:v 12 -vf "$G" -c:v hap -format hap_q $B` |
| `opacity.mov` | HAP Alpha, 12 pictures in three chunks; the lower half has the opacity 128 of 255 | as above with `-format hap_alpha -chunks 3` |

## Sounds

Half a second with 32 000 samples in it: on the left a sine of 440 Hz that reaches 0.4, on the right one of 1000 Hz that
reaches 0.2. `S="-f lavfi -i aevalsrc=0.4*sin(2*PI*440*t)|0.2*sin(2*PI*1000*t):s=32000:d=0.5"` and
`A="-c:a aac -aac_coder fast -aac_pns 0 -b:a 160k"`.

| File | What it is | Made with |
| --- | --- | --- |
| `tone.flac` | FLAC | `$S -c:a flac $B` |
| `tone.mp3` | MP3 with a note on its length | `$S -c:a libmp3lame -b:a 192k $B` |
| `bare.mp3` | MP3 without one | `$S -c:a libmp3lame -b:a 64k -write_xing 0 -id3v2_version 0 $B` |
| `tone.ogg` | Vorbis | `$S -c:a libvorbis -q:a 3 $B` |
| `tone.m4a` | AAC | `$S $A $B` |
| `sounding.mp4` | AAC beside black pictures | `$I -t 0.5 $S -c:v libx264 -crf 30 -pix_fmt yuv420p $A $B` |
| `opus.mp4` | the same with Opus, which is not read | `-i sounding.mp4 -c:v copy -c:a libopus -b:a 32k -ar 48000 $B` |

## Fonts

`python fonts.py` makes them with fonttools 4.69.1. A sign is 1000 units high, 700 of them above the line of the letters
and 200 below, and a line stands 1000 below the one before.

| File | What it is |
| --- | --- |
| `squares.ttf` | outlines as TrueType has them: squares, and a round `o`. `ab` stand nearer to each other, `fi` have a picture together, `1` is as wide as `2` only with `tnum`, `c` and `s` have colours of their own, and two letters of Hebrew stand nearer by the rules for that script |
| `curves.otf` | the round `o` as PostScript has it, and nothing else |
