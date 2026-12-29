# the z of a sleeping avatar rise and fade away, on the wall clock and on the small dot
from lib import *
F=T+'/rcfg/sui/config.json';conf=lambda **k:(open(F,'w').write(json.dumps({"face":"soft_cat","avatar_theme":False,"wall_clock":True,"dodge":False,"sleep_after":5,**k})),time.sleep(1))
P=sh(f'pgrep -f "{T}/sui-t ui"').split()[0]
cpu=lambda:sum(int(open(f'/proc/{P}/task/{t}/schedstat').read().split()[0]) for t in os.listdir(f'/proc/{P}/task'))/1e9
mem=lambda:sum(int(l.split()[1]) for l in open(f'/proc/{P}/status') if l.startswith(('VmRSS','VmSwap')))/1024
def grab(b): sh(f"grim -g '{b[0]},{b[1]} {b[2]}x{b[3]}' {T}/zz.png")
def diff():
    # how much there is that was not there without any z, and how high up it begins
    r=lambda n:subprocess.run(['magick',f'{T}/{n}.png','-colorspace','Gray','-depth','8','gray:-'],capture_output=True).stdout
    a,b=r('zz'),r('zz0');d=[abs(x-y)>60 for x,y in zip(a,b)];rows=[i//B[2] for i,x in enumerate(d) if x];return sum(d),(min(rows) if len(rows)>5 else None)
disp('hl.dsp.focus({ monitor = "T1" })')
for name,face,wall in (('wall','soft_cat',True),('small','eyes',False)):
    conf(face=face,wall_clock=wall);vp('m',300,200);time.sleep(1.4)
    if wall: Z=min(3.7,800*.4/52);x,y=dot();x+=30;y+=30;B=(int(x-58*Z),int(y-66*Z),int(42*Z),int(44*Z))
    else: x,y=dot();x+=30;y+=30;B=(x-45,y-62,60,42)
    grab(B);sh(f'cp {T}/zz.png {T}/zz0.png');time.sleep(4.2 if wall else 4.4)
    l=[];e=time.time()+7;c=cpu();n=0
    while time.time()<e:
        grab(B);l.append(diff());n+=1
        if n in (6,10,14,18): shot(f'{name}{n}')
    c=(cpu()-c)/7*100;m=[a for a,_ in l];top=[b for a,b in l if b is not None]
    ok(f'{name}: there are z',max(m)>8,m);ok(f'{name}: they rise',top and max(top)-min(top)>B[3]*.3,top);ok(f'{name}: and fade away',min(m[m.index(max(m)):])<.15*max(m),m);print(f'     {name}: {c:.1f}% of one core, {mem():.1f} MB')
    time.sleep(5);grab(B);a=cpu();time.sleep(2);b=(cpu()-a)*50;ok(f'{name}: after a while it sleeps quietly',diff()[0]<2 and b<.3,(diff(),b))
    vp('m',320,220);time.sleep(6.2);grab(B);a=diff()[0];vp('m',300,200);time.sleep(.7);
    for _ in range(3): grab(B);b=diff()[0];time.sleep(.25)
    print(f'     {name}: before waking {a:.0f}, after {b:.0f}')
conf(sleep_after=300);print(f'{sum(R)}/{len(R)}')
