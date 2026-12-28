# the avatars: switching them, and the cat with its ears and tail
from lib import *
F=T+'/rcfg/sui/config.json';face=lambda:get('config.face') if sh(f'{S} get config.face').startswith('"') else sh(f'{S} get config.face')
disp('hl.dsp.focus({ monitor = "T1" })');vp('m',300,150);time.sleep(.4)
def px(*l,m='T1'):
    sh(f'grim -o {m} {T}/px.png');q=sh(f'magick {T}/px.png -format "'+'\\n'.join('%[fx:int(255*p{'+f'{round(x)},{round(y)}'+'}.'+c+')]' for x,y in l for c in 'rgb')+'" info:').split()
    return [tuple(map(int,q[i:i+3])) for i in range(0,len(q),3)]
cream=lambda c:abs(c[0]-243)<12 and abs(c[1]-227)<12 and abs(c[2]-207)<12
bg=lambda c:max(c)<20
EAR=lambda d:(d[0]-20,d[1]-29);TAIL=lambda d,s:(d[0]+s*42,d[1]+13)
open(F,'w').write('{"popups": true, "sleep_after": 300}');time.sleep(.5)
sh(S+' call dot.toggle');wait(fan);time.sleep(.4);typ('avatar');time.sleep(.4);shot('a1');key('Return');time.sleep(.5);shot('a2');key('Return');ok('typing avatar, then Enter twice, gives the cat',wait(lambda:face()=='cat'),face());ok('the fan closes after it',wait(lambda:not fan()));time.sleep(1.8)
c=json.load(open(F));ok('only that one setting changed in the file',c=={"popups":True,"sleep_after":300,"face":"cat"},c)
e,t,o=px(EAR(D),TAIL(D,-1),(D[0]-20,D[1]-34.4));ok('it has ears and a tail toward the screen',cream(e) and cream(t),(e,t));shot('a3')
r=sh(S+' call dot.set_face --name dog');ok('an unknown avatar is refused',face()=='cat' and json.load(open(F))==c,r)
open(F,'w').write('{ broken');time.sleep(.4);sh(S+' call dot.set_face --name eyes');ok('a broken file is left alone',open(F).read()=='{ broken' and face()=='cat');open(F,'w').write(json.dumps(c));time.sleep(.5)
n=len(open(T+'/rig.log').read());time.sleep(7);l=[float(x) for x in re.findall(r'look T1: here ([\d.]+)',open(T+'/rig.log').read()[n:])];ok('it does not take its own fur for something it covers',l and max(l)<.5,l)
vp('m',D[0],D[1]);time.sleep(.5);shot('a4');vp('m',300,150);time.sleep(.5)
sh(S+' call dot.open --what calendar');time.sleep(1);shot('a5');sh(S+' call dot.close');time.sleep(.8);sh(S+' call dot.toggle');time.sleep(.8);shot('a6')
for k in ('Left','Left'): subprocess.run(['wtype','-M','ctrl','-k',k,'-m','ctrl']);time.sleep(.5)
sh(S+' call dot.close');time.sleep(1.8);L=(36,764);e,t=px(EAR(L),TAIL(L,1));ok('on the left side the tail is on the right',cream(e) and cream(t),(e,t))
sh(S+' call dot.set_face --name black_cat');time.sleep(1.5);shot('a7');e,t=px(EAR(L),TAIL(L,1));ok('the black cat is black',all(max(x)<45 for x in(e,t)) and not bg(e),(e,t))
# the curled-up cat: its head faces the screen, and the desktop shows between its back and its tail
amber=lambda c:c[0]>220 and 150<c[1]<225 and c[2]<130
sh(S+' call dot.set_face --name curled_cat');time.sleep(1.5);shot('a9');wait(lambda:amber(px((L[0]+19,L[1]-2))[0]));e,g,b=px((L[0]+19,L[1]-2),(L[0]-1,L[1]-11),(L[0]+2,L[1]+2));ok('the curled-up cat faces right on the left side',amber(e) and bg(g) and not bg(b) and max(b)<45,(e,g,b))
# the soft cat lies with its head toward the screen, and a click on the head counts too
plum=lambda c:c[0]>c[1]+8 and c[2]>c[1]+8 and max(c)<110
sh(S+' call dot.set_face --name soft_cat');time.sleep(1.5);shot('a10');h,b,o=px((L[0]+32,L[1]+10),(L[0]-20,L[1]-3),(L[0]+46,L[1]+16));ok('the soft cat lies facing right on the left side',plum(h) and plum(b) and bg(o),(h,b,o))
vp('m',L[0]+34,L[1]+6,'l');ok('a click on its head opens the fan',wait(fan));time.sleep(.9);shot('a11');vp('m',640,300);closed();time.sleep(.8)
for f in ('colon','hands','cat','eyes'): sh(S+f' call dot.set_face --name {f}');time.sleep(.6)
time.sleep(1);p=px(EAR(L),TAIL(L,1),(L[0]+20,L[1]-29),(L[0]+36,L[1]-4));ok('nothing of the cat stays behind',all(map(bg,p)),p)
# small and out of the way over a fullscreen window
sh(S+' call dot.set_face --name cat');w=subprocess.Popen(['kitty','--class','full','sleep','30'],stdout=-3,stderr=-3);wait(lambda:'class: full' in hc('clients'),6);disp('hl.dsp.window.fullscreen({ mode = "fullscreen" })');time.sleep(1.6);shot('a8');w.terminate();time.sleep(.5)
# a card keeps clear of the ears and the tail: just before the card nothing but background
def gap(f):
    open(T+'/rcfg/sui/config.json','w').write(json.dumps({'face':f,'sleep_after':300}));time.sleep(.7);disp('hl.dsp.focus({ monitor = "T1" })');sh(S+' call dot.toggle');wait(fan);typ('fire');time.sleep(.9)
    x,y=(v+30 for v in dot());far=53 if f in('soft_cat','cat','black_cat') else 36;sh(f'grim -o T1 {T}/px.png');v=subprocess.run(['magick',T+'/px.png','-crop',f'2x40+{round(x-far+2 if x>640 else x+far-4)}+{round(y-20)}','+repage','-alpha','off','-depth','8','rgb:-'],capture_output=True).stdout;closed();time.sleep(.4);return max(v)
g={f:gap(f) for f in('eyes','cat','black_cat','curled_cat','soft_cat','colon','hands')};ok('no avatar touches the card beside it',max(g.values())<30,g)
print(f'{sum(R)}/{len(R)}')
