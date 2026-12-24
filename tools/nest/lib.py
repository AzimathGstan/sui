import subprocess,json,time,os,re,sys
if not os.environ.get('T') or not os.environ.get('HYPRLAND_INSTANCE_SIGNATURE') or os.environ['HYPRLAND_INSTANCE_SIGNATURE'] not in open(os.environ['T']+'/env.txt').read(): sys.exit('Not in the hidden desktop. First: bash nest_up.sh; . ./up.sh')
T=os.environ['T'];S=T+'/sui-t';R=[]
def sh(c,t=10): return subprocess.run(c,shell=True,capture_output=True,text=True,timeout=t).stdout.strip()
def ok(n,c,x=''): R.append(bool(c));print(('ok   ' if c else 'FAIL ')+n+('' if c else '   '+str(x)[:300]),flush=True)
def get(p): return json.loads(sh(f'{S} get {p}') or 'true')
def hc(c): return sh("hyprctl "+c)
def disp(l): return hc(f"dispatch '{l}'")
def layers():
    o={};m=None
    for l in hc('layers').splitlines():
        a=re.match(r'Monitor (\S+):',l);b=re.search(r'xywh: (-?\d+) (-?\d+) (\d+) (\d+),.*namespace: (sui-\S+?),',l)
        if a:m=a[1]
        if b:o.setdefault(m,{})[b[5]]=tuple(map(int,b.groups()[:4]))
    return o
def fan(m='T1'): return 'sui-fan' in layers().get(m,{})
def wait(f,s=2.5):
    e=time.time()+s
    while time.time()<e:
        if f(): return True
        time.sleep(.04)
    return False
def vp(*a):
    ms=json.loads(hc('monitors -j'));sw=lambda m:(m['height'],m['width']) if m['transform']%2 else (m['width'],m['height'])
    W=max(m['x']+sw(m)[0]/m['scale'] for m in ms);H=max(m['y']+sw(m)[1]/m['scale'] for m in ms)
    subprocess.run([T+'/vp',str(round(W)),str(round(H)),*map(str,a)],timeout=15)
def typ(s): subprocess.run(['wtype','-d','12',s])
def key(*k): subprocess.run(['wtype']+[x for i in k for x in('-k',i)])
def shot(n,m='T1'): sh(f'grim -o {m} {T}/{n}.png')
def bus(c): return subprocess.Popen(c,shell=True,env={**os.environ,'DBUS_SESSION_BUS_ADDRESS':open(T+'/bus.txt').read().strip()},stdout=subprocess.PIPE,text=True)
def lvl(): return get('audio.level')
def dot(m='T1'): x,y=layers()[m]['sui-dot'][:2];return x+170,y+170
def closed(): sh(S+' call dot.close');return wait(lambda:not any('sui-fan' in v or 'sui-catch' in v for v in layers().values()))
HOME=(1214,734);D=(1244,764);import math
