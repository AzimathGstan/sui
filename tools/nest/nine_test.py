from lib import *
import math
disp('hl.dsp.focus({ monitor = "T1" })');vp('m',300,300)
for a,b in [('Tests','32 of 32 pass'),('Mei','are we still on for tonight?'),('Backup finished','2.1 GB copied to the drive in the cellar, nothing was skipped and nothing failed')]: bus(f"notify-send '{a}' '{b}'").wait()
time.sleep(.3);wait(fan);ok('dot.close folds a message',closed());time.sleep(.3)
f=bus(f'exec python3 {T}/fake.py {T}/fake.log');time.sleep(.6)
P=[(36,36),(640,36),(1244,36),(36,400),(640,400),(1244,400),(36,764),(640,764),(1244,764)]
for i,(px,py) in enumerate(P):
    x,y=dot();vp('m',x+30,y+30,'w',40,'d','g',px,py,160,'u','m',640,250 if py>300 else 600);time.sleep(.3)
    sh(S+' call dot.toggle');wait(fan);time.sleep(.55);shot(f'k{i}')
    for t,n in (('wifi net','r'),('messages','t')):
        typ(t);time.sleep(.15);key('Return');time.sleep(.2);key('Down','Down');time.sleep(.5);shot(f'{n}{i}')
    closed();time.sleep(.2)
f.terminate()
ok('home again',dot()==HOME,dot())
# near a corner of the side edge a long list must not pull the small buttons under the soft cat
F=T+'/rcfg/sui/config.json';open(F,'w').write(json.dumps({"face":"soft_cat","avatar_theme":True,"dodge":False,"wall_clock":False}));time.sleep(1)
for i in range(5): bus(f"notify-send 'Message {i}' 'a few words'").wait()
time.sleep(.3);closed()
def pale(b):
    # the largest piece in the colour of a button that is on: the Wi-Fi and the Bluetooth together
    sh(f"grim -g '{b[0]},{b[1]} {b[2]}x{b[3]}' {T}/hub.png");return int(sh(f"magick {T}/hub.png -fuzz 3% -fill black +opaque '#f8e8ee' -fill white -opaque '#f8e8ee' -format '%[fx:round(mean*w*h)]' info:") or 0)
A={}
for y in (400,300,212,120):
    x0,y0=dot();vp('m',x0+30,y0+30,'w',40,'d','g',1244,y,160,'u','m',300,640);time.sleep(.6);sh(S+' call dot.open --what messages');wait(fan);time.sleep(.9);shot(f'hub{y}');A[y]=pale((1244-125,y-100,125,200));closed();time.sleep(.3)
print('     pale pixels of the buttons:',A);ok('the small buttons are never under the cat',min(A.values())>900,A)
print(f'{sum(R)}/{len(R)}')
