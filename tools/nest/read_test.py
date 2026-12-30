# long lines on the chosen blade pass by, so that all of them can be read
from lib import *
F=T+'/rcfg/sui/config.json';open(F,'w').write(json.dumps({"face":"soft_cat","avatar_theme":False,"wall_clock":False,"dodge":False,"sleep_after":300}));time.sleep(1)
P=sh(f'pgrep -f "{T}/sui-t ui"').split()[0]
cpu=lambda:sum(int(open(f'/proc/{P}/task/{t}/schedstat').read().split()[0]) for t in os.listdir(f'/proc/{P}/task'))/1e9
mem=lambda:sum(int(l.split()[1]) for l in open(f'/proc/{P}/status') if l.startswith(('VmRSS','VmSwap')))/1024
disp('hl.dsp.focus({ monitor = "T1" })')
for a,b in (('Short','fits'),('Another one','The second message is also far too long for its blade, but not the chosen one'),('Claude Code - a project with a long name','Please look again: the first breeze comes a second after you arrive, and the end is here')): bus(f"notify-send '{a}' '{b}'").wait()
time.sleep(.4);closed();time.sleep(.3);x0,y0=dot();vp('m',x0+30,y0+30,'w',40,'d','g',1244,400,160,'u','m',300,640);time.sleep(.6)
B=(850,360,300,80);O=(850,440,360,200)
def cut(b): sh(f"grim -g '{b[0]},{b[1]} {b[2]}x{b[3]}' {T}/rd.png");return sh(f'magick {T}/rd.png -depth 8 rgb:- | md5sum')
sh(S+' call dot.open --what messages');wait(fan);t0=time.time();time.sleep(.55);a=cut(B);again=cut(B);o=cut(O);shot('r0');m0=mem()
# The blade rests after about 0.55 s, and the text sets off at 0.95 s, so both looks have to be in between.
ok('it waits a moment',again==a);ok('then the long lines move',wait(lambda:cut(B)!=a,1.5));c,t=cpu(),time.time();time.sleep(1.5);shot('r1');l=len({cut(B) for _ in range(9)});ok('and keep moving',l>4,l);c=(cpu()-c)/(time.time()-t)*100
ok('the other blades stand still',cut(O)==o);print(f'     while it moves: {c:.1f}% of one core, memory {m0:.1f} -> {mem():.1f} MB')
def still(s):
    p=None;e=time.time()+s
    while time.time()<e:
        q=cut(B)
        if q==p and q!=a: return True
        p=q;time.sleep(.15)
ok('it stops at the end of the line',still(9));shot('r2');ok('and comes back to the start',wait(lambda:cut(B)==a,24-(time.time()-t0)+4),time.time()-t0)
time.sleep(max(0,2*14.5-(time.time()-t0)));l=[];q=cut(B)
for _ in range(7): c=cpu();time.sleep(.5);l.append((cpu()-c)*200)
# the cat still blinks now and then
ok('after two rounds it rests',q==a and cut(B)==a and sorted(l)[2]<1,l)
key('Down','Down');time.sleep(.6);ok('the next one starts over',wait(lambda:(lambda q:cut(B)!=q)(cut(B)),2.5));shot('r3');closed();print(f'     closed: {mem():.1f} MB')
print(f'{sum(R)}/{len(R)}')
