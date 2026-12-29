# the wind in the scene of the soft cat: clouds and grass move slowly and all the time, but only while somebody can see it
from lib import *
F=T+'/rcfg/sui/config.json';conf=lambda **k:(open(F,'w').write(json.dumps({"face":"soft_cat","avatar_theme":True,"wall_clock":True,"sleep_after":300,**k})),time.sleep(1.2))
W,H=1280,800;Z=min(3.7,min(W,H)*.4/52);CX=min(W*.67,W-56*Z);G=H*.81
cloud=(int(.62*W-120),int(.27*H-60),330,64);grass=(int(CX-60*Z-9*Z),int(G+3*Z-16*Z),int(24*Z),int(15*Z))
def cut(b): sh(f"grim -g '{b[0]},{b[1]} {b[2]}x{b[3]}' {T}/mv.png");return sh(f'magick {T}/mv.png -depth 8 rgb:- | md5sum')
def seen(b,s):
    # how many different pictures there are within some seconds, and how many were taken
    l=[];e=time.time()+s
    while time.time()<e: l.append(cut(b));time.sleep(.2)
    return len(set(l)),len(l)
def left():
    # where the big cloud is, from the light in a thin line through it, finer than a pixel
    sh(f"grim -g '{cloud[0]-20},{int(.27*H)-6} 420x1' {T}/ln.png");v=[float(x) for x in sh(f"magick {T}/ln.png -colorspace Gray -depth 16 txt:- | sed -n 's/.*gray(\\([0-9.]*\\).*/\\1/p'").split()];lo=min(v);w=[x-lo for x in v];return sum(i*x for i,x in enumerate(w))/(sum(w) or 1)
P=sh(f'pgrep -f "{T}/sui-t ui"').split()[0]
cpu=lambda:sum(int(open(f'/proc/{P}/task/{t}/schedstat').read().split()[0]) for t in os.listdir(f'/proc/{P}/task'))/1e9
def quiet(n=7):
    l=[]
    for _ in range(n): c=cpu();time.sleep(.5);l.append((cpu()-c)*200)
    return sorted(l)
mem=lambda:sum(int(l.split()[1]) for l in open(f'/proc/{P}/status') if l.startswith(('VmRSS','VmSwap')))/1024
disp('hl.dsp.focus({ monitor = "T1" })');vp('m',300,200);conf();time.sleep(3);shot('a0')
a=seen(cloud,2);b=seen(grass,2);ok('the clouds move all the time',a[0]>=a[1]-1,a);ok('and the grass',b[0]>=b[1]-1,b)
l=quiet(16);print(f'     two monitors: {l[8]:.1f}% of one core in the middle, {sum(l)/len(l):.1f}% on average with the cat, memory {mem():.1f} MB');ok('it is cheap',l[8]<4,l)
p=[(time.time(),left()) for _ in range(12) if not time.sleep(.25)];d=[(b[1]-a[1])/(b[0]-a[0]) for a,b in zip(p,p[1:])];v=(p[-1][1]-p[0][1])/(p[-1][0]-p[0][0]);print(f'     the big cloud: {v:.1f} pixels in a second, from step to step',' '.join(f'{x:.1f}' for x in d));ok('slowly to the right, and smoothly',2<v<7 and min(d)>0 and max(d)<2.2*v,d);shot('a1')
w=subprocess.Popen(['kitty','--config','NONE','--class','one','-o','background_opacity=0','-o','confirm_os_window_close=0','sleep','60'],stdout=-3,stderr=-3);wait(lambda:'class: one' in hc('clients'),6);time.sleep(.4);disp('hl.dsp.focus({ monitor = "T2" })');w2=subprocess.Popen(['kitty','--config','NONE','--class','two','-o','background_opacity=0','sleep','60'],stdout=-3,stderr=-3);wait(lambda:'class: two' in hc('clients'),6);time.sleep(1.5)
ok('there is a window on each',[m['empty'] for m in get('desktop.monitors')]==[False,False],get('desktop.monitors'));n=seen(cloud,2.5);l=quiet();ok('with windows everywhere nothing moves',n[0]==1 and l[2]<1,(n,l))
w.terminate();w2.terminate();wait(lambda:get('desktop.monitors')[0]['empty'],4);time.sleep(.5);n=seen(grass,1.5);ok('back at the wallpaper it goes on',n[0]>=n[1]-1,n)
conf(sleep_after=5);vp('m',310,200);time.sleep(6.2);n=seen(cloud,1.5);ok('it goes on when the cat falls asleep',n[0]>2,n);time.sleep(6);n=seen(cloud,2);l=quiet();ok('and is still after a while',n[0]==1 and l[-1]<1,(n,l));shot('a4')
conf();vp('m',330,200);time.sleep(.6);n=seen(grass,1.5);ok('it wakes with the cat',n[0]>2,n)
subprocess.run(f'{S} call system.lock',shell=True);time.sleep(1.2);n=seen(grass,1.5);ok('on the lock screen too',n[0]>2,n);shot('a3');typ('horse');time.sleep(.3);key('Return');ok('open again',wait(lambda:not isinstance(get('lock'),dict),5))
sh(S+' call dot.set_face --name eyes');time.sleep(1.5);n=seen(cloud,1.5);ok('another avatar has none of it',n[0]==1,n);sh(S+' call dot.set_face --name soft_cat');time.sleep(2);n=seen(grass,1.5);ok('and back',n[0]>2,n)
print(f'{sum(R)}/{len(R)}')
