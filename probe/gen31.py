# gen26.py: as gen25, with enums in one another and patterns in patterns, lists of for-each and filter in the body, hashes of keywords
# that are the names of options too, and the whole for-each in a fn.
# gen26.py SEED N OUT: small well typed bodies of a for-each over a pool on the GPU, made as trees, so that nearly all pass the
# checker; dense in what decides whether a part is computed at all: names nothing reads, start values with branches, nested
# conditions, (entered?), numbers that are not finite in elements that do not take the branch, definitions with branches.
# Each is swapped once to four times: a part is made anew, taken out, wrapped or gets a name.
import random,sys,json
seed,n=int(sys.argv[1]),int(sys.argv[2]); R=random.Random(seed)
def pick(*a): return R.choice(a)
class N:
    __slots__=('t','env','p','st')
    def __init__(s,t,env,st,*p): s.t,s.env,s.st,s.p=t,env,st,list(p)
    def text(s): return ''.join(q if isinstance(q,str) else q.text() for q in s.p)
    def copy(s): return N(s.t,s.env,s.st,*[q if isinstance(q,str) else q.copy() for q in s.p])
    def all(s,up=None,at=0,got=None):
        got=[] if got is None else got; got.append((s,up,at))
        for i,q in enumerate(s.p):
            if isinstance(q,N): q.all(s,i,got)
        return got
DEFS="""(defenum E (N) (A Float) (B Int Bool))
(defenum F (X) (Y Int))
(defenum G (M) (P F) (Q Int F))
(defop one [(l (List Int))] -> Int 1)
(defop cnt [(a Int)] -> Int (let [n (+ (prev n 0) a)] n))
(defop sel [(c Bool) (y Int)] -> Int (if c (let [m (if (entered?) y (prev m 0))] m) (let [u (prev y 7)] y)))
(defop lag [(y Float) (c Bool)] -> Float (let [v (if c (prev v y) y)] (if (< (/ 1.0 v) 1.0) v y)))"""
C=[0]
def new(): C[0]+=1; return pick('a','b','c','d')+str(C[0])
def named(v,q):   # a swap finds what stands in a name of its own
    if R.random()>q: return v
    a=new(); return N(v.t,v.env,v.st,f'(let [{a} ',v,f'] {a})')
def start(t,env):   # a start value, with branches of its own
    l=lambda: N(t,env,False,pick(*LIT[t]))
    if R.random()<.5: return l()
    return N(t,env,False,'(if ',e('B',1,env,R.random()<.4),' ',l(),' ',l(),')')
MODE=['reset']
NEST=[False]
LIT={'I':['0','1','2','3','5'],'F':['0.5','1.0','2.0','0.0'],'B':['true','false','(= (mod (+ t i) 3) 0)','(= (mod (+ t i) 2) 0)','(< i (mod t 4))','(= t 3)'],'K':[':red',':blue',':new',':init',':capacity',':else',':index'],'H':['(X)','(Y 1)','(Y 2)'],'G':['(M)','(P (X))','(P (Y 1))','(Q 1 (Y 2))'],'L':['(range 2)','(range 3)','(range 0)'],'E':['(N)','(A 0.5)','(B 1 true)','(A 0.0)']}
def leaf(t,env,st):
    have=[a for a,k in env if k==t]
    return N(t,env,st,pick(*have) if have and R.random()<.7 else pick(*LIT[t]))
def fade(d,env,g,m):
    a=new()
    time=pick(lambda:'0.05',lambda:'0.1',lambda:'0.3',lambda:N('F',env,False,'(* 0.05 ',e('F',1,env,False),')'),lambda:N('F',env,False,'(if ',e('B',1,env,False),' 0.04 0.12)'))()
    more=pick('','',' :inactive :reset',' :inactive :freeze')
    of=pick('E','E','G','H','V')
    if of=='E': b=['((N) ',g('F'),') ',f'((A {a}) ',g('F',1,[(a,'F')]),') ',f'((B {a} {a}b) ',g('F',1,[(a,'I'),(a+'b','B')]),')']; k=3
    if of=='G': b=['((M) ',g('F'),') ',f'((P (Y {a})) ',g('F',1,[(a,'I')]),') ',f'((P {a}) ',g('F',1,[(a,'H')]),') ',f'((Q {a} {a}b) ',g('F',1,[(a,'I'),(a+'b','H')]),')']; k=4
    if of=='H': b=['((X) ',g('F'),') ',f'((Y {a}) ',g('F',1,[(a,'I')]),')']; k=2
    if of=='V':
        v=new(); return m(f'(let [{v} (xfade ',g('H'),' :time ',time,more,' ((X) (vec2 ',g('F'),' ',g('F'),f')) ((Y {a}) (vec2 (float {a}) ',g('F',1,[(a,'I')]),f')))] (- {v}.x {v}.y))')
    parts=[b[0:3]] + [b[3*q:3*q+3] for q in range(1,k)]
    if R.random()<.25 and of!='G': R.shuffle(parts)
    if R.random()<.25: parts=parts[:-1]+[['(_ ',g('F'),')']]
    flat=[x for q in parts for x in q]
    v=m('(xfade ',g(of),' :time ',time,more,' ',*flat,')')
    return named(v,.8)
def e(t,d,env,st=True):
    if d<=0 or R.random()<.1: return leaf(t,env,st)
    g=lambda k,q=1,more=(),s=None: e(k,d-q,env+list(more),st if s is None else s)
    m=lambda *p: N(t,env,st,*p)
    r=R.random()
    if t=='L':
        a=new()
        if r<.15: return m('(range ',g('I'),' :max 3)')
        if r<.40: return m(f'(for-each [{a} ',g('L'),'] ',e('I',d-1,env+[(a,'I')],False),')')
        if r<.65: return m('(bounded (filter ',g('L'),f' (fn [{a}] ',e('B',d-1,env+[(a,'I')],False),')) 4)')
        if r<.75: return m('(if ',g('B'),' ',g('L'),' ',g('L'),')')
        if r<.82: return m('(bounded ',g('L'),' ',str(pick(1,2)),')')
        return leaf(t,env,st)
    if t in 'IB' and r<.16:
        a,b=new(),new()
        if t=='B': return pick(lambda:m('(= ',g('G'),' ',g('G'),')'),lambda:m('(= ',g('E'),' ',g('E'),')'),lambda:m('(= ',g('H'),' ',g('H'),')'))()
        return pick(lambda:m('(count ',g('L'),')'),lambda:m('(one ',g('L'),')'),lambda:m('(sum ',g('L'),')'),lambda:m('(min-of ',g('L'),' :else ',g('I'),')'),
          lambda:m('(mod (hash ',g('K'),' ',g('I'),') 97)'),lambda:m('(mod (hash ',g('K'),' ',g('K'),') 97)'),
          lambda:m(f'(fold ',g('I'),' ',g('L'),f' (fn [{a} {b}] ',e('I',d-1,env+[(a,'I'),(b,'I')],False),'))'))()
    if r>.93 and t in 'IFB' and NEST[0]:
        a=new(); return m('(match ',g('G'),f' ((P (Y {a})) ',g(t,1,[(a,'I')]),f') ((Q {a} (X)) ',g(t,1,[(a,'I')]),f') ((P {a}) ',g(t,1,[(a,'H')]),') (_ ',g(t),'))')
    if r<.20: return named(m('(if ',g('B'),' ',g(t),' ',g(t),')'),.6 if st else 0)
    if r<.32:
        a=new(); k=pick('I','F','B','K','E','B','G','H'); return m(f'(let [{a} ',g(k),'] ',g(t,1,[(a,k)] if R.random()<.7 else ()),')')
    if r<.36 : 
        a=new(); k=pick('I','F','B'); return m('(match ',g('E'),' ((N) ',g(t),f') ((A {a}) ',g(t,1,[(a,'F')]),f') ((B {a} {a}b) ',g(t,1,[(a,'I'),(a+'b','B')]),'))')
    if st:
        if r<.46: a=new(); return m(f'(let [{a} ',g(t),f'] (prev {a} ',start(t,env),'))') if R.random()<.6 else named(m('(prev ',g(t),' ',start(t,env),')'),.95)
        if r<.53:
            a=new(); inner=e(t,d-2,env,st); return m(f'(let [{a} (if ',g('B'),f' (prev {a} ',start(t,env),') ',inner,')] ',g(t,2,[(a,t)]),')')
        if r<.58: return named(m('(reset-when ',g('B'),' ',g(t),')'),.95) if MODE[0]=='reset' else m('(if (entered?) ',g(t),' ',g(t),')')
        if r<.64: return named(m('(every-when ',g('B'),' ',g(t),')'),.95) if MODE[0]=='every' else m('(if (entered?) ',g(t),' ',g(t),')')
        if r<.67 and MODE[0]=='every': return named(m(f'(every {pick(2,3)} ',g(t),')'),.95)
        if r<.88 and t=='F': return fade(d,env,g,m)
        if r<.72: return m('(if (entered?) ',g(t),' ',g(t),')')
    if t=='I':
        if st and r<.80: return m('(cnt ',g('I'),')') if R.random()<.5 else m('(sel ',g('B'),' ',g('I'),')')
        a,b=new(),new()
        if r<.86: return m('(fold ',g('I',2),f' (range {pick(0,1,2,3)}) (fn [{a} {b}] ',e('I',d-1,env+[(a,'I'),(b,'I')],False),'))')
        return m(f"({pick('+','-','+')} ",g('I'),' ',g('I'),')') if R.random()<.7 else m('(mod ',g('I'),f' {pick(2,3)})')
    if t=='F':
        if st and r<.78: return m('(lag ',g('F'),' ',g('B'),')')
        if r<.84: return m('(/ 1.0 ',g('F'),')')
        if r<.90: return m('(float ',g('I'),')')
        return m(f"({pick('+','*','-')} ",g('F'),' ',g('F'),')')
    if t=='B':
        if st and r<.80: return m(pick('(entered?)','(pulse-every 2)' if MODE[0]=='every' else '(entered?)','(entered?)'))
        return pick(lambda:m('(< ',g('I'),' ',g('I'),')'),lambda:m('(< ',g('F'),' ',g('F'),')'),lambda:m('(not ',g('B'),')'),lambda:m('(= ',g('K'),' ',g('K'),')'),lambda:m('(= ',g('I'),' ',g('I'),')'),lambda:m('(< (/ 1.0 ',g('F'),') 1.0)'))()
    if t=='H': return m('(Y ',g('I'),')')
    if t=='G': return pick(lambda:m('(P ',g('H'),')'),lambda:m('(Q ',g('I'),' ',g('H'),')'))()
    if t=='E': return pick(lambda:m('(A ',g('F'),')'),lambda:m('(B ',g('I'),' ',g('B'),')'))()
    return leaf(t,env,st)
def mutate(root):
    root=root.copy()
    for _ in range(pick(1,1,1,2,3)):
        nodes=root.all(); x,up,at=pick(*nodes); r=R.random()
        names=set(a for a,_ in x.env)
        inside=[y for y,_,_ in x.all()[1:] if y.t==x.t and set(a for a,_ in y.env)<=names]
        if r<.30 and inside: v=pick(*inside)
        elif r<.45: v=N(x.t,x.env,x.st,'(if ',e('B',pick(0,1,2),x.env,x.st),' ',*((x,' ',e(x.t,1,x.env,x.st)) if R.random()<.5 else (e(x.t,1,x.env,x.st),' ',x)),')')
        elif r<.53: a=new(); v=N(x.t,x.env,x.st,f'(let [{a} ',x,'] ',e(x.t,1,x.env+[(a,x.t)],x.st),')')
        elif r<.60 and x.st: a=new(); v=N(x.t,x.env,x.st,f'(let [{a} ',x,f'] (prev {a} ',start(x.t,x.env),'))')
        elif r<.66 and x.st: v=named(N(x.t,x.env,x.st,'(reset-when ' if MODE[0]=='reset' else '(every-when ',e('B',1,x.env,x.st),' ',x,')'),.95)
        elif r<.78: v=leaf(x.t,x.env,x.st)
        else: v=e(x.t,pick(1,2,3),x.env,x.st)
        if up is None: root=v
        else: up.p[at]=v
    return root
def program():
    NEST[0]=R.random()<.15
    C[0]=0; MODE[:]=[pick('reset','every'),R.random()<.1]; t=pick('F','F','I'); cap=R.randrange(2,5); ty={'F':'Float','I':'Int'}[t]; init={'F':'(fn [k] (float k))','I':'(fn [k] k)'}[t]
    some={'F':'(for-each [k (range (mod t 3))] (float (- t (* 2 k))))','I':'(for-each [k (range (mod t 3))] (- t k))'}[t]
    ps=pick(f'(pool {ty} :capacity {cap} :init {init})',f'(append (prev ps (pool {ty} :capacity {cap} :overflow :ring :init {init})) {some})',
      f"(append (filter (prev ps (pool {ty} :capacity {cap} :init {init})) (fn [x] {'(not (= (mod t 3) 0))' if R.random()<.3 else '(< x (float (mod t 4)))' if t=='F' else '(< (mod (+ x t) 3) 2)'})) {some})")
    env=[('x',t),('x',t),('i','I'),('t','I')]; u='F'; in_fn=False; body=e(u,R.randrange(2,6),env,not in_fn); a=pick('','','',{'reset':'(reset-when (= (mod t 3) 2) ','every':'(every-when (= (mod t 2) 0) '}[MODE[0]])
    if in_fn: a=''
    text=lambda b: f"{DEFS}\n(let [t (+ (prev t 0) 1)\n  ps {ps} f (fn [q] (for-each [x ps :index i] {b.text()}))]\n  (f 1))" if in_fn else f"{DEFS}\n(let [t (+ (prev t 0) 1)\n  ps {ps}]\n  {a}(for-each [x ps :index i] {b.text()}){')' if a else ''})"
    olds=[body]; p=text(body); at=0
    for _ in range(pick(0,0,1,1,2,3)):
        at+=pick(1,1,2); b=olds[0] if len(olds)>1 and R.random()<.2 else mutate(olds[-1]); olds.append(b); p+=f"\n;; === swap {at}\n"+text(b)
    return f"2x1@{at+pick(2,3)}\n"+p
for _ in range(n):
    while True:
        p=program()
        if 'xfade' in p and len(p)<6000: break
    h,q=p.split('\n',1); z,k=h.split('@')
    print(json.dumps(['h','x',q,int(k)+R.randrange(6),[int(v) for v in z.split('x')],['values',[],[],[]]]))
