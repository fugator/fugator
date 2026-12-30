import sys,glob,os,gzip
for f in sorted(glob.glob('l-*.txt.gz')):
    g='w/w-'+f[2:-3]
    try: a,b=gzip.open(f,'rt').read().split('\n'),open(g).read().split('\n')
    except FileNotFoundError: print(g,'is missing'); continue
    h=a[0].split(); names=sorted(((int(v),k) for k,v in zip(h[::2],h[1::2])))
    print('==',g,h==b[0].split())
    a,b=a[1:],b[1:]
    for (at,k),(end,_) in zip(names,names[1:]):
        d=[i for i in range(at,end) if a[i]!=b[i]]
        if d: print(f'  {k}: {len(d)} of {end-at} other:',', '.join(f'{i-at}{"/%d"%((i-at)%73) if k=="parts" else ""}: {a[i]} {b[i]}' for i in d[:60]))
