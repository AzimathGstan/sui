# the ring of sounds: everything, and each program that plays, with the chosen one on top
from lib import *
import wave
disp('hl.dsp.focus({ monitor = "T1" })');vp('m',300,150);time.sleep(.4)
with wave.open(T+'/quiet.wav','wb') as w: w.setnchannels(1);w.setsampwidth(2);w.setframerate(8000);w.writeframes(bytes(8000*2*110))
sink=os.environ.get('SUI_SINK') or 'suitest'
play=lambda n:subprocess.Popen(['paplay','--client-name='+n,'--property=application.name='+n,'--property=application.process.binary='+n,'-d',sink,T+'/quiet.wav'])
P=[play('alpha'),play('beta'),play('beta')]
apps=lambda:{a['app']:(a['level'],a['muted']) for a in get('audio.apps')}
# The sound server remembers what a program was set to, so an earlier run would still count.
reset=lambda:[sh(S+f' call audio.set_volume --level 100 --app {n}') for n in ('alpha','beta')]
try:
    ok('each program is there once',wait(lambda:list(apps())==['alpha','beta'],4),apps())
    reset()
    sh(S+' call audio.set_volume --level 50');sh(S+' call audio.set_volume --level 40 --app beta');ok('one program can be set from the command line',wait(lambda:apps()['beta'][0]==40 and apps()['alpha'][0]==100),apps())
    ok('and only that one',lvl()==50,lvl());r=sh(S+' call audio.set_volume --level 40 --app nobody 2>&1');ok('an unknown one is refused','nobody' in r,r)
    sh(S+' call dot.open --what volume');wait(fan);time.sleep(.9);shot('v1')
    typ('s');ok('S makes everything quieter',wait(lambda:lvl()==45),lvl());typ('ww');ok('W makes it louder',wait(lambda:lvl()==55),lvl())
    typ('d');time.sleep(.7);shot('v2');typ('sss');ok('D goes to the first program, and S turns only that one down',wait(lambda:apps()['alpha'][0]==85) and lvl()==55,(apps(),lvl()))
    typ('dw');time.sleep(.8);shot('v3');ok('D again goes to the next',wait(lambda:apps()['beta'][0]==45),apps())
    n=sum(' 45%' in x for x in sh('pactl list sink-inputs').splitlines() if 'Volume:' in x);ok('both of its streams change',n==2,n)
    typ('d');time.sleep(.5);typ('s');ok('after the last one it is everything again',wait(lambda:lvl()==50),lvl())
    typ('a');time.sleep(.5);key('Return');ok('A goes back, and Enter mutes',wait(lambda:apps()['beta'][1]) and not apps()['alpha'][1] and fan(),apps());time.sleep(.4);shot('v4')
    typ('w');ok('making it louder ends the silence',wait(lambda:apps()['beta']==(50,False)),apps())
    key('Right','Right','Down');ok('the arrows do the same',wait(lambda:apps()['alpha'][0]==80),apps());typ('w'*30);ok('it stops at 100',wait(lambda:apps()['alpha'][0]==100),apps());typ('s'*8);ok('fast keys all count',wait(lambda:apps()['alpha'][0]==60),apps())
    # the middle of the ring is where the dot stepped to
    C=(1142,662);a=math.radians(-90+120);vp('m',C[0]+108*math.cos(a),C[1]+108*math.sin(a),'l');time.sleep(.8);v=apps()['beta'][0];vp('s',2);time.sleep(.4);ok('a click chooses, and the wheel changes that one',apps()['beta'][0]<v,(v,apps()));shot('v5')
    vp('m',C[0],C[1]-108,'l');ok('a click on the chosen one mutes it',wait(lambda:apps()['beta'][1]),apps());vp('m',300,150)
    # the bar on the card: a click sets the volume, and it can be dragged, also past its end
    key('Return');wait(lambda:not apps()['beta'][1]);bar=lambda k:C[0]-108+216*k;Y=C[1]-108-35-19
    vp('m',bar(.3),Y,'l');ok('a click on the bar sets the volume',wait(lambda:abs(apps()['beta'][0]-30)<2),apps());shot('v8')
    vp('m',bar(.3),Y,'d','g',bar(.6),Y,300,'u');time.sleep(.3);ok('dragging changes it',abs(apps()['beta'][0]-60)<3,apps());shot('v9')
    vp('m',bar(.6),Y,'d','g',bar(1.1),Y,300,'u');time.sleep(.3);ok('past the end it is as loud as it goes',apps()['beta'][0]==100 and fan(),apps());shot('v10')
    key('Return');wait(lambda:apps()['beta'][1]);time.sleep(.2);shot('v11');vp('m',300,150)
    reset();P[0].kill();time.sleep(.6);shot('v6');ok('a program that stops leaves the ring',list(apps())==['beta'] and fan(),apps());key('Return');ok('and the chosen one stays chosen',wait(lambda:not apps()['beta'][1]),apps())
    for q in P[1:]: q.kill()
    time.sleep(.7);v=lvl();typ('s');ok('when it stops too, everything is chosen',wait(lambda:lvl()==v-5) and get('audio.apps') in ([],True),(v,lvl()))
    typ('calc');time.sleep(.5);shot('v7');ok('other letters start the chat',fan());closed();time.sleep(.5)
    sh(S+' call dot.open --what volume');wait(fan);key('BackSpace');time.sleep(.5);ok('Backspace goes to the main fan',fan());key('Escape');ok('Escape closes',wait(lambda:not fan()));time.sleep(.8);ok('and the dot goes home',dot()==HOME,dot())
finally:
    for q in P: q.kill()
print(f'{sum(R)}/{len(R)}')
