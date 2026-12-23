import random,json,sys
random.seed(int(sys.argv[1]))
def f(d):
    if d==0 or random.random()<.25:
        return random.choice(['-0.0','0.0','1.0','-1.0','(float 0)','(float 1)','(float -1)','p.uv.x','(float p.px.x)','0.5','(- 0.0)','(float (- p.px.x 1))'])
    k=random.random()
    if k<.45: return '(if %s %s %s)'%(b(d-1),f(d-1),f(d-1))
    if k<.55: return '(- %s)'%f(d-1)
    if k<.75: return '(%s %s %s)'%(random.choice('+-*'),f(d-1),f(d-1))
    if k<.9: return '(%s %s %s)'%(random.choice(['min','max']),f(d-1),f(d-1))
    return '(abs %s)'%f(d-1)
def b(d):
    return random.choice(['(< p.px.x 1)','(= p.px.y 1)','(< %s %s)'%(f(d-1 if d>0 else 0),f(0)),'(= %s %s)'%(f(0),f(0)),'(< 0 p.px.x)'])
for i in range(int(sys.argv[2])):
    print(json.dumps(["z",str(i),'(generate (rel 1.0) (fn [p] %s))'%f(random.choice([1,2,3,4])),1,[3,2],["values",[],[],[]]]))
