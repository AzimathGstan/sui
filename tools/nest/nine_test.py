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
