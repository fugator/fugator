"""share.py ROOT S K: worker K (0-3) of share S/4 of small.py in the order GitHub does it, with a watch for programs over 60 s."""
import sys, importlib.util, time, json, threading, os, runpy, traceback
from pathlib import Path
root=Path(sys.argv[1]); S=int(sys.argv[2]); K=int(sys.argv[3]); nxt=sys.argv[4]
start=int(open(nxt).read()) if os.path.exists(nxt) else 0
s=importlib.util.spec_from_file_location('spec',str(root/'model/spec.py')); m=importlib.util.module_from_spec(s); sys.modules['spec']=m; s.loader.exec_module(m)
sp=m.Spec(root/'docs'); now=[None,time.time(),0]; tid=[0]
class Stop(Exception): pass
def watch():
    while True:
        time.sleep(1)
        if now[0] is not None and time.time()-now[1]>60:
            f=sys._current_frames().get(tid[0]); st=traceback.extract_stack(f)
            print('HANG',now[2],str(now[0])[:400],flush=True); print('   depth',len(st),[(Path(x.filename).name,x.lineno,x.name) for x in st[-14:]],flush=True)
            open(nxt,'w').write(str(now[2]+1)); os._exit(7)
threading.Thread(target=watch,daemon=True).start()
def spread(part, items):
    mine=items[S-1::4][K::4]; t0=last=time.time(); print(len(mine),'items',flush=True)
    for k in range(start,len(mine)):
        now[0]=mine[k]; now[1]=time.time(); now[2]=k
        try: part(api,[mine[k]])
        except BaseException as e: print('raised',k,type(e).__name__,str(e)[:100],str(mine[k])[:200],flush=True)
        d=time.time()-now[1]; now[0]=None
        if d>4: print('SLOW',k,round(d,1),str(mine[k])[:300],flush=True)
        if k%5000==4999: print(k+1,round((time.time()-last)/5,1),'ms',int(open('/proc/self/statm').read().split()[1])//256,'MB',flush=True); last=time.time()
    print('done',flush=True); raise Stop
def go():
    global api
    tid[0]=threading.get_ident(); sp.load(); api=sp.api(); api.spread=spread
    try: list(runpy.run_path(str(root/'model/drivers/small.py'))['run'](api))
    except Stop: pass
m.with_room(go)
