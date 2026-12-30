import glob,gzip,os,sys
v=sys.argv[1]
for f in sorted(glob.glob('late/*.txt.gz')):
    g=f'w/{v}-'+os.path.basename(f)[:-3]
    try: a,b=gzip.open(f,'rt').read().split(),open(g).read().split()
    except FileNotFoundError: print(g,'is missing'); continue
    d=[i for i in range(min(len(a),len(b))) if a[i]!=b[i]]
    print('==',g,len(a),len(b),len(d),'other')
    runs=[]
    for i in d:
        if runs and runs[-1][1]==i-1: runs[-1][1]=i
        else: runs.append([i,i])
    print('  ',len(runs),'runs:',' '.join(f'{x}-{y}' for x,y in runs[:30]))
    print('  ',', '.join(f'{i}: {a[i]} {b[i]}' for i in d[:24]))
