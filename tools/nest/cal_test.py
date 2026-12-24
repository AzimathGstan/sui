# the calendar: a ring of days around the dot, with a card for the chosen one
from lib import *
import datetime as dt
disp('hl.dsp.focus({ monitor = "T1" })');vp('m',300,150);time.sleep(.4)
O=lambda:(sh(S+' call dot.open --what calendar'),wait(fan),time.sleep(.8))
def px(*l,m='T1'):
    sh(f'grim -o {m} {T}/px.png');q=sh(f'magick {T}/px.png -format "'+'\\n'.join('%[fx:int(255*p{'+f'{round(x)},{round(y)}'+'}.'+c+')]' for x,y in l for c in 'rgb')+'" info:').split()
    return [tuple(map(int,q[i:i+3])) for i in range(0,len(q),3)]
gold=lambda c:c[0]>220 and 150<c[1]<225 and c[2]<130
# middle of the ring, and where a day is, counted from the chosen one; `s` is -1 when the ring faces left
def cell(n,c,s): a=n*math.radians(360/14)*s+(math.pi if s<0 else 0);return c[0]+108*math.cos(a),c[1]+108*math.sin(a)
C=(1280-138,800-138)
def today(c=C,s=-1):
    # today is the only amber circle; look at its rim, beside the number
    p=px(*[(x-15,y) for x,y in (cell(n,c,s) for n in range(-6,7))]);return [n for n,q in zip(range(-6,7),p) if gold(q)]
before=layers()['T1']['sui-dot'];O();shot('c1');t=today();ok('today is chosen and faces the screen',t==[0],t)
ok('the dot stepped inward',gold(px((C[0]-8,C[1]-8))[0]));ok('no second dot stays at the edge',not gold(px((D[0]-8,D[1]-8))[0]))
for k,w in (('w',1),('w',2),('s',1),('s',0),('s',-1),('Up',0),('Up',1),('Down',0),('Tab',-1),('Home',0),('Right',[]),('Left',0),('Next',[]),('Return',0)):
    typ(k) if len(k)==1 else key(k);time.sleep(.75);t=today();ok(f'{k}: today is at {w}',t==([w] if w!=[] else []),t)
typ('wwwwwwsssss');time.sleep(.9);t=today();ok('fast keys all count',t==[1],t);key('Home');time.sleep(.6)
x,y=cell(3,C,-1);vp('m',x,y,'l');time.sleep(.8);t=today();ok('a click chooses that day',t==[-3],t);shot('c2')
vp('m',C[0]-60,C[1],'l');time.sleep(.3);ok('a click inside the ring keeps it open',fan());vp('s',2);time.sleep(.8);t=today();ok('the mouse wheel turns the ring',len(t)==1 and t!=[-3],t)
key('Home');time.sleep(.6);vp('m',C[0]-145-20,C[1]-34,'l');time.sleep(.9);t=today();ok('the arrow beside the month goes a month on',t==[] and fan(),t);shot('c3')
key('BackSpace');time.sleep(.8);ok('Backspace goes to the main fan, and the dot goes back',fan() and gold(px((D[0]-8,D[1]-8))[0]));closed()
O();key('Escape');ok('Escape closes it',wait(lambda:not fan()));time.sleep(.6);ok('the dot is back where it was',layers()['T1']['sui-dot']==before and gold(px((D[0]-8,D[1]-8))[0]),(layers()['T1']['sui-dot'],before))
# closing and opening again while the dot is still on its way must not move its home
for i in range(5): sh(S+' call dot.open --what calendar');time.sleep(.25);sh(S+' call dot.close');time.sleep(.09)
closed();time.sleep(1);ok('its home stays after fast opening and closing',layers()['T1']['sui-dot']==before,layers()['T1']['sui-dot'])
O();vp('m',300,300,'l');ok('a click elsewhere closes it',wait(lambda:not fan()));time.sleep(.5)
O();typ('calc');time.sleep(.5);shot('c4');ok('other letters still start the chat',fan());closed();time.sleep(.5)
# every place the dot can be: Ctrl and an arrow move it, corners, edges and the middle
O();at=[1,1]
for i,k in enumerate(['Up','Up','Left','Left','Down','Down','Right','Up']):
    subprocess.run(['wtype','-M','ctrl','-k',k,'-m','ctrl']);time.sleep(1)
    at=[max(0,min(1,at[0]+{'Left':-.5,'Right':.5}.get(k,0))),max(0,min(1,at[1]+{'Up':-.5,'Down':.5}.get(k,0)))]
    c=[max(138,min(w-138,36+a*(w-72))) for a,w in zip(at,(1280,800))];t=today(c,-1 if c[0]>640 else 1);ok(f'dot at {at}: the ring fits and faces inward',t==[0],t)
    if i in (0,3,7): shot(f'c{5+i}')
closed();print(f'{sum(R)}/{len(R)}')
