# the wall clock: on an empty screen the dot becomes large and sits on the wallpaper
from lib import *
from cost import *
F=T+'/rcfg/sui/config.json'
conf=lambda **k:(open(F,'w').write(json.dumps({"wall_clock":True,"sleep_after":300,**k})),time.sleep(.4))
# What stands out from the black screen, as left, top, right, bottom. The pointer and Hyprland's own warning are outside the part it looks at.
def box(m='T1'):
    time.sleep(.1);sh(f'grim -o {m} {T}/px.png');q=sh(f'magick {T}/px.png -crop 680x700+600+100 -threshold 8% -trim -format "%X %Y %w %h" info:').split();x,y,w,h=map(int,q);return x,y,x+w,y+h
wide=lambda:(lambda b:b[2]-b[0])(box())
disp('hl.dsp.focus({ monitor = "T1" })');vp('m',300,150);time.sleep(.4)
ok('small while the setting is off',wide()<60,box())
g=open(T+'/rig.log').read().count('')
conf();time.sleep(.45);shot('u0');time.sleep(1.6);b=box();ok('it grows on an empty screen',b[2]-b[0]>220,b);ok('and stays inside the screen',b[2]<1240 and b[3]<760,b)
for f in ('eyes','cat','black_cat','curled_cat','soft_cat','colon','hands'):
    sh(S+f' call dot.set_face --name {f}');time.sleep(1.3);shot('u_'+f);b=box();ok(f'{f}: large and whole',150<b[2]-b[0]<430 and b[2]<1270 and b[3]<790,b)
sh(S+' call dot.set_face --name soft_cat');time.sleep(1)
w=subprocess.Popen(['kitty','--class','one','-o','background=#000000','-o','window_padding_width=0','sleep','60'],stdout=-3,stderr=-3);wait(lambda:'class: one' in hc('clients'),6);time.sleep(1.1);shot('u1');ok('a window makes it small again, at its home',dot()==HOME,dot())
A=[m['active'] for m in get('desktop.monitors') if m['name']=='T1'][0]
T1=lambda:disp('hl.dsp.focus({ monitor = "T1" })');T1();used={w['id'] for w in json.loads(hc('workspaces -j'))};sh(S+f' call workspace.go --number {min(n for n in range(3,11) if n not in used)}');time.sleep(3);shot('u2');ok('an empty workspace has it again',dot()!=HOME and wide()>200,(dot(),box()))
T1();sh(S+f' call workspace.go --number {A}');time.sleep(2.6);ok('and one with a window has not',dot()==HOME,dot())
w.terminate();ok('closing the last window brings it back',wait(lambda:dot()!=HOME,4));time.sleep(1.4)
T1();P=dot();sh(S+' call dot.toggle');ok('the shortcut opens the fan',wait(fan));time.sleep(.9);shot('u3');ok('the fan opens where it sits',dot()==P,(P,dot()));
M=(P[0]+30,P[1]+30);lit=lambda x,y:int(sh(f'magick {T}/u3.png -crop 24x24+{round(x)-12}+{round(y)-12} -format "%[fx:int(255*maxima)]" info:'))>60
at=lambda deg,r:(M[0]+math.cos(math.radians(deg))*r,M[1]+math.sin(math.radians(deg))*r)
ok('and opens to the left, into the screen',all(lit(*at(180+d,82)) for d in (-40.5,-13.5,13.5,40.5)) and not lit(*at(-90,82)),M);closed();time.sleep(1.8);b=box();ok('and afterwards it is large again',b[2]-b[0]>220,b)
sh(S+' call dot.open --what calendar');time.sleep(1);shot('u4');closed();time.sleep(1.8)
c=(P[0]+30,P[1]+30);vp('m',*c,'w',60,'d','g',c[0]-600,c[1]-300,500,'w',80,'u');time.sleep(1.2);q=dot();shot('u5');ok('it can be dragged to a place of its own',abs(q[0]-P[0]+600)<14 and abs(q[1]-P[1]+300)<14,(P,q));time.sleep(.5);j=json.load(open(T+'/rst/sui/dot.json'));ok('which is remembered beside the home of the small one','T1 wall' in j and j.get('T1') in (None,[1.0,1.0]),j)
w=subprocess.Popen(['kitty','--class','two','sleep','60'],stdout=-3,stderr=-3);wait(lambda:'class: two' in hc('clients'),6);time.sleep(1.2);ok('the small one still goes home',dot()==HOME,dot());w.terminate();time.sleep(2.2);ok('and the large one to its place',dot()==q,(q,dot()))
bus("notify-send 'Mei' 'are we still on for tonight?'").wait();time.sleep(1.2);shot('u6');closed();time.sleep(1.6)
show('with two wall clocks');sample('awake, idle, two wall clocks (a swinging tail adds up to 0.8%)',20)
print(f'{sum(R)}/{len(R)}')
