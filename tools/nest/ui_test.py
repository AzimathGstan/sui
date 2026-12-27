import subprocess,json,time,os,re,sys
T=os.environ['T'];S=T+'/sui-t';R=[]
def sh(c,t=10): return subprocess.run(c,shell=True,capture_output=True,text=True,timeout=t).stdout.strip()
def ok(n,c,x=''): R.append(bool(c));print(('ok   ' if c else 'FAIL ')+n+('' if c else '   '+str(x)[:300]),flush=True)
def get(p): return json.loads(sh(f'{S} get {p}') or 'true')
def hc(c): return sh("hyprctl "+c)
def disp(l): return hc(f"dispatch '{l}'")
def layers():
    o={};m=None
    for l in hc('layers').splitlines():
        a=re.match(r'Monitor (\S+):',l);b=re.search(r'xywh: (-?\d+) (-?\d+) (\d+) (\d+),.*namespace: (sui-\S+?),',l)
        if a:m=a[1]
        if b:o.setdefault(m,{})[b[5]]=tuple(map(int,b.groups()[:4]))
    return o
def fan(m='T1'): return 'sui-fan' in layers().get(m,{})
def wait(f,s=2.5):
    e=time.time()+s
    while time.time()<e:
        if f(): return True
        time.sleep(.04)
    return False
def vp(*a):
    ms=json.loads(hc('monitors -j'));sw=lambda m:(m['height'],m['width']) if m['transform']%2 else (m['width'],m['height'])
    W=max(m['x']+sw(m)[0]/m['scale'] for m in ms);H=max(m['y']+sw(m)[1]/m['scale'] for m in ms)
    subprocess.run([T+'/vp',str(round(W)),str(round(H)),*map(str,a)],timeout=15)
def typ(s): subprocess.run(['wtype','-d','12',s])
def key(*k): subprocess.run(['wtype']+[x for i in k for x in('-k',i)])
def shot(n,m='T1'): sh(f'grim -o {m} {T}/{n}.png')
def bus(c): return subprocess.Popen(c,shell=True,env={**os.environ,'DBUS_SESSION_BUS_ADDRESS':open(T+'/bus.txt').read().strip()},stdout=subprocess.PIPE,text=True)
def lvl(): return get('audio.level')
def dot(m='T1'): x,y=layers()[m]['sui-dot'][:2];return x+170,y+170
def closed(): sh(S+' call dot.close');return wait(lambda:not any('sui-fan' in v or 'sui-catch' in v for v in layers().values()))
HOME=(1214,734);D=(1244,764);import math
disp('hl.dsp.focus({ monitor = "T1" })');sh(S+' call audio.set_volume --level 41');time.sleep(1.6)
ok('a dot on every monitor',all('sui-dot' in v for v in layers().values()) and dot()==HOME,layers())
vp('m',*D,'l');ok('click opens the fan',wait(fan));time.sleep(.4)
vp('m',300,300,'l');ok('click outside closes',wait(lambda:not fan()))
vp('m',*D,'l');wait(fan);time.sleep(.3);vp('m',*D,'l');ok('click the dot again closes',wait(lambda:not fan()))
vp('m',*D,'l');wait(fan);time.sleep(.3);vp('m',1500,400,'l');ok('click on another monitor closes',wait(lambda:not fan()))
disp('hl.dsp.focus({ monitor = "T1" })');sh(S+' call dot.toggle');ok('toggle opens on the monitor in use',wait(fan) and not fan('T2'));time.sleep(.3)
typ('volume 33');time.sleep(.15);key('Return');ok('typed command runs',wait(lambda:lvl()==33),lvl());ok('chat folds by itself',wait(lambda:not fan(),5))
sh(S+' call dot.toggle');wait(fan);time.sleep(.3);typ('12*8');time.sleep(.4);shot('u1');key('Escape');time.sleep(.2);ok('first Escape only clears the text',fan());key('Escape');ok('second Escape closes',wait(lambda:not fan()))
# workspace arc: from the corner the fan faces up-left (-135 deg); item i sits at -41.4+9.2i
def arc(i,r=140,c=D,mid=-135,d=-1):
    # item order runs from the left end to the top, as drawn
    a=math.radians(mid+d*(-1)*((i-4.5)*10.4));return c[0]+math.cos(a)*r,c[1]+math.sin(a)*r
sh(S+' call workspace.go --number 2');disp('hl.dsp.focus({ monitor = "T1" })');time.sleep(1.6);a0=[m['active'] for m in get('desktop.monitors') if m['name']=='T1'][0]
sh(S+' call dot.toggle');wait(fan);time.sleep(.5);vp('m',*arc(7),'w',150,'l');time.sleep(.4);shot('u2');a1=[m['active'] for m in get('desktop.monitors') if m['name']=='T1'][0]
ok('click on the workspace arc moves there',a1!=a0 and a1%10==8,(a0,a1));closed()
def ring(i,r=82):
    a=math.radians(-135+(-40.5+27*i));return D[0]+math.cos(a)*r,D[1]+math.sin(a)*r
sh(S+' call dot.toggle');wait(fan);time.sleep(.5);vp('m',*ring(2),'w',100,'l','w',350,'m',*[D[0]+math.cos(math.radians(-135-30))*130,D[1]+math.sin(math.radians(-135-30))*130],'d','g',D[0]+math.cos(math.radians(-135+30))*130,D[1]+math.sin(math.radians(-135+30))*130,300,'u');time.sleep(.3);shot('u3')
ok('dragging the dial sets the volume',80<=lvl()<=95,lvl());closed()
v=lvl();time.sleep(.6);vp('m',*D,'w',100,'s',2,'w',100);ok('scrolling on the dot changes the volume',wait(lambda:lvl()<v),(v,lvl()));vp('m',300,300);time.sleep(1.5)
vp('m',*D,'w',50,'d','g',200,150,400,'u');ok('dragging moves the dot, and near an edge it goes on to the edge',wait(lambda:abs(dot()[0]-170)<14 and dot()[1]==6),dot());time.sleep(.7);ok('its place is remembered','T1' in open(T+'/rst/sui/dot.json').read())
vp('m',640,400);sh(S+' call dot.toggle');wait(fan);time.sleep(.5);shot('u4');closed();time.sleep(.3)
x,y=dot();vp('m',x+30,y+30,'w',50,'d','g',640,30,400,'u');time.sleep(.6);vp('m',640,600);sh(S+' call dot.toggle');wait(fan);time.sleep(.5);shot('u5');typ('fil');time.sleep(.5);shot('u6');closed();time.sleep(.3)
x,y=dot();vp('m',x+30,y+30,'w',50,'d','g',1270,795,500,'u');time.sleep(.8);ok('and dragged home again',dot()==HOME,dot());vp('m',300,300)
# messages, tray, media
f=bus(f'exec python3 {T}/fake.py {T}/fake.log');open(T+'/fake.log','w').close()
ok('media seen',wait(lambda:(get('media') or {}).get('title')=='Evening Sand' if isinstance(get('media'),dict) else False,4),get('media'));ok('tray seen',wait(lambda:len(get('tray'))==1,3),get('tray'))
sh(S+' call dot.toggle');wait(fan);time.sleep(.7);shot('u7');sh(S+' call media.toggle');ok('media toggles',wait(lambda:'playpause' in open(T+'/fake.log').read()));closed()
item=get('tray')[0]['item'];m=json.loads(sh(f"{S} call tray.menu --item '{item}'"));ok('tray menu with submenu',[x['label'] for x in m]==['Open','Quit','Status: Away','Status: Busy'] and m[3]['checked'],m);sh(f"{S} call tray.click --item '{item}' --id 31");ok('tray menu click arrives',wait(lambda:'menu 31 clicked' in open(T+'/fake.log').read()))
n=bus("notify-send -A log='Show the log' 'Backup finished' '2.1 GB copied'");ok('message pops out by itself',wait(fan));time.sleep(.6);shot('u8')
vp('m',1000,755,'w',100,'l') ;time.sleep(.3)
print('     notes left',len(get('notifications.list')));sh(S+' call notification.clear');ok('message folds away',wait(lambda:not fan(),3));f.terminate();ok('tray program leaving is noticed',wait(lambda:len(get('tray'))==0 and get('media') is None or get('media') is True,3),(get('tray'),get('media')))
# questions
p=bus(f"printf 'red\\ngreen\\nblue\\n' | SUI_SOCKET={T}/r.sock {S} pick --prompt 'Which colour?'");ok('a script can ask',wait(fan));time.sleep(.4);shot('u9');typ('gre');time.sleep(.2);key('Return');ok('and gets the answer',p.communicate(timeout=4)[0].strip()=='green');wait(lambda:not fan())
# crash of the drawing side
pid=sh(f'pgrep -f "nest/sui-t ui"').split();sh(S+' call audio.set_volume --level 47');sh('kill -9 '+pid[0]);t=time.time();ok('the dot comes back after a crash',wait(lambda:pid[0] not in sh('pgrep -f "nest/sui-t ui"').split() and len(layers().get('T1',{}))>0,3));print(f'     after {time.time()-t:.2f} s');ok('nothing was lost',lvl()==47 and dot()==HOME);time.sleep(1.2)
# config
open(T+'/rcfg/sui/config.json','w').write('{"face":"hands"}');time.sleep(.6);shot('v1');open(T+'/rcfg/sui/config.json','w').write('{"face":"colon"}');time.sleep(.6);shot('v2');open(T+'/rcfg/sui/config.json','w').write('{}');time.sleep(.6);ok('settings change live',sh(S+' get config.face')=='eyes')
# monitors
sh(S+' call dot.toggle');wait(fan);hc('output remove T2');time.sleep(.5);ok('unplugging a monitor while open',wait(lambda:'T2' not in layers()) and sh(S+' get audio.level')=='47');closed()
hc('output create headless T2');hc("""eval 'hl.monitor({ output = "T2", mode = "800x1280@60", position = "1280x0", scale = 1.5 })'""");ok('plugging it in again',wait(lambda:'sui-dot' in layers().get('T2',{}),4));time.sleep(1);disp('hl.dsp.focus({ monitor = "T2" })');sh(S+' call dot.toggle');ok('opens at scale 1.5',wait(lambda:fan('T2')));time.sleep(.6);shot('v3','T2');closed();disp('hl.dsp.focus({ monitor = "T1" })')
print(f'{sum(R)}/{len(R)}')
