import random,json,sys
random.seed(int(sys.argv[1]))
L=['3.0','7.0','0.1','-0.3','0.5','2.0','1.0','-1.0','0.0','-0.0','1.0e10','-3.0','0.7','123.25','1.0e-10']
V=['p.uv.x','p.uv.y','(float p.px.x)','(float p.px.y)','(float 3)','(float (+ p.px.x 1))','h','(float n)']
def f(d):
    if d==0 or random.random()<.2:
        return random.choice(L if random.random()<.5 else V)
    k=random.random()
    if k<.15: return '(if %s %s %s)'%(b(d-1),f(d-1),f(d-1))
    if k<.2: return '(- %s)'%f(d-1)
    if k<.45: return '(/ %s)'%' '.join(f(d-1) for _ in range(random.choice([2,2,3,3,4])))
    if k<.85: return '(%s %s)'%(random.choice('+-**'),' '.join(f(d-1) for _ in range(random.choice([2,2,3,4]))))
    if k<.95: return '(%s %s %s)'%(random.choice(['min','max']),f(d-1),f(d-1))
    return '(%s %s)'%(random.choice(['abs','floor','ceil','round','sqrt','fract'][:4]),f(d-1))
def b(d):
    return random.choice(['(< p.px.x 1)','(= p.px.y 1)','(< %s %s)'%(f(max(d,0)),f(0))])
for i in range(int(sys.argv[2])):
    print(json.dumps(["f",str(i),'(let [n (+ (prev n 0) 1) h (/ (float n) 7.0)] (generate (rel 1.0) (fn [p] %s)))'%f(random.choice([1,2,2,3,3,4])),2,[3,2],["values",[],[],[]]]))
