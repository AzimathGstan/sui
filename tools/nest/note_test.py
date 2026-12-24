# run after "up.sh note": another program owns the messages
from lib import *
disp('hl.dsp.focus({ monitor = "T1" })');vp('m',300,300);N=lambda:get('notifications')
import math
def ring(i,r=82):
    a=math.radians(-135+(-40.5+27*i));return D[0]+math.cos(a)*r,D[1]+math.sin(a)*r
ok('it listens instead of owning',not N()['mine'] and N()['mirror'],N())
bus("notify-send -a kitty 'Build finished' 'sui 0.1 compiled in 17 seconds without a single warning, and all the tests pass'");ok('a message for the other program shows up',wait(lambda:len(N()['list'])==1) and wait(fan),N());time.sleep(.6);shot('h1')
ok('with its number there',N()['list'][0]['id']==41 and N()['list'][0]['mirror'],N())
time.sleep(.2);vp('m',1080,764,'w',500);shot('h2');vp('l','w',500);shot('h3');closed()
for i,(a,b,c) in enumerate([('firefox','Download complete','photos-2026.zip, 214 MB'),('Discord','Mei','are we still on for tonight?'),('','Battery low','Mouse is at 10 percent'),('kitty','Tests','32 of 32 pass'),('firefox','Calendar','Standup in five minutes')]): bus(f"notify-send -a '{a}' '{b}' '{c}'").wait()
time.sleep(.6);shot('h4');closed();sh(S+' call dot.toggle');wait(fan);time.sleep(.6);shot('h5');vp('s',2,'w',500);shot('h6');vp('s',-4,'w',300,'m',*[D[0]+math.cos(math.radians(-135))*220,D[1]+math.sin(math.radians(-135))*220],'w',300);shot('h7')
n=len(N()['list']);vp('r');ok('right click dismisses, there as well',wait(lambda:len(N()['list'])==n-1) and wait(lambda:'closed' in open(T+'/note.log').read()),(n,len(N()['list'])))
key('Down','Return');time.sleep(.6);shot('h8');closed();sh(S+' call notification.clear');ok('dismiss all',wait(lambda:N()['list']==[]))
bus("notify-send -a Discord 'Mei' 'one more'").wait();wait(lambda:N()['list']);time.sleep(.3);sh('pkill -f '+T+'/fakenote.py');ok('takes over when the other one quits',wait(lambda:N()['mine'] and not N()['mirror'] and N()['list']==[],3),N())
p=bus("notify-send -A default=Open -A yes=Accept -A no='Not now' 'Mei invites you' 'Dinner at seven, the place by the river'");wait(fan);time.sleep(.7);shot('h9');x=N()['list'][0];ok('now with buttons',[a['key'] for a in x['actions']]==['default','yes','no'],x)
sh(S+f" call notification.act --id {x['id']} --key yes");ok('and they work',p.communicate(timeout=3)[0].strip()=='yes')
print(f'{sum(R)}/{len(R)}')
