from lib import *
# In a list the chosen blade is the one that lies most level. Its gold frame shows how it lies: a level one is wide and low.
L=lambda: open(T+'/sys.log').read()
open(T+'/rcfg/sui/config.json','w').write('{"face":"cat","dodge":false}');time.sleep(.7);disp('hl.dsp.focus({ monitor = "T1" })')
def frame(n):
    shot(n);v=subprocess.run(['magick',f'{T}/{n}.png','-alpha','off','-depth','8','rgb:-'],capture_output=True).stdout;W=1280
    g=[(i//3%W,i//3//W) for i in range(0,len(v),3) if abs(v[i]-250)<14 and abs(v[i+1]-196)<14 and abs(v[i+2]-70)<20]
    if len(g)<80: return None
    x,y=zip(*g);return min(x),min(y),max(x),max(y)
def opn(): vp('m',640,60);sh(S+' call dot.open --what wifi');wait(fan);time.sleep(1.2)
r={}
for n,x,y in(('br',1244,764),('bl',36,764),('tl',36,36),('tr',1244,36),('r',1244,400),('l',36,400)):
    a=dot()
    if (a[0]+30,a[1]+30)!=(x,y): vp('m',a[0]+30,a[1]+30,'w',40,'d','g',x,y,160,'u');time.sleep(1.4)
    opn();key('Tab');time.sleep(.7);b=frame(n);r[n]=b and (round((b[3]-b[1])/(b[2]-b[0]),2),(b[1]+b[3])//2-y);closed();time.sleep(.6)
print('     height by width of the frame, and how far below the dot (the ring of the Wi-Fi button is gold too):',r)
ok('the chosen blade lies level from every corner and side',all(v and v[0]<.55 for v in r.values()),r)
ok('beside the dot, not above or below it',all(v and abs(v[1])<70 for v in r.values()),r)
# In a lower corner the list goes on upward, in an upper one downward: the arrows go where they point, and Tab always goes on.
a=dot();vp('m',a[0]+30,a[1]+30,'w',40,'d','g',1244,764,160,'u');time.sleep(1.4)
opn();key('Tab');time.sleep(.5);first=frame('f1');key('Up');time.sleep(.6);u=frame('f2');key('Down');time.sleep(.6);back=frame('f3');closed();time.sleep(.5)
opn();key('Tab');time.sleep(.3);key('Tab');time.sleep(.6);t=frame('f4');closed();time.sleep(.5)
near=lambda a,b: a and b and all(abs(i-j)<4 for i,j in zip(a,b))
ok('in a lower corner Up goes on and Down comes back',near(first,back) and not near(first,u) and near(u,t),(first,u,back,t))
opn();key('Tab');time.sleep(.3)
for k in range(7): key('Up');time.sleep(.12)
time.sleep(.6);b=frame('f5');ok('turning keeps it in its place',b and (b[3]-b[1])/(b[2]-b[0])<.55 and abs(b[3]-first[3])<8,(first,b));closed()
print(f'{sum(R)}/{len(R)}')
