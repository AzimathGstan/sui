# what a cat holds and wears: a microphone, a camera, headphones. Records only from the silent test output, and the cameras are empty files.
from lib import *
F=T+'/rcfg/sui/config.json';disp('hl.dsp.focus({ monitor = "T1" })');vp('m',300,150)
def face(f): open(F,'w').write(json.dumps({'sleep_after':300,'dodge':False,'face':f}));time.sleep(1.4)
def count(c,x,y,w,h,by=9):
    b=subprocess.run(f'grim -g "{round(x)},{round(y)} {w}x{h}" -t ppm -',shell=True,capture_output=True).stdout[-w*h*3:]
    return sum(all(abs(b[i+k]-c[k])<=by for k in range(3)) for i in range(0,len(b),3))
METAL=(188,185,188);GOLD=(250,196,70)
mic=lambda:count(METAL,D[0]-6,D[1]-34,20,20)>60       # held by the tail, over the back
cam=lambda:count(METAL,D[0]-44,D[1]-28,26,22)>90      # on the head
phones=lambda:count(GOLD,D[0]-42,D[1]-20,48,44)>60    # both ears
none=lambda:not mic() and not cam() and not phones()
S0=os.environ.get('SUI_SINK','suitest');hold=lambda f:subprocess.Popen([sys.executable,'-c',f'import time;f=open({f!r});time.sleep(60)'])
rec=lambda n='recorder':subprocess.Popen(['parec','-d',S0+'.monitor','--client-name='+n],stdout=-3)
face('soft_cat');time.sleep(.5)
ok('nothing is in use at first',get('microphone')==[] and get('camera')==[],(get('microphone'),get('camera')));ok('and the cat holds nothing',none());shot('r0')
r=rec();ok('a program that records is known by name',wait(lambda:get('microphone') in (['parec'],['pacat'])),get('microphone'));ok('the tail holds a microphone',wait(mic));time.sleep(1.2);shot('r1')
sh(f'pactl set-source-mute {S0}.monitor 1');ok('not while the microphone is muted',wait(lambda:get('microphone')==[]) and wait(none),get('microphone'));sh(f'pactl set-source-mute {S0}.monitor 0');ok('and again after that',wait(lambda:get('microphone')!=[]) and wait(mic))
f=open(T+'/cams/video0');time.sleep(.05);f.close();time.sleep(.9);ok('a short look at the camera does not count',get('camera')==[],get('camera'))
c=hold(T+'/cams/video0');ok('a program that keeps the camera open is known',wait(lambda:len(get('camera'))==1 and get('camera')[0].startswith('python')),get('camera'));ok('the cat wears it and still holds the microphone',wait(lambda:cam() and mic()));time.sleep(1.2);shot('r2')
p=bus(f'exec python3 {T}/fake.py {T}/fake.log');wait(lambda:get('media.playing') is True);time.sleep(.8);ok('the camera has the head, not the headphones',cam() and not phones())
vp('m',300,150);sh(S+' call dot.toggle');wait(fan);time.sleep(.9);shot('r3');closed();time.sleep(.6)
c.kill();ok('the camera goes when it is closed, and the headphones come',wait(lambda:get('camera')==[]) and wait(lambda:phones() and not cam()),get('camera'))
r.kill();ok('the microphone goes when the recording ends',wait(lambda:get('microphone')==[]) and wait(lambda:not mic()),get('microphone'));time.sleep(1);shot('r4')
sh(S+' call media.toggle');ok('no headphones while the music is paused',wait(lambda:not phones()))
open(T+'/cams/video7','w').close();time.sleep(.7);c=hold(T+'/cams/video7');ok('a camera that was plugged in later counts',wait(lambda:len(get('camera'))==1),get('camera'));os.remove(T+'/cams/video7')
face('eyes');time.sleep(.4);n=count(METAL,D[0]-50,D[1]-36,100,72);ok('the other faces stay as they are',n==0,n);shot('r5')
for f in ('cat','black_cat','curled_cat'): face(f);r=rec();time.sleep(2);shot('r-'+f);r.kill();time.sleep(.6)
c.kill();p.terminate();ok('nothing is left at the end',wait(lambda:get('camera')==[] and get('microphone')==[]))
print(f'{sum(R)}/{len(R)}')
